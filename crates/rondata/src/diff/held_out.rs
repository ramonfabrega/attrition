//! **Parity held out** (item 4413, `docs/RECGAME.md` §10.3, DECISIONS 144
//! §2): eight lobbies named before the original plays them.

/// One held-out game, as the rule names it: a row of the lobbies on disk in
/// the order `Start:` counts them (`lobby::lobbies_on_disk`, the order
/// `every_lobby_s_start_built_from_its_choices` enumerates), its block
/// written out.
#[cfg(test)]
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct HeldOut {
    /// The row in `lobbies_on_disk`'s order.
    pub row: usize,
    /// The row's first capture, by file name.
    pub capture: &'static str,
    /// The `GAMEINFO` block's own lines, from `TEAM_STYLE` to `flags`, `; `
    /// between them.
    pub info: &'static str,
    /// Each `PLAYER` row's lines, `synced_*` off, `; ` between them.
    pub players: &'static [&'static str],
    /// FNV-1a 64 of the whole block's lines, `\n` between them: what the
    /// two written-out columns leave out.
    pub digest: u64,
}

/// The rows the rule names (DECISIONS 144 §2).
#[cfg(test)]
pub(crate) const HELD_OUT_ROWS: [usize; 8] = [0, 20, 40, 60, 80, 100, 120, 140];

/// **The second battery's rows** (DECISIONS 145 §2, item 4462): the same
/// order, the rows between the first's.
#[cfg(test)]
pub(crate) const HELD_OUT_SECOND_ROWS: [usize; 8] = [10, 30, 50, 70, 90, 110, 130, 150];

/// **The third battery's rows** (DECISIONS 147 §2, item 4487): the same
/// order, the rows halfway between the first's and the second's.
#[cfg(test)]
pub(crate) const HELD_OUT_THIRD_ROWS: [usize; 8] = [5, 25, 45, 65, 85, 105, 125, 145];

/// **The fourth battery's rows** (DECISIONS 148 §2, item 4510): the same
/// order, the rows halfway between the second's and the third's.
#[cfg(test)]
pub(crate) const HELD_OUT_FOURTH_ROWS: [usize; 8] = [15, 35, 55, 75, 95, 115, 135, 155];

/// **The fifth battery's rows** (DECISIONS 149 §3, 150 §2, item 4527): the
/// same order, the rows three past the first's.
#[cfg(test)]
pub(crate) const HELD_OUT_FIFTH_ROWS: [usize; 8] = [3, 23, 43, 63, 83, 103, 123, 143];

/// **The sixth battery's rows** (DECISIONS 151 §6, 152 §4, item 4566): the
/// same order, the rows ten past the fifth's, by the fifth's recipe, each
/// recorded to [`SIXTH_FRAMES`] with the human scripted.
#[cfg(test)]
pub(crate) const HELD_OUT_SIXTH_ROWS: [usize; 8] = [13, 33, 53, 73, 93, 113, 133, 153];

/// **What the fifth adds to its row's lobby** (DECISIONS 150 §2): one more
/// seat and one team of two, made on the client's page after the lobby's
/// own events (`lobby::events_for`) as a person makes them: a seat added
/// (the computer), its nation, then the team on each of two seats. Every
/// row is `MAP_SIZE 2`, which `rules.xml`'s `mapsizes` names "Small
/// (2/3-player)", so three seats is the most the row's own map holds; a
/// fourth would move `MAP_SIZE` and leave the lobby. Teams `0..4` ally
/// (`LeaderData::is_team`, `relations.rs`), and the row's `TEAM_STYLE 1`
/// locks them.
#[cfg(test)]
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Seated {
    /// The added computer's nation (`PLAYER tribe`); its name is the
    /// nation's first leader, as `Event::AddSeat` and `Event::Nation` give.
    pub tribe: u8,
    /// The two seats on the team, by place.
    pub mates: [usize; 2],
    /// The team both take.
    pub team: i32,
}

/// **No seat added** (item 4600): a row whose own lobby already holds three
/// seats, the most its `MAP_SIZE 2` holds, takes the team alone.
#[cfg(test)]
pub(crate) const NO_SEAT: u8 = u8::MAX;

#[cfg(test)]
impl Seated {
    /// The page's events, after a lobby of `seats` seats: no seat added
    /// when `tribe` is [`NO_SEAT`].
    pub(crate) fn events(&self, seats: usize) -> Vec<crate::lobby::Event> {
        use crate::lobby::Event;
        let mut e = Vec::new();
        if self.tribe != NO_SEAT {
            e.push(Event::AddSeat);
            e.push(Event::Nation {
                seat: seats,
                tribe: self.tribe,
            });
        }
        for &seat in &self.mates {
            e.push(Event::Team {
                seat,
                team: self.team,
            });
        }
        e
    }
}

/// The fifth's additions, row for row with [`HELD_OUT_FIFTH_ROWS`]. Every
/// row's lobby is the human (seat 0, tribe 4) against one computer (seat
/// 1). The team alternates: on rows 3, 43, 83 and 123 the human and the
/// added computer are team 0, against the row's computer; on rows 23, 63,
/// 103 and 143 the two computers are team 1, against the human. The added
/// nations are 0, 1, 2, 3, 5, 6, 7 and 8, none already seated on its row.
#[cfg(test)]
pub(crate) const HELD_OUT_FIFTH_SEATS: [Seated; 8] = [
    Seated {
        tribe: 0,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 1,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 2,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 3,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 5,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 6,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 7,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 8,
        mates: [1, 2],
        team: 1,
    },
];

/// **The sixth's additions** (DECISIONS 151 §6, 152 §4, item 4566), row
/// for row with [`HELD_OUT_SIXTH_ROWS`], by the fifth's recipe. Every row's
/// lobby is the human (seat 0, tribe 4) against one computer (seat 1) of
/// tribe 11, 8, 2, 11, 12, 11, 17 and 6. The team alternates as the
/// fifth's: on rows 13, 53, 93 and 133 the human and the added computer are
/// team 0; on rows 33, 73, 113 and 153 the two computers are team 1. The
/// added nations are 9, 10, 13, 14, 15, 16, 18 and 19: none already seated
/// on its row, and none the fifth added.
#[cfg(test)]
pub(crate) const HELD_OUT_SIXTH_SEATS: [Seated; 8] = [
    Seated {
        tribe: 9,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 10,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 13,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 14,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 15,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 16,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 18,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 19,
        mates: [1, 2],
        team: 1,
    },
];

/// **The sixth's recordings close on frame 12,000** (DECISIONS 152 §4),
/// twice the five before: the sample parts on state 7055, past the end of
/// every earlier battery.
#[cfg(test)]
pub(crate) const SIXTH_FRAMES: i32 = 12_000;

/// **A row's scripted human** (DECISIONS 152 §4): `RECGAME.md` §9's three
/// orders, a unit moved, a Citizen trained and a Farm placed, on the
/// minting's frames ([`crate::script::MOVE_FRAME`], `QUEUE_FRAME`,
/// `BUILD_FRAME`), with the objects and points read off the row's own built
/// start by [`script_rule`].
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Scripted {
    /// Slot 0's unit `0`, moved.
    pub scout: i16,
    /// Where it is sent.
    pub scout_to: sim::Pos,
    /// Slot 0's building `2000`, which trains one Citizen.
    pub capital: i16,
    /// Slot 0's Citizen nearest the Farm's site, which builds it.
    pub builder: i16,
    /// The Farm's drop point.
    pub farm_at: sim::Pos,
}

/// The packages a [`Scripted`] human issues, in `RECGAME.md` §9.1's
/// fields: the move a right-click's (`orders` 1, `form`/`width` −1) but
/// `queued` 2, a plain click's; the `queue_up` one Citizen; the `build` a
/// Farm dropped at one point, `queued` 2.
#[cfg(test)]
pub(crate) fn scripted_orders(h: &Scripted) -> Vec<crate::recgame::Order> {
    use crate::commands::Command;
    use crate::script::{BUILD_FRAME, CITIZEN, FARM_TYPE, MOVE_FRAME, QUEUE_FRAME};
    let group = |o: i16| Command::Group {
        who: 0,
        objects: vec![o],
    };
    vec![
        (
            MOVE_FRAME,
            0,
            vec![
                group(h.scout),
                Command::MoveTo {
                    to_x: h.scout_to.x,
                    to_y: h.scout_to.y,
                    set_angle: 0,
                    angle: 0,
                    orders: 1,
                    queued: 2,
                    form: -1,
                    width: -1,
                    disembark: 0,
                },
            ],
        ),
        (
            QUEUE_FRAME,
            0,
            vec![
                group(h.capital),
                Command::QueueUp {
                    unit: CITIZEN,
                    num: 1,
                },
            ],
        ),
        (
            BUILD_FRAME,
            0,
            vec![
                group(h.builder),
                Command::Build {
                    x: h.farm_at.x,
                    y: h.farm_at.y,
                    x2: h.farm_at.x,
                    y2: h.farm_at.y,
                    build: FARM_TYPE,
                    queued: 2,
                },
            ],
        ),
    ]
}

/// The rule's reach for the Farm's site: tiles from the capital's.
#[cfg(test)]
const FARM_REACH: i32 = 12;

/// **The rule that reads a row's script off its built start** (item 4566):
/// `RECGAME.md` §9.1's choices made general, so a held-out lobby gets the
/// orders §9 gave run53's. Held against §9's own script on run53's lobby
/// (`the_script_rule_gives_run53_s_lobby_the_minted_script`).
///
/// - **The move**: slot 0's unit `0`, sent 2,400 units (12.5 tiles) along
///   the first of four headings — toward the map's centre on x, on y, then
///   away on x, on y — whose point is on the map and in the unit's own
///   region (`tregion_alt`), so the original and ours both walk it on land.
/// - **The train**: slot 0's building `2000`, one Citizen, the Citizen
///   available to slot 0.
/// - **The Farm**: the Farm available to slot 0, the Citizen's and the
///   Farm's prices together inside slot 0's stock; dropped at the tile
///   centre nearest the capital, within [`FARM_REACH`] tiles, that our
///   placement check calls clear (ties by y, then x); built by slot 0's
///   Citizen nearest the drop point (ties by object number).
///
/// Refuses, with the reason, a start where one of them is wanting: that
/// row's human is recorded idle.
#[cfg(test)]
pub(crate) fn script_rule(built: &crate::diff::Built) -> Result<Scripted, String> {
    use sim::ids::scale::{HALF_TILE, UNITS_PER_TILE};
    let s = &built.sim;
    let (from, headings, first) = scout_headings(built)?;
    let scout_to = step(from, headings[first]);
    let capital_b = s
        .building_by_o(0, crate::script::CAPITAL)
        .ok_or("slot 0 has no building 2000")?;
    // The unit type whose tree entry's `TypeIndex` is the Citizen's.
    let citizen = built
        .unit_tree
        .iter()
        .position(|&t| built.type_index[t] == crate::script::CITIZEN)
        .ok_or("no Citizen type")?;
    if s.type_avail(0, crate::script::CITIZEN as usize) != sim::tech::AVAILABLE {
        return Err("the Citizen is not available to slot 0".into());
    }
    let farm_ty = (crate::script::FARM_TYPE - crate::load::BASE_BUILDTYPES) as usize;
    if s.type_avail(0, crate::script::FARM_TYPE as usize) != sim::tech::AVAILABLE {
        return Err("the Farm is not available to slot 0".into());
    }
    let price: Vec<i32> = s
        .price_of(0, citizen)
        .iter()
        .zip(s.building_price(0, farm_ty))
        .map(|(a, b)| a + b)
        .collect();
    let stock = s.economy.ledgers[0].bucket;
    if !price.iter().zip(stock).all(|(p, b)| *p <= b) {
        return Err(format!(
            "a Citizen and a Farm, {price:?}, pass slot 0's stock {stock:?}"
        ));
    }
    let c = s.buildings[capital_b].pos;
    let centre = |v: i32| v.div_euclid(UNITS_PER_TILE) * UNITS_PER_TILE + HALF_TILE;
    let (cx, cy) = (centre(c.x), centre(c.y));
    let mut sites: Vec<(i64, i32, i32)> = Vec::new();
    for j in -FARM_REACH..=FARM_REACH {
        for i in -FARM_REACH..=FARM_REACH {
            let (x, y) = (cx + i * UNITS_PER_TILE, cy + j * UNITS_PER_TILE);
            let d = i64::from(x - c.x).pow(2) + i64::from(y - c.y).pow(2);
            sites.push((d, y, x));
        }
    }
    sites.sort_unstable();
    let farm_at = sites
        .iter()
        .map(|&(_, y, x)| sim::Pos { x, y })
        .find(|&p| s.blocked_site(Some(0), farm_ty, p, None) == sim::cities::place::Blocked::Clear)
        .ok_or("no clear Farm site near the capital")?;
    let builder = s
        .units
        .iter()
        .filter(|u| u.owner == 0 && u.alive() && u.ty == Some(citizen))
        .min_by_key(|u| {
            (
                i64::from(u.pos.x - farm_at.x).pow(2) + i64::from(u.pos.y - farm_at.y).pow(2),
                u.index,
            )
        })
        .ok_or("slot 0 has no Citizen")?
        .index;
    Ok(Scripted {
        scout: 0,
        scout_to,
        capital: crate::script::CAPITAL,
        builder,
        farm_at,
    })
}

/// The move's length: 2,400 units, 12.5 tiles (`RECGAME.md` §9.1).
#[cfg(test)]
const STEP: i32 = 2400;

/// `at` moved [`STEP`] units along `heading`.
#[cfg(test)]
fn step(at: sim::Pos, (dx, dy): (i32, i32)) -> sim::Pos {
    sim::Pos {
        x: at.x + dx * STEP,
        y: at.y + dy * STEP,
    }
}

/// Where unit `0` stands, its four headings, and the first one taken.
#[cfg(test)]
type Headings = (sim::Pos, [(i32, i32); 4], usize);

/// **Unit `0`'s four headings off the built start** (item 4566's, made a
/// function by item 4600): where slot 0's unit `0` stands, its four
/// headings in [`script_rule`]'s order — toward the map's centre on x, on
/// y, then away on x, on y — and the first of them whose point [`STEP`]
/// units off is on the map and in the unit's own region (`tregion_alt`).
#[cfg(test)]
fn scout_headings(built: &crate::diff::Built) -> Result<Headings, String> {
    use sim::ids::scale::UNITS_PER_CELL;
    let s = &built.sim;
    let scout_u = s.unit_by_o(0, 0).ok_or("slot 0 has no unit 0")?;
    let from = s.units[scout_u].pos;
    let region = s
        .world
        .tregion_alt(from.tile())
        .ok_or("unit 0 stands in no region")?;
    let (w, h) = (
        s.world.width() * UNITS_PER_CELL,
        s.world.height() * UNITS_PER_CELL,
    );
    let toward = |at: i32, extent: i32| if at < extent / 2 { 1 } else { -1 };
    let (sx, sy) = (toward(from.x, w), toward(from.y, h));
    let headings = [(sx, 0), (0, sy), (-sx, 0), (0, -sy)];
    let first = headings
        .iter()
        .position(|&d| {
            let p = step(from, d);
            (0..w).contains(&p.x)
                && (0..h).contains(&p.y)
                && s.world.tregion_alt(p.tile()) == Some(region)
        })
        .ok_or("no heading 2,400 units from unit 0 stays in its region")?;
    Ok((from, headings, first))
}

/// **The seventh's rows** (DECISIONS 154 §7, item 4600): the same order,
/// the rows five past the third's, by the sixth's recipe, each recorded to
/// [`SEVENTH_FRAMES`] with the human ordering through the game.
#[cfg(test)]
pub(crate) const HELD_OUT_SEVENTH_ROWS: [usize; 8] = [8, 28, 48, 68, 88, 108, 128, 148];

/// **The seventh's recordings close on frame 12,000**, as the sixth's.
#[cfg(test)]
pub(crate) const SEVENTH_FRAMES: i32 = SIXTH_FRAMES;

/// **The seventh's rounds** (DECISIONS 154 §7): after `RECGAME.md` §9's
/// three orders, one round every [`ROUND_EVERY`] frames, the last on
/// [`ROUND_LAST`]: nineteen.
#[cfg(test)]
pub(crate) const ROUND_EVERY: i32 = 600;

/// The seventh's last round's frame.
#[cfg(test)]
pub(crate) const ROUND_LAST: i32 = 11_400;

/// **A row's ordering human** (DECISIONS 154 §7, item 4600): the sixth's
/// [`Scripted`] three orders, then a round every [`ROUND_EVERY`] frames to
/// [`ROUND_LAST`], each the capital queueing one Citizen and unit `0`
/// moving [`STEP`] units along the next of its four headings
/// ([`scout_headings`]' order, after the one the first move took). The
/// moves are named from the built start, not walked: four of them close a
/// square, so round `r`'s point is `square[(r - 1) % 4]`, and the square's
/// last corner is the first move's point.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ordering {
    /// The sixth's three orders.
    pub first: Scripted,
    /// The rounds' four points, in order.
    pub square: [sim::Pos; 4],
}

/// **The rule that reads a row's ordering human off its built start**
/// (item 4600): [`script_rule`], then the square. Unit `0` moved along
/// heading `i` first (§9's move); round `r` moves it along heading
/// `(i + r) % 4` from where round `r - 1` sent it. Nothing is filtered:
/// a point off the unit's region, a unit or a capital gone by the
/// round's frame, is part of the test (DECISIONS 154 §7).
#[cfg(test)]
pub(crate) fn ordering_rule(built: &crate::diff::Built) -> Result<Ordering, String> {
    let first = script_rule(built)?;
    let (_, headings, i) = scout_headings(built)?;
    let mut at = first.scout_to;
    let mut square = [at; 4];
    for (r, corner) in square.iter_mut().enumerate() {
        at = step(at, headings[(i + r + 1) % 4]);
        *corner = at;
    }
    Ok(Ordering { first, square })
}

/// The packages an [`Ordering`] human issues: [`scripted_orders`], then
/// each round one package, as one turn of a person's input carries
/// both: the capital grouped and one Citizen queued (`queue_up`, num 1),
/// then unit `0` grouped and moved in §9.1's fields (`orders` 1,
/// `queued` 2, `form`/`width` −1).
#[cfg(test)]
pub(crate) fn ordering_orders(o: &Ordering) -> Vec<crate::recgame::Order> {
    use crate::commands::Command;
    let group = |obj: i16| Command::Group {
        who: 0,
        objects: vec![obj],
    };
    let mut out = scripted_orders(&o.first);
    for (r, frame) in (ROUND_EVERY..=ROUND_LAST)
        .step_by(ROUND_EVERY as usize)
        .enumerate()
    {
        let to = o.square[r % 4];
        out.push((
            frame,
            0,
            vec![
                group(o.first.capital),
                Command::QueueUp {
                    unit: crate::script::CITIZEN,
                    num: 1,
                },
                group(o.first.scout),
                Command::MoveTo {
                    to_x: to.x,
                    to_y: to.y,
                    set_angle: 0,
                    angle: 0,
                    orders: 1,
                    queued: 2,
                    form: -1,
                    width: -1,
                    disembark: 0,
                },
            ],
        ));
    }
    out
}

#[cfg(test)]
fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// A lobby's block in [`HeldOut`]'s columns: `(info, players, digest)`.
#[cfg(test)]
fn columns(lines: &[String]) -> (String, Vec<String>, u64) {
    let start = lines
        .iter()
        .position(|l| l.starts_with("TEAM_STYLE"))
        .unwrap_or(0);
    let first_player = lines
        .iter()
        .position(|l| l == "BEGIN PLAYER")
        .unwrap_or(lines.len());
    let info = lines[start..first_player].join("; ");
    let mut players: Vec<Vec<&str>> = Vec::new();
    for l in &lines[first_player..] {
        if l == "BEGIN PLAYER" {
            players.push(Vec::new());
        } else if !l.starts_with("synced_")
            && let Some(p) = players.last_mut()
        {
            p.push(l);
        }
    }
    (
        info,
        players.iter().map(|p| p.join("; ")).collect(),
        fnv(&lines.join("\n")),
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// **The declaration** (item 4413's first act): the eight lobbies, named
    /// and written out before any take, against what `lobbies_on_disk`
    /// yields today, so the set cannot drift silently. `RON_HELD_OUT_PRINT=1`
    /// prints the table as Rust.
    #[test]
    fn the_held_out_eight_are_the_rows_the_rule_names() {
        rows_are_the_table(&HELD_OUT_ROWS, &HELD_OUT, "1");
    }

    /// **The second declaration** (item 4462's first act; DECISIONS 145
    /// §2): rows 10, 30, …, 150, written out before any take, held the
    /// same way. `RON_HELD_OUT_PRINT=2` prints this table as Rust.
    #[test]
    fn the_second_held_out_eight_are_the_rows_the_rule_names() {
        rows_are_the_table(&HELD_OUT_SECOND_ROWS, &HELD_OUT_SECOND, "2");
    }

    /// **The third declaration** (item 4487's first act; DECISIONS 147
    /// §2): rows 5, 25, …, 145, written out before any file is recorded,
    /// held the same way. `RON_HELD_OUT_PRINT=3` prints this table as Rust.
    #[test]
    fn the_third_held_out_eight_are_the_rows_the_rule_names() {
        rows_are_the_table(&HELD_OUT_THIRD_ROWS, &HELD_OUT_THIRD, "3");
    }

    /// **The fourth declaration** (item 4510's first act; DECISIONS 148
    /// §2): rows 15, 35, …, 155, written out before any file is recorded,
    /// held the same way. `RON_HELD_OUT_PRINT=4` prints this table as Rust.
    #[test]
    fn the_fourth_held_out_eight_are_the_rows_the_rule_names() {
        rows_are_the_table(&HELD_OUT_FOURTH_ROWS, &HELD_OUT_FOURTH, "4");
    }

    /// **The fifth declaration** (item 4527's first act; DECISIONS 149 §3,
    /// 150 §2): rows 3, 23, …, 143, each with the seat and the team
    /// [`HELD_OUT_FIFTH_SEATS`] adds, written out before any file is
    /// recorded. The columns are the page's block: the row's own lobby set
    /// by `events_for` on a blank page, then the additions, each through
    /// `Choices::apply`, which refuses what the page cannot hold.
    /// `RON_HELD_OUT_PRINT=5` prints this table as Rust.
    #[test]
    fn the_fifth_held_out_eight_are_the_rows_the_rule_names_seated() {
        seated_rows_are_the_table(
            &HELD_OUT_FIFTH_ROWS,
            &HELD_OUT_FIFTH_SEATS,
            &HELD_OUT_FIFTH,
            "5",
        );
    }

    /// **The sixth declaration** (item 4566's first act; DECISIONS 151 §6,
    /// 152 §4): rows 13, 33, …, 153, each with the seat and team
    /// [`HELD_OUT_SIXTH_SEATS`] adds, and each row's human as
    /// [`script_rule`] reads it off the row's start built from the page's
    /// block, written out before any file is recorded.
    /// `RON_HELD_OUT_PRINT=6` prints both tables as Rust.
    #[test]
    fn the_sixth_held_out_eight_are_the_rows_the_rule_names_seated_and_scripted() {
        seated_rows_are_the_table(
            &HELD_OUT_SIXTH_ROWS,
            &HELD_OUT_SIXTH_SEATS,
            &HELD_OUT_SIXTH,
            "6",
        );
        let Some(dir) = crate::testenv::gamelog_dir() else {
            return;
        };
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = crate::lobby::Roster::read(inst.root()).expect("the roster");
        let lobbies = crate::lobby::lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree())
            .expect("the logs");
        let loaded = crate::load::load(&inst).unwrap();
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "6");
        for (k, &row) in HELD_OUT_SIXTH_ROWS.iter().enumerate() {
            let lobby = crate::lobby::Lobby::parse(&lobbies[row].block).expect("the row's block");
            let mut c = crate::lobby::Choices::blank();
            for e in crate::lobby::events_for(&lobby, &roster) {
                c.apply(&e, &roster).expect("the row's own lobby");
            }
            for e in HELD_OUT_SIXTH_SEATS[k].events(c.seats.len()) {
                c.apply(&e, &roster).expect("the additions");
            }
            let page = c.lobby();
            let (info, players) = page.borrowed();
            let start = crate::diff::from_lobby(&loaded, &info, &players, sim::Tuning::RON);
            let built = crate::diff::built_from_lobby(&loaded, start).0;
            let got = script_rule(&built);
            if let Some(u) = built.sim.unit_by_o(0, 0) {
                let ty = built.sim.units[u].ty.unwrap_or(0);
                eprintln!(
                    "row {row}: unit 0/0 {} TI {}",
                    built.unit_type_names[ty], built.type_index[built.unit_tree[ty]]
                );
            }
            if print {
                println!("    // row {row}");
                match &got {
                    Ok(h) => println!("    {h:?},"),
                    Err(why) => println!("    // idle: {why}"),
                }
                continue;
            }
            // A row the rule refuses fails here with its reason: it is
            // recorded idle, and the declaration says so.
            assert_eq!(
                got,
                Ok(HELD_OUT_SIXTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
    }

    /// **The seventh declaration** (item 4600's first act; DECISIONS 154
    /// §7): rows 8, 28, …, 148, each with the seat and team
    /// [`HELD_OUT_SEVENTH_SEATS`] adds, and each row's human as
    /// [`ordering_rule`] reads it off the row's start built from the page's
    /// block, written out before any file is recorded.
    /// `RON_HELD_OUT_PRINT=7` prints both tables as Rust.
    #[test]
    fn the_seventh_held_out_eight_are_the_rows_the_rule_names_seated_and_ordering() {
        seated_rows_are_the_table(
            &HELD_OUT_SEVENTH_ROWS,
            &HELD_OUT_SEVENTH_SEATS,
            &HELD_OUT_SEVENTH,
            "7",
        );
        let Some(dir) = crate::testenv::gamelog_dir() else {
            return;
        };
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = crate::lobby::Roster::read(inst.root()).expect("the roster");
        let lobbies = crate::lobby::lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree())
            .expect("the logs");
        let loaded = crate::load::load(&inst).unwrap();
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "7");
        for (k, &row) in HELD_OUT_SEVENTH_ROWS.iter().enumerate() {
            let lobby = crate::lobby::Lobby::parse(&lobbies[row].block).expect("the row's block");
            let mut c = crate::lobby::Choices::blank();
            for e in crate::lobby::events_for(&lobby, &roster) {
                c.apply(&e, &roster).expect("the row's own lobby");
            }
            for e in HELD_OUT_SEVENTH_SEATS[k].events(c.seats.len()) {
                c.apply(&e, &roster).expect("the additions");
            }
            let page = c.lobby();
            let (info, players) = page.borrowed();
            let start = crate::diff::from_lobby(&loaded, &info, &players, sim::Tuning::RON);
            let built = crate::diff::built_from_lobby(&loaded, start).0;
            let got = ordering_rule(&built);
            if let Some(u) = built.sim.unit_by_o(0, 0) {
                let ty = built.sim.units[u].ty.unwrap_or(0);
                let (w, h) = (
                    built.sim.world.width() * sim::ids::scale::UNITS_PER_CELL,
                    built.sim.world.height() * sim::ids::scale::UNITS_PER_CELL,
                );
                let region = built.sim.world.tregion_alt(built.sim.units[u].pos.tile());
                let corners: Vec<String> = got
                    .iter()
                    .flat_map(|o| o.square)
                    .map(|p| {
                        let on = (0..w).contains(&p.x) && (0..h).contains(&p.y);
                        let same = on && built.sim.world.tregion_alt(p.tile()) == region;
                        format!(
                            "({}, {}) {}",
                            p.x,
                            p.y,
                            if same {
                                "in"
                            } else if on {
                                "out"
                            } else {
                                "off"
                            }
                        )
                    })
                    .collect();
                eprintln!(
                    "row {row}: unit 0/0 {} TI {} at {:?}; corners {corners:?}",
                    built.unit_type_names[ty],
                    built.type_index[built.unit_tree[ty]],
                    built.sim.units[u].pos
                );
            }
            if print {
                println!("    // row {row}");
                match &got {
                    Ok(h) => println!("    {h:?},"),
                    Err(why) => println!("    // idle: {why}"),
                }
                continue;
            }
            assert_eq!(
                got,
                Ok(HELD_OUT_SEVENTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
    }

    /// **The ordering rule is the script rule and a square** (item 4600):
    /// on run53's start, [`ordering_rule`]'s first three orders are
    /// [`crate::script::script`], its four moves close on the first move's
    /// point, each one [`STEP`] along one axis, and [`ordering_orders`]
    /// issues nineteen rounds after them, from 600 to 11,400, each the
    /// capital's Citizen then unit `0`'s move.
    #[test]
    fn the_ordering_rule_is_the_script_and_a_closed_square_on_run53_s_start() {
        let Some((_, built, _)) = crate::diff::minted::built_start() else {
            eprintln!("skipping: no install or no run53 lobby dump");
            return;
        };
        let o = ordering_rule(&built).expect("run53's start serves the rule");
        assert_eq!(Ok(o.first), script_rule(&built));
        let orders = ordering_orders(&o);
        assert_eq!(orders[..3], crate::script::script()[..]);
        assert_eq!(o.square[3], o.first.scout_to, "four moves close the square");
        let mut at = o.first.scout_to;
        for p in o.square {
            let (dx, dy) = ((p.x - at.x).abs(), (p.y - at.y).abs());
            assert!(
                (dx, dy) == (STEP, 0) || (dx, dy) == (0, STEP),
                "{at:?} -> {p:?}"
            );
            at = p;
        }
        let rounds: Vec<i32> = orders[3..].iter().map(|o| o.0).collect();
        assert_eq!(rounds, (1..=19).map(|r| 600 * r).collect::<Vec<_>>());
        for (r, (_, play, cmds)) in orders[3..].iter().enumerate() {
            assert_eq!(*play, 0);
            let to = o.square[r % 4];
            assert!(matches!(
                cmds.as_slice(),
                [
                    crate::commands::Command::Group { who: 0, objects: a },
                    crate::commands::Command::QueueUp { unit: 50, num: 1 },
                    crate::commands::Command::Group { who: 0, objects: b },
                    crate::commands::Command::MoveTo { to_x, to_y, queued: 2, orders: 1, .. },
                ] if a == &[2000] && b == &[0] && (*to_x, *to_y) == (to.x, to.y)
            ));
        }
        crate::recgame::minted_packages(
            crate::commands::Command::Pause { state: 0 },
            &orders,
            SEVENTH_FRAMES,
        )
        .expect("the rounds mint");
    }

    /// **The seventh's files are minted** (item 4600): opt-in by
    /// `RON_SEVENTH_DRAFTS=<dir>` and `RON_SEVENTH_OUT=<dir>`, as the
    /// sixth's ([`the_sixth_s_files_are_minted`]): each row whose draft
    /// `row<RRR>.rcx` is in the directory, its start checked against the
    /// declared human, minted with [`ordering_orders`] and closing on
    /// [`SEVENTH_FRAMES`], written to `item4600-row<RRR>-12000.rcx`, never
    /// over a file. A row with no draft is skipped and named, so row 8 is
    /// minted alone first.
    #[test]
    fn the_seventh_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SEVENTH_DRAFTS"),
            std::env::var_os("RON_SEVENTH_OUT"),
        ) else {
            eprintln!("skipping: RON_SEVENTH_DRAFTS and RON_SEVENTH_OUT name no directories");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, held) in HELD_OUT_SEVENTH.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{:03}.rcx", held.row));
            if !draft.exists() {
                eprintln!("row {}: no draft, skipped", held.row);
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            let h = HELD_OUT_SEVENTH_HUMANS[k];
            assert_eq!(
                ordering_rule(&built),
                Ok(h),
                "row {}: the file's start",
                held.row
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            rec.packages =
                crate::recgame::minted_packages(leader, &ordering_orders(&h), SEVENTH_FRAMES)
                    .expect("the rounds mint");
            let path = std::path::Path::new(&out)
                .join(format!("item4600-row{:03}-{SEVENTH_FRAMES}.rcx", held.row));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The seventh's files carry the declared seats, team and orders**
    /// (item 4600): each file's active slots are the declared rows', and
    /// its packages are the frame-0 order, [`ordering_orders`] of the
    /// row's human, and the closing package on [`SEVENTH_FRAMES`].
    #[test]
    fn the_seventh_s_files_carry_the_declared_seats_team_and_orders() {
        files_carry_the_declared_seats_and_team(&SEVENTH);
        for (k, held) in HELD_OUT_SEVENTH.iter().enumerate() {
            let (Some(rcx), _) = paths(&SEVENTH, k) else {
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            let h = HELD_OUT_SEVENTH_HUMANS[k];
            let orders: Vec<_> = rec.packages[1..rec.packages.len() - 1]
                .iter()
                .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
                .collect();
            assert_eq!(orders, ordering_orders(&h), "row {}: the orders", held.row);
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (SEVENTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The rule gives run53's lobby the minted script** (item 4566):
    /// [`script_rule`] on `RECGAME.md` §9's built start names §9's objects
    /// and points, and [`scripted_orders`] of it is
    /// [`crate::script::script`], package for package.
    #[test]
    fn the_script_rule_gives_run53_s_lobby_the_minted_script() {
        let Some((_, built, _)) = crate::diff::minted::built_start() else {
            eprintln!("skipping: no install or no run53 lobby dump");
            return;
        };
        let h = script_rule(&built).expect("run53's start serves the rule");
        assert_eq!(scripted_orders(&h), crate::script::script());
    }

    /// **The sixth's files are minted** (item 4566): opt-in by
    /// `RON_SIXTH_DRAFTS=<dir>`, where `row<RRR>.rcx` is the client's idle
    /// recording of the row (`client --record --headless --page-of
    /// <capture> --seat <tribe> --team <a>=<t> --team <b>=<t> --frame 1`):
    /// its header, donor and frame-0 package are the client's. The start
    /// built from that header must give [`script_rule`] the declared
    /// human; the packages are then minted again with
    /// [`scripted_orders`], closing on [`SIXTH_FRAMES`], and written to
    /// `RON_SIXTH_OUT/item4566-row<RRR>-12000.rcx`, never over a file.
    #[test]
    fn the_sixth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SIXTH_DRAFTS"),
            std::env::var_os("RON_SIXTH_OUT"),
        ) else {
            eprintln!("skipping: RON_SIXTH_DRAFTS and RON_SIXTH_OUT name no directories");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, held) in HELD_OUT_SIXTH.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{:03}.rcx", held.row));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            let h = HELD_OUT_SIXTH_HUMANS[k];
            assert_eq!(
                script_rule(&built),
                Ok(h),
                "row {}: the file's start",
                held.row
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            rec.packages =
                crate::recgame::minted_packages(leader, &scripted_orders(&h), SIXTH_FRAMES)
                    .expect("the script mints");
            let path = std::path::Path::new(&out)
                .join(format!("item4566-row{:03}-{SIXTH_FRAMES}.rcx", held.row));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The sixth's files carry the declared seats, team and orders**
    /// (item 4566): each file's active slots are the declared rows', and
    /// its packages are the frame-0 order, [`scripted_orders`] of the
    /// row's human, and the closing package on [`SIXTH_FRAMES`].
    #[test]
    fn the_sixth_s_files_carry_the_declared_seats_team_and_orders() {
        files_carry_the_declared_seats_and_team(&SIXTH);
        for (k, held) in HELD_OUT_SIXTH.iter().enumerate() {
            let (Some(rcx), _) = paths(&SIXTH, k) else {
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            let h = HELD_OUT_SIXTH_HUMANS[k];
            let orders: Vec<_> = rec.packages[1..rec.packages.len() - 1]
                .iter()
                .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
                .collect();
            assert_eq!(orders, scripted_orders(&h), "row {}: the orders", held.row);
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (SIXTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// `rows` of `lobbies_on_disk`, each with `seats[k]` added on the page,
    /// against `table`; `RON_HELD_OUT_PRINT=which` prints the table, each
    /// row's own seats first as a comment.
    fn seated_rows_are_the_table(
        rows: &[usize; 8],
        seats: &[Seated; 8],
        table: &[HeldOut; 8],
        which: &str,
    ) {
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let Some(root) = crate::testenv::install_root() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = crate::lobby::Roster::read(std::path::Path::new(&root)).expect("the roster");
        let lobbies = crate::lobby::lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree())
            .expect("the logs");
        assert_eq!(
            lobbies.len(),
            crate::diff::START_LOBBIES,
            "the rows are of 161"
        );
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == which);
        for (k, &row) in rows.iter().enumerate() {
            let l = &lobbies[row];
            let lobby = crate::lobby::Lobby::parse(&l.block).expect("the row's block");
            let mut c = crate::lobby::Choices::blank();
            for e in crate::lobby::events_for(&lobby, &roster) {
                c.apply(&e, &roster).expect("the row's own lobby");
            }
            assert_eq!(
                c.lobby().partings(&lobby),
                Vec::<String>::new(),
                "row {row}: the page"
            );
            if print {
                println!("    // row {row} as it stands: {:?}", columns(&c.lines()).1);
            }
            let add = &seats[k];
            let own = if add.tribe == NO_SEAT { 3 } else { 2 };
            assert_eq!(c.seats.len(), own, "row {row}: {own} seats as it stands");
            for e in add.events(c.seats.len()) {
                c.apply(&e, &roster)
                    .unwrap_or_else(|why| panic!("row {row}: {e:?} refused: {why}"));
            }
            assert_eq!(c.seats.len(), 3, "row {row}: three seats");
            let teamed: Vec<usize> = (0..3)
                .filter(|&s| c.seats[s].team != crate::lobby::NO_TEAM)
                .collect();
            assert_eq!(teamed, add.mates.to_vec(), "row {row}: one team of two");
            let (info, players, digest) = columns(&c.lines());
            if print {
                println!("    HeldOut {{");
                println!("        row: {row},");
                println!("        capture: {:?},", l.captures[0]);
                println!("        info: {info:?},");
                println!("        players: &[");
                for p in &players {
                    println!("            {p:?},");
                }
                println!("        ],");
                println!("        digest: {digest:#018x},");
                println!("    }},");
                continue;
            }
            let want = &table[k];
            assert_eq!(want.row, row, "the table's row {k}");
            assert_eq!(
                (l.captures[0].as_str(), info.as_str(), players, digest),
                (
                    want.capture,
                    want.info,
                    want.players.iter().map(|s| s.to_string()).collect(),
                    want.digest
                ),
                "row {row}: the lobby the rule named, seated"
            );
        }
    }

    /// `rows` of `lobbies_on_disk` against `table`, column for column;
    /// `RON_HELD_OUT_PRINT=which` (`1` the first battery, `2` the second,
    /// `3` the third, `4` the fourth) prints the table instead.
    fn rows_are_the_table(rows: &[usize; 8], table: &[HeldOut; 8], which: &str) {
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let lobbies = crate::lobby::lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree())
            .expect("the logs");
        assert_eq!(
            lobbies.len(),
            crate::diff::START_LOBBIES,
            "the rows are of 161"
        );
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == which);
        for (k, &row) in rows.iter().enumerate() {
            let l = &lobbies[row];
            let (info, players, digest) = columns(&l.lines);
            if print {
                println!("    HeldOut {{");
                println!("        row: {row},");
                println!("        capture: {:?},", l.captures[0]);
                println!("        info: {info:?},");
                println!("        players: &[");
                for p in &players {
                    println!("            {p:?},");
                }
                println!("        ],");
                println!("        digest: {digest:#018x},");
                println!("    }},");
                continue;
            }
            let want = &table[k];
            assert_eq!(want.row, row, "the table's row {k}");
            assert_eq!(
                (l.captures[0].as_str(), info.as_str(), players, digest),
                (
                    want.capture,
                    want.info,
                    want.players.iter().map(|s| s.to_string()).collect(),
                    want.digest
                ),
                "row {row}: the lobby the rule named"
            );
        }
    }

    /// Where game `k`'s file and take sit: the client's recording under
    /// `~/ron-golden/recordings/`, and `run1700 + k`'s `map-*/rontrace.log`.
    /// **Both are asked of the fixture audit**, the take under `map-0` when
    /// the run's directory holds no map: until the pass of 2026-11-19,
    /// second, a lost recording or a lost run directory filed no request,
    /// so the scores below skipped with `0 missing fixtures` on the gate's
    /// log. Seen with `HOME` pointed at an empty directory: sixteen requests
    /// missing, where the audit had counted none.
    pub(crate) fn paths(
        b: &Battery,
        k: usize,
    ) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let rcx = crate::testenv::experiment(
            &home.join("ron-golden/recordings"),
            &format!("item{}-row{:03}-{}.rcx", b.item, b.table[k].row, b.frames),
        );
        let run = home.join(format!("ron-golden/run{}", b.run + k));
        let map = std::fs::read_dir(&run)
            .ok()
            .and_then(|d| {
                d.filter_map(Result::ok).map(|e| e.path()).find(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
                })
            })
            .unwrap_or_else(|| run.join("map-0"));
        (rcx, crate::testenv::experiment(&map, "rontrace.log"))
    }

    /// **The held-out scores** (item 4413, `docs/RECGAME.md` §10.3): each of
    /// the eight games the original has played, scored by
    /// `checksum::playback` on every state to the take's last, against its
    /// pinned score: [`FirstScore::moved`] where a later fix has moved it,
    /// else the score as found. A game with no take skips, and says so; a
    /// take with no pin fails and prints the score to pin, unless it has no
    /// receipt either (`in_flight`). **What fails is
    /// what the queue books** (item 4598, [`held_verdict`]): the whole
    /// lines and the first parting; the rest of the pin prints as `HELD OUT
    /// DRIFT` and is re-pinned at a booking.
    #[test]
    fn the_held_out_games_score_as_pinned() {
        games_score_as_pinned(&FIRST);
    }

    /// **The second battery's scores** (item 4462, DECISIONS 145 §2):
    /// `HELD_OUT_SECOND[k]` played as `run1730 + k`, held as the first's
    /// are; the found column is the estimate.
    #[test]
    fn the_second_held_out_games_score_as_pinned() {
        games_score_as_pinned(&SECOND);
    }

    /// `HELD_OUT_THIRD[k]` played as `run1743 + k` (item 4487), held as
    /// the first two are.
    #[test]
    fn the_third_held_out_games_score_as_pinned() {
        games_score_as_pinned(&THIRD);
    }

    /// `HELD_OUT_FOURTH[k]` played as `run1760 + k` (item 4510), held as
    /// the first three are.
    #[test]
    fn the_fourth_held_out_games_score_as_pinned() {
        games_score_as_pinned(&FOURTH);
    }

    /// `HELD_OUT_FIFTH[k]` played as `run1773 + k` (item 4527), held as
    /// the first four are.
    #[test]
    fn the_fifth_held_out_games_score_as_pinned() {
        games_score_as_pinned(&FIFTH);
    }

    /// `HELD_OUT_SIXTH[k]` played as `run1788 + k` (item 4566), held as
    /// the first five are, on every state to 12,000.
    #[test]
    fn the_sixth_held_out_games_score_as_pinned() {
        games_score_as_pinned(&SIXTH);
    }

    /// `HELD_OUT_SEVENTH[k]` played as `run1804 + k` (item 4600), held as
    /// the first six are, on every state to 12,000.
    #[test]
    fn the_seventh_held_out_games_score_as_pinned() {
        games_score_as_pinned(&SEVENTH);
    }

    /// The seventh battery's line, from its table alone (item 4600).
    #[test]
    fn the_seventh_held_out_line_reads_as_pinned() {
        line_reads_as_pinned(&SEVENTH);
    }

    /// **The verdict holds the booked numbers and lets the rest drift**
    /// (item 4598, DECISIONS 154 §5), on row 0's pin as found (units first
    /// on 2990, guys on 3157, ten lines whole). Each bend is one a lane
    /// made: a count or a parting past the first parting drifts (item
    /// 4594's row 93 ammo and deaths); a bend on the first parting, a
    /// whole line parting anywhere, or a parted line coming whole fails.
    #[test]
    fn a_held_pin_fails_on_its_whole_lines_and_first_parting_alone() {
        let pin = SCORES[0].as_ref().expect("row 0's pin").found;
        let got = |f: &dyn Fn(&mut Got)| -> (Vec<String>, Vec<String>) {
            let mut g: Got = (pin.states, pin.agreed, pin.first.to_vec(), pin.over);
            f(&mut g);
            held_verdict(&pin, &g)
        };
        let units = 0;
        let ammo = 3;
        let guys = 6;
        assert_eq!(got(&|_| ()), (vec![], vec![]), "the pin against itself");
        // Past the first parting: drift, printed, not failed.
        let (fails, drift) = got(&|g| {
            g.1[guys] -= 7;
            g.2[1].1.0 = 3200;
            g.1[units] += 3;
            g.2[0].1.1 = Some(1);
            g.3 = Some(5000);
        });
        assert!(fails.is_empty(), "past the parting: {fails:?}");
        assert_eq!(drift.len(), 5, "{drift:?}");
        // On the first parting: its state.
        let (fails, _) = got(&|g| g.2[0].1.0 = 2991);
        assert_eq!(fails.len(), 1, "{fails:?}");
        // On the first parting: a second line joins it.
        let (fails, _) = got(&|g| g.2[1].1.0 = 2990);
        assert_eq!(fails.len(), 1, "{fails:?}");
        // A whole line parts past the first parting.
        let (fails, _) = got(&|g| {
            g.1[ammo] -= 1;
            g.2.push(("ammo", (6000, Some(1), 2)));
        });
        assert_eq!(fails.len(), 1, "{fails:?}");
        // A parted line comes whole: guys.
        let (fails, _) = got(&|g| {
            g.1[guys] = g.0;
            g.2.truncate(1);
        });
        assert_eq!(fails.len(), 1, "{fails:?}");
        // The states compared.
        let (fails, _) = got(&|g| g.0 += 1);
        assert!(fails.iter().any(|f| f.starts_with("states")), "{fails:?}");
        // The row comes whole: the whole lines and the parting both move.
        let (fails, _) = got(&|g| {
            g.1 = [g.0; 12];
            g.2.clear();
        });
        assert_eq!(fails.len(), 2, "{fails:?}");
    }

    /// The sixth battery's line, from its table alone (item 4566).
    #[test]
    fn the_sixth_held_out_line_reads_as_pinned() {
        line_reads_as_pinned(&SIXTH);
    }

    /// **A battery a lane has read a parting off is on [`SPENT`]** (the
    /// pass of 2026-11-22, DECISIONS 151 §2). Entry 150 §1 folds a battery
    /// into the headline once it is spent, and the list was the driver's
    /// to extend by hand: items 4534 and 4538 read row 23's leaders and
    /// units off run1781's ranges and the fifth stayed off it for seven
    /// landings, so `Parity:` read 37 of 39 where the rule reads 39 of 47.
    /// A leaf read off a row lands as a test named `row_<N>_s_…` in this
    /// file, so that name is what spends the row's battery. Read off this
    /// file's own source; a row in no battery is a battery this list has
    /// not been told of.
    #[test]
    fn a_battery_with_a_row_s_leaf_test_is_spent() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/diff/held_out.rs");
        let src = std::fs::read_to_string(path).expect("held_out.rs");
        let all: [&Battery; 7] = [&FIRST, &SECOND, &THIRD, &FOURTH, &FIFTH, &SIXTH, &SEVENTH];
        let mut rows = std::collections::BTreeSet::new();
        for line in src.lines() {
            let Some(rest) = line.trim_start().strip_prefix("fn row_") else {
                continue;
            };
            let Some((n, _)) = rest.split_once("_s_") else {
                continue;
            };
            if let Ok(row) = n.parse::<usize>() {
                rows.insert(row);
            }
        }
        assert!(
            rows.len() >= 17,
            "the reader found {} rows with a leaf test; seventeen stood on 2026-11-22",
            rows.len()
        );
        for row in rows {
            let b = all
                .iter()
                .find(|b| b.table.iter().any(|h| h.row == row))
                .unwrap_or_else(|| panic!("row {row} has a leaf test and is in no battery"));
            assert!(
                SPENT.iter().any(|s| s.label == b.label),
                "row {row} has a leaf test, so `{}` is spent (entry 145 §2) and folds \
                 (entry 150 §1): add it to SPENT and write the `Parity:` line",
                b.label
            );
        }
    }

    /// **Row 23's setup claims oil under the colonized limit** (item 4534,
    /// `docs/RECGAME.md` §12.3): run1781 holds every leaders range from
    /// state 0. `Setup::build_game@005ac190:881` runs `World::analyze_map`
    /// after the whole `build_empire` loop, so who=0's own `build_cities`
    /// pass reads region 4's colonized triple (base 44): gi 2 at (2, 43),
    /// raw distance 20, joins its `oil_patches` there, and gi 5 at (16, 42),
    /// raw distance 48, only at line 883's pass under the player triple's
    /// 48. Every leaders range on state 0, ours against theirs, byte for
    /// byte: red on the tree before the fix at range 58, record 0's
    /// `oil_patches`, ours `[5, 2]`.
    #[test]
    fn row_23_s_setup_claims_oil_under_the_colonized_limit_on_run1781_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 1) else {
            eprintln!("skipping: row 23's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1781/map-20"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1781's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 23's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let built = crate::checksum::playback::recording_start(&loaded, &rec);
        assert_eq!(built.sim.frame, 0, "the start, before its first frame");
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record.first_of(-1).expect("state 0's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let ours = built.sim.checksum_leaders();
        let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
        assert_eq!(ours.ranges.len(), theirs.len(), "leaders' ranges on 0");
        for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
            assert_eq!(
                a.bytes, b.bytes,
                "leaders range {k} on 0, record {} {}",
                a.record, a.field
            );
        }
        // Record 0's list by value: gi 2, then gi 5, on both sides.
        let data: Vec<u8> = [2i32, 5].iter().flat_map(|v| v.to_le_bytes()).collect();
        let k = ours
            .ranges
            .iter()
            .position(|r| r.record == 0 && r.field == "oil_patches" && r.bytes.len() == 8)
            .expect("record 0's oil_patches data");
        assert_eq!(theirs[k].bytes, data, "theirs' list");
        assert_eq!(built.sim.ai.ai[0].oil_patches, vec![2, 5]);
        let cell = |gi: usize| built.sim.world.goods()[gi].pos.cell();
        assert_eq!(cell(2), sim::world::Cell::new(2, 43));
        assert_eq!(cell(5), sim::world::Cell::new(16, 42));
        // Region 4: the player triple now, the colonized one before.
        let lim = built
            .sim
            .world
            .territory_limits()
            .expect("Sea Power's limits");
        assert_eq!(built.sim.world.region_of(cell(5)), Some(4));
        assert_eq!(built.sim.world.region_territory_limits(4), Some(lim.player));
        assert_eq!((lim.player[0], lim.colonized[0]), (48, 44));
    }

    /// **Row 23's Fishermen takes Copper's hit points** (item 4538,
    /// `docs/RECGAME.md` §12.6): run1781 holds every units range to 6000.
    /// On 5695 who=2's leader holds Copper (`TypeIndex` 24, `rare` byte 2
    /// bit 2), the mask's change raises `0x4000000`, and `Leader::process`'s
    /// `calc_unit_stats@006cf970` re-runs `Unit::update_hits@0060e930` on
    /// every unit: the Fishermen `2/15` (TI 317, a sea type) takes
    /// `(COPPER_FACTORY_HP + 100) × 170 / 100` = 204. Every units range on
    /// 5694 and 5695, ours against theirs, byte for byte: red on the tree
    /// before the arm at range 957, record 15's `myhits`, ours 170.
    #[test]
    fn row_23_s_fishermen_takes_copper_s_hit_points_on_run1781_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 1) else {
            eprintln!("skipping: row 23's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1781/map-20"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1781's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 23's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, hits, copper) in [(5694, 170i32, false), (5695, 204, true)] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // The Fishermen by name: who=2's record 15, its `type` and `myhits`.
            let k = ours
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, r)| r.record == 15 && r.field == "who..y_internal")
                .find(|(k, _)| theirs[*k].bytes[0] == 2)
                .map(|(k, _)| k)
                .expect("2/15");
            assert_eq!(ours.ranges[k + 1].field, "type");
            assert_eq!(
                &theirs[k + 1].bytes[..],
                &317i32.to_le_bytes(),
                "2/15's TypeIndex"
            );
            assert_eq!(ours.ranges[k + 3].field, "myhits..launch_frames");
            assert_eq!(
                &theirs[k + 3].bytes[..4],
                &hits.to_le_bytes(),
                "theirs' myhits on {state}"
            );
            assert_eq!(
                built.sim.has_rare(2, sim::economy::COPPER),
                copper,
                "who=2's Copper on {state}"
            );
            let boat = built
                .sim
                .units
                .iter()
                .position(|u| u.alive() && u.owner == 2 && u.index == 15)
                .expect("2/15");
            let ty = built.sim.units[boat].ty.expect("its type");
            assert_eq!(built.unit_type_names[ty], "Fishermen");
            assert_eq!(built.sim.tables.unit_types[ty].hits, 170, "the raw type");
        }
    }

    /// **Row 133's computer offers no nuke at an enemy researching the
    /// shield** (item 4575, `docs/AI.md` §158): run1797, the ranges take
    /// of row 133's file. On 956 who=2 (the added computer, team 0 with
    /// the human) rebuilds its make list, and theirs' fourth slot is a Jet
    /// Fighter (TI 295) ×10 at `val` 986,484, no escrow. `create_units@006c40a0`'s
    /// nuke arm counts an enemy only while it neither holds
    /// `MISSILE_DEFENSE_BONUS` nor is `researching(MISSILE_SHIELD)`, and
    /// who=2's one enemy, who=1, has the Missile Shield (`0x243`) queued
    /// at its `1/2005`. Ours counted who=1 and listed an ICBM (TI 316) at
    /// 2,000,000 with an escrow in that slot, and on 958 queued it at
    /// `2/2017` where theirs queued four Jet Fighters at `2/2011`. Every
    /// leaders range on 955 to 958, ours against theirs, byte for byte:
    /// red on the tree before the fix at range 309, record 2,
    /// `make_list[k]`, `t` ours 316, theirs 295.
    #[test]
    fn row_133_s_computer_offers_no_nuke_at_an_enemy_researching_the_shield_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let shield = built
            .sim
            .missile_shield()
            .expect("the tree's Missile Shield");
        for state in 955..=958 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Who=2's fourth make-list slot: range 309, `t`, `val`, `escrow`, `num`.
            assert_eq!(ours.ranges[309].field, "make_list[k]");
            assert_eq!(ours.ranges[309].record, 2);
            let word = |n: usize| {
                i32::from_le_bytes(theirs[309].bytes[4 * n..4 * n + 4].try_into().unwrap())
            };
            let slot = (word(0), word(1), word(2), word(6));
            if (956..=957).contains(&state) {
                assert_eq!(slot, (295, 986_484, 0, 10), "theirs' Jet Fighter entry");
            }
            // Who=2's one enemy researches the shield and holds none.
            assert!(built.sim.is_ally(2, 0) && !built.sim.is_ally(2, 1));
            assert!(
                built.sim.researching(1, shield),
                "who=1's shield on {state}"
            );
            assert!(
                !built.sim.tech[1].tech[shield],
                "who=1 holds no shield on {state}"
            );
        }
    }

    /// **Row 133's computer lists no Bunker in its attacked capital**
    /// (item 4585, `docs/AI.md` §167): run1797, the ranges take of row
    /// 133's file. On 1757 who=2 rebuilds its make list. Its capital's
    /// `city_flags` are `0x405b` on both sides, and bit `0x8`
    /// (`ever_attacked`) spares a tower's value the arm's halving
    /// (`0x6c390f`). The Bunker (TI 442) is worth 13,500,000 there, and
    /// `check_income`'s 256 × that wraps negative, so theirs lists none:
    /// slot 2 is TI 273 at 6,478,056 and slot 8 the Market (TI 436) at
    /// 5,610,000 in its second city. Ours halved the Bunker to 6,750,000
    /// and listed it in slots 2 and 8. Every leaders range on 1756 and 1757,
    /// ours against theirs, byte for byte: red on the tree before the fix
    /// at range 308, record 2, `make_list[k]`, `t` ours 442, theirs 273.
    #[test]
    fn row_133_s_computer_lists_no_bunker_in_its_attacked_capital_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 1756..=1757 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Who=2's capital: attacked, its flags the same on both sides.
            let cities = built.sim.checksum_cities();
            let flags = cities
                .ranges
                .iter()
                .find(|r| r.record == 2 && r.field == "city_flags")
                .expect("who=2's capital");
            assert_eq!(
                u16::from_le_bytes([flags.bytes[0], flags.bytes[1]]),
                0x405b,
                "the capital's flags on {state}"
            );
            if state == 1757 {
                let word = |k: usize, n: usize| {
                    i32::from_le_bytes(theirs[k].bytes[4 * n..4 * n + 4].try_into().unwrap())
                };
                assert_eq!(ours.ranges[308].field, "make_list[k]");
                assert_eq!(ours.ranges[308].record, 2);
                assert_eq!(
                    (word(308, 0), word(308, 1)),
                    (273, 6_478_056),
                    "theirs' slot 2"
                );
                assert_eq!(
                    (word(314, 0), word(314, 1), word(314, 3)),
                    (436, 5_610_000, 1),
                    "theirs' slot 8, the Market in the second city"
                );
            }
        }
    }

    /// **Row 133's computer calls a citizen to repair its capital**
    /// (item 4594, `docs/AI.md` §80.2 H12): run1797, the ranges take of
    /// row 133's file. who=2's capital `2/2000` (a Major City) carries
    /// damage 5,949, past half its hits, with its city's `no_heal` clear
    /// and no enemy within `0xc00`. On frame 1904, `(1904 + 2000) & 63 ==
    /// 0`, `Build::process@0061edf0`'s repair recruit (`61fe00`..`61feed`)
    /// gives the nearest not-busy citizen, `2/72` (TI 0x32) walking to its
    /// Oil Well `2/2008`, a `QUEUE_NEW` repair of the capital. Ours had no
    /// such arm: on 1905 units range 3966 (record 72) held ours' `MOVE_TO`
    /// and `GATHER` against theirs' one `REPAIR` (13) of `2/2000`, builds
    /// range 2061 held `2/2008`'s `gather_down` 72 against −1, and leaders
    /// range 265 who=2's `flags` byte 3 0x00 against 0x02 (the economy's
    /// dirty bit the killed gather raises). Every units, builds and leaders
    /// range on 1904 and 1905, ours against theirs, byte for byte.
    #[test]
    fn row_133_s_computer_calls_a_citizen_to_repair_its_capital_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 1904..=1905 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, name) in [(0usize, "units"), (1, "builds"), (7, "leaders")] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            let u = (0..built.sim.units.len())
                .find(|&u| built.sim.units[u].owner == 2 && built.sim.units[u].index == 72)
                .expect("2/72");
            let capital = built.sim.building_by_o(2, 2000).expect("2/2000");
            let bd = &built.sim.buildings[capital];
            assert!(
                bd.damage > bd.hits_now() / 2,
                "past half its hits on {state}"
            );
            let repairs = built.sim.units[u]
                .orders
                .iter()
                .any(|o| matches!(o.body, sim::orders::Body::Repair(b) if b == capital));
            assert_eq!(
                repairs,
                state == 1905,
                "2/72 repairs the capital on {state}"
            );
        }
    }

    /// **Row 133's repair recruit walks under a move order** (item 4597):
    /// run1797 again. On 1905 `2/72` holds the capital's `REPAIR`; on 1906
    /// `Unit::do_repair` swarms it to the site through
    /// `Group::action_swarm_around@0070fbe0`, whose approach class
    /// `local_40` is 1 (`MOVE_TO`) unless the order is `BUILD_AT` for a
    /// computer (`:115`). Ours walked it under `EXPLORE_TO`: units range
    /// 3967, record 72, `order.type` ours 3, theirs 1. Every units range on
    /// 1905 and 1906, ours against theirs, byte for byte, and `2/72`'s
    /// head on 1906 a `MOVE_TO` ahead of the repair.
    #[test]
    fn row_133_s_repair_recruit_walks_under_a_move_order_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 1905..=1906 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("the units line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
        let u = (0..built.sim.units.len())
            .find(|&u| built.sim.units[u].owner == 2 && built.sim.units[u].index == 72)
            .expect("2/72");
        let capital = built.sim.building_by_o(2, 2000).expect("2/2000");
        let orders = &built.sim.units[u].orders;
        assert!(
            matches!(
                orders.front().map(|o| &o.body),
                Some(sim::orders::Body::Move(m)) if m.kind == sim::orders::MoveKind::MoveTo
            ),
            "2/72's head on 1906 is a MOVE_TO: {orders:?}"
        );
        assert!(
            orders
                .iter()
                .any(|o| matches!(o.body, sim::orders::Body::Repair(b) if b == capital)),
            "2/72 still repairs the capital on 1906"
        );
    }

    /// **Row 133's orphan check walks the sites by object number** (item
    /// 4610, `docs/RECGAME.md` §13.5): run1797's ranges. On 2350 who=2 has
    /// two unbuilt sites with no builder, `2/2003` (uid 112, started) and
    /// `2/2033` (uid 69, which sits in an earlier slot of ours), and one idle
    /// citizen, `2/11`. `check_orphaned_buildings@006c9f20` walks
    /// `objects +0x1ec`'s list from `obj_base`, so 2003 takes the citizen and
    /// 2033 takes `build_masks | 0x2000`. Ours walked slots: units range
    /// 3699, record 11, `x` ours 10632, theirs 10608 on 2351; builds range
    /// 2085, `build_masks` ours 8584, theirs 392; group 132's `facing` ours
    /// 1, theirs 0. Every units, builds, groups and guys range on 2350 and
    /// 2351, byte for byte, and `2/11` building 2003 on 2351.
    #[test]
    fn row_133_s_orphan_check_walks_its_sites_by_object_number_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2350..=2351 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 2350 {
                let started = built.sim.building_by_o(2, 2003).expect("2/2003");
                let fresh = built.sim.building_by_o(2, 2033).expect("2/2033");
                assert!(
                    fresh < started,
                    "2/2033 sits before 2/2003 in our slots: {fresh} against {started}"
                );
                assert!(!built.sim.buildings[started].active && !built.sim.buildings[fresh].active);
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0usize, "units"), (1, "builds"), (5, "groups"), (6, "guys")] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
        let u = built.sim.unit_by_o(2, 11).expect("2/11");
        let started = built.sim.building_by_o(2, 2003).expect("2/2003");
        let fresh = built.sim.building_by_o(2, 2033).expect("2/2033");
        assert!(
            built.sim.units[u]
                .orders
                .iter()
                .any(|o| matches!(o.body, sim::orders::Body::Build(b) if b == started)),
            "2/11 builds 2/2003 on 2351: {:?}",
            built.sim.units[u].orders
        );
        assert!(built.sim.buildings[fresh].no_builder && !built.sim.buildings[started].no_builder);
    }

    /// **Row 133's new city sweeps its buildings by object number** (item
    /// 4620, `docs/RECGAME.md` §13.5): run1797's ranges. who=2's Village
    /// `2/2026` finishes on 2370, and `City::find_buildings@007384c0` walks
    /// each leader's `+0x1ec` list from `obj_base`, so the site `2/2007`
    /// (slot 92 of ours, a reused number) joins before the Oil Well
    /// `2/2008` (slot 28). Ours walked slots: builds range 2661, record
    /// 2026, `city_down` ours 2008, theirs 2007. Every builds range on 2369
    /// and 2370, byte for byte, and the chain 2026, 2007, 2008 on 2370.
    #[test]
    fn row_133_s_new_city_sweeps_its_buildings_by_object_number_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2369..=2370 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let village = built.sim.building_by_o(2, 2026).expect("2/2026");
            let well = built.sim.building_by_o(2, 2008).expect("2/2008");
            let silo = built.sim.building_by_o(2, 2007).expect("2/2007");
            if state == 2369 {
                assert!(
                    well < silo,
                    "2/2008 sits before 2/2007 in our slots: {well} against {silo}"
                );
                assert!(!built.sim.buildings[village].active);
                assert!(built.sim.buildings[well].city.is_none());
                assert!(built.sim.buildings[silo].city.is_none());
            } else {
                let c = built.sim.buildings[village].city.expect("2/2026's city");
                assert_eq!(
                    built.sim.city_chain(c),
                    vec![village, silo, well],
                    "2/2026's chain on 2370"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[1].as_ref().expect("the builds line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "builds' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "builds range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 133's SAM flies its rockets on their splines** (item 4604,
    /// `docs/RECGAME.md` §13.5): run1797's ranges. On 2198 who=2's SAM
    /// `2/2027` launches its first SAM Rocket (`missile="1"`) at who=1's
    /// `71`: theirs from node 0's (9079, 27270, 688) on a `calc_from_dir`
    /// spline (traj 2, `depth` 20, the polygon over `unit_move_speed ×
    /// 0x96`), ours from the building's (9024, 27264, 479) on a straight
    /// line. Every ammo range on 2197 to 2227, ours against theirs, byte
    /// for byte: two swings of three rockets, from nodes 0, 1 and 2, and
    /// their re-plans.
    #[test]
    fn row_133_s_sam_flies_its_rockets_on_their_splines_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let mut launches = std::collections::BTreeSet::new();
        for state in 2197..=2227 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[3].as_ref().expect("the ammo line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "ammo range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            let sam = built.sim.building_by_o(2, 2027).expect("2/2027");
            for p in &built.sim.combat.projectiles {
                if p.shooter == sim::combat::Obj::Building(sam) {
                    assert!(p.spline.is_some(), "a SAM Rocket flies a spline");
                    launches.insert((p.launch.x, p.launch.y, p.sz));
                }
            }
        }
        assert_eq!(
            launches.into_iter().collect::<Vec<_>>(),
            vec![(9017, 27209, 688), (9040, 27248, 702), (9079, 27270, 688)],
            "its three nodes"
        );
    }

    /// **Row 133's AA unit marks the Special Forces jamming it** (item
    /// 4666, `docs/COMBAT.md` §8.6): run1797's ranges, the row's units
    /// parting on 2566 (range 4407, record 22, `unit_masks2` ours `0x4080`,
    /// theirs `0x4088`). who=1's AA unit `1/75` (TI 284, land, `ANTI_AIR`)
    /// stands 2,054 from who=2's Special Forces `2/22` (TI 77, specials
    /// slot 2), inside the reach of 2,304; its sixteen-frame phase falls on
    /// 2565, and `Unit::process`'s anti-air arm marks the jammer. Every
    /// units range on 2565 to 2567, ours against theirs, byte for byte, and
    /// the mark.
    #[test]
    fn row_133_s_aa_unit_marks_the_special_forces_jamming_it_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2565..=2567 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("the units line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            if state == 2566 {
                let sf = built.sim.unit_by_o(2, 22).expect("2/22");
                assert_eq!(
                    built.sim.units[sf].unit_masks2, 0x4088,
                    "2/22's unit_masks2 on 2566"
                );
            }
        }
    }

    /// **Row 133's MLRS drops its chase** (item 4786, `docs/RECGAME.md`
    /// §13.5): run1797's ranges, the row's units parting on 4892 (range
    /// 4793, record 171, `orders.count` ours 1, theirs 0). who=1's MLRS
    /// `1/171` (TI 273) holds an `ATTACK` on who=2's Armored Cavalry `2/21`
    /// (TI 220, uid 53). Every units range on 4891 to 4894, byte for byte.
    #[test]
    fn row_133_s_mlrs_drops_its_chase_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4891..=4894 {
            while built.sim.frame < state {
                crate::diff::harness::debug_watch(&built, built.sim.frame);
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            crate::diff::harness::debug_watch(&built, built.sim.frame);
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("the units line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 133's Spy bribes from its army's turn** (item 4675,
    /// `docs/RECGAME.md` §13.5): run1797's ranges, the row's units parting
    /// on 3479 at units range 8883, record 84 — who=2's Spy `2/84` (TI 58),
    /// a member of army 0, under its group's `GROUP_ATTACK_TO`. The draw
    /// stream agrees on 3478, 332 draws a side; theirs' Spy stands and
    /// takes `mana_burn` 1000, `cavarch` `1/87` (who=1's Assault Infantry,
    /// TI 104) and three orders, a `MOVE_TO` to (12888, 25896) over a
    /// `CAST_SPELL` 0x275 (Bribe) on `1/87` over the group's order:
    /// `Army::use_spies`' `think_spellcaster`, cloaked, finds `1/87` within
    /// five Bribe ranges, and `do_cast` closes on it. Every units range on
    /// 3479 and 3480, byte for byte.
    #[test]
    fn row_133_s_spy_bribes_an_enemy_infantryman_from_its_army_s_turn_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3478 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let spy = built.sim.unit_by_o(2, 84).expect("2/84");
        let target = built.sim.unit_by_o(1, 87).expect("1/87");
        assert_eq!(built.sim.units[spy].type_index, 58, "2/84 is the Spy");
        assert_eq!(
            built.sim.units[target].type_index, 104,
            "1/87 the Assault Infantry"
        );
        assert_eq!(
            built.sim.units[spy].orders.len(),
            1,
            "2/84 entering 3478: the group's order"
        );
        for state in [3479, 3480] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            if state == 3479 {
                let u = &built.sim.units[spy];
                assert_eq!(u.mana_burn, 1000, "the Bribe's mana, paid");
                let orders: Vec<_> = u.orders.iter().collect();
                assert_eq!(orders.len(), 3, "2/84's orders on 3479");
                assert!(
                    matches!(
                        &orders[1].body,
                        sim::orders::Body::Cast(c)
                            if c.spell == 0x275
                                && c.target == Some(sim::combat::Obj::Unit(target))
                    ),
                    "a Bribe of 1/87 under the approach: {:?}",
                    orders[1]
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("the units line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 133's General bleeds on hostile ground** (item 4679,
    /// `docs/ATTRITION.md` check 8): run1797's ranges, the row's units
    /// parting on 3562 at units range 3218, record 119 — who=1's General
    /// `1/119` (TI 54, land), whose phase `3561 + 119` is a refresh. The
    /// draw stream agrees on 3561, 28 draws a side; theirs' General takes
    /// `attrition` 48 and `unit_masks | 0x80` (0x40008 → 0x40088), ours
    /// nothing: `process_attrition`'s kind block asks `is_hero`, the
    /// type's `unit_flags2 & 0x20` (`is(GENERAL)`), which skips the
    /// zero-attack exemption a General would otherwise take. Every units
    /// range on 3562 and 3563, byte for byte.
    #[test]
    fn row_133_s_general_bleeds_on_hostile_ground_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3561 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let general = built.sim.unit_by_o(1, 119).expect("1/119");
        assert_eq!(
            built.sim.units[general].type_index, 54,
            "1/119 is the General"
        );
        assert_eq!(built.sim.units[general].attrition, 0, "1/119 entering 3561");
        for state in [3562, 3563] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            assert_eq!(
                built.sim.units[general].attrition, 48,
                "1/119's period on {state}"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("the units line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 108's probe marks the human's Farm seen before it attacks**
    /// (item 4616, `docs/RECGAME.md` §14.5): on run1849's state 7421 the
    /// computer's army sends a group of six (`1/16`..`18`, `1/42`..`44`,
    /// group 65) at the human's first Farm `0/2007` (TI 417, uid 21) when
    /// the human holds no soldiers, and `Army::find_target@006f69b0:1181`
    /// ors the prober into the Farm's `ever_seen` (`BuildData +0x62`)
    /// before `Group::action_attack`, whose `is_seen` then answers 1: each
    /// member takes an ATTACK on the Farm, not a move to its point. Every
    /// range of every line on 7421, ours against theirs, byte for byte.
    /// Red without the write (`tools/mutate.py`) on both rows, at the
    /// Farm's `ever_seen` on the probe state, ours 1 and theirs 3.
    #[test]
    fn row_108_s_probe_marks_the_farm_seen_before_it_attacks_on_run1849() {
        probe_marks_the_farm_seen(&SEVENTH, 5, "run1849/map-7", 7421, 21);
    }

    /// The same probe on row 13 (item 4616): run1850's state 7675, the six
    /// `1/26`..`28` and `1/38`..`40` (group 66) at `0/2007` (uid 13).
    #[test]
    fn row_13_s_probe_marks_the_farm_seen_before_it_attacks_on_run1850() {
        probe_marks_the_farm_seen(&SIXTH, 0, "run1850/map-8", 7675, 13);
    }

    /// Plays game `k` of `b` to `state`, holds the human's Farm `0/2007`
    /// (uid `uid`) seen by both leaders on it and not before, and every
    /// line's ranges on it against the take under `~/ron-golden/<run>`.
    fn probe_marks_the_farm_seen(b: &Battery, k: usize, run: &str, state: i64, uid: u16) {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(b, k) else {
            eprintln!("skipping: row {}'s recording is missing", b.table[k].row);
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden").join(run), "rontrace.ranges")
        else {
            eprintln!("skipping: {run}'s ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the row's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < state - 1 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let farm = built.sim.building_by_o(0, 2007).expect("0/2007");
        assert_eq!(built.sim.buildings[farm].uid, uid, "0/2007's uid");
        assert_eq!(
            built.sim.buildings[farm].ever_seen, 1,
            "0/2007 entering {state}"
        );
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        assert_eq!(built.sim.frame, state);
        assert_eq!(
            built.sim.buildings[farm].ever_seen, 3,
            "0/2007 on {state}: the prober's bit"
        );
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record.first_of(state - 1).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        for (line, ours) in lines.iter().enumerate() {
            let Some(ours) = ours else {
                continue;
            };
            let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == line).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "line {line}'s ranges on {state}"
            );
            for (i, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "line {line} range {i} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 133's Citizen comes out at the ground under its spot** (item
    /// 4684, `docs/RECGAME.md` §13.5): run1797's ranges, the row's units
    /// parting on 3613 (units range 6687, record 3, `z` ours 661, theirs
    /// 770). who=2's Citizen `2/3` (TI 50) stands in `2/2018` through 3612
    /// with a height a terraform held at 661, and comes out on 3613 at
    /// (19320, 29496): `Unit::come_out@00617c10` and its `set_new_location`
    /// store the ground at the spot's tile. Every units range on 3613 and
    /// 3614.
    #[test]
    fn row_133_s_citizen_comes_out_at_the_ground_under_its_spot_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3612 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let citizen = built.sim.unit_by_o(2, 3).expect("2/3");
        assert_eq!(built.sim.units[citizen].type_index, 50, "2/3 is a Citizen");
        assert!(
            built.sim.units[citizen].inside.is_some(),
            "2/3 inside on 3612"
        );
        assert_eq!(
            built.sim.units[citizen].z_held,
            Some(661),
            "2/3's held height"
        );
        for state in [3613, 3614] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            let u = &built.sim.units[citizen];
            assert!(u.on_map, "2/3 out on {state}");
            assert_eq!((u.pos.x, u.pos.y), (19320, 29496), "2/3's spot on {state}");
            assert_eq!(u.z_held, None, "2/3's height is the ground's on {state}");
            assert_eq!(
                built.sim.world.object_z(u.pos.tile()),
                770,
                "the ground at the spot"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("the units line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 133's captured city keeps the border pass's near mark** (item
    /// 4686): run1797's ranges, the row's cities parting on 3619 (range 59,
    /// record 12, `city_flags` ours 0x010f, theirs 0x110f). who=1 takes the
    /// city on 3619 and its new record is 12; `City::capture@00736c40:86`
    /// writes the new flags as the old's `& 0xf13f`, which keeps `0x1000`,
    /// a mark this crate held on the loser's half of the record. City 12
    /// is unassimilated, so its own cells' winner is `-2` and the pass
    /// cannot mark it again. Every cities range on 3619 and 3620.
    #[test]
    fn row_133_s_captured_city_keeps_the_near_border_mark_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3618 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        assert_eq!(built.sim.cities.cities.len(), 12, "no city 12 on 3618");
        for state in [3619, 3620] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            let city = &built.sim.cities.cities[12];
            assert!(city.alive && city.owner == 1, "who=1's city 12 on {state}");
            assert!(city.unassimilated, "taken, not founded");
            assert!(
                built.sim.ai.ai[1].city_ai[12].near_border,
                "0x1000 came across on {state}"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[8].as_ref().expect("the cities line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 8).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "cities' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "cities range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 133's army is not hurried by Citizens** (item 4691,
    /// `docs/ARMY.md` §13): run1797's ranges, the row's units, guys and
    /// world parting on 3620 (units range 1530, record 54, the Supply Wagon
    /// `1/54`, TI 63, `x`, `y` ours 19944, 25627, theirs 19964, 25632).
    /// who=1 takes city 12 on 3619, and army 0's target follows it to the
    /// new centre `1/2067`, hurried. On 3620 the army's `find_muster_spot`
    /// walks the damaged centre, under attack, for a `FILTER_COMBAT` enemy
    /// within `0x900`: three of who=2's Citizens stand there, with an
    /// attack and no combat role (`0067debf`), so the original finds none
    /// and leaves `hurry` 0, and the army's move stables no wagon, siege or
    /// general in the city (`docs/GROUPS.md` §6.5). Every units, guys and
    /// world range on 3620 and 3621.
    #[test]
    fn row_133_s_army_is_not_hurried_by_citizens_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3619 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        // State 3619: the army hurried at the new centre, and who=2's three
        // Citizens inside `0x900` of it, each with an attack.
        let centre = built.sim.cities.cities[12].building;
        assert_eq!(built.sim.buildings[centre].owner, 1, "who=1's city 12");
        assert_eq!(built.sim.buildings[centre].index, 2067, "the centre 1/2067");
        let army = &built.sim.ai.armies[1].list[0];
        assert_eq!(
            army.target,
            Some(sim::combat::Obj::Building(centre)),
            "army 0 follows the city"
        );
        assert_ne!(army.status & 0x80, 0, "hurried by the capture");
        let at = built.sim.buildings[centre].pos;
        for o in [3, 40, 83] {
            let u = built.sim.unit_by_o(2, o).expect("who=2's Citizen");
            let unit = &built.sim.units[u];
            assert_eq!(unit.type_index, 50, "2/{o} is a Citizen");
            let d = sim::world::vector_dist((unit.pos.x - at.x).abs(), (unit.pos.y - at.y).abs());
            assert!(d <= 0x900, "2/{o} is inside the search");
            assert_ne!(built.sim.attack_of(sim::combat::Obj::Unit(u)), 0);
        }
        for state in [3620, 3621] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            assert_eq!(
                built.sim.ai.armies[1].list[0].hurry, 0,
                "no hurry on {state}"
            );
            let wagon = built.sim.unit_by_o(1, 54).expect("the Supply Wagon");
            assert!(
                !built.sim.units[wagon]
                    .orders
                    .iter()
                    .any(|o| matches!(o.body, sim::orders::Body::Garrison { .. })),
                "1/54 is not stabled on {state}"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, name) in [(0, "units"), (6, "guys"), (11, "world")] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 133's Merchant is not kept off a good by Citizens** (item
    /// 4719, `docs/MERCHANT.md` §2.2): run1797's ranges, the row's leaders
    /// and units parting on 3628 (leaders range 189, record 1,
    /// `new_rares`; units range 4782, record 156, `order.move`). who=1's
    /// Merchant `1/156`, TI 61, scores its `new_rares` on 3628, and good 25
    /// leads the list's live entries. who=2's Citizens `2/3`, `2/40` and
    /// `2/83`, TI 50, stand inside `0xc00` of the good's cell with an
    /// attack and no combat role, so `FILTER_COMBAT` (`0067debf`) refuses
    /// none, and the Merchant takes good 25 where this crate took good 19:
    /// the pick goes to the back of the list and the move order goes to
    /// it. Every leaders and units range on 3628 and 3629.
    #[test]
    fn row_133_s_merchant_is_not_kept_off_a_good_by_citizens_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3627 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        // State 3627: the list, the packed Merchant, and the three Citizens
        // inside the enemy search around good 25's cell, each with an attack.
        assert_eq!(
            built.sim.ai.ai[1].new_rares,
            vec![15, 25, 30, 20, 16, 23, 29, 32, 21, 19, 24, 27, 31],
            "who=1's new_rares on 3627"
        );
        let merchant = built.sim.unit_by_o(1, 156).expect("the Merchant");
        assert_eq!(
            built.sim.units[merchant].type_index, 61,
            "1/156 is a Merchant"
        );
        assert!(built.sim.units[merchant].combat.packed, "1/156 is packed");
        let good = built.sim.world.goods()[25];
        let c = good.pos.cell();
        let at = sim::Pos::new(c.x * 0x300 + 0x180, c.y * 0x300 + 0x180);
        for o in [3, 40, 83] {
            let u = built.sim.unit_by_o(2, o).expect("who=2's Citizen");
            let unit = &built.sim.units[u];
            assert_eq!(unit.type_index, 50, "2/{o} is a Citizen");
            let d = sim::world::vector_dist(unit.pos.x - at.x, unit.pos.y - at.y);
            assert!(d <= 0xc00, "2/{o} is inside the enemy search");
            assert_ne!(built.sim.attack_of(sim::combat::Obj::Unit(u)), 0);
        }
        for state in [3628, 3629] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            assert_eq!(
                built.sim.ai.ai[1].new_rares.last(),
                Some(&25),
                "good 25 rotated to the back on {state}"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, name) in [(0, "units"), (7, "leaders")] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 133's Spy marks itself as it bribes** (item 4728,
    /// `docs/COMBAT.md` §90): run1797's ranges, the row's units parting
    /// on 3690 (record 84, `flags` ours `0x01`, theirs `0x81`;
    /// `unit_masks2` ours 0, theirs `0x60`). who=2's Spy `2/84` (TI 58,
    /// land) stands in range of who=1's Assault Infantry `1/86` (TI 104)
    /// with a Bribe (`0x275`) at its head, and on 3690 makes its first
    /// in-range step (`spell_time` 0 -> 1). `Unit::do_cast@005ebfe0`
    /// raises `flags |= 0x80` for a targeted spell on another player's
    /// object and `unit_masks2 |= 0x60` for a Bribe; this crate wrote
    /// neither. Every range of every line on 3690 and 3691.
    #[test]
    fn row_133_s_spy_marks_itself_as_it_bribes_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3689 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        // Entering 3690: the Spy with its Bribe on the infantryman at its
        // head, unmarked, and not yet counting.
        let spy = built.sim.unit_by_o(2, 84).expect("the Spy");
        assert_eq!(built.sim.units[spy].type_index, 58, "2/84 is a Spy");
        let victim = built.sim.unit_by_o(1, 86).expect("the infantryman");
        assert_eq!(
            built.sim.units[victim].type_index, 104,
            "1/86 is an Assault Infantry"
        );
        match built.sim.units[spy].orders.front().map(|o| &o.body) {
            Some(sim::orders::Body::Cast(c)) => {
                assert_eq!(c.spell, sim::ids::spell::BRIBE, "2/84's head cast");
                assert_eq!(c.target, Some(sim::combat::Obj::Unit(victim)), "its target");
            }
            other => panic!("2/84's head order is a cast, got {other:?}"),
        }
        assert_eq!(built.sim.units[spy].spell_time, 0, "2/84 has not begun");
        assert!(
            !built.sim.units[spy].attacking,
            "2/84 unmarked entering 3690"
        );
        assert_eq!(built.sim.units[spy].unit_masks2 & 0x60, 0);
        for state in [3690, 3691] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            if state == 3690 {
                assert_eq!(built.sim.units[spy].spell_time, 1, "the first step");
                assert!(built.sim.units[spy].attacking, "2/84 flags 0x80 on 3690");
                assert_eq!(
                    built.sim.units[spy].unit_masks2 & 0x60,
                    0x60,
                    "2/84 unit_masks2 0x60 on 3690"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, ours) in lines.iter().enumerate() {
                let Some(ours) = ours.as_ref() else {
                    continue;
                };
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 133's bribed infantry keep the old squad's marks** (item 4735,
    /// `docs/COMBAT.md` §91): run1797's ranges, the row's units parting on
    /// 3739. who=2's Spy `2/84` finishes its Bribe on 3738 and who=1's
    /// Iroquois-held Assault Infantry `1/86` (TI 104) is re-born as `2/122`..
    /// `124`. `Unit::swap_team@006118d0` copies `unit_masks` but the AI bit
    /// and `flags` but `0x40`: the attrition mark without its period,
    /// `blown` and `fought`, and `cant_reach` on the figures. The copied
    /// `blown` keeps the Iroquois heal (`IROQUOIS_HEAL_RATE` 5) off the new
    /// captain the same frame, where ours healed it: record 122 `damage`
    /// ours 1, theirs 2, `healing` ours 5, theirs 0, `damage_frac` ours 0,
    /// theirs 4; records 123 and 124 `flags` ours 0x01, theirs 0x11;
    /// `unit_masks` ours 0x0c, theirs 0x108c above the bits shared. Every
    /// range of every line on 3739 and 3740.
    #[test]
    fn row_133_s_bribed_infantry_keep_the_old_squad_s_marks_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3738 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let victim = built.sim.unit_by_o(1, 86).expect("the infantryman");
        assert_eq!(
            built.sim.units[victim].type_index, 104,
            "1/86 is an Assault Infantry"
        );
        assert!(built.sim.unit_by_o(2, 122).is_none(), "2/122 not yet born");
        for state in [3739, 3740] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            if state == 3739 {
                let c = built.sim.unit_by_o(2, 122).expect("the bribed captain");
                let u = &built.sim.units[c];
                assert_eq!(u.type_index, 104, "2/122 is an Assault Infantry");
                assert!(u.attrition_mark && u.attrition == 0, "the mark, no period");
                assert!(u.blown && u.fought, "unit_masks 0x11000 copied");
                assert_eq!(
                    (u.max_health - u.health, u.damage_frac, u.healing),
                    (2, 4, 0),
                    "2/122 unhealed: damage 2, frac 4, healing 0"
                );
                let m = built.sim.unit_by_o(2, 123).expect("a bribed figure");
                assert!(built.sim.units[m].cant_reach, "2/123 flags 0x10");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, ours) in lines.iter().enumerate() {
                let Some(ours) = ours.as_ref() else {
                    continue;
                };
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 133's Jet Fighter banks away from the helicopter under its
    /// nose** (item 4740, `docs/ORDERS.md` §34.6): run1797's ranges, the
    /// row's guys and units parting on 3790 (units range 11401, record 116,
    /// the Jet Fighter's `y`; guys range 2409). who=2's Jet Fighter `2/116`
    /// (TI 295, air) strikes who=1's Attack Helicopter `1/34` (TI 311,
    /// air) and closes to 106 of it, 7.6° off its nose, inside
    /// `min_range · 0xc0`. `do_air_physics`'s `local_20` is then 1, and
    /// `bank_aircraft` takes it as its turn's sign in place of the sign of
    /// `des − heading`. Theirs banks right, away from the helicopter: bank
    /// ours +10.0, theirs −10.0 (`0xc1200000`); heading ours `0x3d4efa50`,
    /// theirs `0x3e0505b0`; `y` ours 29507, theirs 29508. Every range of
    /// every line on 3790 and 3791.
    #[test]
    fn row_133_s_jet_fighter_banks_away_from_the_helicopter_under_its_nose_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3789 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        // Entering 3789: the fighter level, on its strike at the helicopter.
        let jet = built.sim.unit_by_o(2, 116).expect("the Jet Fighter");
        let heli = built.sim.unit_by_o(1, 34).expect("the Attack Helicopter");
        assert_eq!(
            built.sim.units[jet].type_index, 295,
            "2/116 is a Jet Fighter"
        );
        assert_eq!(
            built.sim.units[heli].type_index, 311,
            "1/34 is an Attack Helicopter"
        );
        assert_eq!(
            built.sim.units[jet].movement.heading.0, 0x3daa_0000,
            "2/116's heading entering 3789"
        );
        assert!(built.sim.units[jet].airframe.bank.is_zero(), "2/116 level");
        match built.sim.units[jet].orders.front().map(|o| o.body) {
            Some(sim::orders::Body::Strafe(sf)) => assert_eq!(
                sf.target,
                Some(sim::combat::Obj::Unit(heli)),
                "2/116 strikes 1/34"
            ),
            other => panic!("2/116's front order is a strike, not {other:?}"),
        }
        for state in [3790, 3791] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            if state == 3790 {
                let u = &built.sim.units[jet];
                assert_eq!(
                    (u.movement.heading.0 as u32, u.airframe.bank.bits()),
                    (0x3e05_05b0, 0xc120_0000),
                    "2/116 banks −10 and turns right, away from 1/34"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, ours) in lines.iter().enumerate() {
                let Some(ours) = ours.as_ref() else {
                    continue;
                };
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 133's building fires from its own height** (item 4755,
    /// `docs/COMBAT.md` §46.1): run1797's ranges, the row's ammo parting
    /// on 4032 (range 53, record 2, words `sz` and `v1z`). who=1's
    /// building `1/2021` looses a round at who=2's `2/17` on 4031.
    /// `Object::fire_ammo@0064c8b0:147` launches it from the building's
    /// own `z` (`ObjectData +0xc`, frozen at placement) plus 250: 591 + 250
    /// = 841, `v1z` 11.9375. Ours took the tile under its centre, now 584:
    /// 834, `v1z` 12.6375. Every range of every line on 4032 and 4033.
    #[test]
    fn row_133_s_building_fires_from_its_own_height_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 4031 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let b = built
            .sim
            .building_by_o(1, 2021)
            .expect("who=1's building 2021");
        let bd = &built.sim.buildings[b];
        assert_eq!(
            (bd.z, built.sim.world.tile_z(bd.pos.tile())),
            (591, 584),
            "the building stands at its placement height over a tile since moved"
        );
        for state in [4032, 4033] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            if state == 4032 {
                let me = sim::combat::Obj::Building(b);
                let p = built
                    .sim
                    .combat
                    .projectiles
                    .iter()
                    .find(|p| p.shooter == me && p.cur_time == 1)
                    .expect("1/2021's round of 4031");
                assert_eq!(p.sz, 841, "591 + 0xfa, the stored z");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, ours) in lines.iter().enumerate() {
                let Some(ours) = ours.as_ref() else {
                    continue;
                };
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **The pivots bear on a target slot off the map** (item 4762,
    /// `docs/RECGAME.md` §13.5): run1797. who=2's AA gun `2/56` (TI 284,
    /// `AAMISSILE`, land) holds `cavarch_o` 36, who=1's Transport
    /// Helicopter (TI 311, uid 69); on 4075 the number goes to a MIG (TI
    /// 299, uid 319) parked off the map. On 4089 the gun's attack order
    /// ends and its move step aims every figure at the slot.
    /// `Guy::set_all_pivots@005d8bc0`'s gone test reads `ObjectData +0x8 &
    /// 1` alone, so theirs bears on the MIG: `cavarch_o` 36, the turret at
    /// its desired −1338703872, `node_flags` 15. Ours asked `is_on_map`
    /// too, dropped it (−1) and turned the turret for the bow. Every range
    /// of every line on 4089.
    #[test]
    fn row_133_s_aa_gun_bears_on_a_target_slot_off_the_map_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 4088 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let gun = built.sim.unit_by_o(2, 56).expect("the AA gun 2/56");
        assert_eq!(built.sim.units[gun].type_index, 284, "an AAMISSILE");
        assert_eq!(built.sim.cavarch_o(gun), 36, "it holds 1/36 entering 4089");
        let mig = built.sim.unit_by_o(1, 36).expect("1/36");
        let m = &built.sim.units[mig];
        assert_eq!(
            (m.type_index, m.uid, m.alive(), m.on_map),
            (299, 319, true, false),
            "the number is a MIG's, off the map"
        );
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        assert_eq!(built.sim.frame, 4089);
        assert_eq!(
            built.sim.cavarch_o(gun),
            36,
            "the slot is borne on, not dropped"
        );
        let t = &built.sim.units[gun].guys[0].turret;
        assert_eq!(
            (t.angles[0], t.des[0], t.node_flags, t.des_flags),
            (-1338703872, -1338703872, 15, 1),
            "the turret on the MIG's bearing"
        );
        let set = record.first_of(4088).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        for (line, ours) in lines.iter().enumerate() {
            let Some(ours) = ours.as_ref() else {
                continue;
            };
            let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "line {line}'s ranges on 4089"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "line {line} range {k} on 4089, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **A rival's running wonder clock wants one more builder** (item
    /// 4766, `docs/RECGAME.md` §13.5): run1797. who=1's `wonderwin_timer`
    /// runs from 4376 (`wonderwin_stamp` 4376), and on 4387, the phase of
    /// who=2's unbuilt wonder `2/2014` (4386 + 2014 = 200 × 32),
    /// `Wall::process`'s recruiter counts that leader one without walking
    /// its wonders: five builders against six wanted, so the nearest
    /// not-busy Citizen, `2/40` on its walk to gather at `2/2015`, takes
    /// `add_build_order(QUEUE_NEW)` — `unit_masks |= 0x400`, its gather
    /// closed (`gather_down` −1). Every range of every line on 4387.
    #[test]
    fn row_133_s_wonder_site_counts_a_rival_s_running_clock_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 4386 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let clock = &built.sim.leaders.endgame[1];
        assert_eq!(
            (clock.wonderwin_stamp, clock.wonderwin_timer),
            (4376, 1),
            "who=1's wonder clock runs"
        );
        let site = built
            .sim
            .building_by_o(2, 2014)
            .expect("the wonder site 2/2014");
        assert!(
            !built.sim.buildings[site].active,
            "the wonder is unbuilt entering 4387"
        );
        let citizen = built.sim.unit_by_o(2, 40).expect("the Citizen 2/40");
        assert_eq!(built.sim.units[citizen].type_index, 50, "a PEASANTS");
        assert_eq!(
            built.sim.units[citizen].orders.len(),
            2,
            "a move and a gather entering 4387"
        );
        assert!(!built.sim.units[citizen].was_builder);
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        assert_eq!(built.sim.frame, 4387);
        assert!(built.sim.units[citizen].was_builder, "the recruit's 0x400");
        let set = record.first_of(4386).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        for (line, ours) in lines.iter().enumerate() {
            let Some(ours) = ours.as_ref() else {
                continue;
            };
            let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "line {line}'s ranges on 4387"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "line {line} range {k} on 4387, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **A bribed figure keeps its own node flags** (item 4758,
    /// `docs/RECGAME.md` §13.5): run1797. On 4058 who=2's spy bribes
    /// who=1's BMP (TI 223); `Unit::swap_team@006118d0`'s per-guy loop
    /// copies the turret angles (`+0x20..+0x3c`) and `turret_inc`, never
    /// `node_flags`/`des_node_flags` (`+0x96`/`+0x98`). The copy `2/50`
    /// prints 0 and 0 on 4059; ours copied the old figure's 15 and 1.
    /// Every range of every line on 4059.
    #[test]
    fn row_133_s_bribed_bmp_keeps_its_own_node_flags_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 4058 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        assert!(
            built
                .sim
                .unit_by_o(2, 50)
                .is_none_or(|u| !built.sim.units[u].alive()),
            "2/50 is not yet the BMP"
        );
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        assert_eq!(built.sim.frame, 4059);
        let u = built.sim.unit_by_o(2, 50).expect("the bribed copy 2/50");
        let unit = &built.sim.units[u];
        assert_eq!(unit.type_index, 223, "a BMP");
        let t = &unit.guys[0].turret;
        assert_eq!(
            (t.node_flags, t.des_flags, t.angles[0], t.des[0]),
            (0, 0, 131072, 131072),
            "the angles copied, the node flags the copy's own"
        );
        let set = record.first_of(4058).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        for (line, ours) in lines.iter().enumerate() {
            let Some(ours) = ours.as_ref() else {
                continue;
            };
            let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "line {line}'s ranges on 4059"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "line {line} range {k} on 4059, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 133's burned Assault Infantry lies on its scorched body**
    /// (item 4747, `docs/COMBAT.md` §42.1): run1797's ranges, the row's
    /// deaths parting on 3802 (range 37, record 18). who=2's Assault
    /// Infantry `2/123` (TI 104, land) dies on 3801 with `dtype` 4, the
    /// three `Unit::close` draws in both traces. Its piece 1462 has a
    /// scorched body (`scorch="Biped"`, piece 60127), so the third draw's
    /// `0xe − 53983 % 4` = 11 is its figure's animation, and
    /// `DeathObj::init` makes it 15 on piece 60127, skeleton 60117. Ours
    /// printed `cur_anim` 17 on piece 1462, skeleton 60114. Every range of
    /// every line on 3802 and 3803.
    #[test]
    fn row_133_s_burned_assault_infantry_lies_on_its_scorched_body_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        assert_eq!(
            loaded.piece_scorches.get(&1462),
            Some(&60127),
            "the Assault Infantry's piece burns to BIPED"
        );
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3801 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let inf = built.sim.unit_by_o(2, 123).expect("the Assault Infantry");
        assert_eq!(
            built.sim.units[inf].type_index, 104,
            "2/123 is an Assault Infantry"
        );
        for state in [3802, 3803] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            if state == 3802 {
                let d = built
                    .sim
                    .combat
                    .deaths
                    .iter()
                    .find(|d| (d.who, d.o, d.first_frame) == (2, 123, 3801))
                    .expect("2/123's death on 3801");
                assert_eq!(d.cur_anim, 17, "the death's own: 0x11 + 22084 % 2");
                assert_eq!(
                    (d.anim_of(0), d.figures.gpiece[0]),
                    (15, 60127),
                    "the burned figure's record: 11 + 4 on its scorched body"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, ours) in lines.iter().enumerate() {
                let Some(ours) = ours.as_ref() else {
                    continue;
                };
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 133's Flamethrower drops the helicopter its attack-move
    /// found** (item 4723, `docs/COMBAT.md` §66.4): run1797's ranges, the
    /// row's units parting on 3633 (record 73, `orders.count` ours 2,
    /// theirs 1). who=2's Flamethrower `2/73` (TI 131, land, no
    /// `ANTI_AIR`) walks an `ATTACK_TO` to (12792, 28536); its look on
    /// 3632 (`(3632 + 73) % 15 == 0`) ranks who=1's Attack Helicopter
    /// `1/36` (TI 311, air) first at `attack_dist` 4605, inside the
    /// computer's 4608. `find_nearby_target`'s add refuses an aircraft to
    /// an attack-mover without `ANTI_AIR` (`return -1`), so theirs holds
    /// the `ATTACK_TO` alone, where this crate queued the `ATTACK` above
    /// it. Every range of every line on 3633 and 3634.
    #[test]
    fn row_133_s_flamethrower_drops_the_helicopter_its_attack_move_found_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3632 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        // Entering 3632: the Flamethrower on its attack-move, and the
        // helicopter its look will rank first.
        let me = built.sim.unit_by_o(2, 73).expect("the Flamethrower");
        assert_eq!(
            built.sim.units[me].type_index, 131,
            "2/73 is a Flamethrower"
        );
        let kinds: Vec<_> = built.sim.units[me]
            .orders
            .iter()
            .map(sim::orders::Order::index)
            .collect();
        assert_eq!(kinds, vec![sim::orders::index::ATTACK_TO], "2/73's orders");
        assert_eq!(
            built.sim.units[me].orders[0].move_dest(),
            Some(sim::Pos::new(12792, 28536)),
            "the attack-move's point"
        );
        let heli = built.sim.unit_by_o(1, 36).expect("the helicopter");
        assert_eq!(
            built.sim.units[heli].type_index, 311,
            "1/36 is an Attack Helicopter"
        );
        assert!(
            built
                .sim
                .valid_target_const(sim::combat::Obj::Unit(me), sim::combat::Obj::Unit(heli))
        );
        for state in [3633, 3634] {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
            assert_eq!(built.sim.frame, state);
            if state == 3633 {
                let kinds: Vec<_> = built.sim.units[me]
                    .orders
                    .iter()
                    .map(sim::orders::Order::index)
                    .collect();
                assert_eq!(
                    kinds,
                    vec![sim::orders::index::ATTACK_TO],
                    "2/73 holds the attack-move alone on 3633"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, ours) in lines.iter().enumerate() {
                let Some(ours) = ours.as_ref() else {
                    continue;
                };
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 133's dead farm rolls under its number's next building** (item
    /// 4669, `docs/SYNC.md` §3.3): run1797's ranges and trace, the row's
    /// units and guys parting on 2677 (units range 4225, record 18, guy
    /// `cur_anim` ours 0, theirs 1; range 4469, record 21, ours 1, theirs 0
    /// — who=2's two TI 220 idle rolls, one draw apart). The stream parted
    /// on frame 2675, by one `Farms::inc_time+0x1ae` draw: who=2's Farm
    /// 2003 is dead, its record still listed, and the type-106 building that
    /// took the number 2003 is finished in that frame's objects phase, so
    /// the original walks the dead farm's five empty cells. Frame 2675's
    /// draws site by site, and every units and guys range on 2676 to 2678.
    #[test]
    fn row_133_s_dead_farm_rolls_under_its_number_s_next_building_on_run1797() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let dir = home.join("ron-golden/run1797/map-7");
        let (Some(ranges), Some(log)) = (
            crate::testenv::experiment(&dir, "rontrace.ranges"),
            crate::testenv::experiment(&dir, "rontrace.log"),
        ) else {
            eprintln!("skipping: run1797's ranges or trace is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let trace = crate::trace::Trace::read(&log)
            .expect("the trace reads")
            .expect("the trace parses");
        while built.sim.frame < 2675 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        assert_eq!(
            trace.frame_draws(2675).first().map(|d| d.seed),
            Some(built.sim.rng.seed),
            "the word entering 2675"
        );
        let dead = built
            .sim
            .cities
            .farm_order
            .iter()
            .copied()
            .find(|&b| built.sim.buildings[b].owner == 2 && built.sim.buildings[b].index == 2003)
            .expect("who=2's Farm 2003 is listed");
        assert!(!built.sim.buildings[dead].alive, "and dead");
        let next = built
            .sim
            .building_by_o(2, 2003)
            .expect("2003's next building");
        assert_eq!(built.sim.buildings[next].ty, Some(106), "its type");
        assert!(!built.sim.buildings[next].active, "a site entering 2675");
        stream.apply(2675, &mut built);
        built.sim.trace.trace_phases = true;
        built.sim.trace.phase_marks.clear();
        built.sim.command().tick();
        built.sim.trace.trace_phases = false;
        assert!(built.sim.buildings[next].active, "finished in 2675");
        let ours =
            crate::diff::report::mark_sites(&built.sim.trace.phase_marks, built.sim.rng.seed)
                .expect("ours' sites");
        let theirs = trace.labels(2675);
        let farms = |v: &[String]| {
            v.iter()
                .filter(|s| s.as_str() == sim::cities::farms::SITE_CHANCE)
                .count()
        };
        assert_eq!((farms(&ours), farms(&theirs)), (3, 3), "2675's crop draws");
        assert_eq!(ours, theirs, "2675's draws, site by site");
        for state in 2676..=2678 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for line in [0usize, 6] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 133's Attack Helicopter fires from its pod at 319°** (item
    /// 4663, `docs/COMBAT.md` §55.6): run1797's ranges, the row's ammo
    /// parting on 2547 (range 7, record 2, `launch.x` ours 17415, theirs
    /// 17414). who=1's `1/14` (TI 311, piece 261) at (17496, 2232) faces
    /// 319° on 2546 and fires node 0's rocket on who=2's `2/22`; the pod's
    /// row was item 3804's, fitted at heading 0 alone. Every ammo range on
    /// 2546 to 2548, ours against theirs, byte for byte, and the round's
    /// launch.
    #[test]
    fn row_133_s_attack_helicopter_fires_from_its_pod_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2546..=2548 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[3].as_ref().expect("the ammo line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "ammo range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
        let heli = built.sim.unit_by_o(1, 14).expect("1/14");
        let launches: Vec<_> = built
            .sim
            .combat
            .projectiles
            .iter()
            .filter(|p| p.shooter == sim::combat::Obj::Unit(heli))
            .map(|p| (p.launch.x, p.launch.y))
            .collect();
        assert_eq!(launches, vec![(17414, 2248)], "its node-0 rocket");
    }

    /// **Row 133's SAM rocket strikes its own capital with the recapture
    /// bonus** (item 4655, `docs/RECGAME.md` §13.5): run1797's ranges, the
    /// row's builds parting on 2451 (range 2180, record 2000, `damage` ours
    /// 5,963, theirs 5,985). On 2450 two rounds land, as the ammo line on
    /// both sides says: aircraft `1/70`'s (dead before 2446) for 46, and
    /// the SAM `2/2027`'s rocket, its target `1/70` gone, which comes down
    /// at (6277, 29986) on who=2's own capital `2/2000`. Step 20 makes it
    /// 22 (attack 290, armour 7, pct 100), and `get_damage`'s last step
    /// doubles it: the capital's city's race is the attacker's player
    /// (`RECAPTURE_CITY_MODIFIER` 512). Every builds range on 2450 to 2452,
    /// ours against theirs, byte for byte, and the capital's `damage`.
    #[test]
    fn row_133_s_sam_rocket_strikes_its_own_capital_with_the_recapture_bonus_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let mut damage = Vec::new();
        for state in 2450..=2452 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for line in [1usize, 3] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line == line as u8).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            let cap = built.sim.building_by_o(2, 2000).expect("2/2000");
            damage.push(built.sim.buildings[cap].damage);
        }
        assert_eq!(
            damage,
            vec![5895, 5985, 6031],
            "46 + 44 on 2451, 46 on 2452"
        );
    }

    /// **Row 133's Redoubt kills with `dtype` 3** (item 4659,
    /// `docs/RECGAME.md` §13.5): run1797's ranges, the row's deaths parting
    /// on 2457 (death slot 7, who=2's Elite Special Forces `2/0`, TI 27,
    /// land). who=1's Redoubt `1/2025` lands an 18 on it on 2456 and kills
    /// it. `get_shot` is 4 for a Redoubt, so `get_damage`'s building arm
    /// writes `dtype` 3, not 2: `cur_anim` ours 17, theirs 19 (the same
    /// even roll), and `take_damage`'s turn of a foot casualty toward the
    /// blow, `place.angle` ours `0xbd69188d`, theirs `0xe9b90000`, impact
    /// angle ours 100.0, theirs 38.0. Every deaths range on 2456 to 2458,
    /// ours against theirs, byte for byte, and the record's `cur_anim`.
    #[test]
    fn row_133_s_redoubt_kills_with_the_explosive_death_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2456..=2458 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[4].as_ref().expect("the deaths line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 4).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "deaths' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "deaths range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
        let d = built
            .sim
            .combat
            .deaths
            .iter()
            .find(|d| (d.who, d.o, d.first_frame) == (2, 0, 2456))
            .expect("2/0's death on 2456");
        assert_eq!(d.cur_anim, 19, "dtype 3: 2 × 3 + 0xd, an even roll");
    }

    /// **Row 28's two Bazookas drop their chase of a Citizen on one tick**
    /// (item 4613, `docs/RECGAME.md` §14.2): run1813's ranges, the
    /// seventh's first leaf. who=1's Bazookas `1/35` and `1/52` (TI 139,
    /// land, army slot 1, whose target is who=0's capital `0/2000`) each
    /// hold `[MOVE, ATTACK 0/7]` on both sides through state 3955, the
    /// Citizen `0/7` (TI 50) being the chase. On frame 3955 the original
    /// ends both walks and retargets both: `1/35` holds one order, an
    /// ATTACK on `0/2000`, with no path; `1/52` heads an ATTACK on `0/0`
    /// (the Special Forces, TI 75). Ours keeps both walks. `0/7`'s own
    /// record agrees on 3956, and the two `targeted` bumps theirs takes
    /// (`0/0` 5 → 6, `0/2000` 0 → 1) are the two searches' winners.
    /// Every units, builds, guys and world range on 3955, ours against
    /// theirs, byte for byte; on 3956, theirs' two records as read, and
    /// since item 4619 every range of the four lines on 3956 too: the
    /// actor is a third member of their group, `1/25`, whose find of `0/0`
    /// goes to `Group::target_opportunity` (run1816's packet at 3955).
    #[test]
    fn row_28_s_bazookas_drop_their_chase_of_a_citizen_on_run1813_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 1) else {
            eprintln!("skipping: row 28's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1813/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1813's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 28's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3955 {
            crate::diff::harness::debug_watch(&built, built.sim.frame);
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        crate::diff::harness::debug_watch(&built, built.sim.frame);
        if std::env::var("RON_DEBUG_UNIT").is_ok() {
            // The parting frame itself, on ours, for `RON_DEBUG_UNIT`'s
            // `@…-3956`: a copy ticked once, the assertions below untouched.
            let mut next = built.clone();
            stream.clone().apply(next.sim.frame as i32, &mut next);
            next.sim.command().tick();
            crate::diff::harness::debug_watch(&next, next.sim.frame);
        }
        let set = record.first_of(3954).expect("state 3955's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        for (line, name) in [(0, "units"), (1, "builds"), (6, "guys"), (11, "world")] {
            let ours = lines[line].as_ref().expect("the line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on 3955");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "{name} range {k} on 3955, record {} {}",
                    a.record, a.field
                );
            }
        }
        // Both chase `0/7` on 3955, under a walk.
        for o in [35, 52] {
            let u = built.sim.unit_by_o(1, o).expect("the Bazooka");
            let t = built.sim.units[u].combat.target.expect("a target");
            assert!(
                matches!(t, sim::combat::Obj::Unit(v)
                    if built.sim.units[v].owner == 0 && built.sim.units[v].index == 7),
                "1/{o} chases 0/7"
            );
            assert!(!built.sim.units[u].path.is_empty(), "1/{o} walks");
        }
        // State 3956, theirs: each Bazooka's record, cut at `flags`
        // (`006621fe`) and named by `who..y_internal` (`0066221c`).
        let set = record.first_of(3955).expect("state 3956's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let mut records: Vec<Vec<&crate::trace::ranges::Range>> = Vec::new();
        for r in all.iter().filter(|r| r.line == 0) {
            if r.site == 0x0066_21fe {
                records.push(Vec::new());
            }
            if let Some(l) = records.last_mut() {
                l.push(r);
            }
        }
        let of = |o: i16| {
            records
                .iter()
                .find(|rs| {
                    rs.iter().any(|r| {
                        r.site == 0x0066_221c
                            && r.bytes[0] == 1
                            && i16::from_le_bytes([r.bytes[1], r.bytes[2]]) == o
                    })
                })
                .unwrap_or_else(|| panic!("theirs' 1/{o} on 3956"))
        };
        let word =
            |b: &[u8], at: usize| i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
        // `path.size..increment` (`0046d8df`): the count at byte 4.
        let path = |rs: &Vec<&crate::trace::ranges::Range>| {
            word(
                &rs.iter()
                    .find(|r| r.site == 0x0046_d8df)
                    .expect("the path")
                    .bytes,
                4,
            )
        };
        // The head order: `orders.count` (`00730291`), its type
        // (`007303ac`), its target's `o` and `who` (`0047f291`).
        let head = |rs: &Vec<&crate::trace::ranges::Range>| {
            let count = word(
                &rs.iter()
                    .find(|r| r.site == 0x0073_0291)
                    .expect("the count")
                    .bytes,
                0,
            );
            let ty = word(
                &rs.iter()
                    .find(|r| r.site == 0x0073_03ac)
                    .expect("the type")
                    .bytes,
                0,
            );
            let t = &rs
                .iter()
                .find(|r| r.site == 0x0047_f291)
                .expect("the target")
                .bytes;
            (count, ty, word(t, 0), word(t, 4))
        };
        let (a35, a52) = (of(35), of(52));
        assert_eq!(path(a35), 0, "theirs' 1/35 walks no more");
        assert_eq!(
            head(a35),
            (1, 0x0a, 2000, 0),
            "theirs' 1/35: one ATTACK on 0/2000"
        );
        assert_eq!(
            head(a52),
            (2, 0x0a, 0, 0),
            "theirs' 1/52: ATTACK on 0/0 first"
        );
        // Ours on 3956 (item 4619): the frame ticked once, every units,
        // builds, guys and world range byte for byte. `1/25`'s
        // `think_attack` hands group 66 the Special Forces `0/0`, and each
        // member's `Unit::target_opportunity` passes the anti-siege shield,
        // whose held Citizen is not siege.
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        for (line, name) in [(0, "units"), (1, "builds"), (6, "guys"), (11, "world")] {
            let ours = lines[line].as_ref().expect("the line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on 3956");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "{name} range {k} on 3956, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 28's ammo on 4027** (item 4626, `docs/RECGAME.md` §14.2):
    /// run1820's ranges (units, builds, ammo, guys and world, to 4028).
    /// who=2's `2/34` fires at who=0's capital `0/2000` on frame 4026; its
    /// round lands in slot 1 on state 4027. Every kept line on states 4026
    /// and 4027, ours against theirs, byte for byte.
    #[test]
    fn row_28_s_round_at_the_capital_on_run1820_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 1) else {
            eprintln!("skipping: row 28's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1820/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1820's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 28's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let mut check = |built: &crate::diff::setup::Built, state: i64| {
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, name) in [
                (0, "units"),
                (1, "builds"),
                (3, "ammo"),
                (6, "guys"),
                (11, "world"),
            ] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        };
        while built.sim.frame < 4026 {
            crate::diff::harness::debug_watch(&built, built.sim.frame);
            crate::diff::harness::debug_ammo(&built, built.sim.frame);
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        check(&built, 4026);
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        crate::diff::harness::debug_watch(&built, built.sim.frame);
        crate::diff::harness::debug_ammo(&built, built.sim.frame);
        check(&built, 4027);
    }

    /// **Row 28's India Infantry looses from its bay** (item 4630,
    /// `docs/RECGAME.md` §14.2): run1821, row 28's file to 4168 with the
    /// ammo line's ranges. who=2's `2/50` (Infantry, TI 102, piece 1812)
    /// fires at the capital `0/2000` on 4166; theirs' round leaves (12973,
    /// 9025, 144), ours left the figure's square (13032, 9000, 24). Every
    /// units, builds, ammo, guys and world range on 4166 and 4167.
    #[test]
    fn row_28_s_round_on_run1821_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 1) else {
            eprintln!("skipping: row 28's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1821/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1821's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 28's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let mut check = |built: &crate::diff::setup::Built, state: i64| {
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            if state == 4167 {
                // Theirs' launch by value: ammo range 1, record 0, `launch.x`,
                // `launch.y` and `sz` at bytes 7, 11 and 15.
                let word =
                    |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
                let ammo = lines[3].as_ref().expect("ammo");
                assert_eq!(ammo.ranges[1].record, 0);
                assert_eq!(ammo.ranges[1].field, "rolling..start_roll_angle");
                let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
                let b = &theirs[1].bytes;
                assert_eq!(
                    (word(b, 7), word(b, 11), word(b, 15)),
                    (12973, 9025, 144),
                    "theirs' launch"
                );
            }
            for (line, name) in [
                (0, "units"),
                (1, "builds"),
                (3, "ammo"),
                (6, "guys"),
                (11, "world"),
            ] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        };
        while built.sim.frame < 4166 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        // The shooter by name: who=2's Infantry on piece 1812.
        let u = built.sim.unit_by_o(2, 50).expect("who=2's Infantry");
        let ty = built.sim.units[u].ty.expect("a type");
        assert_eq!(built.sim.tables.unit_types[ty].type_index, 102, "2/50's TI");
        assert_eq!(built.sim.units[u].guys[0].gpiece, 1812, "2/50's piece");
        assert_eq!(
            built.sim.units[u].kind.domain,
            sim::territory::attrition::Domain::Land
        );
        check(&built, 4166);
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        check(&built, 4167);
    }

    /// **Row 128's Russians enter the Classical age and the borders are
    /// fixed** (item 4635, `docs/RECGAME.md` §14.6): run1828's leaders
    /// ranges to 12000. who=1 (tribe 13, tribe bonus 0xd) gains the age on
    /// 3336; `Leader::gain_tech@006dcb60:1322` calls
    /// `Regions::fix_all_borders` for an age under that bonus whether the
    /// border table moves or not, so on 3338 every leader's `reg_terr[1]`
    /// recounts from 0 (who=1's 104, the others' 0) and `check_borders`
    /// zeroes `reg_known_rares`. Ours held 198, 495 and 447. The leaders
    /// line on states 3336 to 3340, byte for byte.
    #[test]
    fn row_128_s_russian_age_fixes_the_borders_on_run1828_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 6) else {
            eprintln!("skipping: row 128's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1828/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1828's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 128's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 3336 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let ages = |b: &crate::diff::setup::Built| b.sim.tech[1].ages;
        let before = ages(&built);
        loop {
            let state = built.sim.frame;
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            if state == 3338 {
                // who=1's `reg_terr[1]` by value: byte 5208 of its long range.
                let k = ours
                    .ranges
                    .iter()
                    .position(|r| r.record == 1 && r.field == "who..ally_mask")
                    .expect("who=1's long range");
                let v = u16::from_le_bytes(theirs[k].bytes[5208..5210].try_into().unwrap());
                assert_eq!(v, 104, "theirs' recount, one frame in");
            }
            if state == 3340 {
                break;
            }
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        assert_eq!(
            ages(&built),
            before + 1,
            "who=1 enters an age in the window"
        );
    }

    /// **Row 148's Aztec slayer marks its victim** (item 4637,
    /// `docs/RECGAME.md` §14.6): run1836's ranges. On frame 10878 who=2's
    /// (the Aztecs') Pikemen `2/49` (TI 134, a Barracks type) strikes
    /// who=0's Citizen `0/1` (TI 50, land), and `take_damage@00652020`'s
    /// `0x6529da` sets the captain's `unit_masks |= 0x4000`: on 10879 units
    /// range 28, record 1, `collide_frame..play` byte 33 reads theirs
    /// `0x40`, `unit_masks` 16396 (`0x400c`) where ours read 12. The units
    /// line on states 10877 to 10881, byte for byte.
    #[test]
    fn row_148_s_aztec_slayer_marks_its_victim_on_run1836_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 7) else {
            eprintln!("skipping: row 148's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1836/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1836's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 148's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 10877 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let citizen = |b: &crate::diff::setup::Built| {
            b.sim
                .units
                .iter()
                .find(|u| u.owner == 0 && u.index == 1)
                .expect("who=0's 0/1")
                .slay_marked
        };
        assert!(!citizen(&built), "0/1 unmarked before the blow");
        loop {
            let state = built.sim.frame;
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            if state == 10879 {
                let r = &ours.ranges[28];
                assert_eq!((r.record, r.field), (1, "collide_frame..play"));
                assert_eq!(theirs[28].bytes[33], 0x40, "theirs' 0x4000, one frame in");
                assert!(citizen(&built), "ours marks 0/1");
            }
            if state == 10881 {
                break;
            }
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
    }

    /// **Row 133's Temple site's close fixes the borders** (item 4607,
    /// `docs/RECGAME.md` §13.5): run1797's ranges. who=1 razes who=2's
    /// unfinished Temple `2/2009` on frame 2295 (state 2296).
    /// `Build::close@00628980` tests `is(0x1b5)` at `0x628d2c` and zeroes
    /// every region's resume index inline, built or not, so theirs' pass
    /// starts again on 2296. On 2297 every leader's `reg_terr[1]` is
    /// recounted (who=0's 0, who=1's 177, who=2's 0) and every city's
    /// `bordering` is cleared. Ours held who=0's 741 and city 1's 3. The
    /// leaders and cities lines on states 2295 to 2300, byte for byte.
    #[test]
    fn row_133_s_temple_site_close_fixes_the_borders_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2295..=2300 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, name) in [(7, "leaders"), (8, "cities")] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            let temple = built.sim.building_by_o(2, 2009);
            if state == 2295 {
                let t = temple.expect("2/2009 on 2295");
                assert!(!built.sim.buildings[t].active, "the Temple is a site");
            }
        }
        // who=1's `reg_terr` on 2300, the restarted pass's fourth frame: its
        // one land region (slot 1 in theirs) holds 755, not the 1,353 the
        // finished pass held.
        assert!(
            built.sim.territory.reg_terr[1].contains(&755),
            "who=1 recounts"
        );
        assert!(
            !built.sim.territory.reg_terr[1].contains(&1353),
            "not the old count"
        );
    }

    /// **Row 133's SAM winds on its sighting and turns its turret at it**
    /// (item 4602, `docs/RECGAME.md` §13.5): run1797's ranges. On 2166
    /// who=2's SAM `2/2027` holds `near_o` 71 (who 1) with no target
    /// (`attack_ox` −1); `Wall::inc_time@0063fb60:204` winds `recharging`
    /// on `near_o` alone (ours held 0 on the target's sign), and from 2167
    /// `Build::process@0061edf0`'s `61ef10`..`61ef91` turns `job_counter`
    /// (`+0x48`) at the sighting out of range (ours held 0x40000000).
    /// Every builds range on 2165 to 2172, ours against theirs, byte for
    /// byte, and the SAM's sighting is a unit of who=1 with no target.
    #[test]
    fn row_133_s_sam_winds_and_turns_at_its_sighting_on_run1797_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 6) else {
            eprintln!("skipping: row 133's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1797/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1797's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 133's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2165..=2172 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[1].as_ref().expect("the builds line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "builds' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "builds range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
        let sam = built.sim.building_by_o(2, 2027).expect("2/2027");
        let bd = &built.sim.buildings[sam];
        assert_eq!(bd.target, None, "the SAM takes no target");
        assert_eq!(bd.recharging, 7, "wound from 0 on 2165");
        let Some(sim::combat::Obj::Unit(u)) = bd.near else {
            panic!("the SAM's sighting is a unit: {:?}", bd.near)
        };
        assert_eq!(
            (built.sim.units[u].owner, built.sim.units[u].index),
            (1, 71)
        );
    }

    /// **Row 83's computer lists a caravan by its ally's city** (item
    /// 4545, `docs/CARAVAN.md` §4): run1784, the ranges take of row 83's
    /// file. On 1956 who=2 (the added computer, team 0 with the human)
    /// rebuilds its make list, and theirs' fifth slot is a Caravan (TI 59,
    /// `CARA`) at `val` 980,392, city 0. `create_units@006c40a0`'s caravan
    /// arm offers one only while `get_caravan_limit(1)` exceeds the
    /// caravans queued and standing, and that limit's `n` is who=2's two
    /// cities plus its mutual ally who=0's one under
    /// `has_preq(BASE_BONUSTYPES)` (`006dca50`): three pairings. Ours
    /// counted who=2's alone, one pairing, so the arm offered nothing and
    /// the slot kept its stale entry. Every leaders range on 1955 and 1956,
    /// ours against theirs, byte for byte: red on the tree before the fix
    /// at range 310, record 2, `make_list[k]`, `t` ours 561, theirs 59.
    #[test]
    fn row_83_s_computer_lists_a_caravan_by_its_ally_s_city_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 83's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        assert_eq!(built.sim.ai.lobby.team_style, 1, "row 83 locks its teams");
        for state in [1955, 1956] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Who=2's fifth make-list slot: range 310, `t`, `val`, `escrow`, `city`.
            assert_eq!(ours.ranges[310].field, "make_list[k]");
            assert_eq!(ours.ranges[310].record, 2);
            let word = |n: usize| {
                i32::from_le_bytes(theirs[310].bytes[4 * n..4 * n + 4].try_into().unwrap())
            };
            let slot = (word(0), word(1), word(2), word(3));
            if state == 1956 {
                assert_eq!(slot, (59, 980_392, 1, 0), "theirs' Caravan entry");
            } else {
                assert_ne!(slot.0, 59, "no Caravan entry before 1956");
            }
            // Who=2's two cities and its mutual ally who=0's one make three
            // pairings; its own two made one.
            assert_eq!(
                (built.sim.cities_of(0).len(), built.sim.cities_of(2).len()),
                (1, 2),
                "the allies' cities on {state}"
            );
            assert!(built.sim.is_ally(2, 0) && !built.sim.is_ally(2, 1));
        }
        // After the ranges, so a limit without the ally term parts on range
        // 310 first.
        assert_eq!(built.sim.caravan_limit(2), 3, "who=2's limit on 1956");
    }

    /// **Row 83's Artillery carries the supply veto's mark** (item 4554,
    /// `docs/SUPPLY.md`, "Behavioural check (run16)"): run1784, the ranges
    /// take of row 83's file. who=1's Artillery `1/70` (TI 269, land)
    /// bleeds on a period of 48 on enemy ground, and on its tick due on
    /// 2810 `process_supply` answers supplied: `Unit::process@00610bc0:535`
    /// ORs `0x40000` into `unit_masks2` (`+0x6c`), and `:453` clears it on
    /// the next 32-frame refresh, frame 2842 (its phase `frame + 70`). Ours
    /// took the veto and kept it in a separate bool the walk never printed.
    /// Every units range on 2810 to 2812, 2842 and 2843, ours against
    /// theirs, byte for byte: red on the tree before the fix at range 2319,
    /// record 70, `unit_masks2` ours 0, theirs 0x40000.
    #[test]
    fn row_83_s_artillery_carries_the_supply_veto_s_mark_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 83's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, marked) in [
            (2810, false),
            (2811, true),
            (2812, true),
            (2842, true),
            (2843, false),
        ] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // The Artillery by name: who=1's record 70, its `unit_masks2`
            // (`+0x6c`, byte 0x24 of the `collide_frame..play` range).
            let k = ours
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, r)| r.record == 70 && r.field == "who..y_internal")
                .find(|(k, _)| theirs[*k].bytes[0] == 1)
                .map(|(k, _)| k)
                .expect("1/70");
            assert_eq!(
                &theirs[k + 1].bytes[..],
                &269i32.to_le_bytes(),
                "1/70's TypeIndex"
            );
            let body = (k..ours.ranges.len())
                .find(|&j| ours.ranges[j].field == "collide_frame..play")
                .expect("1/70's body");
            let masks2 = u32::from_le_bytes(theirs[body].bytes[0x24..0x28].try_into().unwrap());
            assert_eq!(
                masks2,
                if marked { 0x4_0000 } else { 0 },
                "theirs' unit_masks2 on {state}"
            );
            let u = built
                .sim
                .units
                .iter()
                .position(|u| u.alive() && u.owner == 1 && u.index == 70)
                .expect("1/70");
            let unit = &built.sim.units[u];
            assert_eq!(
                built.unit_type_names[unit.ty.expect("its type")],
                "Artillery"
            );
            assert_eq!(unit.attrition, 48, "1/70's period on {state}");
            assert_eq!(unit.sheltered(), marked, "ours' veto on {state}");
        }
    }

    /// **Row 83's Taj Mahal site keeps its hit points through a blow until
    /// the next walk** (item 4556, `docs/CITIES.md` §3.4): run1784, the
    /// ranges take of row 83's file. who=2's unfinished Taj Mahal `2/2037`
    /// (`TypeIndex` 0x21b) takes a 19-point round on 3041, after its
    /// builders' progress put `job_counter` at 76,214: the blow takes
    /// `19 × 50` off it, to 75,264. `Wall::inc_time@0063fb60:48`..`56`
    /// refreshes a site's `construct_hits` in `Objects::inc_time`'s leader
    /// walk, ahead of the ammo list, so theirs prints 6023 (`site_hits` at
    /// 76,214) on 3041 and 6017 on 3042; ours refreshed after the ammo list
    /// and printed 6017 on 3041. Every builds range on 3040 to 3042, ours
    /// against theirs, byte for byte: red on the tree before the fix at
    /// range 3157, record 2037, `construct_hits` ours 6017, theirs 6023.
    #[test]
    fn row_83_s_taj_mahal_site_keeps_its_hits_through_a_blow_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 83's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        // (state, theirs' `damage`, theirs' `construct_hits`, ours'
        // `job_counter`).
        for (state, damage, hits, jc) in [
            (3040, 0, 6022, None),
            (3041, 19, 6023, Some(75_264)),
            (3042, 19, 6017, Some(75_264)),
        ] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[1].as_ref().expect("builds");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "builds' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "builds range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // The site by name: who=2's record 2037, its type, its
            // object's `damage` (`+0x24`, byte 4 of `myhits..launch_frames`)
            // and its `construct_hits` (`+0x54`, byte 12 of
            // `job_counter..demolition`).
            let k = ours
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, r)| r.record == 2037 && r.field == "who..y_internal")
                .find(|(k, _)| theirs[*k].bytes[0] == 2)
                .map(|(k, _)| k)
                .expect("2/2037");
            assert_eq!(ours.ranges[k + 1].field, "type");
            assert_eq!(
                &theirs[k + 1].bytes[..],
                &0x21bi32.to_le_bytes(),
                "2/2037's TypeIndex"
            );
            let word = |field: &str, at: usize| {
                let j = (k..ours.ranges.len())
                    .find(|&j| ours.ranges[j].field == field)
                    .expect("2/2037's range");
                i32::from_le_bytes(theirs[j].bytes[at..at + 4].try_into().unwrap())
            };
            assert_eq!(
                word("myhits..launch_frames", 4),
                damage,
                "theirs' damage on {state}"
            );
            assert_eq!(
                word("job_counter..demolition", 12),
                hits,
                "theirs' construct_hits on {state}"
            );
            let b = built.sim.building_by_o(2, 2037).expect("2/2037");
            let bd = &built.sim.buildings[b];
            assert_eq!(
                loaded.build_type_names[bd.ty.expect("its type")],
                "Taj Mahal"
            );
            assert!(!bd.active, "2/2037 is a site on {state}");
            if let Some(jc) = jc {
                assert_eq!(bd.job_counter, jc, "ours' job_counter on {state}");
            }
            if state == 3041 {
                // theirs' 6023 is the site's figure at the pre-blow 76,214.
                assert_eq!(
                    sim::cities::build::site_hits(
                        bd.hits,
                        75_264 + 19 * 50,
                        built.sim.construct_time_of(b),
                        true
                    ),
                    6023
                );
            }
        }
    }

    /// **Row 83's Barracks re-homes when its city is taken** (item 4568,
    /// `docs/RECGAME.md` §12.3): run1784, the ranges take of row 83's file.
    /// who=2's city `2/2020` falls on frame 3644; its chain was 2020, 2027,
    /// the Barracks 2036, the wonder 2037 and 2039, and every member but the
    /// Barracks closes with it. `Cities::capture_city@00733380:1157` closes
    /// the old record on the chain the member closes left, and
    /// `City::close@00737550` sends each live non-centre building in it to
    /// `Build::find_city`: theirs' state 3645 has `2/2036`'s `city` 1 at the
    /// tail of who=2's city 1, `2/2029`'s `city_down` 2036. Ours cleared the
    /// list first and left it on the dead slot 2. Every units, builds, guys
    /// and cities range on 3644 to 3646, ours against theirs, byte for byte:
    /// red on the tree before the fix at builds record 2029, `city_down` ours
    /// −1, theirs 2036, on 3645.
    #[test]
    fn row_83_s_barracks_re_homes_when_its_city_is_taken_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 83's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3644..=3646 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (1, "builds"), (6, "guys"), (8, "cities")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // The Barracks and its new chain by name, on theirs' side:
            // who=2's `2/2036` (`city`, `+0x72`) and `2/2029` (`city_down`,
            // `+0x74`), each the bytes of its record's `BuildData` range.
            let builds = lines[1].as_ref().expect("builds");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            let field = |o: i32, at: usize| -> i16 {
                let mut who = -1i16;
                for (k, a) in builds.ranges.iter().enumerate() {
                    if a.field == "who..y_internal" {
                        who = i16::from(theirs[k].bytes[0]);
                    }
                    if who == 2
                        && i64::from(a.record) == i64::from(o)
                        && a.field == "gather_down..infiltrate2"
                    {
                        return i16::from_le_bytes([theirs[k].bytes[at], theirs[k].bytes[at + 1]]);
                    }
                }
                panic!("2/{o}'s BuildData on {state}");
            };
            let (city, down) = if state == 3644 { (2, 2037) } else { (1, -1) };
            assert_eq!(field(2036, 2), city, "2/2036's city on {state}");
            assert_eq!(field(2036, 4), down, "2/2036's city_down on {state}");
            let after = if state == 3644 { -1 } else { 2036 };
            assert_eq!(field(2029, 4), after, "2/2029's city_down on {state}");
            let b = built.sim.building_by_o(2, 2036).expect("2/2036");
            assert_eq!(
                built.sim.tables.build_types[built.sim.buildings[b].orig_ty.expect("its type")]
                    .ident,
                sim::cities::build::Ident::Barracks
            );
            assert_eq!(
                built.sim.building_by_o(2, 2020).is_some(),
                state == 3644,
                "2/2020, the city, stands on 3644 alone"
            );
        }
    }

    /// **Row 83's taken city assimilates three frames a frame faster with
    /// its owner's Citizen in reach** (item 4570, `docs/RECGAME.md` §12.3):
    /// run1784, the ranges take of row 83's file. who=1 took who=2's city
    /// `1/2043` on frame 3644, so its `assimilation_timer` is 3644 and it
    /// is unassimilated (`race` 2). `Build::process@0061edf0:698` asks
    /// `ObjectData::has_general(this, 0, 0x164)` of the city building, and
    /// while one of the owner's Citizens is in `find_hero`'s reach the stamp
    /// walks back `THECITIZEN_ASSIMILATION_SPEED − 1`, three a frame:
    /// who=1's Citizen `1/15` (`TypeIndex` 356) walks in, and theirs' stamp
    /// reads 3644 on 3655, then 3641 and 3638. Ours read a flag nothing
    /// wrote. Every cities range on 3655 to 3658, ours against theirs, byte
    /// for byte: red on the tree before the fix at cities record 8,
    /// `assimilation_timer` ours 3644, theirs 3641, on 3656.
    #[test]
    fn row_83_s_taken_city_assimilates_faster_by_its_owner_s_citizen_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 83's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, stamp) in [(3655, 3644), (3656, 3641), (3657, 3638), (3658, 3635)] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[8].as_ref().expect("cities");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 8).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "cities' ranges on {state}");
            let mut timer = None;
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "cities range {k} on {state}, record {} {}",
                    a.record, a.field
                );
                if a.record == 8 {
                    let f = crate::checksum::fields::range_fields("cities", a.field, &b.bytes);
                    if let Some(v) = f
                        .unwrap_or_default()
                        .iter()
                        .find(|(n, _)| n == "assimilation_timer")
                    {
                        timer = Some(v.1);
                    }
                }
            }
            // Theirs' stamp by name, then the city and the Citizen on ours.
            assert_eq!(
                timer,
                Some(stamp),
                "record 8's assimilation_timer on {state}"
            );
            let b = built.sim.building_by_o(1, 2043).expect("1/2043");
            let c = built.sim.buildings[b].city.expect("its city");
            let city = &built.sim.cities.cities[c];
            assert_eq!((city.owner, city.race, city.building), (1, Some(2), b));
            let u = built.sim.unit_by_o(1, 15).expect("1/15");
            assert_eq!(built.sim.units[u].type_index, 356, "1/15 is a Citizen");
        }
    }

    /// **Row 53's standing Phalanxes keep the height they stood at under a
    /// terraform** (item 4660, `docs/RECGAME.md` §13.2): run1812, the
    /// ranges take of row 53's file. Smelter `2/2040` is placed in tick
    /// 3357, and `Wall::init@0063e9b0`'s `update_z` walk refreshes only the
    /// land units on the chains of the cells round it (`0063eb70`..
    /// `0063ec43`). who=2's Phalanx `2/76` (TI 133, land) stands on cell
    /// (49, 25) and on no cell's chain (run1832's packet, item 4609), so its
    /// `z` stays 22 and its figure's 21 where the ground now reads 29 and
    /// 24. Every units and guys range on 3357 to 3359, ours against theirs,
    /// byte for byte: red on the tree before the fix at units range 4116,
    /// record 76, `z` ours 29, theirs 22 on 3358.
    #[test]
    fn row_53_s_unchained_phalanx_keeps_its_height_under_the_smelter_on_run1812_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 2) else {
            eprintln!("skipping: row 53's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1812/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1812's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 53's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3357..=3359 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (6, "guys")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
        // The Phalanx by name, on 3359: who=2's record 76, `z` 22 where the
        // ground under it reads 29.
        let u = built.sim.unit_by_o(2, 76).expect("2/76");
        assert_eq!(built.sim.units[u].type_index, 133, "2/76 is a Phalanx");
        let tile = built.sim.units[u].pos.tile();
        assert_eq!(built.sim.world.object_z(tile), 29, "the new ground");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        let units = lines[0].as_ref().expect("units");
        let k = units
            .ranges
            .iter()
            .position(|r| r.record == 76 && r.field == "who..y_internal" && r.bytes[0] == 2)
            .expect("2/76's range");
        let f = crate::checksum::fields::range_fields(
            "units",
            "who..y_internal",
            &units.ranges[k].bytes,
        )
        .expect("its fields");
        assert!(
            f.iter().any(|(n, v)| n == "z" && *v == 22),
            "2/76's stored z: {f:?}"
        );
    }

    /// **Row 53's Fire Raft rams and sinks** (item 4667, `docs/RECGAME.md`
    /// §13.2, `docs/COLLISION.md` §6 step 1): run1835, the ranges take of
    /// row 53's file to 3720 (units, deaths, guys, leaders and world kept).
    /// On 3712's tick who=1's Fire Raft `1/49` (TI 334, sea), blocked by
    /// who=2's `2/108`, fires at it and dies in
    /// `Unit::resolve_unit_collision@005f9d30:79`–`:94`; theirs' deaths line
    /// on 3713 holds it at (17794, 13388). Every units, deaths, guys and
    /// leaders range on 3712 to 3714, ours against theirs, byte for byte:
    /// red on the tree before the fix at units range 1496 on 3713, record
    /// 49 `flags`, ours 0x11 (the raft, alive), theirs 0x01 (`1/50`).
    #[test]
    fn row_53_s_fire_raft_rams_and_sinks_on_run1835_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 2) else {
            eprintln!("skipping: row 53's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1835/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1835's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 53's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3712..=3714 {
            while built.sim.frame < state {
                crate::diff::harness::debug_watch(&built, built.sim.frame);
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            crate::diff::harness::debug_watch(&built, built.sim.frame);
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (4, "deaths"), (6, "guys"), (7, "leaders")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
            }
        }
        assert!(
            built.sim.unit_by_o(1, 49).is_none(),
            "the Fire Raft 1/49 sank"
        );
    }

    /// **Row 53's rammed Fire Raft plunders nothing** (item 4671,
    /// `docs/RECGAME.md` §13.2, `docs/AI.md` §259.1): run1835. On 3715's
    /// tick who=1's Fire Raft `1/66` (TI 334, sea) rams who=2's Transport
    /// Barge `2/108` (TI 320), closing itself before its round sinks the
    /// barge and The Despot `2/19` aboard. `take_damage@00652020`'s kill arm
    /// asks the killer's `ObjectData +0x8 & 1` first, so theirs pays no
    /// `GENERAL_PLUNDER`. Every units, deaths, guys and leaders range on
    /// 3715 to 3720, ours against theirs, byte for byte: red on the tree
    /// before the fix at leaders range 221 on 3716, record 1 `encrypt`
    /// (who=1's `bucket[2]`, wealth), ours 0x49f6, theirs 0x4992.
    #[test]
    fn row_53_s_rammed_fire_raft_plunders_nothing_on_run1835_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 2) else {
            eprintln!("skipping: row 53's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1835/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1835's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 53's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3715..=3720 {
            while built.sim.frame < state {
                crate::diff::harness::debug_watch(&built, built.sim.frame);
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 3715 {
                assert!(
                    built.sim.unit_by_o(2, 108).is_some() && built.sim.unit_by_o(2, 19).is_some(),
                    "the barge 2/108 and The Despot 2/19 aboard stand on 3715"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (4, "deaths"), (6, "guys"), (7, "leaders")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
            }
        }
        assert!(
            built.sim.unit_by_o(2, 108).is_none() && built.sim.unit_by_o(1, 66).is_none(),
            "the barge and the raft are gone"
        );
    }

    /// **Row 53's Archers drop the Dromon off their shore for the Merchant**
    /// (item 4741, `docs/RECGAME.md` §13.2, `docs/COMBAT.md` §17): run1847,
    /// the row's whole take. who=2's Archers `2/68`..`70` (TI 171, land)
    /// attack the Dromon `1/68` (TI 324, sea) as it sails out of range on
    /// 3935. `Unit::find_attack_pos@00601280:123`–`:143` hands the unit
    /// sweep the asker's own region (`local_3c`), so no spot across the
    /// water is taken; `fight` searches and the squad takes the Merchant
    /// `1/25`. Every units, guys and world range on 3934 to 3940, ours
    /// against theirs, byte for byte: red on the tree before the fix at
    /// units range 4459, record 68, `flags` ours 0x01, theirs 0x81 on 3935.
    #[test]
    fn row_53_s_archers_drop_the_dromon_off_their_shore_on_run1847_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 2) else {
            eprintln!("skipping: row 53's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1847/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1847's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 53's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let target_is = |sim: &sim::Sim, u: usize, who: u8, o: i16| {
            matches!(sim.units[u].combat.target, Some(sim::combat::Obj::Unit(v))
                if sim.units[v].owner == who && sim.units[v].index == o)
        };
        for state in 3934..=3940 {
            while built.sim.frame < state {
                crate::diff::harness::debug_watch(&built, built.sim.frame);
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 3934 {
                let a = built.sim.unit_by_o(2, 68).expect("the Archers 2/68");
                assert!(
                    target_is(&built.sim, a, 1, 68),
                    "2/68 attacks the Dromon 1/68 on 3934"
                );
            }
            if state == 3935 {
                for o in 68..=70 {
                    let a = built.sim.unit_by_o(2, o).expect("the Archers");
                    assert!(
                        target_is(&built.sim, a, 1, 25),
                        "2/{o} takes the Merchant 1/25 on 3935"
                    );
                }
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (6, "guys"), (11, "world")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
            }
        }
    }

    /// **Row 53's Village keeps the round that came down on itself**
    /// (item 4749, `docs/RECGAME.md` §13.2, `docs/COMBAT.md` §39.4):
    /// run1847, the row's whole take. who=1's Village `1/2013`'s round at
    /// who=2's `2/78`, fired on 4083, comes down on 4091's tick inside the
    /// Village's own footprint; `check_hit` names the Village, and
    /// `Ammo::do_damage@00678060:98`-`:100` takes the puncture arm for a
    /// pair that is the shooter's, spends both draws and keeps the round in
    /// slot 1 as spent. Every units, ammo, guys and world range on 4091 to
    /// 4093, ours against theirs, byte for byte: red on the tree before the
    /// fix at ammo on 4092, ours 6 ranges, theirs 9 (slot 1's `flags` 0x01
    /// first), then units and guys on 4093.
    #[test]
    fn row_53_s_village_keeps_the_round_that_came_down_on_itself_on_run1847_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 2) else {
            eprintln!("skipping: row 53's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1847/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1847's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 53's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let word =
            |b: &[u8], k: usize| i32::from_le_bytes(b[3 + 4 * k..7 + 4 * k].try_into().unwrap());
        for state in 4091..=4093 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            if state == 4092 {
                // Theirs' stuck round by value: ammo ranges 0 and 1, slot 1,
                // the Village's, `flags` 1, `cur_time` 0 of 10, the pair on
                // the Village itself.
                let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
                assert_eq!(theirs[0].bytes, [1], "theirs' slot 1 is spent");
                let b = &theirs[1].bytes;
                assert_eq!(
                    (
                        word(b, 7),
                        word(b, 8),
                        word(b, 11),
                        word(b, 13),
                        word(b, 14)
                    ),
                    (0, 10, 1, 1, 2013),
                    "theirs' cur_time, total_time, slot, who, o"
                );
                assert_eq!((word(b, 16), word(b, 17)), (1, 2013), "theirs' whom, ox");
                let v = built
                    .sim
                    .building_by_o(1, 2013)
                    .expect("the Village 1/2013");
                let ours = built
                    .sim
                    .combat
                    .projectiles
                    .iter()
                    .find(|p| p.shooter == sim::combat::Obj::Building(v))
                    .expect("ours keeps the Village's round");
                assert!(ours.spent, "ours' is spent");
            }
            for (li, name) in [(0u8, "units"), (3, "ammo"), (6, "guys"), (11, "world")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 53's Dromon looses from its figure's own point** (item 4753,
    /// `docs/RECGAME.md` §13.2, `docs/COMBAT.md` §22.7): run1847, the row's
    /// whole take. who=2's Dromon `2/28` (TI 324, sea, piece 274) drifts on
    /// tick 4757, its unit from y 29825 to 29826 and its figure behind it,
    /// and looses frame 2's round at who=1's `1/68`.
    /// `Guy::execute_events@005d99c0` hands `execute_game_events` the
    /// figure's `x, y`, so theirs' round leaves (39780, 29996), ammo slot 5
    /// on 4758; ours left the unit's (39780, 29997), and `angle` and the
    /// trailing word followed. Every units, ammo, guys and world range on
    /// 4757 to 4759, byte for byte: red on the tree before the fix at ammo
    /// on 4758, slot 5's body.
    #[test]
    fn row_53_s_dromon_looses_from_its_figure_s_own_point_on_run1847_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 2) else {
            eprintln!("skipping: row 53's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1847/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1847's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 53's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let word =
            |b: &[u8], k: usize| i32::from_le_bytes(b[3 + 4 * k..7 + 4 * k].try_into().unwrap());
        for state in 4757i64..=4759 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            // The Dromon, by name.
            let u = built.sim.unit_by_o(2, 28).expect("2/28");
            let ty = built.sim.units[u].ty.expect("a type");
            assert_eq!(built.sim.tables.unit_types[ty].type_index, 324, "2/28's TI");
            assert_eq!(loaded.unit_names[ty], "Dromon");
            assert_eq!(
                built.sim.units[u].kind.domain,
                sim::territory::attrition::Domain::Sea
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            if state == 4758 {
                // Theirs' slot 5 by value: the Dromon's round at `1/68`,
                // `t 1/7`, leaving (39780, 29996, 52).
                let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
                let b = theirs
                    .iter()
                    .map(|r| &r.bytes)
                    .find(|b| b.len() == 99 && word(b, 11) == 5)
                    .expect("theirs' slot 5");
                assert_eq!(
                    (word(b, 13), word(b, 14), word(b, 16), word(b, 17)),
                    (2, 28, 1, 68),
                    "theirs' who, o, whom, ox"
                );
                assert_eq!((word(b, 7), word(b, 8)), (1, 7), "theirs' clock");
                assert_eq!(
                    (word(b, 1), word(b, 2), word(b, 3)),
                    (39780, 29996, 52),
                    "theirs' launch"
                );
                let ours = built
                    .sim
                    .combat
                    .projectiles
                    .iter()
                    .find(|p| p.shooter == sim::combat::Obj::Unit(u))
                    .expect("ours' round from 2/28");
                assert_eq!(
                    (ours.launch.x, ours.launch.y),
                    (39780, 29996),
                    "ours' launch"
                );
                assert_eq!(built.sim.units[u].pos.y, 29826, "the unit has drifted");
            }
            for (li, name) in [(0u8, "units"), (3, "ammo"), (6, "guys"), (11, "world")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 83's Biplane and row 48's Javelineers leave where theirs do**
    /// (item 4759, `docs/RECGAME.md` §12.3, §14.3): the rounds' rows are the
    /// original's `get_position` sweep. Each row's shooters named by `TI`,
    /// name and domain, theirs' parted record read by value, and every
    /// units, ammo, guys and world range on the parting state and the one
    /// before, byte for byte: red on the tree before the fix at ammo on
    /// 4007 (record 3's body, `launch_y` 27377 against 27376) and on 5607
    /// (record 0's `launch_x` 15972 against 15971, record 4's `sz` 588
    /// against 585).
    #[test]
    fn row_83_s_biplane_and_row_48_s_javelins_leave_where_theirs_do_on_their_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let word =
            |b: &[u8], k: usize| i32::from_le_bytes(b[3 + 4 * k..7 + 4 * k].try_into().unwrap());
        // (battery, place, run, state, shooters by (who, o, TI, name, domain),
        // theirs' parted records by (slot, who, o, launch x, y, z))
        type Shooter = (
            sim::Player,
            i16,
            i32,
            &'static str,
            sim::territory::attrition::Domain,
        );
        let air = sim::territory::attrition::Domain::Air;
        let land = sim::territory::attrition::Domain::Land;
        type Case = (
            &'static Battery,
            usize,
            &'static str,
            i64,
            Vec<Shooter>,
            Vec<[i32; 6]>,
        );
        let cases: [Case; 2] = [
            (
                &FIFTH,
                4,
                "run1784/map-14",
                4007,
                vec![(2, 117, 287, "Biplane", air)],
                vec![[3, 2, 117, 11601, 27376, 1648]],
            ),
            (
                &SEVENTH,
                2,
                "run1848/map-7",
                5607,
                vec![
                    (1, 41, 83, "Javelineers", land),
                    (1, 47, 83, "Javelineers", land),
                ],
                vec![[0, 1, 41, 15971, 10234, 585], [4, 1, 47, 16235, 10881, 585]],
            ),
        ];
        for (b, k, run, parting, shooters, records) in cases {
            let (Some(rcx), _) = paths(b, k) else {
                eprintln!("skipping: {run}'s recording is missing");
                continue;
            };
            let Some(ranges) =
                crate::testenv::experiment(&home.join("ron-golden").join(run), "rontrace.ranges")
            else {
                eprintln!("skipping: {run}'s ranges record is missing");
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
            let mut stream = crate::input::Stream::pump(&rec);
            let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
            for state in parting - 1..=parting {
                while built.sim.frame < state {
                    stream.apply(built.sim.frame as i32, &mut built);
                    built.sim.command().tick();
                }
                for &(who, o, ti, name, domain) in &shooters {
                    let u = built.sim.unit_by_o(who, o).expect("the shooter");
                    let ty = built.sim.units[u].ty.expect("a type");
                    assert_eq!(
                        built.sim.tables.unit_types[ty].type_index, ti,
                        "{who}/{o}'s TI"
                    );
                    assert_eq!(loaded.unit_names[ty], name, "{who}/{o}'s name");
                    assert_eq!(built.sim.units[u].kind.domain, domain, "{who}/{o}'s domain");
                }
                let set = record.first_of(state - 1).expect("the state's set").clone();
                let all = record.ranges(&set).expect("the set's ranges");
                if state == parting {
                    let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
                    for &[slot, who, o, x, y, z] in &records {
                        let b = theirs
                            .iter()
                            .map(|r| &r.bytes)
                            .find(|b| b.len() == 99 && word(b, 11) == slot)
                            .expect("theirs' slot");
                        assert_eq!(
                            (word(b, 13), word(b, 14)),
                            (who, o),
                            "{run} slot {slot}'s shooter"
                        );
                        assert_eq!(
                            (word(b, 1), word(b, 2), word(b, 3)),
                            (x, y, z),
                            "{run} slot {slot}'s launch"
                        );
                    }
                }
                let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
                for (li, name) in [(0u8, "units"), (3, "ammo"), (6, "guys"), (11, "world")] {
                    let ours = lines[usize::from(li)].as_ref().expect(name);
                    let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                    assert_eq!(
                        ours.ranges.len(),
                        theirs.len(),
                        "{run} {name}' ranges on {state}"
                    );
                    for (j, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                        assert_eq!(
                            a.bytes, b.bytes,
                            "{run} {name} range {j} on {state}, record {} {}",
                            a.record, a.field
                        );
                    }
                }
            }
        }
    }

    /// **Row 83's Commando keeps its Sniper on the dead Riflemen's
    /// captain** (item 4765, `docs/RECGAME.md` §12.3): run1784, the ranges
    /// take of row 83's file. who=2's Commando `2/149` (TI 73, land) holds a
    /// paid Sniper (`0x281`) on the Riflemen `1/58` (TI 100), which other
    /// fire kills on 4153; on 4154 `Unit::do_cast@005ebfe0` (`5ec151`..
    /// `5ec182`) hands the order to `1/58`'s `get_captain`, the Riflemen
    /// `1/57` (uid 89), out of range, so a `MOVE_TO` goes in front and the
    /// craft stays spent. Every units, builds, ammo, groups, guys and
    /// leaders range on 4153 to 4158, ours against theirs, byte for byte:
    /// red on the tree before the fix at units range 10687, record 149
    /// (`2/149`), `dest_angle` ours −1073741824, theirs 213319680, on 4154.
    #[test]
    fn row_83_s_commando_keeps_its_sniper_on_the_dead_riflemen_s_captain_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let land = sim::territory::attrition::Domain::Land;
        for state in 4153..=4158 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let named = |w: sim::Player, o: i16| {
                let u = built.sim.unit_by_o(w, o).expect("the unit");
                let ty = built.sim.units[u].ty.expect("a type");
                (
                    u,
                    built.sim.tables.unit_types[ty].type_index,
                    loaded.unit_names[ty].clone(),
                    built.sim.units[u].kind.domain,
                )
            };
            let (commando, ti, name, domain) = named(2, 149);
            assert_eq!((ti, name.as_str(), domain), (73, "Commando", land), "2/149");
            let (riflemen, ti, name, domain) = named(1, 57);
            assert_eq!((ti, name.as_str(), domain), (100, "Riflemen", land), "1/57");
            if state == 4154 {
                assert!(built.sim.unit_by_o(1, 58).is_none(), "1/58 is dead");
                let u = &built.sim.units[commando];
                let kinds: Vec<u8> = u.orders.iter().map(sim::orders::Order::index).collect();
                assert_eq!(kinds, vec![1, 14, 2], "MOVE_TO, the cast, the ATTACK_TO");
                let sim::orders::Body::Cast(c) = u.orders[1].body else {
                    panic!("the cast")
                };
                assert_eq!(
                    (c.spell, c.paid, c.target),
                    (0x281, true, Some(sim::combat::Obj::Unit(riflemen))),
                    "the Sniper on the captain"
                );
                assert_eq!(built.sim.units[riflemen].uid, 89, "1/57's uid");
                assert_eq!(u.mana_burn, 1000, "the craft stays spent");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for li in [0u8, 1, 3, 5, 6, 7] {
                let name = crate::checksum::CHECKSUM_LINES[usize::from(li)].0;
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (j, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {j} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 83's bribed Riflemen: the dead figure leaves the world, the
    /// live ones turn** (item 4769, `docs/RECGAME.md` §12.3): run1784, the
    /// ranges take of row 83's file. On 4469 who=2 bribes a Riflemen squad
    /// of who=1's whose third figure is dead; `Unit::swap_team@006118d0:72`
    /// sends that copy, `2/41` (uid 227), through `remove_from_world`, so
    /// it heads no chain, and moves the live copies with `set_new_location
    /// (…, 1, 1)`, whose turn snaps `last_angle`. Every units, builds, guys
    /// and world range on 4469 to 4472, ours against theirs, byte for byte:
    /// red on the tree before the fix at units range 6658, record 39
    /// (`2/39`), `up` ours 41, theirs −1, on 4470.
    #[test]
    fn row_83_s_bribed_riflemen_drop_their_dead_figure_from_the_world_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let land = sim::territory::attrition::Domain::Land;
        let line = |n: &str| {
            crate::checksum::CHECKSUM_LINES
                .iter()
                .position(|l| l.0 == n)
                .expect(n)
        };
        for state in 4469..=4472 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state >= 4470 {
                let named = |o: i16| {
                    let u = built.sim.unit_by_o(2, o).expect("the unit");
                    let ty = built.sim.units[u].ty.expect("a type");
                    (
                        u,
                        built.sim.tables.unit_types[ty].type_index,
                        loaded.unit_names[ty].clone(),
                        built.sim.units[u].kind.domain,
                    )
                };
                let (captain, ti, name, domain) = named(39);
                assert_eq!((ti, name.as_str(), domain), (100, "Riflemen", land), "2/39");
                let (second, ti, name, domain) = named(40);
                assert_eq!((ti, name.as_str(), domain), (100, "Riflemen", land), "2/40");
                let dead = built
                    .sim
                    .units
                    .iter()
                    .position(|u| u.owner == 2 && u.index == 41 && u.uid == 227)
                    .expect("the dead copy 2/41");
                assert!(!built.sim.units[dead].alive(), "2/41 is born dead");
                let (up, down, ..) = built.sim.unit_chain_words(dead);
                assert_eq!((up, down), (-1, -1), "2/41 is off the world's chain");
                assert_eq!(built.sim.unit_chain_words(captain).0, -1, "2/39's up");
                if state == 4470 {
                    let last = built.sim.units[second].guys[0].last.map(|l| l.1.0);
                    assert_eq!(last, Some(-1191444480), "2/40's last_angle");
                }
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for name in ["units", "builds", "guys", "world"] {
                let li = line(name);
                let ours = lines[li].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (j, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {j} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 83's Artillery re-searches under its group's attack-move and
    /// keeps it** (item 4770, `docs/RECGAME.md` §12.3): run1784, the ranges
    /// take of row 83's file. who=1's Artillery `1/103` (`TI` 269, land)
    /// walks its group's `GROUP_ATTACK_TO` and takes an attack on `2/2022`
    /// on 4623; on 4624 `Unit::fight@005fd4d0`'s packer arm runs
    /// `find_new_target`, whose add finds the attack-move bared by the kill
    /// and goes `QUEUE_FIRST` over it, so the unit stays on duty and the
    /// chase's `MOVE_TO` goes in front. Every units, builds, guys and world
    /// range on 4623 to 4626, ours against theirs, byte for byte: red on the
    /// tree before the fix at units range 2582, record 103, `z` ours 7,
    /// theirs 14, on 4624.
    /// **Row 93's flak rolls the reload idle on its order's target**
    /// (item 4779, `docs/RECGAME.md` §13.3): run1799, the ranges take of
    /// row 93's file. On 4811 who=1's `1/109` (TI 283, `FLAKGUNGERMAN`,
    /// land) is recharging 22 on a fresh `ATTACK` at `2/101` while guy 0
    /// and `combat.target` still name `2/58`; `Unit::fight@005fd4d0:111`
    /// tests the order's `+0x8`/`+0xc` against guy 0's `+0x8e`/`+0x9f` and
    /// rolls `Guy::set_anim+0x97a < Unit::fight+0x169`. Ours tested the
    /// copy, spent no draw, and the road search's jitter and every round's
    /// scatter after it were one draw early. Every ammo range on 4812 and
    /// 4813 and every guys range on 4812 (guys part on 4813, at `1/90`'s
    /// figure, item 4775's), ours against theirs, byte for byte: red on the tree
    /// before the fix at ammo range 3 on 4812, record 3 (`1/93` at `2/88`),
    /// `land_y` ours 17828, theirs 17833.
    #[test]
    fn row_93_s_flak_rolls_the_reload_idle_on_its_order_s_target_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1799/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let line = |n: &str| {
            crate::checksum::CHECKSUM_LINES
                .iter()
                .position(|l| l.0 == n)
                .expect(n)
        };
        for state in 4811..=4813 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 4811 {
                let u = built.sim.unit_by_o(1, 109).expect("1/109");
                let ty = built.sim.units[u].ty.expect("a type");
                assert_eq!(
                    (
                        built.sim.tables.unit_types[ty].type_index,
                        built.sim.units[u].kind.domain,
                        built.sim.units[u].combat.recharging,
                    ),
                    // 23 entering; `Unit::process` counts it to 22 before
                    // the gate.
                    (283, sim::territory::attrition::Domain::Land, 23),
                    "1/109 on 4811"
                );
                continue;
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            // Guys part on 4813 at `1/90`'s figure, the approach (item 4775).
            let names: &[&str] = if state == 4812 {
                &["ammo", "guys"]
            } else {
                &["ammo"]
            };
            for &name in names {
                let li = line(name);
                let ours = lines[li].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (j, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {j} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 93's Supply Wagon stands off its head order's target**
    /// (item 4775, `docs/RECGAME.md` §13.3): run1799, the ranges take of
    /// row 93's file. On 4811 who=1's `1/90` (TI 63, Supply Wagon, land),
    /// attack-less in group 66, runs `Unit::do_attack@005f1b80`'s grouped
    /// arm under the head `ATTACK 2/101` while its `combat.target` copy
    /// names the `2/88` a `QUEUE_LAST` append queued behind it. The
    /// original reads the order's `+8`/`+0xc` and stands off `2/101`. Every
    /// units range of record 90 on 4812, ours against theirs at the same
    /// index (records 0 to 89 agree there): red on the tree before the fix
    /// at `order.move`, `x` ours 20568, theirs 19368.
    #[test]
    fn row_93_s_supply_wagon_stands_off_its_head_order_s_target_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1799/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 4811 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let u = built.sim.unit_by_o(1, 90).expect("1/90");
        let ty = built.sim.units[u].ty.expect("a type");
        assert_eq!(
            (
                built.sim.tables.unit_types[ty].type_index,
                built.sim.units[u].kind.domain,
                built.sim.tables.unit_types[ty].combat.attack,
            ),
            (63, sim::territory::attrition::Domain::Land, 0),
            "1/90 on 4811"
        );
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        let set = record.first_of(4811).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        let ours = lines[0].as_ref().expect("units");
        let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
        let mut seen = 0;
        for (j, a) in ours
            .ranges
            .iter()
            .enumerate()
            .filter(|(_, a)| a.record == 90)
        {
            assert_eq!(
                a.bytes, theirs[j].bytes,
                "units range {j} on 4812, record 90 {}",
                a.field
            );
            seen += 1;
        }
        assert!(seen > 20, "record 90's ranges on 4812: {seen}");
    }

    /// **Row 93's Volksgrenadiers chase their head order's target**
    /// (item 4785, `docs/RECGAME.md` §13.3): run1799, the ranges take of
    /// row 93's file. On 4811 who=1's `1/92`, `1/100` and `1/116` (TI 109,
    /// Volksgrenadiers, land, an attack) run `Unit::fight@005fd4d0`'s chase
    /// under the head `ATTACK 2/101`, while `1/92`'s `combat.target` copy
    /// names the `2/88` a `QUEUE_LAST` append queued behind it. The
    /// original's `fight` takes the order's `+8`/`+0xc` from `do_attack`
    /// and stands `1/92` off `2/101`, and the other two take the spots
    /// after it. Every units range of records 92, 100 and 116 on 4812, ours
    /// against theirs at the same index: red on the tree before the fix
    /// at record 92's `collide_frame..play`, `orders_x` ours 17688, theirs
    /// 18072.
    #[test]
    fn row_93_s_volksgrenadiers_chase_their_head_order_s_target_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1799/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 4811 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        for o in [92, 100, 116] {
            let u = built.sim.unit_by_o(1, o).expect("the Volksgrenadier");
            let ty = built.sim.units[u].ty.expect("a type");
            assert_eq!(
                (
                    built.sim.tables.unit_types[ty].type_index,
                    built.sim.units[u].kind.domain,
                    built.sim.tables.unit_types[ty].combat.attack != 0,
                ),
                (109, sim::territory::attrition::Domain::Land, true),
                "1/{o} on 4811"
            );
        }
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        let set = record.first_of(4811).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        let ours = lines[0].as_ref().expect("units");
        let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
        assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on 4812");
        let mut seen = 0;
        for (j, a) in ours
            .ranges
            .iter()
            .enumerate()
            .filter(|(_, a)| [92, 100, 116].contains(&a.record))
        {
            assert_eq!(
                a.bytes, theirs[j].bytes,
                "units range {j} on 4812, record {} {}",
                a.record, a.field
            );
            seen += 1;
        }
        assert!(seen > 60, "records 92, 100, 116's ranges on 4812: {seen}");
    }

    /// **Row 93's Flamethrowers hold the one attack their search finds**
    /// (item 4787, `docs/RECGAME.md` §13.3): run1799, the ranges take of
    /// row 93's file. On 4816 who=1's `1/93`, `1/98` and `1/106` (TI 131,
    /// Flamethrower, land, Aggressive) drop their head `ATTACK 2/88` in
    /// `Unit::fight@005fd4d0`'s invalid-target arm over two more and a
    /// `MOVE`. The arm is `find_new_target` whole, and
    /// `find_nearby_target`'s add is `QUEUE_NEW` for a stance that is not
    /// `DEFENSIVE`, so theirs hold one `ATTACK` on 4817 and path length 0.
    /// Every units range of records 93, 98 and 106 on 4817, ours against
    /// theirs at the same index: red on the tree before the fix on the
    /// range count, ours 10113, theirs 10068.
    #[test]
    fn row_93_s_flamethrowers_hold_the_one_attack_their_search_finds_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1799/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 4816 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        for o in [93, 98, 106] {
            let u = built.sim.unit_by_o(1, o).expect("the Flamethrower");
            let ty = built.sim.units[u].ty.expect("a type");
            assert_eq!(
                (
                    built.sim.tables.unit_types[ty].type_index,
                    built.sim.units[u].kind.domain,
                    built.sim.tables.unit_types[ty].combat.attack != 0,
                ),
                (131, sim::territory::attrition::Domain::Land, true),
                "1/{o} on 4816"
            );
        }
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        let set = record.first_of(4816).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        let ours = lines[0].as_ref().expect("units");
        let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
        assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on 4817");
        let mut seen = 0;
        for (j, a) in ours
            .ranges
            .iter()
            .enumerate()
            .filter(|(_, a)| [93, 98, 106].contains(&a.record))
        {
            assert_eq!(
                a.bytes, theirs[j].bytes,
                "units range {j} on 4817, record {} {}",
                a.record, a.field
            );
            seen += 1;
        }
        assert!(seen > 60, "records 93, 98, 106's ranges on 4817: {seen}");
    }

    /// **Row 93's marchers measure their overreach to their order's
    /// target** (item 4793, `docs/RECGAME.md` §13.3, `docs/COLLISION.md`
    /// §4.3): run1799, the ranges take of row 93's file. On 4818 who=1's
    /// `1/45` (TI 109, land, group 66) steps to (23838, 7140), and its
    /// sweep reaches its group-mate `1/119`, both on an `ATTACK 2/101`
    /// action under a `MOVE` head. `detect_unit_collision@00617060`'s
    /// attackers' row measures from the step to the action's
    /// `TargetOrder` (`2/101`, far beyond range), not to the unit's
    /// `combat.target`, so theirs walks on soft (`unit_masks & 0x100000`)
    /// where ours, measuring to a nearer unit, stood on `collide_o` 119.
    /// Every units range of records 45, 110 and 119 on 4819, ours against
    /// theirs at the same index.
    #[test]
    fn row_93_s_marchers_measure_their_overreach_to_their_order_s_target_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1799/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        while built.sim.frame < 4818 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        for o in [45, 119] {
            let u = built.sim.unit_by_o(1, o).expect("the marcher");
            let ty = built.sim.units[u].ty.expect("a type");
            assert_eq!(
                (
                    built.sim.tables.unit_types[ty].type_index,
                    built.sim.units[u].kind.domain,
                ),
                (109, sim::territory::attrition::Domain::Land),
                "1/{o} on 4818"
            );
        }
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        let set = record.first_of(4818).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
        let ours = lines[0].as_ref().expect("units");
        let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
        assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on 4819");
        let mut seen = 0;
        for (j, a) in ours
            .ranges
            .iter()
            .enumerate()
            .filter(|(_, a)| [45, 110, 119].contains(&a.record))
        {
            assert_eq!(
                a.bytes, theirs[j].bytes,
                "units range {j} on 4819, record {} {}",
                a.record, a.field
            );
            seen += 1;
        }
        assert!(seen > 60, "records 45, 110, 119's ranges on 4819: {seen}");
    }

    #[test]
    fn row_83_s_artillery_keeps_its_group_s_attack_move_under_a_re_search_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let line = |n: &str| {
            crate::checksum::CHECKSUM_LINES
                .iter()
                .position(|l| l.0 == n)
                .expect(n)
        };
        for state in 4623..=4626 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let u = built.sim.unit_by_o(1, 103).expect("1/103");
            let ty = built.sim.units[u].ty.expect("a type");
            assert_eq!(
                (
                    built.sim.tables.unit_types[ty].type_index,
                    loaded.unit_type_names[ty].as_str(),
                    built.sim.units[u].kind.domain,
                ),
                (269, "Artillery", sim::territory::attrition::Domain::Land),
                "1/103"
            );
            let kinds: Vec<u8> = built.sim.units[u]
                .orders
                .iter()
                .map(|o| o.index())
                .collect();
            if state == 4623 {
                assert_eq!(kinds, [10, 21], "1/103's orders on 4623");
            }
            if state == 4624 {
                assert_eq!(kinds, [1, 10, 21], "1/103's orders on 4624");
                assert_eq!(built.sim.units[u].path.len(), 7, "1/103's path on 4624");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for name in ["units", "builds", "guys", "world"] {
                let li = line(name);
                let ours = lines[li].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (j, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {j} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 83's site that goes back keeps the tiles who=2's Village still
    /// covers** (item 4778, `docs/RECGAME.md` §12.3): run1784, the ranges
    /// take of row 83's file. who=1's unstarted site `1/2048` (5×5, corner
    /// (61, 73)) and who=2's unstarted Village `2/2042` (7×7, corner
    /// (61, 77)) share row 77's tiles 61 to 65, each `PLACED | PLACED_TWICE`
    /// (0xc0) on both sides through 4697. On 4698 `1/2048` closes, and
    /// `Wall::start_me@0063d790(0)` keeps both bits on a twice-placed tile
    /// while `find_building_placed_at(t, −1, o, who)` finds another building
    /// over it. Every units, builds, guys and world range on 4697 to 4700,
    /// ours against theirs, byte for byte: red on the tree before the fix at
    /// world range 3624, the mask, on 4698 (bytes 37082..37090 ours 0x00,
    /// theirs 0xc0).
    #[test]
    fn row_83_s_site_that_goes_back_keeps_the_village_s_shared_tiles_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let line = |n: &str| {
            crate::checksum::CHECKSUM_LINES
                .iter()
                .position(|l| l.0 == n)
                .expect(n)
        };
        for state in 4697..=4700 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let site = built
                .sim
                .buildings
                .iter()
                .position(|b| b.owner == 1 && b.index == 2048);
            let village = built
                .sim
                .buildings
                .iter()
                .position(|b| b.owner == 2 && b.index == 2042);
            let village = village.expect("2/2042");
            assert!(
                !built.sim.buildings[village].started,
                "2/2042 is unstarted on {state}"
            );
            assert_eq!(
                site.is_some_and(|b| built.sim.buildings[b].alive),
                state < 4698,
                "1/2048 stands to 4697 and has gone back on 4698"
            );
            for x in 61..=65 {
                assert_eq!(
                    built.sim.world.tile_mask(sim::Pos::new(x, 77)) & 0xc0,
                    0xc0,
                    "tile ({x}, 77) on {state}"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for name in ["units", "builds", "guys", "world"] {
                let li = line(name);
                let ours = lines[li].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (j, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {j} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 83's Artillery seats its crew with `last` on the seat** (item
    /// 4782, `docs/ANIM.md` §5.2, `docs/RECGAME.md` §12.3): run1784, the
    /// ranges take of row 83's file. who=1's Artillery `1/103` (`TypeIndex`
    /// 269) swings with figure 0 in the attack category through 5656, its
    /// tracked crew figure guy 1 standing on its destination (12006, 27716).
    /// On 5657 figure 0's facing turns, guy 1's destination moves to (12004,
    /// 27715), and `Guy::inc_time@005d9e10`'s crew arm seats it there with
    /// `Guy::set_new_location(crew, des, 1)`, whose `1` writes `last_x/y/z`
    /// and no angle. Every units and guys range on 5656 to 5659, ours
    /// against theirs, byte for byte: red on the tree before the fix at units
    /// range 3871 and guys range 780 on 5657 (`last_x` ours 12006, theirs
    /// 12004; `last_y` ours 27716, theirs 27715).
    #[test]
    fn row_83_s_artillery_seats_its_crew_with_last_on_the_seat_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let line = |n: &str| {
            crate::checksum::CHECKSUM_LINES
                .iter()
                .position(|l| l.0 == n)
                .expect(n)
        };
        for state in 5656..=5659 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let u = built
                .sim
                .units
                .iter()
                .position(|u| u.alive() && u.owner == 1 && u.index == 103)
                .expect("1/103");
            let unit = &built.sim.units[u];
            assert_eq!(
                built.unit_type_names[unit.ty.expect("its type")],
                "Artillery"
            );
            let crew = &unit.guys[1];
            let seat = crew.follow.expect("guy 1 is tracked").des;
            let want = if state < 5657 {
                sim::Pos::new(12006, 27716)
            } else {
                sim::Pos::new(12004, 27715)
            };
            assert_eq!(seat, want, "guy 1's seat on {state}");
            assert_eq!(
                crew.last.map(|(p, _)| p),
                Some(want),
                "guy 1's last on {state}"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for name in ["units", "guys"] {
                let li = line(name);
                let ours = lines[li].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (j, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {j} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 83's Flamethrower burns stand-in citizens out of a garrisoned
    /// city** (item 4784, `docs/COMBAT.md` §7.4, `docs/RECGAME.md` §12.3):
    /// run1784, the ranges take of row 83's file. On 5995 who=1's
    /// Flamethrower `1/180` (`TypeIndex` 0x83's lineage, land) strikes
    /// who=2's Small City `2/2040` with `2/1` inside, and
    /// `Object::do_damage@0064a480:953`–`:1050` ejects it and burns three
    /// of who=2's Citizens, `2/171`, `2/179` and `2/180`. Every builds,
    /// deaths, leaders and world range on 5995 to 5997, ours against
    /// theirs, byte for byte: red on the tree before the fix on 5996 at
    /// builds range 5003 (`build_masks` ours 0x1030, theirs 0x5030), leaders
    /// range 265 (leader 2's `flags`, 0x3 against 0x800003), and a deaths
    /// list three records short.
    #[test]
    fn row_83_s_flamethrower_burns_citizens_out_of_a_garrisoned_city_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let line = |n: &str| {
            crate::checksum::CHECKSUM_LINES
                .iter()
                .position(|l| l.0 == n)
                .expect(n)
        };
        for state in 5995..=5997 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 5995 {
                let u = built
                    .sim
                    .units
                    .iter()
                    .position(|u| u.alive() && u.owner == 1 && u.index == 180)
                    .expect("1/180");
                let unit = &built.sim.units[u];
                assert_eq!(
                    built.unit_type_names[unit.ty.expect("its type")],
                    "Flamethrower"
                );
                let b = built
                    .sim
                    .buildings
                    .iter()
                    .position(|b| b.alive && b.owner == 2 && b.index == 2040)
                    .expect("2/2040");
                assert_eq!(
                    unit.combat.target,
                    Some(sim::combat::Obj::Building(b)),
                    "1/180 burns 2/2040"
                );
                assert!(
                    !built.sim.buildings[b].garrison.is_empty(),
                    "2/2040 holds someone"
                );
            }
            if state == 5996 {
                for o in [171, 179, 180] {
                    let dead = built
                        .sim
                        .units
                        .iter()
                        .rev()
                        .find(|u| u.owner == 2 && u.index == o)
                        .expect("the burned citizen");
                    assert!(!dead.alive(), "2/{o} burned");
                    assert_eq!(built.unit_type_names[dead.ty.expect("its type")], "Citizen");
                }
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for name in ["builds", "deaths", "leaders", "world"] {
                let li = line(name);
                let ours = lines[li].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (j, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {j} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 83's Airbase does not count an enemy air-defense site as a
    /// defense** (item 4736, `docs/RECGAME.md` §12.3): run1784, the ranges
    /// take of row 83's file. who=1 places the AIRDEFENSE site `1/2046`
    /// (`TypeIndex` 0x20b) on 3783, nine tiles from its wonder `1/2026`, and
    /// on 3791 (`(3791 + 2033) % 32 == 0`) who=2's Airbase `2/2033` scores
    /// the wonder anyway: `ObjectsData::find_building@0065d260` skips an
    /// object whose vslot `0x4c` (`flags & 4`, the built bit) answers 0. The
    /// wonder is past every plane's reach, so none goes; ours skipped the
    /// wonder for the site, took who=1's city 8,040 off and sent all five.
    /// Every units and builds range on 3790 to 3792, ours against theirs,
    /// byte for byte: red on the tree before the fix at units range 8311,
    /// record 90 (the Biplane `2/90`), `orders.count` ours 1, theirs 0 on 3792.
    #[test]
    fn row_83_s_airbase_does_not_count_an_air_defense_site_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 83's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3790..=3792 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (1, "builds")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // The site by name: who=1's builds record 2046, `flags` 0x41
            // on theirs (alive, detect; not started, not built).
            let builds = lines[1].as_ref().expect("builds");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            let k = builds
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, r)| r.record == 2046 && r.field == "who..y_internal")
                .find(|(k, _)| theirs[*k].bytes[0] == 1)
                .map(|(k, _)| k)
                .expect("1/2046");
            let f = (0..k)
                .rev()
                .find(|&j| builds.ranges[j].field == "flags")
                .expect("1/2046's flags");
            assert_eq!(theirs[f].bytes[..], [0x41], "1/2046's flags on {state}");
            // The Biplane by name: who=2's unit record 90, no order.
            let units = lines[0].as_ref().expect("units");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            let k = units
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, r)| r.record == 90 && r.field == "who..y_internal")
                .find(|(k, _)| theirs[*k].bytes[0] == 2)
                .map(|(k, _)| k)
                .expect("2/90");
            let j = (k..units.ranges.len())
                .find(|&j| units.ranges[j].field == "orders.count")
                .expect("2/90's orders");
            assert_eq!(
                &theirs[j].bytes[..],
                &[0, 0, 0, 0],
                "2/90's orders on {state}"
            );
        }
        let site = built.sim.building_by_o(1, 2046).expect("1/2046");
        assert_eq!(
            built.sim.building_ident(site),
            sim::cities::build::Ident::AirDefense
        );
        assert!(
            built.sim.buildings[site].alive && !built.sim.buildings[site].active,
            "1/2046 is a site"
        );
        let u = built.sim.unit_by_o(2, 90).expect("2/90");
        assert_eq!(
            loaded.unit_type_names[built.sim.units[u].ty.expect("its type")],
            "Biplane"
        );
        assert!(!built.sim.units[u].on_map, "2/90 is in its base");
    }

    /// **Row 83's Airbase keeps its Biplane in when an enemy wonder out of
    /// reach outscores the city** (item 4562, `docs/RECGAME.md` §12.3):
    /// run1784, the ranges take of row 83's file. who=2's computer sortie
    /// at its Airbase `2/2018` on frame 3358 (`(3358 + 2018) % 32 == 0`)
    /// scores who=1's wonder `1/2026` at 217, `(0 / 1000 + 1000) × 10 /
    /// (d / 768 + 1)`, over its own city's: `Object::do_launch@0064f3b0`'s
    /// wonders loop (`64fb6a`..`64fda4`). The wonder is past the Biplane
    /// `2/117`'s reach, so its orders are cleared and it takes none, and
    /// it stays in the base; ours scored the cities alone and sent it on
    /// patrol. Every units and builds range on 3358 to 3360, ours against
    /// theirs, byte for byte: red on the tree before the fix at units range
    /// 7702, record 117, `orders.count` ours 1, theirs 0 on 3359.
    #[test]
    fn row_83_s_airbase_keeps_its_biplane_when_a_wonder_outscores_the_city_on_run1784_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            eprintln!("skipping: row 83's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1784's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 83's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3358..=3360 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (1, "builds")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // The Biplane by name: who=2's unit record 117, theirs'
            // `TypeIndex` 0x11f, no order on its stack.
            let units = lines[0].as_ref().expect("units");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            let k = units
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, r)| r.record == 117 && r.field == "who..y_internal")
                .find(|(k, _)| theirs[*k].bytes[0] == 2)
                .map(|(k, _)| k)
                .expect("2/117");
            assert_eq!(
                &theirs[k + 1].bytes[..],
                &0x11fi32.to_le_bytes(),
                "2/117's TypeIndex"
            );
            let j = (k..units.ranges.len())
                .find(|&j| units.ranges[j].field == "orders.count")
                .expect("2/117's orders");
            assert_eq!(
                &theirs[j].bytes[..],
                &[0, 0, 0, 0],
                "2/117's orders on {state}"
            );
            let u = built.sim.unit_by_o(2, 117).expect("2/117");
            assert_eq!(
                loaded.unit_type_names[built.sim.units[u].ty.expect("its type")],
                "Biplane"
            );
            assert!(
                !built.sim.units[u].on_map,
                "2/117 is in its base on {state}"
            );
            // The base holds it: who=2's builds record 2018's
            // `inside_down` (`+0x28`, byte 8 of `myhits..launch_frames`) is 117
            // on both sides.
            let builds = lines[1].as_ref().expect("builds");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            let k = builds
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, r)| r.record == 2018 && r.field == "who..y_internal")
                .find(|(k, _)| theirs[*k].bytes[0] == 2)
                .map(|(k, _)| k)
                .expect("2/2018");
            let j = (k..builds.ranges.len())
                .find(|&j| builds.ranges[j].field == "myhits..launch_frames")
                .expect("2/2018's inside_down");
            assert_eq!(
                &theirs[j].bytes[8..10],
                &117i16.to_le_bytes(),
                "2/2018's inside_down on {state}"
            );
        }
        // The two buildings the sortie weighed, by type, and the wonder's
        // figure: undamaged, ×10 for who=2's team trailing on wonder
        // points, over 46 steps of 768 from the base.
        let base = built.sim.building_by_o(2, 2018).expect("2/2018");
        let wonder = built.sim.building_by_o(1, 2026).expect("1/2026");
        let (bb, wb) = (&built.sim.buildings[base], &built.sim.buildings[wonder]);
        assert_eq!(loaded.build_type_names[bb.ty.expect("its type")], "Airbase");
        assert!(
            built.sim.is_wonder_building(wb.ty.expect("its type")),
            "1/2026 is a wonder"
        );
        assert!(wb.active && wb.damage == 0, "1/2026 stands whole");
        let d = sim::world::vector_dist(wb.pos.x - bb.pos.x, wb.pos.y - bb.pos.y);
        assert_eq!(d / 768 + 1, 46);
        assert_eq!((wb.damage / 1000 + 1000) * 10 / (d / 768 + 1), 217);
    }

    /// Run1784 enters the caravan danger and restart functions for the first
    /// time on tick 3714. The fatal hit on 2/78 rebuilds the road before its
    /// animation is selected, so all three casualty figures use animation 17.
    #[test]
    fn row_83_rebuilds_the_trade_road_before_choosing_the_caravan_death_animation() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 4) else {
            return;
        };
        let Some(path) =
            crate::testenv::experiment(&home.join("ron-golden/run1784/map-14"), "rontrace.ranges")
        else {
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 83");
        let loaded = crate::load::load(&inst).expect("install");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&path).expect("run1784");
        for state in 3713..=3717 {
            while built.sim.frame < state {
                let frame = built.sim.frame;
                stream.apply(frame as i32, &mut built);
                if frame == 3714 {
                    // A unit's kill on its victim's home ground does not warn the routes.
                    let mut home = built.sim.clone();
                    let u = home.unit_by_o(2, 78).expect("the caravan");
                    let pos = home.units[u].pos;
                    assert_eq!(home.world.owner_at(pos), sim::Owner::Ambiguous);
                    home.world
                        .set_owner(pos.cell(), sim::Owner::Player(2), sim::Owner::None);
                    home.command().tick();
                    let death = home
                        .combat
                        .deaths
                        .iter()
                        .find(|d| d.who == 2 && d.o == 78)
                        .expect("same casualty");
                    assert_eq!(death.cur_anim, 18);
                }
                built.sim.trace.trace_phases = frame == 3714;
                built.tick();
                if frame == 3714 {
                    let sites = &built.frame_sites.last().expect("fatal tick").1;
                    assert_eq!(sites.len(), 3246);
                    assert!(
                        sites[43..3244]
                            .iter()
                            .all(|s| s == "PathFinder::calc_road_cost+0x46")
                    );
                    assert_eq!(sites[3244], "Unit::close+0xcb6");
                    assert_eq!(built.sim.rng.seed, 0xef619cd8);
                }
            }
            let set = record.first_of(state - 1).expect("state").clone();
            let all = record.ranges(&set).expect("ranges");
            let ours = built.sim.checksum_deaths().expect("death pool");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 4).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "pool width at {state}");
            for (a, b) in ours.ranges.iter().zip(theirs) {
                assert_eq!(
                    a.bytes, b.bytes,
                    "death {} {} at {state}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 103's caravan road is laid on the frame after the budget**
    /// (item 4544, `docs/ROADS.md` §8.3): run1783, the ranges take of
    /// row 103's file. A caravan's road search costs 3,207, 3,202 and
    /// 3,203 nodes on trace frames 1747 to 1749, node for node on both
    /// sides, and pops its goal on 1749 with 0xc80 spent. Theirs parks it
    /// (`astar_caravan_road@00685990`, `6860af`) and lays the road on
    /// 1750 having costed nothing; ours laid it on 1749, thirteen cells
    /// from (44, 18) to (49, 24) a state early. Every world range on states
    /// 1749 to 1751, ours against theirs, byte for byte: red on the tree
    /// before the fix at range 1148, record 1124, `cell` byte 0, `ROAD`
    /// ours 0x80, theirs 0.
    #[test]
    fn row_103_s_caravan_road_is_laid_the_frame_after_the_budget_on_run1783_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 5) else {
            eprintln!("skipping: row 103's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1783/map-18");
        let (Some(ranges), Some(log)) = (
            crate::testenv::experiment(&map, "rontrace.ranges"),
            crate::testenv::experiment(&map, "rontrace.log"),
        ) else {
            eprintln!("skipping: run1783's ranges record or trace is missing");
            return;
        };
        let tr = crate::trace::Trace::read(&log)
            .expect("run1783's trace reads")
            .expect("a trace");
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 103's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        built.sim.trace.trace_costs = true;
        let road = sim::world::Cell::new(44, 18);
        for (state, nodes, laid) in [(1749, 3202, false), (1750, 3203, false), (1751, 0, true)] {
            while built.sim.frame < state {
                built.sim.trace.road_marks.clear();
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            // The frame before the state: its road nodes, both sides.
            let ours_nodes = std::mem::take(&mut built.sim.trace.road_marks);
            let theirs_nodes = tr.road_nodes(state - 1);
            assert_eq!(
                theirs_nodes.len(),
                nodes,
                "theirs' road nodes on {}",
                state - 1
            );
            assert_eq!(ours_nodes, theirs_nodes, "the road nodes on {}", state - 1);
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "world's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "world range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // The road's first cell by name: record 1124, `flags`' low byte.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 1124 && r.field == "cell")
                .expect("cell 1124");
            let want = if laid { 0x80 } else { 0 };
            assert_eq!(theirs[k].bytes[0] & 0x80, want, "theirs' ROAD on {state}");
            assert_eq!(
                built.sim.world.cell_data(road).flags & sim::ids::cell::ROAD,
                u16::from(want),
                "ours' ROAD on {state}"
            );
        }
    }

    /// **Row 103's army record keeps its role when a squad is pushed out**
    /// (item 4551, `docs/GROUPS.md` §3.4): run1783, the ranges take of row
    /// 103's file. On 2556 who=2's Infantry `2/69` disembarks and
    /// `disembark_squad` pushes it; `push_group`'s second walk asks army
    /// 1's group (pool slot 3, record 131) to `Group::kill@00714110` it,
    /// which stamps and runs the speed tail and calls no `find_role`. So
    /// theirs' record 131 lists `2/65`, `2/66`, `2/58` on 2557 and still
    /// reads `role` 0x150d00, the Infantry's `FOOT | INFANTRY` bits in it;
    /// ours re-roled it 0x050500 in the army's recount. Every groups range
    /// on states 2556 to 2558, ours against theirs, byte for byte: red on
    /// the tree before the fix at range 215 on 2557, record 131, `id..march`
    /// bytes 49 and 50, ours 0x05 0x05, theirs 0x0d 0x15.
    #[test]
    fn row_103_s_army_record_keeps_its_role_when_a_squad_leaves_on_run1783_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 5) else {
            eprintln!("skipping: row 103's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1783/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1783's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 103's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [2556i64, 2557, 2558] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_groups();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 5).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "groups' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "groups range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Record 131 by name: `num` (byte 8) and `role` (bytes 48..52).
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 131 && r.field == "id..march")
                .expect("record 131");
            let word = |n: usize| u32::from_le_bytes(theirs[k].bytes[n..n + 4].try_into().unwrap());
            let (num, role) = (word(8), word(48));
            let want = match state {
                2556 => 4,
                2557 => 3,
                _ => 6,
            };
            assert_eq!(num, want, "theirs' record 131 `num` on {state}");
            assert_eq!(role, 0x150d00, "theirs' record 131 `role` on {state}");
        }
    }

    /// **Row 103's Armored Scout Car fires from its turret's muzzle** (item
    /// 4559, `docs/RECGAME.md` §12.3): run1783, the ranges take of row 103's
    /// file. On 2859 who=1's Armored Scout Car `1/35` (unit 223 of our
    /// array; TI 218, the Asian art style's piece 1224) looses its
    /// `CHAR_ATTACK2` round; with no row for the piece it left from its own
    /// square, and the ammo line parted on 2860 at `launch.x`, ours 8952,
    /// theirs 8994. The piece is 169's model, anims and scale
    /// (`sim::data::pivot`'s `SAME_AS`), so the round leaves through the
    /// pivot arm, from (8994, 15803, 236): every ammo range on 2858..=2870
    /// byte for byte.
    #[test]
    fn row_103_s_armored_scout_car_fires_from_its_turret_on_run1783_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 5) else {
            eprintln!("skipping: row 103's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1783/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1783's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 103's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2858..=2870 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 2860 {
                let p = built
                    .sim
                    .combat
                    .projectiles
                    .iter()
                    .find(|p| p.slot == 0)
                    .expect("the round in slot 0");
                let sim::combat::Obj::Unit(u) = p.shooter else {
                    panic!("a unit's round");
                };
                let x = &built.sim.units[u];
                assert_eq!((x.owner, x.index), (1, 35), "the shooter is 1/35");
                assert_eq!(x.type_index, 218, "1/35 is an Armored Scout Car");
                assert_eq!(x.guys[0].gpiece, 1224, "1/35's piece");
                assert_eq!((p.launch.x, p.launch.y, p.sz), (8994, 15803, 236));
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let theirs: Vec<_> = record
                .ranges(&set)
                .expect("the set's ranges")
                .into_iter()
                .filter(|r| r.line == 3)
                .collect();
            let ours = built.sim.checksum_ammo().expect("ours' ammo line");
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "ammo range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 103's President clears his crew's discs by their own cells'
    /// region** (item 4567, `docs/COLLISION.md` §2): run1783, the ranges
    /// take of row 103's file. On 2983 who=1's President `1/14` (TI 355),
    /// aboard Transport Freighter `1/120` since 2490, becomes the CEO (TI
    /// 357). `Unit::set_type@00612fa0`'s second kill loop hands crew
    /// figures 1 and 2 to `Objects::kill_guy@00659410`, which clears
    /// `radius[coll_size]` around each figure's unit cell, gated by the
    /// figure's **world cell's plain `region`** (`WData +0x4`). Figure 2
    /// stands at unit cell (299, 640), on the ocean half of coastal cell
    /// (18, 40), where `get_tregion` answers the sea's `region2`; ours
    /// gated by that and cleared nothing there. Every world range on states
    /// 2982 to 2984, ours against theirs, byte for byte: red on the tree
    /// before the fix at range 6479 on 2983, record 2358 (cell (18, 39)),
    /// `block.body` byte 21, ours 0xc0, theirs 0x40.
    #[test]
    fn row_103_s_president_clears_his_crew_by_their_cells_region_on_run1783_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 5) else {
            eprintln!("skipping: row 103's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1783/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1783's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 103's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [2982i64, 2983, 2984] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let president = built
                .sim
                .units
                .iter()
                .find(|x| x.owner == 1 && x.index == 14)
                .expect("1/14");
            assert!(!president.on_map, "1/14 is aboard on {state}");
            let want = if state == 2982 { 355 } else { 357 };
            assert_eq!(president.type_index, want, "1/14's TypeIndex on {state}");
            if state == 2982 {
                // Figure 2's own cell is coastal: its tile is the sea's.
                let g = president.guys[2].follow.expect("figure 2 tracks").body.pos;
                assert_eq!((g.x / 48, g.y / 48), (299, 640), "figure 2's unit cell");
                let cell = sim::world::Cell::new(18, 40);
                assert_ne!(
                    built.sim.world.tregion_alt(g.tile()),
                    built.sim.world.region_of(cell),
                    "figure 2's tile region is not its cell's"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "world's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "world range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 123's producers lap from 2001 when the cursor is another
    /// player's** (item 4546, `docs/RECGAME.md` §12.3): run1785, the ranges
    /// take of row 123's file. `find_counters[0x1c]` is one array for every
    /// player; who=2's `train_unit_with_cost` on 2951 left it at 2011, past
    /// who=1's count (its mark is 2011 too). On 2976 who=1's script trains
    /// three of type 50 at its two producers, 2000 and 2007.
    /// `ScenarioFuncSet::find_build@009e2970` resets a cursor at or past the
    /// player's count to 2000 and starts at 2001, so theirs queue at 2007,
    /// 2000, 2007; ours started at 2000 and went 2000, 2007, 2000. Every
    /// builds, groups and units range on states 2976 to 2978, ours against
    /// theirs, byte for byte: red on the tree before the fix at builds range
    /// 261, record 2000, `queued` ours 3, theirs 2.
    #[test]
    fn row_123_s_producer_lap_starts_past_the_base_on_run1785_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 6) else {
            eprintln!("skipping: row 123's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1785/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1785's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 123's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [2976i64, 2977, 2978] {
            while built.sim.frame < state {
                if built.sim.frame == 2976 {
                    // The cursor who=2 left, at who=1's count.
                    let train = sim::ai::ai_host::counter::TRAIN_PRODUCER;
                    assert_eq!(built.sim.ai.script_env.find_counters[train], 2011);
                    assert_eq!(built.sim.roster.marks[1].build, 2011, "who=1's count");
                }
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for li in [0usize, 1, 5] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {li}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {li} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // The two producers by name: who=1's 2000 and 2007 (builds
            // ranges 261 and 479 on 2977, `queued` at byte 18): empty on
            // 2976, two queued apiece on 2977 and 2978, theirs and ours (one
            // at 2000 queued earlier on frame 2976, before the three calls).
            let want = if state == 2976 { [0, 0] } else { [2, 2] };
            for (o, n) in [2000, 2007].into_iter().zip(want) {
                let b = built.sim.building_by_o(1, o).expect("who=1's producer");
                assert!(built.sim.buildings[b].active, "{o} active");
                assert_eq!(
                    built.sim.buildings[b].queue.items.len(),
                    n,
                    "ours' {o} on {state}"
                );
            }
            if state == 2977 {
                let builds = lines[1].as_ref().expect("builds");
                let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
                for (k, o) in [(261, 2000), (479, 2007)] {
                    assert_eq!(builds.ranges[k].record, o);
                    assert_eq!(builds.ranges[k].field, "gather_down..infiltrate2");
                    assert_eq!(theirs[k].bytes[0x82 - 0x70], 2, "theirs' {o} `queued`");
                }
                // who=1's `last_group` after the three pushes: slot 1
                // (65) on both sides; before the fix ours stood at 64.
                let groups = lines[5].as_ref().expect("groups");
                let k = groups.ranges.len() - 8 + 1;
                assert_eq!(groups.ranges[k].field, "last_group");
                assert_eq!(
                    groups.ranges[k].bytes,
                    65i32.to_le_bytes(),
                    "who=1's last_group"
                );
            }
        }
    }

    /// **Row 43's Village holds the wounded Spearmen** (item 4565,
    /// `docs/RECGAME.md` §12.3): run1787, the ranges take of row 43's file.
    /// who=2's Village `2/2010` has held who=1's Spearmen `1/46` (TI 166,
    /// land) since its last arrow, and its count reaches 0 on frame 3298;
    /// `compare_target` re-weighs every candidate there. Theirs keeps `1/46`
    /// (`attack_ox` 46 on 3299): its `damage` is 4 (122 of its `myhits`
    /// 126, over the type's 120), so `×3/2`, and `1/49`, unhurt, has a move
    /// at the head of its orders, so `/4`. Ours read the type's hits and the
    /// destination, which `1/49` no longer held when the Village weighed it
    /// on 3298, and shot `1/49`. The units,
    /// builds and ammo lines on states 3297 to 3301, byte for byte.
    #[test]
    fn row_43_s_village_holds_the_wounded_spearmen_on_run1787_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 2) else {
            eprintln!("skipping: row 43's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1787/map-7");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1787's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 43's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3297i64..=3301 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 3298 {
                // The shooter and the two candidates by name.
                let sim = &built.sim;
                let village = sim
                    .buildings
                    .iter()
                    .position(|b| {
                        b.owner == 2
                            && b.index == 2010
                            && b.ty.is_some_and(|t| {
                                sim.tables.build_types[t].ident
                                    == sim::cities::build::Ident::Village
                            })
                    })
                    .expect("who=2's Village");
                assert_eq!(sim.buildings[village].recharging, 0, "the count is out");
                for o in [46, 49] {
                    let u = sim.unit_by_o(1, o).expect("who=1's Spearmen");
                    let ty = sim.units[u].ty.expect("a type");
                    assert_eq!(sim.tables.unit_types[ty].type_index, 166, "1/{o}'s TI");
                    assert_eq!(sim.tables.unit_types[ty].hits, 120, "the type's hits");
                    assert_eq!(
                        sim.units[u].kind.domain,
                        sim::territory::attrition::Domain::Land
                    );
                }
                let held = sim.unit_by_o(1, 46).expect("1/46");
                assert_eq!(
                    sim.buildings[village].target,
                    Some(sim::combat::Obj::Unit(held)),
                    "the Village holds 1/46"
                );
                assert_eq!(
                    (sim.units[held].max_health, sim.units[held].health),
                    (126, 122),
                    "1/46's damage, 4"
                );
                let walker = sim.unit_by_o(1, 49).expect("1/49");
                assert!(
                    sim.units[walker]
                        .orders
                        .front()
                        .is_some_and(|o| o.is_move()),
                    "1/49: a move at the head"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for li in [0usize, 1, 3] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {li}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert!(
                        at.is_none() && a.bytes.len() == b.bytes.len(),
                        "line {li} range {k} on {state}, record {} {}: byte {at:?} ours {:?}, theirs {:?}",
                        a.record,
                        a.field,
                        at.map(|i| a.bytes[i]),
                        at.map(|i| b.bytes[i])
                    );
                }
            }
            if state == 3299 {
                // Theirs by value: the Village's `attack_ox` (`+0x7c`, byte
                // 12 of `gather_down..infiltrate2`) is 46, `attack_whom` 1.
                let builds = lines[1].as_ref().expect("builds");
                // Record 2010 of who=2: its head range names the owner.
                let who_of = |k: usize| {
                    builds.ranges[..=k]
                        .iter()
                        .rev()
                        .find(|r| r.record == 2010 && r.field.starts_with("who"))
                        .and_then(|r| {
                            crate::checksum::fields::range_fields("builds", r.field, &r.bytes)
                        })
                        .and_then(|f| f.iter().find(|(n, _)| n == "who").map(|x| x.1))
                };
                let k = (0..builds.ranges.len())
                    .find(|&k| {
                        let r = &builds.ranges[k];
                        r.record == 2010
                            && r.field == "gather_down..infiltrate2"
                            && who_of(k) == Some(2)
                    })
                    .expect("the Village's range");
                let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
                let b = &theirs[k].bytes;
                assert_eq!(
                    (i16::from_le_bytes([b[12], b[13]]), b[17]),
                    (46, 1),
                    "theirs' attack_ox and attack_whom"
                );
            }
        }
    }

    /// **Row 43's follower keeps its captain's target past the leash**
    /// (item 4564, `docs/COMBAT.md` §43.2): run1787, the ranges take of
    /// row 43's file. who=2's Hoplites `2/63` (TI 132, land, `DEFENSIVE`)
    /// follow `2/62`, whose action is an attack on who=1's Slingers `1/23`.
    /// `2/63` enters `fight` on 3441 under an attack on `1/46` with a post
    /// (9816, 28680) it is past; the mirror takes `1/23`, the leash's
    /// `find_new_target` re-adds `1/23` with the post kept, and the
    /// original's "same target again" asks `fight`'s entry `(46, 1)`, so
    /// the attack stands with `unit_masks2` 16. Ours asked the mirrored
    /// target and killed it. The units, builds, ammo and guys lines on
    /// states 3440 to 3444, byte for byte.
    #[test]
    fn row_43_s_follower_keeps_its_captain_s_target_past_the_leash_on_run1787_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 2) else {
            eprintln!("skipping: row 43's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1787/map-7");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1787's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 43's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3440i64..=3444 {
            while built.sim.frame < state {
                if built.sim.frame == 3441 {
                    let sim = &built.sim;
                    let u = sim.unit_by_o(2, 63).expect("who=2's Hoplites");
                    let ty = sim.units[u].ty.expect("a type");
                    assert_eq!(sim.tables.unit_types[ty].type_index, 132, "2/63's TI");
                    assert_eq!(
                        sim.units[u].kind.domain,
                        sim::territory::attrition::Domain::Land
                    );
                    assert_eq!(sim.units[u].combat.stance, sim::combat::Stance::Defensive);
                    let cap = sim.unit_by_o(2, 62).expect("2/62");
                    assert_eq!(sim.units[u].o_up, Some(cap), "2/63 follows 2/62");
                    let s23 = sim.unit_by_o(1, 23).expect("1/23");
                    let s46 = sim.unit_by_o(1, 46).expect("1/46");
                    assert_eq!(
                        sim.units[cap].combat.target,
                        Some(sim::combat::Obj::Unit(s23))
                    );
                    assert_eq!(
                        sim.units[u].combat.target,
                        Some(sim::combat::Obj::Unit(s46))
                    );
                    let attack = sim.units[u]
                        .orders
                        .iter()
                        .find_map(|o| match o.body {
                            sim::orders::Body::Attack(a) => Some(a),
                            _ => None,
                        })
                        .expect("2/63's attack");
                    assert!(attack.defensive, "a post");
                    assert_eq!(attack.def, Some(sim::Pos::new(9816, 28680)), "the post");
                }
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for li in [0usize, 1, 3, 6] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {li}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert!(
                        at.is_none() && a.bytes.len() == b.bytes.len(),
                        "line {li} range {k} on {state}, record {} {}: byte {at:?} ours {:?}, theirs {:?}",
                        a.record,
                        a.field,
                        at.map(|i| a.bytes[i]),
                        at.map(|i| b.bytes[i])
                    );
                }
            }
            if state == 3442 {
                // Theirs by value: 2/63's head order is the attack on
                // (23, 1), and its `unit_masks2` carries 16.
                let units = lines[0].as_ref().expect("units");
                let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
                let head = |k: usize| {
                    units.ranges[..=k]
                        .iter()
                        .rev()
                        .find(|r| r.record == 63 && r.field.starts_with("who"))
                        .and_then(|r| {
                            crate::checksum::fields::range_fields("units", r.field, &r.bytes)
                        })
                        .and_then(|f| f.iter().find(|(n, _)| n == "who").map(|x| x.1))
                };
                let field = |name: &str| {
                    (0..units.ranges.len())
                        .find(|&k| {
                            let r = &units.ranges[k];
                            r.record == 63 && r.field == name && head(k) == Some(2)
                        })
                        .expect("2/63's range")
                };
                let k = field("order.target");
                let t = crate::checksum::fields::range_fields(
                    "units",
                    "order.target",
                    &theirs[k].bytes,
                )
                .expect("theirs' target");
                let get = |n: &str| t.iter().find(|(m, _)| m == n).map(|x| x.1);
                assert_eq!(
                    (get("ox"), get("whom")),
                    (Some(23), Some(1)),
                    "theirs' target"
                );
                let k = field("collide_frame..play");
                let m = crate::checksum::fields::range_fields(
                    "units",
                    "collide_frame..play",
                    &theirs[k].bytes,
                )
                .expect("theirs' masks");
                assert_eq!(
                    m.iter().find(|(n, _)| n == "unit_masks2").map(|x| x.1),
                    Some(16),
                    "theirs' frozen mark"
                );
            }
        }
    }

    /// **Row 93's Volksgrenadiers heal beside their President** (item 4577,
    /// `docs/RECGAME.md` §13): run1799, the ranges take of row 93's file.
    /// who=1's Volksgrenadiers `1/39` (TI 109, land, a captain) walk under
    /// an `AttackTo` guarding who=1's President `1/17` (TI 355); on frame
    /// 2341, `(39 + 2341) % 20 == 0`, `process_healing`'s President arm
    /// takes the figure `1/40`'s one point and sets the captain's `healing`
    /// to 20. Every units range on states 2341 to 2343, byte for byte.
    #[test]
    fn row_93_s_volksgrenadiers_heal_beside_their_president_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2341i64..=2343 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let captain = built.sim.unit_by_o(1, 39).expect("who=1's Volksgrenadiers");
            let figure = built.sim.unit_by_o(1, 40).expect("the squad's figure");
            let president = built.sim.unit_by_o(1, 17).expect("who=1's President");
            if state == 2341 {
                let ti = |u: usize| {
                    built.sim.tables.unit_types[built.sim.units[u].ty.expect("a type")].type_index
                };
                assert_eq!(ti(captain), 109, "1/39's TI");
                assert!(built.sim.units[captain].captain);
                assert_eq!(
                    built.sim.units[captain].kind.domain,
                    sim::territory::attrition::Domain::Land
                );
                assert_eq!(ti(president), 0x163, "1/17 is THEPRESIDENT");
                let f = &built.sim.units[figure];
                assert_eq!(
                    (f.max_health - f.health, f.damage_frac),
                    (1, 2),
                    "1/40 down a point"
                );
            }
            if state == 2342 {
                let f = &built.sim.units[figure];
                assert_eq!(built.sim.units[captain].healing, 20, "the arm's period");
                assert_eq!(
                    (f.max_health - f.health, f.damage_frac),
                    (0, 6),
                    "theirs' 0 and 6"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("units");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 93's siege order walks its point** (item 4606, `docs/RECGAME.md`
    /// §13.3): run1799, the ranges take of row 93's file. On 2962 who=2's
    /// Howitzer `2/77` (TI 271, land) holds a fired `ATTACK_GROUND` (`flags` 0x80) ahead of its
    /// `ATTACK` and `ATTACK_TO`, and `AttackGroundOrder::walk_data@00487a60`
    /// walks the flags byte and `att_x..attack_unit` after the node: units
    /// range 6364, which ours walked as the next order's type. Every units
    /// range on states 2962 to 2964, byte for byte.
    #[test]
    fn row_93_s_siege_order_walks_its_point_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 2962i64..=2964 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 2962 {
                let sieges: Vec<_> = built
                    .sim
                    .units
                    .iter()
                    .filter(|u| u.alive() && u.index == 77)
                    .filter(|u| {
                        matches!(
                            u.orders.front().map(|o| o.body),
                            Some(sim::orders::Body::AttackGround(_))
                        )
                    })
                    .collect();
                assert_eq!(sieges.len(), 1, "one 77 with a ground order");
                let u = sieges[0];
                let ty = u.ty.expect("a type");
                assert_eq!(loaded.unit_names[ty], "Howitzer", "2/77's name");
                assert_eq!(u.owner, 2, "who=2's 77");
                assert_eq!(built.sim.tables.unit_types[ty].type_index, 271, "2/77's TI");
                assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Land);
                let head = u.orders.front().expect("a head order");
                assert_eq!(head.flags, sim::orders::flag::FIRED, "fired");
                let sim::orders::Body::AttackGround(g) = head.body else {
                    unreachable!("filtered above")
                };
                assert_eq!(
                    (g.at.x, g.at.y, g.sea, g.attack_unit),
                    (12984, 22872, false, 1),
                    "theirs' range 6365: b8320000 58590000 0 1"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("units");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **A dead squad's round strikes under its shooter's own number**
    /// (item 4681, `docs/RECGAME.md` §13.3): run1799, the ranges take of
    /// row 93's file. who=1's Volksgrenadiers `1/39`, `1/40` and `1/41`
    /// (TI 109, land, captain 39) all die on 3055's tick; the round `1/39`
    /// loosed on 3054 lands on who=2's Howitzer `2/77` (TI 271, land) on
    /// 3057, past its 30-frame overkill window, and theirs' units range
    /// 5933 (record 77, `damage_o`) prints 39 on 3058, where ours printed
    /// 41: `UnitData::get_captain@00610ab0` is `o` once the squad's last
    /// death has cleared every link. Every units range on states 3056 to
    /// 3058, byte for byte.
    #[test]
    fn row_93_s_dead_squad_s_round_strikes_under_its_own_number_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3056i64..=3058 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let squad: Vec<_> = built
                .sim
                .units
                .iter()
                .filter(|u| u.owner == 1 && (39..=41).contains(&u.index))
                .collect();
            assert_eq!(squad.len(), 3, "who=1's 39, 40 and 41 hold their slots");
            for u in &squad {
                assert!(!u.alive(), "1/{} is dead on {state}", u.index);
                let ty = u.ty.expect("a type");
                assert_eq!(built.sim.tables.unit_types[ty].type_index, 109, "TI");
                assert_eq!(
                    u.combat.captain,
                    i32::from(u.index),
                    "1/{}'s captain is its own number",
                    u.index
                );
            }
            if state == 3058 {
                let h = built
                    .sim
                    .units
                    .iter()
                    .find(|u| u.alive() && u.owner == 2 && u.index == 77)
                    .expect("2/77");
                let ty = h.ty.expect("a type");
                assert_eq!(loaded.unit_names[ty], "Howitzer", "2/77's name");
                assert_eq!(built.sim.tables.unit_types[ty].type_index, 271, "2/77's TI");
                assert_eq!(h.kind.domain, sim::territory::attrition::Domain::Land);
                assert_eq!(
                    (
                        h.combat.damage_frame,
                        h.combat.damage_o,
                        h.combat.damage_who
                    ),
                    (3057, 39, 1),
                    "theirs' range 5933: damage_o 39"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("units");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 93's decoy Tiger Tank leaves the chain at its death** (item
    /// 4685, `docs/RECGAME.md` §13.3): run1799, row 93's whole-length
    /// ranges. who=1's Tiger Tank `1/38` (TI 258, land), a decoy, dies on
    /// 3089's tick over the Bazooka `1/35` (TI 140) on cell (16, 29).
    /// `Unit::close@0060ee50` zeroes `param_1` for a decoy, so
    /// `Object::close` takes `remove_from_world` though the type blocks
    /// while dead: `1/35` heads the cell with `up` −1 (units range 1417,
    /// record 35; world range 1780, record 1756, cell byte 8 `0x23`).
    /// Every units and world range on states 3088 to 3090, byte for byte.
    /// **Row 93's dead missile's blow costs who=1's Statue of Liberty site its
    /// progress** (item 4688, `docs/COMBAT.md` §7.2): run1799, the ranges
    /// take of run1792's file. On 3268 who=2's `2/106` (TI 315, air, a Nuclear Missile) lands
    /// a 6311-point blow on the site `1/2031` after it has closed.
    /// `Object::take_damage@00652020` reads the attacker's domain only for
    /// a slot in use (`00652367`), so the blow is cut from `job_counter`,
    /// 6311 × 50 past its 305,196: zero, and the inc_time walk's
    /// `construct_hits` 6051. Red on the base at builds range 1383 on
    /// 3269, record 2031 `job_counter..demolition` byte 0: ours 305196,
    /// theirs 0, and `construct_hits` ours 8614, theirs 6051. Every builds
    /// range on 3268 to 3270, byte for byte.
    #[test]
    fn row_93_s_dead_missile_s_blow_costs_the_site_its_progress_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3268i64..=3270 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[1].as_ref().expect("builds");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "builds' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "builds range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
            let sim = &built.sim;
            let m = sim
                .units
                .iter()
                .rposition(|u| u.owner == 2 && u.index == 106)
                .expect("2/106");
            let ty = sim.units[m].ty.expect("a type");
            assert_eq!(sim.tables.unit_types[ty].type_index, 315, "2/106's TI");
            assert_eq!(loaded.unit_names[ty], "Nuclear Missile");
            assert_eq!(
                sim.units[m].kind.domain,
                sim::territory::attrition::Domain::Air
            );
            let site = sim.building_by_o(1, 2031).expect("1/2031");
            let bd = &sim.buildings[site];
            assert_eq!(
                loaded.build_type_names[bd.ty.expect("its type")],
                "Statue of Liberty"
            );
            assert!(!bd.active, "1/2031 is a site on {state}");
            let k = 1383;
            assert_eq!(ours.ranges[k].record, 2031);
            assert_eq!(ours.ranges[k].field, "job_counter..demolition");
            let word =
                |at: usize| i32::from_le_bytes(theirs[k].bytes[at..at + 4].try_into().unwrap());
            if state == 3268 {
                assert_eq!(word(0), 305_046, "theirs' job_counter before the blow");
                assert_eq!(bd.job_counter, 305_046);
            } else {
                assert!(!sim.units[m].alive(), "2/106 closed by {state}");
                assert_eq!(
                    (word(0), word(12)),
                    (0, 6051),
                    "theirs' job_counter, construct_hits"
                );
                assert_eq!(
                    (bd.job_counter, bd.construct_hits),
                    (0, 6051),
                    "ours on {state}"
                );
                assert_eq!(bd.job_counter_2, 305_196, "job_counter_2 is not cut");
            }
        }
    }

    /// **Row 93's leaders on 3524: a wonder's close walks its owner's
    /// `wonder_mark` down inside the close** (item 4692, `docs/RECGAME.md`
    /// §13.3), on run1799's whole-length ranges of run1792's file. On 3523
    /// who=2's Hanging Gardens `2/2028` is killed. `Build::close@00628980:316`
    /// calls `Wonders::close_wonder`, which clears its entry and walks the
    /// mark 1 -> 0 at once. Red on the base at leaders range 266 on 3524,
    /// record 2 `who..ally_mask` byte 1052 (`wonder_mark`, `+0x424`): ours
    /// 0x01, theirs 0x00, where the pass-end `note_wonders` caught it a frame
    /// late. Every leaders range on 3523 to 3525, byte for byte.
    #[test]
    fn row_93_s_hanging_gardens_close_walks_the_wonder_mark_down_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3523i64..=3525 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[7].as_ref().expect("leaders");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "leaders range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
            let k = 266;
            assert_eq!(ours.ranges[k].record, 2);
            assert_eq!(ours.ranges[k].field, "who..ally_mask");
            let mark = |b: &[u8]| i32::from_le_bytes(b[1052..1056].try_into().unwrap());
            let sim = &built.sim;
            let gardens = sim
                .buildings
                .iter()
                .rposition(|b| b.owner == 2 && b.index == 2028)
                .expect("2/2028");
            let bd = &sim.buildings[gardens];
            assert_eq!(
                loaded.build_type_names[bd.ty.expect("its type")],
                "Hanging Gardens"
            );
            assert!(bd.active, "2/2028 is a finished wonder");
            let want = if state == 3523 { 1 } else { 0 };
            assert_eq!(bd.alive, state == 3523, "2/2028 is killed on 3523");
            assert_eq!(
                mark(&theirs[k].bytes),
                want,
                "theirs' wonder_mark on {state}"
            );
            assert_eq!(sim.ai.ai[2].census.wonder_mark, want, "ours on {state}");
        }
    }

    /// **Row 93's units on 4130: a siege unit's find of an unbuilt city is
    /// mandatory** (item 4718, `docs/RECGAME.md` §13.3), on run1799's
    /// whole-length ranges of run1792's file. On 4129 who=1's Howitzer
    /// `1/41` (TI 272, land), on its attack-move, finds who=2's Small City
    /// `2/2027`, a site not yet built and with no city record.
    /// `find_nearby_target@00648da0`'s siege-city arm tests the find's
    /// `ObjectData +0x8 & 0x20`, which `SubObject::init` sets on the
    /// `VILLAGE` lineage at placement. Red on the base at units range 1208
    /// on 4130, record 41 `order.attack` byte 8 (`mandatory`): ours 0,
    /// theirs 1. Every units range on 4129 to 4131, byte for byte.
    #[test]
    fn row_93_s_howitzer_takes_the_unbuilt_city_mandatory_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4129i64..=4131 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let howitzer = sim
                .units
                .iter()
                .rposition(|u| u.owner == 1 && u.index == 41)
                .expect("1/41");
            let ty = sim.units[howitzer].ty.expect("a type");
            assert_eq!(sim.tables.unit_types[ty].type_index, 272, "1/41's TI");
            assert_eq!(loaded.unit_names[ty], "Howitzer");
            assert_eq!(
                sim.units[howitzer].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            let site = sim
                .buildings
                .iter()
                .rposition(|b| b.owner == 2 && b.index == 2027)
                .expect("2/2027");
            let bd = &sim.buildings[site];
            assert_eq!(
                loaded.build_type_names[bd.ty.expect("its type")],
                "Small City"
            );
            assert!(bd.alive && !bd.active, "2/2027 is an unbuilt site");
            assert_eq!(bd.city, None, "2/2027 has no city record");
            let head = sim.units[howitzer]
                .orders
                .iter()
                .find_map(|o| match o.body {
                    sim::orders::Body::Attack(a) => Some(a),
                    _ => None,
                });
            if state == 4129 {
                assert_eq!(head, None, "1/41 has not found it on 4129");
            } else {
                let a = head.expect("1/41's attack");
                assert_eq!(a.target.map(|t| (t.0, t.1)), Some((2027, 2)));
                assert!(a.mandatory, "1/41's find of 2/2027 is mandatory on {state}");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("units");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "units range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
                if a.record == 41 && a.field == "order.attack" {
                    assert_eq!(b.bytes[8], 1, "theirs' mandatory on {state}");
                }
            }
        }
    }

    /// **Row 93's builds on 4154: a repair's period is measured on the
    /// unshortened clock** (item 4720, `docs/RECGAME.md` §13.3), on
    /// run1799's whole-length ranges of run1792's file. who=1's Citizen
    /// `1/24` (TI 50, land) mends who=1's Small City `1/2039` from 4153, its President
    /// near. `Unit::do_repair@005ee420` reads `construct_time(1)` (`push 1`
    /// at `0x5ee6f7`), which returns the walked `constr_time` 54000 before
    /// the President's arm: period 418, where the shortened 40601 gave 314.
    /// Red on the base at builds range 1764 on 4154, record 2039
    /// `myhits..launch_frames` byte 4 (`damage`'s low byte): ours 38, theirs
    /// 37. Every builds range on 4153 to 4156, byte for byte.
    #[test]
    fn row_93_s_city_repair_beside_its_president_takes_the_long_clock_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, damage) in [(4153i64, 1318), (4154, 1317), (4155, 1316), (4156, 1316)] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let city = sim
                .buildings
                .iter()
                .rposition(|b| b.owner == 1 && b.index == 2039)
                .expect("1/2039");
            let bd = &sim.buildings[city];
            assert_eq!(
                loaded.build_type_names[bd.ty.expect("its type")],
                "Small City"
            );
            assert!(bd.alive && bd.active, "1/2039 is built");
            assert_eq!(bd.constr_time, 54000, "1/2039's walked clock");
            assert_eq!(sim.construct_time_of(city), 40601, "its President is near");
            assert_eq!(sim.repair_construct_time(city), 54000, "construct_time(1)");
            assert_eq!(bd.damage, damage, "1/2039's damage on {state}, theirs");
            let repairer = sim
                .units
                .iter()
                .rposition(|u| u.owner == 1 && u.index == 24)
                .expect("1/24");
            let ty = sim.units[repairer].ty.expect("a type");
            assert_eq!(sim.tables.unit_types[ty].type_index, 50, "1/24's TI");
            assert_eq!(loaded.unit_names[ty], "Citizen");
            assert_eq!(
                sim.units[repairer].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            assert!(
                sim.units[repairer]
                    .orders
                    .iter()
                    .any(|o| o.body == sim::orders::Body::Repair(city)),
                "1/24 repairs 1/2039 on {state}"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            let ours = lines[1].as_ref().expect("builds");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "builds' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "builds range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
        }
    }

    /// **Row 93's units and guys on 4219: a launched plane's step snaps its
    /// figure's `last_angle`** (item 4725, `docs/RECGAME.md` §13.3), on
    /// run1799's whole-length ranges of run1792's file. who=2's Fighter
    /// `2/141` (TI 293, air) comes out of its Airbase on 4219 on an
    /// `AirPatrol`; the exit sets its angle 0 and its first step banks it to
    /// 0x01830000 under `Unit::do_air_physics@005e86d0:219`'s
    /// `Guy::set_angle(guy 0, heading, 1)`, which writes `last_angle`
    /// (`+0x1c`) beside `angle` (`+0x18`). Red on the base at units range
    /// 7874 and guys range 1532 on 4219, record 141 `guy` bytes 22 and 23
    /// (`last_angle`'s high half): ours 0 and 0, theirs 0x83 and 0x01. Every
    /// units and guys range on 4218 to 4220, byte for byte.
    #[test]
    fn row_93_s_launched_fighter_snaps_its_last_angle_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4218i64..=4220 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let fighter = sim.unit_by_o(2, 141).expect("2/141");
            let un = &sim.units[fighter];
            let ty = un.ty.expect("a type");
            assert_eq!(sim.tables.unit_types[ty].type_index, 293, "2/141's TI");
            assert_eq!(loaded.unit_names[ty], "Fighter");
            assert_eq!(un.kind.domain, sim::territory::attrition::Domain::Air);
            if state == 4218 {
                assert!(un.inside.is_some(), "2/141 inside its base on 4218");
            }
            if state == 4219 {
                assert_eq!(un.inside, None, "2/141 launched on 4219");
                assert!(
                    matches!(
                        un.orders.front().map(|o| &o.body),
                        Some(sim::orders::Body::AirPatrol(_))
                    ),
                    "2/141 on its patrol"
                );
                assert_eq!(un.movement.facing.0, 0x0183_0000, "its first step's angle");
                assert_eq!(
                    un.guys[0].last.map(|l| l.1.0),
                    Some(0x0183_0000),
                    "last_angle on 4219, theirs"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            for (line, name) in [(0usize, "units"), (6, "guys")] {
                let ours = lines[line].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert_eq!(
                        at.map(|i| (i, a.bytes[i], b.bytes[i])),
                        None,
                        "{name} range {k} on {state}, record {} {}: (byte, ours, theirs)",
                        a.record,
                        a.field
                    );
                }
            }
        }
    }

    /// **Row 93's units and guys on 4235: a plane born on a reused number
    /// takes its dead occupant's stored `z`** (item 4730, `docs/RECGAME.md`
    /// §13.3), on run1799's whole-length ranges of run1792's file. who=2's
    /// Citizen `2/112` (TI 50, land) died with its figure held at 528, the
    /// height a terraform left it at, over ground that reads 539. The
    /// Fighter `2/112` (TI 293, air) born on its number inside its Airbase
    /// on 4235 holds that `z` and `last_z` (`Unit::init@00612100:549`'s
    /// `set_new_location` writes no fixed-wing `z`). Red on the base at units
    /// range 6888 and guys range 1365 on 4235, record 112 `guy` bytes 12 and
    /// 104 (`z` and `last_z`, low bytes): ours 27 and 27, theirs 16 and 16.
    /// Every units and guys range on 4234 to 4236, byte for byte.
    #[test]
    fn row_93_s_fighter_on_a_reused_number_inherits_its_held_z_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4234i64..=4236 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let named = |alive: bool| {
                sim.units
                    .iter()
                    .rev()
                    .find(|un| un.owner == 2 && un.index == 112 && un.alive() == alive)
                    .map(|un| {
                        let ty = un.ty.expect("a type");
                        (
                            un,
                            sim.tables.unit_types[ty].type_index,
                            loaded.unit_names[ty].as_str(),
                        )
                    })
            };
            let (citizen, ti, name) = named(false).expect("the dead 2/112");
            assert_eq!((ti, name), (50, "Citizen"), "the number's dead occupant");
            assert_eq!(citizen.kind.domain, sim::territory::attrition::Domain::Land);
            assert_eq!(
                citizen.guys[0].z_held.map(|(_, z)| z),
                Some(528),
                "its figure held at 528"
            );
            if state >= 4235 {
                let (fighter, ti, name) = named(true).expect("the Fighter 2/112");
                assert_eq!((ti, name), (293, "Fighter"), "the newborn on 112");
                assert_eq!(fighter.kind.domain, sim::territory::attrition::Domain::Air);
                assert!(fighter.inside.is_some(), "born inside its base");
                assert_eq!(
                    (fighter.airframe.z, fighter.airframe.last_z),
                    (528, 528),
                    "z and last_z on {state}, theirs"
                );
            } else {
                assert!(named(true).is_none(), "no 2/112 alive on 4234");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            for (line, name) in [(0usize, "units"), (6, "guys")] {
                let ours = lines[line].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert_eq!(
                        at.map(|i| (i, a.bytes[i], b.bytes[i])),
                        None,
                        "{name} range {k} on {state}, record {} {}: (byte, ours, theirs)",
                        a.record,
                        a.field
                    );
                }
            }
        }
    }

    /// **Row 93's units, guys and world on 4288: a wreck is never a corner**
    /// (item 4733, `docs/RECGAME.md` §13.3, `docs/COLLISION.md` §4.3), on
    /// run1799's whole-length ranges of run1792's file. who=2's Bazooka
    /// `2/80` (TI 139, land) proposes (15682, 17607) on 4287's tick; the hit
    /// cell (327, 365) is its proposal's NE corner and the SW corner of
    /// who=1's dead Tiger Tank `1/26` (TI 258, land, died 4138 at (15816,
    /// 17448), kept on the chain by `blocks_while_dead`). A live block there
    /// would slip past (`will_be_corner` 3 against 7), but
    /// `UnitData::is_corner@0060a040` answers 0 on an object whose `flags &
    /// 1` is clear and `Object::close@00647160` zeroed the wreck's. Red on the
    /// base at units range 5079 and guys range 1160 on 4288, record 80: `x`
    /// ours 15682, theirs 15672, `y` 17607 against 17640, `cur_anim` 8
    /// against 0, `stopped` 0 against 1; world range 5329, record 1340,
    /// `block.body` 0xe0 against 0xc0. Every units, guys and world range on
    /// 4286 to 4289, byte for byte.
    #[test]
    fn row_93_s_bazooka_collides_with_a_wreck_at_its_corner_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4286i64..=4289 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let named = |who: u8, o: i16| {
                let u = sim
                    .units
                    .iter()
                    .rposition(|un| un.owner == who && un.index == o)
                    .expect("the slot");
                let ty = sim.units[u].ty.expect("a type");
                (
                    &sim.units[u],
                    sim.tables.unit_types[ty].type_index,
                    loaded.unit_names[ty].as_str(),
                )
            };
            let (bazooka, ti, name) = named(2, 80);
            assert_eq!((ti, name), (139, "Bazooka"), "2/80");
            assert_eq!(bazooka.kind.domain, sim::territory::attrition::Domain::Land);
            assert!(bazooka.alive(), "2/80 alive on {state}");
            let (tank, ti, name) = named(1, 26);
            assert_eq!((ti, name), (258, "Tiger Tank"), "1/26");
            assert_eq!(tank.kind.domain, sim::territory::attrition::Domain::Land);
            assert!(!tank.alive() && tank.on_map, "1/26 a wreck on the map");
            assert_eq!(tank.pos, sim::Pos::new(15816, 17448), "the wreck's point");
            if state == 4288 {
                assert_eq!(
                    bazooka.pos,
                    sim::Pos::new(15672, 17640),
                    "2/80 refused its step on {state}, theirs"
                );
                assert_eq!(
                    (bazooka.collide_who, bazooka.collide_o),
                    (1, 26),
                    "the wreck named as its collider, theirs"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            for (line, name) in [(0usize, "units"), (6, "guys"), (11, "world")] {
                let ours = lines[line].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert_eq!(
                        at.map(|i| (i, a.bytes[i], b.bytes[i])),
                        None,
                        "{name} range {k} on {state}, record {} {}: (byte, ours, theirs)",
                        a.record,
                        a.field
                    );
                }
            }
        }
    }

    /// **Row 93's units, guys, groups and world on 4645: a refresh slides
    /// by the taker's own `form_id`** (item 4763, `docs/RECGAME.md` §13.3,
    /// `docs/GROUPS.md` §6.8), on run1799's whole-length ranges of
    /// run1792's file. who=1's army 1 (group 66) loses `1/69` on 4645's
    /// tick, and `1/17`, holding `form_id` 31 from before the prune, takes
    /// the block over. `Group::refresh_group_order@00713a50` reads that
    /// `form_id` (`713ac0`) into the table `normalize` has shifted, so the
    /// block slides by `1/53`'s slot (18, 15), which now sits at 31. Red on
    /// the base at groups range 92 on 4645, record 66: `off_x[0]` ours 0,
    /// theirs −18, `off_y[0]` −30 against −6; and every member's
    /// `order.move` destination after it. Every units, guys, groups and
    /// world range on 4644 to 4646, byte for byte.
    #[test]
    fn row_93_s_army_slides_by_the_taker_s_form_id_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4644i64..=4646 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let named = |o: i16| {
                let u = sim
                    .units
                    .iter()
                    .rposition(|un| un.owner == 1 && un.index == o)
                    .expect("the slot");
                let ty = sim.units[u].ty.expect("a type");
                (
                    u,
                    sim.tables.unit_types[ty].type_index,
                    loaded.unit_names[ty].as_str(),
                )
            };
            let (taker, ti, name) = named(17);
            assert_eq!((ti, name), (355, "The President"), "1/17");
            assert_eq!(
                sim.units[taker].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            let (next, ti, name) = named(53);
            assert_eq!((ti, name), (130, "MG42"), "1/53");
            assert_eq!(
                sim.units[next].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            let (gone, ti, name) = named(69);
            assert_eq!((ti, name), (140, "Bazooka"), "1/69");
            assert!(!sim.units[gone].alive(), "1/69 dead on {state}");
            let army = sim.ai.armies[1]
                .list
                .iter()
                .find(|a| a.valid && a.group.pool == Some(2))
                .expect("group 66, who=1's army");
            assert_eq!(army.army, 1, "army 1");
            assert_eq!(
                army.units.contains(&gone),
                state == 4644,
                "1/69 listed until 4645's prune"
            );
            if state == 4645 {
                let at = |u: usize| army.units.iter().position(|&m| m == u);
                assert_eq!(
                    (at(taker), at(next)),
                    (Some(30), Some(31)),
                    "after the prune"
                );
                assert_eq!(army.group.off[31], (0, 0), "1/53 on the origin, theirs");
                assert_eq!(army.group.off[30], (-18, 24), "1/17 off it, theirs");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            for (line, name) in [(0usize, "units"), (5, "groups"), (6, "guys"), (11, "world")] {
                let ours = lines[line].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert_eq!(
                        at.map(|i| (i, a.bytes[i], b.bytes[i])),
                        None,
                        "{name} range {k} on {state}, record {} {}: (byte, ours, theirs)",
                        a.record,
                        a.field
                    );
                }
            }
        }
    }

    /// **Row 93's units on 4806: a follower blocked by an enemy hands it
    /// to its group** (item 4767, `docs/RECGAME.md` §13.3, `docs/GROUPS.md`
    /// §6.9), on run1799's whole-length ranges of run1792's file. who=1's
    /// `1/87` (TI 63, land), a follower of group 66's `GROUP_ATTACK_TO`,
    /// steps into who=2's Flamethrower `2/101` (TI 131, land) on 4806's
    /// tick: `collide` 1, `collide_o` 101, `collide_who` 2 on both sides.
    /// `do_group_move`'s follower tail (`5e8590`–`5e8611`) calls
    /// `Group::action_attack(group, 101, 2, 0, QUEUE_FIRST, 0)`, so every
    /// member takes an attack ahead of its attack-move. Red on the base at
    /// units range 367 on 4806, record 2 (who=1's `1/2`): `orders_x`
    /// ours 10968, theirs 26108, `orders_y` 5256 against 8005, and
    /// `path.length` 33 against 1. Every units, groups, guys and world
    /// range on 4805 to 4807, byte for byte.
    #[test]
    fn row_93_s_blocked_follower_hands_its_enemy_to_the_group_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4805i64..=4807 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let named = |who: u8, o: i16| {
                let u = sim
                    .units
                    .iter()
                    .rposition(|un| un.owner == who && un.index == o)
                    .expect("the slot");
                let ty = sim.units[u].ty.expect("a type");
                assert_eq!(
                    sim.units[u].kind.domain,
                    sim::territory::attrition::Domain::Land,
                    "{who}/{o} on land"
                );
                (
                    u,
                    sim.tables.unit_types[ty].type_index,
                    loaded.unit_names[ty].as_str(),
                )
            };
            let (follower, ti, name) = named(1, 87);
            assert_eq!(ti, 63, "1/87 is {name}");
            let (foe, ti, name) = named(2, 101);
            assert_eq!((ti, name), (131, "Flamethrower"), "2/101");
            if state == 4806 {
                let f = &sim.units[follower];
                assert_eq!(
                    (f.collide, f.collide_o, f.collide_who),
                    (1, sim.units[foe].index, 2),
                    "1/87 blocked by 2/101"
                );
                assert_eq!(
                    sim.units[follower].orders.front().map(|o| o.index()),
                    Some(sim::orders::index::ATTACK),
                    "1/87 attacks ahead of its attack-move"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            for (line, name) in [(0usize, "units"), (5, "groups"), (6, "guys"), (11, "world")] {
                let ours = lines[line].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert_eq!(
                        at.map(|i| (i, a.bytes[i], b.bytes[i])),
                        None,
                        "{name} range {k} on {state}, record {} {}: (byte, ours, theirs)",
                        a.record,
                        a.field
                    );
                }
            }
        }
    }

    /// **Row 93's followers take their captain's head attack** (item 4771,
    /// `docs/RECGAME.md` §13.3): run1799, the ranges take of row 93's file.
    /// On 4812 group 66's `finish_insert` appends `ATTACK 2/88` behind each
    /// member's head; the captain `1/2` (TI 109) holds `2/101` (TI 131,
    /// Flamethrower) at its head and `2/88` (TI 218) behind it, and its
    /// followers `1/16` and `1/26` take 101 twice, as theirs (units range
    /// 634, record 16: `order.target` `ox` 101, `uid` 139). So do
    /// `1/100`, `1/110` and `1/116`..`1/119` under their captains. The
    /// groups line agrees byte for byte on 4811..4813, and every line this
    /// checks on 4811, the state before.
    #[test]
    fn row_93_s_followers_take_their_captain_s_head_attack_on_run1799_s_ranges() {
        use sim::orders::Body;
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4811i64..=4813 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let named = |who: u8, o: i16, want: i32| {
                let u = sim
                    .units
                    .iter()
                    .rposition(|un| un.owner == who && un.index == o)
                    .expect("the slot");
                let ti = sim.tables.unit_types[sim.units[u].ty.expect("a type")].type_index;
                assert_eq!(ti, want, "{who}/{o}'s TypeIndex");
                assert_eq!(
                    sim.units[u].kind.domain,
                    sim::territory::attrition::Domain::Land,
                    "{who}/{o} on land"
                );
                u
            };
            let attacks = |u: usize| -> Vec<i16> {
                sim.units[u]
                    .orders
                    .iter()
                    .filter_map(|o| match o.body {
                        Body::Attack(a) => a.target.map(|(ox, _, _)| ox),
                        _ => None,
                    })
                    .collect()
            };
            named(2, 101, 131);
            named(2, 88, 218);
            if state == 4812 {
                assert_eq!(attacks(named(1, 2, 109)), vec![101, 88], "the captain 1/2");
                for o in [16, 26] {
                    assert_eq!(attacks(named(1, o, 109)), vec![101, 101], "1/{o}");
                }
                for o in [100, 110, 116, 117, 118, 119] {
                    let u = named(1, o, 109);
                    assert!(
                        attacks(u).iter().all(|&t| t == 101),
                        "1/{o} attacks 2/101 only: {:?}",
                        attacks(u)
                    );
                }
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            let checked: &[(usize, &str)] = if state == 4811 {
                &[(0, "units"), (5, "groups"), (6, "guys"), (11, "world")]
            } else {
                &[(5, "groups")]
            };
            for &(line, name) in checked {
                let ours = lines[line].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert_eq!(
                        at.map(|i| (i, a.bytes[i], b.bytes[i])),
                        None,
                        "{name} range {k} on {state}, record {} {}: (byte, ours, theirs)",
                        a.record,
                        a.field
                    );
                }
            }
        }
    }

    /// **Row 93's second shot** (item 4804, `docs/COMBAT.md` §93): the
    /// Armored Scout Car `1/107` (TI 219, land) releases its
    /// `CHAR_ATTACKWALK` round on 4838 at its head order's `2/96`, its copy
    /// on the gone `2/88`. Every ammo and units range on 4838..4840 is
    /// theirs, and theirs' record 5 on 4839 is `1/107`'s.
    #[test]
    fn row_93_s_scout_car_fires_at_its_head_order_s_target_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4838i64..=4840 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let car = built
                .sim
                .units
                .iter()
                .rposition(|u| u.owner == 1 && u.index == 107)
                .expect("1/107's slot");
            let ty = built.sim.units[car].ty.expect("a type");
            assert_eq!(
                built.sim.tables.unit_types[ty].type_index, 219,
                "1/107's TI"
            );
            assert_eq!(
                built.sim.units[car].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, name) in [(0usize, "units"), (3, "ammo")] {
                let ours = lines[line].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == line).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            if state == 4839 {
                let shot = built
                    .sim
                    .combat
                    .projectiles
                    .iter()
                    .find(|p| p.shooter == sim::combat::Obj::Unit(car))
                    .expect("1/107's round in the air on 4839");
                let head = built
                    .sim
                    .units
                    .iter()
                    .rposition(|u| u.owner == 2 && u.index == 96)
                    .expect("2/96's slot");
                assert_eq!(
                    shot.target,
                    Some(sim::combat::Obj::Unit(head)),
                    "aimed at the head order's 2/96"
                );
            }
        }
    }

    /// **Row 93's Armored Scout Car at the west edge sweeps no point past
    /// it** (item 4805, `docs/COLLISION.md` §5.5): `2/159` (TI 218, land)
    /// stands at `(3, 21945)` from state 6056 and proposes steps at `x <
    /// 0`; `Unit::move_step`'s bounds tests return before the probe, so
    /// its `unit_masks & 0x100000` stays clear on 6058 as theirs. Every
    /// units range on 6056..6060 matches theirs byte for byte.
    #[test]
    fn row_93_s_scout_car_at_the_map_s_edge_takes_no_soft_one_shot_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 6056i64..=6060 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let car = built
                .sim
                .units
                .iter()
                .rposition(|u| u.owner == 2 && u.index == 159)
                .expect("2/159's slot");
            let ty = built.sim.units[car].ty.expect("a type");
            assert_eq!(
                built.sim.tables.unit_types[ty].type_index, 218,
                "2/159's TI"
            );
            assert_eq!(
                built.sim.units[car].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            assert_eq!(
                built.sim.units[car].pos,
                sim::world::Pos::new(3, 21945),
                "pressed against the west edge on {state}"
            );
            if state == 6058 {
                assert!(
                    !built.sim.units[car].half_step,
                    "no soft one-shot from the point past the edge"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("the units line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }
    #[test]
    fn row_93_s_decoy_tiger_tank_leaves_the_chain_at_its_death_on_run1799_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 4) else {
            eprintln!("skipping: row 93's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1799/map-14");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1799's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 93's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3088i64..=3090 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let slot = |o: i16| {
                built
                    .sim
                    .units
                    .iter()
                    .rposition(|u| u.owner == 1 && u.index == o)
                    .expect("who=1's slot")
            };
            let (tank, bazooka) = (slot(38), slot(35));
            for (u, ti, name) in [(tank, 258, "Tiger Tank"), (bazooka, 140, "Bazooka")] {
                let ty = built.sim.units[u].ty.expect("a type");
                assert_eq!(
                    built.sim.tables.unit_types[ty].type_index, ti,
                    "{name}'s TI"
                );
                assert_eq!(loaded.unit_names[ty], name);
                assert_eq!(
                    built.sim.units[u].kind.domain,
                    sim::territory::attrition::Domain::Land
                );
            }
            let cell = sim::Cell { x: 16, y: 29 };
            assert_eq!(
                built.sim.units[bazooka].pos.cell(),
                cell,
                "1/35 on (16, 29)"
            );
            if state == 3088 {
                assert!(built.sim.units[tank].alive() && built.sim.units[tank].decoy);
                assert_eq!(built.sim.units[bazooka].chain.up, 38, "the decoy above it");
            } else {
                assert!(!built.sim.units[tank].alive(), "1/38 dead on {state}");
                assert_eq!(built.sim.units[bazooka].chain.up, -1, "1/35 heads the cell");
                assert_eq!(built.sim.object_head_words(cell), (35, 1), "WData::down");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[0].as_ref().expect("units");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            let ours = built.sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "world's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "world range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 88's fire raft sunk in its own work repaints its disc** (item
    /// 4689, `docs/RECGAME.md` §14.4): run1843, row 88's ranges to 3590.
    /// who=1's Heavy Fire Raft `1/139` (TI 335, sea), standing since 3562,
    /// fires and sinks in its own `fight` on 3573's tick; 3573 + 139 is a
    /// multiple of 64, so `Guy::process`'s repaint re-marks the 9×9 disc
    /// `Unit::close` cleared: world `block.body` records 1227, 1228, 1287
    /// and 1288 hold unit cells (446..454, 330..338) on 3574. Every world
    /// range on states 3573 to 3575, byte for byte.
    #[test]
    fn row_88_s_fire_raft_sunk_in_its_own_work_repaints_its_disc_on_run1843_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 4) else {
            eprintln!("skipping: row 88's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1843/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1843's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 88's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3573i64..=3575 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let raft = built
                .sim
                .units
                .iter()
                .rposition(|u| u.owner == 1 && u.index == 139)
                .expect("who=1's slot");
            let ty = built.sim.units[raft].ty.expect("a type");
            assert_eq!(
                built.sim.tables.unit_types[ty].type_index, 335,
                "the raft's TI"
            );
            assert_eq!(loaded.unit_names[ty], "Heavy Fire Raft");
            assert_eq!(
                built.sim.units[raft].kind.domain,
                sim::territory::attrition::Domain::Sea
            );
            assert_eq!(
                built.sim.units[raft].alive(),
                state == 3573,
                "1/139 on {state}"
            );
            let ours = built.sim.checksum_world();
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "world's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "world range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            if state == 3574 {
                let n = sim::movement::collide::UCELLS_PER_CELL;
                for x in 446..=454 {
                    for y in 330..=338 {
                        let (cx, cy) = (x / n, y / n);
                        let rec = i16::try_from(cy * 60 + cx).expect("a record");
                        let body = ours
                            .ranges
                            .iter()
                            .find(|r| r.field == "block.body" && r.record == rec)
                            .expect("the cell's block");
                        let i = (x % n) * n + (y % n);
                        assert_eq!(
                            body.bytes[(i / 8) as usize] >> (i % 8) & 1,
                            1,
                            "unit cell ({x}, {y}) marked on 3574"
                        );
                    }
                }
            }
        }
    }

    /// **Row 88's riders closed aboard leave their owner above the
    /// Market** (item 4693, `docs/RECGAME.md` §14.4): run1846, row 88's
    /// whole ranges take. On tick 3716 who=2's Transport Barges `2/24` and
    /// `2/64` (TI 320, sea) sink with King's Longbowmen (TI 178) aboard;
    /// each rider's `remove_from_inside` threads it on its retained point
    /// and `remove_from_world` takes it off, so the Market `2/2041`, under
    /// `2/88`'s point at world cell (47, 26), keeps `up_who` 2. Every
    /// units and builds range on states 3716 to 3718, byte for byte.
    #[test]
    fn row_88_s_riders_closed_aboard_leave_their_owner_above_the_market_on_run1846_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 4) else {
            eprintln!("skipping: row 88's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1846/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1846's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 88's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3716i64..=3718 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            // The rider and its barge by name, alive on 3716 only.
            for (o, ti, name, domain) in [
                (
                    88,
                    178,
                    "King's Longbowmen",
                    sim::territory::attrition::Domain::Land,
                ),
                (
                    24,
                    320,
                    "Transport Barge",
                    sim::territory::attrition::Domain::Sea,
                ),
            ] {
                let u = built
                    .sim
                    .units
                    .iter()
                    .rposition(|u| u.owner == 2 && u.index == o)
                    .expect("who=2's slot");
                let ty = built.sim.units[u].ty.expect("a type");
                assert_eq!(built.sim.tables.unit_types[ty].type_index, ti, "2/{o}'s TI");
                assert_eq!(loaded.unit_names[ty], name);
                assert_eq!(built.sim.units[u].kind.domain, domain);
                assert_eq!(
                    built.sim.units[u].alive(),
                    state == 3716,
                    "2/{o} on {state}"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for li in [0usize, 1] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {li}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {li} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // The Market's `up_who` (`+0x3f`): −1 until the riders close,
            // read by name off theirs' range and ours'.
            // The builds line opens each player's records with a
            // `who..y_internal` range, its first byte the player.
            let mut who = 0u8;
            let market = lines[1]
                .as_ref()
                .expect("builds")
                .ranges
                .iter()
                .find(|r| {
                    if r.field == "who..y_internal" {
                        who = r.bytes[0];
                    }
                    who == 2 && r.record == 2041 && r.field == "myhits..launch_frames"
                })
                .expect("the Market's range");
            let b = built.sim.building_by_o(2, 2041).expect("the Market");
            assert_eq!(
                loaded.build_names[built.sim.buildings[b].ty.expect("a type")],
                "Market"
            );
            let up_who = |bytes: &[u8]| {
                crate::checksum::fields::range_fields("builds", market.field, bytes)
                    .expect("the fields")
                    .into_iter()
                    .find(|(n, _)| n == "up_who")
                    .expect("up_who")
                    .1
            };
            let at = lines[1]
                .as_ref()
                .expect("builds")
                .ranges
                .iter()
                .position(|r| std::ptr::eq(r, market))
                .expect("its place");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            let want = if state == 3716 { -1 } else { 2 };
            assert_eq!(
                up_who(&market.bytes),
                want,
                "ours' Market up_who on {state}"
            );
            assert_eq!(
                up_who(&theirs[at].bytes),
                want,
                "theirs' Market up_who on {state}"
            );
        }
    }

    /// **Row 88's Carrack round comes down where its dead target was and
    /// forgets it** (item 4743, `docs/RECGAME.md` §14.4): run1846's ranges.
    /// who=1's Carrack `1/120` (TI 342, sea) has a round in the air, ammo
    /// slot 15, at who=2's Transport Barge `2/137` (TI 320, sea), dead by
    /// 4160 and still on the round, as theirs keeps it. On tick 4165 the
    /// round lands: `Ammo::do_damage@00678060`'s first test clears a dead
    /// target's pair (`:76`–`81`), `Ammo::check_hit@00678d90` writes it
    /// whatever it finds (`:42`–`44`, −1 at `:80`–`82`), and the puncture
    /// arm keeps the round in its slot at `flags 1`. Every ammo range on
    /// states 4165 to 4167, byte for byte; slot 15's `whom`/`ox` read off
    /// both sides: (2, 137) on 4165, (−1, −1) after.
    #[test]
    fn row_88_s_carrack_round_forgets_its_dead_target_where_it_sticks_on_run1846_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 4) else {
            eprintln!("skipping: row 88's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1846/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1846's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 88's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4165i64..=4167 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            // The shooter alive, its target dead, by name.
            for (who, o, ti, name, domain, alive) in [
                (
                    1u8,
                    120,
                    342,
                    "Carrack",
                    sim::territory::attrition::Domain::Sea,
                    true,
                ),
                (
                    2,
                    137,
                    320,
                    "Transport Barge",
                    sim::territory::attrition::Domain::Sea,
                    false,
                ),
            ] {
                let u = built
                    .sim
                    .units
                    .iter()
                    .rposition(|u| u.owner == who && u.index == o)
                    .expect("the slot");
                let ty = built.sim.units[u].ty.expect("a type");
                assert_eq!(
                    built.sim.tables.unit_types[ty].type_index, ti,
                    "{who}/{o}'s TI"
                );
                assert_eq!(loaded.unit_names[ty], name);
                assert_eq!(built.sim.units[u].kind.domain, domain);
                assert_eq!(built.sim.units[u].alive(), alive, "{who}/{o} on {state}");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[3].as_ref().expect("the ammo line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "ammo range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Slot 15's body: `whom` and `ox` are its seventeenth and
            // eighteenth words after the roll byte and the accuracy.
            let at = ours
                .ranges
                .iter()
                .position(|r| r.record == 15 && r.field == "rolling..start_roll_angle")
                .expect("slot 15's body");
            let pair = |b: &[u8]| {
                let w = |k: usize| i32::from_le_bytes(b[3 + 4 * k..7 + 4 * k].try_into().unwrap());
                (w(13), w(14), w(16), w(17))
            };
            let want = if state <= 4165 { (2, 137) } else { (-1, -1) };
            for (side, b) in [
                ("ours", &ours.ranges[at].bytes),
                ("theirs", &theirs[at].bytes),
            ] {
                let (who, o, whom, ox) = pair(b);
                assert_eq!((who, o), (1, 120), "{side}' shooter on {state}");
                assert_eq!((whom, ox), want, "{side}' whom, ox on {state}");
            }
        }
    }

    /// **Row 88's Despot is pushed onto army 3's emptied slot, and its move
    /// is that record's** (item 4746, `docs/RECGAME.md` §14.4): run1846's
    /// ranges. who=2's army 3 holds pool slot 11 (record 139) with Pikemen
    /// `2/80` and King's Longbowmen `2/106`; both are gone by 4362, the
    /// army not recounted. On tick 4362 who=2's Despot `2/150` (TI 352,
    /// land) is pushed: `get_open_slot` hands out slot 11, `copy_group`
    /// writes its one `Group`, whose `army` still reads 3, and the move
    /// that follows writes `order_num`, `form_num`, `(ox, oy)` and
    /// `o_angle` there. Every groups range on states 4362 to 4364, byte for
    /// byte; record 139's `army`, `num`, `order_num`, `form_num` and
    /// `(ox, oy)` read off both sides: 3, 2, 6, 2, (15904, 15851) on 4362,
    /// then 3, 1, 7, 1, (38952, 25752).
    #[test]
    fn row_88_s_despot_pushed_onto_army_3_s_emptied_slot_moves_that_record_on_run1846_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 4) else {
            eprintln!("skipping: row 88's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1846/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1846's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 88's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4362i64..=4364 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            // The Despot, by name.
            let u = built
                .sim
                .units
                .iter()
                .rposition(|u| u.owner == 2 && u.index == 150)
                .expect("the Despot's slot");
            let ty = built.sim.units[u].ty.expect("a type");
            assert_eq!(
                built.sim.tables.unit_types[ty].type_index, 352,
                "2/150's TI"
            );
            assert_eq!(loaded.unit_names[ty], "The Despot");
            assert_eq!(
                built.sim.units[u].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            assert!(built.sim.units[u].alive(), "2/150 on {state}");
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            let ours = lines[5].as_ref().expect("the groups line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 5).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "groups' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "groups range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            let at = ours
                .ranges
                .iter()
                .position(|r| r.record == 139 && r.field == "id..march")
                .expect("record 139");
            let read = |b: &[u8]| {
                let f = crate::checksum::fields::range_fields("groups", "id..march", b)
                    .expect("the fields");
                let v = |n: &str| f.iter().find(|(k, _)| k == n).expect("a field").1;
                (
                    v("army"),
                    v("num"),
                    v("order_num"),
                    v("form_num"),
                    v("ox"),
                    v("oy"),
                )
            };
            let want = if state == 4362 {
                (3, 2, 6, 2, 15904, 15851)
            } else {
                (3, 1, 7, 1, 38952, 25752)
            };
            let want = if state == 4364 {
                (want.0, 0, want.2, want.3, want.4, want.5)
            } else {
                want
            };
            for (side, b) in [
                ("ours", &ours.ranges[at].bytes),
                ("theirs", &theirs[at].bytes),
            ] {
                assert_eq!(read(b), want, "{side}' record 139 on {state}");
            }
        }
    }

    /// **Row 88's General comes out facing its heading** (item 4751,
    /// `docs/RECGAME.md` §14.4): run1846, row 88's ranges take. who=1's
    /// General `1/101` (TI 54, land) goes into `1/2011` on 4380 mid-turn,
    /// its figures facing 1757755093 with its heading 2110717952, and comes
    /// out on 4384 at (7848, 16152). `set_new_location(spot, 1, 1)` snaps
    /// both figures through `Guy::set_angle(+0x50, 1)`: `angle`,
    /// `last_angle` and `des_angle` all 2110717952 on both sides. Every
    /// units and guys range on states 4383 to 4386, byte for byte.
    #[test]
    fn row_88_s_general_comes_out_facing_its_heading_on_run1846_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 4) else {
            eprintln!("skipping: row 88's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1846/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1846's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 88's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        const HEADING: i64 = 2_110_717_952;
        for state in 4383i64..=4386 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            // The General, by name.
            let u = built
                .sim
                .units
                .iter()
                .rposition(|u| u.owner == 1 && u.index == 101)
                .expect("the General's slot");
            let ty = built.sim.units[u].ty.expect("a type");
            assert_eq!(built.sim.tables.unit_types[ty].type_index, 54, "1/101's TI");
            assert_eq!(
                built.sim.units[u].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            assert_eq!(
                built.sim.units[u].on_map,
                state >= 4384,
                "1/101 out on {state}"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0usize, "units"), (6, "guys")] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            if state != 4384 {
                continue;
            }
            // 1/101's two figures, read off both sides of the units line.
            let ours = lines[0].as_ref().expect("the units line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            let mut who = 0u8;
            let mut figures = 0;
            for (a, b) in ours.ranges.iter().zip(&theirs) {
                if a.field == "who..y_internal" {
                    who = a.bytes[0];
                }
                if who != 1 || a.record != 101 || a.field != "guy" {
                    continue;
                }
                figures += 1;
                for (side, bytes) in [("ours", &a.bytes), ("theirs", &b.bytes)] {
                    let f = crate::checksum::fields::range_fields("units", "guy", bytes)
                        .expect("the fields");
                    let v = |n: &str| f.iter().find(|(k, _)| k == n).expect("a field").1;
                    assert_eq!(
                        (v("angle"), v("last_angle"), v("des_angle")),
                        (HEADING, HEADING, HEADING),
                        "{side}' 1/101 figure {figures} on 4384"
                    );
                }
            }
            assert_eq!(figures, 2, "1/101's figures on 4384");
        }
    }

    /// **Row 88's tower seats a sixth Citizen at its owner's
    /// `FORTGARRISON` level** (item 4756, `docs/RECGAME.md` §14.4): run1846,
    /// row 88's whole file with ranges. who=2's Citizen `2/38` (TI 50,
    /// land) ends its walk to its tower `2/2014` on 4567 and goes in on
    /// tick 4567 behind five Citizens: `get_garrison_limit@00633f50`'s
    /// tower arm adds `TOWER_GARRISON_UPGRADE` at who=2's level 2, so the
    /// limit is 7. Every units, builds, guys, leaders and world range on
    /// states 4566 to 4569, byte for byte.
    #[test]
    fn row_88_s_tower_seats_a_sixth_citizen_at_its_owners_garrison_level_on_run1846_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SEVENTH, 4) else {
            eprintln!("skipping: row 88's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1846/map-18");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1846's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 88's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4566i64..=4569 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let s = &built.sim;
            let u = s
                .units
                .iter()
                .rposition(|u| u.owner == 2 && u.index == 38)
                .expect("the Citizen's slot");
            let ty = s.units[u].ty.expect("a type");
            assert_eq!(s.tables.unit_types[ty].type_index, 50, "2/38's TI");
            assert_eq!(
                s.units[u].kind.domain,
                sim::territory::attrition::Domain::Land
            );
            let b = s
                .buildings
                .iter()
                .rposition(|b| b.owner == 2 && b.index == 2014)
                .expect("the tower's slot");
            assert_eq!(s.garrison_limit(b), 7, "2/2014's limit on {state}");
            assert_eq!(
                s.units[u].inside == Some(b),
                state >= 4568,
                "2/38 inside 2/2014 on {state}"
            );
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(s, &look, &tribes);
            for (li, name) in [
                (0usize, "units"),
                (1, "builds"),
                (6, "guys"),
                (7, "leaders"),
                (11, "world"),
            ] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| r.line as usize == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
    }

    /// **Row 43's Slinger stones leave from piece 736's sockets** (item
    /// 4547, `docs/RECGAME.md` §12.3): run1787, the ranges take of row 43's
    /// file. who=2's Slingers `2/30` and `2/29` (TI 82, land, piece 736,
    /// `32 + 2 × 0x160`) loose at who=1's `1/14` on 3191 and 3192 on
    /// `CHAR_ATTACK1` frame 21; theirs' stones leave from (8571, 23834) and
    /// (8714, 24012), 174 over the ground, where ours left the figure's own
    /// square. Every ammo and units range on states 3191 to 3197, byte for
    /// byte.
    #[test]
    fn row_43_s_slinger_stones_leave_from_piece_736_s_sockets_on_run1787_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 2) else {
            eprintln!("skipping: row 43's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1787/map-7");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1787's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 43's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3191i64..=3197 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 3191 {
                // The two shooters by name: who=2's Slingers on piece 736.
                for o in [29, 30] {
                    let u = built.sim.unit_by_o(2, o).expect("who=2's Slinger");
                    let ty = built.sim.units[u].ty.expect("a type");
                    assert_eq!(built.sim.tables.unit_types[ty].type_index, 82, "2/{o}'s TI");
                    assert_eq!(built.sim.units[u].guys[0].gpiece, 736, "2/{o}'s piece");
                    assert_eq!(
                        built.sim.units[u].kind.domain,
                        sim::territory::attrition::Domain::Land
                    );
                }
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for li in [0usize, 3] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {li}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {li} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // Theirs' launch points by value: record 0's on 3192 and record
            // 2's on 3193, `launch.x`/`launch.y`/`sz` at bytes 7, 11, 15.
            let word = |b: &[u8], at: usize| i32::from_le_bytes(b[at..at + 4].try_into().unwrap());
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            let named = match state {
                3192 => Some((1, 0, (8571, 23834, 690))),
                3193 => Some((7, 2, (8714, 24012, 668))),
                _ => None,
            };
            if let Some((k, slot, (x, y, z))) = named {
                let ammo = lines[3].as_ref().expect("ammo");
                assert_eq!(ammo.ranges[k].record, slot);
                assert_eq!(ammo.ranges[k].field, "rolling..start_roll_angle");
                let b = &theirs[k].bytes;
                assert_eq!(
                    (word(b, 7), word(b, 11), word(b, 15)),
                    (x, y, z),
                    "theirs' launch"
                );
            }
        }
    }

    /// **Row 43's unbuilt Village closes and the borders are fixed** (item
    /// 4561, `docs/RECGAME.md` §12.3): run1787, the ranges take of row 43's
    /// file. who=2's Village site (building 2027 at cell (27, 25), placed,
    /// never started) closes on frame 3221 (state 3222); theirs'
    /// `Build::close` takes its `is a city` arm (`SubObjectData::flags &
    /// 0x20`, the whole `VILLAGE` lineage, built or not) and calls
    /// `Region::fix_borders`, so the next frame's `check_borders` starts the
    /// pass again from every region's first cell: on 3223 every leader's
    /// `reg_terr[1]` is zeroed and recounted (who=1's 130, theirs) and every
    /// city's `bordering` is cleared. Ours carried the Temple's pass of 3210
    /// on to its end (who=0's 368, cities 3, 4 and 6 at 6). The leaders and
    /// cities lines on states 3221 to 3226, byte for byte.
    #[test]
    fn row_43_s_unbuilt_village_close_fixes_the_borders_on_run1787_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 2) else {
            eprintln!("skipping: row 43's recording is missing");
            return;
        };
        let map = home.join("ron-golden/run1787/map-7");
        let Some(ranges) = crate::testenv::experiment(&map, "rontrace.ranges") else {
            eprintln!("skipping: run1787's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 43's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let village = |sim: &sim::Sim| {
            sim.buildings.iter().position(|b| {
                b.owner == 2
                    && b.index == 2027
                    && b.ty.is_some_and(|t| {
                        sim.tables.build_types[t].ident == sim::cities::build::Ident::Village
                    })
            })
        };
        for state in 3221i64..=3226 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 3221 {
                // The site by name: who=2's Village, placed and never started.
                let b = village(&built.sim).expect("who=2's Village site");
                let site = &built.sim.buildings[b];
                assert!(site.alive && !site.started && !site.active, "the site");
                assert_eq!(site.pos.cell(), sim::world::Cell { x: 27, y: 25 });
                assert_eq!(site.city, None, "an unbuilt site has no city");
            }
            if state == 3222 {
                let b = village(&built.sim).expect("who=2's Village site");
                assert!(!built.sim.buildings[b].alive, "the site closed");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for li in [7usize, 8] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {li}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert!(
                        at.is_none() && a.bytes.len() == b.bytes.len(),
                        "line {li} range {k} on {state}, record {} {}: byte {at:?} ours {:?}, theirs {:?}",
                        a.record,
                        a.field,
                        at.map(|i| a.bytes[i]),
                        at.map(|i| b.bytes[i])
                    );
                }
            }
            if state == 3223 {
                // Theirs by value: who=1's `reg_terr[1]` (`+0x145e + 2`,
                // byte 5208 of `who..ally_mask`) is the restarted pass's
                // first frame, 130; who=0's and who=2's are 0.
                let leaders = lines[7].as_ref().expect("leaders");
                let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
                for (who, want) in [(0i16, 0u16), (1, 130), (2, 0)] {
                    let k = leaders
                        .ranges
                        .iter()
                        .position(|r| r.record == who && r.field == "who..ally_mask")
                        .expect("the leader's range");
                    let b = &theirs[k].bytes;
                    assert_eq!(
                        u16::from_le_bytes([b[5208], b[5209]]),
                        want,
                        "theirs' who={who} reg_terr[1]"
                    );
                }
            }
        }
    }

    /// Item 4642 also changes Great Sahara's group destination. Run1787
    /// keeps every field around the first step of the recorded formation.
    #[test]
    fn row_43_s_muster_and_first_steps_match_run1787() {
        use crate::diff::checksum_lines::packets::{Pieces, compare, our_lines};
        let (Some(inst), Some(pieces), (Some(rcx), _)) =
            (crate::testenv::install(), Pieces::read(), paths(&FIFTH, 2))
        else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1787/map-7"), "rontrace.ranges")
        else {
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).unwrap();
        let loaded = crate::load::load(&inst).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).unwrap();
        assert_eq!(record.mask, 0xffb);
        for state in 3831..=3836 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let theirs = crate::diff::checksum_frames::record::stream_at(&mut record, state)
                .expect("run1787 covers the muster");
            let ours = our_lines(&built.sim, &pieces);
            for (line, outcome) in compare(&ours, &theirs).iter().enumerate() {
                if record.mask & (1 << line) != 0 {
                    assert_eq!(
                        outcome.parted, 0,
                        "state {state}, line {line}: {:?}",
                        outcome.first
                    );
                }
            }
        }
    }

    /// **The fifth's files carry the declared seats and team** (item
    /// 4527): each `item4527-row<RRR>-6000.rcx` the client recorded, read
    /// back, holds the declaration's three `PLAYER` rows slot for slot —
    /// `flags`, `tribe`, `who`, `team`, `handicap`, `play` — no fourth
    /// active slot, and `PLAYERS 2`, so what the original plays is the
    /// game declared before it was written.
    #[test]
    fn the_fifth_s_files_carry_the_declared_seats_and_team() {
        files_carry_the_declared_seats_and_team(&FIFTH);
    }

    fn files_carry_the_declared_seats_and_team(b: &Battery) {
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in b.table.iter().enumerate() {
            let (Some(rcx), _) = paths(b, k) else {
                eprintln!("skipping: row {} has no file", held.row);
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            assert_eq!(
                rec.options[crate::recgame::PLAYERS_OPTION],
                2,
                "row {}",
                held.row
            );
            let active: Vec<_> = rec.slots.iter().filter(|s| s.active()).collect();
            assert_eq!(active.len(), held.players.len(), "row {}: seats", held.row);
            for (slot, row) in active.iter().zip(held.players) {
                let got = (
                    i64::from(slot.flags),
                    i64::from(slot.tribe),
                    i64::from(slot.who),
                    i64::from(slot.team),
                    i64::from(slot.handicap),
                    i64::from(slot.play),
                );
                let want = (
                    field(row, "flags"),
                    field(row, "tribe"),
                    field(row, "who"),
                    field(row, "team"),
                    field(row, "handicap"),
                    field(row, "play"),
                );
                assert_eq!(got, want, "row {}: {row}", held.row);
            }
        }
    }

    /// **A take in flight** (DECISIONS 156 §5): the runner writes
    /// `<run>/receipt.json` when the game has exited, so a trace with no
    /// receipt beside its map directory is still being written, or died.
    /// `gate-4629` went red on run1810's trace, twenty minutes into its
    /// take, on a row no pin yet named.
    fn in_flight(take: &std::path::Path) -> bool {
        take.parent()
            .and_then(std::path::Path::parent)
            .is_none_or(|run| !run.join("receipt.json").is_file())
    }

    #[test]
    fn a_trace_with_no_receipt_is_a_take_in_flight() {
        let run = std::env::temp_dir().join(format!("attrition-in-flight-{}", std::process::id()));
        let map = run.join("map-7");
        std::fs::create_dir_all(&map).expect("the run directory");
        let take = map.join("rontrace.log");
        std::fs::write(&take, b"RONT").expect("the trace");
        assert!(in_flight(&take), "no receipt yet");
        std::fs::write(run.join("receipt.json"), b"[]").expect("the receipt");
        assert!(!in_flight(&take), "the receipt is written");
        std::fs::remove_dir_all(&run).expect("removed");
    }

    fn games_score_as_pinned(b: &Battery) {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let mut wrong: Vec<String> = Vec::new();
        for (k, held) in b.table.iter().enumerate() {
            let (Some(rcx), Some(take)) = paths(b, k) else {
                eprintln!(
                    "skipping: row {} has no file or no run{} take",
                    held.row,
                    b.run + k
                );
                continue;
            };
            let pin = &b.scores[k];
            if pin.is_none() && in_flight(&take) {
                eprintln!(
                    "skipping: row {} run{} has no receipt and no pin, a take in flight",
                    held.row,
                    b.run + k
                );
                continue;
            }
            let until = pin.as_ref().and_then(|p| p.last);
            let score =
                match crate::checksum::playback::compare_until(inst.root(), &rcx, &take, until) {
                    Ok(s) => s,
                    Err(e) => {
                        wrong.push(format!(
                            "row {} run{}: not scored: {e}",
                            held.row,
                            b.run + k
                        ));
                        continue;
                    }
                };
            let first: Vec<First> = crate::checksum::CHECKSUM_LINES
                .iter()
                .zip(&score.first)
                .filter_map(|(l, f)| f.map(|f| (l.0, f)))
                .collect();
            eprintln!(
                "HELD OUT row {} run{}: states {} agreed {:?} first {first:?} over {:?}",
                held.row,
                b.run + k,
                score.states,
                score.agreed,
                score.over
            );
            for (line, d) in crate::checksum::CHECKSUM_LINES.iter().zip(&score.details) {
                if let Some(d) = d {
                    eprintln!("  {}: {d}", line.0);
                }
            }
            let Some(pin) = pin else {
                wrong.push(format!(
                    "row {}: run{} is taken and {}[{k}] is unpinned",
                    held.row,
                    b.run + k,
                    b.scores_name
                ));
                continue;
            };
            let want = pin.moved.unwrap_or(pin.found);
            let got = (score.states, score.agreed, first, score.over);
            let (fails, drift) = held_verdict(&want, &got);
            for d in &drift {
                eprintln!(
                    "HELD OUT DRIFT row {} run{}: {d} (printed, not held)",
                    held.row,
                    b.run + k
                );
            }
            if !fails.is_empty() {
                wrong.push(format!(
                    "row {} run{}: {}; got {got:?}",
                    held.row,
                    b.run + k,
                    fails.join("; ")
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "the held-out games against their pins:\n{}",
            wrong.join("\n")
        );
    }

    /// **Row 140's Dutch seat starts with both stats bits raised** (item
    /// 4457, `docs/RECGAME.md` §10.3): run1725, the ranges take of run1707's
    /// file, holds setup's set. `Leader::init@006e3930:544` gives the Dutch
    /// (`has_tribe_bonus(0x16)`, `dutch_free_commerce`) their next Commerce
    /// epoch through `gain_tech(…, 1)`, which passes the tech gate
    /// (`gain_tech@006dcb60:935`) and reaches the tail's `leader_flags |=
    /// 0xc000000` (`:2313`). This crate laid the epoch into the tree and put
    /// both stats bits back as they stood. Every leaders range on state 0,
    /// ours against theirs, byte for byte: red on the tree before the fix,
    /// at range 128, record 1, `flags` byte 3, ours `0b`, theirs `0f`
    /// (`unit_stats_dirty`, `0x4000000`).
    #[test]
    fn row_140_s_dutch_seat_starts_with_both_stats_bits_on_run1725_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 7) else {
            eprintln!("skipping: row 140's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1725/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1725's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 140's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let built = crate::checksum::playback::recording_start(&loaded, &rec);
        assert_eq!(built.sim.frame, 0);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record.first_of(-1).expect("setup's set").clone();
        let theirs = record.ranges(&set).expect("the set's ranges");
        let theirs: Vec<_> = theirs.iter().filter(|r| r.line == 7).collect();
        let ours = built.sim.checksum_leaders();
        assert_eq!(ours.ranges.len(), theirs.len(), "leaders ranges on state 0");
        for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
            assert_eq!(
                a.bytes, b.bytes,
                "leaders range {k} on state 0, record {} {}",
                a.record, a.field
            );
        }
        // The Dutch seat's `leader_flags`, by name: byte 3 of range 128.
        assert_eq!(theirs[128].bytes[3], 0x0f, "theirs' leader_flags byte 3");
    }

    /// **Row 110's Elite Special Forces jam who=1's Tower** (item 4541,
    /// `docs/COMBAT.md` §8.6): run1742, the ranges take of run1735's file.
    /// who=2's Elite Special Forces `2/0` (TI 77, land, specials slot 0)
    /// stands beside who=1's Tower `1/2040` (type 111, `ANTI_AIR`) when the
    /// Tower's 32-frame `Build::do_attack@006228f0` runs on 5576.
    /// `ObjectData::is_jammed@00653660` finds it inside `GENERAL_RADIUS ×
    /// 0x180`, so the Tower takes `build_masks |= 0x8000` and holds its
    /// shot, and the unit takes `unit_masks2 |= 8`; on 5600, the unit's own
    /// phase, `Unit::process@00610bc0`'s caster arm trades the 8 for
    /// `unit_masks |= 0x80000000`. Red on the tree before the fix at units
    /// range 1673 on 5577, record 0 `collide_frame..play` byte 36
    /// (`unit_masks2`), ours 0, theirs 8, and builds range 1554, record
    /// 2040 `job_counter..demolition` byte 25 (`build_masks`' high byte),
    /// ours 0x10, theirs 0x90. Every units and builds range on 5575 to
    /// 5610, byte for byte.
    #[test]
    fn row_110_s_special_forces_jam_the_tower_on_run1742_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 5) else {
            eprintln!("skipping: row 110's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1742/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1742's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 110's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 5575i64..=5610 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (line, name) in [(0u8, "units"), (1, "builds")] {
                let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
                let ours = lines[line as usize].as_ref().expect("the line");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert_eq!(
                        at.map(|i| (i, a.bytes[i], b.bytes[i])),
                        None,
                        "{name} range {k} on {state}, record {} {}: (byte, ours, theirs)",
                        a.record,
                        a.field
                    );
                    assert_eq!(a.bytes.len(), b.bytes.len(), "{name} range {k} on {state}");
                }
                assert_eq!(ours.ranges.len(), theirs.len(), "{name} ranges on {state}");
            }
            let sim = &built.sim;
            let sf = sim
                .units
                .iter()
                .position(|u| u.alive() && u.owner == 2 && u.index == 0)
                .expect("2/0");
            let tower = sim
                .buildings
                .iter()
                .position(|b| b.alive && b.owner == 1 && b.index == 2040)
                .expect("1/2040");
            let jammer = sim.units[sf].unit_masks2 & sim::combat::umask2::JAMMER != 0;
            if state == 5577 {
                // The two by name, and theirs' two bits.
                let u = &sim.units[sf];
                assert_eq!(u.type_index, 77, "Elite Special Forces");
                assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Land);
                assert_eq!(u.special, Some(0), "specials slot 0");
                assert_eq!(sim.buildings[tower].ty, Some(111), "the Tower");
                let units: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
                let builds: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
                assert_eq!(units[1673].bytes[36], 8, "theirs' unit_masks2");
                assert_eq!(builds[1554].bytes[25], 0x90, "theirs' build_masks");
                assert!(jammer, "ours' unit_masks2 & 8");
                assert!(sim.buildings[tower].jammed, "ours' build_masks & 0x8000");
                assert!(!sim.units[sf].jam_shown);
            }
            if state == 5601 {
                // The caster arm on 5600: the 8 traded for the top bit.
                assert!(!jammer, "the 8 dropped on 5600");
                assert!(sim.units[sf].jam_shown, "unit_masks & 0x80000000");
                assert!(sim.buildings[tower].jammed, "the Tower stays jammed");
            }
        }
    }

    /// **Row 110's Space Program sees every enemy building in the danger
    /// map** (item 4550, `docs/DANGER.md` §5): run1742, the ranges take of
    /// run1735's file. who=2 holds `leader_flags & 0x800` from its Space
    /// Program between the rebuilds of 5400 and 5600, and
    /// `WallData::is_seen@00642bd0`'s second clause takes that bit (beside
    /// `ever_seen & ally_mask`, `num_units[0x141]` and `reveal_map == 3`)
    /// for a started building. So `GameDaemon::do_danger@00732390`'s enemy
    /// arm stops halving who=1's buildings in who=2's row on the rebuild of
    /// 5600, among them the Barracks-line `1/2030` (type 13, no city) that
    /// no ally of who=2 has ever seen. This crate's `build_is_seen` read
    /// `ever_seen` alone: red on the tree before the fix at world range 3631
    /// on 5601, record 2 `danger`, byte 2328 (half-cell (12, 19)), ours
    /// 0x25, theirs 0x32. Every world range on 5600 and 5601, byte for
    /// byte.
    #[test]
    fn row_110_s_space_program_sees_every_enemy_building_in_the_danger_map_on_run1742_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 5) else {
            eprintln!("skipping: row 110's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1742/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1742's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 110's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [5401i64, 5600, 5601] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            // who=2's `leader_flags` byte 1, theirs: `0x800` is off on 5401
            // and on by 5600.
            let lines = crate::checksum::state::ranges(sim, &look, &tribes);
            let leaders = lines[7].as_ref().expect("the leaders line");
            let theirs_leaders: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            let k = leaders
                .ranges
                .iter()
                .position(|r| r.record == 2 && r.field == "flags")
                .expect("who=2's flags");
            let reveal = theirs_leaders[k].bytes[1] & 0x08 != 0;
            assert_eq!(
                reveal,
                state != 5401,
                "theirs' who=2 leader_flags & 0x800 on {state}"
            );
            assert_eq!(
                leaders.ranges[k].bytes, theirs_leaders[k].bytes,
                "who=2's flags"
            );
            if state == 5401 {
                continue;
            }
            // The Barracks-line building by name: started, never seen by
            // who=2's side, and seen by the leader bit alone.
            let b = sim
                .buildings
                .iter()
                .position(|b| b.alive && b.owner == 1 && b.index == 2030)
                .expect("1/2030");
            let bd = &sim.buildings[b];
            assert_eq!(bd.ty, Some(13), "1/2030's type");
            assert!(
                bd.active && bd.started && bd.city.is_none(),
                "1/2030 finished, no city"
            );
            assert_eq!(bd.ever_seen & 0x4, 0, "who=2 never saw 1/2030");
            let ours = sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            if state == 5601 {
                // Half-cell (12, 19) of who=2's row, 1/2030's north-west
                // neighbour: its 50, halved once for the ring and not
                // again for being unseen.
                let k = ours
                    .ranges
                    .iter()
                    .position(|r| r.record == 2 && r.field == "danger")
                    .expect("who=2's danger row");
                assert_eq!(k, 3631, "the booking's range");
                assert_eq!(
                    theirs[k].bytes[2328..2332],
                    [0x32, 0, 0, 0],
                    "theirs' (12, 19)"
                );
            }
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "world range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "world ranges on {state}");
            // Asked after the comparison, so the red names the record.
            if state == 5601 {
                assert!(sim.build_is_seen(b, 2), "who=2 sees 1/2030 by its 0x800");
            }
        }
    }

    /// **Row 110's losing wonder site closes without the unit-stats bit**
    /// (item 4540, `docs/RECGAME.md` §11): run1742, the ranges take of
    /// run1735's file. On 5408 who=2's wonder `2/2030` finishes and
    /// who=1's site of the same type, unfinished, closes with it.
    /// `Build::close@00628980`'s wonder arm (`close_wonder`, `leader_flags
    /// |= 0x4000000`) is gated on `BuildData::wonder >= 0` (`+0x76`), the
    /// slot only an activation's `Wonders::init_wonder` gives, so the site
    /// raises the close's wall bit alone. Every leaders range on 5408 to
    /// 5410, ours against theirs, byte for byte: red on the tree before the
    /// fix at range 128 on 5409, record 1 `flags`, byte 3 ours `0e`,
    /// theirs `0a`.
    #[test]
    fn row_110_s_losing_wonder_site_closes_without_the_unit_stats_bit_on_run1742_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 5) else {
            eprintln!("skipping: row 110's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1742/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1742's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 110's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 5408..=5410 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            let ours = built.sim.checksum_leaders();
            assert_eq!(ours.ranges.len(), theirs.len(), "leaders ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            if state == 5409 {
                // who=1's `leader_flags`, by name: the economy and wall
                // bits, not the unit-stats one.
                assert_eq!(
                    (ours.ranges[128].record, ours.ranges[128].field),
                    (1, "flags")
                );
                assert_eq!(theirs[128].bytes[3], 0x0a, "theirs' leader_flags byte 3");
                // The two buildings: who=2's wonder up, who=1's site gone.
                let sim = &built.sim;
                let won = sim
                    .buildings
                    .iter()
                    .position(|b| b.owner == 2 && b.index == 2030)
                    .expect("2/2030");
                let ty = sim.buildings[won].ty.expect("its type");
                assert!(sim.is_wonder_building(ty) && sim.buildings[won].active);
                assert!(
                    sim.buildings
                        .iter()
                        .any(|b| b.owner == 1 && b.ty == Some(ty) && !b.alive && !b.active),
                    "who=1's unfinished site of the type, closed"
                );
            }
        }
    }

    /// **Row 140's Dutch merchants keep their cached armour for a frame**
    /// (item 4464, `docs/RECGAME.md` §10.3): on 3937 the Dutch seat (who=1)
    /// reaches its first age (`ages` 0 -> 1) inside the objects pass, and
    /// the `gain_tech` tail raises `0x4000000`. `ObjectData::armor@00647db0`
    /// would add `ages × DUTCH_ATTACK_BONUS` for its Armed Merchants (type
    /// 0x3e). But `myarmor` (`UnitData +0x9c`) is a cache that only
    /// `Unit::update_armor@006054c0` writes, and the next frame's
    /// `Leader::process` reaches it through `calc_unit_stats@006cf970`. So
    /// theirs reads 1 on 3937 and 2 on 3938. Every units range on 3937 and
    /// 3938, ours against run1725, byte for byte: red on the tree before
    /// the fix, at range 173 (`1/1`), byte 84, ours 2, theirs 1.
    #[test]
    fn row_140_s_dutch_merchants_keep_their_cached_armour_on_run1725_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 7) else {
            eprintln!("skipping: row 140's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1725/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1725's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 140's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, want) in [(3937, 1u8), (3938, 2)] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let theirs = record.ranges(&set).expect("the set's ranges");
            let theirs: Vec<_> = theirs.iter().filter(|r| r.line == 0).collect();
            let ours = built.sim.checksum_units();
            assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // The Armed Merchant `1/1`'s `myarmor`, by name: byte 84 of range 173.
            assert_eq!(
                theirs[173].bytes[0x9c - 0x48],
                want,
                "theirs' myarmor on {state}"
            );
        }
    }

    /// **Row 140's boarder keeps its walk's `last_z` on the frame it
    /// boards** (item 4467, `docs/CHECKSUM.md` §23.9): on 4026 who=1's
    /// `1/0` (`TypeIndex` 69, land) walks its one figure onto its `des`
    /// (29565, 22740) and then boards the carrier, after its own `process`.
    /// `Unit::process@00610bc0` chose its arm on `inside_up` at its head,
    /// so the figure ran `Guy::move`, whose head copied `last_z = z` (−33,
    /// the ground the 4025 step wrote at `last` (29583, 22730)); the inside
    /// arm's `last_z = z` (`:582`) runs from 4027. This crate keyed the
    /// arm on the unit's state at the checksum and wrote the new `z` (−30)
    /// on the boarding frame. Every units and guys range on 4026 and 4027,
    /// ours against theirs, byte for byte: red on the tree before the fix,
    /// at units range 163 and guys range 52, record 0, `last_z` (byte 104),
    /// ours `e2`, theirs `df`.
    #[test]
    fn row_140_s_boarder_keeps_its_walk_s_last_z_on_run1725_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 7) else {
            eprintln!("skipping: row 140's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1725/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1725's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 140's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, want) in [(4026, -33i8), (4027, -30)] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            for (line, ours) in [
                (0u8, built.sim.checksum_units()),
                (6u8, built.sim.checksum_guys()),
            ] {
                let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
                if line == 6 {
                    // `1/0`'s figure's `last_z`, by name: byte 104 of guys range 52.
                    assert_eq!(
                        theirs[52].bytes[104] as i8, want,
                        "theirs' last_z on {state}"
                    );
                }
            }
        }
    }

    /// **Row 60's pushed caravan keeps its crew's `des` on guy 0's body**
    /// (item 4460, `docs/RECGAME.md` §10.3): run1722, the ranges take of
    /// run1703's file. On tick 2106 the computer's Caravan `1/40` (type 59)
    /// is pushed (−2, −2) to (37942, 19990) by a collision.
    /// `Unit::set_new_location@005f8d20` writes `des` on the squad alone
    /// (`+0xb5`, one figure), and with `param_3` 0 guy 0's body stays on
    /// (37944, 19992). The two trackless crew figures' `des` is written only by
    /// `Guy::set_new_location@005d86f0`'s crew loop, on guy 0's last point.
    /// This crate reported it as the unit's point. Every units and guys range on
    /// 2107 and 2108, byte for byte: red on the tree before the fix at units
    /// range 1429 and guys range 399, record 40, `des_x` (byte 84), ours
    /// 37942, theirs 37944.
    #[test]
    fn row_60_s_pushed_caravan_keeps_its_crew_s_des_on_run1722_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 3) else {
            eprintln!("skipping: row 60's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1722/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1722's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 60's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [2107, 2108] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            for (line, ours) in [
                (0u8, built.sim.checksum_units()),
                (6u8, built.sim.checksum_guys()),
            ] {
                let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
                if line == 6 && state == 2107 {
                    // `1/40`'s first crew figure's `des_x`, by name: bytes
                    // 84..88 of guys range 399.
                    assert_eq!(
                        &theirs[399].bytes[84..88],
                        &37944i32.to_le_bytes(),
                        "theirs' crew des_x on {state}"
                    );
                }
            }
        }
    }

    /// **Row 60's Observation Post lights `seen3`** (item 4480,
    /// `docs/RECGAME.md` §10.3, `docs/VISION.md` §4): run1722, the ranges
    /// take of run1703's file. On 3984 who=1's Observation Post `1/59`
    /// (building type 108, LOS 9, the `DETECT` objmask) lights its disc
    /// round fog cell (91, 79). `Wall::init@0063e9b0` runs
    /// `Object::init@00647750`, whose `has_objmask(0x2000000)` sets
    /// `field_0x8 | 0x40` for a building as for a unit, and
    /// `Object::update_seen@00651b80` then writes `seen3` over the whole
    /// disc. This crate passed a building's sweep no `seen3`. Every world
    /// range on 3983 and 3984, byte for byte: red on the tree before the fix
    /// at range 3627 on 3984, `seen3`, 433 bytes ours 0x00, theirs 0x02.
    #[test]
    fn row_60_s_observation_post_lights_seen3_on_run1722_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 3) else {
            eprintln!("skipping: row 60's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1722/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1722's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 60's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, lit) in [(3983, 0u8), (3984, 2u8)] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "world's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert!(
                    a.bytes == b.bytes,
                    "world range {k} on {state}, record {} {}: {} bytes differ",
                    a.record,
                    a.field,
                    a.bytes.iter().zip(&b.bytes).filter(|(x, y)| x != y).count()
                );
            }
            // Theirs' `seen3` at the post's own cell, by name: who=1's bit
            // arrives on 3984.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.field == "seen3")
                .expect("seen3");
            let fw = built.sim.world.fog_xs() as usize;
            assert_eq!(fw * fw, theirs[k].bytes.len(), "seen3 is the fog grid");
            assert_eq!(
                theirs[k].bytes[79 * fw + 91] & 2,
                lit,
                "theirs' seen3 at (91, 79) on {state}"
            );
        }
    }

    /// **Row 60's Dragoon keeps its dropped target's uid** (item 4476,
    /// `docs/RECGAME.md` §10.3): run1722, the ranges take of run1703's file.
    /// On 3756 the Dragoon `1/21` (TypeIndex 189, land) holds the
    /// fire-on-the-move target `0/11`, uid 18; on 3757 both sides drop it
    /// (`cavarch_o` −1, `cavarch_who` −1), and theirs keeps `cavarch_uid`
    /// 18: every writer of `UnitData +0xa6` writes it only on a find
    /// (`Unit::fight@005fd4d0`, `Group::action_spell@006fe1a0`). This crate
    /// read the uid off the held target and wrote 0 without one. Every units
    /// range on 3756 and 3757, byte for byte: red on the tree before the fix
    /// at range 788 on 3757, record 21 `collide_frame..play`, `cavarch_uid`
    /// ours 0, theirs 18.
    #[test]
    fn row_60_s_dragoon_keeps_its_dropped_target_s_uid_on_run1722_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 3) else {
            eprintln!("skipping: row 60's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1722/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1722's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 60's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, held) in [(3756, 11), (3757, -1)] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Theirs' record 21, by name: the target dropped, the uid kept.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 21 && r.field == "collide_frame..play")
                .expect("record 21");
            let f = crate::checksum::fields::range_fields(
                "units",
                ours.ranges[k].field,
                &theirs[k].bytes,
            )
            .expect("record 21's fields");
            let get = |n: &str| f.iter().find(|(m, _)| m == n).map(|x| x.1);
            assert_eq!(get("cavarch_o"), Some(held), "theirs' cavarch_o on {state}");
            assert_eq!(
                get("cavarch_uid"),
                Some(18),
                "theirs' cavarch_uid on {state}"
            );
        }
    }

    /// **Row 60's army push zeroes the emptied last slot's origin** (item
    /// 4473, `docs/RECGAME.md` §10.3): run1722, the ranges take of run1703's
    /// file. On 3598 who=1's army 1 takes `1/169` through
    /// `Army::add_unit@006f9f40:37`'s `Groups::push_group(who, g, 1)`, into
    /// slot 67, while `last_group` names slot 68 (record 68), empty on both
    /// sides since its members left. `Group::equals_group@00708000` asks the
    /// last slot's `get_num@00714700`, whose empty arm writes `ox`/`oy` 0.
    /// This crate's army push skipped `equals_group`'s side effects. Every
    /// groups range on 3597 and 3598, byte for byte: red on the tree before
    /// the fix at range 92 on 3598, record 68 `id..march`, `ox` ours 33720,
    /// theirs 0 (`oy` 15048, 0).
    #[test]
    fn row_60_s_army_push_zeroes_the_empty_last_slot_s_origin_on_run1722_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 3) else {
            eprintln!("skipping: row 60's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1722/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1722's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 60's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [3597, 3598] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_groups();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 5).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "groups' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "groups range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Record 68's `ox` (`+0x18`, byte 20 of `id..march`), by name.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 68 && r.field == "id..march")
                .expect("record 68");
            let want: i32 = if state == 3597 { 33720 } else { 0 };
            assert_eq!(
                &theirs[k].bytes[20..24],
                &want.to_le_bytes(),
                "theirs' record 68 ox on {state}"
            );
        }
    }

    /// **Row 85's army drops the squad member its sort unpointed** (item
    /// 4493, `docs/RECGAME.md` §11.1): run1751, the ranges take of run1747's
    /// file, holds the groups line's every range on 3830 and 3831. On 3830
    /// computer 1's army 3 (record 68, who=1's slot 4) moves; its
    /// `Form::categorize` sorts `[117, 121]`, killing the follower-first
    /// squad `1/119..1/121` — only `1/121` listed, so only its `+0x80`
    /// cleared — and re-adding it whole. A follower's `GROUP_MOVE` then
    /// refreshes its order, and `Group::refresh_group_order@00713a50` opens
    /// with `normalize`, which prunes `1/121`: theirs' record 68 reads `num`
    /// 3, `[117, 119, 120]`, where this crate kept `num` 4. Every groups
    /// range on both states, ours against theirs, byte for byte.
    #[test]
    fn row_85_s_refresh_prunes_the_member_its_sort_unpointed_on_run1751_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&THIRD, 4) else {
            eprintln!("skipping: row 85's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1751/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1751's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 85's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [3830, 3831] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_groups();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 5).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "groups' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "groups range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Record 68's `num` (`+0xc`, byte 8 of `id..march`), by name.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 68 && r.field == "id..march")
                .expect("record 68");
            let want: i32 = if state == 3830 { 2 } else { 3 };
            assert_eq!(
                &theirs[k].bytes[8..12],
                &want.to_le_bytes(),
                "theirs' record 68 num on {state}"
            );
        }
    }

    /// **Row 5's Slinger stone leaves from the original's socket** (item
    /// 4507, `docs/RECGAME.md` §11.1): run1753, the ammo take of run1743's
    /// file (`RNG_MASK=0x8u`), holds every ammo range on 4804 to 4806. On
    /// 4805 who=1's Slinger `1/22` (type 82, piece 32) looses its
    /// `CHAR_ATTACK2` stone at frame 22 from (5064, 30744) facing
    /// −1,097,334,784, and theirs leaves from (4945, 30709): range 1,
    /// record 0, `rolling..start_roll_angle` bytes 7 and 11 (`launch.x`,
    /// `launch.y`), then the aim's angle (byte 41) and `dx` (byte 84) that
    /// follow from it. Every ammo range on the three states, ours against
    /// theirs, byte for byte: red on the tree before the re-fit, at range 1
    /// on 4805, where ours left from (4944, 30710).
    #[test]
    fn row_5_s_slinger_stone_leaves_from_the_original_s_socket_on_run1753_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&THIRD, 0) else {
            eprintln!("skipping: row 5's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1753/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1753's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 5's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [4804, 4805, 4806] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_ammo().expect("ours' ammo line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "ammo range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Theirs' slot 0 `launch.x, launch.y`, by name, from 4805.
            if state >= 4805 {
                let b = &theirs[1].bytes;
                let word =
                    |k: usize| i32::from_le_bytes(b[3 + 4 * k..7 + 4 * k].try_into().unwrap());
                assert_eq!(
                    (word(1), word(2)),
                    (4945, 30709),
                    "theirs' launch on {state}"
                );
            }
        }
    }

    /// **Row 75's crossbow bolt leaves from the original's socket** (item
    /// 4517, `docs/RECGAME.md` §12): run1768, the ammo take of run1763's
    /// file (`RNG_MASK=0x8u`), holds every ammo range of the game. On 4004,
    /// the game's first round, who=1's Crossbowmen `1/163` (TI 172, land,
    /// piece 122) looses its `CHAR_ATTACK3` bolt at frame 6 from (3960,
    /// 34440) facing −475,070,464, and theirs leaves from (3923, 34374):
    /// range 1, record 0, `rolling..start_roll_angle` byte 7 (`launch.x`),
    /// then the aim's angle (byte 41) and `dx` (bytes 83 and 84) that follow
    /// from it. Every ammo range on 4003 to 4013, ours against theirs, byte
    /// for byte: red on the tree before the socket's sweep, at range 1 on
    /// 4004, where ours left from (3922, 34374).
    #[test]
    fn row_75_s_crossbow_bolt_leaves_from_the_original_s_socket_on_run1768_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FOURTH, 3) else {
            eprintln!("skipping: row 75's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1768/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1768's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 75's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4003i64..=4013 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_ammo().expect("ours' ammo line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "ammo range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
                assert_eq!(a.bytes.len(), b.bytes.len(), "ammo range {k} on {state}");
            }
            if state == 4004 {
                // The bolt, by name: `1/163`, TI 172, land.
                let p = &built.sim.combat.projectiles[0];
                let sim::combat::Obj::Unit(u) = p.shooter else {
                    panic!("a unit's round")
                };
                let u = &built.sim.units[u];
                assert_eq!((u.owner, u.index, u.type_index), (1, 163, 172));
                assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Land);
                // Theirs' slot 0 `launch.x, launch.y`.
                let b = &theirs[1].bytes;
                let word =
                    |k: usize| i32::from_le_bytes(b[3 + 4 * k..7 + 4 * k].try_into().unwrap());
                assert_eq!((word(1), word(2)), (3923, 34374), "theirs' launch");
            }
        }
    }

    /// **Row 33's musket ball leaves from the original's socket** (item
    /// 4591, `docs/RECGAME.md` §13): run1801, the ammo take of run1789's
    /// file, `RNG_MASK=0x8u`. State 3386's ammo range 4, record 4, parted on
    /// `launch.x` (ours 6906, theirs 6907) and the aim it sets: who=2's
    /// Musketeers `2/25` (TI 99, land, piece 49) loosing `CHAR_ATTACK3` at
    /// frame 4. Every ammo range on 3385 to 3400, byte for byte.
    #[test]
    fn row_33_s_musket_ball_leaves_from_the_original_s_socket_on_run1801_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 1) else {
            eprintln!("skipping: row 33's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1801/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1801's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 33's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3385i64..=3400 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_ammo().expect("ours' ammo line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "ammo range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
                assert_eq!(a.bytes.len(), b.bytes.len(), "ammo range {k} on {state}");
            }
            if state == 3386 {
                // Theirs' range 4 `launch.x, launch.y`.
                let b = &theirs[4].bytes;
                let word =
                    |k: usize| i32::from_le_bytes(b[3 + 4 * k..7 + 4 * k].try_into().unwrap());
                assert_eq!((word(1), word(2)), (6907, 32948), "theirs' launch");
                // The ball, by name: `2/25`, TI 99, land.
                let p = built
                    .sim
                    .combat
                    .projectiles
                    .iter()
                    .find(|p| (p.launch.x, p.launch.y) == (6907, 32948))
                    .expect("ours' ball");
                let sim::combat::Obj::Unit(u) = p.shooter else {
                    panic!("a unit's round")
                };
                let u = &built.sim.units[u];
                assert_eq!((u.owner, u.index, u.type_index), (2, 25, 99));
                assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Land);
            }
        }
    }

    /// **Row 113's city walks its caravan links in the order they were
    /// made** (item 4592, `docs/RECGAME.md` §13.4, `docs/CHECKSUM.md` §12):
    /// run1802, the cities take of run1793's file, `RNG_MASK=0x100u`. On
    /// 3995 who=1's Caravan `1/3` links who=1's city 0 to who=2's city 1,
    /// and city 0's `vans` already holds who=2's `2/3`: theirs appends, so
    /// range 11, record 0, `vans[k]` byte 4 (`who`) reads 2, where a walk by
    /// owner wrote 1. Every cities range on 3994 to 3996, byte for byte.
    #[test]
    fn row_113_s_city_walks_its_caravan_links_in_the_order_they_were_made_on_run1802_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SIXTH, 5) else {
            eprintln!("skipping: row 113's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1802/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1802's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 113's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3994i64..=3996 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_cities();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 8).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "cities ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "cities range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
                assert_eq!(a.bytes.len(), b.bytes.len(), "cities range {k} on {state}");
            }
            if state == 3995 {
                // Theirs' city 0 of who=1: `(cara, who)` at ranges 9 to 12.
                let link = |k: usize| {
                    let b = &theirs[k].bytes;
                    (
                        i32::from_le_bytes(b[0..4].try_into().unwrap()),
                        i32::from_le_bytes(b[4..8].try_into().unwrap()),
                    )
                };
                assert_eq!(
                    [link(9), link(10), link(11), link(12)],
                    [(0, 1), (1, 1), (3, 2), (3, 1)],
                    "theirs' who=1 city 0"
                );
                // The two caravans, by name: slot 3 of each, TI 59, land;
                // who=2's `2/131` linked before who=1's `1/34`.
                let at = |who: usize, o: i16| {
                    let v = &built.sim.economy.caravans[who].slots[3];
                    let u = &built.sim.units[v.unit.expect("slot 3's caravan")];
                    assert_eq!((u.owner as usize, u.index, u.type_index), (who, o, 59));
                    assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Land);
                    v.linked_at
                };
                assert!(at(2, 131) < at(1, 34), "who=2's link made first");
            }
        }
    }

    /// **Row 105's CEO carries the CEO bit from its `set_type`** (item
    /// 4502, `docs/RECGAME.md` §11.1): run1752, the ranges take of
    /// run1748's file, holds every units range on 2982 and 2983. On 2983
    /// who=1's `1/17` turns from `TypeIndex` 0x163 to 0x165, and
    /// `Unit::set_type@00612fa0:208`–`219` raises `unit_masks2 & 0x10000`
    /// on a type that `is(0x165, 1)`: range 655, record 17,
    /// `collide_frame..play` byte 38 reads 1 on theirs, where this crate
    /// wrote no such bit. Every units range on both states, ours against
    /// theirs, byte for byte: red on the tree before the fix, at range 655.
    #[test]
    fn row_105_s_ceo_carries_the_ceo_bit_from_its_set_type_on_run1752_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&THIRD, 5) else {
            eprintln!("skipping: row 105's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1752/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1752's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 105's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [2982, 2983] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // `1/17`'s type and theirs' `unit_masks2` (`+0x6c`, byte 36 of
            // `collide_frame..play`), by name.
            let u = built
                .sim
                .units
                .iter()
                .find(|x| x.alive() && x.owner == 1 && x.index == 17)
                .expect("1/17");
            let (ty, want) = if state == 2982 {
                (0x163, 0)
            } else {
                (0x165, 0x10000)
            };
            assert_eq!(u.type_index, ty, "1/17's TypeIndex on {state}");
            assert_eq!(
                &theirs[655].bytes[36..40],
                &(want as u32).to_le_bytes(),
                "theirs' 1/17 unit_masks2 on {state}"
            );
        }
    }

    /// **Row 105's Freighter chains its riders in the order they boarded**
    /// (item 4511, `docs/RECGAME.md` §11.1): run1752 holds every units
    /// range on 3358 and 3359. On 3359 who=1's Transport Freighter `1/135`
    /// (TI 322) is born and three German Infantry (TI 103) go aboard,
    /// `1/127`, `1/128`, `1/129`. `Object::insert_inside@00647e90` appends
    /// at the bottom, so theirs prints `inside_down` 127 on the host, 128 on
    /// `1/127` and 129 on `1/128` (range 3707, `myhits..launch_frames` byte
    /// 8), and `inside_up` 127 and 128 on the last two (`collide_frame..play`
    /// byte 58). This crate wrote the last rider by index on the host, −1
    /// on every rider and the host above each. Every units range on both
    /// states, ours against theirs, byte for byte: red on the tree before
    /// the fix, at range 3707.
    #[test]
    fn row_105_s_freighter_chains_its_riders_in_the_order_they_boarded_on_run1752_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&THIRD, 5) else {
            eprintln!("skipping: row 105's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1752/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1752's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 105's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [3358, 3359] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
        // On 3359, by name: the host, its riders in order, and theirs'
        // `inside_down` on `1/127`.
        let find = |o: i16| {
            (0..built.sim.units.len())
                .find(|&x| {
                    let u = &built.sim.units[x];
                    u.alive() && u.owner == 1 && u.index == o
                })
                .expect("the unit")
        };
        let boat = find(135);
        assert_eq!(
            built.sim.units[boat].type_index, 322,
            "1/135 is the Freighter"
        );
        let chain: Vec<i16> = built
            .sim
            .cargo_chain(boat)
            .iter()
            .map(|&x| built.sim.units[x].index)
            .collect();
        assert_eq!(chain, [127, 128, 129], "1/135's riders, head first");
        let theirs = record
            .ranges(&record.first_of(3358).expect("set").clone())
            .expect("ranges");
        let units: Vec<_> = theirs.iter().filter(|r| r.line == 0).collect();
        let ours = built.sim.checksum_units();
        assert_eq!(
            (ours.ranges[3707].record, ours.ranges[3707].field),
            (127, "myhits..launch_frames")
        );
        assert_eq!(
            &units[3707].bytes[8..10],
            &128i16.to_le_bytes(),
            "theirs' 1/127 inside_down"
        );
    }

    /// **Row 130's computer bomber searches round itself** (item 4508,
    /// `docs/RECGAME.md` §11): who=1's Strategic Bomber `1/158`, on its
    /// patrol to (6240, 7008) and some 10,100 units from it, runs its
    /// sixteen-frame search on 3410. `find_new_bomber_target`'s head
    /// overwrites the point with the plane's own position for a unit with
    /// `unit_masks & 0x40000`, so no building is in reach and the patrol
    /// stands; ours searched round the point and put a strafe in front of
    /// it (units range 4078, `orders.count` ours 2, theirs 1). Every
    /// units range on 3410 and 3411 against run1754's record.
    #[test]
    fn row_130_s_computer_bomber_searches_round_itself_on_run1754_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 6) else {
            eprintln!("skipping: row 130's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1754/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1754's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 130's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [3410, 3411] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
        }
        // On 3411, by name: the bomber, its one order, and theirs' count.
        let b = (0..built.sim.units.len())
            .find(|&x| {
                let u = &built.sim.units[x];
                u.alive() && u.owner == 1 && u.index == 158
            })
            .expect("1/158");
        assert_eq!(
            built.sim.units[b].type_index, 305,
            "1/158 is the Strategic Bomber"
        );
        assert!(
            matches!(
                built.sim.units[b]
                    .orders
                    .iter()
                    .map(|o| o.index())
                    .collect::<Vec<_>>()[..],
                [sim::orders::index::AIR_PATROL]
            ),
            "1/158 keeps its patrol alone"
        );
        let ours = built.sim.checksum_units();
        assert_eq!(
            (ours.ranges[4078].record, ours.ranges[4078].field),
            (158, "orders.count")
        );
        let theirs = record
            .ranges(&record.first_of(3410).expect("set").clone())
            .expect("ranges");
        let units: Vec<_> = theirs.iter().filter(|r| r.line == 0).collect();
        assert_eq!(
            &units[4078].bytes[..],
            &1i32.to_le_bytes(),
            "theirs' 1/158 orders.count"
        );
    }

    /// **Row 130's leaders line carries the Kremlin's spy-due bit** (item
    /// 4520, `docs/RECGAME.md` §11): who=1's Kremlin finishes on 4573 with no
    /// tagged spy alive, and `leader_flags & 0x10000000` stands until the
    /// wonder trains its spy on 4583. This crate kept the bit and its
    /// checksum never printed it (leaders range 128, record 1, `flags` byte
    /// 3, ours `0x0e`, theirs `0x1e`). Every leaders range on 4572, 4573,
    /// 4582 and 4583 against run1754's record.
    #[test]
    fn row_130_s_kremlin_spy_due_bit_is_in_the_leaders_flags_on_run1754_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 6) else {
            eprintln!("skipping: row 130's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1754/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1754's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 130's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for (state, due) in [(4572, false), (4573, true), (4582, true), (4583, false)] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Record 1's `flags`, by name: byte 3 holds `0x10000000`.
            assert_eq!(
                (ours.ranges[128].record, ours.ranges[128].field),
                (1, "flags")
            );
            assert_eq!(
                theirs[128].bytes[3] & 0x10 != 0,
                due,
                "theirs' who=1 spy-due bit on {state}"
            );
            assert_eq!(built.sim.tech[1].kremlin_spy_due, due, "ours' on {state}");
        }
    }

    /// **Row 105's rider bound for the sea is a gatherer in
    /// `reg_gatherers[1]`** (item 4499, `docs/RECGAME.md` §11.1): run1752,
    /// the ranges take of run1748's file, holds every leaders range on
    /// 1975 and 1976. On 1976, who=1's first census sweep, a citizen riding
    /// a sea transport whose move ends in sea region 65 is counted where
    /// `plan_strategy@006b9620`'s `incw 0x10de(%ebx,%esi,2)` (`6baa2f`)
    /// lands with no upper bound: `0x10de + 65 * 2 = 0x1160`,
    /// `reg_gatherers[1]`, byte 4440 of the record's `who..ally_mask`.
    /// Every leaders range on both states, ours against theirs, byte for
    /// byte: red on the tree before the fix, at range 129.
    #[test]
    fn row_105_s_rider_to_sea_region_65_lands_in_reg_gatherers_on_run1752_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&THIRD, 5) else {
            eprintln!("skipping: row 105's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1752/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1752's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 105's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [1975, 1976] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Record 1's `reg_gatherers[1]` (`+0x1160`, byte 4440 of
            // `who..ally_mask`), by name.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 1 && r.field == "who..ally_mask")
                .expect("record 1's long range");
            let want: i16 = if state == 1975 { 0 } else { 1 };
            assert_eq!(
                &theirs[k].bytes[4440..4442],
                &want.to_le_bytes(),
                "theirs' record 1 reg_gatherers[1] on {state}"
            );
        }
    }

    /// **Row 55's Merchant Fleet is born through `Unit::update_hits`**
    /// (item 4518, `docs/RECGAME.md` §12): run1769 holds every units range
    /// to 6000. On 4275 who=1's Armed Caravan `1/64` casts its transport and
    /// the Merchant Fleet `1/142` (TI 318) is born; who=1 is the Dutch (tribe
    /// 22), so `Unit::init@00612100:580`'s `update_hits` adds the merchant
    /// kinds' `ages × DUTCH_HP_BONUS`: `myhits` 192, where the raw type's 172
    /// parted the line.
    #[test]
    fn row_55_s_dutch_merchant_fleet_is_born_with_its_update_hits_on_run1769_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FOURTH, 2) else {
            eprintln!("skipping: row 55's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1769/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1769's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 55's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [4274, 4275] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "units' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // The fleet by name: who=1's record 142, its `type` and `myhits`.
            let at = ours
                .ranges
                .iter()
                .enumerate()
                .filter(|(_, r)| r.record == 142 && r.field == "who..y_internal")
                .find(|(k, _)| theirs[*k].bytes[0] == 1)
                .map(|(k, _)| k);
            if state == 4274 {
                assert_eq!(at, None, "1/142 is not yet born on 4274");
                continue;
            }
            let k = at.expect("1/142 on 4275");
            assert_eq!(ours.ranges[k + 1].field, "type");
            assert_eq!(
                &theirs[k + 1].bytes[..],
                &318i32.to_le_bytes(),
                "1/142's TypeIndex"
            );
            assert_eq!(ours.ranges[k + 3].field, "myhits..launch_frames");
            assert_eq!(
                &theirs[k + 3].bytes[..4],
                &192i32.to_le_bytes(),
                "theirs' myhits"
            );
            let fleet = built
                .sim
                .units
                .iter()
                .position(|u| u.alive() && u.owner == 1 && u.index == 142)
                .expect("1/142");
            let ty = built.sim.units[fleet].ty.expect("its type");
            assert_eq!(built.unit_type_names[ty], "Merchant Fleet");
            assert_eq!(built.sim.tables.unit_types[ty].hits, 172, "the raw type");
        }
    }

    /// **Row 95's CEO dirties its economy as it boards** (item 4519,
    /// `docs/RECGAME.md` §12.4): on run1770's ranges, every leaders range
    /// on 5265 and 5266 byte for byte. On 5266 who=1's `leader_flags`
    /// (range 128, record 1) gains `0x2000000`: the CEO `1/19` (TI 357)
    /// is inside its newborn Transport Freighter, and `Unit::go_inside
    /// @0061a2e0`'s CEO arm left its city.
    #[test]
    fn row_95_s_ceo_dirties_its_economy_as_it_boards_its_freighter_on_run1770_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FOURTH, 4) else {
            eprintln!("skipping: row 95's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1770/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1770's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 95's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [5265, 5266] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Who=1's flags: the dirty bit is byte 3's `0x02`.
            assert_eq!(ours.ranges[128].field, "flags");
            assert_eq!(ours.ranges[128].record, 1);
            let dirty = theirs[128].bytes[3] & 0x02 != 0;
            assert_eq!(dirty, state == 5266, "who=1's 0x2000000 on {state}");
            let ceo = built
                .sim
                .units
                .iter()
                .find(|u| u.alive() && u.owner == 1 && u.index == 19)
                .expect("1/19");
            assert_eq!(ceo.type_index, 357, "1/19 is the CEO");
            assert_eq!(
                ceo.inside_unit.is_some(),
                state == 5266,
                "1/19 aboard on {state}"
            );
        }
    }

    /// **Row 63's army skips an ally its leader does not call strong**
    /// (item 4553, `docs/ARMY.md` §12): on run1782, frame 1788's draws site
    /// by site against the trace, and every units and guys range on 1788
    /// and 1789 byte for byte. `Army::find_target@006f69b0` scores a mutual
    /// ally's cities only when `weak[L] == 0` and `strong[L] != 0`; who=1's
    /// `strong[2]` is 0 there, so theirs spends three `find_target` draws
    /// (who=0's city, who=1's two) where the stand-in drew six, and the
    /// idle rolls after them gave who=1's Fusiliers `1/35` and `1/36` (TI
    /// 136) anims 0 and 3 on 1789 against theirs' `IDLE1`.
    #[test]
    fn row_63_s_army_skips_an_ally_it_does_not_call_strong_on_run1782() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 3) else {
            eprintln!("skipping: row 63's recording is missing");
            return;
        };
        let dir = home.join("ron-golden/run1782/map-18");
        let (Some(ranges), Some(log)) = (
            crate::testenv::experiment(&dir, "rontrace.ranges"),
            crate::testenv::experiment(&dir, "rontrace.log"),
        ) else {
            eprintln!("skipping: run1782's ranges or trace is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 63's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let trace = crate::trace::Trace::read(&log)
            .expect("the trace reads")
            .expect("the trace parses");
        while built.sim.frame < 1788 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        // Frame 1788's draws, named, both sides.
        let word = built.sim.rng.seed;
        assert_eq!(
            trace.frame_draws(1788).first().map(|d| d.seed),
            Some(word),
            "the word entering 1788"
        );
        assert!(built.sim.is_ally(1, 2), "who=2 is who=1's ally");
        assert_eq!(built.sim.ai.ai[1].strong[2], 0, "who=1's strong[2]");
        stream.apply(1788, &mut built);
        built.sim.trace.trace_phases = true;
        built.sim.command().tick();
        built.sim.trace.trace_phases = false;
        let ours =
            crate::diff::report::mark_sites(&built.sim.trace.phase_marks, built.sim.rng.seed)
                .expect("ours' sites");
        let theirs = trace.labels(1788);
        let scores = |v: &[String]| {
            v.iter()
                .filter(|s| s.as_str() == sim::ai::army::SITE_FIND_TARGET_SCORE)
                .count()
        };
        assert_eq!(
            (scores(&ours), scores(&theirs)),
            (3, 3),
            "find_target's scores"
        );
        assert_eq!(ours, theirs, "1788's draws, site by site");
        for state in [1789, 1790] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            for (line, ours) in [
                (0, built.sim.checksum_units()),
                (6, built.sim.checksum_guys()),
            ] {
                let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "{}' ranges on {state}",
                    ours.name
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{} range {k} on {state}, record {} {}",
                        ours.name, a.record, a.field
                    );
                }
            }
        }
        // The Fusiliers' figure 0 plays IDLE1 from 1789 (`cur_anim` 1,
        // `end_time` 30).
        for o in [35, 36] {
            let u = built
                .sim
                .units
                .iter()
                .position(|u| u.alive() && u.owner == 1 && u.index == o)
                .expect("1/35, 1/36");
            assert_eq!(built.sim.units[u].type_index, 136, "1/{o} is a Fusilier");
            let g = built.sim.units[u].guys[0];
            assert_eq!((g.anim, g.end_time), (1, 30), "1/{o}'s figure 0 on 1790");
        }
    }

    /// **Row 63's Fusilier round leaves from the original's socket** (item
    /// 4558, `docs/RECGAME.md` §12.3): on run1782's ranges, every ammo range
    /// on 3682..=3692 byte for byte. who=1's Fusiliers `1/45` (TI 136, piece
    /// 1494) loose a `CHAR_ATTACK1` round at `0/1` on 3683; with no
    /// [`sim::data::launch`] row for the piece it left from its own square
    /// (8568, 12312, `sz` 468), where theirs leaves from (8633, 12404, 578).
    #[test]
    fn row_63_s_fusilier_round_leaves_from_the_original_s_socket_on_run1782() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 3) else {
            eprintln!("skipping: row 63's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1782/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1782's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 63's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3682..=3692 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let theirs: Vec<_> = record
                .ranges(&set)
                .expect("the set's ranges")
                .into_iter()
                .filter(|r| r.line == 3)
                .collect();
            let ours = built.sim.checksum_ammo().expect("ours' ammo line");
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "ammo range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            if state == 3683 {
                let u = built
                    .sim
                    .units
                    .iter()
                    .position(|u| u.alive() && u.owner == 1 && u.index == 45)
                    .expect("1/45");
                assert_eq!(built.sim.units[u].type_index, 136, "1/45 is a Fusilier");
                assert_eq!(built.sim.units[u].guys[0].gpiece, 1494, "1/45's piece");
                let p = built
                    .sim
                    .combat
                    .projectiles
                    .iter()
                    .find(|p| p.slot == 1)
                    .expect("the round in slot 1");
                assert_eq!((p.launch.x, p.launch.y, p.sz), (8633, 12404, 578));
            }
        }
    }

    /// **Row 63's Fort pick walks the fort records** (item 4563,
    /// `docs/AI.md` §29.5, `docs/RECGAME.md` §12.3): on run1782's ranges,
    /// every units, builds and groups range on 3984..=3987 byte for byte.
    /// On 3985 who=1's `produce_unit` sends one TI 58 (unit type 8) down the
    /// fort arm; its two Forts, 2032 and 2035, tie at three queued, and the
    /// original's walk over `forts[1]` reaches 2035's record first. Ours
    /// walked object order and queued at 2032: builds range 1659, record
    /// 2032, `queued` ours 4, theirs 3, on 3986.
    #[test]
    fn row_63_s_fort_pick_walks_the_fort_records_on_run1782() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 3) else {
            eprintln!("skipping: row 63's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1782/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1782's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 63's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 3984i64..=3987 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for li in [0usize, 1, 5] {
                let ours = lines[li].as_ref().expect("the line");
                let theirs: Vec<_> = all.iter().filter(|r| usize::from(r.line) == li).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {li}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {li} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // The two Forts by name, and their records: 2035's below 2032's.
            let fort = |o: i16| {
                let b = built.sim.building_by_o(1, o).expect("who=1's Fort");
                let bd = &built.sim.buildings[b];
                let ty = bd.ty.expect("a type");
                assert!(
                    sim::cities::build::is_fort(&built.sim.tables.build_types, ty),
                    "{o} is a fort"
                );
                (bd.fort_slot.expect("a fort record"), bd.queue.items.len())
            };
            let (s32, q32) = fort(2032);
            let (s35, q35) = fort(2035);
            assert!(
                s35 < s32,
                "2035's record ({s35}) stands below 2032's ({s32})"
            );
            let want = if state <= 3985 { (3, 3) } else { (3, 4) };
            assert_eq!((q32, q35), want, "2032 and 2035 queued on {state}");
            if state == 3986 {
                let builds = lines[1].as_ref().expect("builds");
                let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
                for (k, o, n) in [(1659, 2032, 3), (1753, 2035, 4)] {
                    assert_eq!(builds.ranges[k].record, o);
                    assert_eq!(builds.ranges[k].field, "gather_down..infiltrate2");
                    assert_eq!(theirs[k].bytes[0x82 - 0x70], n, "theirs' {o} `queued`");
                }
            }
        }
    }

    /// **Row 63's Colosseum is priced by its ally's wonder site** (item
    /// 4542, `docs/COSTS.md`, the team term): on run1782's ranges, every leaders
    /// range on 1581 and 1582 byte for byte. Row 63's `TEAM_STYLE 1` locks
    /// the teams, so `TypeData::get_cost@00664090`'s wonder count starts
    /// from `get_team_wonders − held + get_team_unbuilt_wonders`
    /// (`00665886`..`0066589f`): who=2's one unbuilt wonder ramps who=1's
    /// Colosseum (TI 530) to 345 Timber, `check_income`'s Timber quotient
    /// goes 15 → 17, and the make list's entry reads 53,400 on 1582, where
    /// the unlocked count gave 300 Timber and 66,750.
    #[test]
    fn row_63_s_colosseum_is_priced_by_its_ally_s_wonder_site_on_run1782_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 3) else {
            eprintln!("skipping: row 63's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1782/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1782's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 63's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        assert_eq!(built.sim.ai.lobby.team_style, 1, "row 63 locks its teams");
        let colosseum = built
            .sim
            .tables
            .build_types
            .iter()
            .position(|b| b.tree == Some(530))
            .expect("the Colosseum's record");
        for state in [1581, 1582] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Who=1's third make-list slot: range 171, `t` then `val`.
            assert_eq!(ours.ranges[171].field, "make_list[k]");
            assert_eq!(ours.ranges[171].record, 1);
            let word = |n: usize| {
                i32::from_le_bytes(theirs[171].bytes[4 * n..4 * n + 4].try_into().unwrap())
            };
            if state == 1582 {
                assert_eq!((word(0), word(1)), (530, 53_400), "theirs' Colosseum entry");
            } else {
                assert_ne!(word(0), 530, "no Colosseum entry before 1582");
            }
            // Who=2, a mutual ally, holds the one unbuilt wonder; who=1 none.
            assert!(built.sim.is_ally(1, 2));
            let unbuilt = |p: u8| {
                built
                    .sim
                    .buildings
                    .iter()
                    .filter(|b| {
                        b.alive
                            && !b.active
                            && b.owner == p
                            && b.ty.is_some_and(|t| built.sim.tables.build_types[t].wonder)
                    })
                    .count()
            };
            assert_eq!(
                (unbuilt(1), unbuilt(2)),
                (0, 1),
                "unbuilt wonders on {state}"
            );
        }
        // The team term is 1, so the count is 1 and the halved step adds 45
        // to each of the two goods' 300.
        let price = built.sim.building_price(1, colosseum);
        assert_eq!(price, [0, 345, 0, 0, 345, 0], "who=1's Colosseum on 1582");
    }

    /// **Row 3's computer blocks on its captured city's Library** (item
    /// 4548, `docs/AI.md` §3.1, `docs/RECGAME.md` §12.3): on run1796's
    /// ranges, every leaders and cities range on 4776 and 4777 byte for
    /// byte. Who=1 (`defensive`, script step 15) holds three cities on
    /// 4776, the third captured on 4756 and stamped 4756, the first never
    /// struck. `get_city_index@009e2ba0` finds `""` in the first live
    /// city's empty `id`, so the head's `was_city_attacked/raided(who, "",
    /// -1)` answer 0 (the walk over every city answered 1 and the script
    /// returned `SCRIPT_DONE`). Step 15's `research_tech_with_cost(Barter)`
    /// finds the Library 2016 in the captured city first, and
    /// `BuildData::can_make@0062db10` refuses an unassimilated building, so
    /// it returns 0 and the script blocks: theirs' `production_step` 0,
    /// `prod_script_run` 1 and `script_step` 15 on 4777.
    #[test]
    fn row_3_s_computer_blocks_on_its_captured_city_s_library_on_run1796_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 0) else {
            eprintln!("skipping: row 3's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1796/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1796's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 3's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [4776, 4777] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            for (line, ours) in [
                (7, built.sim.checksum_leaders()),
                (8, built.sim.checksum_cities()),
            ] {
                let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "line {line}'s ranges on {state}"
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "line {line} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // Who=1's `who..ally_mask`, range 129: `production_step`
            // (`+0x788`), `prod_script_run` (`+0x78c`), `script_step`
            // (`+0x790`), the range starting at `+0x8`.
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(theirs[129].bytes.len(), 0x6922, "who=1's whole range");
            let word = |off: usize| {
                i32::from_le_bytes(theirs[129].bytes[off - 8..off - 4].try_into().unwrap())
            };
            let want = if state == 4776 {
                (1, 1, 15)
            } else {
                (0, 1, 15)
            };
            assert_eq!(
                (word(0x788), word(0x78c), word(0x790)),
                want,
                "theirs' who=1 step machine on {state}"
            );
        }
        // The inputs both arms read, on the walked 4777.
        let sim = &built.sim;
        let cities: Vec<usize> = sim.cities_of(1);
        assert_eq!(cities.len(), 3, "who=1's three cities");
        assert_eq!(sim.cities.cities[cities[0]].attack_stamp, 0);
        assert_eq!(sim.cities.cities[cities[0]].raid_stamp, 0);
        let captured = cities[2];
        assert_eq!(sim.cities.cities[captured].attack_stamp, 4756);
        assert!(sim.city_unassimilated(captured), "the captured city");
        let library = sim.building_by_o(1, 2016).expect("who=1's 2016");
        assert_eq!(sim.buildings[library].city, Some(captured));
        assert!(sim.building_unassimilated(library), "2016 makes nothing");
        assert_eq!(sim.ai.ai[1].script.as_deref(), Some("defensive"));
    }

    /// **Row 3's foundation disband refreshes no neighbour** (item 4572,
    /// `docs/RECGAME.md` §12.3): on run1796's ranges, every world range on
    /// 4989 and 4990 byte for byte. On 4989 who=2's Barracks 2014 (TI 427),
    /// a foundation (`SubObject::flags` 1, never started), closes; who=1's
    /// 2016 (TI 435, active) stands in its band's cell (8, 40), offset (2,
    /// 0) at d = −3 from the Barracks' (9, 43). The close's reason is 0
    /// (`disband_steps`' `close(0, -1, 0)`, or the scripts'
    /// `destroy_building`), and `Wall::close@0063f6e0:156` refreshes no
    /// neighbour on it: theirs' 2016 band (tiles x 29..=35, y 158..=164,
    /// 27 tiles) carries no `BEHIND` bit on 4990, where ours set it on
    /// every one.
    #[test]
    fn row_3_s_foundation_disband_refreshes_no_neighbour_on_run1796_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIFTH, 0) else {
            eprintln!("skipping: row 3's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1796/map-7"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1796's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 3's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [4989, 4990] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "world's ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "world range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Range 3624, the tile masks, 240 tiles a row: 2016's band.
            assert_eq!(ours.ranges[3624].field, "mask");
            let mask = |x: usize, y: usize| {
                let i = 2 * (y * 240 + x);
                u16::from_le_bytes([theirs[3624].bytes[i], theirs[3624].bytes[i + 1]])
            };
            let mut band = 0;
            for k in 1..=3 {
                for x in 32 - k..32 - k + 5 {
                    assert_eq!(mask(x, 161 - k) & 4, 0, "({x}, {}) on {state}", 161 - k);
                    band += 1;
                }
                for y in 161 - k + 1..161 - k + 5 {
                    assert_eq!(mask(32 - k, y) & 4, 0, "({}, {y}) on {state}", 32 - k);
                    band += 1;
                }
            }
            assert_eq!(band, 27, "2016's band, three rings of a 5x5");
            let sim = &built.sim;
            let library = sim.building_by_o(1, 2016).expect("who=1's 2016");
            assert!(sim.buildings[library].active, "2016 is active on {state}");
            let barracks = sim.building_by_o(2, 2014);
            if state == 4989 {
                let b = barracks.expect("who=2's 2014 on 4989");
                assert!(!sim.buildings[b].started, "2014 is a foundation");
            } else {
                assert!(barracks.is_none(), "2014 closed on 4989");
            }
        }
    }

    /// **Row 95's MLRS bears from its pivot node** (item 4536,
    /// `docs/RECGAME.md` §12.5): on run1770's ranges, every units and guys
    /// range on 5908 and 5909 byte for byte. On 5908 who=1's MLRS `1/99`
    /// (TI 273, figure piece 223) takes its attack on who=0's 2000, and
    /// `Guy::set_all_pivots@005d8bc0` bears from the unit's point plus
    /// node 4's vector: theirs' `turret_angles[0]` and `des_turret_angles
    /// [0]` read 680 << 16 on 5909, where the launcher's own square gave
    /// 687 << 16.
    #[test]
    fn row_95_s_mlrs_bears_from_its_pivot_node_on_run1770_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FOURTH, 4) else {
            eprintln!("skipping: row 95's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1770/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1770's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 95's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [5908, 5909] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            for (line, ours) in [
                (0, built.sim.checksum_units()),
                (6, built.sim.checksum_guys()),
            ] {
                let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "{}' ranges on {state}",
                    ours.name
                );
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{} range {k} on {state}, record {} {}",
                        ours.name, a.record, a.field
                    );
                }
                // Who=1's record 99, its figure: `type` at byte 0,
                // `turret_angles[0]` at byte 24 (`+0x20`), `des_turret_
                // angles[0]` at byte 40 (`+0x30`).
                let k = ours
                    .ranges
                    .iter()
                    .position(|r| r.record == 99 && r.field == "guy")
                    .expect("record 99's figure");
                assert_eq!(&theirs[k].bytes[..4], &273i32.to_le_bytes(), "TI");
                let turret = if state == 5909 { 680i32 << 16 } else { 0 };
                assert_eq!(&theirs[k].bytes[24..28], &turret.to_le_bytes(), "turret");
                assert_eq!(&theirs[k].bytes[40..44], &turret.to_le_bytes(), "des");
            }
            let mlrs = built
                .sim
                .units
                .iter()
                .find(|u| u.alive() && u.owner == 1 && u.index == 99)
                .expect("1/99");
            assert_eq!(mlrs.type_index, 273, "1/99 is the MLRS");
            assert_eq!(mlrs.guys[0].gpiece, 223, "its figure's piece");
        }
    }

    /// **Row 55's army keeps a member whose number a newborn took** (item
    /// 4531, `docs/RECGAME.md` §12.2): run1769 holds every groups range to
    /// 6000. On 5576 who=1's Elite Javelineers `1/44` (TI 84) leave their
    /// building and `push_group`'s `get_open_slot` walks `get_num` over
    /// who=1's slots. Group 83, army 5's, holds 43 members, one of them the
    /// short 44 a dead member left. `Group::get_num@00714700`'s large arm
    /// keeps a member whose object is active, and object 44 is the newborn,
    /// so theirs reads `num` 43, where this crate's list held the dead
    /// slot and dropped it (42). Every groups range on both states, ours
    /// against theirs, byte for byte.
    #[test]
    fn row_55_s_army_keeps_the_member_whose_number_a_newborn_took_on_run1769_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FOURTH, 2) else {
            eprintln!("skipping: row 55's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1769/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1769's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 55's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [5575, 5576] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_groups();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 5).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "groups' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "groups range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Record 83's `num` (`+0xc`, byte 8 of `id..march`), and the
            // short 44 at list index 31, by name.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 83 && r.field == "id..march")
                .expect("record 83");
            assert_eq!(&theirs[k].bytes[8..12], &43i32.to_le_bytes(), "num");
            assert_eq!(ours.ranges[k + 1].field, "list");
            assert_eq!(
                &theirs[k + 1].bytes[62..64],
                &44i16.to_le_bytes(),
                "list[31]"
            );
            // Ours' member 31: dead on 5575, the newborn on 5576.
            let army = built.sim.ai.armies[1]
                .list
                .iter()
                .find(|a| a.valid && a.group.pool == Some(19))
                .expect("army 5");
            let u = &built.sim.units[army.units[31]];
            assert_eq!((u.owner, u.index), (1, 44));
            if state == 5575 {
                assert!(!u.alive(), "1/44 is dead on 5575");
                continue;
            }
            assert!(u.alive(), "the newborn on 5576");
            assert_eq!(
                built.unit_type_names[u.ty.expect("its type")],
                "Elite Javelineers"
            );
        }
    }

    /// **Row 105's pruned oil list keeps its capacity** (item 4512,
    /// `docs/RECGAME.md` §11.1): run1752 holds every leaders range on 3582
    /// and 3583. On 3583 who=1's `oil_patches` goes from twelve patches to
    /// ten, both sides (arm 4.2 of `Leader::produce_building@006e1400`
    /// prunes two land patches the leader no longer owns, by
    /// `SimpleArray<int>::remove@00462e70`), and theirs' `size` stays 20:
    /// a removal only shortens the length. Every leaders range on both
    /// states, ours against theirs, byte for byte: red on the tree before
    /// the fix, at range 191 (record 1 `oil_patches` `size`, ours 10).
    #[test]
    fn row_105_s_pruned_oil_list_keeps_its_capacity_on_run1752_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&THIRD, 5) else {
            eprintln!("skipping: row 105's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1752/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1752's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 105's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [3582, 3583] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "leaders' ranges on {state}"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "leaders range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Record 1's `oil_patches`: the length, then the size, by name.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 1 && r.field == "oil_patches")
                .expect("record 1's oil_patches");
            let (n, size): (i32, i32) = if state == 3582 { (12, 20) } else { (10, 20) };
            assert_eq!(
                theirs[k].bytes,
                n.to_le_bytes(),
                "theirs' length on {state}"
            );
            assert_eq!(
                theirs[k + 1].bytes,
                size.to_le_bytes(),
                "theirs' size on {state}"
            );
            assert_eq!(built.sim.ai.ai[1].oil_patches.len(), n as usize);
        }
    }

    /// **Row 105's pushed unit stays listed by the slot it left**
    /// (item 4512, `docs/RECGAME.md` §11.1): run1752 holds every groups
    /// range on 4354 and 4355. On 4355 `think_scout` pushes who=1's `1/94`
    /// (type 200) onto slot 22. `Groups::push_group@0070f9e0`'s second
    /// walk kills it only from the group its `+0x80` names, slot 9, so slot
    /// 20 (record 84), which still lists it, keeps it: `num` 50. Every
    /// groups range on both states, ours against theirs, byte for byte:
    /// red on the tree before the fix, at range 204 (`num` ours 49).
    #[test]
    fn row_105_s_pushed_unit_stays_listed_by_the_slot_it_left_on_run1752_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&THIRD, 5) else {
            eprintln!("skipping: row 105's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1752/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1752's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 105's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [4354, 4355] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_groups();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 5).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "groups' ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "groups range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // Record 84's `num` (byte 8 of `id..march`) and its list, by
            // name: `1/94` is the 37th member on both states.
            assert_eq!(
                theirs[204].bytes[8..12],
                50i32.to_le_bytes(),
                "theirs' num on {state}"
            );
            assert_eq!(
                theirs[205].bytes[72..74],
                94i16.to_le_bytes(),
                "theirs' 1/94 on {state}"
            );
            let u = built
                .sim
                .units
                .iter()
                .find(|u| u.owner == 1 && u.index == 94)
                .expect("1/94");
            let want = if state == 4354 { 9 } else { 22 };
            assert_eq!(u.group_ptr, Some(want), "1/94's +0x80 on {state}");
        }
    }

    /// **Row 120's barge is born with `form` 0** (item 4435, `docs/RECGAME.md`
    /// §10.3): run1716, the ranges take of run1706's file, holds the units
    /// line's every range on state 2694, where the computer's transport
    /// barge `1/15` (type 320) is born holding a move. Range 521, its
    /// `collide_frame..play`, reads `form` (`+0xaa`, byte 98) 0 on theirs,
    /// `Unit::init@00612100:81`–`86`'s birth value for every type outside
    /// the four citizen ids; this crate's `transport_boat` had left
    /// `Unit::new`'s −1. Every units range on 2694, ours against theirs,
    /// byte for byte: red on the tree before the fix, at range 521.
    #[test]
    fn row_120_s_barge_is_born_with_form_zero_on_run1716_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 6) else {
            eprintln!("skipping: row 120's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1716/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1716's ranges record is missing");
            return;
        };
        const STATE: i64 = 2694;
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 120's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < STATE {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record
            .first_of(STATE - 1)
            .expect("state 2694's set")
            .clone();
        let theirs = record.ranges(&set).expect("the set's ranges");
        let theirs: Vec<_> = theirs.iter().filter(|r| r.line == 0).collect();
        let ours = built.sim.checksum_units();
        assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on 2694");
        for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
            assert_eq!(
                a.bytes, b.bytes,
                "units range {k} on 2694, record {} {}",
                a.record, a.field
            );
        }
        // The barge's own range, by name: `form` at byte 98 of range 521.
        assert_eq!(theirs[521].bytes.len(), 111);
        assert_eq!(theirs[521].bytes[0xaa - 0x48], 0, "theirs' form");
    }

    /// **Row 120's scout lands with its figure's `last` on its point**
    /// (item 4439, `docs/RECGAME.md` §10.3): on 3250 the barge `1/15`
    /// unloads the scout `1/0` at (19080, 39768). `Unit::come_out@00617c10`
    /// seats it through `set_new_location(this, x, y, 1, 1)`
    /// (`:519`), whose `param_3` reaches `Guy::set_new_location(guy 0, x,
    /// y, 1)` and copies the point and `z` into `last_x`/`last_y`/`last_z`
    /// (`005d86f0:66`–`70`), and then turns it to the host's angle with
    /// `Unit::set_angle(…, 1)` (`:629`), whose `Guy::set_angle(guy 0, a,
    /// 1)` writes `last_angle` (`005d9010:13`–`16`). Every units and guys
    /// range on 3250, ours against theirs, byte for byte: red on the tree
    /// before the fix, at guys range 51, the scout's figure, `last_*` ours
    /// (30849, 41470, −37, −1553072128), theirs (19080, 39768, −30,
    /// −664928256).
    #[test]
    fn row_120_s_scout_lands_with_its_figure_s_last_on_its_point_on_run1716_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 6) else {
            eprintln!("skipping: row 120's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1716/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1716's ranges record is missing");
            return;
        };
        const STATE: i64 = 3250;
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 120's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < STATE {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record
            .first_of(STATE - 1)
            .expect("state 3250's set")
            .clone();
        let all = record.ranges(&set).expect("the set's ranges");
        for (line, ours) in [
            (0u8, built.sim.checksum_units()),
            (6u8, built.sim.checksum_guys()),
        ] {
            let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "line {line}'s ranges on 3250"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "line {line} range {k} on 3250, record {} {}",
                    a.record, a.field
                );
            }
        }
    }

    /// **Row 90's barge turns to its caster's angle with the snap**
    /// (item 4470, `docs/RECGAME.md` §11): run1738, the ranges take of
    /// run1734's file. On 4021 the computer's transport barge (type 320,
    /// record 14) is born from a land unit by `SpellType::cast_transport`,
    /// which turns it with `Unit::set_angle(boat, caster +0x50, _, 1)`
    /// (`00670db0`, the listing's `671027`–`67104f`); the snap reaches
    /// `Guy::set_angle@005d9010(guy 0, a, 1)`, which writes `angle` and
    /// `last_angle` (`+0x18`, `+0x1c`) both. This crate's view wrote the
    /// movement's facing and left guy 0's `last` angle at
    /// [`sim::movement::Angle::INITIAL`]. Every units and guys range on
    /// 4021, ours against theirs, byte for byte: red on the tree before the
    /// fix at units range 498 and guys range 150, record 14's figure,
    /// `last_angle` ours 1431655765, theirs −609026048.
    #[test]
    fn row_90_s_barge_turns_with_the_snap_on_run1738_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 4) else {
            eprintln!("skipping: row 90's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1738/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1738's ranges record is missing");
            return;
        };
        const STATE: i64 = 4021;
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 90's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < STATE {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record
            .first_of(STATE - 1)
            .expect("state 4021's set")
            .clone();
        let all = record.ranges(&set).expect("the set's ranges");
        for (line, ours) in [
            (0u8, built.sim.checksum_units()),
            (6u8, built.sim.checksum_guys()),
        ] {
            let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
            assert_eq!(
                ours.ranges.len(),
                theirs.len(),
                "line {line}'s ranges on 4021"
            );
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "line {line} range {k} on 4021, record {} {}",
                    a.record, a.field
                );
            }
        }
        // The barge's figure, by name: type 320, `last_angle` (`+0x1c`,
        // byte 20 of `GuyData::walk_data`'s range) `0xdbb30000`, its
        // `angle` (byte 16).
        let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
        assert_eq!(&theirs[498].bytes[0..4], &320i32.to_le_bytes());
        assert_eq!(&theirs[498].bytes[16..20], &theirs[498].bytes[20..24]);
        assert_eq!(&theirs[498].bytes[20..24], &(-609_026_048i32).to_le_bytes());
    }

    /// **Row 10's SAM finishes with `job_counter` `0x40000000`** (item 4483,
    /// `docs/RECGAME.md` §11): run1739, the ranges take of run1730's file.
    /// On 537 the computer's SAM `1/2012` (`TypeIndex` `0x20d`, builds
    /// range 746 is its `WallData` 30) finishes, and `Wall::activate@0063e4b0`
    /// zeroes both counters, then asks the type `is(0x20b, 0)` (`63e54d`–
    /// `63e57f`, AIRDEFENSE's line) and sets `job_counter` to `0x40000000`,
    /// which no later frame of the take changes. Every builds range on 536
    /// and 537, ours against theirs, byte for byte: red on the tree before
    /// the fix at range 746, `job_counter` ours 0, theirs 1073741824.
    #[test]
    fn row_10_s_sam_finishes_with_the_air_defense_counter_on_run1739_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 0) else {
            eprintln!("skipping: row 10's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1739/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1739's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 10's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [536i64, 537] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = crate::checksum::state::ranges(&built.sim, &look, &tribes)[1]
                .clone()
                .expect("the builds line");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 1).collect();
            assert_eq!(ours.ranges.len(), theirs.len(), "builds ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "builds range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            // The SAM by name: its type local (range 741) and its
            // `job_counter`, the first word of `WallData`'s 30 (range 746).
            assert_eq!(&theirs[741].bytes[..], &0x20di32.to_le_bytes());
            let want: i32 = if state == 537 { 0x4000_0000 } else { 27_900 };
            assert_eq!(&theirs[746].bytes[0..4], &want.to_le_bytes(), "{state}");
        }
    }

    /// **Row 110's rider leaves an empty block where it boarded** (item
    /// 4485, `docs/COLLISION.md` §3.2): run1742, the ranges take of
    /// run1735's file. On 3809 who=1's Freighter `1/61` (TI 322) sinks at
    /// sea with the Citizen `1/11` (TI 50) aboard, and
    /// `Object::kill_contents@00645550` closes the rider. Its
    /// `Object::close@00647160` takes the off-map arm:
    /// `remove_from_inside`'s `add_to_world` paints its disc at its
    /// boarding point (543, 763), allocating world cell (33, 47)'s block
    /// (record 2853), and `remove_from_world` clears it. Theirs holds the
    /// block, empty. This crate allocated nothing: red on the tree before the
    /// fix at world range 6794 on 3809, record 2853 `block.present`,
    /// ours 0, theirs 1. Every world range on 3808, 3809 and 3810, byte for
    /// byte.
    #[test]
    fn row_110_s_rider_leaves_an_empty_block_where_it_boarded_on_run1742_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 5) else {
            eprintln!("skipping: row 110's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1742/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1742's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 110's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        const CITIZEN_TI: i32 = 50;
        const FREIGHTER_TI: i32 = 322;
        let find = |sim: &sim::Sim, o: i16| {
            sim.units
                .iter()
                .rposition(|u| u.owner == 1 && u.index == o)
                .unwrap_or_else(|| panic!("1/{o}"))
        };
        for state in [3808i64, 3809, 3810] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let sim = &built.sim;
            let (rider, boat) = (find(sim, 11), find(sim, 61));
            assert_eq!(sim.units[rider].type_index, CITIZEN_TI, "1/11's TypeIndex");
            assert_eq!(sim.units[boat].type_index, FREIGHTER_TI, "1/61's TypeIndex");
            let at = sim::movement::collide::ucell(sim.units[rider].movement.body.pos);
            assert_eq!((at.x, at.y), (543, 763), "1/11's boarding point on {state}");
            assert!(!sim.units[rider].on_map, "1/11 off the map on {state}");
            if state == 3808 {
                assert_eq!(sim.units[rider].inside_unit, Some(boat), "1/11 aboard 1/61");
                assert!(sim.units[rider].alive() && sim.units[boat].alive());
            } else {
                assert!(
                    !sim.units[rider].alive() && !sim.units[boat].alive(),
                    "both dead on {state}"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            // The cell by name: record 2853 is world cell (33, 47) of the
            // 60-wide map, which holds unit cell (543, 763). Theirs
            // allocates its block on 3809 and leaves its body empty.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 2853 && r.field == "block.present")
                .expect("cell 2853's presence");
            let present: u8 = if state == 3808 { 0 } else { 1 };
            assert_eq!(
                theirs[k].bytes,
                [present, 0, 0, 0],
                "theirs' block on {state}"
            );
            if state != 3808 {
                assert!(
                    theirs[k + 2].bytes.iter().all(|&b| b == 0),
                    "theirs' body empty on {state}"
                );
            }
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "world range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "world ranges on {state}");
        }
    }

    /// **Row 110's Citizen takes the civilian heal on a whole unit**
    /// (item 4539, `docs/COMBAT.md` §72.2): run1742, the ranges take of
    /// run1735's file. who=1's French Citizen `1/9` (TI 50), one point
    /// down, on 4491, where `9 + 4491` is both the supply heal's 20 and
    /// the civilian heal's 45. `Unit::process_healing@005e0670` reads
    /// `has_damage(1)` once at its head, so the civilian heal lands after
    /// the supply heal made it whole and writes `healing` 45. Red on the
    /// tree before the fix at units range 487 on 4492, record 9
    /// `myhits..launch_frames` byte 24, ours 20, theirs 45. Every units
    /// range on 4490..=4494, byte for byte.
    #[test]
    fn row_110_s_citizen_takes_the_civilian_heal_on_a_whole_unit_on_run1742_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 5) else {
            eprintln!("skipping: row 110's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1742/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1742's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 110's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4490i64..=4494 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            let ours = built.sim.checksum_units();
            assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "units range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
                assert_eq!(a.bytes.len(), b.bytes.len(), "units range {k} on {state}");
            }
            if state == 4492 {
                // The Citizen by name, and theirs' `healing` (`+0x38`).
                assert_eq!(ours.ranges[487].record, 9);
                assert_eq!(ours.ranges[487].field, "myhits..launch_frames");
                assert_eq!(theirs[487].bytes[24..26], 45i16.to_le_bytes(), "healing");
                let sim = &built.sim;
                let c = sim
                    .units
                    .iter()
                    .position(|u| u.alive() && u.owner == 1 && u.index == 9)
                    .expect("1/9");
                let u = &sim.units[c];
                assert_eq!(u.type_index, 50);
                assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Land);
                assert_eq!(u.healing, 45);
                assert_eq!(u.health, u.max_health, "made whole on 4491");
            }
        }
    }

    /// **Row 110's guided rounds re-plan to the Citizen's figure height**
    /// (item 4537, `docs/CHECKSUM.md` §18.1): run1742, the ranges take of
    /// run1735's file. who=2's `2/35` (TI 330, sea) has two guided rounds
    /// in slots 2 and 3 on who=1's fleeing Citizen `1/2` (TI 50), and on
    /// 4104 `Ammo::inc_time@0067d380`'s spline arm re-plans both to the
    /// Citizen's point. Their `ez` is `guys[0] +0x14`, the ground under the
    /// figure (36), where the tile's object height reads 34. Red on the
    /// tree before the fix at ammo range 1 on 4104, record 2
    /// `rolling..start_roll_angle` byte 27 (`ez`), ours 0x22, theirs 0x24.
    /// Every ammo range on 4100..=4140, byte for byte.
    #[test]
    fn row_110_s_guided_rounds_re_plan_to_the_citizen_s_figure_height_on_run1742_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 5) else {
            eprintln!("skipping: row 110's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1742/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1742's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 110's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 4100i64..=4140 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            let ours = built
                .sim
                .checksum_ammo()
                .unwrap_or_else(|| panic!("ours emits the ammo line on {state}"));
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "ammo range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
                assert_eq!(a.bytes.len(), b.bytes.len(), "ammo range {k} on {state}");
            }
            if state == 4104 {
                // The shooter and the target by name.
                let sim = &built.sim;
                let p = sim
                    .combat
                    .projectiles
                    .iter()
                    .find(|p| p.slot == 2)
                    .expect("slot 2's round");
                let (sim::combat::Obj::Unit(s), Some(sim::combat::Obj::Unit(t))) =
                    (p.shooter, p.target)
                else {
                    panic!("a unit's round on a unit")
                };
                let (s, t) = (&sim.units[s], &sim.units[t]);
                assert_eq!((s.owner, s.index, s.type_index), (2, 35, 330));
                assert_eq!(s.kind.domain, sim::territory::attrition::Domain::Sea);
                assert_eq!((t.owner, t.index, t.type_index), (1, 2, 50));
                assert_eq!(t.kind.domain, sim::territory::attrition::Domain::Land);
                // Record 2's `ez` (word 6, bytes 27..31): the figure's 36,
                // where the tile's object height under it is 34.
                assert_eq!(theirs[1].bytes[27..31], 36i32.to_le_bytes(), "ez");
                assert_eq!(
                    (p.landing.x, p.landing.y),
                    (21558, 42096),
                    "the Citizen's point"
                );
                assert_eq!(p.ez, 36);
                assert_eq!(
                    sim.world.object_z(p.landing.tile()),
                    34,
                    "the tile's height"
                );
            }
        }
    }

    /// **Row 10's walker steps inside a freed cell and marks nothing**
    /// (item 4504, `docs/COLLISION.md` §2.4): run1739, the ranges take of
    /// run1730's file. who=1's `1/43` (TI 104) stands at unit cell
    /// (632, 813) with its disc holed out and cell (39, 50)'s block
    /// (record 3039) freed by the sweep; on 2365 it steps to (633, 814),
    /// both discs inside that one cell, and `CollCheck::move_unit@00682ad0`'s
    /// one-block form finds the block null (`WorldData::get_coll_block@006b5350`
    /// only reads) and returns before either pass. This crate ran the set
    /// pass and allocated the block. Every world range on 2364, 2365 and
    /// 2366, byte for byte: red on the tree before the fix at range 6920 on
    /// 2365, record 3039 `block.present`, ours 1, theirs 0.
    #[test]
    fn row_10_s_walker_steps_inside_a_freed_cell_and_marks_nothing_on_run1739_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 0) else {
            eprintln!("skipping: row 10's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1739/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1739's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 10's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [2364i64, 2365, 2366] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "world range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "world's ranges on {state}");
            // The cell and the walker by name: record 3039 is world cell
            // (39, 50) on the 60-wide map, and `1/43` steps into it on 2365.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 3039 && r.field == "block.present")
                .expect("cell 3039's presence");
            let present: u8 = if state == 2366 { 1 } else { 0 };
            assert_eq!(
                theirs[k].bytes,
                [present, 0, 0, 0],
                "theirs' block on {state}"
            );
            let u = built
                .sim
                .units
                .iter()
                .find(|u| u.owner == 1 && u.index == 43)
                .expect("1/43");
            assert_eq!(u.type_index, 104);
            let at = sim::movement::collide::ucell(u.pos);
            let want = match state {
                2364 => (632, 813),
                2365 => (633, 814),
                _ => (634, 815),
            };
            assert_eq!((at.x, at.y), want, "1/43's unit cell on {state}");
        }
    }

    /// **Row 10's Citizen over a peaceful border carries the attrition
    /// bits** (item 4514, `docs/CHECKSUM.md` §18.3): run1739, the ranges take
    /// of run1730's file. who=1's `1/6` (TI 50) stands on who=0's ground,
    /// the two at peace, and its refresh on 3771 takes the peace period, 8.
    /// `Unit::process_attrition@005e11a0` clears `unit_masks` `0x400080` on
    /// entry and sets both bits on the peace and assassin arms (`0x80`
    /// alone on the war arm's period), which this crate kept as
    /// `Unit::attrition` and `Unit::ignores_supply` and never emitted. Every
    /// units range on 3770 and 3771, byte for byte: red on the tree before
    /// the fix at range 467, record 6, `collide_frame..play` byte 32,
    /// `unit_masks` ours `0x840008`, theirs `0xc40088`.
    #[test]
    fn row_10_s_citizen_over_a_peaceful_border_carries_the_attrition_bits_on_run1739_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 0) else {
            eprintln!("skipping: row 10's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1739/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1739's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 10's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [3770i64, 3771] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                assert_eq!(
                    a.bytes, b.bytes,
                    "units range {k} on {state}, record {} {}",
                    a.record, a.field
                );
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on {state}");
            // The walker by name: `1/6` on who=0's ground at peace, and
            // theirs' `unit_masks` (bytes 32..36 of range 467).
            let u = built
                .sim
                .units
                .iter()
                .find(|u| u.owner == 1 && u.index == 6)
                .expect("1/6");
            assert_eq!(u.type_index, 50);
            assert_eq!(built.sim.world.owner_at(u.pos), sim::Owner::Player(0));
            assert!(!built.sim.leaders.at_war[1][0], "1 and 0 at peace");
            assert_eq!(u.attrition, if state == 3771 { 8 } else { 0 }, "{state}");
            if state == 3771 {
                assert_eq!(ours.ranges[467].record, 6);
                assert_eq!(&theirs[467].bytes[32..36], &0x00c4_0088u32.to_le_bytes());
            }
        }
    }

    /// **Row 10's Citizen casting the transport is an `xport` peasant**
    /// (item 4516, `docs/AI.md` §58): run1739, the ranges take of run1730's
    /// file. who=1's Citizen `1/97` (TI 50) holds `[CAST_SPELL, MOVE_TO]` on
    /// 3975, and the census of the tick into 3976 counts it:
    /// `Leader::plan_strategy@006b9620`'s on-map arm for kinds 8 and 0xe
    /// bumps `xport_peasants` (`incl 0x9c0(%ebx)` at `6bae19`) whatever its
    /// front order, where this crate's census returned on the kind. Every
    /// leaders range on 3975 to 3977, byte for byte: red on the tree before
    /// the fix at range 129, record 1, `who..ally_mask` byte 2488,
    /// `xport_peasants` ours 2, theirs 3.
    #[test]
    fn row_10_s_citizen_casting_the_transport_is_an_xport_peasant_on_run1739_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 0) else {
            eprintln!("skipping: row 10's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1739/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1739's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 10's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [3975i64, 3976, 3977] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 3975 {
                // The caster by name: `1/97`, a Citizen, the cast in front.
                let u = built
                    .sim
                    .units
                    .iter()
                    .find(|u| u.alive() && u.owner == 1 && u.index == 97)
                    .expect("1/97");
                assert_eq!(u.type_index, 50);
                let kinds: Vec<u8> = u.orders.iter().map(|o| o.index()).collect();
                assert_eq!(kinds, [14, 1], "CAST_SPELL, then MOVE_TO");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_leaders();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 7).collect();
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "leaders range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
                assert_eq!(a.bytes.len(), b.bytes.len(), "leaders range {k} on {state}");
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "leaders ranges on {state}");
            if state == 3976 {
                // Theirs' `xport_peasants` (`+0x9c0`, byte 2488 of who=1's
                // `who..ally_mask`).
                assert_eq!(ours.ranges[129].record, 1);
                assert_eq!(&theirs[129].bytes[2488..2492], &3i32.to_le_bytes());
            }
        }
    }

    /// **Row 10's Attack Helicopters set apart keep their `dest_angle`**
    /// (item 4522, `docs/RECGAME.md` §11): run1739, the ranges take of
    /// run1730's file. who=1's Attack Helicopter `1/140` (TI 311, air) on
    /// `GROUP_ATTACK_TO` is set apart from its pair on 4880 by
    /// `Unit::work@0060d180`'s tail, each through
    /// `Unit::set_new_location(x, y, 1, 1)`: `Guy::set_angle(guy 0, +0x50,
    /// 1)` writes the figure's `angle` and `last_angle` and leaves the
    /// unit's `dest_angle` (`+0x58`) as it was. Every units and guys range
    /// on 4879 and 4880, byte for byte: red on the tree before the fix at
    /// units range 7447, record 140, `collide_frame..play` byte 18,
    /// `dest_angle` ours 555024384, theirs −1956511744.
    #[test]
    fn row_10_s_helicopters_set_apart_keep_their_dest_angle_on_run1739_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 0) else {
            eprintln!("skipping: row 10's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1739/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1739's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 10's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in [4879i64, 4880] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            if state == 4879 {
                // The helicopter by name: `1/140`, TI 311, on its group's
                // attack-move.
                let u = built
                    .sim
                    .units
                    .iter()
                    .find(|u| u.alive() && u.owner == 1 && u.index == 140)
                    .expect("1/140");
                assert_eq!(u.type_index, 311);
                assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Air);
                let kinds: Vec<u8> = u.orders.iter().map(|o| o.index()).collect();
                assert_eq!(kinds, [21], "GROUP_ATTACK_TO");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            for (line, ours) in [
                (0u8, built.sim.checksum_units()),
                (6u8, built.sim.checksum_guys()),
            ] {
                let theirs: Vec<_> = all.iter().filter(|r| r.line == line).collect();
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                    assert_eq!(
                        at.map(|i| (i, a.bytes[i], b.bytes[i])),
                        None,
                        "{} range {k} on {state}, record {} {}: (byte, ours, theirs)",
                        ours.name,
                        a.record,
                        a.field
                    );
                    assert_eq!(a.bytes.len(), b.bytes.len(), "{} range {k}", ours.name);
                }
                assert_eq!(
                    ours.ranges.len(),
                    theirs.len(),
                    "{} ranges on {state}",
                    ours.name
                );
                if state == 4880 {
                    let want: &[(usize, usize, i32)] = if line == 0 {
                        // `dest_angle` (`+0x58`, bytes 16..20).
                        &[(7447, 16, -1_956_511_744)]
                    } else {
                        // Guy 0's `last_angle` (`+0x1c`, bytes 20..24).
                        &[(1030, 20, 555_024_384)]
                    };
                    for &(k, at, v) in want {
                        assert_eq!(ours.ranges[k].record, 140);
                        assert_eq!(&theirs[k].bytes[at..at + 4], &v.to_le_bytes());
                    }
                }
            }
        }
    }

    /// **Row 10's Jet Fighter shot down falls as the ammo line's record**
    /// (item 4523, `docs/RECGAME.md` §11): run1739, the ranges take of
    /// run1730's file. who=1's Jet Fighter `1/114` (TI 295, air) dies on
    /// `AIR_PATROL` on 5177, and `Ammo::init_crash@0067b800` lays its
    /// round in slot 0. Theirs prints it from 5178, where ours emitted no
    /// line. Every ammo range on 5176..=5200, byte for byte, and on 5178
    /// theirs' `rolling` −2 (`+0x5`), `dx` 93.18 (`+0x58`, the landing's
    /// first drift), `bank_dx`/`bank_dy` −8.0 and −17.0 and
    /// `start_roll_angle` 0 (`+0x64`, guy 0's bank truncated).
    #[test]
    fn row_10_s_jet_fighter_shot_down_falls_as_the_ammo_line_s_record_on_run1739_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 0) else {
            eprintln!("skipping: row 10's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1739/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1739's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 10's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 5176i64..=5200 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 3).collect();
            let ours = built
                .sim
                .checksum_ammo()
                .unwrap_or_else(|| panic!("ours emits the ammo line on {state}"));
            assert_eq!(ours.ranges.len(), theirs.len(), "ammo ranges on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "ammo range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
                assert_eq!(a.bytes.len(), b.bytes.len(), "ammo range {k} on {state}");
            }
            if state == 5178 {
                // The crash, by name: `1/114`, TI 295.
                let p = built.sim.combat.projectiles[0];
                let sim::combat::Obj::Unit(u) = p.shooter else {
                    panic!("a unit's round")
                };
                let u = &built.sim.units[u];
                assert_eq!((u.owner, u.index, u.type_index), (1, 114, 295));
                assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Air);
                assert!(p.crash.is_some());
                // Record 0's body: `rolling` at byte 0, then word k at
                // 3 + 4k: `dx` (20) at 83..87, the bank pair at 87..95,
                // `start_roll_angle` at 95..99.
                let body = &theirs[1].bytes;
                assert_eq!(body[0], (-2i8) as u8, "rolling");
                assert_eq!(&body[83..87], &0x42ba_5e0du32.to_le_bytes(), "dx");
                assert_eq!(&body[87..91], &0xc100_0000u32.to_le_bytes(), "bank_dx");
                assert_eq!(&body[91..95], &0xc188_0000u32.to_le_bytes(), "bank_dy");
                assert_eq!(&body[95..99], &[0; 4], "start_roll_angle");
            }
        }
    }

    /// **Row 130's Helicopters set apart keep their `dest_angle` too**
    /// (item 4522, `docs/RECGAME.md` §11): run1754, the ranges take of
    /// run1736's file, where 4508 left the row's units parting on 3515 at
    /// range 5857, record 184, `dest_angle` ours −406650880, theirs
    /// −424345600, who=1's Attack Helicopter `1/184` (TI 311) — the
    /// separation of row 10's 4880. Every units range on 3515, byte for
    /// byte.
    #[test]
    fn row_130_s_helicopters_set_apart_keep_their_dest_angle_on_run1754_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 6) else {
            eprintln!("skipping: row 130's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1754/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1754's ranges record is missing");
            return;
        };
        const STATE: i64 = 3515;
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 130's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < STATE {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record.first_of(STATE - 1).expect("the state's set").clone();
        let all = record.ranges(&set).expect("the set's ranges");
        let ours = built.sim.checksum_units();
        let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
        // The helicopter by name: who=1's Attack Helicopter `1/184`, TI 311.
        let u = built
            .sim
            .units
            .iter()
            .find(|u| u.alive() && u.owner == 1 && u.index == 184)
            .expect("1/184");
        assert_eq!(u.type_index, 311);
        assert_eq!(u.kind.domain, sim::territory::attrition::Domain::Air);
        for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
            let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
            assert_eq!(
                at.map(|i| (i, a.bytes[i], b.bytes[i])),
                None,
                "units range {k} on {STATE}, record {} {}: (byte, ours, theirs)",
                a.record,
                a.field
            );
        }
        assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on {STATE}");
        assert_eq!(ours.ranges[5857].record, 184);
        assert_eq!(
            &theirs[5857].bytes[16..20],
            &(-424_345_600i32).to_le_bytes()
        );
    }

    /// **Row 130's Kremlin spy carries `unit_masks2 & 0x400`** (item 4524,
    /// `docs/RECGAME.md` §11): who=1's Kremlin trains its spy `1/169` on
    /// 4583, and `Build::process@0061edf0:320` ORs the tag into the unit's
    /// `+0x6c`. This crate held it in a side bool the units line never
    /// printed (units range 4183, record 169, `unit_masks2` ours 0, theirs
    /// 1024). Every units range on 4583 and 4584 against run1754's record,
    /// byte for byte.
    #[test]
    fn row_130_s_kremlin_spy_carries_unit_masks2_0x400_on_run1754_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 6) else {
            eprintln!("skipping: row 130's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1754/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1754's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 130's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        const SPY_TI: i32 = 58;
        for state in [4583, 4584] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            // The spy by name: who=1's Spy `1/169`.
            let u = built
                .sim
                .units
                .iter()
                .find(|u| u.alive() && u.owner == 1 && u.index == 169)
                .expect("1/169");
            assert_eq!(
                (u.type_index, u.kind.domain),
                (SPY_TI, sim::territory::attrition::Domain::Land),
                "1/169's TypeIndex and domain"
            );
            assert_eq!(u.unit_masks2 & sim::combat::umask2::KREMLIN_SPY, 0x400);
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "units range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on {state}");
        }
    }

    /// **Row 30's decoy member lights its disc where it is seated** (item
    /// 4509, `docs/GOLDEN.md` §72): on 1662 who=1's General casts a decoy
    /// squad of three TI 100 figures, and `Objects::init_unit` seats the
    /// member `1/37` 144 east of its captain `1/36`, across a fog cell
    /// (x 90 -> 91) but inside one `p >> 8` column.
    /// `Unit::set_new_location@005f8d20` calls `Object::update_seen(0)`
    /// (vslot `+0x174`) on the fog crossing, lighting `seen` on (94, 87) to
    /// (97, 91) for who=1. Every world range on 1661 to 1663 agrees.
    #[test]
    fn row_30_s_decoy_member_lights_its_disc_on_run1755_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 1) else {
            eprintln!("skipping: row 30's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1755/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1755's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 30's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        const DECOY_TI: i32 = 100;
        for state in [1661, 1662, 1663] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            if state >= 1662 {
                // The member by name: who=1's decoy `1/37`, east of `1/36`.
                let find = |o: i16| {
                    built
                        .sim
                        .units
                        .iter()
                        .find(|u| u.alive() && u.owner == 1 && u.index == o)
                        .unwrap_or_else(|| panic!("1/{o}"))
                };
                let (m, c) = (find(37), find(36));
                assert_eq!(
                    (m.type_index, m.kind.domain, m.decoy),
                    (DECOY_TI, sim::territory::attrition::Domain::Land, true),
                    "1/37's TypeIndex, domain and decoy bit"
                );
                assert_eq!(
                    (m.pos.x - c.pos.x, m.pos.y - c.pos.y),
                    (144, 0),
                    "seated east"
                );
                assert_eq!(
                    (m.pos.x / 0x180, c.pos.x / 0x180),
                    (91, 90),
                    "across a fog cell"
                );
                assert_eq!(m.pos.x >> 8, c.pos.x >> 8, "inside one p >> 8 column");
            }
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "world range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "world ranges on {state}");
        }
    }

    /// **Row 30's Freighter heads its cell once more as it dies into its
    /// oil platform** (item 4530, `docs/COLLISION.md` §3.2): on 3184
    /// who=1's Transport Freighter `1/90` (TI 322, sea), carrying the
    /// Citizen `1/45` (TI 50), reaches the platform it built and dies into
    /// it. `Object::close@00647160` finds it off the map and calls
    /// `Object::remove_from_inside@006480f0`, which ends in
    /// `Object::add_to_world`: the boat heads its own cell, over the
    /// Freighter `1/121` standing there, and `remove_from_world` takes it
    /// off again, leaving `1/121`'s `up_who` 1 (units range 4108, record
    /// 121, ours -1 before). Every units range on 3183 to 3185 agrees.
    #[test]
    fn row_30_s_freighter_heads_its_cell_as_it_dies_into_its_platform_on_run1755_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 1) else {
            eprintln!("skipping: row 30's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1755/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1755's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 30's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        const FREIGHTER_TI: i32 = 322;
        const CITIZEN_TI: i32 = 50;
        let find = |sim: &sim::Sim, o: i16| {
            sim.units
                .iter()
                .rposition(|u| u.owner == 1 && u.index == o)
                .unwrap_or_else(|| panic!("1/{o}"))
        };
        for state in [3183, 3184, 3185] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let (boat, other, rider) = (
                find(&built.sim, 90),
                find(&built.sim, 121),
                find(&built.sim, 45),
            );
            let sim = &built.sim;
            assert_eq!(
                (sim.units[boat].type_index, sim.units[boat].kind.domain),
                (FREIGHTER_TI, sim::territory::attrition::Domain::Sea),
                "1/90's TypeIndex and domain"
            );
            assert_eq!(
                sim.units[other].type_index, FREIGHTER_TI,
                "1/121's TypeIndex"
            );
            assert_eq!(sim.units[rider].type_index, CITIZEN_TI, "1/45's TypeIndex");
            if state == 3183 {
                assert!(sim.units[boat].alive(), "1/90 alive on 3183");
                assert_eq!(sim.units[rider].inside_unit, Some(boat), "1/45 aboard 1/90");
                assert_eq!(
                    (sim.units[boat].pos.cell(), sim.unit_chain_words(boat)),
                    (sim.units[other].pos.cell(), (121, -1, 0, 1)),
                    "1/90 under 1/121 on one cell"
                );
            } else {
                assert!(!sim.units[boat].alive(), "1/90 gone on {state}");
                assert_eq!(
                    sim.unit_chain_words(other),
                    (-1, -1, 0, 1),
                    "1/121's four words on {state}"
                );
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_units();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "units range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on {state}");
        }
    }

    /// **Row 30's Anti-Aircraft Gun repaints its disc as it casts its
    /// transport** (item 4532, `docs/COLLISION.md` §2.2): on 3790 who=1's
    /// `1/114` (TI 281, `BLOCK_RADIUS` 2), standing at unit cell (653, 871),
    /// casts the Transport Freighter `1/152` (TI 322) and boards it in its
    /// own work. `Unit::process@00610bc0` still runs `Guy::process` over
    /// its figure after the think, and `Guy::process@005e0230`'s tail asks
    /// nothing of the unit: on `(frame + o) % 64 == 0` (3790 + 114 = 64 ×
    /// 61) a standing figure re-marks its whole disc, the one
    /// `remove_from_world` has just cleared. World cell (40, 54) (record
    /// 3280) holds the full 5×5 at x 11..15, y 5..9 in theirs from 3791;
    /// this crate cleared it (`block.body` byte 22 ours 0x00, theirs 0xe0).
    /// Every world range on 3790 to 3792 agrees.
    #[test]
    fn row_30_s_aa_gun_repaints_its_disc_as_it_boards_its_transport_on_run1755_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&SECOND, 1) else {
            eprintln!("skipping: row 30's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1755/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1755's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 30's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        const AAGUN_TI: i32 = 281;
        const FREIGHTER_TI: i32 = 322;
        let find = |sim: &sim::Sim, o: i16| {
            sim.units
                .iter()
                .rposition(|u| u.owner == 1 && u.index == o)
                .unwrap_or_else(|| panic!("1/{o}"))
        };
        for state in [3790i64, 3791, 3792] {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let gun = find(&built.sim, 114);
            let sim = &built.sim;
            assert_eq!(sim.units[gun].type_index, AAGUN_TI, "1/114's TypeIndex");
            let at = sim::movement::collide::ucell(sim.units[gun].pos);
            assert_eq!((at.x, at.y), (653, 871), "1/114's unit cell on {state}");
            if state == 3790 {
                assert!(sim.units[gun].on_map, "1/114 on the map on 3790");
                assert_eq!((3790 + 114) % 64, 0, "3790 is 1/114's repaint frame");
            } else {
                let boat = find(&built.sim, 152);
                assert_eq!(
                    sim.units[boat].type_index, FREIGHTER_TI,
                    "1/152's TypeIndex"
                );
                assert_eq!(sim.units[gun].inside_unit, Some(boat), "1/114 aboard 1/152");
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let ours = built.sim.checksum_world();
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 11).collect();
            // The cell by name: record 3280 is world cell (40, 54) of the
            // 60-wide map; words 11..15 of its body are unit columns
            // x 11..15, bits y. Theirs holds the gun's disc (y 5..9) whole
            // from 3791, over the two columns' y 11..14 another unit keeps.
            let k = ours
                .ranges
                .iter()
                .position(|r| r.record == 3280 && r.field == "block.body")
                .expect("cell 3280's body");
            let words: Vec<u16> = theirs[k].bytes[22..32]
                .chunks(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            let want: [u16; 5] = if state == 3790 {
                [0x7be0, 0x7800, 0, 0, 0]
            } else {
                [0x7be0, 0x7be0, 0x03e0, 0x03e0, 0x03e0]
            };
            assert_eq!(words, want, "theirs' columns x 11..15 on {state}");
            for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                let at = a.bytes.iter().zip(&b.bytes).position(|(x, y)| x != y);
                assert_eq!(
                    at.map(|i| (i, a.bytes[i], b.bytes[i])),
                    None,
                    "world range {k} on {state}, record {} {}: (byte, ours, theirs)",
                    a.record,
                    a.field
                );
            }
            assert_eq!(ours.ranges.len(), theirs.len(), "world ranges on {state}");
        }
    }

    /// **Row 120's MLRS reads `cavarch_o` −2 in the units line** (item
    /// 4443, `docs/RECGAME.md` §10.3): on 5864 the computer's fire-on-the-move
    /// MLRS `1/35` (type 273) steps an `ExploreTo` with an empty search after
    /// an empty one, and `Unit::cavarch_fight@005ff4b0:34` writes `cavarch_o`
    /// (`+0xa2`) `0xfffe`. This crate held the −2 as `cavarch_idle` and gave
    /// it to the dump differ, but the units line's `collide_frame..play`
    /// range wrote −1. Every units range on 5864, ours against theirs, byte
    /// for byte: red on the tree before the fix, at range 1139, record 35,
    /// byte 90, ours `ff ff`, theirs `fe ff`.
    #[test]
    fn row_120_s_mlrs_reads_cavarch_o_minus_two_on_run1716_s_ranges() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, 6) else {
            eprintln!("skipping: row 120's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run1716/map-18"), "rontrace.ranges")
        else {
            eprintln!("skipping: run1716's ranges record is missing");
            return;
        };
        const STATE: i64 = 5864;
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 120's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < STATE {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record
            .first_of(STATE - 1)
            .expect("state 5864's set")
            .clone();
        let theirs = record.ranges(&set).expect("the set's ranges");
        let theirs: Vec<_> = theirs.iter().filter(|r| r.line == 0).collect();
        let ours = built.sim.checksum_units();
        assert_eq!(ours.ranges.len(), theirs.len(), "units ranges on 5864");
        for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
            assert_eq!(
                a.bytes, b.bytes,
                "units range {k} on 5864, record {} {}",
                a.record, a.field
            );
        }
        // The MLRS's own range, by name: `cavarch_o` at byte 90 of 1139.
        assert_eq!(theirs[1139].bytes.len(), 111);
        assert_eq!(
            &theirs[1139].bytes[0xa2 - 0x48..0xa4 - 0x48],
            &[0xfe, 0xff],
            "theirs' cavarch_o"
        );
    }

    /// **Row 100's missile walks its strike** (item 4459, `docs/CHECKSUM.md`
    /// §18): on tick 2586 the computer lays an `AIR_ATTACK_GROUND` on the
    /// missile `1/84` (TI 316) in its silo, and
    /// `AirAttackGroundOrder::walk_data@004875a0` hands over five ranges
    /// after the node byte. Every units range on 2587: red without the
    /// walker, 3,804 ranges against 3,809, the first unequal at range 2809,
    /// record 84, where ours walked `guys.length` (`01 00 00 00`) and
    /// theirs the flags byte (`04`).
    #[test]
    fn row_100_s_missile_walks_its_air_attack_ground_order_on_run1721_s_ranges() {
        let Some(theirs) = units_ranges_agree(5, "run1721", 2587, 2812) else {
            return;
        };
        assert_eq!(
            theirs,
            [-1i32, -1, 0x640, 0, 0, 0].map(i32::to_le_bytes).concat(),
            "theirs' AirOrder row"
        );
    }

    /// **Row 100's Caravan crew keep guy 0's point** (item 4471,
    /// `docs/CHECKSUM.md` §18): on tick 2645 the computer's Caravan `1/46`
    /// (TI 59, standing blocked on its trade route) is pushed, and its
    /// point moves from (40382, 12377) to (40382, 12355) on both sides while
    /// guy 0's body stays. Guy 0's `des_y` takes the unit's 12355, but the
    /// two crew figures' `des_y` is what `Guy::set_new_location`'s crew loop
    /// last wrote, guy 0's point 12377. Every guys range on 2646: red
    /// without it at range 435, record 46, `des_y` ours `43 30`, theirs
    /// `59 30`.
    #[test]
    fn row_100_s_caravan_crew_keep_guy_0_s_point_on_run1721_s_ranges() {
        let Some(theirs) = line_ranges_agree(5, "run1721", 2646, 6, 435) else {
            return;
        };
        assert_eq!(
            &theirs[0x60 - 0x8..0x64 - 0x8],
            &12377i32.to_le_bytes(),
            "theirs' crew des_y"
        );
    }

    /// **Row 100's Jet Fighter walks its patrol** (item 4474,
    /// `docs/CHECKSUM.md` §18): on tick 2742 the computer hands the Jet
    /// Fighter `1/91` (TI 295) in its airbase an `AIR_PATROL`, and
    /// `AirPatrolOrder::walk_data@00483ed0` hands over fourteen ranges after
    /// the node byte. Every units range on 2743: red without the walker at
    /// range 2939, record 91, where ours walked `guys.length` (`01 00 00
    /// 00`) and theirs the flags byte (`00`); theirs' `x_pos` element is
    /// range 2945.
    #[test]
    fn row_100_s_jet_fighter_walks_its_air_patrol_order_on_run1721_s_ranges() {
        let Some(theirs) = units_ranges_agree(5, "run1721", 2743, 2945) else {
            return;
        };
        assert_eq!(theirs, 3168i32.to_le_bytes(), "theirs' x_pos[0]");
    }

    /// **Row 100's Jet Fighter leaves its base through `Unit::set_angle`**
    /// (item 4474, `docs/CHECKSUM.md` §18): on tick 2743 `Unit::do_spec_anim`'s
    /// EXIT turns the plane from its stored 0x55555555 to 0, a turn past 90°,
    /// so `unit_masks & 2` flips, and `Guy::set_angle(guy 0, 0, 1)` snaps the
    /// figure's `last_angle`. Every units range on 2744: red without the
    /// flip at range 2930, record 91, `unit_masks` ours `00 00 04 00`, theirs
    /// `02 00 04 00`; every guys range: red without the snap at range 760,
    /// `last_angle` ours `55 55 55 55`, theirs 0.
    #[test]
    fn row_100_s_jet_fighter_turns_through_set_angle_at_its_airbase_on_run1721_s_ranges() {
        let Some(theirs) = units_ranges_agree(5, "run1721", 2744, 2930) else {
            return;
        };
        assert_eq!(
            &theirs[0x68 - 0x48..0x6c - 0x48],
            &0x40002i32.to_le_bytes(),
            "theirs' unit_masks"
        );
        let Some(theirs) = line_ranges_agree(5, "run1721", 2744, 6, 760) else {
            return;
        };
        assert_eq!(
            &theirs[0x1c - 0x8..0x20 - 0x8],
            &0i32.to_le_bytes(),
            "theirs' last_angle"
        );
    }

    /// **Row 100's nuke strikes its units in `Objects::find_units`' order**
    /// (item 4478, `docs/RECGAME.md` §10.3): on tick 2755 the ring reaches
    /// two Citizens (TI 50) of player 0, and the original's circle walk —
    /// the ring's cells outward, each cell's chain — takes `0/11` at
    /// (2712, 31896) before `0/3` at (3384, 31992), where the unit slots
    /// hold `0/3` first. Every deaths range on 2756: red with the slot
    /// order at range 1, record 0, `x` ours `38 0d`, theirs `98 0a`.
    #[test]
    fn row_100_s_nuke_strikes_its_citizens_in_find_units_order_on_run1721_s_ranges() {
        let Some(theirs) = line_ranges_agree(5, "run1721", 2756, 4, 1) else {
            return;
        };
        assert_eq!(&theirs[8..12], &0xa98i32.to_le_bytes(), "theirs' x");
        assert_eq!(&theirs[24..28], &11i32.to_le_bytes(), "theirs' o");
    }

    /// **Row 100's Jet Fighter walks its strafe** (item 4491,
    /// `docs/RECGAME.md` §10.3): on tick 2757 the computer hands the Jet
    /// Fighter `1/91` (TI 295), on its patrol, a `STRAFE` on player 0's
    /// building 2000 at (3168, 30816), first in its list, and
    /// `StrafeOrder::walk_data@0047f310` hands over six ranges after the
    /// node byte. Every units range on 2758: red without the walker, 3,952
    /// ranges against 3,958, the first unequal at range 2907, record 91,
    /// where ours walked the patrol's `order.type` (`11 00 00 00`) and
    /// theirs the strafe's flags byte (`00`); theirs' `AttackOrder` row is
    /// range 2909: `def` (−1, −1), `mandatory` 1, `new_ord` 1.
    #[test]
    fn row_100_s_jet_fighter_walks_its_strafe_order_on_run1721_s_ranges() {
        let Some(theirs) = units_ranges_agree(5, "run1721", 2758, 2909) else {
            return;
        };
        let mut want = [-1i32, -1].map(i32::to_le_bytes).concat();
        want.extend([1, 0, 0, 0, 1]);
        assert_eq!(theirs, want, "theirs' AttackOrder row");
    }

    /// Game `k`'s units line on `state`, ours against the ranges take
    /// `run`'s, every range byte for byte; returns theirs' range `range`.
    fn units_ranges_agree(k: usize, run: &str, state: i64, range: usize) -> Option<Vec<u8>> {
        line_ranges_agree(k, run, state, 0, range)
    }

    /// **Row 100's Jet Fighter fires a missile off the recycler** (item
    /// 4495, `docs/CHECKSUM.md` §18.1): on tick 3209 the strafing Jet
    /// Fighter `1/91` (TI 295) fires a guided round on `0/2000`, and
    /// `Ammo::init` lays `calc_from_dir`'s spline into the `Spline`
    /// `Recycler<Spline>::pop` hands it: the nuke's of 2617, which
    /// `Ammo::close` cleared and pushed, its arrays' sizes kept. Every
    /// ammo range on 3210: red without the walk (ours refused the line),
    /// and red at range 8, `control_verts.size`, ours 4 and theirs 16,
    /// with a fresh `Spline` for every round.
    #[test]
    fn row_100_s_jet_fighter_missile_walks_its_recycled_spline_on_run1721_s_ranges() {
        let Some(theirs) = line_ranges_agree(5, "run1721", 3210, 3, 8) else {
            return;
        };
        assert_eq!(theirs, 16i32.to_le_bytes(), "theirs' control_verts.size");
    }

    /// **Row 100's Strategic Bomber drops its slot's last accuracy** (item
    /// 4497, `docs/CHECKSUM.md` §18.1): on tick 3311 the Strategic Bomber
    /// `1/83` (TI 305, air) drops two bombs on `0/2000`. `Ammo::init`'s
    /// bomb arm writes no `accuracy` (`+0x6`), and `Objects::add_ammo`
    /// keeps one `Ammo` per pool slot whose `close` clears only `flags`,
    /// so the round in slot 2 carries the 260 its slot's last round left.
    /// Every ammo range on 3312: red at range 53, record 2, ours `00 00`
    /// and theirs `04 01` at bytes 1 and 2 of the body, with a bomb's
    /// accuracy 0.
    #[test]
    fn row_100_s_strategic_bomber_drops_its_slot_s_last_accuracy_on_run1721_s_ranges() {
        let Some(theirs) = line_ranges_agree(5, "run1721", 3312, 3, 53) else {
            return;
        };
        assert_eq!(theirs[1..3], 260i16.to_le_bytes(), "theirs' accuracy");
    }

    /// The same for line `line` (0 units, 3 ammo, 4 deaths, 6 guys).
    fn line_ranges_agree(
        k: usize,
        run: &str,
        state: i64,
        line: u8,
        range: usize,
    ) -> Option<Vec<u8>> {
        let inst = crate::testenv::install()?;
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(&FIRST, k) else {
            eprintln!("skipping: game {k}'s recording is missing");
            return None;
        };
        let Some(ranges) = crate::testenv::experiment(
            &home.join(format!("ron-golden/{run}/map-14")),
            "rontrace.ranges",
        ) else {
            eprintln!("skipping: {run}'s ranges record is missing");
            return None;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the game's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < state {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        let set = record.first_of(state - 1).expect("the state's set").clone();
        let theirs = record.ranges(&set).expect("the set's ranges");
        let theirs: Vec<_> = theirs.into_iter().filter(|r| r.line == line).collect();
        let ours = match line {
            0 => built.sim.checksum_units(),
            3 => built.sim.checksum_ammo().expect("the ammo line"),
            4 => built.sim.checksum_deaths().expect("the deaths line"),
            6 => built.sim.checksum_guys(),
            _ => unreachable!("line {line}"),
        };
        assert_eq!(
            ours.ranges.len(),
            theirs.len(),
            "line {line}'s ranges on {state}"
        );
        for (i, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
            assert_eq!(
                a.bytes, b.bytes,
                "line {line} range {i} on {state}, record {} {}",
                a.record, a.field
            );
        }
        Some(theirs[range].bytes.clone())
    }

    /// **A bumped guard's `dest_angle`** (item 4448, `docs/RECGAME.md`
    /// §10.3): on tick 2366 the computer's Fusiliers `1/73` (type 136)
    /// turns at its guard spot (`Unit::do_guard`'s `set_angle`) after
    /// `Unit::work`'s `update_action` has already copied the old heading,
    /// and a unit that walks into it runs `detect_unit_collision`'s `0xc`
    /// arm, whose `update_action(blocker)` copies the new one. Every
    /// units range on 2367: red without that call at range 2407, record
    /// 73, byte 18, ours `15 a7`, theirs `b5 b5`.
    #[test]
    fn row_80_s_fusiliers_take_the_guard_turn_s_dest_angle_on_run1720_s_ranges() {
        let Some(theirs) = units_ranges_agree(4, "run1720", 2367, 2407) else {
            return;
        };
        assert_eq!(
            &theirs[0x5a - 0x48..0x5c - 0x48],
            &[0xb5, 0xb5],
            "theirs' dest_angle"
        );
    }

    /// The same call on row 100 (item 4448): run1721's Assault Infantry
    /// `1/43` (type 104) turns at its guard spot on tick 1792. Red without
    /// it at range 1581, record 43, byte 18, ours `00 c0`, theirs `f2 cb`.
    #[test]
    fn row_100_s_assault_infantry_take_the_guard_turn_s_dest_angle_on_run1721_s_ranges() {
        let Some(theirs) = units_ranges_agree(5, "run1721", 1793, 1581) else {
            return;
        };
        assert_eq!(
            &theirs[0x5a - 0x48..0x5c - 0x48],
            &[0xf2, 0xcb],
            "theirs' dest_angle"
        );
    }

    /// **The held-out line**, from the table alone: the games whose score
    /// agrees on every line on every state, of the eight, and how many are
    /// taken.
    #[test]
    fn the_held_out_line_reads_as_pinned() {
        line_reads_as_pinned(&FIRST);
    }

    /// The second battery's line, from its table alone (item 4462).
    #[test]
    fn the_second_held_out_line_reads_as_pinned() {
        line_reads_as_pinned(&SECOND);
    }

    /// The third battery's line, from its table alone (item 4487).
    #[test]
    fn the_third_held_out_line_reads_as_pinned() {
        line_reads_as_pinned(&THIRD);
    }

    /// The fourth battery's line, from its table alone (item 4510).
    #[test]
    fn the_fourth_held_out_line_reads_as_pinned() {
        line_reads_as_pinned(&FOURTH);
    }

    /// The fifth battery's line, from its table alone (item 4527).
    #[test]
    fn the_fifth_held_out_line_reads_as_pinned() {
        line_reads_as_pinned(&FIFTH);
    }

    fn line_reads_as_pinned(b: &Battery) {
        let taken = b.scores.iter().flatten().count();
        assert_eq!(
            (b.whole_now(), taken),
            b.line,
            "{}: N of 8, T taken",
            b.label
        );
    }

    /// The queue's line for [`SCORES`]: the games whole of the eight, the
    /// games taken, the lines whole of twelve a game as found and now
    /// ([`FirstScore::moved`], else as found), and each game's lowest first
    /// parting in row order, as found and now (`whole` for a game with
    /// none, `-` for one not taken).
    fn queue_line(b: &Battery) -> String {
        let lines = |s: &Score| s.agreed.iter().filter(|&&a| a == s.states).count();
        let lowest = |s: &Score| {
            s.first
                .iter()
                .map(|f| f.1.0)
                .min()
                .map_or("whole".to_string(), |v| v.to_string())
        };
        let col = |now: bool| -> (usize, String, u64, u64) {
            let scores = b.scores.iter().map(|p| {
                p.as_ref().map(|p| {
                    if now {
                        p.moved.unwrap_or(p.found)
                    } else {
                        p.found
                    }
                })
            });
            let n = scores.clone().flatten().map(|s| lines(&s)).sum();
            // The reach: the states a game runs before its first parting,
            // summed over the battery, of all its states (DECISIONS 147 §2).
            let (ran, of) = scores.clone().flatten().fold((0u64, 0u64), |(ran, of), s| {
                let first = s.first.iter().map(|f| f.1.0).min();
                let before = first.map_or(s.states, |f| f.max(0).cast_unsigned());
                (ran + u64::from(before), of + u64::from(s.states))
            });
            // The reach inside the first 6,001 states, the length of the
            // five batteries before the sixth (DECISIONS 152 §4).
            let (ran6, of6) = scores.clone().flatten().fold((0u64, 0u64), |(ran, of), s| {
                let first = s.first.iter().map(|f| f.1.0).min();
                let states = s.states.min(SHORT_STATES);
                let before = first.map_or(states, |f| f.max(0).cast_unsigned().min(states));
                (ran + u64::from(before), of + u64::from(states))
            });
            let firsts: Vec<String> = scores
                .map(|s| s.map_or("-".to_string(), |s| lowest(&s)))
                .collect();
            (
                n,
                firsts.join(" "),
                100 * ran / of.max(1),
                100 * ran6 / of6.max(1),
            )
        };
        let (found, found_firsts, found_reach, found_short) = col(false);
        let (now, now_firsts, now_reach, now_short) = col(true);
        let short = if b.frames > 6000 {
            format!(
                " \u{b7} reach in the first 6,001 states {found_short} % as found, {now_short} % now"
            )
        } else {
            String::new()
        };
        format!(
            "{}: {} of {} whole \u{b7} {} taken \u{b7} lines {found} of {} as found, \
             {now} now \u{b7} first partings {found_firsts} as found, {now_firsts} now \u{b7} \
             reach {found_reach} % of states as found, {now_reach} % now{short}",
            b.label,
            b.line.0,
            b.scores.len(),
            b.line.1,
            12 * b.line.1,
        )
    }

    /// **The handoff's closed line is the whole batteries** (item 4566;
    /// DECISIONS 151 §6, 152 §4): every battery whose eight rows are taken
    /// and whole now ([`Battery::closed`]) gives up its own line to one,
    /// `Parity held out, closed:`, [`closed_line`], so the sixth's own line
    /// leaves the handoff's bound where it stands. Seen red on a queue still
    /// carrying the four whole batteries' lines.
    #[test]
    fn the_handoff_s_closed_parity_held_out_line_is_the_whole_batteries() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let want = closed_line(BATTERIES);
        let line = q.lines().find(|l| l.starts_with(CLOSED_HEAD));
        assert_eq!(
            line.map(str::trim_end),
            want.as_deref(),
            "docs/QUEUE.md's handoff carries the closed line (`diff::held_out::closed_line`)"
        );
        for b in BATTERIES.iter().filter(|b| b.closed()) {
            let head = format!("{}:", b.label);
            assert!(
                !q.lines().any(|l| l.starts_with(&head)),
                "`{head}` is closed: its row is the closed line's, not a line of its own"
            );
        }
    }

    /// **The handoff carries each open battery's line** (the pass of
    /// 2026-11-19, second, DECISIONS 145 §1; item 4566): every battery not
    /// closed has its [`queue_line`] in the handoff, in the first's grammar,
    /// its found half the estimate. The commander writes it at the booking.
    #[test]
    fn the_handoff_s_open_parity_held_out_lines_are_the_pinned_scores() {
        for b in BATTERIES.iter().filter(|b| !b.closed()) {
            handoff_line_is_the_pinned_scores(b);
        }
    }

    /// The states of a 6,000-frame game, the five batteries before the
    /// sixth's length: the sixth's line reads its reach inside them too.
    const SHORT_STATES: u32 = 6001;

    /// The closed line's head.
    const CLOSED_HEAD: &str = "Parity held out, closed:";

    /// **The closed line** (item 4566): the closed batteries by name, their
    /// rows whole of their rows, their lines as found of twelve a game and
    /// now, and their reach as found and now, as [`queue_line`] sums them.
    /// `None` when no battery is closed.
    fn closed_line(all: &[&Battery]) -> Option<String> {
        let closed: Vec<&&Battery> = all.iter().filter(|b| b.closed()).collect();
        if closed.is_empty() {
            return None;
        }
        let names: Vec<&str> = closed
            .iter()
            .map(|b| b.label.strip_prefix("Parity held out, ").unwrap_or("first"))
            .collect();
        let found = || {
            closed
                .iter()
                .flat_map(|b| b.scores.iter().flatten().map(|p| p.found))
        };
        let now = || {
            closed.iter().flat_map(|b| {
                b.scores
                    .iter()
                    .flatten()
                    .map(|p| p.moved.unwrap_or(p.found))
            })
        };
        let lines = |s: Score| s.agreed.iter().filter(|&&a| a == s.states).count();
        let reach = |it: &mut dyn Iterator<Item = Score>| {
            let (ran, of) = it.fold((0u64, 0u64), |(ran, of), s| {
                let first = s.first.iter().map(|f| f.1.0).min();
                let before = first.map_or(s.states, |f| f.max(0).cast_unsigned());
                (ran + u64::from(before), of + u64::from(s.states))
            });
            100 * ran / of.max(1)
        };
        let rows = 8 * closed.len();
        Some(format!(
            "{CLOSED_HEAD} {} \u{b7} {rows} of {rows} whole \u{b7} lines {} of {} as found, {} now \u{b7} \
             reach {} % of states as found, {} % now",
            names.join(", "),
            found().map(lines).sum::<usize>(),
            12 * rows,
            now().map(lines).sum::<usize>(),
            reach(&mut found()),
            reach(&mut now()),
        ))
    }

    /// **The closed line goes red when a closed battery's row parts**:
    /// the line counts every closed battery's lines, so one row of the
    /// first battery bent off whole leaves it out of the closed set.
    #[test]
    fn a_battery_with_a_row_not_whole_is_not_closed() {
        assert!(FIRST.closed(), "the first battery reads 8 of 8");
        let mut scores = SCORES;
        let p = SCORES[0].as_ref().unwrap();
        scores[0] = Some(FirstScore {
            last: p.last,
            found: p.found,
            moved: Some(p.found),
        });
        let bent = Battery {
            scores: Box::leak(Box::new(scores)),
            ..FIRST
        };
        assert!(!bent.closed(), "row 0 as found is not whole");
        assert!(!SIXTH.closed() || SIXTH.whole_now() == 8);
    }

    fn handoff_line_is_the_pinned_scores(b: &Battery) {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let want = queue_line(b);
        let head = format!("{}:", b.label);
        let line = q.lines().find(|l| l.starts_with(&head));
        assert_eq!(
            line.map(str::trim_end),
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries `{want}` (`diff::held_out::{}`), beside the \
             Held-out line",
            b.scores_name
        );
    }

    /// An open row as the seats read it: its battery's ordinal, its row,
    /// the lines it parts on now and its first parting.
    type OpenRow = (&'static str, usize, usize, i32);

    /// Every row of an open battery that is not whole, off the pins.
    fn open_rows() -> Vec<OpenRow> {
        let mut rows = Vec::new();
        for b in BATTERIES.iter().filter(|b| !b.closed()) {
            let ordinal = b.label.strip_prefix("Parity held out, ").unwrap_or("first");
            for (h, p) in b.table.iter().zip(b.scores.iter()) {
                let Some(p) = p else { continue };
                let s = p.moved.unwrap_or(p.found);
                let parted = s.agreed.iter().filter(|&&a| a != s.states).count();
                if let Some(first) = s.first.iter().map(|f| f.1.0).min() {
                    rows.push((ordinal, h.row, parted, first));
                }
            }
        }
        rows
    }

    /// The queue's row items that hold no seat, in the file's order: the
    /// battery's ordinal, the row and the item's number. An item is
    /// `N. **Parity held out, <ordinal>: row <R>…** (<its marks>)`, and it
    /// holds no seat when its marks say `unseated`.
    fn unseated_row_items(queue: &str) -> Vec<(String, usize, String)> {
        let lines: Vec<&str> = queue.lines().collect();
        let mut out = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            let Some((number, rest)) = l.split_once(". **Parity held out, ") else {
                continue;
            };
            if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let Some((ordinal, rest)) = rest.split_once(": row ") else {
                continue;
            };
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let Ok(row) = digits.parse::<usize>() else {
                continue;
            };
            let two = format!("{l} {}", lines.get(i + 1).copied().unwrap_or(""));
            let marks = two
                .split_once("** (")
                .and_then(|(_, m)| m.split_once(')'))
                .map_or("", |(m, _)| m);
            if marks.contains("unseated") {
                out.push((ordinal.to_string(), row, number.to_string()));
            }
        }
        out
    }

    /// Where the queue's unseated row items stand out of the seats' order
    /// (DECISIONS 147, 152 §1, 153 §2, 157 §2): a game one line from whole
    /// first, then the lowest first parting. Each answer names the item to
    /// move and the one it goes before.
    fn out_of_seat_order(queue: &str, rows: &[OpenRow]) -> Vec<String> {
        let key = |ordinal: &str, row: usize| {
            rows.iter()
                .find(|r| r.0 == ordinal && r.1 == row)
                .map(|r| (r.2 != 1, r.3))
        };
        let items: Vec<(String, (bool, i32))> = unseated_row_items(queue)
            .into_iter()
            .filter_map(|(o, row, n)| key(&o, row).map(|k| (format!("{n} ({o}, row {row})"), k)))
            .collect();
        let mut out = Vec::new();
        for (i, (name, k)) in items.iter().enumerate() {
            if let Some((before, kb)) = items[..i].iter().find(|(_, kb)| kb > k) {
                let why = if !k.0 && kb.0 {
                    "one line from whole".to_string()
                } else {
                    format!("parting first on {}, before {}", k.1, kb.1)
                };
                out.push(format!("item {name}, {why}, goes before item {before}"));
            }
        }
        out
    }

    #[test]
    fn a_row_one_line_from_whole_is_read_first_and_the_rest_by_first_parting() {
        let rows: &[OpenRow] = &[
            ("sixth", 133, 11, 2677),
            ("sixth", 93, 11, 2965),
            ("seventh", 88, 11, 3033),
            ("seventh", 148, 1, 10879),
        ];
        // The handoff of 2026-11-25 as found: row 148 last, by first parting.
        let found = "4669. **Parity held out, sixth: row 133's units from 2677** (a rules item, \
                     whole; unseated,\nrow 133's next word)\n\
                     4668. **Parity held out, seventh: row 88's units from 3033** (a rules item, \
                     whole; unseated)\n\
                     4637. **Parity held out, seventh: row 148 from units 10879** (a rules item, \
                     whole; unseated)\n";
        assert_eq!(
            out_of_seat_order(found, rows),
            [
                "item 4637 (seventh, row 148), one line from whole, goes before item 4669 (sixth, row 133)"
            ]
        );
        // Seated, it is out of the order's reach, and the rest stand in order.
        let seated = found.replace(
            "row 148 from units 10879** (a rules item, whole; unseated)",
            "row 148 from units 10879** (a rules item, whole; the chain's)",
        );
        assert!(out_of_seat_order(&seated, rows).is_empty());
        // A lower first parting behind a higher one is named too.
        let swapped = "4668. **Parity held out, seventh: row 88's units from 3033** (a rules \
                       item, whole; unseated)\n\
                       4657. **Parity held out, sixth: row 93's units from 2965, one term** (a \
                       rules item, whole; unseated)\n";
        assert_eq!(
            out_of_seat_order(swapped, rows),
            [
                "item 4657 (sixth, row 93), parting first on 2965, before 3033, goes before item 4668 (seventh, row 88)"
            ]
        );
        // A seam's item and the sample's are no row's, and are not ordered.
        let other = "4656. **The seam `pivot::offset_at_unpinned` on row 133** (a rules item, \
                     whole; unseated)\n";
        assert_eq!(unseated_row_items(other), []);
    }

    /// **The queue's unseated rows stand in the seats' order** (the pass of
    /// 2026-11-25, DECISIONS 157 §2). Item 4618's bays left the seventh's
    /// row 148 parting on units alone, eleven lines whole to 12,001, and
    /// the handoff five landings later still listed its item last, by first
    /// parting: the rule that a game one line from whole goes first was
    /// prose. The commander moves the item's paragraph at the booking.
    #[test]
    fn the_handoff_s_unseated_rows_stand_in_the_seats_order() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let rows = open_rows();
        assert!(
            rows.len() >= 2 || BATTERIES.iter().all(|b| b.closed()),
            "the pins hold the open rows"
        );
        let out = out_of_seat_order(&q, &rows);
        assert!(
            out.is_empty(),
            "docs/QUEUE.md lists its unseated `Parity held out` items in the order a freed seat \
             takes them, a game one line from whole first and then by first parting \
             (`diff::held_out::open_rows`); move the paragraph:\n{}",
            out.join("\n")
        );
    }
}

/// **The eight, as declared** (item 4413, before any take): rows 0, 20, …,
/// 140 of the 161 lobbies in `lobbies_on_disk`'s order, each the human
/// (tribe 4, slot 0) against one computer at difficulty 2, `MAP_SIZE 2`:
///
/// | row | first capture | `MAP_STYLE` | seed | computer tribe | `DIFFICULTY` | ages |
/// |---|---|---|---|---|---|---|
/// | 0 | run fuzz-424242 | 18 | 424242 | 16 | 0 | 0..7 |
/// | 20 | run1123 New World | 16 | 12345 | 11 | 0 | 0..7 |
/// | 40 | run1203 East Indies | 18 | 12345 | 19 | 5 | 2..2 |
/// | 60 | run1284 Great Sahara | 7 | 12345 | 5 | 5 | 3..3 |
/// | 80 | run1349 Great Lakes | 14 | 12345 | 14 | 5 | 4..4 |
/// | 100 | run1410 Great Lakes | 14 | 12345 | 1 | 5 | 7..7 |
/// | 120 | run346 Islands | 18 | 12345 | 11 | 5 | 0..7 |
/// | 140 | run915 East Indies | 18 | 12345 | 22 | 4 | 0..7 |
///
/// Each is played to 6,000 frames with the human idle, as `run1700 + k` for
/// `HELD_OUT[k]`. The columns below are the test's; the table above is
/// their reading.
#[cfg(test)]
pub(crate) const HELD_OUT: [HeldOut; 8] = [
    HeldOut {
        row: 0,
        capture: "gamelog-fuzz-424242-early.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 424242; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player 1",
            "flags 1; tribe 16; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Dangun",
        ],
        digest: 0x2dc921584dc15885,
    },
    HeldOut {
        row: 20,
        capture: "gamelog-run1123-newworld-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 16; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
        ],
        digest: 0xdba9f8185b59ec20,
    },
    HeldOut {
        row: 40,
        capture: "gamelog-run1203-eastindies-lakota-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 19; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Sitting Bull",
        ],
        digest: 0x2996a3d30281b30f,
    },
    HeldOut {
        row: 60,
        capture: "gamelog-run1284-greatsahara-greek-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 5; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pericles",
        ],
        digest: 0xf48a448f02c0980a,
    },
    HeldOut {
        row: 80,
        capture: "gamelog-run1349-greatlakes-chinese-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 14; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Wu Di",
        ],
        digest: 0x9757262322138b86,
    },
    HeldOut {
        row: 100,
        capture: "gamelog-run1410-greatlakes-maya-information-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 1; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Ahmok",
        ],
        digest: 0xa742edf3f4748a61,
    },
    HeldOut {
        row: 120,
        capture: "gamelog-run346-islands-toughest-24k-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
        ],
        digest: 0x9a1298f644fbc845,
    },
    HeldOut {
        row: 140,
        capture: "gamelog-run915-eastindies-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
        ],
        digest: 0xafdc08ec613c25c1,
    },
];

/// **The second eight, as declared** (item 4462, before any take; DECISIONS
/// 145 §2): rows 10, 30, …, 150 of the same order, each the human (tribe 4,
/// slot 0) against the computers its lobby seats, `MAP_SIZE 2`, played as
/// the lobby stands (adding seats or a team is Ramon's):
///
/// | row | first capture | `MAP_STYLE` | seed | computer tribes | `DIFFICULTY` | ages |
/// |---|---|---|---|---|---|---|
/// | 10 | run1016 Lakota peace | 18 | 12345 | 19 | 3 | 8..7, `RUSH_RULES 10` |
/// | 30 | run1152 East Indies | 18 | 12345 | 15 | 5 | 5..5 |
/// | 50 | run1253 Great Sahara | 7 | 12345 | 7 | 5 | 3..3 |
/// | 70 | run1328 Great Lakes | 14 | 12345 | 15 | 5 | 2..2 |
/// | 90 | run139 East Indies | 18 | 12345 | 11 | 0 | 0..7 |
/// | 110 | run1482 East Indies melee | 18 | 12345 | 10, 13 | 0 | 7..7 |
/// | 130 | run651 East Indies all-tech | 18 | 12345 | 23 | 5 | 8..7 |
/// | 150 | run977 Great Sahara | 7 | 12345 | 10 | 4 | 0..7 |
///
/// Row 110 seats three players (`PLAYERS 2`), the one row of the sixteen
/// that does. Each is played to 6,000 frames with the human idle, as
/// `run1730 + k` for `HELD_OUT_SECOND[k]`.
#[cfg(test)]
pub(crate) const HELD_OUT_SECOND: [HeldOut; 8] = [
    HeldOut {
        row: 10,
        capture: "gamelog-run1016-lakota-peace-cover.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 10; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 19; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Sitting Bull",
        ],
        digest: 0x2dc0d92836db2607,
    },
    HeldOut {
        row: 30,
        capture: "gamelog-run1152-eastindies-japanese-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 15; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Shogun Takauji Ashikaga",
        ],
        digest: 0x4c9996d38f35b638,
    },
    HeldOut {
        row: 50,
        capture: "gamelog-run1253-greatsahara-egyptian-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 7; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pharaoh Ramesses II",
        ],
        digest: 0xf96cd391ec4ba84f,
    },
    HeldOut {
        row: 70,
        capture: "gamelog-run1328-greatlakes-japanese-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 15; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Shogun Takauji Ashikaga",
        ],
        digest: 0xcfc0c20cc95e7c1a,
    },
    HeldOut {
        row: 90,
        capture: "gamelog-run139-eastindies-makelist.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
        ],
        digest: 0x9391b199dcc55b5e,
    },
    HeldOut {
        row: 110,
        capture: "gamelog-run1482-eastindies-information-melee-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 10; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Napoleon",
            "flags 1; tribe 13; who 2; team 8; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
        ],
        digest: 0xfbf3f6e14ffc47b6,
    },
    HeldOut {
        row: 130,
        capture: "gamelog-run651-eastindies-persian-alltech-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 23; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Cyrus the Great",
        ],
        digest: 0x4e3334b9feb6c070,
    },
    HeldOut {
        row: 150,
        capture: "gamelog-run977-greatsahara-french-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 10; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Napoleon",
        ],
        digest: 0x04c04c23cd57f7c9,
    },
];

/// **The third eight, as declared** (item 4487, before any file is
/// recorded; DECISIONS 147 §2): rows 5, 25, …, 145 of the same order, each
/// the human (tribe 4, slot 0) against the one computer its lobby seats,
/// `MAP_SIZE 2`, played as the lobby stands (adding seats or a team is
/// Ramon's):
///
/// | row | first capture | `MAP_STYLE` | seed | computer tribe | `DIFFICULTY` | ages |
/// |---|---|---|---|---|---|---|
/// | 5 | run1004 Great Lakes | 14 | 12345 | 20 | 4 | 0..7 |
/// | 25 | run1128 Himalayas | 9 | 12345 | 11 | 0 | 0..7 |
/// | 45 | run1231 Great Sahara | 7 | 12345 | 9 | 5 | 1..1 |
/// | 65 | run1309 Great Sahara | 7 | 12345 | 2 | 5 | 4..4 |
/// | 85 | run1371 Great Lakes | 14 | 12345 | 2 | 5 | 5..5 |
/// | 105 | run1443 East Indies | 18 | 12345 | 6 | 4 | 6..6 |
/// | 125 | run595 Islands | 18 | 12345 | 10 | 5 | 0..7 |
/// | 145 | run964 Great Sahara | 7 | 12345 | 16 | 3 | 0..7 |
///
/// Each is played to 6,000 frames with the human idle, as `run1743 + k`
/// for `HELD_OUT_THIRD[k]`.
#[cfg(test)]
pub(crate) const HELD_OUT_THIRD: [HeldOut; 8] = [
    HeldOut {
        row: 5,
        capture: "gamelog-run1004-greatlakes-american-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 20; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Abraham Lincoln",
        ],
        digest: 0x9f4f508514de4337,
    },
    HeldOut {
        row: 25,
        capture: "gamelog-run1128-himalayas-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 9; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
        ],
        digest: 0x7858a61bf0e12f6e,
    },
    HeldOut {
        row: 45,
        capture: "gamelog-run1231-greatsahara-spanish-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 9; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Queen Isabella",
        ],
        digest: 0x690180601cb6e020,
    },
    HeldOut {
        row: 65,
        capture: "gamelog-run1309-greatsahara-inca-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 2; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
        ],
        digest: 0xa2409dbb3a7fa2c6,
    },
    HeldOut {
        row: 85,
        capture: "gamelog-run1371-greatlakes-inca-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 2; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
        ],
        digest: 0xb6f310c48daebaa2,
    },
    HeldOut {
        row: 105,
        capture: "gamelog-run1443-eastindies-roman-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 6; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Marcus Aurelius",
        ],
        digest: 0x0e4f4fbb1c93c256,
    },
    HeldOut {
        row: 125,
        capture: "gamelog-run595-islands-french-toughest-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 10; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Napoleon",
        ],
        digest: 0xe6130c5d377c62f6,
    },
    HeldOut {
        row: 145,
        capture: "gamelog-run964-greatsahara-korean-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 16; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Jinheung",
        ],
        digest: 0x3bee6b1c485bb51d,
    },
];

/// **The fourth eight, as declared** (item 4510, before any file is
/// recorded; DECISIONS 148 §2): rows 15, 35, …, 155 of the same order, each
/// the human (tribe 4, slot 0) against the one computer its lobby seats,
/// `MAP_SIZE 2`, played as the lobby stands (adding seats or a team is
/// Ramon's):
///
/// | row | first capture | `MAP_STYLE` | seed | computer tribe | `DIFFICULTY` | ages |
/// |---|---|---|---|---|---|---|
/// | 15 | run1118 Southwest Mesa | 10 | 12345 | 11 | 0 | 0..7 |
/// | 35 | run1193 Great Sahara | 7 | 12345 | 6 | 5 | 1..1 |
/// | 55 | run1272 East Indies | 18 | 12345 | 22 | 5 | 2..2 |
/// | 75 | run1339 Great Lakes | 14 | 12345 | 13 | 5 | 3..3 |
/// | 95 | run1400 East Indies | 18 | 12345 | 13 | 4 | 7..7 |
/// | 115 | run1525b Southwest Mesa | 10 | 12345 | 19 | 2 | 0..7 |
/// | 135 | run895 Great Sahara | 7 | 12345 | 0 | 2 | 0..7 |
/// | 155 | run988 Great Sahara | 7 | 12345 | 19 | 2 | 0..7 |
///
/// Each is played to 6,000 frames with the human idle, as `run1760 + k`
/// for `HELD_OUT_FOURTH[k]`.
#[cfg(test)]
pub(crate) const HELD_OUT_FOURTH: [HeldOut; 8] = [
    HeldOut {
        row: 15,
        capture: "gamelog-run1118-southwestmesa-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 10; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
        ],
        digest: 0xadc93c529561b286,
    },
    HeldOut {
        row: 35,
        capture: "gamelog-run1193-greatsahara-roman-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 6; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Marcus Aurelius",
        ],
        digest: 0xfc723da88040b447,
    },
    HeldOut {
        row: 55,
        capture: "gamelog-run1272-eastindies-dutch-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
        ],
        digest: 0x495da748ca8eca83,
    },
    HeldOut {
        row: 75,
        capture: "gamelog-run1339-greatlakes-russian-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 13; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
        ],
        digest: 0x818b52a4edfd1702,
    },
    HeldOut {
        row: 95,
        capture: "gamelog-run1400-eastindies-russian-information-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 13; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
        ],
        digest: 0xc31dd4fa7fcdbeaf,
    },
    HeldOut {
        row: 115,
        capture: "gamelog-run1525b-southwestmesa-lakota-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 10; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 19; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Sitting Bull",
        ],
        digest: 0xd56ba04094546c0f,
    },
    HeldOut {
        row: 135,
        capture: "gamelog-run895-greatsahara-aztec-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 0; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Moctezuma",
        ],
        digest: 0x898d6b50a323e659,
    },
    HeldOut {
        row: 155,
        capture: "gamelog-run988-greatsahara-lakota-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 1; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 19; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Sitting Bull",
        ],
        digest: 0x8cc04d2712f00d75,
    },
];

/// **The fifth declaration** (item 4527; DECISIONS 149 §3, 150 §2): rows
/// 3, 23, 43, 63, 83, 103, 123 and 143, each the page's block of its row's
/// lobby with [`HELD_OUT_FIFTH_SEATS`]'s seat and team. Played to 6,000
/// frames with the human idle, as `run1773 + k` for `HELD_OUT_FIFTH[k]`.
#[cfg(test)]
pub(crate) const HELD_OUT_FIFTH: [HeldOut; 8] = [
    HeldOut {
        row: 3,
        capture: "gamelog-run1000-greatsahara-german-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 12; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 0; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Emperor Acamapichtli",
        ],
        digest: 0x588ac47a0bfc1732,
    },
    HeldOut {
        row: 23,
        capture: "gamelog-run1126-atlanticseapower-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 20; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 1; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Pacal",
        ],
        digest: 0xf7a10a7a8581a213,
    },
    HeldOut {
        row: 43,
        capture: "gamelog-run1227-greatsahara-iroquois-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 18; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Seneca",
            "flags 1; tribe 2; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Emperor Manco Capac",
        ],
        digest: 0x1475a20a1109de13,
    },
    HeldOut {
        row: 63,
        capture: "gamelog-run1290-eastindies-iroquois-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 18; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Seneca",
            "flags 1; tribe 3; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; King Shaka",
        ],
        digest: 0xcb9cd01b62261c3a,
    },
    HeldOut {
        row: 83,
        capture: "gamelog-run1367-greatlakes-spanish-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 9; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Queen Isabella",
            "flags 1; tribe 5; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Pericles",
        ],
        digest: 0x95b9b6cbf08e8842,
    },
    HeldOut {
        row: 103,
        capture: "gamelog-run1430-eastindies-chinese-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 14; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Wu Di",
            "flags 1; tribe 6; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Julius Caesar",
        ],
        digest: 0x442cbecb1d8bf212,
    },
    HeldOut {
        row: 123,
        capture: "gamelog-run4-gunpowder-nubian-leaders9.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 289",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 7; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x5ed9c8b29ad4b6c0,
    },
    HeldOut {
        row: 143,
        capture: "gamelog-run960-greatsahara-japanese-diff1-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 15; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Shogun Takauji Ashikaga",
            "flags 1; tribe 8; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Suleiman the Magnificent",
        ],
        digest: 0xc5fb64925d2ada9f,
    },
];

/// A line's first parting: `(line, (state, ours, theirs))`, ours `None`
/// where the record is unemitted.
#[cfg(test)]
type First = (&'static str, (i32, Option<u32>, u32));

/// One score: the states compared, each line's agreeing states in
/// `CHECKSUM_LINES`' order, and the lines' first partings.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct Score {
    pub states: u32,
    pub agreed: [u32; 12],
    pub first: &'static [First],
    /// The first state our walk holds `Sim::game_over` on, if any.
    pub over: Option<i32>,
}

/// A held-out game's pins: its first score, as found and never re-pinned in
/// place, and the second column a later fix moves.
#[cfg(test)]
pub(crate) struct FirstScore {
    /// The last state compared, where the original ended the game before
    /// the file's closing package.
    pub last: Option<i32>,
    pub found: Score,
    pub moved: Option<Score>,
}

/// **The held-out scores**, `HELD_OUT[k]` played as `run1700 + k`: `None`
/// until the original has played it.
#[cfg(test)]
pub(crate) const SCORES: [Option<FirstScore>; 8] = [
    // run1700
    // row 0, the fuzz lobby (seed 424242), as found 2026-11-19: ten lines whole;
    // units 5,435 of 6,001, first parting state 2990; guys 5,998, first 3157.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                5435, 6001, 6001, 6001, 6001, 6001, 5998, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[
                ("units", (2990, Some(3067758760), 2623096745)),
                ("guys", (3157, Some(3930404420), 1713190284)),
            ],
            over: None,
        },
        // Moved by item 4435 (a transport's birth `form`, 0 not -1): units
        // 5,435 -> 5,998, first 2990 -> 3157 (the barge 1/15, born on 2990).
        // Moved by item 4439 (a passenger's figure lands with `last` on its
        // seat): units and guys 5,998 -> 6,001, whole; the game is whole.
        moved: Some(Score {
            states: 6001,
            agreed: [6001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1701
    // row 20, New World (seed 12345), as found 2026-11-19: ten lines whole;
    // units 5,073 of 6,001, first parting state 3694; guys 5,997, first 4180.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                5073, 6001, 6001, 6001, 6001, 6001, 5997, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[
                ("units", (3694, Some(1358059058), 1889097011)),
                ("guys", (4180, Some(797978321), 3921096337)),
            ],
            over: None,
        },
        // Moved by item 4435: units 5,073 -> 5,997, first 3694 -> 4180 (the
        // barge 1/14, born on 3694). Moved by item 4439: units and guys 5,997
        // -> 6,001, whole; the game is whole.
        moved: Some(Score {
            states: 6001,
            agreed: [6001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1702
    // row 40, East Indies at Medieval (seed 12345), as found 2026-11-19: the
    // original ended the game itself on 4973 (ours holds no `game_over` there);
    // seven lines whole; units 1,858 of 4,974, first 1858; groups 1,843, first
    // 711; guys 4,824, first 2444; cities 4,967, first 4127; world 4,859, first
    // 4859.
    Some(FirstScore {
        last: Some(4973),
        found: Score {
            states: 4974,
            agreed: [
                1858, 4974, 4974, 4974, 4974, 1843, 4824, 4974, 4967, 4974, 4974, 4859,
            ],
            first: &[
                ("units", (1858, Some(2347968956), 4143655355)),
                ("groups", (711, Some(3431986133), 1658910664)),
                ("guys", (2444, Some(4226756071), 1757622212)),
                ("cities", (4127, Some(3606914667), 2610767417)),
                ("world", (4859, Some(155879679), 1707773025)),
            ],
            over: None,
        },
        // Moved by origin/main at 0b34ad2ac (merged into item 4413's branch): groups
        // 1,843 -> 4,964, its first parting 711 -> 1854. Moved by item 4439:
        // guys 4,824 -> 4,876, first 2444 -> 2487.
        // Moved by item 4443 (the units line folds `cavarch_o` -2): units
        // 1,858 -> 2,487, first 1858 -> 2487. On 1858 (our walk) the
        // fire-on-the-move 1/32 (type 156) is the one unit idle at -2.
        // Moved by item 4449 (`set_new_location(…, 1)` copies each figure's
        // point into `last`): guys 4,876 -> 4,870, a named fall past its
        // first parting, which stays on 2487.
        // Moved by item 4450 (`City::calc_gather`'s bytes kept to the
        // reassembly, a finished granary's written at `Build::activate`):
        // cities 4,967 -> 4,974, whole.
        // Moved by item 4453 (a push after the pushed unit's walk leaves
        // `guy_flags & 2`): guys 4,870 -> 4,949, its first parting on 2487.
        // Moved by item 4467 (the guys line's inside arm is chosen at the
        // unit's own `process`): guys 4,949 -> 4,961, first 2487 -> 3107;
        // units stands on 2487, its sum there moved.
        // Moved by item 4460 (a trackless crew figure's `des` is guy 0's body
        // point, `Guy::set_new_location`'s crew loop): guys
        // 4,961 -> 4,965, first 3107 -> 3190.
        // Moved by item 4473 (`Army::add_unit`'s push runs `equals_group`'s
        // normalize and `get_num` on the last slot): groups 4,964 -> 4,974,
        // whole. No ranges take of this row; the leaf is row 60's.
        // Moved by item 4480 (a `DETECT` building lights `seen3` over its
        // whole disc, `Object::init`'s `has_objmask(0x2000000)` taken for a
        // building too): world 4,859 -> 4,974, whole (no ranges
        // take of this row; measured, not read).
        // Moved by item 4470 (`cast_transport` turns the boat with
        // `Unit::set_angle(…, 1)` whole, so its figure's `last_angle` is the
        // caster's): guys
        // 4,965 -> 4,974, whole. No ranges take of this row.
        // Moved by item 4511 (a unit host's `inside_down` chain is the order
        // of entry, `Object::insert_inside` appending at the bottom:
        // run1752, state 3359, units range 3707, record 127, who=1's
        // Freighter `1/135` holding `1/127`, `1/128`, `1/129`, `1/127`'s
        // `inside_down` ours -1, theirs 128): units 2,487 -> 4,974, whole.
        moved: Some(Score {
            states: 4974,
            agreed: [
                4974, 4974, 4974, 4974, 4974, 4974, 4974, 4974, 4974, 4974, 4974, 4974,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1703
    // row 60, Great Sahara at Gunpowder (seed 12345), as found 2026-11-19: the
    // original ended the game itself on 4074 (ours holds no `game_over` there);
    // five lines whole; units 1,055 of 4,075, first 1055; builds 4,073, first 4019;
    // groups 3,863, first 3598; guys 3,958, first 2014; leaders 4,068, first 969;
    // cities 4,066, first 2253; world 3,984, first 3984.
    Some(FirstScore {
        last: Some(4074),
        found: Score {
            states: 4075,
            agreed: [
                1055, 4073, 4075, 4075, 4075, 3863, 3958, 4068, 4066, 4075, 4075, 3984,
            ],
            first: &[
                ("units", (1055, Some(2835614280), 2603158087)),
                ("builds", (4019, Some(202745570), 1178445602)),
                ("groups", (3598, Some(3778361523), 962934390)),
                ("guys", (2014, Some(4240840485), 61413159)),
                ("leaders", (969, Some(2042929290), 243376476)),
                ("cities", (2253, Some(2126061725), 1479221375)),
                ("world", (3984, Some(402934873), 4267790267)),
            ],
            over: None,
        },
        // Moved by item 4444 (the caps' republic term read every frame,
        // run1722): leaders 4,068 -> 4,075, whole -- who=1's seven
        // `resource_cap` words ours 2400, theirs 3200 on 969, its republic
        // taken on 968. The game's first parting 969 -> 1055 (units,
        // `cavarch_o`, item 4443's leaf).
        // Moved by item 4443 (the units line folds `cavarch_o` -2): units
        // 1,055 -> 3,662, first 1055 -> 1561. On 1055 (our walk) the
        // fire-on-the-move 1/21 (type 139) is the one unit idle at -2.
        // Moved by item 4447 (an empty building at its ceiling ejects,
        // run1722): builds 4,073 -> 4,075, whole -- the human's city
        // `0/2000`'s `build_masks` on 4019 ours 4144, theirs 20528
        // (`0x4000`, set by `take_damage`'s `eject_contents(1, -1, 0, 1)`
        // with no garrison to read).
        // Moved by item 4448 (`detect_unit_collision`'s guard arm runs
        // `update_action` on the blocker): units 3,662 -> 3,672, first
        // 1561 -> 2014 -- a bumped guard's `dest_angle` takes its turn.
        // Moved by item 4450 (run1722): cities 4,066 -> 4,075, whole --
        // who=1's city 0 `granary` ours 50, theirs 20 on 2253
        // (`City::calc_gather`'s byte kept to the reassembly on 2256), and
        // 20 on 1713 (`Build::activate` writes it at once).
        // Moved by item 4453 (a push after the pushed unit's walk leaves
        // `guy_flags & 2`; 4450a's gaia animal `8/2` on 2014, 16 ours, 18
        // theirs): units 3,662 -> 3,714; guys 3,958 -> 4,010, first 2014 -> 2107.
        // On item 4448's tree, beside its guard arm: units 3,672 -> 3,724, first
        // 2014 -> 2107.
        // Moved by item 4460 (a trackless crew figure's `des` is guy 0's body
        // point, `Guy::set_new_location`'s crew loop): units
        // 3,724 -> 3,788, first 2107 -> 3757; guys 4,010 -> 4,075, whole. On
        // 2107, run1722's units range 1429 and guys range 399, record 40 (the
        // Caravan 1/40, TI 59, pushed (-2, -2) on 2106), its first crew
        // figure's `des_x` read ours 37942, theirs 37944 (`des_y` 19990, 19992).
        // Moved by item 4473 (`Army::add_unit`'s push runs `equals_group`'s
        // normalize and `get_num` on the last slot): groups 3,863 -> 4,075,
        // whole. On 3598 who=1's army 1 pushes `1/169` into slot 67 while
        // slot 68 is the last and empty: run1722's groups range 92, record 68,
        // `ox`/`oy` ours (33720, 15048), theirs (0, 0).
        // Moved by item 4476 (`cavarch_uid` is carried, written only on a
        // find and kept past a dropped target): units 3,788 -> 4,075, whole.
        // On 3757 the Dragoon `1/21` (TI 189, land) drops its target `0/11`
        // (`cavarch_o` 11 -> -1, `cavarch_who` 0 -> -1 on both sides):
        // run1722's units range 788, record 21, `cavarch_uid` ours 0,
        // theirs 18.
        // Moved by item 4480 (a `DETECT` building lights `seen3` over its
        // whole disc, `Object::init`'s `has_objmask(0x2000000)` taken for a
        // building too): world 3,984 -> 4,075, whole; the game is
        // whole. On 3984 who=1's Observation Post `1/59` (type 108, LOS 9) at
        // fog cell (91, 79) lights its disc: run1722's world range 3627,
        // `seen3`, 433 bytes ours 0x00, theirs 0x02, x 80..102, y 68..90.
        moved: Some(Score {
            states: 4075,
            agreed: [4075; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1704
    // row 80, Great Lakes at Enlightenment (seed 12345), as found 2026-11-19: the
    // original ended the game itself on 3836 (ours holds no `game_over` there);
    // eight lines whole; units 2,239 of 3,837, first 2239; builds 3,736, first
    // 2376; groups 854, first 854; world 0, first parting on state 0.
    Some(FirstScore {
        last: Some(3836),
        found: Score {
            states: 3837,
            agreed: [
                2239, 3736, 3837, 3837, 3837, 854, 3837, 3837, 3837, 3837, 3837, 0,
            ],
            first: &[
                ("units", (2239, Some(3211665055), 2108038814)),
                ("builds", (2376, Some(2962723024), 945131824)),
                ("groups", (854, Some(3368547131), 1595471662)),
                ("world", (0, Some(3924883285), 3379296129)),
            ],
            over: None,
        },
        // Moved by origin/main at 0b34ad2ac: groups 854 -> 3,837, whole.
        // Moved by item 4436 (run1720's ranges): world 0 -> 3,837, whole --
        // state 0's tile masks, eleven tiles of bit 0x4, the Chinese Town
        // 1/2000's third behind-ring, now marked at its start.
        // Moved by item 4443 (the units line folds `cavarch_o` -2): units
        // 2,239 -> 3,835, first 2239 -> 2367. On 2239, run1720's units range
        // 3003, record 86 (1/86, type 140), `cavarch_o` read ours -1, theirs -2.
        // Moved by item 4448 (`detect_unit_collision`'s guard arm runs
        // `update_action` on the blocker): units 3,835 -> 3,837, whole. On
        // 2367, run1720's units range 2407, record 73 (the Fusiliers 1/73,
        // type 136), `dest_angle` read ours 0xa715.., theirs 0xb5b5...
        // Moved by item 4455 (`check_orphaned_buildings` marks a site with
        // no builder and no recruit, `build_masks |= 0x2000`): builds 3,736
        // -> 3,837, whole, and the game with it. On 2376, run1720's builds
        // range 1883, record 2036 (the computer's site 1/2036, never
        // started), `build_masks` read ours 0, theirs 0x2000.
        moved: Some(Score {
            states: 3837,
            agreed: [
                3837, 3837, 3837, 3837, 3837, 3837, 3837, 3837, 3837, 3837, 3837, 3837,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1705
    // row 100, Great Lakes at Information (seed 12345), as found 2026-11-19: the
    // original ended the game itself on 3330 (ours holds no `game_over` there);
    // five lines whole; units 1,611 of 3,331, first 1611; builds 2,230, first 1976;
    // ammo 3,172, first 2618; deaths 2,756, first 2756; groups 2,400, first 2400;
    // guys 2,895, first 2646; world 134, first 134.
    Some(FirstScore {
        last: Some(3330),
        found: Score {
            states: 3331,
            agreed: [
                1611, 2230, 3331, 3172, 2756, 2400, 2895, 3331, 3331, 3331, 3331, 134,
            ],
            first: &[
                ("units", (1611, Some(1862838836), 884976179)),
                ("builds", (1976, Some(3652536594), 4264774034)),
                ("ammo", (2618, Some(1076236747), 891350609)),
                ("deaths", (2756, Some(1136466598), 3621657254)),
                ("groups", (2400, Some(1692465100), 225246143)),
                ("guys", (2646, Some(1999790736), 3081855676)),
                ("world", (134, Some(3348711314), 341395346)),
            ],
            over: None,
        },
        // Moved by origin/main at 0b34ad2ac: groups 2,400 -> 3,331, whole; guys
        // 2,895 -> 3,316, its first parting unmoved.
        // Moved by item 4441 (run1721's ranges): world 134 -> 2,618 -- state
        // 134's tile masks, `BAD_PATH` on (211, 108) ours and (208, 111)
        // theirs around the computer's University 1/2006, now masked column
        // by column as `BuildType::mask_me` walks it; world parts next on 2618.
        // Moved by item 4443 (the units line folds `cavarch_o` -2): units
        // 1,611 -> 2,696, first 1611 -> 1793. On 1611, run1721's units range
        // 1170, record 31 (1/31, type 170), `cavarch_o` read ours -1, theirs -2.
        // Moved by item 4448 (`detect_unit_collision`'s guard arm runs
        // `update_action` on the blocker): units 2,696 -> 2,697, first
        // 1793 -> 2587. On 1793, run1721's units range 1581, record 43 (the
        // Assault Infantry 1/43, type 104), `dest_angle` read ours
        // 0xc000.., theirs 0xcbf2...
        // Moved by item 4449 (`set_new_location(…, 1)` copies each figure's
        // point into `last`): guys 3,316 -> 3,308, a named fall past its
        // first parting, which stays on 2646.
        // Moved by item 4455 (`check_orphaned_buildings` marks a site with
        // no builder and no recruit, `build_masks |= 0x2000`): builds 2,230
        // -> 2,588, first 1976 -> 2588. On 1976, run1721's builds range
        // 1451, record 2027 (the computer's site 1/2027, never started),
        // `build_masks` read ours 0, theirs 0x2000.
        // Moved by item 4459 (the units line walks `AirAttackGroundOrder`'s
        // five ranges): units 2,697 -> 2,728, first 2587 -> 2646. On 2587,
        // run1721's units range 2809, record 84 (the missile 1/84, TI 316,
        // laid in its silo): ours walked `guys.length` 01 00 00 00 after the
        // order's node byte, theirs the order's flags byte 04.
        // Moved by item 4465 (a hangar's `launching` walks its pointer from
        // the first launch and its `SimpleArray<int>`; a nuke's strike
        // writes the silo's own `visible` 0xff and relights its fog):
        // builds 2,588 -> 3,331, whole, and world 2,618 -> 3,331, whole. On
        // 2588, run1721's builds range 1270, record 2022 (the silo 1/2022):
        // ours walked the next `must_walk` 01, theirs `launching.length`
        // 01 00 00 00, then size 4, increment -1, flags 0 and [84]. On 2618,
        // range 1268, record 2022, `visible` read ours 0, theirs 0xff.
        // Moved by item 4468 (the nuke strike's round keeps
        // `calc_nuke_spline`'s spline and the ammo line walks its
        // `SplineData`): ammo 3,172 -> 3,291, first 2618 -> 3210. On 2618,
        // run1721's ammo range 1, record 0, byte 75, `traj` read ours 1,
        // theirs 2; theirs walks `has_path` 01 and the spline's 278 ranges
        // after it (header, 12 control points, 17 weights, 16 knots, no
        // weights, 121 points and 121 normals, `total_spline_length`
        // 0x4765a7a2), ours none. Ammo parts next on 3210, ours refused.
        // Moved by item 4460 (a trackless crew figure's `des` is guy 0's body
        // point, `Guy::set_new_location`'s crew loop): units
        // 2,728 -> 2,743, first 2646 -> 2743; guys 3,308 -> 3,323, first 2646
        // -> 2744.
        // Moved by item 4474 (the units line walks `AirPatrolOrder`'s own
        // ranges; an airbase exit turns through `Unit::set_angle`): units
        // 2,743 -> 2,977, first 2743 -> 2758; guys 3,323 -> 3,331, whole. On
        // 2743, run1721's units range 2939, record 91 (the Jet Fighter 1/91,
        // TI 295, handed a patrol on 2742): ours walked `guys.length`
        // 01 00 00 00 after the order's node, theirs the order's flags 00,
        // `waypoint` 0, `x_pos` (1, 1, -1, 0, [3168]), `y_pos` (1, 1, -1, 0,
        // [30816]), flags again and the `AirOrder` row. On 2744, units range
        // 2930, record 91, `unit_masks` read ours 0x40000, theirs 0x40002
        // (`mirror`), and guys range 760, record 91, `last_angle` ours
        // 0x55555555, theirs 0.
        // Moved by item 4478 (the nuke's ring strikes its units in
        // `Objects::find_units`' order): deaths 2,756 -> 3,331, whole. On
        // 2756, run1721's deaths ranges 1 and 3, records 0 and 1: the two
        // Citizens (TI 50) the ring killed on 2755, theirs `0/11` at
        // (2712, 31896) then `0/3` at (3384, 31992), the circle walk's
        // order; ours held them swapped, `x` ours 0x0d38, theirs 0x0a98 at
        // byte 8 of record 0, `cur_anim` 0x13 and 0x14 in slot order on both.
        // Moved by item 4491 (the units line walks `StrafeOrder`'s own
        // ranges): units 2,977 -> 3,331, whole. On 2758, run1721's units
        // range 2907, record 91 (the Jet Fighter 1/91, TI 295, handed a
        // strafe on 2757 over its patrol): ours walked the patrol's
        // `order.type` 11 00 00 00 after the strafe's node, theirs the
        // strafe's flags 00, its target (2000, 0, uid 0), `def` (-1, -1)
        // with `mandatory` 1 and `new_ord` 1, flags again, the `AirOrder`
        // row (2026, 1, 0x640) and `xx`, `yy` (3168, 30816).
        // Moved by item 4495 (a round's `Spline` comes off
        // `Recycler<Spline>` with its arrays' sizes, and the ammo line walks
        // `calc_from_dir`'s spline): ammo 3,291 -> 3,312, first 3210 ->
        // 3312. On 3210, run1721's ammo ranges 3 to 54, record 1: the Jet
        // Fighter 1/91's missile on 0/2000 (slot 1, `traj` 2), ours refused
        // the line, theirs walked `has_path` 01 and its `SplineData`:
        // degree 2, depth 15, ratio 4.0, three control points in 16, six
        // knots `0 0 0 1 1 1` in 16, thirteen points and normals in 128 --
        // the sizes of the nuke's `Spline` of 2617, popped again.
        // Moved by item 4497 (a bomb's round carries its pool slot's last
        // `accuracy`): ammo 3,312 -> 3,331, whole; the row is whole. On
        // 3312, run1721's ammo range 53, record 2: the Strategic Bomber
        // 1/83 (TI 305, air)'s bomb on 0/2000 dropped on 3311 into slot 2,
        // `accuracy` ours 0 (`00 00`), theirs 260 (`04 01`), what the
        // slot's last round left; on 3313 record 1's, ours 0, theirs 300.
        moved: Some(Score {
            states: 3331,
            agreed: [
                3331, 3331, 3331, 3331, 3331, 3331, 3331, 3331, 3331, 3331, 3331, 3331,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1706
    // row 120, Islands (seed 12345), as found 2026-11-19 on the tree merged with
    // origin/main at 0b34ad2ac: ten lines whole to 6000; units 4,815 of 6,001,
    // first 2694; guys 5,998, first 3250.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                4815, 6001, 6001, 6001, 6001, 6001, 5998, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[
                ("units", (2694, Some(1165909129), 10705802)),
                ("guys", (3250, Some(2633326924), 47538376)),
            ],
            over: None,
        },
        // Moved by item 4435: units 4,815 -> 5,861, first 2694 -> 3250. On
        // 2694, run1716's units range 521, the barge 1/15's `form` (+0xaa),
        // read ours -1, theirs 0. Moved by item 4439: units 5,861 -> 5,864,
        // first 3250 -> 5864; guys 5,998 -> 6,001, whole. On 3250, run1716's
        // units range 159, the scout 1/0's figure, `last_x`, `last_y`,
        // `last_z`, `last_angle` read ours 30849, 41470, -37, -1553072128,
        // theirs 19080, 39768, -30, -664928256. Moved by item 4443 (the units
        // line folds `cavarch_o` -2): units 5,864 -> 6,001, whole; the game is
        // whole. On 5864, run1716's units range 1139, record 35 (the MLRS
        // 1/35, type 273), `cavarch_o` read ours -1, theirs -2.
        moved: Some(Score {
            states: 6001,
            agreed: [6001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1707
    // row 140, East Indies at difficulty 4 (seed 12345), as found 2026-11-19 on the
    // tree at 1e94d6275 (the drain's gate): nine lines whole to 6000; units 1,568
    // of 6,001, first 1568; guys 5,994, first 3081; leaders 6,000, first parting on
    // state 0.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                1568, 6001, 6001, 6001, 6001, 6001, 5994, 6000, 6001, 6001, 6001, 6001,
            ],
            first: &[
                ("units", (1568, Some(3165276990), 354175805)),
                ("guys", (3081, Some(2868511280), 3461022379)),
                ("leaders", (0, Some(3890907082), 2955970510)),
            ],
            over: None,
        },
        // Moved by item 4439: guys 5,994 -> 6,000, first 3081 -> 4026.
        // Moved by item 4443 (the units line folds `cavarch_o` -2): units
        // 1,568 -> 5,999, first 1568 -> 3937. On 1568 (our walk) the
        // fire-on-the-move 1/2 (type 12) is the one unit idle at -2.
        // Moved by item 4457 (the Dutch free Commerce's `gain_tech` tail):
        // leaders 6,000 -> 6,001, whole. run1725's setup set, range 128,
        // record 1, `leader_flags` byte 3: ours 0x0b, theirs 0x0f.
        // Moved by item 4464 (`myarmor` is `Unit::update_armor`'s cache):
        // units 5,999 -> 6,000, first 3937 -> 4026. run1725's 3937, range
        // 173, record 1 (who=1's Armed Merchant), `myarmor` ours 2, theirs 1.
        // Moved by item 4467 (the guys line's inside arm is chosen at the
        // unit's own `process`): units and guys 6,000 -> 6,001, whole; the
        // row is whole. run1725's 4026, units range 163 and guys range 52,
        // record 0 (who=1's `1/0`, TI 69, boarding), `last_z` ours -30,
        // theirs -33.
        moved: Some(Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        }),
    }),
];

/// **Parity held out, N of 8** (DECISIONS 144 §2): the games whole on every
/// line and state, and the games taken. Item 4455: 3 -> 4, row 80 whole
/// (`build_masks & 0x2000` on its site 1/2036). Item 4467: 4 -> 5, row 140
/// whole (a boarder's `last_z` on 4026). Item 4480: 5 -> 6, row 60 whole
/// (a `DETECT` building's `seen3`, the Observation Post `1/59` on 3984).
/// Item 4497: 6 -> 7, row 100 whole (a bomb's round carries its pool
/// slot's last `accuracy`, the Strategic Bomber `1/83` on 3312). Item
/// 4511: 7 -> 8, row 40 whole (units 2,487 -> 4,974: a unit host's
/// `inside_down` chain is the order of entry; no ranges take of row 40, so
/// its value diff is run1752's Freighter `1/135` on 3359).
#[cfg(test)]
pub(crate) const HELD_OUT_LINE: (usize, usize) = (8, 8);

/// **The second battery's scores**, `HELD_OUT_SECOND[k]` played as
/// `run1730 + k` (item 4462): `None` until the original has played it. The
/// found column is pinned once and never re-pinned; it is the estimate
/// (DECISIONS 145 §2).
#[cfg(test)]
pub(crate) const SCORES_SECOND: [Option<FirstScore>; 8] = [
    // run1730
    // row 10, as found 2026-11-20: 4 lines whole; units 2,496 of 6,001, first 1747; builds 537
    // of 6,001, first 537; ammo 5,591 of 6,001, first 4542; deaths 5,350 of 6,001, first 4686;
    // groups 3,066 of 6,001, first 3066; guys 5,932 of 6,001, first 1747; leaders 3,976 of
    // 6,001, first 1576; world 537 of 6,001, first 537.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                2496, 537, 6001, 5591, 5350, 3066, 5932, 3976, 6001, 6001, 6001, 537,
            ],
            first: &[
                ("units", (1747, Some(1368369504), 1685366186)),
                ("builds", (537, Some(1374294361), 1810502041)),
                ("ammo", (4542, Some(2344817575), 281265979)),
                ("deaths", (4686, Some(4192616794), 999637338)),
                ("groups", (3066, Some(2106809472), 4177681537)),
                ("guys", (1747, Some(978400498), 3434034420)),
                ("leaders", (1576, Some(2345254394), 1305656828)),
                ("world", (537, Some(993370751), 2782374025)),
            ],
            over: None,
        },
        // Moved by item 4467 (the guys line's inside arm is chosen at the
        // unit's own `process`): guys 5,932 -> 5,942, first 1747 -> 2449;
        // units stands on 1747, its sum there moved.
        // Moved by item 4468 (a nuke strike's round keeps
        // `calc_nuke_spline`'s spline and the ammo line walks its
        // `SplineData`): ammo 5,591 -> 5,907, first 4542 -> 5135, ours
        // refused there. No ranges are on disk for run1730: on 4542 ours'
        // ammo sum was 2344817575 and is now theirs' 281265979.
        // Moved by item 4460 (a trackless crew figure's `des` is guy 0's body
        // point, `Guy::set_new_location`'s crew loop): guys
        // 5,942 -> 5,963, first on 2449.
        // Moved by item 4474 (`AirPatrolOrder`'s ranges walked; an airbase
        // exit turns through `Unit::set_angle`): units 2,496 -> 2,712, first
        // on 1747; guys 5,963 -> 5,990, first on 2449.
        // Moved by item 4478 (the nuke's ring strikes its units in
        // `Objects::find_units`' order): deaths 5,350 -> 6,001, whole. No
        // ranges are on disk for run1730: on 4686 ours' deaths sum was
        // 4192616794 and is now theirs' 999637338.
        // Moved by item 4477 (the farmer's turn east is `Unit::set_angle`
        // whole, so a leader's reversal toggles its group's `facing`):
        // groups 3,066 -> 6,001, whole; units 2,712 -> 3,783, first on 1747.
        // Moved by item 4480 (a `DETECT` building lights `seen3`): world
        // 537 -> 5,995, its first parting 537 -> 2365.
        // Moved by item 4470 (`cast_transport` turns the boat with
        // `Unit::set_angle(…, 1)` whole, so its figure's `last_angle` is the
        // caster's): units
        // 3,783 -> 3,785, first on 1747; guys 5,990 -> 5,997, first
        // 2449 -> 4880. No ranges take of this row.
        // Moved by item 4491 (`StrafeOrder`'s ranges walked): units
        // 3,785 -> 3,914, first on 1747. No ranges take of this row.
        // Moved by item 4495 (`calc_from_dir`'s spline walked, its sizes
        // the recycled `Spline`'s): ammo 5,907 -> 5,924, first 5135 ->
        // 5148, ours refused there. No ranges take of this row.
        // Moved by item 4497 (a bomb's round carries its pool slot's last
        // `accuracy`): ammo 5,924 -> 5,962, first 5148 -> 5178, ours
        // refused there. No ranges take of this row.
        // Moved by item 4499 (`reg_xport_peasants` is indexed without a
        // bound, so a rider bound for a sea region counts in
        // `reg_gatherers`): leaders
        // 3,976 -> 5,801, first 1576 -> 3976. No ranges take of this row.
        // Moved by item 4483 (an AIRDEFENSE-line building finishes with
        // `job_counter` `0x40000000`, `Wall::activate@0063e4b0:54`): builds
        // 537 -> 6,001, whole. run1739, the ranges take: on 537 builds range
        // 746, the SAM `1/2012`'s `job_counter`, ours 0, theirs 1073741824.
        // Moved by item 4511 (a unit host's `inside_down` chain is the order
        // of entry, `Object::insert_inside` appending at the bottom:
        // run1752, state 3359, units range 3707, record 127, who=1's
        // Freighter `1/135` holding `1/127`, `1/128`, `1/129`, `1/127`'s
        // `inside_down` ours -1, theirs 128): units 3,914 -> 5,664, first
        // 1747 -> 3771.
        // Moved by item 4504 (`CollCheck::move_unit@00682ad0`'s one-block
        // form returns on a null block: run1739, state 2365, world range
        // 6920, record 3039 `block.present`, ours 1, theirs 0, who=1's
        // `1/43` stepping (632, 813) -> (633, 814) inside the freed cell
        // (39, 50)): world 5,995 -> 6,001, whole.
        // Moved by item 4514 (`unit_masks` carries the attrition period's
        // `0x80` and the peace arm's `0x400000`,
        // `Unit::process_attrition@005e11a0`: run1739, state 3771, units
        // range 467, record 6, who=1's `1/6` (TI 50) on who=0's ground at
        // peace, ours 0x840008, theirs 0xc40088): units 5,664 -> 5,792,
        // first 3771 -> 4880.
        // Moved by item 4508 (a computer's bomber searches round itself,
        // `find_new_bomber_target`'s `unit_masks & 0x40000` head), measured
        // on the tree merged with 4514: units 5,792 -> 5,979, first on 4880,
        // its sums unchanged. No ranges take of this row names which states
        // went whole.
        // Moved by item 4516 (a citizen whose action is `CAST_SPELL` or
        // `BOARD_SHIP` is an `xport` peasant, `Leader::plan_strategy@006b9620`
        // `6bae19`: run1739, state 3976, leaders range 129, record 1,
        // `xport_peasants`, ours 2, theirs 3, who=1's Citizen `1/97` (TI 50)
        // holding `[CAST_SPELL, MOVE_TO]` on 3975): leaders 5,801 -> 6,001,
        // whole.
        // Moved by item 4522 (two Helicopters set apart turn through
        // `Unit::set_new_location(x, y, 1, 1)`'s `Guy::set_angle(guy 0,
        // +0x50, 1)`, which leaves `dest_angle` and snaps `last_angle`:
        // run1739, state 4880, who=1's Attack Helicopter `1/140` (TI 311),
        // units range 7447 `dest_angle` ours 555024384, theirs -1956511744,
        // guys range 1030 `last_angle` ours 610064529, theirs 555024384):
        // units 5,979 -> 6,001 and guys 5,997 -> 6,001, whole.
        // Moved by item 4523 (a falling aircraft's round is the ammo line's
        // record: `Ammo::init_crash@0067b800`'s `rolling`, bank pair and
        // `start_roll_angle`, and `+0x58` rewritten on every drift by
        // `Ammo::inc_time`'s crash arm: run1739, state 5178, ammo record 0,
        // who=1's Jet Fighter `1/114` (TI 295) shot down on `AIR_PATROL`,
        // ours no line, theirs 3 ranges, `dx` 0x42ba5e0d where ours' birth
        // value 0x42b8749b stood): ammo 5,962 -> 6,001, whole; the row is
        // whole.
        moved: Some(Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1731
    // row 30, as found 2026-11-20, ended by the original on 4547: 8 lines whole; units 2,334 of
    // 4,548, first 2334; guys 4,519 of 4,548, first 2334; leaders 3,748 of 4,548, first 1776;
    // world 4,423 of 4,548, first 1662.
    Some(FirstScore {
        last: Some(4547),
        found: Score {
            states: 4548,
            agreed: [
                2334, 4548, 4548, 4548, 4548, 4548, 4519, 3748, 4548, 4548, 4548, 4423,
            ],
            first: &[
                ("units", (2334, Some(1174910604), 994488935)),
                ("guys", (2334, Some(700966203), 3856065750)),
                ("leaders", (1776, Some(740584264), 2366335817)),
                ("world", (1662, Some(3453374911), 2282901965)),
            ],
            over: None,
        },
        // Moved by item 4467 (the guys line's inside arm is chosen at the
        // unit's own `process`): guys 4,519 -> 4,525; units and guys stand
        // on 2334, their sums there moved.
        // Moved by item 4460 (a trackless crew figure's `des` is guy 0's body
        // point, `Guy::set_new_location`'s crew loop): guys
        // 4,525 -> 4,542, first on 2334.
        // Moved by item 4470 (`cast_transport` turns the boat with
        // `Unit::set_angle(…, 1)` whole, so its figure's `last_angle` is the
        // caster's): guys
        // 4,542 -> 4,548, whole; units stands on 2334, its sum there moved.
        // Moved by item 4499 (`reg_xport_peasants` is indexed without a
        // bound, so a rider bound for a sea region counts in
        // `reg_gatherers`): leaders
        // 3,748 -> 4,548, whole. No ranges take of this row.
        // Moved by item 4511 (a unit host's `inside_down` chain is the order
        // of entry, `Object::insert_inside` appending at the bottom:
        // run1752, state 3359, units range 3707, record 127, who=1's
        // Freighter `1/135` holding `1/127`, `1/128`, `1/129`, `1/127`'s
        // `inside_down` ours -1, theirs 128): units 2,334 -> 4,114, first
        // 2334 -> 3184.
        // Moved by item 4509 (a seated squad member lights its disc on a
        // fog-cell crossing, `Unit::set_new_location@005f8d20`'s `+0x174`
        // arm: run1755, state 1662, world range 3625 `seen`, fog cells
        // (94, 87) to (97, 91), ours 0x00, theirs 0x02, who=1's decoy
        // member `1/37` (TI 100) seated 144 east of its captain `1/36`):
        // world 4,423 -> 4,495, first 1662 -> 3791.
        // Moved by item 4530 (a boat that dies into its oil platform heads
        // its cell once more, `Object::remove_from_inside@006480f0`'s
        // `add_to_world` before `Object::close`'s `remove_from_world`:
        // run1755, state 3184, units range 4108, record 121, who=1's
        // Freighter `1/121` (TI 322) over `1/90`, `up_who` ours -1,
        // theirs 1): units 4,114 -> 4,530, first 3184 -> 3813.
        // Moved by item 4532 (a unit that boards in its own think still
        // takes `Guy::process`'s sixty-fourth-frame repaint, `Unit::process`
        // testing `inside_up` before the think: run1755, state 3791, world
        // range 7413, record 3280 `block.body`, who=1's Anti-Aircraft Gun
        // `1/114` (TI 281) casting its Freighter `1/152` on its phase frame,
        // byte 22 ours 0x00, theirs 0xe0): world 4,495 -> 4,548, whole;
        // units 4,530 -> 4,548, whole. The row is whole.
        moved: Some(Score {
            states: 4548,
            agreed: [
                4548, 4548, 4548, 4548, 4548, 4548, 4548, 4548, 4548, 4548, 4548, 4548,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1732
    // row 50, as found 2026-11-20, ended by the original on 4454: 11 lines whole; groups 4,415
    // of 4,455, first 3352.
    Some(FirstScore {
        last: Some(4454),
        found: Score {
            states: 4455,
            agreed: [
                4455, 4455, 4455, 4455, 4455, 4415, 4455, 4455, 4455, 4455, 4455, 4455,
            ],
            first: &[("groups", (3352, Some(4005438802), 229385035))],
            over: None,
        },
        // Moved by item 4473 (`Army::add_unit`'s push runs `equals_group`'s
        // normalize and `get_num` on the last slot): groups
        // 4,415 -> 4,455; the row is whole. No ranges take of this row.
        moved: Some(Score {
            states: 4455,
            agreed: [
                4455, 4455, 4455, 4455, 4455, 4455, 4455, 4455, 4455, 4455, 4455, 4455,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1733
    // row 70, as found 2026-11-20, ended by the original on 5140: 11 lines whole; world 5,054
    // of 5,141, first 5054.
    Some(FirstScore {
        last: Some(5140),
        found: Score {
            states: 5141,
            agreed: [
                5141, 5141, 5141, 5141, 5141, 5141, 5141, 5141, 5141, 5141, 5141, 5054,
            ],
            first: &[("world", (5054, Some(2368706929), 2281807025))],
            over: None,
        },
        // Moved by item 4480 (a `DETECT` building lights `seen3`): world
        // 5,054 -> 5,141, whole; the game is whole (no ranges take of this
        // row; measured, not read).
        moved: Some(Score {
            states: 5141,
            agreed: [5141; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1734
    // row 90, as found 2026-11-20: 10 lines whole; units 6,000 of 6,001, first 4021; guys 6,000
    // of 6,001, first 4021.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6000, 6001, 6001, 6001, 6001, 6001, 6000, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[
                ("units", (4021, Some(1032385785), 3868390707)),
                ("guys", (4021, Some(1818783002), 2641849684)),
            ],
            over: None,
        },
        // Moved by item 4470 (`cast_transport` turns the boat with
        // `Unit::set_angle(…, 1)` whole, so its figure's `last_angle` is the
        // caster's): units
        // 6,000 -> 6,001 and guys 6,000 -> 6,001; the row is whole. run1738,
        // the ranges take of this file, on 4021: units range 498 and guys
        // range 150, the barge's figure (record 14, type 320), `last_angle`
        // ours 1431655765 (`Angle::INITIAL`), theirs -609026048.
        moved: Some(Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1735
    // row 110, as found 2026-11-20: 5 lines whole; units 2,702 of 6,001, first 2184; builds
    // 4,221 of 6,001, first 4221; ammo 4,472 of 6,001, first 3303; groups 3,544 of 6,001, first
    // 1608; guys 5,977 of 6,001, first 2464; leaders 4,995 of 6,001, first 3176; world 3,999 of
    // 6,001, first 3809.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                2702, 4221, 6001, 4472, 6001, 3544, 5977, 4995, 6001, 6001, 6001, 3999,
            ],
            first: &[
                ("units", (2184, Some(1779962534), 330632884)),
                ("builds", (4221, Some(3943548441), 1202439769)),
                ("ammo", (3303, None, 3094479036)),
                ("groups", (1608, Some(2931878699), 617474571)),
                ("guys", (2464, Some(451796102), 1018289160)),
                ("leaders", (3176, Some(2352774769), 1606385266)),
                ("world", (3809, Some(2182316411), 2894561759)),
            ],
            over: None,
        },
        // Moved by item 4460 (a trackless crew figure's `des` is guy 0's body
        // point, `Guy::set_new_location`'s crew loop): guys
        // 5,977 -> 6,000, first on 2464.
        // Moved by item 4473 (`Army::add_unit`'s push runs `equals_group`'s
        // normalize and `get_num` on the last slot): groups
        // 3,544 -> 3,553, first 1608 -> 3553.
        // Moved by item 4477 (the farmer's turn east is `Unit::set_angle`
        // whole, so a leader's reversal toggles its group's `facing`):
        // groups 3,553 -> 6,001, whole.
        // Moved by item 4480 (a `DETECT` building lights `seen3`): world
        // 3,999 -> 5,379, its first parting on 3809.
        // Moved by item 4470 (`cast_transport` turns the boat with
        // `Unit::set_angle(…, 1)` whole, so its figure's `last_angle` is the
        // caster's): units
        // 2,702 -> 2,703, first on 2184; guys 6,000 -> 6,001, whole.
        // Moved by item 4495 (`calc_from_dir`'s spline walked, its sizes
        // the recycled `Spline`'s): ammo 4,472 -> 5,826, first 3303 ->
        // 4104, ours refused there. No ranges take of this row.
        // Moved by item 4499 (`reg_xport_peasants` is indexed without a
        // bound, so a rider bound for a sea region counts in
        // `reg_gatherers`): leaders
        // 4,995 -> 5,995, first 3176 -> 5344. No ranges take of this row.
        // Moved by item 4483 (an AIRDEFENSE-line building finishes with
        // `job_counter` `0x40000000`): builds 4,221 -> 5,577, first 4221 ->
        // 5577. No ranges take of this row.
        // Moved by item 4502 (the CEO bit, `unit_masks2 & 0x10000`, raised
        // at birth and by `set_type` on a type that `is(0x165, 1)`): units
        // 2,703 -> 5,017, first on 2184. No ranges take of this row.
        // Moved by item 4511 (a unit host's `inside_down` chain is the order
        // of entry, `Object::insert_inside` appending at the bottom:
        // run1752, state 3359, units range 3707, record 127, who=1's
        // Freighter `1/135` holding `1/127`, `1/128`, `1/129`, `1/127`'s
        // `inside_down` ours -1, theirs 128): units 5,017 -> 5,297, first
        // 2184 -> 4492.
        // Moved by item 4505 (a gatherer chain is one link a unit,
        // `Build::add_gatherer@0062f640`): units 5,297 -> 5,304, first on
        // 4492, measured on the merged tree; the seven states not read one
        // by one. No ranges take of this row.
        // Moved by item 4520 (the leaders line's `flags` carry the Kremlin's
        // spy-due bit, `leader_flags & 0x10000000`; run1754's leaf, row
        // 130): leaders 5,995 -> 6,000, first 5344 -> 5409. No ranges take
        // of this row names the five states or the one left.
        // Moved by item 4524 (the Kremlin's spy tag is `unit_masks2 &
        // 0x400`; run1754's leaf, row 130): units 5,304 -> 5,532, first on
        // 4492, its sums unmoved. No ranges take of this row.
        // Moved by item 4485 (a rider closed aboard its sunk boat takes
        // `Object::close@00647160`'s off-map arm, `remove_from_inside`'s
        // `add_to_world` painting its boarding disc and `remove_from_world`
        // clearing it: run1742, state 3809, world range 6794, record 2853
        // (cell (33, 47)) `block.present`, who=1's Citizen `1/11` (TI 50)
        // dying aboard the Freighter `1/61` (TI 322), ours 0, theirs 1):
        // world 5,379 -> 5,601, first 3809 -> 5601.
        // Moved by item 4537 (a guided round's re-plan and close test read a
        // unit target's height as `guys[0] +0x14`, the ground under its
        // figure, `Ammo::inc_time@0067d380`'s spline arm: run1742, state
        // 4104, ammo range 1, record 2 `ez`, who=2's `2/35` (TI 330)
        // re-planning on who=1's Citizen `1/2` (TI 50), ours 34, theirs 36):
        // ammo 5,826 -> 6,001, whole.
        // Moved by item 4539 (`Unit::process_healing@005e0670` reads
        // `has_damage(1)` once at its head, so the civilian heal lands on a
        // unit the supply heal just made whole: run1742, state 4492, units
        // range 487, record 9 `myhits..launch_frames` byte 24 `healing`,
        // who=1's French Citizen `1/9` (TI 50) 84 -> 85 of 85 on 4491,
        // ours 20, theirs 45): units 5,532 -> 5,577, first 4492 -> 5577.
        // Moved by item 4540 (`Build::close@00628980`'s wonder arm, the
        // `0x4000000` beside `close_wonder`, is gated on `BuildData::wonder
        // >= 0`, so an unfinished wonder site closed by a rival's finish
        // raises the wall bit alone: run1742, state 5409, leaders range 128,
        // record 1 `flags` byte 3, who=1's site of who=2's wonder `2/2030`,
        // ours 0x0e, theirs 0x0a): leaders 6,000 -> 6,001, whole.
        // Moved by item 4541 (`ObjectData::is_jammed@00653660`: an enemy
        // special forces unit within `GENERAL_RADIUS × 0x180` of an
        // anti-air building jams it, `Build::do_attack@006228f0` marking
        // `build_masks |= 0x8000` and the jammer's `unit_masks2 |= 8`, and
        // `Unit::process@00610bc0`'s caster arm trading the 8 for
        // `unit_masks |= 0x80000000` on the unit's phase: run1742, state
        // 5577, units range 1673, record 0 `unit_masks2`, who=2's Elite
        // Special Forces `2/0` (TI 77), ours 0, theirs 8; builds range
        // 1554, record 2040 `build_masks`, who=1's Tower `1/2040` (type
        // 111), ours 4096, theirs -28672): units 5,577 -> 6,001 and builds
        // 5,577 -> 6,001, whole.
        // Moved by item 4550 (`WallData::is_seen@00642bd0`'s second clause
        // takes the viewer's `leader_flags & 0x800`, its Fouché and the
        // lobby's reveal beside `ever_seen`, so who=2's Space Program sees
        // every started building of who=1's in the danger map's rebuild:
        // run1742, state 5601, world range 3631, record 2 `danger` byte
        // 2328, half-cell (12, 19), the ring of who=1's `1/2030` (type 13),
        // ours 37, theirs 50): world 5,601 -> 6,001, whole.
        moved: Some(Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1736
    // row 130, as found 2026-11-20, ended by the original on 4730: 4 lines whole; units 1,704
    // of 4,731, first 1570; builds 553 of 4,731, first 553; ammo 4,392 of 4,731, first 1601;
    // deaths 4,084 of 4,731, first 1746; groups 4,553 of 4,731, first 2811; guys 4,566 of
    // 4,731, first 1736; leaders 1,976 of 4,731, first 1376; world 553 of 4,731, first 553.
    Some(FirstScore {
        last: Some(4730),
        found: Score {
            states: 4731,
            agreed: [
                1704, 553, 4731, 4392, 4084, 4553, 4566, 1976, 4731, 4731, 4731, 553,
            ],
            first: &[
                ("units", (1570, Some(834499912), 2753003137)),
                ("builds", (553, Some(2297078769), 1047897137)),
                ("ammo", (1601, Some(2349929217), 941472936)),
                ("deaths", (1746, Some(1419733817), 1134652217)),
                ("groups", (2811, Some(2634708853), 2723050627)),
                ("guys", (1736, Some(4103418160), 1070804956)),
                ("leaders", (1376, Some(73709351), 1700509480)),
                ("world", (553, Some(699267042), 2987457272)),
            ],
            over: None,
        },
        // Moved by the merge of 4459 (`AirAttackGroundOrder`'s five ranges
        // walked), measured on the merged tree before this item's gate:
        // units 1,704 -> 1,735, first 1570 -> 1735.
        // Moved by item 4467 (the guys line's inside arm is chosen at the
        // unit's own `process`): guys 4,566 -> 4,591, first on 1736.
        // Moved by item 4468 (a nuke strike's round keeps its spline and
        // the ammo line walks its `SplineData`): ammo 4,392 -> 4,511, first
        // 1601 -> 2367. No ranges are on disk for run1736: on 1601 ours'
        // ammo sum was 2349929217 and is now theirs' 941472936.
        // Moved by item 4460 (a trackless crew figure's `des` is guy 0's body
        // point, `Guy::set_new_location`'s crew loop): guys
        // 4,591 -> 4,695, first on 1736.
        // Moved by item 4473 (`Army::add_unit`'s push runs `equals_group`'s
        // normalize and `get_num` on the last slot): groups
        // 4,553 -> 4,731, whole.
        // Moved by item 4474 (`AirPatrolOrder`'s ranges walked; an airbase
        // exit turns through `Unit::set_angle`): units 1,735 -> 2,100, first
        // 1735 -> 1742; guys 4,695 -> 4,719, first 1736 -> 2066.
        // Moved by item 4480 (a `DETECT` building lights `seen3`): world
        // 553 -> 4,731, whole.
        // Moved by item 4470 (`cast_transport` turns the boat with
        // `Unit::set_angle(…, 1)` whole, so its figure's `last_angle` is the
        // caster's): guys
        // 4,719 -> 4,731, whole. No ranges take of this row.
        // Moved by item 4478 (the nuke's ring strikes its units in
        // `Objects::find_units`' order): deaths 4,084 -> 4,731, whole. No
        // ranges are on disk for run1736: on 1746 ours' deaths sum was
        // 1419733817 and is now theirs' 1134652217.
        // Moved by item 4491 (`StrafeOrder`'s ranges walked): units
        // 2,100 -> 3,034, first 1742 -> 2354. No ranges are on disk for
        // run1736: on 1742 ours' units sum was 1100206902 and is now
        // theirs' 2410470946.
        // Moved by item 4495 (`calc_from_dir`'s spline walked, its sizes
        // the recycled `Spline`'s): ammo 4,511 -> 4,647, first on 2367. No
        // ranges are on disk for run1736.
        // Moved by item 4497 (a bomb's round carries its pool slot's last
        // `accuracy`): ammo 4,647 -> 4,731, whole. No ranges are on disk
        // for run1736: on 2367 ours' ammo sum was 1123882197 and is now
        // theirs' 1189418202.
        // Moved by item 4499 (`reg_xport_peasants` is indexed without a
        // bound, so a rider bound for a sea region counts in
        // `reg_gatherers`): leaders
        // 1,976 -> 4,721, first 1376 -> 4573.
        // Moved by item 4483 (an AIRDEFENSE-line building finishes with
        // `job_counter` `0x40000000`): builds 553 -> 4,731, whole. No
        // ranges take of this row; row 10's run1739 names the leaf.
        // Moved by item 4511 (a unit host's `inside_down` chain is the order
        // of entry, `Object::insert_inside` appending at the bottom:
        // run1752, state 3359, units range 3707, record 127, who=1's
        // Freighter `1/135` holding `1/127`, `1/128`, `1/129`, `1/127`'s
        // `inside_down` ours -1, theirs 128): units 3,034 -> 4,422, first
        // 2354 -> 3411.
        // Moved by item 4514 (`unit_masks` carries the attrition period's
        // `0x80` and the peace arm's `0x400000`; run1739's leaf, row 10):
        // units 4,422 -> 4,459, first on 3411, its sums unmoved. No ranges
        // take of this row.
        // Moved by item 4508 (a computer's bomber searches round itself:
        // `find_new_bomber_target@005eb960`'s head puts the point on the
        // plane for `unit_masks & 0x40000`; run1754, state 3411, units range
        // 4078, record 158, who=1's Strategic Bomber `1/158`,
        // `orders.count` ours 2, theirs 1), measured on the tree merged with
        // 4514: units 4,459 -> 4,574, first 3411 -> 3515.
        // Moved by item 4522 (two Helicopters set apart keep `dest_angle`,
        // `Unit::set_new_location(x, y, 1, 1)`: run1754, state 3515, units
        // range 5857, record 184, who=1's Attack Helicopter `1/184` (TI 311),
        // `dest_angle` ours -406650880, theirs -424345600): units 4,574 ->
        // 4,583, first 3515 -> 4583 (range 4183, record 169, `unit_masks2`
        // ours 0, theirs 1024).
        // Moved by item 4520 (the leaders line's `flags` carry the Kremlin's
        // spy-due bit, `leader_flags & 0x10000000`; run1754, state 4573,
        // leaders range 128, record 1, `flags` byte 3, ours 0x0e, theirs
        // 0x1e): leaders 4,721 -> 4,731, whole.
        // Moved by item 4524 (the Kremlin's spy tag is `unit_masks2 &
        // 0x400`, `Build::process@0061edf0:320`; run1754, state 4583, units
        // range 4183, record 169, who=1's Spy `1/169` (TI 58), `unit_masks2`
        // ours 0, theirs 1024): units 4,583 -> 4,731, whole; row 130 whole.
        moved: Some(Score {
            states: 4731,
            agreed: [
                4731, 4731, 4731, 4731, 4731, 4731, 4731, 4731, 4731, 4731, 4731, 4731,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1737
    // row 150, as found 2026-11-20: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **Parity held out, second, N of 8** (item 4462): the second battery's
/// games whole on every line and state, and the games taken. As found,
/// 2026-11-20: 1 of 8, row 150 (run1737). Item 4473: 1 -> 2, row 50
/// (run1732) whole with its groups line. Item 4480: 2 -> 3, row 70
/// (run1733) whole with its world line (a `DETECT` building's `seen3`).
/// Item 4470: 3 -> 4, row 90 (run1734) whole with its units and guys
/// lines. Item 4524: 4 -> 5, row 130 (run1736) whole with its units line
/// (the Kremlin's spy, `unit_masks2 & 0x400`). Item 4523: 5 -> 6, row 10
/// (run1730) whole with its ammo line (a falling aircraft's round, who=1's
/// Jet Fighter `1/114` on 5178). Item 4532: 6 -> 7, row 30 (run1731) whole
/// with its world and units lines (a unit that boards in its own think
/// repaints its disc, who=1's Anti-Aircraft Gun `1/114` on 3790). Item
/// 4550: 7 -> 8, row 110 (run1735) whole with its world line (who=2's
/// Space Program sees every started building of who=1's in the danger
/// map's rebuild of 5600).
#[cfg(test)]
pub(crate) const HELD_OUT_SECOND_LINE: (usize, usize) = (8, 8);

/// One battery: its declared table, its pins, where its files and takes
/// sit, and its line in the handoff.
#[cfg(test)]
pub(crate) struct Battery {
    /// The handoff line's head, before its colon.
    pub label: &'static str,
    /// The item whose recordings these are (`item<N>-row<RRR>-6000.rcx`).
    pub item: u32,
    /// The run number of game 0; game `k` is `run + k`.
    pub run: usize,
    pub table: &'static [HeldOut; 8],
    pub scores: &'static [Option<FirstScore>; 8],
    /// The pins' name, for a failure's message.
    pub scores_name: &'static str,
    pub line: (usize, usize),
    /// The recordings' closing frame (`item<N>-row<RRR>-<frames>.rcx`):
    /// 6,000 for the first five, [`SIXTH_FRAMES`] for the sixth.
    pub frames: i32,
}

/// A scored game in a pin's terms: states, each line's agreeing states,
/// the lines' first partings, ours' end.
#[cfg(test)]
pub(crate) type Got = (u32, [u32; 12], Vec<First>, Option<i32>);

/// **What a held-out pin holds** (item 4598, DECISIONS 154 §5): the
/// queue books a row's whole lines and its first parting, so those are
/// the assertion, and every other difference from the pin is drift the
/// test prints. Returns `(fails, drift)`, each a line a person reads.
///
/// - **Fails**: the states compared; the set of whole lines (a line
///   agreeing on every state and parting nowhere), either way; the first
///   parting — its state and the lines that part on it — either way.
/// - **Drift**: a parted line's agreeing count, a line's first parting
///   past the row's, the Adlers on the first parting, ours' end.
#[cfg(test)]
pub(crate) fn held_verdict(want: &Score, got: &Got) -> (Vec<String>, Vec<String>) {
    let names: Vec<&str> = crate::checksum::CHECKSUM_LINES[..12]
        .iter()
        .map(|l| l.0)
        .collect();
    let whole = |states: u32, agreed: &[u32; 12], first: &[First]| -> Vec<&str> {
        names
            .iter()
            .zip(agreed)
            .filter(|(n, a)| **a == states && !first.iter().any(|f| f.0 == **n))
            .map(|(n, _)| *n)
            .collect()
    };
    let parting = |first: &[First]| -> Option<(i32, Vec<&str>)> {
        let at = first.iter().map(|f| f.1.0).min()?;
        let mut lines: Vec<&str> = first.iter().filter(|f| f.1.0 == at).map(|f| f.0).collect();
        lines.sort_unstable();
        Some((at, lines))
    };
    let (states, agreed, first, over) = got;
    let mut fails = Vec::new();
    let mut drift = Vec::new();
    if *states != want.states {
        fails.push(format!("states {} -> {states}", want.states));
    }
    let (was, now) = (
        whole(want.states, &want.agreed, want.first),
        whole(*states, agreed, first),
    );
    if was != now {
        fails.push(format!("whole lines {was:?} -> {now:?}"));
    }
    let (pw, pg) = (parting(want.first), parting(first));
    if pw != pg {
        fails.push(format!("first parting {pw:?} -> {pg:?}"));
    }
    for (i, n) in names.iter().enumerate() {
        if want.agreed[i] != agreed[i] && !was.contains(n) && !now.contains(n) {
            drift.push(format!("{n} agreeing {} -> {}", want.agreed[i], agreed[i]));
        }
        let (fw, fg) = (
            want.first.iter().find(|f| f.0 == *n).map(|f| f.1),
            first.iter().find(|f| f.0 == *n).map(|f| f.1),
        );
        if fw != fg && was.contains(n) == now.contains(n) {
            drift.push(format!("{n} first {fw:?} -> {fg:?}"));
        }
    }
    if want.over != *over {
        drift.push(format!("ours' end {:?} -> {over:?}", want.over));
    }
    (fails, drift)
}

/// **A held-out row whole now**: its `now` column ([`FirstScore::moved`]
/// where a fix has moved it, else as found) parts on no line and agrees on
/// every state of all twelve. The one predicate: each battery's line
/// ([`Battery::line`], checked by `line_reads_as_pinned`) and the
/// headline's fold (`sample::parity_line`, DECISIONS 150 §1) both count
/// with it, so the two cannot disagree on a row.
#[cfg(test)]
pub(crate) fn whole_now(p: &FirstScore) -> bool {
    let s = p.moved.unwrap_or(p.found);
    s.first.is_empty() && s.agreed == [s.states; 12]
}

#[cfg(test)]
impl Battery {
    /// **Closed**: all eight rows taken and whole now, so the battery's
    /// row in the handoff is the closed line's (item 4566).
    pub(crate) fn closed(&self) -> bool {
        self.scores.iter().all(Option::is_some) && self.whole_now() == self.scores.len()
    }

    /// The battery's rows whole now, by [`whole_now`].
    pub(crate) fn whole_now(&self) -> usize {
        self.scores
            .iter()
            .flatten()
            .filter(|p| whole_now(p))
            .count()
    }
}

/// The first battery (item 4413).
#[cfg(test)]
pub(crate) const FIRST: Battery = Battery {
    label: "Parity held out",
    item: 4413,
    run: 1700,
    table: &HELD_OUT,
    scores: &SCORES,
    scores_name: "SCORES",
    line: HELD_OUT_LINE,
    frames: 6000,
};

/// The second battery (item 4462).
#[cfg(test)]
pub(crate) const SECOND: Battery = Battery {
    label: "Parity held out, second",
    item: 4462,
    run: 1730,
    table: &HELD_OUT_SECOND,
    scores: &SCORES_SECOND,
    scores_name: "SCORES_SECOND",
    line: HELD_OUT_SECOND_LINE,
    frames: 6000,
};

/// **The third battery's scores**, `HELD_OUT_THIRD[k]` played as
/// `run1743 + k` (item 4487): `None` until the original has played it. The
/// found column is pinned once and never re-pinned; it is the estimate
/// (DECISIONS 147 §2).
#[cfg(test)]
pub(crate) const SCORES_THIRD: [Option<FirstScore>; 8] = [
    // run1743
    // row 5, as found 2026-11-21: 11 lines whole; ammo 5,934 of 6,001, first 4805.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 5934, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[("ammo", (4805, Some(2964392822), 2975730574))],
            over: None,
        },
        // Moved by item 4507 (piece 32's three bays re-fitted on the
        // original's own 361-heading sweep: run1753, state 4805, ammo
        // range 1, record 0, `launch.x, launch.y` ours 4944, 30710,
        // theirs 4945, 30709, who=1's Slinger `1/22`): ammo 5,934 ->
        // 6,001, whole; the game is whole.
        moved: Some(Score {
            states: 6001,
            agreed: [6001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1744
    // row 25, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1745
    // row 45, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1746
    // row 65, as found 2026-11-21, ended by the original on 4045: 12 lines whole.
    Some(FirstScore {
        last: Some(4045),
        found: Score {
            states: 4046,
            agreed: [
                4046, 4046, 4046, 4046, 4046, 4046, 4046, 4046, 4046, 4046, 4046, 4046,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1747
    // row 85, as found 2026-11-21, ended by the original on 4471: 11 lines whole; groups 4,458 of
    // 4,472, first 3831.
    Some(FirstScore {
        last: Some(4471),
        found: Score {
            states: 4472,
            agreed: [
                4472, 4472, 4472, 4472, 4472, 4458, 4472, 4472, 4472, 4472, 4472, 4472,
            ],
            first: &[("groups", (3831, Some(2097888135), 2964599741))],
            over: None,
        },
        // Moved by item 4493 (`Group::refresh_group_order`'s `normalize`
        // prunes the seated group: run1751, state 3831, groups range 86,
        // record 68 `num` ours 4, theirs 3): groups 4,458 -> 4,472, whole;
        // the game is whole.
        moved: Some(Score {
            states: 4472,
            agreed: [4472; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1748
    // row 105, as found 2026-11-21, ended by the original on 5234: 8 lines whole; units 2,983 of
    // 5,235, first 2983; builds 5,162 of 5,235, first 5162; groups 5,217 of 5,235, first 4355;
    // leaders 4,656 of 5,235, first 1976.
    Some(FirstScore {
        last: Some(5234),
        found: Score {
            states: 5235,
            agreed: [
                2983, 5162, 5235, 5235, 5235, 5217, 5235, 4656, 5235, 5235, 5235, 5235,
            ],
            first: &[
                ("units", (2983, Some(794628535), 1924338104)),
                ("builds", (5162, Some(2385371548), 2688344540)),
                ("groups", (4355, Some(2731263697), 520406832)),
                ("leaders", (1976, Some(227834778), 1853848475)),
            ],
            over: None,
        },
        // Moved by item 4512, second (`Groups::push_group`'s second walk
        // asks only the group a member's `+0x80` names: run1752, state
        // 4355, groups range 204, record 84, who=1's slot 20 keeps `1/94`
        // when `think_scout` pushes it onto slot 22, `num` ours 49, theirs
        // 50): groups 5,217 -> 5,235, whole; the game is whole.
        // Moved by item 4512 (a leader's `SimpleArray<int>` keeps its
        // capacity across a removal: run1752, state 3583, leaders range
        // 191, record 1, who=1's `oil_patches` pruned from 12 to 10 by arm
        // 4.2, `size` ours 10, theirs 20): leaders 5,056 -> 5,235, whole;
        // the row's first parting 3583 -> 4355 (groups).
        // Moved by item 4511 (a unit host's `inside_down` chain is the order
        // of entry, `Object::insert_inside` appending at the bottom:
        // run1752, state 3359, units range 3707, record 127, who=1's
        // Freighter `1/135` holding `1/127`, `1/128`, `1/129`, `1/127`'s
        // `inside_down` ours -1, theirs 128): units 3,359 -> 5,235, whole;
        // the row's first parting 3359 -> 3583 (leaders).
        // Moved by item 4502 (the CEO bit, `unit_masks2 & 0x10000`, raised
        // by `set_type` on a type that `is(0x165, 1)`: run1752, state 2983,
        // units range 655, record 17 (`1/17`, 0x163 -> 0x165)
        // `unit_masks2` ours 0, theirs 65536): units 2,983 -> 3,359, first
        // 2983 -> 3359; the row's first parting 2983 -> 3359 (units).
        // Moved by item 4499 (`reg_xport_peasants` is indexed without a
        // bound: run1752, state 1976, leaders range 129, record 1
        // `reg_gatherers[1]` ours 0, theirs 1, who=1's rider bound for sea
        // region 65): leaders 4,656 -> 5,056, first 1976 -> 3583; the
        // row's first parting 1976 -> 2983 (units).
        // Moved by item 4483 (an AIRDEFENSE-line building finishes with
        // `job_counter` `0x40000000`): builds 5,162 -> 5,235, whole. No
        // ranges take of this row.
        moved: Some(Score {
            states: 5235,
            agreed: [5235; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1749
    // row 125, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1750
    // row 145, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **Parity held out, third, N of 8** (item 4487): the third battery's
/// line, games whole of the eight and games taken. As found 2026-11-21:
/// 5 of 8, rows 25, 45, 65, 125 and 145 whole. Item 4493: 6 of 8, row 85
/// whole (`Group::refresh_group_order`'s prune). Item 4507: 7 of 8, row 5
/// whole (piece 32's bays re-fitted on the original's sweep). Item 4512:
/// 8 of 8, row 105 whole (`push_group` asks only the group `+0x80` names).
#[cfg(test)]
pub(crate) const HELD_OUT_THIRD_LINE: (usize, usize) = (8, 8);

/// The third battery (item 4487).
#[cfg(test)]
pub(crate) const THIRD: Battery = Battery {
    label: "Parity held out, third",
    item: 4487,
    run: 1743,
    table: &HELD_OUT_THIRD,
    scores: &SCORES_THIRD,
    scores_name: "SCORES_THIRD",
    line: HELD_OUT_THIRD_LINE,
    frames: 6000,
};

/// **The fourth battery's scores**, `HELD_OUT_FOURTH[k]` played as
/// `run1760 + k` (item 4510): `None` until the original has played it. The
/// found column is pinned once and never re-pinned; it is the estimate
/// (DECISIONS 148 §2).
#[cfg(test)]
pub(crate) const SCORES_FOURTH: [Option<FirstScore>; 8] = [
    // run1760
    // row 15, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1761
    // row 35, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1762
    // row 55, as found 2026-11-21: 10 lines whole; units 5,833 of 6,001, first 4275; groups 5,989
    // of 6,001, first 5576.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                5833, 6001, 6001, 6001, 6001, 5989, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[
                ("units", (4275, Some(1914015254), 708677162)),
                ("groups", (5576, Some(4003049513), 3939479638)),
            ],
            over: None,
        },
        // Moved by item 4518 (a boat is born through `Unit::update_hits`: the
        // Dutch Merchant Fleet 1/142's myhits 172 -> 192 on 4275): units
        // 5,833 -> 6,001, whole. Moved by item 4531 (a seated group's list
        // holds object numbers: group 83's num 42 -> 43 on 5576, the short
        // 44 now the newborn Elite Javelineers): groups 5,989 -> 6,001,
        // whole; twelve lines whole.
        moved: Some(Score {
            states: 6001,
            agreed: [6001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1763
    // row 75, as found 2026-11-21, ended by the original on 5341: 11 lines whole; ammo 4,682 of
    // 5,342, first 4004.
    Some(FirstScore {
        last: Some(5341),
        found: Score {
            states: 5342,
            agreed: [
                5342, 5342, 5342, 4682, 5342, 5342, 5342, 5342, 5342, 5342, 5342, 5342,
            ],
            first: &[("ammo", (4004, Some(3143699460), 3217755213))],
            over: None,
        },
        // Moved by item 4517 (piece 122's sockets, the original's sweep):
        // ammo 4,682 -> 5,342, first 4004 -> none; twelve lines whole to the
        // original's end. run1768's ammo range 1, record 0 on 4004: `launch.x`
        // ours 3922, theirs 3923.
        moved: Some(Score {
            states: 5342,
            agreed: [
                5342, 5342, 5342, 5342, 5342, 5342, 5342, 5342, 5342, 5342, 5342, 5342,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1764
    // row 95, as found 2026-11-21: 9 lines whole; units 5,303 of 6,001, first 5303; guys 5,909 of
    // 6,001, first 5909; leaders 5,266 of 6,001, first 5266.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                5303, 6001, 6001, 6001, 6001, 6001, 5909, 5266, 6001, 6001, 6001, 6001,
            ],
            first: &[
                ("units", (5303, Some(1676718193), 3912806517)),
                ("guys", (5909, Some(1310729884), 912139918)),
                ("leaders", (5266, Some(871988666), 426802620)),
            ],
            over: None,
        },
        // Moved by item 4524 (the Kremlin's spy tag is `unit_masks2 &
        // 0x400`; run1754's leaf, row 130): units 5,303 -> 5,909, first
        // 5303 -> 5909, beside guys. Moved by item 4519 (a CEO going in
        // asks `update_ceo_position`; run1770's leaders range 128):
        // leaders 5,266 -> 6,001, whole; ten lines whole. Moved by item
        // 4536 (the MLRS bears from piece 223's pivot node; run1770's
        // units range 2689 and guys range 720, record 99, on 5909:
        // `turret_angles[0]` ours 687 << 16, theirs 680 << 16): units and
        // guys 5,909 -> 6,001, whole; twelve lines whole.
        moved: Some(Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1765
    // row 115, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1766
    // row 135, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1767
    // row 155, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// The fourth battery's line: games whole of the eight, and games taken
/// (6 -> 7, item 4531: row 55 whole; 7 -> 8, item 4536: row 95 whole).
#[cfg(test)]
pub(crate) const HELD_OUT_FOURTH_LINE: (usize, usize) = (8, 8);

/// The fourth battery (item 4510).
#[cfg(test)]
pub(crate) const FOURTH: Battery = Battery {
    label: "Parity held out, fourth",
    item: 4510,
    run: 1760,
    table: &HELD_OUT_FOURTH,
    scores: &SCORES_FOURTH,
    scores_name: "SCORES_FOURTH",
    line: HELD_OUT_FOURTH_LINE,
    frames: 6000,
};

/// **The fifth battery's scores**, `HELD_OUT_FIFTH[k]` played as
/// `run1773 + k` (item 4527): `None` until the original has played it. The
/// found column is pinned once and never re-pinned; it is the estimate
/// (DECISIONS 149 §3, 150 §2).
#[cfg(test)]
pub(crate) const SCORES_FIFTH: [Option<FirstScore>; 8] = [
    // run1773
    // row 3, as found 2026-11-21: 1 line whole; units 3,872 of 6,001, first 3857; builds 4,065 of
    // 6,001, first 3857; ammo 4,957 of 6,001, first 3857; deaths 4,376 of 6,001, first 4376; groups
    // 4,378 of 6,001, first 4378; guys 4,376 of 6,001, first 4376; leaders 3,879 of 6,001, first
    // 3879; cities 4,725 of 6,001, first 4725; items 5,930 of 6,001, first 5105; goods 5,800 of
    // 6,001, first 5384; world 4,376 of 6,001, first 4376.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                3872, 4065, 6001, 4957, 4376, 4378, 4376, 3879, 4725, 5930, 5800, 4376,
            ],
            first: &[
                ("units", (3857, Some(1076448530), 1110134034)),
                ("builds", (3857, Some(314592769), 74403328)),
                ("ammo", (3857, Some(4289990178), 3011644317)),
                ("deaths", (4376, Some(1), 412945055)),
                ("groups", (4378, Some(3456385596), 3748018508)),
                ("guys", (4376, Some(3417311684), 1086390141)),
                ("leaders", (3879, Some(2652012725), 3916529900)),
                ("cities", (4725, Some(2712083841), 921771259)),
                ("items", (5105, Some(3013827624), 2892717092)),
                ("goods", (5384, Some(3119871758), 3073734412)),
                ("world", (4376, Some(2578809896), 1356956670)),
            ],
            over: None,
        },
        // Moved by item 4565 (`compare_target`'s building arms read the
        // target's `damage` and `UnitData::is_moving`, `64eb6e`..`64ebc6`;
        // the leaf read on row 43's run1787 and the sample's run1786, sums
        // only here): units 3,872 -> 4,784 (first 3857 -> 4784), builds
        // 4,065 -> 4,784, ammo 4,957 -> 5,456 (first 3857 -> 4801), leaders
        // 3,879 -> 4,777, deaths 4,376 -> 4,867, groups 4,378 -> 4,814,
        // guys and world 4,376 -> 4,784, cities 4,725 -> 4,784, goods 5,800
        // -> 5,709 (first 5384 -> 5415), items 5,930 -> 5,679 (first 5105
        // -> 5110): the row's first parting 3857 -> 4777 (leaders).
        // Moved by item 4548 (run1796's ranges: `get_city_index` finds the
        // empty `id` every random-map city holds, so the scripts'
        // `was_city_attacked/raided(who, "", -1)` read the first live city
        // alone; and `research_tech_with_cost` asks `can_make` of the one
        // producer it finds, an unassimilated one refusing): on 4777
        // leaders range 129, record 1 (who=1), `production_step` ours 2 ->
        // 0, theirs 0, `prod_script_run` ours 0 -> 1, theirs 1. Eleven
        // lines whole, 6,001 of 6,001 (units, builds, guys, cities and
        // world 4,784, leaders 4,777, ammo 5,456, deaths 4,867, groups
        // 4,814, items 5,679, goods 5,709 before); world 4,784 -> 4,990
        // (first 4784 -> 4990): the row's first parting 4777 -> 4990.
        // Moved by item 4572 (run1796's ranges: who=2's Barracks
        // foundation 2014 closes on 4989 with reason 0, the disband's
        // `close(0, -1, 0)`, and `Wall::close@0063f6e0:156` refreshes no
        // neighbour on it): on 4990 world range 3624, `mask`, 27 bytes of
        // who=1's 2016 band (x 29..=35, y 158..=164), ours 0x07/0x17/
        // 0x04/0x14 -> 0x03/0x13/0x00/0x10, theirs the same, bit `0x04`
        // off. World 4,990 -> 6,001: twelve lines whole, 6,001 of 6,001,
        // the row whole.
        moved: Some(Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1774
    // row 23, as found 2026-11-21: 10 lines whole; units 5,695 of 6,001, first 5695; leaders 0 of
    // 6,001, first 0.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                5695, 6001, 6001, 6001, 6001, 6001, 6001, 0, 6001, 6001, 6001, 6001,
            ],
            first: &[
                ("units", (5695, Some(1829564320), 64286658)),
                ("leaders", (0, Some(569079079), 568292647)),
            ],
            over: None,
        },
        // Moved by item 4534 (the walked setup leaves the player-region bit to
        // `analyze_map`; run1781's leaf, who=0's `oil_patches` on state 0, ours
        // [5, 2], theirs [2, 5]): leaders 0 -> 6,001, whole; eleven lines whole.
        // Moved by item 4538 (`Unit::update_hits`' Copper arm; run1781's leaf,
        // units range 957, record 15, who=2's Fishermen `2/15` (TI 317) on
        // 5695, `myhits` ours 170, theirs 204): units 5,695 -> 6,001, whole;
        // twelve lines whole.
        moved: Some(Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1775
    // row 43, as found 2026-11-21: 1 line whole; units 3,290 of 6,001, first 3196; builds 3,345 of
    // 6,001, first 3299; ammo 3,355 of 6,001, first 3192; deaths 3,247 of 6,001, first 3247; groups
    // 3,395 of 6,001, first 3198; guys 3,374 of 6,001, first 3374; leaders 3,218 of 6,001, first
    // 3196; cities 3,373 of 6,001, first 3223; items 4,262 of 6,001, first 3670; goods 4,002 of
    // 6,001, first 3710; world 3,374 of 6,001, first 3374.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                3290, 3345, 6001, 3355, 3247, 3395, 3374, 3218, 3373, 4262, 4002, 3374,
            ],
            first: &[
                ("units", (3196, Some(3542717112), 1535152825)),
                ("builds", (3299, Some(3013899671), 1891857812)),
                ("ammo", (3192, Some(3057849010), 3663794903)),
                ("deaths", (3247, Some(2200713404), 3391044026)),
                ("groups", (3198, Some(2769144758), 3563965351)),
                ("guys", (3374, Some(641651763), 4151560086)),
                ("leaders", (3196, Some(1537863292), 2642538110)),
                ("cities", (3223, Some(3058186551), 2580035877)),
                ("items", (3670, Some(3687073795), 3707258885)),
                ("goods", (3710, Some(3114104596), 3160241942)),
                ("world", (3374, Some(2564315079), 3645396767)),
            ],
            over: Some(5977),
        },
        // Moved by item 4547 (piece 736's three bays, piece 1440's centroids
        // on run1579's sweep; run1787's leaf, ammo range 1, record 0, who=2's
        // Slinger `2/30` (TI 82) stone on 3192, `launch` ours (8472, 23832,
        // 516), theirs (8571, 23834, 690)): ammo 3,355 -> 3,401 (first 3192 ->
        // 3299), units 3,290 -> 3,299 (first 3196 -> 3299), leaders 3,218 ->
        // 3,223 (first 3196 -> 3223), groups 3,395 -> 3,423 (first 3198 ->
        // 3376), deaths 3,247 -> 3,374 (first 3247 -> 3374). Items 4,262 ->
        // 4,042 and goods 4,002 -> 3,710 are named falls past their unmoved
        // first partings, 3670 and 3710. Our walk no longer holds
        // `game_over` from 5977: `over` 5977 -> none, as the original.
        // Moved by item 4561 (`Build::close`'s `is a city` arm fixes the
        // borders for an unbuilt site, `0x628bd3`; run1787's leaf on 3223,
        // leaders range 1, record 0, who=0's `reg_terr[1]` ours 368, theirs
        // 0, and cities range 12, record 4, `bordering` ours 6, theirs 0:
        // who=2's Village site at (27, 25) closes on frame 3221 and theirs'
        // pass starts again): leaders 3,223 -> 3,372 (first 3223 -> 3302),
        // cities 3,373 -> 3,379 (first 3223 -> 3376).
        // Moved by item 4559 (the eight pieces with no bay; row 43's is the
        // Native American Bowmen, piece 1528, whose 788 rounds left from the
        // figure's square from 3360, past this row's first parting at 3299,
        // which stands): builds 3,345 -> 3,452, deaths 3,374 -> 3,459 (first
        // 3374 -> 3459), groups 3,423 -> 3,484 (first 3376 -> 3463), guys
        // 3,374 -> 3,442 (first 3374 -> 3442), leaders 3,372 -> 3,460,
        // cities 3,379 -> 3,561 (first 3376 -> 3561), goods 3,710 -> 4,325
        // (first 3710 -> 4102), world 3,374 -> 3,444 (first 3374 -> 3443).
        // Items 4,042 -> 4,034 (first 3670 -> 3658) is a named fall, and our
        // walk holds `game_over` from 5972 again where the original plays to
        // 6000 (`over` none -> 5972), both past the first parting.
        // Moved by item 4565 (`compare_target`'s building arms read the
        // target's `damage` and `UnitData::is_moving`, `64eb6e`..`64ebc6`;
        // run1787's leaf on 3299, builds range 1549, record 2010, who=2's
        // Village `attack_ox` ours 49, theirs 46, and units range 1866,
        // record 46, `targeted` ours 0, theirs 1: the Village keeps the
        // wounded Spearmen `1/46` over `1/49`, whose head order is a move
        // with no destination held): units 3,299 -> 3,374 (first 3299 ->
        // 3374), builds 3,345 -> 3,376 (first 3299 -> 3376), ammo first
        // 3299 -> 3361 (3,401 -> 3,373, a fall past the new first),
        // leaders 3,372 -> 3,374 (first 3302 -> 3374), goods 3,710 ->
        // 4,099; items 4,042 -> 4,036 (first 3670 -> 3660) and goods' first
        // 3710 -> 3665 are named falls past the row's first parting, 3361.
        // On the tree merged with 4559 (the two items' numbers above are
        // each against the tree before the other), measured: units 3,442
        // (first 3442), builds 3,483, ammo 3,492 (first 3444), leaders
        // 3,489 (first 3459), groups 3,485, cities 3,583, items 4,042
        // (first 3670), goods 4,100 (first 4054), world 3,444 (first 3443);
        // the row's first parting 3442; our walk holds `game_over` from
        // 5784 (`over` 5972 -> 5784), past it.
        // Moved by item 4564 (`fight`'s defensive leash asks for its entry
        // target, `-0x1c`/`-0x20(%ebp)` at `5fe292`..`5fe2b5`; run1787's
        // leaf on 3442, units range 5905, record 63, who=2's Hoplites
        // `2/63` `orders.count` ours 1, theirs 2: the follower keeps the
        // re-added attack on its captain's `1/23`): units 3,442 -> 3,833
        // (first 3442 -> 3833), builds 3,483 -> 3,860 (first -> 3836), ammo
        // 3,492 -> 3,874 (first 3444 -> 3833), deaths 3,459 -> 3,834,
        // groups 3,485 -> 3,833, guys 3,442 -> 3,833, leaders 3,489 ->
        // 3,841 (first 3459 -> 3834), cities 3,583 -> 4,149 (first -> 4040),
        // items 4,042 -> 4,060 (first 3670 -> 4060), goods 4,100 -> 4,215
        // (first 4054 -> 4111), world 3,444 -> 3,833: the row's first
        // parting 3442 -> 3833; our walk plays to 6000 (`over` 5784 ->
        // none).
        // Item 4642: muster uses the building's current alert. The original
        // group destination now agrees on 3833; builds first part on 3899.
        // Then item 4655 (`get_damage`'s recapture step reads the target
        // city's race, whoever owns the building): builds 4,201 -> 4,353
        // (first 3899 -> 4350); the row's first parting is groups alone on
        // 3995.
        // Then item 4676 (`Army::normalize@006f9b50`'s `remove_group
        // @006f8b50` leaves an emptied group's record on its pool index with
        // `army` -1, `docs/ARMY.md` §3.3; built on row 88's run1839): groups
        // 4,239 -> 4,341 (first 3995 -> 4341), items 5,173 -> 5,298. The
        // row's first parting moves 3995 -> 4341, on units, groups, guys,
        // leaders, cities and world. Measured by the scoring test alone; no
        // range of row 43 was read.
        // Then item 4571 (an attrition blow rings a Citizen's city bell,
        // `Object::take_damage@00652020:176`–`:214` reading no `param_5`;
        // run1787's 4340: who=1's Citizen `1/84` bleeds inside its own
        // city 10): on 4341 groups record 71 `num` 0 -> 1, `stamp` 4196 ->
        // 4340, `buildings` 0 -> 1, leaders record 1 `flags` byte 3 0x00 ->
        // 0x02, cities record 10 `city_flags` 0x01 -> 0x41, `1/84`
        // `orders.count` 2 -> 4, each as theirs: every line 6,001 of 6,001,
        // the row whole (`print_ranges` over 4341..4345: 25 ranges -> 0).
        moved: Some(Score {
            states: 6001,
            agreed: [6001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1776
    // row 63, as found 2026-11-21, ended by the original on 4222: 1 line whole; units 1,789 of
    // 4,223, first 1789; builds 1,810 of 4,223, first 1810; ammo 3,780 of 4,223, first 3321; deaths
    // 3,481 of 4,223, first 3481; groups 1,903 of 4,223, first 1903; guys 1,789 of 4,223, first
    // 1789; leaders 1,582 of 4,223, first 1582; cities 1,958 of 4,223, first 1958; items 2,179 of
    // 4,223, first 2027; goods 1,965 of 4,223, first 1965; world 1,806 of 4,223, first 1806.
    Some(FirstScore {
        last: Some(4222),
        found: Score {
            states: 4223,
            agreed: [
                1789, 1810, 4223, 3780, 3481, 1903, 1789, 1582, 1958, 2179, 1965, 1806,
            ],
            first: &[
                ("units", (1789, Some(2509609850), 1943706443)),
                ("builds", (1810, Some(3537404403), 1462992888)),
                ("ammo", (3321, Some(1), 3987474659)),
                ("deaths", (3481, Some(1), 2307460364)),
                ("groups", (1903, Some(3874615139), 167898819)),
                ("guys", (1789, Some(3120588302), 1384277471)),
                ("leaders", (1582, Some(205841799), 2417223212)),
                ("cities", (1958, Some(4197331207), 4255592714)),
                ("items", (2027, Some(1138496331), 1141379917)),
                ("goods", (1965, Some(1208545731), 1344074179)),
                ("world", (1806, Some(1643701640), 1687741832)),
            ],
            over: None,
        },
        // Moved by item 4542 (`get_cost`'s locked-team wonder term; run1782's
        // leaf, leaders range 171, record 1, who=1's Colosseum (TI 530)
        // make-list entry on 1582, `val` ours 66,750, theirs 53,400): leaders
        // 1,582 -> 1,828; cities 1,958 -> 2,342, items 2,179 -> 3,435, goods
        // 1,965 -> 2,046; ammo 3,780 -> 3,758, a named fall past its first
        // parting (3321, unmoved).
        // Moved by item 4553 (`Army::find_target`'s ally arm reads the
        // leader's `strong[8]`/`weak[8]`: run1782's 1788, who=1's `strong[2]`
        // is 0, so its ally's three cities are not scored, theirs' three
        // `find_target` draws where ours took six; the idle rolls after
        // them land on theirs' values, 1/35 and 1/36's IDLE1 on 1789):
        // units 1,789 -> 4,219, first 3691; builds 1,810 -> 3,978, first
        // 3789; ammo 3,758 -> 3,992, first 3321 -> 3683; deaths 3,481 ->
        // 3,718; groups, guys, items, goods and world whole (1,903, 1,789,
        // 3,435, 2,046, 1,806 -> 4,223); leaders 1,828 -> 4,187, first 3691;
        // cities 2,342 -> 4,194, first 3691.
        // Moved by item 4558 (piece 1494's release bays, the Fusiliers':
        // run1782's 3683, ammo range 4, record 1, who=1's `1/45` (TI 136)
        // left from its own square (8568, 12312, `sz` 468) where theirs
        // leaves from the `CHAR_ATTACK1` socket (8633, 12404, 578)): units
        // 4,219, ammo 3,992, deaths 3,718, leaders 4,187 and cities 4,194
        // -> 4,223, whole; builds 3,978 -> 3,986, first 3789 -> 3986.
        // Eleven lines whole.
        // Moved by item 4563 (`produce_unit`'s fort arm walks the leader's
        // fort records: run1782's 3986, builds range 1659, record 2032,
        // `queued` ours 4, theirs 3, and range 1753, record 2035, ours 3,
        // theirs 4: who=1's TI 58 on 3985 went to the Fort 2032, first in
        // object order, where theirs' record walk reaches 2035 first, the
        // two tied at three queued): builds 3,986 -> 4,223. Row 63 whole,
        // twelve lines.
        moved: Some(Score {
            states: 4223,
            agreed: [
                4223, 4223, 4223, 4223, 4223, 4223, 4223, 4223, 4223, 4223, 4223, 4223,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1777
    // row 83, as found 2026-11-21: 1 line whole; units 2,338 of 6,001, first 2338; builds 1,958 of
    // 6,001, first 1958; ammo 3,426 of 6,001, first 2404; deaths 2,941 of 6,001, first 2452; groups
    // 2,400 of 6,001, first 2400; guys 2,338 of 6,001, first 2338; leaders 1,956 of 6,001, first
    // 1956; cities 2,340 of 6,001, first 2340; items 3,563 of 6,001, first 3026; goods 3,952 of
    // 6,001, first 2829; world 2,338 of 6,001, first 2338.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                2338, 1958, 6001, 3426, 2941, 2400, 2338, 1956, 2340, 3563, 3952, 2338,
            ],
            first: &[
                ("units", (2338, Some(1361964866), 3925824949)),
                ("builds", (1958, Some(977573852), 2524157908)),
                ("ammo", (2404, Some(1723730597), 1867713323)),
                ("deaths", (2452, Some(1982270641), 1)),
                ("groups", (2400, Some(4286445278), 2313221958)),
                ("guys", (2338, Some(3548161827), 1424743536)),
                ("leaders", (1956, Some(3921751680), 3148426205)),
                ("cities", (2340, Some(2157784556), 130625532)),
                ("items", (3026, Some(1796424164), 835927342)),
                ("goods", (2829, Some(3059258644), 3039073554)),
                ("world", (2338, Some(858147796), 2819705606)),
            ],
            over: None,
        },
        // Moved by item 4535 (a garrisoned worker whose owner has the
        // militia counts a third of the militia line's attack in a
        // building's arrows, `count_inside@0064dda0`): ammo 3,426 -> 3,330
        // and items 3,563 -> 3,491, named falls past the first partings.
        // Item 4545: leaders 1,956 -> 3,376, first 1956 -> 2811 (units).
        // run1784, the ranges take: on 1956 leaders range 310, record 2
        // (who=2), `make_list[k]` `t` ours 561, theirs 59, a Caravan at
        // `val` 980,392: `get_caravan_limit(1)` counts the mutual ally
        // who=0's city beside who=2's two (`006dca50`, `docs/CARAVAN.md`
        // §4). Builds 1,958 -> 3,356, units and guys 2,338 -> 2,811 and
        // 3,360, world 2,338 -> 3,360, the rest later with it.
        // Item 4554: units 2,811 -> 3,359, first 2811 -> 3359. run1784, the
        // ranges take: on 2811 units range 2319, record 70, who=1's
        // Artillery (TI 269) `unit_masks2` ours 0, theirs 0x40000, the
        // supply veto's mark (`Unit::process@00610bc0:535`,
        // `docs/SUPPLY.md`). The row's first parting is builds 3041.
        // Item 4556: builds 3,356 -> 3,360, first 3041 -> 3360. run1784, the
        // ranges take: on 3041 builds range 3157, record 2037, who=2's Taj
        // Mahal site (`TypeIndex` 0x21b) `construct_hits` ours 6017, theirs
        // 6023: `Wall::inc_time@0063fb60:48`..`56` refreshes a site in the
        // leader walk, ahead of the ammo list (`docs/CITIES.md` §3.4). The
        // row's first parting is units 3359.
        // Item 4560 (`Build::process@0061edf0`'s all-clear, a computer's
        // city emptying on its 60-frame phase with no stranger in sight):
        // ammo 3,659 -> 3,651, a named fall past the first partings; every
        // first parting unchanged.
        // Item 4559 (the eight pieces with no bay; row 83's are the
        // Anti-Aircraft Gun, 231, from 3997 and the Machine Gun, 73, from
        // 4252, both past the row's first parting, units 3359): goods 4,678
        // -> 4,572 (first 4618 -> 4572), a named fall; every other column
        // unmoved.
        // Item 4562: units 3,359 -> 3,645, first 3359 -> 3645; builds 3,360
        // -> 3,645; ammo 3,651 -> 3,684; groups 3,385 -> 3,662; guys 3,360
        // -> 3,645; leaders 3,376 -> 3,647; cities 3,576 -> 3,645; items
        // 4,069 -> 5,165; world 3,360 -> 3,650; goods 4,572 -> 4,272, a
        // named fall past the first partings. run1784, the ranges take: on
        // 3359 units range 7702, record 117, who=2's Biplane (`TypeIndex`
        // 0x11f) `orders.count` ours 1, theirs 0: the computer's sortie at
        // the Airbase `2/2018` on 3358 scores who=1's wonder `1/2026` (217)
        // over the city, out of the plane's reach, and adds no patrol
        // (`Object::do_launch@0064f3b0`, `64fa71`..`64fda4`). The row's
        // first parting is units 3645.
        // Item 4568: units 3,645 -> 3,662, first 3645 -> 3662; builds 3,645
        // -> 3,695; ammo 3,684 -> 3,710; guys 3,645 -> 3,663; leaders 3,647
        // -> 3,674; cities 3,645 -> 3,656; world 3,650 -> 3,668; items 5,165
        // -> 4,129 and goods 4,272 -> 4,155, named falls past the first
        // partings. run1784, the ranges take: on 3645 builds record 2029
        // (who=2) `city_down` ours -1, theirs 2036, and 2036's `city` ours 2,
        // theirs 1: who=2's city `2/2020` falls on 3644 and its Barracks
        // `2/2036` stays its owner's; `City::close@00737550` sends it to
        // `Build::find_city`, where ours had cleared the chain first. The
        // row's first parting is cities 3656.
        // Item 4570: cities 3,656 -> 3,693, first 3656 -> 3693; ammo 3,710
        // -> 3,711; goods 4,155 -> 4,148, a named fall past the first
        // partings (on the merged tree; world 3,668 unmoved). run1784, the ranges take: on 3656
        // cities record 8, who=1's city `1/2043` (taken from who=2 on 3644),
        // `assimilation_timer` ours 3644, theirs 3641, then 3638:
        // `Build::process@0061edf0:698` asks `has_general(this, 0, 0x164)`
        // and who=1's Citizen `1/15` (TI 356) walks into reach; ours read a
        // flag nothing wrote. The row's first parting is units, builds and
        // groups 3662.
        // Then item 4585 (a tower is halved only while its city has never
        // been attacked): goods 4,148 -> 4,087 agreeing, its first parting
        // 4087 standing; the row's first parting stands.
        // Then item 4608 (`Guy::set_all_pivots` bears an `ATTACK_GROUND`
        // order's figures on the order's point, aimed or not): items 4,129 -> 4,069 (first 4129 ->
        // 4053) and goods 4,087 -> 4,117 (first 4087 -> 4117), past the row's first parting 3662,
        // which stands.
        // Then item 4655 (`get_damage`'s recapture step reads the target
        // city's race, whoever owns the building): units 3,662 -> 3,706,
        // builds 3,695 -> 3,730 (first 3662 -> 3718), ammo 3,711 -> 3,747
        // (first 3665 -> 3706), deaths 3,672 -> 3,715, groups 3,662 ->
        // 3,746 (first -> 3733), guys 3,663 -> 3,706, leaders 3,674 ->
        // 3,746 (first -> 3714), cities 3,693 -> 3,751, items 4,069 ->
        // 4,893, goods 4,117 -> 4,166 (first -> 4155), world 3,668 ->
        // 3,706; the row's first parting is units, ammo, guys and world on
        // 3706.
        // Then item 4657 (`get_damage`'s step 17 takes the attacker's own
        // `ObjectData::attack`, no `attack()` override): on 3705's tick
        // decoys are struck and ranked under an object attack of 220, 200
        // or 190 where ours took 240, 220 or 210 (a probe, reverted whole).
        // The row's first parting moves 3706 -> 3715, deaths alone, whose
        // sum parts as before (ours 2424789091 -> 2495174764, theirs
        // 2467256425): units 3,706 -> 3,716, builds 3,730 -> 3,744 (first
        // 3718 -> 3744), ammo 3,747 -> 3,754 (first 3706 -> 3718), guys
        // 3,706 -> 3,716, world 3,706 -> 3,723, goods 4,166 -> 4,690 (first
        // 4155 -> 4690); leaders 3,746 -> 3,745 (first 3714 -> 3742) and
        // items 4,893 -> 4,164 (first 4893 -> 3986), named falls past the
        // parting.
        // Item 4573: the caravan killed on unfriendly ground restarts the
        // nearby trade road before choosing its death animation. Deaths
        // 3715 -> 3782; the first difference is units on 3716. Later
        // partial item and goods counts fall; see the item journal.
        // Item 4717 (`compare_target`'s detected-decoy arm, `64f2c1`..
        // `64f2f9`; run1845's packet at 3715): the Anti-tank Rifle 2/125
        // scores the decoy Light Tank 1/38 at 1, where the wrapped threat
        // product made it 376,354, and takes 1/24 (104,679). On 3716 units
        // record 1/24 `targeted` ours 0 -> 1, 1/38 ours 15 -> 14, as
        // theirs. Units 3,746 -> 3,753 (first 3716 -> 3753); the row's
        // first parting is leaders on 3751 (range 292, record 2,
        // `sites[k]` byte 20, ours 0x0a, theirs 0x02).
        // Item 4721 (`compute_site_stats`' distance loop walks the leader's
        // list to `+0x408`, which `Cities::capture_city@00733380:1157`–
        // `:1166` cuts of its trailing dead slots): who=2's city at (16, 34),
        // taken on 3644, kept its dead record at the list's tail, and ours
        // walked it on the 3751 sweep and scored all ten sites 0, so every
        // `rank` read 10; theirs (26, 43) 8,457,390, dist 4,050, rank 10, and
        // slot 0's rank 2. Leaders 3,751 -> 3,754, units 3,753 -> 3,775,
        // builds -> 3,779, guys -> 3,775, cities -> 3,796, deaths 3,782 ->
        // 3,811, world -> 3,776, items 4,069 -> 4,129, goods 4,078 -> 4,399;
        // ammo 3,796 -> 3,795 (first 3763 -> 3776), a named fall past the
        // parting. The row's first parting is groups (unmoved) and leaders
        // on 3754.
        // Item 4726 (`Object::take_damage@00652020`'s building arm asks the
        // struck building's type vslot `+0x90`, `Type::is_gather_type`,
        // before the city flag): on 3753 who=2's `2/273` strikes who=1's
        // gather building `1/2044` in the city of `1/2043`, bell clear, and
        // theirs pushes `[1/2043]` and rings it. On 3754 groups record 67
        // (who=1's slot 3) `num` ours 0 -> 1, `stamp` 3736 -> 3753,
        // `buildings` 0 -> 1, `last_group[1]` 0x46 -> 0x43; leaders record
        // 1 `flags` byte 3 ours 0x00 -> 0x02 (`0x2000000`), as theirs.
        // Groups 3,754 -> 3,808 (first 3754 -> 3783), leaders 3,754 ->
        // 3,782 (first 3754 -> 3778). The row's first parting is units and
        // guys on 3775 (unmoved).
        // Item 4732 (`Unit::check_target_path@005e22d0` reads the attack's
        // target as `objects[whom][ox]`, no `uid`): who=2's Rifleman
        // `2/114` chases who=1's dead Light Tank `1/38`; who=1's Albatross
        // takes number 38 on 3773, and on 3774's review theirs asks it and
        // returns 0, where ours took the corpse's arm 8 and re-aimed. On
        // 3775 units record 114 (who=2) `x` ours 7967 -> 7932, `y` 28348
        // -> 28344, `orders_x/y` (10008, 27192) -> (11928, 27000), path 3
        // -> 8 nodes, as theirs. Units 3,775 -> 3,792, guys and world ->
        // 3,793, builds 3,779 -> 3,793, ammo 3,795 -> 3,821, groups 3,808
        // -> 3,814, leaders 3,782 -> 3,814, cities 3,796 -> 3,816, items
        // 4,129 -> 4,617, goods 4,399 -> 4,418; deaths 3,811 unmoved. The
        // row's first parting is units on 3792.
        // Item 4736 (`ObjectsData::find_building@0065d260` skips an object
        // whose vslot `0x4c`, `flags & 4`, answers 0): who=1 places the
        // AIRDEFENSE site `1/2046` on 3783, nine tiles from its wonder
        // `1/2026`; on 3791 who=2's Airbase `2/2033` still scores the
        // wonder, out of reach, where ours skipped it for the site and sent
        // its five planes at who=1's city. On 3792 units record 90 (who=2's
        // Biplane `2/90`) `orders.count` ours 1 -> 0, as theirs. Units 3,792
        // -> 4,154, builds 3,793 -> 4,158, ammo 3,821 -> 4,122, deaths 3,811
        // -> 4,193, groups 3,814 -> 4,183, guys and world 3,793 -> 4,155,
        // leaders 3,814 -> 4,156, cities 3,816 -> 4,192, items 4,617 ->
        // 5,222, goods 4,418 -> 4,756; none fell. The row's first parting is
        // ammo on 4007.
        // Item 4759 (the Biplane's guns are the original's
        // `GraphicPieces::get_position@0090b750` sweep, `launch::GUNS`):
        // who=2's Biplane `2/117` (`TI` 287, air) faces 82° on 4007, and
        // ammo record 3's `launch_y` ours 27377 -> 27376, as theirs, `angle`
        // and `dx` with it. Ammo 4,122 -> 4,160; nothing else moved. The
        // row's first parting is units on 4154.
        // Item 4765 (`Unit::do_cast@005ebfe0`'s `5ec151`..`5ec182`: a dead
        // target hands the cast to its `get_captain`): who=2's Commando
        // `2/149` (`TI` 73, land) keeps its paid Sniper on the Riflemen
        // `1/57` when `1/58` dies on 4153. On 4154 units record 149
        // `orders.count` ours 1 -> 3, `dest_angle` -1073741824 -> 213319680,
        // `mana_burn` 0 -> 1000, as theirs. Units 4,154 -> 4,470, builds
        // 4,158 -> 4,678, ammo 4,160 -> 4,625, deaths 4,193 -> 4,624, groups
        // 4,183 -> 4,680, guys 4,155 -> 4,622, leaders 4,156 -> 4,627,
        // cities 4,192 -> 4,716, items 5,222 -> 5,329, goods 4,756 -> 5,503,
        // world 4,155 -> 4,488; none fell. The row's first parting is units,
        // guys and world on 4470.
        // Item 4769 (`Unit::swap_team@006118d0:72`: a bribed figure whose
        // copied `flags & 1` is clear takes `remove_from_world`, a live one
        // `set_new_location(…, 1, 1)`): who=2 bribes a Riflemen squad (`TI`
        // 100, land) on 4469 whose third figure is dead. On 4470 units
        // record 39 (`2/39`) `up` ours 41 -> -1, record 40 (`2/40`) guy
        // `last_angle` 1431655765 -> -1191444480, world record 1933's head
        // byte 0x29 -> 0x27, as theirs. Units 4,470 -> 4,624, guys 4,622 ->
        // 4,624, world 4,488 -> 4,624; nothing else moved. The row's first
        // parting is ammo, deaths, guys, units and world on 4624.
        // Item 4770 (`Unit::fight@005fd4d0`'s packer arm is
        // `find_new_target` whole, its add `find_nearby_target`'s one arm):
        // who=1's Artillery `1/103` (`TI` 269, land) re-searches on 4624
        // under its group's attack-move and keeps it. Units record 103
        // `orders.count` ours 1 -> 3, `path.length` 0 -> 7, `orders_x`
        // 12120 -> 11832, as theirs. Units 4,624 -> 4,815, builds 4,678 ->
        // 4,850, ammo 4,625 -> 4,815, deaths 4,624 -> 4,817, groups 4,680 ->
        // 4,858, guys 4,624 -> 4,815, leaders 4,627 -> 4,835, cities 4,716 ->
        // 4,945, world 4,624 -> 4,698; items 5,329 -> 5,222 and goods 5,503 ->
        // 5,206 fall past first partings that did not come earlier (items
        // 5222 stands, goods 4706 -> 4958). The row's first parting is world
        // on 4698.
        // Item 4778 (`Wall::start_me@0063d790(0)`: a twice-placed tile keeps
        // both bits while `find_building_placed_at(t, −1, o, who)` finds
        // another building over it): who=1's unstarted site `1/2048` goes
        // back on 4698 over who=2's unstarted Village `2/2042`. World range
        // 3624 (the mask), tiles (61..65, 77), ours 0x00 -> 0xc0, as theirs.
        // Units 4,815 -> 5,996, builds 4,850 -> 5,996, ammo 4,815 -> 5,997,
        // deaths 4,817 -> 5,996, guys 4,815 -> 5,996, leaders 4,835 -> 5,996,
        // world 4,698 -> 5,996; groups, cities, items and goods whole; none
        // fell. The row's first parting is guys and units on 5657.
        // Item 4782 (`Guy::inc_time@005d9e10`'s crew arm seats each crew
        // figure with `Guy::set_new_location(crew, des, 1)`, whose `1`
        // writes `last_x/y/z`): who=1's Artillery `1/103` (`TI` 269, land)
        // turns mid-swing on 5657, moving its tracked guy 1's seat. Units
        // range 3871 and guys range 780, record 103's guy `last_x` ours
        // 12006 -> 12004, `last_y` 27716 -> 27715, as theirs. Units 5,996 ->
        // 5,997, guys 5,996 -> 5,997; nothing else moved. The row's first
        // parting is builds, deaths, leaders and world on 5996.
        // Item 4784 (`Object::do_damage@0064a480:953`–`:1050`, the
        // Flamethrower's garrison arm): who=1's Flamethrower `1/180` (`TI`
        // 81, land) strikes who=2's Small City `2/2040` with `2/1` inside
        // on 5995; the arm ejects and burns three of who=2's Citizens. On
        // 5996 builds range 5003 `build_masks` ours 0x1030 -> 0x5030, leader
        // 2's `flags` 0x3 -> 0x800003 and `units_built` 205 -> 208, the
        // three scorched records `2/171`, `2/179`, `2/180` (piece 60127),
        // as theirs. Every line 6,001 of 6,001: the row is whole.
        moved: Some(Score {
            states: 6001,
            agreed: [6001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1778
    // row 103, as found 2026-11-21, ended by the original on 3294: 1 line whole; units 1,790 of
    // 3,295, first 1790; builds 1,854 of 3,295, first 1824; ammo 2,882 of 3,295, first 2860; deaths
    // 2,508 of 3,295, first 2508; groups 1,963 of 3,295, first 1963; guys 1,790 of 3,295, first
    // 1790; leaders 1,757 of 3,295, first 1757; cities 1,951 of 3,295, first 1951; items 2,728 of
    // 3,295, first 2728; goods 1,987 of 3,295, first 1987; world 1,791 of 3,295, first 1750.
    Some(FirstScore {
        last: Some(3294),
        found: Score {
            states: 3295,
            agreed: [
                1790, 1854, 3295, 2882, 2508, 1963, 1790, 1757, 1951, 2728, 1987, 1791,
            ],
            first: &[
                ("units", (1790, Some(4038452573), 1054592778)),
                ("builds", (1824, Some(512225234), 3008295372)),
                ("ammo", (2860, Some(1), 460261739)),
                ("deaths", (2508, Some(2009468066), 1)),
                ("groups", (1963, Some(321777859), 660866967)),
                ("guys", (1790, Some(2094189105), 2360396383)),
                ("leaders", (1757, Some(2828401504), 1487010739)),
                ("cities", (1951, Some(1722361204), 1721574772)),
                ("items", (2728, Some(3164999615), 3159232445)),
                ("goods", (1987, Some(1178399185), 1567683031)),
                ("world", (1750, Some(1825769550), 1731133486)),
            ],
            over: None,
        },
        // Item 4544: world 1,791 -> 1,792, first 1750 -> 1792. run1783, the
        // ranges take: on 1750 world range 1148, record 1124 (cell (44, 18)),
        // `flags` ROAD ours 0x80, theirs 0: a caravan's road whose goal was
        // popped past 0xc80 on 1749, laid on 1750 in theirs
        // (`astar_caravan_road`'s `6860af`, `docs/ROADS.md` §8.3).
        // Moved by item 4542 (`get_cost`'s locked-team wonder term, built on
        // row 63's leaf; row 103's two computers are allied too, no leaf read
        // here): leaders 1,757 -> 1,911; ammo 2,882 -> 2,900, deaths 2,508 ->
        // 2,510, items 2,728 -> 3,045; world first at 1792 as 4544 left it.
        // Item 4545 (the caravan limit's ally term), on the tree merged
        // with 4542: ammo 2,900 -> 2,899, a named fall past its first
        // parting at 2860, which stands.
        // Moved by item 4553 (built on row 63's leaf, `find_target`'s ally
        // arm reading `strong[8]`/`weak[8]`; row 103's two computers are
        // allied too, no leaf read here): units 1,790 -> 2,951, first 2910;
        // builds 1,854 -> 3,049, first 1824 -> 3049; ammo 2,900 -> 2,942;
        // deaths 2,510 -> 3,112; groups 1,963 -> 3,062, first 2557; guys
        // 1,790 -> 3,049; leaders 1,911 -> 3,093, first 2910; cities 1,951
        // -> 3,013, first 2910; items and goods whole (3,045, 1,987 ->
        // 3,295); world 1,792 -> 2,983. On the tree merged with 4545 (the
        // caravan limit's ally term): ammo 2,943, groups 3,058, cities
        // 3,017, every first parting as above.
        // Moved by item 4551 (`Group::kill` leaves the army record's `role`;
        // run1783's leaf, groups range 215, record 131 (who=2's army 1,
        // pool slot 3) on 2557, `role` ours 0x050500, theirs 0x150d00: the
        // Infantry `2/69` pushed out by `disembark_squad` on 2556 leaves its
        // `FOOT | INFANTRY` bits): groups 3,058 -> 3,059, first 2557 -> 3057.
        // Moved by item 4559 (the eight pieces with no bay; row 103's are the
        // Asian Armored Scout Car, piece 1224, `SAME_AS` 169 in
        // `sim::data::pivot`, and the Tank, 198. run1783's leaf on 2860, ammo
        // range 1, who=1's `1/223` (TI 218) `CHAR_ATTACK2` round left from
        // its own square, `launch.x` ours 0x..22f8, theirs 0x..2322): units
        // 2,951, builds 3,049, ammo 2,943, deaths 3,112, groups 3,059, guys
        // 3,049, leaders 3,093 and cities 3,017 -> 3,295, all whole to the
        // original's end; world 2,983 (first 2983) unmoved.
        // Moved by item 4567 (`Objects::kill_guy` clears by the figure's
        // cell's plain region, `docs/COLLISION.md` §2). run1783's leaf on
        // 2983, world range 6479, record 2358 (cell (18, 39)), `block.body`
        // bytes 21, 23, 25: ours 0xc0, 0x80, 0x80, theirs 0x40, 0, 0. Range
        // 6553 (record 2418) bytes 20, 22, 24: ours 1, theirs 0. who=1's
        // President `1/14` (TI 355 -> 357, aboard Freighter `1/120`) kills
        // crew figure 2 on the ocean half of coastal cell (18, 40): world
        // 2,983 -> 3,295, first 2983 -> none. **Row 103 whole, 12 of 12.**
        moved: Some(Score {
            states: 3295,
            agreed: [
                3295, 3295, 3295, 3295, 3295, 3295, 3295, 3295, 3295, 3295, 3295, 3295,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1779
    // row 123, as found 2026-11-21: 3 lines whole; units 3,020 of 6,001, first 2986; builds 2,977
    // of 6,001, first 2977; groups 2,977 of 6,001, first 2977; guys 3,294 of 6,001, first 3294;
    // leaders 3,294 of 6,001, first 3294; cities 3,376 of 6,001, first 3376; items 4,876 of 6,001,
    // first 4280; goods 5,449 of 6,001, first 5107; world 3,294 of 6,001, first 3294.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                3020, 2977, 6001, 6001, 6001, 2977, 3294, 3294, 3376, 4876, 5449, 3294,
            ],
            first: &[
                ("units", (2986, Some(2924321191), 783587750)),
                ("builds", (2977, Some(1963123823), 450488504)),
                ("groups", (2977, Some(4066703869), 4068538878)),
                ("guys", (3294, Some(3387158684), 8782212)),
                ("leaders", (3294, Some(66965636), 4273262857)),
                ("cities", (3376, Some(4268236955), 4286980252)),
                ("items", (4280, Some(3142337459), 3096200111)),
                ("goods", (5107, Some(562599133), 412652761)),
                ("world", (3294, Some(221010258), 2748209768)),
            ],
            over: None,
        },
        // Moved by item 4546 (`find_build`'s lap resets a cursor past the
        // leader's count to 2000 and starts at 2001; run1785's leaf, builds
        // range 261, record 2000, `queued` on 2977, ours 3, theirs 2: who=2
        // left `find_counters[0x1c]` at 2011, who=1's count (its mark),
        // and who=1's three `train_unit_with_cost` calls on 2976 went to
        // 2000, 2007, 2000 in ours, 2007, 2000, 2007 in theirs): builds and
        // groups 2,977 -> 6,001, units 3,020 -> 6,001, and every later line
        // with them; twelve lines whole.
        moved: Some(Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1780
    // row 143, as found 2026-11-21: 12 lines whole.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 6001,
            agreed: [
                6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001, 6001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// The fifth battery's line: games whole of the eight, and games taken.
/// Item 4538 made row 23 whole: 1 -> 2. Item 4546 made row 123 whole: 2 -> 3.
/// Item 4563 made row 63 whole: 3 -> 4. Item 4567 made row 103 whole: 4 -> 5.
/// Item 4572 made row 3 whole: 5 -> 6. Item 4784 made row 83 whole: 6 -> 7.
/// Item 4571 made row 43 whole: 7 -> 8.
#[cfg(test)]
pub(crate) const HELD_OUT_FIFTH_LINE: (usize, usize) = (8, 8);

/// The fifth battery (item 4527): three seats and one team of two a row.
#[cfg(test)]
pub(crate) const FIFTH: Battery = Battery {
    label: "Parity held out, fifth",
    item: 4527,
    run: 1773,
    table: &HELD_OUT_FIFTH,
    scores: &SCORES_FIFTH,
    scores_name: "SCORES_FIFTH",
    line: HELD_OUT_FIFTH_LINE,
    frames: 6000,
};

/// **The spent batteries, folded into the headline** (DECISIONS 150 §1).
/// A battery is spent once a lane has read a parting off one of its rows
/// (entry 145 §2); its `now` column then counts in `Parity:` row by row,
/// by [`whole_now`], beside the six and the sample, and its found column
/// never folds. The first, second and third were spent on `43ee59434`;
/// the fourth since item 4517 read row 75's ammo (`b52f075dd`); the fifth
/// since item 4534 read row 23's leaders off run1781 (`3875a22b9`), added
/// by the pass of 2026-11-22 seven landings late (DECISIONS 151 §2); the
/// sixth since item 4575 read row 133's leaders off run1797; the seventh
/// since item 4613 read row 28's units off run1813. A
/// battery declared and not yet spent stays off this list, and
/// `a_battery_with_a_row_s_leaf_test_is_spent` says when one joins.
#[cfg(test)]
pub(crate) const SPENT: &[&Battery] = &[&FIRST, &SECOND, &THIRD, &FOURTH, &FIFTH, &SIXTH, &SEVENTH];

/// **The sixth eight, as declared** (item 4566, before any file): rows 13,
/// 33, …, 153 of `lobbies_on_disk`, each the human (tribe 4, slot 0)
/// against the row's computer, with [`HELD_OUT_SIXTH_SEATS`]' seat and team
/// added on the page; `MAP_SIZE 2` every row. Each is played to
/// [`SIXTH_FRAMES`] with the human scripted ([`HELD_OUT_SIXTH_HUMANS`]),
/// as `run1788 + k` for `HELD_OUT_SIXTH[k]`.
#[cfg(test)]
pub(crate) const HELD_OUT_SIXTH: [HeldOut; 8] = [
    HeldOut {
        row: 13,
        capture: "gamelog-run1099-amazon-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 8; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 9; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; King Philip II",
        ],
        digest: 0xa3ba0971242490d1,
    },
    HeldOut {
        row: 33,
        capture: "gamelog-run1158-greatsahara-turkish-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 8; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Mehmed II Khan Gazi",
            "flags 1; tribe 10; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
        ],
        digest: 0x6881f8e264299440,
    },
    HeldOut {
        row: 53,
        capture: "gamelog-run1259-eastindies-inca-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 2; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
            "flags 1; tribe 13; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Tsar Peter the Great",
        ],
        digest: 0x46151db7b179fa2a,
    },
    HeldOut {
        row: 73,
        capture: "gamelog-run1335-greatsahara-british-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 14; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
        ],
        digest: 0xe82e30c3c76842f0,
    },
    HeldOut {
        row: 93,
        capture: "gamelog-run1396-greatlakes-german-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 12; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 15; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Queen Himiko",
        ],
        digest: 0xe88fb61345008795,
    },
    HeldOut {
        row: 113,
        capture: "gamelog-run1515b-lane2-lobby-leak-cover0-clickfree.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 16; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; King Dangun",
        ],
        digest: 0x62787d8643bf3323,
    },
    HeldOut {
        row: 133,
        capture: "gamelog-run831-greatsahara-mongol-alltech-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 17; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Batu Khan",
            "flags 1; tribe 18; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Tadodaho",
        ],
        digest: 0x3f5c8efb3780555a,
    },
    HeldOut {
        row: 153,
        capture: "gamelog-run983-greatlakes-roman-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 6; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Marcus Aurelius",
            "flags 1; tribe 19; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Crazy Horse",
        ],
        digest: 0xcf0f26b2da326655,
    },
];

/// **The sixth's humans, as declared** (item 4566, before any file): each
/// row's [`Scripted`] human as [`script_rule`] reads it off the row's start
/// built from the page's block. No row is idle (a row the rule refused
/// would be recorded idle, and this table would say so): every start has a unit `0`
/// with a heading in its own region, a building `2000`, the Citizen and
/// the Farm available and affordable, and a clear Farm site within
/// [`FARM_REACH`] tiles of the capital.
#[cfg(test)]
pub(crate) const HELD_OUT_SIXTH_HUMANS: [Scripted; 8] = [
    // row 13
    Scripted {
        scout: 0,
        scout_to: sim::Pos { x: 37176, y: 35736 },
        capital: 2000,
        builder: 5,
        farm_at: sim::Pos { x: 38112, y: 34464 },
    },
    // row 33
    Scripted {
        scout: 0,
        scout_to: sim::Pos { x: 8184, y: 31128 },
        capital: 2000,
        builder: 13,
        farm_at: sim::Pos { x: 5280, y: 30048 },
    },
    // row 53
    Scripted {
        scout: 0,
        scout_to: sim::Pos { x: 22008, y: 41880 },
        capital: 2000,
        builder: 3,
        farm_at: sim::Pos { x: 18912, y: 39840 },
    },
    // row 73
    Scripted {
        scout: 0,
        scout_to: sim::Pos { x: 10488, y: 30360 },
        capital: 2000,
        builder: 10,
        farm_at: sim::Pos { x: 6240, y: 29088 },
    },
    // row 93
    Scripted {
        scout: 0,
        scout_to: sim::Pos { x: 43320, y: 41112 },
        capital: 2000,
        builder: 10,
        farm_at: sim::Pos { x: 42912, y: 41568 },
    },
    // row 113
    Scripted {
        scout: 0,
        scout_to: sim::Pos { x: 6648, y: 29592 },
        capital: 2000,
        builder: 11,
        farm_at: sim::Pos { x: 3168, y: 29856 },
    },
    // row 133
    Scripted {
        scout: 0,
        scout_to: sim::Pos { x: 34872, y: 37272 },
        capital: 2000,
        builder: 8,
        farm_at: sim::Pos { x: 37728, y: 34464 },
    },
    // row 153
    Scripted {
        scout: 0,
        scout_to: sim::Pos { x: 5880, y: 31896 },
        capital: 2000,
        builder: 4,
        farm_at: sim::Pos { x: 2208, y: 30624 },
    },
];

/// **The sixth battery's scores**, `HELD_OUT_SIXTH[k]` played as
/// `run1788 + k` (item 4566): `None` until the original has played it. The
/// found column is pinned once and never re-pinned; it is the estimate
/// (DECISIONS 151 §6, 152 §4). Scored on `38bfbab38`'s tree and pinned on
/// the merged tree `3b59df526`, where 43 commits of the base moved later
/// lines of rows 53, 93 and 133 and no row's first parting.
#[cfg(test)]
pub(crate) const SCORES_SIXTH: [Option<FirstScore>; 8] = [
    // run1788
    // row 13, as found 2026-11-22: 2 lines whole; units 7,675 of 12,001, first 7675; builds 7,675
    // of 12,001, first 7675; ammo 11,075 of 12,001, first 9001; groups 7,675 of 12,001, first 7675;
    // guys 7,675 of 12,001, first 7675; leaders 7,751 of 12,001, first 7751; cities 8,001 of
    // 12,001, first 8001; items 8,561 of 12,001, first 8561; goods 8,473 of 12,001, first 8286;
    // world 7,676 of 12,001, first 7676; reach 7,675 of 12,001 states, 6,001 of 6,001 in the first
    // 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                7675, 7675, 12001, 11075, 12001, 7675, 7675, 7751, 8001, 8561, 8473, 7676,
            ],
            first: &[
                ("units", (7675, Some(1817632919), 4097706533)),
                ("builds", (7675, Some(2607812443), 456200029)),
                ("ammo", (9001, Some(1), 2054097555)),
                ("groups", (7675, Some(2026795161), 1961455771)),
                ("guys", (7675, Some(3912017497), 3171329874)),
                ("leaders", (7751, Some(3296775262), 3204434973)),
                ("cities", (8001, Some(3206817740), 3243124685)),
                ("items", (8561, Some(759187207), 770721545)),
                ("goods", (8286, Some(1321043981), 1349879823)),
                ("world", (7676, Some(2649672179), 2530724234)),
            ],
            over: None,
        },
        // Moved by item 4616 (`Army::find_target`'s probe marks the human's
        // Farm `0/2007` seen by the prober before `action_attack`: on 7675
        // `ever_seen` ours 1 against theirs 3, and each of the six took a
        // MOVE_TO for theirs' ATTACK, `unit_masks` +4, `guy_flags` +0x20):
        // 2 -> 12 lines whole, the row whole; every line's first parting
        // (7675, 7676, 7751, 8001, 8286, 8561, 9001) -> whole.
        moved: Some(Score {
            states: 12001,
            agreed: [12001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1789
    // row 33, as found 2026-11-22: 1 line whole; units 2,411 of 3,944, first 2411; builds 2,483 of
    // 3,944, first 2448; ammo 3,279 of 3,944, first 2849; deaths 2,910 of 3,944, first 2910; groups
    // 2,566 of 3,944, first 2566; guys 2,412 of 3,944, first 2412; leaders 2,433 of 3,944, first
    // 2433; cities 2,411 of 3,944, first 2411; items 3,414 of 3,944, first 3103; goods 3,119 of
    // 3,944, first 2907; world 2,414 of 3,944, first 2414; reach 2,411 of 3,944 states, 2,411 of
    // 3,944 in the first 6,001.
    Some(FirstScore {
        last: Some(3943),
        found: Score {
            states: 3944,
            agreed: [
                2411, 2483, 3944, 3279, 2910, 2566, 2412, 2433, 2411, 3414, 3119, 2414,
            ],
            first: &[
                ("units", (2411, Some(3090837024), 2794807023)),
                ("builds", (2448, Some(835850070), 3087470893)),
                ("ammo", (2849, Some(2591427256), 1)),
                ("deaths", (2910, Some(1951075586), 1)),
                ("groups", (2566, Some(1395743986), 2512936357)),
                ("guys", (2412, Some(1974607008), 839983040)),
                ("leaders", (2433, Some(2744254649), 2938699901)),
                ("cities", (2411, Some(2537762736), 2569744296)),
                ("items", (3103, Some(529023019), 3376233514)),
                ("goods", (2907, Some(3516364582), 3470227234)),
                ("world", (2414, Some(3160934879), 3182954975)),
            ],
            over: None,
        },
        // Moved by item 4583 (`do_trade`'s link gate, `5ed97a`..`5ed9b9`,
        // and `LAB_005eda11`'s ungated `think_caravan(1)`, run1800): the row's
        // first parting 2411 (units and cities) is gone. Every line but ammo
        // is whole to 3,943; ammo 3,279 -> 3,927, parting first on 3386 (ours'
        // ammo sum 3321501423, theirs 3301971689).
        // Moved by item 4591 (piece 49's bays, the original's `get_position`
        // sweep on run1579's packet; run1801's ammo range 4 on 3386, who=2's
        // Musketeers `2/25` `launch.x` ours 6906, theirs 6907): ammo 3,927 ->
        // 3,944. **Whole**, twelve lines to the original's end 3,943.
        moved: Some(Score {
            states: 3944,
            agreed: [
                3944, 3944, 3944, 3944, 3944, 3944, 3944, 3944, 3944, 3944, 3944, 3944,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1790
    // row 53, as found 2026-11-22: 1 line whole; units 3,358 of 12,001, first 3358; builds 3,732 of
    // 12,001, first 3732; ammo 3,992 of 12,001, first 3795; deaths 3,819 of 12,001, first 3707;
    // groups 3,716 of 12,001, first 3716; guys 3,358 of 12,001, first 3358; leaders 3,707 of
    // 12,001, first 3707; cities 3,825 of 12,001, first 3825; items 9,173 of 12,001, first 4574;
    // goods 3,923 of 12,001, first 3832; world 3,707 of 12,001, first 3707; reach 3,358 of 12,001
    // states, 3,358 of 6,001 in the first 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                3358, 3732, 12001, 3992, 3819, 3716, 3358, 3707, 3825, 9173, 3923, 3707,
            ],
            first: &[
                ("units", (3358, Some(992329593), 1194311501)),
                ("builds", (3732, Some(2175428037), 986670026)),
                ("ammo", (3795, Some(684788378), 1)),
                ("deaths", (3707, Some(1220611515), 3817282588)),
                ("groups", (3716, Some(3464512650), 3450219541)),
                ("guys", (3358, Some(479939638), 3928181788)),
                ("leaders", (3707, Some(3179845721), 3311573076)),
                ("cities", (3825, Some(4087239103), 2717798815)),
                ("items", (4574, Some(3301772440), 3298888854)),
                ("goods", (3832, Some(2135290454), 2227565146)),
                ("world", (3707, Some(2727186382), 2158397478)),
            ],
            over: None,
        },
        // Moved by item 4589 (`Guy::move`'s moving walk, row 73's word),
        // past the row's first parting 3358, which stands: ammo 3,992 ->
        // 3,918 and items 9,173 -> 9,154, named falls; deaths 3,819 -> 3,880.
        // No first parting moved.
        // Then item 4608 (`Guy::set_all_pivots` bears an `ATTACK_GROUND`
        // order's figures on the order's point, aimed or not): ammo 3,918 -> 3,880, deaths 3,880 ->
        // 3,810, groups 3,716 -> 3,726, leaders 3,707 -> 3,715, cities 3,825 -> 3,951, items 9,154
        // -> 8,940, goods 3,923 -> 3,865, world 3,707 -> 3,721; all past the row's first parting
        // 3358, which stands.
        // Then item 4660 (the stored heights: `Wall::init`'s `update_z`
        // walk refreshes only the chained land units round the building,
        // `crate::units::stored_z`): on 3358 who=2's Phalanx `2/76` (TI 133,
        // land, on no cell's chain) keeps `z` 22 under Smelter `2/2040`'s
        // terraform as theirs, where ours read the ground's 29, and its
        // figure 21 for 24. The row's first parting moves: units 3,358 ->
        // 3,713 and guys 3,358 -> 3,713; ammo 3,880 -> 4,137, deaths 3,810
        // -> 3,939; items 8,940 -> 8,907, a named fall past the parting.
        // Then item 4667 (`Unit::resolve_unit_collision`'s step 1: a
        // self-destructing unit rams what it collides with, `Sim::ram`): on
        // 3712's tick who=1's Fire Raft `1/49` (TI 334, sea), bumping who=2's
        // `2/108`, fires and sinks as theirs (run1835), where ours turned to
        // an attack order. The row's first parting moves 3713 -> 3716,
        // leaders alone: units 3,713 -> 3,916, builds 3,732 -> 3,958, ammo
        // 4,137 -> 5,111, deaths 3,939 -> 4,579, groups 3,726 -> 3,991, guys
        // 3,713 -> 3,935, leaders 3,715 -> 3,716, cities 3,951 -> 4,017,
        // items 8,907 -> 9,274, goods 3,865 -> 4,177, world 3,721 -> 3,935.
        // Then item 4671 (`take_damage`'s kill arm plunders only for a live
        // killer, its `ObjectData +0x8 & 1`): on 3715's tick who=1's Fire
        // Raft `1/66` (TI 334, sea), closed by its own ram, sinks who=2's
        // Transport Barge `2/108` (TI 320) carrying The Despot `2/19`, and
        // theirs pays nothing where ours paid `GENERAL_PLUNDER` 100 in
        // wealth (run1835: leaders range 221, who=1's `bucket[2]`, ours
        // 0x49f6, theirs 0x4992 on 3716). The row's first parting moves 3716
        // -> 3935 (units, guys, world): units 3,916 -> 3,935, leaders 3,716
        // -> 3,951, goods 4,177 -> 4,450; ammo 5,111 -> 4,148 and deaths
        // 4,579 -> 4,110, named falls past the parting (their first partings
        // 3936 and 3953 stand). Then item 4741 (`find_attack_pos`'s unit
        // sweep keeps a land asker on its own region against a sea target,
        // `local_3c`): on 3935 who=2's Archers `2/68`..`70` (TI 171, land)
        // lose the Dromon `1/68` (TI 324, sea) from range, and theirs' sweep
        // finds no spot on the archers' land, so `fight` searches and the
        // squad takes the Merchant `1/25` (run1847: units range 4459, record
        // 68 `flags` ours 0x01, theirs 0x81; range 4464 `near_o` ours 68,
        // theirs 25). The row's first parting moves 3935 -> 4092 (ammo):
        // units 3,935 -> 4,093, builds 3,958 -> 4,099, deaths 4,110 -> 4,170,
        // groups 3,991 -> 4,156, guys 3,935 -> 4,093, leaders 3,951 -> 4,117,
        // cities 4,017 -> 4,151, items 9,274 -> 9,536, world 3,935 -> 4,096;
        // ammo 4,148 -> 4,120 and goods 4,450 -> 4,242, named falls past the
        // parting (ammo's first 3936 -> 4092, goods' 4064 -> 4189).
        // Then item 4749 (`Ammo::do_damage@00678060:98`-`:100`: a round
        // whose `check_hit` pair is its own shooter takes the puncture arm,
        // two draws and the stick): on 4091's tick who=1's Village `1/2013`
        // drops its round at `2/78` inside its own footprint, and theirs
        // keeps it in slot 1 as spent (run1847: ammo range 0, record 1,
        // `flags` ours absent, theirs 0x01, `whom 1 ox 2013`, `cur_time` 0
        // on 4092), where ours closed it with no draw. The row's first
        // parting moves 4092 -> 4742 (groups): units 4,093 -> 5,499, builds
        // 4,099 -> 5,514, ammo 4,120 -> 5,362, deaths 4,170 -> 5,457, groups
        // 4,156 -> 5,404, guys 4,093 -> 5,501, leaders 4,117 -> 5,523,
        // cities 4,151 -> 5,629, items 9,536 -> 10,946, goods 4,242 ->
        // 5,693, world 4,096 -> 5,501. Then item 4746's merge (row 88's
        // `push_group_slot`: a push onto an emptied army's slot is one
        // record, the army's) took row 53's groups word with it: groups
        // 5,404 -> 5,513, first 4742 -> 5513, and the row's first parting
        // moves 4742 -> 4758 (ammo). Re-pinned by item 4753; with that
        // commit's `pool.rs` reversed, groups parts on 4742 at the old sums.
        // Then item 4753 (a round leaves from its figure's own point):
        // who=2's drifting Dromon `2/28`'s round on 4757 leaves (39780,
        // 29996) as theirs' (run1847: ammo slot 5 on 4758, launch `y` ours
        // 29997, theirs 29996). The row's first parting moves 4758 -> 5039
        // (ammo): ammo 5,362 -> 5,368.
        // Then item 4755 (row 133's word: a building's round leaves from
        // its stored `z`, and a target building is aimed at it), scored on
        // the tree that carries both: ammo 5,368 -> 5,630 (first 5039 ->
        // 5512; the record on 5039 is not read); no other line moves. The
        // first parting moves 5039 -> 5275 (deaths).
        // Then item 4757 (`Ammo::do_damage@00678060`'s splash walks spiral
        // cells and each cell's chain from its head, not the units vector):
        // on 5274 who=1's Fire Raft `1/139` (TI 334, sea) sinks who=2's
        // Transport Barges `2/192` and `2/180` (TI 320, sea), both in cell
        // (19, 14) and chained `2/192` first, and ours pools `2/192`'s death
        // in slot 1 as theirs (run1847: deaths record 1 on 5275, `o` ours
        // 180, theirs 192, x 14976 / 15216, anim 18 both; record 2 the
        // other way). Deaths 5,457 -> 5,531, first 5275 -> 5517; the row's
        // first parting moves 5275 -> 5499 (units).
        // Then item 4757's second rule (`Unit::target_opportunity
        // @005fffc0`'s `QUEUE_NEW` arm only when the yield left no order):
        // on 5499 who=1's defensive `1/121` (TI 209) and `1/163` (TI 171)
        // yield their attacks to the barge `2/209` and keep their
        // `ATTACK_TO`s under `QUEUE_FIRST` as theirs (run1847: units record
        // 121 `unit_masks` ours 8720398, theirs 8720396; `path.length` 0 /
        // 18; record 163 8654860 / 8654862). The row's first parting moves
        // 5499 -> 5511 (units, guys, leaders): units 5,499 -> 5,511, builds
        // 5,514 -> 5,527, guys 5,501 -> 5,511, world 5,501 -> 5,512, goods
        // 5,693 -> 5,703; ammo 5,630 -> 5,512, deaths 5,531 -> 5,517,
        // cities 5,629 -> 5,601 and items 10,946 -> 10,057, named falls past
        // the parting.
        // Item 4789 (the chase review's `is_on_map` is "inside nothing"):
        // `1/122` re-aims at the dead barge `2/209` on 5511 as theirs
        // (`2/19.targeted` ours 5, theirs 4; who=1 `retargets` 2 / 1;
        // `near_o` 106 / 127; `unit_masks2` 16 / 0). The first parting moves
        // 5511 -> 5646 (leaders): units 5,511 -> 6,332, builds 5,527 ->
        // 6,347, ammo 5,512 -> 7,558, deaths 5,517 -> 6,334, groups 5,513 ->
        // 6,332, guys 5,511 -> 6,333, leaders 5,523 -> 5,739, cities 5,601
        // -> 6,553, items 10,057 -> 11,996, goods 5,703 -> 10,303, world
        // 5,512 -> 6,333.
        moved: Some(Score {
            states: 12001,
            agreed: [
                6332, 6347, 12001, 7558, 6334, 6332, 6333, 5739, 6553, 11996, 10303, 6333,
            ],
            first: &[
                ("units", (6332, Some(2160293672), 3098518530)),
                ("builds", (6333, Some(3463284894), 367036573)),
                ("ammo", (6335, Some(1673539598), 834416784)),
                ("deaths", (6334, Some(1678821550), 1605617837)),
                ("groups", (6332, Some(17664317), 2427680479)),
                ("guys", (6333, Some(3210370265), 4037042945)),
                ("leaders", (5646, Some(3609757306), 772048442)),
                ("cities", (6553, Some(2928111865), 2869653538)),
                ("items", (6609, Some(3313306780), 3319073952)),
                ("goods", (6481, Some(3960271589), 3677680353)),
                ("world", (6333, Some(3881314505), 1077619425)),
            ],
            over: None,
        }),
    }),
    // run1791
    // row 73, as found 2026-11-22: 1 line whole; units 1,563 of 3,438, first 1563; builds 1,569 of
    // 3,438, first 1569; ammo 2,593 of 3,438, first 2557; deaths 2,604 of 3,438, first 2604; groups
    // 1,678 of 3,438, first 1678; guys 1,564 of 3,438, first 1564; leaders 1,576 of 3,438, first
    // 1576; cities 1,563 of 3,438, first 1563; items 2,589 of 3,438, first 1949; goods 2,460 of
    // 3,438, first 2353; world 1,566 of 3,438, first 1566; reach 1,563 of 3,438 states, 1,563 of
    // 3,438 in the first 6,001.
    Some(FirstScore {
        last: Some(3437),
        found: Score {
            states: 3438,
            agreed: [
                1563, 1569, 3438, 2593, 2604, 1678, 1564, 1576, 1563, 2589, 2460, 1566,
            ],
            first: &[
                ("units", (1563, Some(4059076565), 2125891403)),
                ("builds", (1569, Some(146391282), 1875296499)),
                ("ammo", (2557, Some(4190309544), 1)),
                ("deaths", (2604, Some(1), 2113539492)),
                ("groups", (1678, Some(3126200451), 1300891790)),
                ("guys", (1564, Some(374263833), 1839451683)),
                ("leaders", (1576, Some(1096030747), 4201978914)),
                ("cities", (1563, Some(4048038473), 2512136249)),
                ("items", (1949, Some(1693995504), 1774735860)),
                ("goods", (2353, Some(326399801), 337934141)),
                ("world", (1566, Some(563759280), 2466466211)),
            ],
            over: None,
        },
        // Moved by item 4574 (the Manchu Riflemen's three keys, piece 67, from
        // 2689, past the row's first parting 1563, which stands): ammo 2,593
        // -> 2,592 (on 2784 ours' ammo sum 1 -> 3490584490, theirs 1) and
        // items 2,589 -> 2,557, named falls; goods 2,460 -> 2,476 (3041..=3056,
        // ours 711751501 -> 665614155, theirs 665614155). No first parting moved.
        // Moved by item 4583 (`do_trade`'s link gate, run1800: on 1563 who=2's
        // Caravan `2/31`, homed on who=1's city 3, is refused and given its
        // order again, partnerless, as theirs): units 1,563 -> 2,779 and
        // cities 1,563 -> 2,801, the row's first parting now units 2779 (ours'
        // sum 2333664493, theirs 4092650740) and guys 2779. Every column
        // moved; see `docs/journal/2026-11-23-item-4583.md`.
        // Moved by item 4589 (`Guy::move`'s moving walk is `CHAR_ATTACKWALK`
        // for an aimed fire-on-the-move type, `docs/ANIM.md` §16: on 2779
        // who=2's ARMOREDCAR `2/70`, idled by its guard stand, is put back on
        // the attack walk; guy record 70 `cur_anim` ours 7 -> 10, theirs 10,
        // `end_time` 26 -> 30, theirs 30): units and guys 2,779 -> 3,438, and
        // every line but ammo whole to the original's end 3437; ammo 2,788
        // -> 3,280, the row's first parting now ammo 3279 (ours' sum
        // 3061199017, theirs 3074240683). Every column moved; see
        // `docs/journal/2026-11-23-item-4589.md`.
        // Moved by item 4595 (a release at a gone target still takes a
        // `graph_index`, `docs/COMBAT.md` §24.4: on 3278 who=2's Armored Car
        // `2/32`, on `CHAR_ATTACKWALK` at the gone Citizen `0/4`, reaches
        // `Objects::add_ammo`, which counts 1008 while `Ammo::init` refuses
        // the round; on 3279 range 7, record 4, `graph_index` ours 1008 ->
        // 1009, theirs 1009): ammo 3,280 -> 3,438, and the row whole on all
        // twelve lines to the original's end 3437.
        moved: Some(Score {
            states: 3438,
            agreed: [
                3438, 3438, 3438, 3438, 3438, 3438, 3438, 3438, 3438, 3438, 3438, 3438,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1792
    // row 93, as found 2026-11-22: 1 line whole; units 2,342 of 12,001, first 2342; builds 2,688 of
    // 12,001, first 2686; ammo 3,799 of 12,001, first 2692; deaths 3,464 of 12,001, first 2775;
    // groups 2,740 of 12,001, first 2740; guys 2,686 of 12,001, first 2686; leaders 2,698 of
    // 12,001, first 2689; cities 2,974 of 12,001, first 2871; items 4,832 of 12,001, first 3127;
    // goods 4,140 of 12,001, first 3157; world 2,691 of 12,001, first 2691; reach 2,342 of 12,001
    // states, 2,342 of 6,001 in the first 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                2342, 2688, 12001, 3799, 3464, 2740, 2686, 2698, 2974, 4832, 4140, 2691,
            ],
            first: &[
                ("units", (2342, Some(1169777861), 259155158)),
                ("builds", (2686, Some(547053547), 644243435)),
                ("ammo", (2692, Some(1859606587), 696997629)),
                ("deaths", (2775, Some(2882887954), 2321178662)),
                ("groups", (2740, Some(4287796956), 1715573666)),
                ("guys", (2686, Some(384424200), 3607616169)),
                ("leaders", (2689, Some(3893770918), 226245285)),
                ("cities", (2871, Some(3617272752), 3487511460)),
                ("items", (3127, Some(2121282860), 2092447016)),
                ("goods", (3157, Some(2924123420), 3056768288)),
                ("world", (2691, Some(2608492097), 2791665259)),
            ],
            over: None,
        },
        // Moved by item 4574 (the Fighters 242 and 243 from 4749, the
        // Anti-Aircraft Battery 233 from 4894, the Howitzer 222 from 8297 and
        // the Asian Heavy Machine Gun 1131 from 8406, all past the row's first
        // parting 2342, which stands): ammo 3,799 -> 3,924, 386 states gained
        // and 261 lost, the first on 5210 (ours' ammo sum 3991153570 -> 1,
        // theirs 1: no round in flight). No first parting moved.
        //
        // Moved by item 4577 (run1799's ranges: `process_healing`'s
        // President arm, `005e0670:179`, heals on an allied or unowned cell;
        // who=1's Volksgrenadiers `1/39` beside the President `1/17` take
        // `healing` 20 on 2342, units range 1359, record 39, ours 0, theirs
        // 20, and `1/40`'s point goes): units 2,342 -> 2,686, the row's first
        // parting 2342 -> 2686 (units, builds and guys on one state); ammo
        // 3,924 -> 4,263; deaths 3,464 -> 3,406, items 4,832 -> 3,127 and
        // goods 4,140 -> 3,056 (first 3157 -> 3056), all past 2686; ours'
        // walk now holds `game_over` from 9522, theirs plays to 12,000.
        //
        // Moved by item 4583 (`do_trade`'s link gate and `scale`'s wrapped
        // product, measured on the tree merged with 4577): ammo 4,263 ->
        // 4,267, past the row's first parting 2686, which stands; the arm is
        // not split between the two. No first parting moved.
        // Then item 4585 (a tower is halved only while its city has never
        // been attacked), on the tree merged with 4583: ammo 4,267 ->
        // 3,785, deaths 3,406 -> 2,967, ours' `game_over` 9522 -> 9533; the
        // row's first parting 2686 stands.
        // Then item 4594 (a computer's city past half its hits calls a
        // citizen to repair it), on the tree merged with the base at
        // `9d1f92690`: ammo 3,785 -> 3,426, deaths 2,967 -> 2,914, ours'
        // `game_over` 9533 -> 11572; no first parting moved.
        // Then item 4590 (`compare_target`'s raid `/20` asks the target's
        // finished bit, `WallData::is_active`; run1803's packet scores the
        // unfinished Small City `2/2027` at 1613 for the Bazooka `1/31`):
        // the first parting 2686 -> 2962 (units range 6364, record 77,
        // `order.type` ours 10, theirs 0x80); builds 2,688 -> 3,078, guys
        // 2,686 -> 2,967, every line forward; ours' `game_over` 11572 -> 9802.
        // Then item 4606 (the units line walks an `ATTACK_GROUND` order,
        // `AttackGroundOrder::walk_data@00487a60`: who=2's `2/77`, TI 271,
        // land, fired, `(12984, 22872, 0, 1)`): units 2,962 -> 2,965, the
        // row's first parting 2962 -> 2965 (range 1786, record 38,
        // `targeted` ours 2, theirs 1); no other line moved. Cities 3,367 ->
        // 3,376 (first 3376) was measured on the base `b6c90c0a9` before the
        // fix, a merge's, not this item's.
        // Then item 4608 (`Guy::set_all_pivots` bears an `ATTACK_GROUND`
        // order's figures on the order's point, aimed or not): builds 3,078 -> 3,026, ammo 3,483 ->
        // 3,323, deaths 3,632 -> 3,008, groups 3,002 -> 3,004, items 5,437 -> 3,954 (first 3468 ->
        // 3146), goods 4,397 -> 4,117, ours' `game_over` 9802 -> 11109; all past the row's first
        // parting 2965 (units), which stands, and guys 2966 stands.
        // Then item 4657 (`get_damage@00644130`'s step 17 calls
        // `ObjectData::attack@006469f0` directly at `644a04`, so the decoy's
        // `max(attack, base) × 1000` takes no `UnitData::attack` override,
        // `Sim::object_attack`): on 2964's tick who=2's Infantry `2/51` (TI
        // 102, land) scores the decoy `1/38` (TI 258) at 20,000 as theirs
        // (run1830b), where ours' Citizen arm made 260 of its 240 and
        // 594,950, and picks as theirs. The row's first parting moves 2965
        // -> 3058, units alone: units 2,965 -> 3,108, builds 3,026 -> 3,269,
        // ammo 3,323 -> 3,879, deaths 3,008 -> 3,612, groups 3,004 -> 3,473,
        // guys 2,967 -> 3,416, leaders 2,983 -> 3,449, cities 3,376 ->
        // 3,707, items 3,954 -> 6,297, goods 4,117 -> 4,563, world 2,975 ->
        // 3,184; ours' `game_over` 11109 -> none, both play to 12,000.
        // Then item 4681 (`relink_squad`'s whole-squad arm leaves every dead
        // figure its own captain, `UnitData::get_captain@00610ab0` reading
        // `o` for `o_up < 0`): the round of who=1's dead Volksgrenadier
        // `1/39` (TI 109, land) lands on the Howitzer `2/77` on 3057 under
        // 39, as theirs (run1799's units range 5933, record 77, `damage_o`
        // ours 41, theirs 39 on 3058). The row's first parting 3058 -> 3089
        // (units and world): units 3,108 -> 3,203; ammo 3,879 -> 3,819,
        // deaths 3,612 -> 3,433 and items 6,297 -> 5,761, named falls past
        // 3089; goods 4,563 -> 4,615.
        // Then item 4685 (`Unit::close@0060ee50` zeroes `param_1` at `:592`
        // when its draw arm does not run, so a decoy's `Object::close`
        // takes `remove_from_world` whatever `blocks_while_dead` says):
        // who=1's decoy Tiger Tank `1/38` (TI 258, land), killed on 3089's
        // tick, leaves the chain over the Bazooka `1/35` (TI 140) on cell
        // (16, 29), as theirs (run1799's units range 1417, record 35, `up`
        // ours 38, theirs −1; world range 1780, record 1756, cell byte 8
        // ours 0x26, theirs 0x23, on 3089). The row's first parting 3089 ->
        // 3269 (builds, which stands): units 3,203 -> 4,130 (first 4130),
        // world 3,184 -> 4,181 (first 4181), ammo 3,819 -> 4,639, deaths
        // 3,433 -> 4,197, groups 3,473 -> 4,167, guys 3,416 -> 4,180,
        // leaders 3,449 -> 4,174 (first 3441 -> 3524), cities 3,707 ->
        // 4,221, items 5,761 -> 6,516, goods 4,615 -> 4,797.
        // Then item 4688 (`Object::take_damage@00652020`'s air skip reads
        // the attacker's `flags & 1` first, `00652367`): who=2's Nuclear
        // Missile `2/106` (TI 315, air), closed on its own impact, lands
        // 6311 on who=1's Statue of Liberty site `1/2031` on 3268 and cuts
        // its `job_counter` to 0, as theirs (run1799's builds range 1383,
        // record 2031, `job_counter..demolition` byte 0: ours 305196,
        // theirs 0; `construct_hits` ours 8614, theirs 6051, on 3269). The
        // row's first parting 3269 -> 3524 (leaders, which stands): builds
        // 3,269 -> 4,136 (first 4132), ammo 4,639 -> 4,728; items 6,516 ->
        // 6,513, a named fall past its first, 6187.
        // Then item 4692 (`Build::close@00628980:316` calls
        // `Wonders::close_wonder` inside the close, not at the objects' pass
        // end): who=2's Hanging Gardens `2/2028`, killed on 3523, clears its
        // entry and walks who=2's `wonder_mark` 1 -> 0 on the block, as
        // theirs (run1799's leaders range 266, record 2, `who..ally_mask`
        // byte 1052, `wonder_mark` `+0x424`: ours 1, theirs 0, on 3524). The
        // row's first parting 3524 -> 4130 (units, which stands): leaders
        // 4,174 -> 4,175 (first 3524 -> 4166), ammo 4,728 -> 5,285, deaths
        // 4,197 -> 4,398; items 6,513 -> 6,510, a named fall past its first,
        // 6187; ours' `game_over` none -> 10873, theirs plays to 12,000.
        // Then item 4718 (`find_nearby_target@00648da0`'s siege-city arm
        // tests the find's `ObjectData +0x8 & 0x20`, set on the `VILLAGE`
        // lineage at placement): who=1's Howitzer `1/41` (TI 272, land), on
        // its attack-move, finds who=2's unbuilt Small City `2/2027` on 4129
        // and adds it mandatory, as theirs (run1799's units range 1208,
        // record 41, `order.attack` byte 8, `mandatory`: ours 0, theirs 1,
        // on 4130). The row's first parting 4130 -> 4154 (builds): units
        // 4,130 -> 4,242 (first 4219), builds 4,136 -> 4,198, groups 4,167
        // -> 4,362, guys 4,180 -> 4,242, cities 4,221 -> 4,351, items 6,510
        // -> 6,717, goods 4,797 -> 5,464, world 4,181 -> 4,288; ammo 5,285
        // -> 4,787 and deaths 4,398 -> 4,325, named falls past 4154 (their
        // firsts 4190 -> 4289 and 4197 -> 4325); items' first 6187 -> 6009,
        // past 4154; leaders stands; ours' `game_over` 10873 -> none, both
        // play to 12,000.
        // Then item 4720 (`Unit::do_repair@005ee420` reads
        // `construct_time(1)`, `push 1` at `0x5ee6f7`, which returns the
        // walked `constr_time` before the President's arm): who=1's Citizen
        // `1/24` (TI 50, land) mends who=1's Small City `1/2039`, its
        // President near, at period 418 (54000), not 314 (40601), as theirs
        // (run1799's builds range 1764, record 2039, `myhits..launch_frames`
        // byte 4, `damage`'s low byte: ours 38, theirs 37, on 4154). The
        // row's first parting 4154 -> 4219 (units and guys, which stand):
        // builds 4,198 -> 4,310 (first 4310), leaders 4,175 -> 4,317 (first
        // 4166 -> 4312).
        // Then item 4725 (`Unit::do_air_physics@005e86d0:219`'s
        // `Guy::set_angle(guy 0, heading, 1)` writes `last_angle` beside
        // `angle`): who=2's Fighter `2/141` (TI 293, air), launched from its
        // Airbase on 4219, takes its first step's angle into `last_angle`
        // (run1799's units range 7874 and guys range 1532, record 141 `guy`
        // bytes 22..23, `last_angle`'s high half: ours 0x0000, theirs
        // 0x0183, on 4219). The row's first parting 4219 -> 4235 (units and
        // guys): units 4,242 -> 4,243, guys 4,242 -> 4,243.
        // Then item 4730 (`Unit::init@00612100:549` leaves a fixed-wing
        // figure's `z` as its number's dead occupant stored it): who=2's
        // Fighter `2/112` (TI 293, air), born inside its Airbase on 4235,
        // holds the 528 its dead Citizen `2/112` (TI 50) was held at by a
        // terraform, not the 539 the ground there reads (run1799's units
        // range 6888 and guys range 1365, record 112 `guy` bytes 12 and 104,
        // `z` and `last_z`: ours 539, theirs 528, on 4235). The row's first
        // parting 4235 -> 4288 (units, guys and world): units 4,243 ->
        // 4,288, guys 4,243 -> 4,288; past it ammo 4,787 -> 4,763, items
        // 6,717 -> 6,187 (first 6009 -> 6187), goods 5,464 -> 5,608 (first
        // 4720 -> 4459).
        // Drift past the parting, re-pinned by the pass of 2026-11-27
        // (`tools/repin_held.py`, DECISIONS 160 §3) so a lane's first score
        // prints only its own: ammo 4,763 -> 5,139, goods 5,608 -> 5,373,
        // ours' end none -> 10848, on other rows' rules (items 4740 to 4755).
        // Then item 4733 (`UnitData::is_corner@0060a040` answers 0 on an
        // object whose `flags & 1` is clear, and `Object::close@00647160`
        // zeroes a wreck's): who=2's Bazooka `2/80` (TI 139, land) steps onto
        // the SW corner of who=1's dead Tiger Tank `1/26` (TI 258) with its
        // own NE on 4287's tick and is refused (run1799's units range 5079 and
        // guys range 1160, record 80: `x` ours 15682, theirs 15672, `y` 17607
        // against 17640, on 4288). The row's first parting 4288 -> 4645
        // (units, guys, groups and world): units 4,288 -> 4,645, guys 4,288
        // -> 4,645, world 4,288 -> 4,645, groups 4,362 -> 4,645 (first 4334
        // -> 4645), builds 4,310 -> 4,688, deaths 4,325 -> 4,704, leaders
        // 4,317 -> 4,664, cities 4,351 -> 4,961; past it ammo 5,139 -> 5,768,
        // items 6,187 -> 6,393 (first 6187 -> 5857), goods 5,373 -> 5,946,
        // ours' end 10848 -> 10791.
        // Then item 4763 (`Group::refresh_group_order@00713a50` reads the
        // taker's own `form_id` at `713ac0`, written before its `normalize`
        // prunes): who=1's army 1 (group 66) drops the dead Bazooka `1/69`
        // (TI 140) and the President `1/17` (TI 355, land) takes the block
        // over with `form_id` 31, so it slides by the MG42 `1/53`'s (18, 15)
        // (run1799's groups range 92, record 66: `off_x[0]` ours 0, theirs
        // −18, `off_y[0]` −30 against −6, on 4645). The row's first parting
        // 4645 -> 4806 (units, guys, groups, leaders and world): units, guys,
        // groups and world 4,645 -> 4,806, builds 4,688 -> 4,808, ammo 5,768
        // -> 5,829, deaths 4,704 -> 4,917, leaders 4,664 -> 4,815, cities
        // 4,961 -> 5,151, items 6,393 -> 6,555 (first 5857 -> 6187); past it
        // goods 5,946 -> 5,488 (first 4718 -> 5488), ours' end 10791 -> none.
        // Item 4767 (a follower blocked by an enemy hands it to its group,
        // `do_group_move`'s follower tail): who=1's `1/87` (TI 63, land)
        // steps into who=2's Flamethrower `2/101` (TI 131) on 4806, and group
        // 66 takes `Group::action_attack(…, QUEUE_FIRST, 0)` (run1799's units
        // range 367, record 2, `1/2`'s `orders_x` ours 10968 -> 26108,
        // `orders_y` 5256 -> 8005, `path.length` 33 -> 1, as theirs). The
        // row's first parting 4806 -> 4812 (units, guys and ammo): units and
        // guys 4,806 -> 4,812, groups 4,806 -> 4,841, world 4,806 -> 4,813,
        // leaders 4,815 -> 4,823, builds 4,808 -> 4,836 (first 4808 -> 4821);
        // past it ammo 5,829 -> 5,354, deaths 4,917 -> 4,814, cities 5,151 ->
        // 4,961, items 6,555 -> 5,850, goods 5,488 -> 5,689 (first 5596).
        // Item 4771 (every captain read takes its action order's target,
        // `Sim::action_attack_target`): `finish_insert` appends `ATTACK 2/88`
        // behind captain `1/2`'s head `ATTACK 2/101` on 4812, and its
        // followers `1/16`, `1/26` (TI 109) take 101 as theirs (run1799's
        // units range 634, record 16, `order.target` `ox` ours 88 -> 101,
        // `uid` 126 -> 139; likewise `1/100`, `1/110`, `1/116`..`1/119`).
        // The first parting stays 4812 (units: the approach moves of `1/90`,
        // `1/92`, `1/100`, `1/116`); builds 4,836 -> 4,841, groups 4,841 ->
        // 4,859 (first 4840 -> 4849), leaders 4,823 -> 4,825, cities 4,961
        // -> 5,151, items 5,850 -> 6,187, goods 5,689 -> 5,950; past it ammo
        // 5,354 -> 5,332.
        // Item 4779 (`fight`'s reload gate reads the attack order's target,
        // not `combat.target`): the flak `1/109` (TI 283) on 4811, recharging
        // 22 on a fresh order at `2/101`, guy 0 still aimed at `2/58`, rolls
        // theirs' idle, so the road search's jitter and the scatters after it
        // take theirs' draws (on the base 4811 spent 440 draws in ours, 458 in
        // theirs; run1799's ammo record 3, `1/93` at `2/88`, `land_y` ours
        // 17828 -> 17833, as theirs). The first parting stays 4812 (units: `1/90`'s approach,
        // item 4775's); ammo first 4812 -> 4814, guys 4812 -> 4813 (4,812 ->
        // 4,813), leaders 4,825 -> 4,828, ours' end 10826 -> none; past the
        // first parting builds 4,841 -> 4,840, ammo 5,356 -> 5,280, cities
        // 5,151 -> 4,961, goods 5,950 -> 5,804 (first 5596 -> 5594).
        // Item 4775 (`do_attack` reads the dispatched order's target and
        // mandatory byte, not `combat.target`): the Supply Wagon `1/90` (TI
        // 63) stands off its head `ATTACK 2/101` on 4811, not the `2/88` a
        // `QUEUE_LAST` append wrote into the copy (run1799's units record
        // 90, `order.move` `x` ours 20568 -> 19368, `y` 16632 -> 15480, as
        // theirs). The first parting stays 4812 (units: the Volksgrenadiers
        // `1/92`, `1/100`, `1/116`'s approach); leaders 4,828 -> 4,839, goods
        // 5,804 -> 5,953 (first 5594 -> 5599); past the first parting ammo
        // 5,280 -> 5,208, items 6,187 -> 6,089 (first 6187 -> 5928).
        // Item 4785 (`fight` chases the order's target, not `combat.target`):
        // the Volksgrenadiers `1/92` (TI 109) chase under the head `ATTACK
        // 2/101` on 4811, not the `2/88` the copy names, and `1/100`,
        // `1/116` take the spots behind it (run1799's units record 92,
        // `order.move` `x` ours 17688 -> 18072, `y` 15192 -> 14712; record
        // 100 18024/14616 -> 14616/12648; record 116 14664/12648 ->
        // 18072/15720, as theirs). The first parting 4812 -> 4817 (units);
        // builds 4,840 -> 4,854, guys 4,813 -> 4,819, world 4,813 -> 4,819,
        // leaders first 4813 -> 4835 (4,839 -> 4,837), ours' end none ->
        // 11118; past the first parting ammo 5,208 -> 5,422, deaths 4,814
        // -> 5,127, groups 4,859 -> 4,870, cities 4,961 -> 5,015, items
        // 6,089 -> 6,688, goods 5,953 -> 6,299.
        // Then item 4757 (the splash walks spiral cells and each cell's
        // chain from its head, row 53's word): ammo 5,423 -> 5,428 past the
        // row's first parting 4817, which stands (5,423 with the index walk
        // restored by mutation).
        // Item 4787: `fight`'s
        // dropped attack calls `find_new_target` whole, so the Aggressive
        // Flamethrowers `1/93`, `1/98` and `1/106` (TI 131) take their find
        // `QUEUE_NEW` on 4817 (units records 93, 98, 106, `orders.count`
        // ours 4 -> 1, `path.length` 1 -> 0, theirs). The first parting
        // 4817 -> 4819 (units); builds 4,854 -> 4,848 (first 4854 -> 4848),
        // groups 4,870 -> 4,920 (first 4849 -> 4905), cities 5,015 ->
        // 5,151 (first 4958 -> 5151), leaders 4,837 -> 4,836, ours' end
        // 11118 -> 10753; past the first parting ammo 5,425 -> 5,823,
        // deaths 5,127 -> 4,943, items 6,688 -> 6,560, goods 6,299 -> 5,667.
        // Item 4793: `detect_unit_collision`'s attackers' soft row measures
        // to the action order's target, not `combat.target`, so `1/45` (TI
        // 109) walks soft past its group-mate `1/119` on 4818 (units record
        // 45, `collide_o` ours 119 -> -1, `x` 23788 -> 23838, `unit_masks`
        // 262220 -> 1310732, theirs). The first parting 4819 -> 4839
        // (ammo); units 4,819 -> 4,840, guys and world 4,819 -> 4,840 and
        // 4,842, builds 4,848 -> 4,918, leaders 4,836 -> 4,844, ours' end
        // 10753 -> none; past the first parting deaths 4,943 -> 5,590,
        // groups 4,920 -> 4,872, cities 5,151 -> 4,961, items 6,560 ->
        // 6,735, goods 5,667 -> 5,718, ammo 5,823 -> 5,854.
        // Item 4804: `Guy::execute_events`' attack arm aims a release at the
        // head order's pair, not the copy. The Armored Scout Car `1/107`
        // (TI 219) releases at time 3 on 4838 under head `ATTACK 2/96` with
        // the copy on the gone `2/88` (ammo record 5 on 4839: ours a who=2
        // round, `o` 55 -> theirs' `o` 107, `ox` 96, launch (18544, 16109)).
        // The first parting 4839 -> 6058 (units); builds 4,918 -> 6,983,
        // ammo 5,854 -> 7,703, deaths 5,590 -> 7,605, groups 4,872 -> 6,965,
        // guys 4,840 -> 6,916, leaders 4,844 -> 6,976, cities 4,961 ->
        // 7,176, items 6,735 -> 7,097, goods 5,718 -> 7,194, world 4,842 ->
        // 6,955, ours' end none -> 10978.
        // Item 4805: `Unit::move_step`'s four bounds tests come before the
        // probe. The Armored Scout Car `2/159` (TI 218) at the west edge
        // proposes (-11, 21989) on sim-frame 6057 and no longer sweeps it
        // (units record 159 on 6058, `unit_masks` ours 0x14000a -> theirs
        // 0x4000a). The first parting 6058 -> 6651 (units); units 6,911 ->
        // 7,814, builds 6,983 -> 7,443, ammo 7,703 -> 8,023, deaths 7,605 ->
        // 7,898, groups 6,965 -> 7,963, guys 6,916 -> 7,856, leaders 6,976
        // -> 7,809, cities 7,176 -> 7,865, items 7,097 -> 8,205, goods 7,194
        // -> 8,561, world 6,955 -> 7,812, ours' end 10978 -> none.
        moved: Some(Score {
            states: 12001,
            agreed: [
                7814, 7443, 12001, 8023, 7898, 7963, 7856, 7809, 7865, 8205, 8561, 7812,
            ],
            first: &[
                ("units", (6651, Some(892875391), 2526556816)),
                ("builds", (7443, Some(3223883457), 2358416357)),
                ("ammo", (7877, Some(84547226), 1651971925)),
                ("deaths", (7898, Some(1705542960), 1709933873)),
                ("groups", (7963, Some(3154922032), 2399554129)),
                ("guys", (7856, Some(4245474089), 3209350347)),
                ("leaders", (7809, Some(3647347815), 2022841463)),
                ("cities", (7810, Some(235429429), 3940376087)),
                ("items", (8205, Some(3742308729), 3725007221)),
                ("goods", (8183, Some(1467192699), 2049676678)),
                ("world", (7812, Some(1858021518), 3855952021)),
            ],
            over: None,
        }),
    }),
    // run1793
    // row 113, as found 2026-11-22: 1 line whole; units 2,259 of 4,573, first 2259; builds 2,338 of
    // 4,573, first 2323; ammo 3,335 of 4,573, first 2941; deaths 3,087 of 4,573, first 2993; groups
    // 2,470 of 4,573, first 2470; guys 2,259 of 4,573, first 2259; leaders 2,351 of 4,573, first
    // 2351; cities 2,259 of 4,573, first 2259; items 3,176 of 4,573, first 2526; goods 4,081 of
    // 4,573, first 2666; world 2,261 of 4,573, first 2261; reach 2,259 of 4,573 states, 2,259 of
    // 4,573 in the first 6,001; ours' game over from 4118.
    Some(FirstScore {
        last: Some(4572),
        found: Score {
            states: 4573,
            agreed: [
                2259, 2338, 4573, 3335, 3087, 2470, 2259, 2351, 2259, 3176, 4081, 2261,
            ],
            first: &[
                ("units", (2259, Some(3462201175), 3106729391)),
                ("builds", (2323, Some(52058802), 98261619)),
                ("ammo", (2941, Some(1), 3925806276)),
                ("deaths", (2993, Some(1), 1927744677)),
                ("groups", (2470, Some(939459940), 872023246)),
                ("guys", (2259, Some(1132056778), 3749433370)),
                ("leaders", (2351, Some(417477691), 3343529196)),
                ("cities", (2259, Some(6368709), 3892456893)),
                ("items", (2526, Some(2178306644), 2195608150)),
                ("goods", (2666, Some(1648268551), 1581946117)),
                ("world", (2261, Some(1332653642), 414756426)),
            ],
            over: Some(4118),
        },
        // Moved by item 4574 (the Carabineer, piece 140 as 139's rows, from
        // 3047, past the row's first parting 2259, which stands): ammo 3,335
        // -> 3,336, on 4017 (ours' ammo sum 1731922939 -> 1, theirs 1). No
        // first parting moved.
        // Moved by item 4583 (`do_trade`'s link gate, run1800): the row's
        // first parting 2259 is gone and ours' game over at 4118 with it. Every
        // line but cities is whole to 4,572; cities 2,259 -> 3,995, parting on
        // 3995 (ours' sum 1934313053, theirs 1933788765).
        // Moved by item 4592 (a city's `vans` in the order the links were
        // made, run1802's ranges: cities range 11, record 0, `vans[k]`, byte
        // 4, `who` ours 1, theirs 2 on 3995; who=1's city 0 holds who=2's
        // `2/3` before who=1's own `1/3`): cities 3,995 -> 4,573. **The row
        // is whole, twelve lines of twelve, 4,573 of 4,573 to the original's
        // end.**
        moved: Some(Score {
            states: 4573,
            agreed: [
                4573, 4573, 4573, 4573, 4573, 4573, 4573, 4573, 4573, 4573, 4573, 4573,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1794
    // row 133, as found 2026-11-22: 1 line whole; units 1,162 of 6,085, first 1162; builds 958 of
    // 6,085, first 958; ammo 2,517 of 6,085, first 1485; deaths 1,484 of 6,085, first 1484; groups
    // 1,242 of 6,085, first 1242; guys 1,162 of 6,085, first 1162; leaders 956 of 6,085, first 956;
    // cities 1,376 of 6,085, first 1376; items 1,614 of 6,085, first 1614; goods 1,758 of 6,085,
    // first 1758; world 1,197 of 6,085, first 1197; reach 956 of 6,085 states, 956 of 6,001 in the
    // first 6,001.
    Some(FirstScore {
        last: Some(6084),
        found: Score {
            states: 6085,
            agreed: [
                1162, 958, 6085, 2517, 1484, 1242, 1162, 956, 1376, 1614, 1758, 1197,
            ],
            first: &[
                ("units", (1162, Some(3743709245), 4104174444)),
                ("builds", (958, Some(696106489), 657638887)),
                ("ammo", (1485, Some(1244795671), 1)),
                ("deaths", (1484, Some(1), 3470790278)),
                ("groups", (1242, Some(2943953166), 3106154756)),
                ("guys", (1162, Some(23336544), 1735796580)),
                ("leaders", (956, Some(1209252435), 1776794036)),
                ("cities", (1376, Some(1412642287), 1429550575)),
                ("items", (1614, Some(3614982968), 3623633722)),
                ("goods", (1758, Some(4286740555), 139819094)),
                ("world", (1197, Some(1966726756), 3748257716)),
            ],
            over: None,
        },
        // Moved by item 4575 (the nuke arm skips an enemy researching the
        // Missile Shield: who=2 lists a Jet Fighter, not an ICBM, on 956),
        // the first parting 956 -> 1757; then by item 4585 (a tower is
        // halved only while its city has never been attacked: who=2 lists
        // no Bunker in its capital on 1757): units 1,758 -> 1,905, builds
        // 1,758 -> 1,905, ammo 2,738 -> 2,680 (first 2179 -> 2184), deaths
        // 2,524 -> 2,382 (first 2375 -> 2382), groups 1,821 -> 2,067, guys
        // 1,758 -> 1,906, leaders 1,757 -> 1,905, cities 1,758 -> 1,951,
        // items 2,185 -> 2,676 (first 2051 -> 2310), goods 1,827 -> 2,418
        // (first 1758 -> 2418), world 1,758 -> 1,906; the first parting is
        // units, builds and leaders on 1905. Then by item 4594 (a computer's
        // city past half its hits calls a citizen to repair it: who=2's
        // `2/72` repairs its capital `2/2000` from 1904): units 1,905 ->
        // 2,126 (first 1905 -> 1906), builds 1,905 -> 2,166, ammo 2,680 ->
        // 2,770 (first 2184 -> 2198), deaths 2,382 -> 2,529 (first 2382 ->
        // 2380), groups 2,067 -> 2,319, guys 1,906 -> 2,199, leaders 1,905
        // -> 2,228 (first 2212), cities 1,951 -> 2,526 (first 2297), items
        // 2,676 -> 2,464 (first 2310 -> 2464), goods 2,418 -> 2,403 (first
        // 2418 -> 2403), world 1,906 -> 2,234 (first 2215); the first
        // parting is units alone on 1906. Then by item 4597 (a computer's
        // repair swarm walks under `MOVE_TO`, `local_40` being 3 for
        // `BUILD_AT` alone: `2/72`'s `order.type` ours 3, theirs 1 on 1906,
        // both 1 now): units 2,126 -> 2,199 (first 1906 -> 2199); no other
        // line moved, and the first parting is builds alone on 2166. Then by
        // item 4602 (an anti-air building winds on its sighting, `near_o`,
        // not its target, and its turret turns at its aim: who=2's SAM
        // `2/2027` on 2166 `recharging` ours 0, theirs 1, on 2167
        // `job_counter` ours 0x40000000, theirs 0x42040000; both agree
        // now): units 2,199 -> 2,245 (first 2199 -> 2245), builds 2,166 ->
        // 2,351 (first 2166 -> 2351), ammo 2,770 -> 2,794, deaths 2,529 ->
        // 2,598 (first 2380 -> 2443), groups 2,319 -> 2,351 (first 2319 ->
        // 2351), guys 2,199 -> 2,351 (first 2199 -> 2351), leaders 2,228 ->
        // 2,245 (first 2212 -> 2245), cities 2,526 -> 2,442 (a fall past its
        // first parting, 2297 on both), items 2,464 -> 3,222 (first 2464 ->
        // 3035), goods 2,403 -> 2,721 (first 2403 -> 2721), world 2,234 ->
        // 2,352 (first 2215 -> 2352); the first parting is ammo alone on
        // 2198. Then by item 4604 (an anti-air building's `missile="1"`
        // round flies `Ammo::init`'s spline at 150 from its node's
        // measured launch: the SAM `2/2027`'s first rocket on 2198,
        // launch ours (9024, 27264, 479), theirs (9079, 27270, 688), traj
        // ours 1, theirs 2; both agree now): units 2,245 -> 2,351 (first
        // 2245 -> 2351), ammo 2,794 -> 3,015 (first 2198 -> 2408), deaths
        // first 2443 -> 2442 (past the parting), leaders 2,245 -> 2,367
        // (first 2245 -> 2297), cities 2,442 -> 2,543, items 3,222 -> 3,007
        // (a fall past the parting, first 3035 -> 3007), goods 2,721 ->
        // 4,316 (first 2721 -> 3258); the first parting is cities and
        // leaders on 2297. Then by item 4607 (every Temple's close fixes
        // the borders, built or not, `Build::close@00628980`'s `is(0x1b5)`
        // at `0x628d2c`: who=1 razes who=2's Temple site `2/2009` on frame
        // 2295, and on 2297 who=0's `reg_terr[1]` ours 741, theirs 0, city
        // 1's `bordering` ours 3, theirs 0; both agree now): leaders 2,367
        // -> 2,423 (first 2297 -> 2413), cities 2,543 -> 2,550 (first 2297
        // -> 2448); the first parting is units, builds, groups and guys on
        // 2351. Then by item 4610 (`check_orphaned_buildings` walks the
        // sites by object number, `006c9f20`'s `iVar9` from `obj_base`: on
        // 2350 who=2's one idle citizen `2/11` went to the started site
        // `2/2003` (uid 112) in theirs and to `2/2033` (uid 69, an earlier
        // slot) in ours; on 2351 units range 3699, record 11, `x` ours
        // 10632, theirs 10608, `y` 33096 against 33104; builds range 2085,
        // record 2003, `build_masks` ours 8584, theirs 392; group 132's
        // `facing` ours 1, theirs 0; all agree now): units 2,351 -> 2,376,
        // builds 2,351 -> 2,370, ammo 3,015 -> 2,980 and deaths 2,598 ->
        // 2,442 (falls past the parting), groups 2,351 -> 2,447, guys 2,351
        // -> 2,399, goods 4,316 -> 4,136, world 2,352 -> 2,400; the first
        // parting is builds alone on 2370. Then by item 4620
        // (`City::find_buildings` walks by owner and object number,
        // `007384c0`'s `+0x1ec`/`+0x1f0` lists from `obj_base`: who=2's
        // Village `2/2026` finishes on 2370 and sweeps `2/2008` (slot 28)
        // and the site `2/2007` (slot 92); builds range 2661, record 2026,
        // `city_down` ours 2008, theirs 2007; range 2221, record 2007, ours
        // -1, theirs 2008; range 2259, record 2008, ours 2007, theirs -1; all
        // agree now): builds 2,370 -> 2,432 (first 2370 -> 2432); no other
        // line moved, and the first parting is units alone on 2376. Then by
        // item 4628 (`get_damage`'s rocky step reads the target's cell
        // `WData.flags & 8`, `644c85`..`644cf2`, run1819's packet: the
        // Redoubt `1/2025`'s blow on the Elite Special Forces `2/0` on 2375
        // is 18 -> 11; units range 3283, record 0, `damage` ours 47, theirs
        // 40 on 2376; both 40 now): units 2,376 -> 2,440 (first 2376 ->
        // 2440), builds 2,432 -> 2,451 (first 2432 -> 2451), ammo 2,980 ->
        // 3,045 (first 2408 -> 2440), deaths 2,442 -> 2,612 (first 2442 ->
        // 2457), groups 2,447 -> 2,445 (a fall past the parting, first 2447
        // -> 2445), guys 2,399 -> 2,440 (first 2399 -> 2440), leaders 2,423
        // -> 2,447 (first 2413 -> 2445), cities 2,550 -> 2,583 (first 2448
        // -> 2583), items 3,007 -> 2,753 and goods 4,136 -> 3,674 (falls
        // past the parting, first 3007 -> 2753 and 3258 -> 2685), world
        // 2,400 -> 2,440 (first 2400 -> 2440); the first parting is units,
        // ammo, guys and world on 2440. Then by item 4632 (the emplaced
        // weapon's latch takes its head order's `FIGHT_REENTRY`,
        // `Unit::fight@005fd4d0:92`-`100`: who=1's Flamethrower `1/115`, TI
        // 131, on 2439 with `recharging` 30 and its attack's `flags` 16
        // walks past the reload gate in theirs and turns; ours stood and
        // swung, one draw `Guy::set_anim+0xf2f < Guy::move+0x166` over
        // theirs' 25; units range 3114, record 115, `angle` ours
        // 1206124544, theirs 1183514624 on 2440, the guy's `cur_anim` 12
        // against 8 and `hold_attack` 0 against 1; all agree now): units
        // 2,440 -> 2,543 (first 2440 -> 2543), ammo 3,045 -> 3,143 (first
        // 2440 -> 2547), deaths 2,612 -> 2,563 (a fall past the parting,
        // first 2457 stands), groups 2,445 -> 2,685 (first 2445 -> 2685),
        // guys 2,440 -> 2,543 (first 2440 -> 2543), leaders 2,447 -> 2,749
        // (first 2445 -> 2608), cities 2,583 -> 2,978 (first 2583 -> 2978),
        // items 2,753 -> 3,148 (first 2753 -> 3007), goods 3,674 -> 3,983
        // (first 2685 -> 3322), world 2,440 -> 2,680 (first 2440 -> 2680);
        // the first parting is builds alone on 2451.
        // Then item 4608 (`Guy::set_all_pivots` bears an `ATTACK_GROUND`
        // order's figures on the order's point, aimed or not): units 2,543 -> 2,643 (first 2543 ->
        // 2566) and guys 2,543 -> 2,677 (first 2543 -> 2677), past the row's first parting 2451
        // (builds), which stands.
        // Then item 4655 (`get_damage`'s recapture step reads the target
        // city's race, `:477`-`:494`, whoever owns the building: on 2450 the
        // SAM `2/2027`'s rocket, its target `1/70` dead, strikes who=2's own
        // capital `2/2000` for 44, not 22; builds range 2180, record 2000,
        // `damage` ours 5,963, theirs 5,985 on 2451, both 5,985 now): builds
        // 2,451 -> 2,768 (first 2451 -> 2689), ammo 3,143 -> 3,144, leaders
        // 2,749 -> 2,751 (first 2608 -> 2751), goods 3,983 -> 3,961 (a fall
        // past the parting), ours' end none -> 6040; the first parting is
        // deaths alone on 2457.
        // Then item 4659 (`get_damage`'s building arm writes `dtype` 3 when
        // `BuildData::get_shot` is 4, the Redoubt's alone: on 2456 who=1's
        // Redoubt `1/2025` kills who=2's Elite Special Forces `2/0`; deaths
        // slot 7 on 2457, `cur_anim` ours 17, theirs 19, `place.angle` ours
        // 0xbd69188d, theirs 0xe9b90000, impact angle ours 100.0, theirs
        // 38.0, all agree now): deaths 2,563 -> 3,206 (first 2457 -> 3206);
        // the first parting is ammo alone on 2547.
        // Then item 4663 (the Attack Helicopter's pod rows fitted at every
        // heading, `launch::GUNS` piece 261: who=1's `1/14` faces 319° on
        // 2546 and fires node 0's rocket on `2/22`; ammo range 7, record 2,
        // `launch.x` ours 17415, theirs 17414 on 2547, both 17414 now):
        // ammo 3,144 -> 3,187 (first 2547 -> 3160), ours' end 6040 ->
        // 6039; the first parting is units alone on 2566.
        // Then item 4666 (`Unit::process`'s anti-air arm, `611629`..
        // `61167a`: an `ANTI_AIR` unit on its sixteen-frame phase marks the
        // Special Forces `is_jammed` finds; who=1's AA unit `1/75`, TI 284,
        // on 2565 marks who=2's `2/22`, TI 77; units range 4407, record 22,
        // `unit_masks2` ours 0x4080, theirs 0x4088 on 2566, both 0x4088
        // now): units 2,643 -> 2,677 (first 2566 -> 2677); no other line
        // moved, and the first parting is units and guys on 2677.
        // Then item 4669 (`Farms::inc_time`'s gate is the object at the
        // record's number: who=2's dead Farm 2003 rolls once the type-106
        // building that took 2003 is finished on 2675, one crop draw ours
        // lacked; on 2677 units range 4225, record 18, guy `cur_anim` ours
        // 0, theirs 1, and range 4469, record 21, ours 1, theirs 0, all
        // agree now): units 2,677 -> 3,479 (first 2677 -> 3479), builds
        // 2,768 -> 3,511 (first 2689 -> 3497), ammo 3,187 -> 3,492 (first
        // 3160 -> 3492), deaths 3,206 -> 3,638 (first 3206 -> 3638),
        // groups 2,685 -> 3,546 (first 2685 -> 3546), guys 2,677 -> 3,479
        // (first 2677 -> 3479), leaders 2,751 -> 3,546 (first 2751 ->
        // 3530), cities 2,978 -> 3,619 (first 2978 -> 3619), items 3,148
        // -> 6,017 (first 3007 -> 5741), goods 3,961 -> 4,518 (first 3322
        // -> 4476), world 2,680 -> 3,479 (first 2680 -> 3479), ours' end
        // 6039 -> 5971; the first parting is units, guys and world on 3479.
        // Then item 4675 (`Unit::think_spellcaster`'s Spy arm searches its
        // targets: who=2's Spy `2/84`, TI 58, in army 0, bribes who=1's
        // Assault Infantry `1/87`, TI 104, on 3478 from `Army::use_spies`;
        // units range 8883, record 84, `mana_burn` ours 0, theirs 1000,
        // `cavarch_o` ours -1, theirs 87, `orders.count` ours 1, theirs 3,
        // `order.type` ours 21, theirs 1 on 3479, all agree now): units
        // 3,479 -> 3,562 (first 3479 -> 3562), builds 3,511 -> 3,638 (first
        // 3497 -> 3633), ammo 3,492 -> 3,635 (first 3492 -> 3623), groups
        // 3,546 -> 3,631 (first 3546 -> 3631), guys 3,479 -> 3,620 (first
        // 3479 -> 3620), leaders 3,546 -> 3,628 (first 3530 -> 3628), items
        // 6,017 -> 4,349 (first 5741 -> 4349, past the new first parting),
        // goods 4,518 -> 5,233, world 3,479 -> 3,620 (first 3479 -> 3620),
        // ours' end 5971 -> none; the first parting is units on 3562.
        // Then item 4679 (`Unit::process_attrition`'s kind block asks
        // `is_hero`, `unit_flags2 & 0x20`, `is(GENERAL)`: who=1's General
        // `1/119`, TI 54, bleeds on 3561's refresh; units range 3218,
        // record 119, `attrition` ours 0, theirs 48, `unit_masks` ours
        // 0x40008, theirs 0x40088 on 3562, both agree now): units 3,562 ->
        // 3,617 (first 3562 -> 3613); the first parting is units on 3613.
        // Then item 4684 (`Unit::come_out@00617c10` stores the ground at
        // the spot's tile as the unit's `z`, `:510`-`:513` and
        // `set_new_location`'s `LAB_005f9033`, whatever height a terraform
        // held it at inside: who=2's Citizen `2/3`, TI 50, out of `2/2018`
        // on 3613 at (19320, 29496); units range 6687, record 3, `z` ours
        // 661, theirs 770, both 770 now): units 3,617 -> 3,620 (first 3613
        // -> 3620); the first parting is cities on 3619.
        // Then item 4686 (`City::capture@00736c40:86` writes the new
        // record's flags as the old's `& 0xf13f`, which keeps the border
        // pass's `0x1000`: who=1 takes city 12 on 3619; cities range 59,
        // record 12, `city_flags` ours 0x010f, theirs 0x110f, both 0x110f
        // now): cities 3,619 -> 3,659 (first 3619 -> 3659), ammo 3,635 ->
        // 3,625 (a fall past the parting, first 3623 stands), goods 5,233 ->
        // 5,300, ours' end none -> 6058; the first parting is units, guys
        // and world on 3620.
        // Then item 4691 (`Search::valid_filter@0067dbb0`'s `FILTER_COMBAT`
        // unit arm, `0067debf`, keeps the combat role, `role & 0x10000`:
        // who=2's Citizens `2/3`, `2/40`, `2/83`, TI 50, beside who=1's
        // newly taken city `1/2067` no longer hurry army 0's muster, so its
        // move on 3620 stables no wagon, siege or general in the city; units
        // range 1530, record 54, the Supply Wagon `1/54`, TI 63, `x`, `y`
        // ours 19944, 25627, theirs 19964, 25632, both theirs now): units
        // 3,620 -> 3,628, builds 3,638 -> 3,678 (first 3633 -> 3665), ammo
        // 3,625 -> 3,645 (first 3623 -> 3634), groups 3,631 -> 3,652 (first
        // 3631 -> 3644), guys 3,620 -> 3,634, cities 3,659 -> 3,662 (first
        // 3659 -> 3660), world 3,620 -> 3,635 (first 3620 -> 3634); items
        // 4,349 -> 4,345 and goods 5,300 -> 4,476, named falls past the
        // parting; ours' end 6058 -> none. The first parting is leaders and
        // units on 3628.
        // Then item 4719 (`Unit::think_merchant@005f4740:90`'s enemy search
        // is `FILTER_COMBAT` too, the attack and the combat role: who=1's
        // Merchant `1/156`, TI 61, takes good 25 on 3628 with who=2's
        // Citizens `2/3`, `2/40`, `2/83` inside `0xc00` of its cell; leaders
        // range 189, record 1, `new_rares` ours [15, 25, 30, 20, 16, 23, 29,
        // 32, 21, 24, 27, 31, 19], theirs [15, 30, 20, 16, 23, 29, 32, 21, 19,
        // 24, 27, 31, 25]; units range 4782, record 156, `order.move` ours
        // (17208, 12600), theirs (19512, 27192); both theirs now): units
        // 3,628 -> 3,633, leaders 3,628 -> 3,648 (first 3628 -> 3642); ammo
        // 3,645 -> 3,637 and goods 4,476 -> 5,037 past the parting, first
        // 3634 and 4476 standing. The first parting is units alone on 3633.
        // On the tree merged with the base at `f68503715`, past the parting:
        // ammo 3,637 -> 3,646, items 4,345 -> 4,360 (first 4345 -> 4360) and
        // goods 5,037 -> 4,476, the base's landings and not this item's.
        // Then item 4723 (`Object::find_nearby_target@00648da0`'s add
        // refuses an aircraft to a searcher not guarding, under an
        // `ATTACK_TO`, without `ANTI_AIR`: who=2's Flamethrower `2/73`, TI
        // 131, ranks who=1's Attack Helicopter `1/36`, TI 311, first on 3632
        // at `attack_dist` 4605; units range 9271, record 73, `orders.count`
        // ours 2, theirs 1, `order.type` ours 10, theirs 2 on 3633, both
        // theirs now): units 3,633 -> 3,690 (first 3633 -> 3690), builds
        // 3,678 -> 3,864 (first 3665 -> 3850), ammo 3,646 -> 3,806 (first
        // 3634 -> 3803), deaths 3,638 -> 3,802 (first 3638 -> 3802), groups
        // 3,652 -> 3,834 (first 3644 -> 3810), guys 3,634 -> 3,790 (first
        // 3634 -> 3790), leaders 3,648 -> 3,803 (first 3642 -> 3803), cities
        // 3,662 -> 3,876 (first 3660 -> 3867), items 4,360 -> 4,387 (first
        // 4360 -> 4387), goods 4,476 -> 4,483 (first 4476 standing), world
        // 3,635 -> 3,802 (first 3634 -> 3802). The first parting is units
        // alone on 3690.
        // Then item 4728 (`Unit::do_cast@005ebfe0`'s in-range step raises
        // `flags |= 0x80` for a targeted craft on another player's object
        // and `unit_masks2 |= 0x60` for a Bribe: who=2's Spy `2/84`, TI 58,
        // bribing who=1's Assault Infantry `1/86`, TI 104; units range
        // 10024, record 84, `flags` ours 0x01, theirs 0x81, and `unit_masks2`
        // ours 0, theirs 0x60 on 3690, both theirs now): units 3,690 ->
        // 3,739 (first 3690 -> 3739), every other line standing. The first
        // parting is units alone on 3739.
        // Then item 4735 (`Unit::swap_team@006118d0` copies `unit_masks`
        // but the AI bit and `flags` but `0x40`: who=2's Spy `2/84` bribes
        // who=1's Assault Infantry `1/86`, TI 104, on 3738, re-born as
        // `2/122`..`124` with the attrition mark, `blown`, `fought` and
        // `cant_reach`, and the copied `blown` keeps the Iroquois heal off
        // the captain; units range 11916, record 122, `damage` ours 1,
        // theirs 2, `healing` ours 5, theirs 0, `damage_frac` ours 0, theirs
        // 4 on 3739, both theirs now): units 3,739 -> 3,790 (first 3739 ->
        // 3790), builds 3,864 -> 3,971 (first 3850 -> 3948), ammo 3,806 ->
        // 3,867 (first 3803 -> 3842), groups 3,834 -> 3,980 (first 3810 ->
        // 3969), leaders 3,803 -> 3,950 (first 3803 -> 3943), cities 3,876
        // -> 3,983 (first 3867 -> 3983), items 4,387 -> 5,741 (first 4387 ->
        // 5741), goods 4,483 -> 4,536 (first 4476 stands), world 3,802 ->
        // 3,948 (first 3802 -> 3810); deaths 3,802 stands with ours' word
        // on it moved. The first parting is guys and units on 3790.
        // Then item 4740 (`do_air_physics@005e86d0`'s `local_20`, the turn
        // sign `bank_aircraft@005e9520` takes as `param_3`, is 1 for a strike
        // on a flying target inside `min_range · 0xc0` and within 90° of the
        // nose: who=2's Jet Fighter `2/116`, TI 295, 106 off who=1's Attack
        // Helicopter `1/34`, TI 311, on 3789; units range 11401, record 116,
        // `y` ours 29507, theirs 29508, guy `bank` ours +10.0, theirs -10.0,
        // `angle` ours 0x3d4efa50, theirs 0x3e0505b0 on 3790, all theirs
        // now): units 3,790 -> 4,087 (first 3790 -> 4059), builds 3,971 ->
        // 4,146 (first 3948 -> 4138), ammo 3,867 -> 4,086 (first 3842 ->
        // 4032), groups 3,980 -> 4,121 (first 3969 -> 4109), guys 3,790 ->
        // 4,087 (first 3790 -> 4059), leaders 3,950 -> 4,114 (first 3943 ->
        // 4093), cities 3,983 -> 4,158 (first 3983 -> 4158), world 3,948 ->
        // 4,098 (first 3810 -> 4098); deaths 3,802 stands. Items 5,741 ->
        // 4,378 (first 5741 -> 4378) and goods 4,536 -> 4,476 (first 4476
        // stands) fall, both past the first parting, named. The first
        // parting is deaths alone on 3802.
        // Item 4747 (a burning death's figure takes its piece's scorched
        // body: `Unit::close`'s third draw `0xe - roll % 4` on a figure
        // whose piece has `RData::unit_data +0x24`, `DeathObj::init`'s
        // `+4` and piece swap; on 3801 who=2's Assault Infantry `2/123`,
        // TI 104, burns, deaths range 37, record 18, `cur_anim` ours 17,
        // theirs 15, `gpiece` ours 1462, theirs 60127, skeleton ours
        // 60114, theirs 60117 on 3802, all theirs now): deaths 3,802 ->
        // 4,103 (first 3802 -> 4103); no other line moves. The first
        // parting is ammo on 4032.
        // Item 4755 (a building's round leaves from its stored `z`,
        // `Object::fire_ammo@0064c8b0:147`'s `ObjectData +0xc` + 250, not
        // the tile under its centre: who=1's building `1/2021` fires at
        // `2/17` on 4031, ammo range 53, record 2, `sz` ours 834, theirs
        // 841, `v1z` ours 12.6375, theirs 11.9375 on 4032, theirs now):
        // ammo 4,086 -> 4,103 (first 4032 -> 4103); no other line moves.
        // The first parting is units and guys on 4059.
        // Item 4758 (a bribed figure keeps its own `node_flags` and
        // `des_node_flags`: `Unit::swap_team@006118d0`'s per-guy loop
        // copies `+0x20..+0x40`, never `+0x96`/`+0x98`; who=2 bribes
        // who=1's BMP, TI 223, on 4058 into `2/50`, guys range 1905,
        // record 50, `node_flags` ours 15, theirs 0, `des_node_flags` ours
        // 1, theirs 0 on 4059, theirs now): units 4,087 -> 4,089 (first
        // 4059 -> 4089), guys 4,087 -> 4,089 (first 4059 -> 4089); no
        // other line moves. The first parting is units and guys on 4089.
        // Item 4762 (the pivots' gone test is the slot's `flags & 1`,
        // never `is_on_map`: `Guy::set_all_pivots@005d8bc0` at `005d8c69`;
        // who=2's AA gun `2/56`, TI 284, holds `1/36`, whose number went on
        // 4075 to a MIG, TI 299, parked off the map; units range 8815,
        // record 56, `cavarch_o` ours -1, theirs 36, guys range 1926,
        // `des_turret_angles[0]` ours 0, theirs -1338703872, `node_flags`
        // ours 14, theirs 15 on 4089, theirs now): units 4,089 -> 4,387
        // (first 4089 -> 4387), builds 4,146 -> 4,387, ammo 4,103 -> 4,429,
        // deaths 4,103 -> 4,465, groups 4,121 -> 4,516, guys 4,089 ->
        // 4,388, leaders 4,114 -> 4,391, cities 4,158 -> 4,551, items 4,378
        // -> 5,534, goods 4,476 -> 4,558, world 4,098 -> 4,388. The first
        // parting is units, builds and leaders on 4387.
        // Item 4766 (a rival leader whose wonder clock runs, `wonderwin_
        // timer` `+0x44c`, counts one builder more at a computer's wonder
        // site, `Wall::process@00640450`'s leader loop: who=1's clock runs
        // from 4376, and on 4387 who=2's wonder `2/2014`, five builders,
        // wants six and pulls its Citizen `2/40`, TI 50, off its gather;
        // units range 8757, record 40, `unit_masks` ours 262152, theirs
        // 263176, `orders_x` ours 4776, theirs 1824, builds range 3674,
        // record 2015, `gather_down` ours 40, theirs -1, leaders range 265,
        // record 2, `flags` byte 3 ours 0x00, theirs 0x02 on 4387, theirs
        // now): units 4,387 -> 4,583 (first 4387 -> 4583), builds 4,387 ->
        // 4,583, ammo 4,429 -> 4,588, deaths 4,465 -> 4,593, groups 4,516
        // -> 4,612, guys 4,388 -> 4,583, leaders 4,391 -> 4,583, cities
        // 4,551 -> 4,586, items 5,534 -> 5,803, goods 4,558 -> 5,485, world
        // 4,388 -> 4,583. The first parting is ammo, builds, guys, leaders,
        // units and world on 4583.
        // Item 4777 (`get_cost`'s final-tech ramp, `:1162`-`:1181`: who=1
        // holds the Missile Shield, so Artificial Intelligence costs 4950
        // timber and `use_market`'s timber need is 5220; on 4582 who=1
        // makes 51 sell passes, theirs 45, ours 17 before; leaders range
        // 203, record 1, food `bucket` ours 3827 -> 427, theirs 1027; range
        // 212, timber 3385 -> 4985, theirs 4975; range 221, wealth 84 ->
        // 63, theirs 42; metal 122, theirs 112 on 4583): ammo 4,588 ->
        // 4,586, groups 4,612 -> 4,617 (first 4612 -> 4617), cities 4,586
        // -> 4,776 (first 4586 -> 4776), items 6,016 -> 5,987 (first 5727
        // -> 5741), goods 5,485 -> 5,361. The first parting stands on 4583.
        // Item 4783 (`get_cost`'s Statue of Liberty air-defence arm,
        // `:1017`-`:1024`: who=1 holds the Statue, so its SAM Installation,
        // the sixth, costs 180 timber and 180 metal, not 270; run1852's
        // packet prices make slot 2 at 180/180 in `use_market`, and
        // `need` timber 5220 -> 5130, metal 350 -> 260, theirs; every range
        // on 4583 agrees, leaders record 1 whole): units 4,583 -> 4,892
        // (first 4583 -> 4892), builds 4,583 -> 4,936, ammo 4,586 -> 4,898,
        // deaths 4,593 -> 5,205, groups 4,617 -> 4,964, guys 4,583 ->
        // 4,894, leaders 4,583 -> 4,945, cities 4,776 -> 5,028, items 5,987
        // -> 6,030, world 4,583 -> 4,895. The first parting is units on
        // 4892: range 4793, record 171 (who=1, slot 343, TI 273),
        // `orders.count` ours 1, theirs 0.
        // Item 4786 (`fight`'s STAND_GROUND and trench gates take the
        // refused chase, `5fe151`/`5fe167` -> `5fe3f8`: the MLRS `1/171`
        // re-finds the Armored Cavalry `2/41` twice and kills it twice;
        // on 4892 `orders.count` ours 1 -> 0, theirs 0, `2/41`'s
        // `targeted` 1 -> 2, theirs 2): units 4,892 -> 5,189 (first 4892
        // -> 5189), builds 4,936 -> 5,216, ammo 4,898 -> 5,192, deaths
        // 5,205 -> 5,231, groups 4,964 -> 5,189, guys 4,894 -> 5,190,
        // leaders 4,945 -> 5,221, cities 5,028 -> 5,280, items 6,030 ->
        // 5,954, world 4,895 -> 5,194; ours holds `game_over` from 5815
        // (over None -> 5815), past the parting. The first parting is groups
        // and units on 5189.
        moved: Some(Score {
            states: 6085,
            agreed: [
                5189, 5216, 6085, 5192, 5231, 5189, 5190, 5221, 5280, 6008, 5361, 5194,
            ],
            first: &[
                ("units", (5189, Some(1987036567), 3926701370)),
                ("builds", (5215, Some(2522205958), 595971544)),
                ("ammo", (5192, Some(281959207), 1456429703)),
                ("deaths", (5231, Some(398884303), 1141207108)),
                ("groups", (5189, Some(2379693245), 4251860514)),
                ("guys", (5190, Some(3896961155), 2269833216)),
                ("leaders", (5205, Some(2007976130), 3135064260)),
                ("cities", (5272, Some(2558950728), 2419883334)),
                ("items", (5741, Some(1281298895), 1298600403)),
                ("goods", (5361, Some(713652352), 497121394)),
                ("world", (5194, Some(1863866128), 1349277076)),
            ],
            over: Some(5883),
        }),
    }),
    // run1795
    // row 153, as found 2026-11-22: 12 lines whole; reach 12,001 of 12,001 states, 6,001 of 6,001
    // in the first 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// The sixth battery's line: games whole of the eight, and games taken.
/// As found: row 153 whole to 12,000. Item 4591: row 33 whole to the
/// original's end 3,943 (piece 49's bays), 1 -> 2. Item 4595 made row 73
/// whole (a release at a gone target takes a `graph_index`): 2 -> 3.
/// Item 4592 made row 113 whole (a city's `vans` in the order the links
/// were made): 3 -> 4. Item 4616 made row 13 whole to 12,000 (the
/// probe marks the Farm seen before it attacks): 4 -> 5.
#[cfg(test)]
pub(crate) const HELD_OUT_SIXTH_LINE: (usize, usize) = (5, 8);

/// The sixth battery (item 4566): three seats, a team and a scripted human
/// a row, recorded to [`SIXTH_FRAMES`].
#[cfg(test)]
pub(crate) const SIXTH: Battery = Battery {
    label: "Parity held out, sixth",
    item: 4566,
    run: 1788,
    table: &HELD_OUT_SIXTH,
    scores: &SCORES_SIXTH,
    scores_name: "SCORES_SIXTH",
    line: HELD_OUT_SIXTH_LINE,
    frames: SIXTH_FRAMES,
};

/// **Every battery, in order** (item 4566): the handoff's lines read them,
/// the closed ones on one line and each open one on its own.
#[cfg(test)]
pub(crate) const BATTERIES: &[&Battery] =
    &[&FIRST, &SECOND, &THIRD, &FOURTH, &FIFTH, &SIXTH, &SEVENTH];

/// **The seventh's additions** (DECISIONS 154 §7, item 4600), row for row
/// with [`HELD_OUT_SEVENTH_ROWS`], by the sixth's recipe: the human (seat
/// 0, tribe 4) against the row's computer (seat 1, tribe 8, 13, 16, 11,
/// 17, 5, 13 and 3), and a computer of a nation not already seated on its
/// row: 20, 21, 22 and 23, which no battery has added, then 11, 17 and 0.
/// **Row 108 adds no seat** ([`NO_SEAT`]): its own lobby holds three
/// (Pericles, tribe 5, and Ramesses II, tribe 7, at seats 1 and 2), the
/// most `MAP_SIZE 2` holds, so it takes the team alone. The team
/// alternates as the sixth's: on rows 8, 48, 88 and 128 the human and the
/// added computer are team 0; on rows 28, 68, 108 and 148 the two
/// computers are team 1.
#[cfg(test)]
pub(crate) const HELD_OUT_SEVENTH_SEATS: [Seated; 8] = [
    Seated {
        tribe: 20,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 21,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 22,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 23,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 11,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: NO_SEAT,
        mates: [1, 2],
        team: 1,
    },
    Seated {
        tribe: 17,
        mates: [0, 2],
        team: 0,
    },
    Seated {
        tribe: 0,
        mates: [1, 2],
        team: 1,
    },
];

/// **The seventh eight, as declared** (item 4600, before any file): rows
/// 8, 28, …, 148 of `lobbies_on_disk`, each with [`HELD_OUT_SEVENTH_SEATS`]'
/// seat and team on the page; `MAP_SIZE 2` every row. Each is played to
/// [`SEVENTH_FRAMES`] with the human ordering ([`HELD_OUT_SEVENTH_HUMANS`]),
/// as `run1804 + k` for `HELD_OUT_SEVENTH[k]`.
#[cfg(test)]
pub(crate) const HELD_OUT_SEVENTH: [HeldOut; 8] = [
    HeldOut {
        row: 8,
        capture: "gamelog-run1010-greatsahara-turkish-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 8; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Mehmed II Khan Gazi",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
        ],
        digest: 0xb46a53f83576e8d5,
    },
    HeldOut {
        row: 28,
        capture: "gamelog-run1148-eastindies-russian-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 13; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
            "flags 1; tribe 21; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x8c91b0903a594bff,
    },
    HeldOut {
        row: 48,
        capture: "gamelog-run1249-greatsahara-korean-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 16; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Jinheung",
            "flags 1; tribe 22; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
        ],
        digest: 0x87fafc72dd921039,
    },
    HeldOut {
        row: 68,
        capture: "gamelog-run1315-eastindies-british-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 23; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Darius",
        ],
        digest: 0xa502654d68779f02,
    },
    HeldOut {
        row: 88,
        capture: "gamelog-run1377-eastindies-mongol-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 17; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Batu Khan",
            "flags 1; tribe 11; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; King Henry VIII",
        ],
        digest: 0xbca810f8e4adbabd,
    },
    HeldOut {
        row: 108,
        capture: "gamelog-run1449-greatsahara-classical-melee-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 5; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pericles",
            "flags 1; tribe 7; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Pharaoh Ramesses II",
        ],
        digest: 0x2c1c2747021fa626,
    },
    HeldOut {
        row: 128,
        capture: "gamelog-run644-greatlakes-russian-diff2-24k-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 13; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
            "flags 1; tribe 17; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Genghis Khan",
        ],
        digest: 0x8d17c675445baf7b,
    },
    HeldOut {
        row: 148,
        capture: "gamelog-run972-greatsahara-bantu-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 2; PLAYERS 2; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 3; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Shaka",
            "flags 1; tribe 0; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Emperor Acamapichtli",
        ],
        digest: 0xfd25e03af6273440,
    },
];

/// **The seventh's humans** (item 4600), row for row with
/// [`HELD_OUT_SEVENTH`]: each row's [`Ordering`] as [`ordering_rule`]
/// reads it off the row's start built from the page's block. No row is
/// idle. Unit `0` is a land unit on every row: Scout (TI 69) on 8, 48, 68,
/// 108, 128 and 148; Special Forces (75) on 28; Explorer (71) on 88. On
/// every row its first heading is the first of the four (toward the
/// centre on x), and all four corners of its square are on the map and in
/// its own region.
#[cfg(test)]
pub(crate) const HELD_OUT_SEVENTH_HUMANS: [Ordering; 8] = [
    // row 8
    Ordering {
        first: Scripted {
            scout: 0,
            scout_to: sim::Pos { x: 34872, y: 37272 },
            capital: 2000,
            builder: 5,
            farm_at: sim::Pos { x: 37344, y: 34464 },
        },
        square: [
            sim::Pos { x: 34872, y: 34872 },
            sim::Pos { x: 37272, y: 34872 },
            sim::Pos { x: 37272, y: 37272 },
            sim::Pos { x: 34872, y: 37272 },
        ],
    },
    // row 28
    Ordering {
        first: Scripted {
            scout: 0,
            scout_to: sim::Pos { x: 12024, y: 12696 },
            capital: 2000,
            builder: 8,
            farm_at: sim::Pos { x: 9120, y: 10464 },
        },
        square: [
            sim::Pos { x: 12024, y: 15096 },
            sim::Pos { x: 9624, y: 15096 },
            sim::Pos { x: 9624, y: 12696 },
            sim::Pos { x: 12024, y: 12696 },
        ],
    },
    // row 48
    Ordering {
        first: Scripted {
            scout: 0,
            scout_to: sim::Pos { x: 34872, y: 34200 },
            capital: 2000,
            builder: 10,
            farm_at: sim::Pos { x: 37728, y: 34464 },
        },
        square: [
            sim::Pos { x: 34872, y: 31800 },
            sim::Pos { x: 37272, y: 31800 },
            sim::Pos { x: 37272, y: 34200 },
            sim::Pos { x: 34872, y: 34200 },
        ],
    },
    // row 68
    Ordering {
        first: Scripted {
            scout: 0,
            scout_to: sim::Pos { x: 11256, y: 10392 },
            capital: 2000,
            builder: 10,
            farm_at: sim::Pos { x: 9120, y: 10848 },
        },
        square: [
            sim::Pos { x: 11256, y: 12792 },
            sim::Pos { x: 8856, y: 12792 },
            sim::Pos { x: 8856, y: 10392 },
            sim::Pos { x: 11256, y: 10392 },
        ],
    },
    // row 88
    Ordering {
        first: Scripted {
            scout: 0,
            scout_to: sim::Pos { x: 22776, y: 41112 },
            capital: 2000,
            builder: 10,
            farm_at: sim::Pos { x: 19104, y: 39840 },
        },
        square: [
            sim::Pos { x: 22776, y: 38712 },
            sim::Pos { x: 20376, y: 38712 },
            sim::Pos { x: 20376, y: 41112 },
            sim::Pos { x: 22776, y: 41112 },
        ],
    },
    // row 108
    Ordering {
        first: Scripted {
            scout: 0,
            scout_to: sim::Pos { x: 10488, y: 29592 },
            capital: 2000,
            builder: 9,
            farm_at: sim::Pos { x: 5280, y: 30048 },
        },
        square: [
            sim::Pos { x: 10488, y: 27192 },
            sim::Pos { x: 8088, y: 27192 },
            sim::Pos { x: 8088, y: 29592 },
            sim::Pos { x: 10488, y: 29592 },
        ],
    },
    // row 128
    Ordering {
        first: Scripted {
            scout: 0,
            scout_to: sim::Pos { x: 43320, y: 41880 },
            capital: 2000,
            builder: 5,
            farm_at: sim::Pos { x: 42912, y: 41568 },
        },
        square: [
            sim::Pos { x: 43320, y: 39480 },
            sim::Pos { x: 45720, y: 39480 },
            sim::Pos { x: 45720, y: 41880 },
            sim::Pos { x: 43320, y: 41880 },
        ],
    },
    // row 148
    Ordering {
        first: Scripted {
            scout: 0,
            scout_to: sim::Pos { x: 8952, y: 31896 },
            capital: 2000,
            builder: 5,
            farm_at: sim::Pos { x: 7392, y: 30048 },
        },
        square: [
            sim::Pos { x: 8952, y: 29496 },
            sim::Pos { x: 6552, y: 29496 },
            sim::Pos { x: 6552, y: 31896 },
            sim::Pos { x: 8952, y: 31896 },
        ],
    },
];

/// **The seventh battery's scores**, `HELD_OUT_SEVENTH[k]` played as
/// `run1804 + k` (item 4600): `None` until the original has played it. The
/// found column is pinned once and never re-pinned; it is the estimate
/// (DECISIONS 154 §7). Rows 8 to 108 scored on `f7d2e41c6`'s tree; rows
/// 128 and 148, untaken there (the disk read 59 GB before run1810), were
/// played by item 4611 and scored on `6fa43acc3`'s.
#[cfg(test)]
pub(crate) const SCORES_SEVENTH: [Option<FirstScore>; 8] = [
    // run1804
    // row 8, as found 2026-11-23: 2 lines whole; units 9,896 of 12,001, first 9896; builds 9,922 of
    // 12,001, first 9922; ammo 11,146 of 12,001, first 9899; deaths 10,438 of 12,001, first 9929;
    // groups 9,947 of 12,001, first 9932; guys 9,898 of 12,001, first 9898; leaders 9,908 of
    // 12,001, first 9904; cities 10,091 of 12,001, first 9924; goods 11,576 of 12,001, first 11576;
    // world 9,900 of 12,001, first 9900; reach 9,896 of 12,001 states, 6,001 of 6,001 in the first
    // 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                9896, 9922, 12001, 11146, 10438, 9947, 9898, 9908, 10091, 12001, 11576, 9900,
            ],
            first: &[
                ("units", (9896, Some(171630208), 2211249348)),
                ("builds", (9922, Some(3512185841), 1350677998)),
                ("ammo", (9899, Some(1426297917), 1293259664)),
                ("deaths", (9929, Some(1508386744), 2245866602)),
                ("groups", (9932, Some(2627816952), 467422711)),
                ("guys", (9898, Some(2849304947), 1015869527)),
                ("leaders", (9904, Some(2155332895), 1047774493)),
                ("cities", (9924, Some(4210113495), 4140645333)),
                ("goods", (11576, Some(3252516634), 3292886812)),
                ("world", (9900, Some(4188360961), 2333888676)),
            ],
            over: None,
        },
        // The first parting stands as found, units on 9896. Drift past it,
        // pinned by the pass of 2026-11-27 (`tools/repin_held.py`, DECISIONS
        // 160 §3): on item 4746's `push_group_slot`, row 88's rule, ammo
        // 11,146 -> 11,241, deaths 10,438 -> 10,541, groups 9,947 -> 9,950
        // (first 9932 -> 9946), leaders 9,908 -> 9,938, cities 10,091 ->
        // 10,108, goods 11,576 -> 11,432 (first 11576 -> 11227), a named fall
        // 1,331 states past the parting.
        // Item 4770, row 83's rule (`Unit::fight@005fd4d0`'s packer arm is
        // `find_new_target` whole): who=1's `TI` 266 at (23304, 17880)
        // keeps its attack-move under a re-search on 9896, units record 50
        // `orders.count` ours 1 -> 3 (run1851), as theirs. Every line 12,001
        // of 12,001: the row is whole.
        moved: Some(Score {
            states: 12001,
            agreed: [12001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1805
    // row 28, as found 2026-11-23: 2 lines whole; units 3,956 of 4,248, first 3956; builds 3,956 of
    // 4,248, first 3956; ammo 4,030 of 4,248, first 3963; deaths 4,021 of 4,248, first 4021; groups
    // 3,973 of 4,248, first 3973; guys 3,956 of 4,248, first 3956; leaders 3,958 of 4,248, first
    // 3958; cities 3,983 of 4,248, first 3983; goods 4,216 of 4,248, first 4011; world 3,956 of
    // 4,248, first 3956; reach 3,956 of 4,248 states, 3,956 of 4,248 in the first 6,001.
    Some(FirstScore {
        last: Some(4247),
        found: Score {
            states: 4248,
            agreed: [
                3956, 3956, 4248, 4030, 4021, 3973, 3956, 3958, 3983, 4248, 4216, 3956,
            ],
            first: &[
                ("units", (3956, Some(3894155877), 1909180687)),
                ("builds", (3956, Some(157090054), 3057844487)),
                ("ammo", (3963, Some(2790001298), 2854947519)),
                ("deaths", (4021, Some(3224243742), 3228634655)),
                ("groups", (3973, Some(4290454040), 1327899175)),
                ("guys", (3956, Some(617490755), 841753209)),
                ("leaders", (3958, Some(26406777), 35648267)),
                ("cities", (3983, Some(4199698130), 16469717)),
                ("goods", (4011, Some(2255352392), 2572546636)),
                ("world", (3956, Some(16483), 1319911691)),
            ],
            over: None,
        },
        // Moved by item 4619 (`Unit::target_opportunity`'s anti-siege shield
        // read whole: the five group-66 Bazookas yield their chase of `0/7`
        // to `1/25`'s `0/0` on 3955): 2 -> 7 lines whole (deaths, groups,
        // guys, goods and world join walls and items); lowest parting 3956
        // -> 4027 (ammo). Moved by item 4626 (piece 1849, the India
        // Bazooka, releases from its bay: who=2's `2/34` round of 4026 at
        // `0/2000` leaves (12208, 12465, 296), not its own square): 7 -> 9
        // lines whole (units and cities join); units 4,247 -> 4,248, first
        // 4122 -> whole; builds 4,219 -> 4,246, first 4037 -> 4179; ammo
        // 4,120 -> 4,184, first 4027 -> 4167; leaders 4,037 -> 4,246, first
        // 4037 -> 4179; cities 4,247 -> 4,248, first 4037 -> whole. Lowest
        // parting 4027 -> 4167 (ammo), 81 states from the original's end.
        // Moved by item 4630 (piece 1812, the India Infantry, releases from
        // its bay: who=2's `2/50` round of 4166 at `0/2000` leaves (12973,
        // 9025, 144), not its own square (13032, 9000, 24)): 9 -> 12 lines
        // whole, the row whole; builds 4,246 -> 4,248, first 4179 -> whole;
        // ammo 4,184 -> 4,248, first 4167 -> whole; leaders 4,246 -> 4,248,
        // first 4179 -> whole.
        moved: Some(Score {
            states: 4248,
            agreed: [
                4248, 4248, 4248, 4248, 4248, 4248, 4248, 4248, 4248, 4248, 4248, 4248,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1806
    // row 48, as found 2026-11-23: 1 line whole; units 7,150 of 12,001, first 5940; builds 7,170 of
    // 12,001, first 7170; ammo 8,363 of 12,001, first 5607; deaths 8,721 of 12,001, first 8721;
    // groups 7,186 of 12,001, first 7186; guys 7,182 of 12,001, first 6555; leaders 7,176 of
    // 12,001, first 7176; cities 7,183 of 12,001, first 7183; items 7,947 of 12,001, first 7947;
    // goods 7,542 of 12,001, first 7430; world 7,183 of 12,001, first 7183; reach 5,607 of 12,001
    // states, 5,607 of 6,001 in the first 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                7150, 7170, 12001, 8363, 8721, 7186, 7182, 7176, 7183, 7947, 7542, 7183,
            ],
            first: &[
                ("units", (5940, Some(506938227), 3241886403)),
                ("builds", (7170, Some(2387042259), 2315018235)),
                ("ammo", (5607, Some(2828101927), 3052169677)),
                ("deaths", (8721, Some(1), 2503022540)),
                ("groups", (7186, Some(621207000), 1310973398)),
                ("guys", (6555, Some(3089962720), 556209851)),
                ("leaders", (7176, Some(405918586), 1583338567)),
                ("cities", (7183, Some(2785309316), 2502718081)),
                ("items", (7947, Some(3978827278), 3964409356)),
                ("goods", (7430, Some(3608639283), 3559618353)),
                ("world", (7183, Some(2594571357), 1902774908)),
            ],
            over: None,
        },
        // The first parting stands as found, ammo on 5607. Drift past it,
        // pinned by the pass of 2026-11-27 (`tools/repin_held.py`, DECISIONS
        // 160 §3): on item 4746's `push_group_slot`, row 88's rule, units
        // 7,150 -> 7,151, builds 7,170 -> 7,183 (first 7170 -> 7183), ammo
        // 8,363 -> 8,374, guys 7,182 -> 7,183 (first 6555 -> 7183).
        // Item 4759 (the Mongol Javelineers' piece 1089 bays are the
        // original's `get_position` sweep, `launch::BAYS`): on 5607 who=1's
        // `1/41` (`TI` 83, land) throws its `CHAR_ATTACK2` javelin and ammo
        // record 0's `launch_x` ours 15972 -> 15971; `1/47`'s `CHAR_ATTACK3`
        // javelin, record 4, `sz` ours 588 -> 585 and `v1z` with it, as
        // theirs. Ammo 8,374 -> 8,398 (first 5607 -> 8300); nothing else
        // moved. The row's first parting is units on 5940.
        // Item 4615, two rules. `process_attrition`'s worker arm: on 5940
        // who=2's Citizen `2/173` (`TI` 50, land), walking back to its own
        // Woodcutter 2053 behind a transit move, is exempt; units record
        // 173's `attrition` ours 48 -> 0 and `unit_masks` 0x40088 ->
        // 0x40008, as theirs. And a camp pays at most its live slots: on
        // 7176 who=1's camp 2059 (four arrived gatherers, `gather_max` 3)
        // pays three, leaders record 1's `resources[1]` and `income[1]`
        // ours 5120 -> 4960, as theirs, and the 7183 Farm theirs places
        // follows. Every line moves: units 7,151 -> 8,417 (first 5940 ->
        // 8417), builds 7,183 -> 8,441, leaders 7,176 -> 8,420 (first
        // 7176 -> 8418), goods 7,542 -> 9,248, items 7,947 -> 9,161 (first
        // 7947 -> 9039). Item 4791: `poor_target`'s floor reads the type's
        // role word, so who=2's Armed Merchant `2/128` (TI 62, role
        // 0x40100) refuses who=1's fleeing Scout `1/178` on 8416, as theirs:
        // units record 128 `orders.count` ours 1 -> 0 and `near_o` 178 -> 0,
        // groups record 134 `think_frame` 8416 -> 0, as theirs. Every line
        // moves: units 8,417 -> 8,641, builds 8,441 -> 8,660, leaders 8,420
        // -> 8,724, cities 8,551 -> 8,761, items 9,161 -> 9,459, goods 9,248
        // -> 9,356. The row's first parting is groups and units on 8641.
        // Item 4794: `find_muster_spot`'s `FILTER_TARGET` search takes the
        // nearest attacker of building 147, as theirs: on 8641 who=2's
        // groups 128, 130, 132 and 135 `ox`, `oy` ours 17095, 7350 -> 17856,
        // 8832, as theirs (`1/80`'s cell (23, 11), not `1/79`'s (22, 9)).
        // Every line moves: units 8,641 -> 10,437 (first 9846), groups 8,641
        // -> 10,449, builds 8,660 -> 10,399, ammo 8,686 -> 10,440, items
        // 9,459 -> 11,245. The row's first parting is units on 9846.
        // Item 4802: `Unit::work`'s `safe` countdown runs after the uid
        // test's return (`:377`), so who=1's Light Horse `1/55` (209,
        // `HORSE`), its Attack's target `2/183` gone on 9846, holds units
        // record 55 `safe` at 1 ours 0 -> 1, as theirs. Units 10,437 ->
        // 10,438 (first 9846 -> 10438). The row's first parting is builds
        // on 10399, record 2068 `inside_down` ours 306, theirs -1.
        // Item 4806: a unit that dies in a building leaves its chain
        // (`Object::close`'s `remove_from_inside`): who=2's Catapults
        // `2/306`, `2/307` (TI 265, land) die inside the Capital `2/2068`
        // (TI 414) on 10301, and on 10399, every live rider out, builds
        // record 2068 `inside_down` ours 306 -> -1, as theirs. Builds
        // 10,399 -> 10,439 (first 10399 -> 10439). The row's first
        // parting is units on 10438, record 219.
        moved: Some(Score {
            states: 12001,
            agreed: [
                10438, 10439, 12001, 10440, 10448, 10449, 10439, 10445, 10503, 11245, 10891, 10439,
            ],
            first: &[
                ("units", (10438, Some(527506651), 3505518870)),
                ("builds", (10439, Some(125101953), 3361138562)),
                ("ammo", (10440, Some(569548366), 311270773)),
                ("deaths", (10448, Some(3720287092), 2998211592)),
                ("groups", (10449, Some(399904272), 634719777)),
                ("guys", (10439, Some(926781978), 3955725890)),
                ("leaders", (10445, Some(1479394483), 2598487221)),
                ("cities", (10503, Some(3638726742), 3412365303)),
                ("items", (11096, Some(3451129118), 3445361948)),
                ("goods", (10891, Some(3816257346), 3836442436)),
                ("world", (10439, Some(3758841213), 3846921597)),
            ],
            over: None,
        }),
    }),
    // run1807
    // row 68, as found 2026-11-23: 12 lines whole to the original's end; 3,949 of 3,949 states.
    Some(FirstScore {
        last: Some(3948),
        found: Score {
            states: 3949,
            agreed: [
                3949, 3949, 3949, 3949, 3949, 3949, 3949, 3949, 3949, 3949, 3949, 3949,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run1808
    // row 88, as found 2026-11-23: 1 line whole; units 2,741 of 12,001, first 2741; builds 2,783 of
    // 12,001, first 2783; ammo 2,988 of 12,001, first 2791; deaths 2,741 of 12,001, first 2741;
    // groups 2,751 of 12,001, first 2751; guys 2,741 of 12,001, first 2741; leaders 2,741 of
    // 12,001, first 2741; cities 2,951 of 12,001, first 2951; items 7,315 of 12,001, first 2906;
    // goods 2,879 of 12,001, first 2879; world 2,741 of 12,001, first 2741; reach 2,741 of 12,001
    // states, 2,741 of 6,001 in the first 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                2741, 2783, 12001, 2988, 2741, 2751, 2741, 2741, 2951, 7315, 2879, 2741,
            ],
            first: &[
                ("units", (2741, Some(3725650265), 852594544)),
                ("builds", (2783, Some(998530289), 3813760236)),
                ("ammo", (2791, Some(1), 2513898174)),
                ("deaths", (2741, Some(2957319091), 2550737442)),
                ("groups", (2751, Some(471656992), 1841031624)),
                ("guys", (2741, Some(4290938662), 1298234755)),
                ("leaders", (2741, Some(1601810301), 1853075446)),
                ("cities", (2951, Some(1452619764), 1435711476)),
                ("items", (2906, Some(3288077661), 3279426907)),
                ("goods", (2879, Some(2093806050), 2246636004)),
                ("world", (2741, Some(1926680119), 3718366906)),
            ],
            over: None,
        },
        // Moved by item 4614 (run1815's ranges). `kill_contents` brings each
        // rider out before its carrier's death (`Object::kill_contents
        // @00645550`): on 2740 who=2's Peltasts `2/38`..`2/40` come ashore off
        // the sunk barge `2/71` and die there, and the world's block 1101,
        // `block.present`, reads ours 0 -> 1, theirs 1. A fire raft dies with
        // its shot (`Unit::fight@005fd4d0:900`): who=1's Heavy Fire Raft `1/87`
        // takes deaths slot 0 on 2741, ours alive -> dead, theirs dead. Deaths
        // 2,741 -> 2,862, world 2,741 -> 2,862, builds 2,783 -> 2,887, ammo
        // 2,988 -> 3,039, groups 2,751 -> 2,883, guys 2,741 -> 2,851, items
        // 7,315 -> 7,799, goods 2,879 -> 2,998.
        // Moved by item 4622 (run1815's ranges): a self-destructing shooter
        // splashes from the shot's middle (`Ammo::do_damage@00678060`
        // `678652`..`6786b0`), so who=2's barge `2/61` beside the Heavy Fire
        // Raft `1/87`'s landing on 2740 takes, ours 12 -> 0, theirs 0. Its
        // `flags` on 2741 read ours 0x11 -> 0x01, theirs 0x01. Units 2,741 ->
        // 2,807, leaders 2,741 -> 2,879, guys 2,851 -> 2,882, deaths 2,862 ->
        // 2,882, world 2,862 -> 2,882, builds 2,887 -> 2,919, goods 2,998 ->
        // 2,999; ammo 3,039 -> 2,930 and items 7,799 -> 4,108 past the first
        // parting. The first parting moves 2741 -> 2791, on ammo alone.
        // Moved by item 4625 (run1818's ranges): the Carrack's release keys
        // (piece 292) take `BAYS` rows, so who=1's Carrack `1/82`'s round on
        // 2790 leaves its starboard battery. Ammo record 0 on 2791: `sx, sy,
        // sz` ours (16824, 11640, 0) -> (16866, 11729, 35), theirs (16866,
        // 11729, 35); `ex, ey` (16800, 13142) -> (16817, 13159), `total_time`
        // 18 -> 17, as theirs. Units 2,807 -> 2,902, builds 2,919 -> 2,953,
        // ammo 2,930 -> 3,056, deaths 2,882 -> 2,922, groups 2,883 -> 2,928,
        // guys 2,882 -> 2,907, leaders 2,879 -> 2,883, cities 2,951 -> 3,063,
        // items 4,108 -> 7,829, world 2,882 -> 2,909. The first parting moves
        // 2791 -> 2883, on leaders alone.
        // Moved by item 4631 (run1815's ranges): a transport's kill plunders
        // as its cargo (`Object::take_damage@00652020` `6530a5`..`6530ba`).
        // who=2's barge `2/61` dies on 2882 carrying the Despot `2/24`, and
        // who=1's Despot `1/14` is in reach: who=1's `encrypt` on 2883 reads
        // `bucket[1]` (timber) ours 15,500 -> 15,485, theirs 15,485, and
        // `bucket[2]` (wealth) ours 17,667 -> 17,767, theirs 17,767
        // (`GENERAL_PLUNDER` 100 over the Despot's 15). Leaders 2,883 ->
        // 2,926. The first parting moves 2883 -> 2902, on units alone.
        // Then item 4608 (`Guy::set_all_pivots` bears an `ATTACK_GROUND`
        // order's figures on the order's point, aimed or not): builds 7,170 -> 7,183 (first 7170 ->
        // 7183) and ammo 8,363 -> 8,372, past the row's first parting 5607 (ammo), which stands.
        // Then item 4608 (`Guy::set_all_pivots` bears an `ATTACK_GROUND`
        // order's figures on the order's point, aimed or not): ammo 3,056 -> 3,062 and items 7,829
        // -> 7,968, and ours' walk now ends on `game_over` 7465 where it played on; past the row's
        // first parting 2902, which stands.
        // Moved by item 4633 (run1815's ranges): `Unit::same_damage@005f9400`
        // walks the receiving squad from its tail. On 2901 who=2's barge `2/65`
        // (TI 320, 44 of 50) unloads the Elite Javelineers `2/29`..`2/31` (TI
        // 84), and the boat's 30/256 is 12 of 110: units range 3709, record 29
        // (`2/29`, the captain), `damage` ours 12 -> 0, theirs 0; record 31
        // (`2/31`, the tail) ours 0 -> 12, theirs 12. Units 2,902 -> 2,985,
        // builds 2,953 -> 3,015, ammo 3,062 -> 3,170, deaths 2,922 -> 2,986,
        // groups 2,928 -> 2,999, guys 2,907 -> 2,985, leaders 2,926 -> 3,011,
        // cities 3,063 -> 3,161, goods 2,999 -> 3,543, world 2,909 -> 2,988;
        // items 7,968 -> 7,838 (first 3201 -> 3126) past the parting. The
        // first parting moves 2902 -> 2985, on units, guys and leaders.
        // Moved by item 4662 (run1815's ranges): `Unit::work@0060d180`'s
        // attack uid test. On 2984 who=1's Trebuchet `1/61` (TI 266) ends its
        // attack-ground, and the Attack under it names `2/63` at uid 93, a
        // number another barge now holds: theirs marks that barge in danger,
        // writes `ox`/`whom` -1 and returns; `fight` searches on 2985. Units
        // range 2125, record 61 `order.target` ours (64, 2, 94) -> (-1, -1,
        // 93), theirs (-1, -1, 93); who=2's `2/63` `unit_masks` 8650826 ->
        // 8650830, theirs 8650830. Units 2,985 -> 3,033, builds 3,015 ->
        // 3,144, ammo 3,170 -> 3,391 (first 2994 -> 3028), deaths 2,986 ->
        // 3,463, groups 2,999 -> 3,095, guys 2,985 -> 3,069, leaders 3,011 ->
        // 3,134 (first 2985 -> 3075), cities 3,161 -> 3,313, items 7,838 ->
        // 8,590 (first 3126 -> 4135), goods 3,543 -> 3,500 (first 3114 ->
        // 3116), world 2,988 -> 3,086. The first parting moves 2985 -> 3028,
        // on ammo.
        // Moved by item 4664 (run1834's ranges): `Object::fire_ammo@0064c8b0`'s
        // unit arm launches from the figure's own `z` + 100. On 3027 who=1's
        // Heavy Fire Raft `1/94` (TI 335, sea) fires on `2/83`; ammo range 43,
        // record 15 `sz` ours -173 -> 100, theirs 100 (ours read the seabed,
        // -273). Ammo 3,391 -> 3,392 (first 3028 -> 3383). The first parting
        // moves 3028 -> 3033, on units.
        // Moved by item 4668 (run1834's ranges): `Ammo::check_hit@00678d90`'s
        // `find_unit` keeps the last of a tie. On 3032 who=1's Elite
        // Javelineers `1/72`'s round, its Pikeman `2/25` gone, lands 144 from
        // both Light Cavalry `1/66` and `1/83` (TI 210) in one cell; theirs
        // strikes `1/83`. Units range 2733, record 83 `damage` ours 3 -> 7,
        // theirs 7 (`damage_frac` 10 -> 4); range 2205, record 66 `damage`
        // ours 39 -> 38, theirs 38. Units 3,033 -> 3,069 (first 3033 -> 3069),
        // items 8,398 -> 8,405; ammo 3,392 -> 3,394 and items 8,590 -> 8,398
        // stood on the base (the mutation's score). The first parting moves
        // 3033 -> 3069, on units and guys.
        // Moved by item 4674 (run1838's ranges): `Guy::set_all_pivots
        // @005d8bc0` bears on the slot `objects[whom][ox]`, no uid. On tick
        // 3068 who=1's Steppe Nomad `1/46` (TI 200) holds `2/61` (uid 91),
        // dead, its number now a Transport Barge's. Units range 2404, record
        // 46 `cavarch_o` ours -1 -> 61, theirs 61; its guy's
        // `des_turret_angles[0]` ours 0 -> -701431808, theirs -701431808.
        // Units 3,069 -> 3,112, builds 3,144 -> 3,158, ammo 3,394 -> 3,400,
        // deaths 3,463 -> 3,474, guys 3,069 -> 3,149, leaders 3,134 -> 3,158,
        // items 8,405 -> 8,719 (first 4135 -> 4053), goods 3,500 -> 3,562,
        // world 3,086 -> 3,149. The first parting moves 3069 -> 3095, on
        // groups, which stood.
        // Moved by item 4676 (run1839's ranges): `Army::normalize@006f9b50`'s
        // `remove_group@006f8b50` on the group its prune empties writes the
        // record's `army` -1 and leaves it on its index. On tick 3094 who=2's
        // army 0 loses its last member `2/34` (dead); groups range 214, record
        // 130 (who=2's slot 2) `army` ours 0 -> -1, `stamp` 741 -> 1523,
        // `form` -1 -> 0, `(ox, oy)` (0, 0) -> (8201, 15112), `order_num` 0
        // -> 4, `think_frame` 0 -> 3005, as theirs (ours printed the empty
        // entry the slot held before the army took it). Builds 3,158 -> 3,513,
        // ammo 3,400 -> 3,462, deaths 3,474 -> 3,475, groups 3,095 -> 3,490,
        // guys 3,149 -> 3,442, leaders 3,158 -> 3,446, cities 3,313 -> 3,576,
        // goods 3,562 -> 4,002, world 3,149 -> 3,443; items 8,719 -> 8,480
        // (first 4053 -> 4135). The first parting moves 3095 -> 3112, on
        // units, which stood.
        // Moved by item 4680 (run1840's ranges): `Ammo::inc_time@0067d380`'s
        // first statement bumps a shooter's `hold_frames` on its slot's
        // `flags & 1` alone (`67d3c4`), never `is_on_map`. On 3112 who=1's
        // Elite Javelineers `1/72` and `1/73` (TI 84) board `1/112` with
        // rounds in the air; units ranges 3089 and 3107, `hold_frames` ours
        // 1 -> 0, as theirs. Units 3,112 -> 3,442. The first parting moves
        // 3112 -> 3441, on ammo, which stood.
        // Moved by item 4683 (run1842's ranges): `Guy::execute_events`'
        // `CHAR_ATTACK2` refusal and `Ammo::init@0067bbf0:178` test the
        // target's `flags & 1` (and `uid`), never the map. On tick 3440
        // who=2's Caravel `2/111` (TI 325, sea) fires on the move at the
        // Explorer `1/0` (TI 71), which boards `1/141` that tick; ours refused
        // it. Ammo on 3441: 12 ranges ours, 15 theirs; slot 4, `graph_index`
        // 130, launch (16759, 3578, 30), landing (17388, 4615, 75), `t` 1/6,
        // ours none -> theirs. Units 3,442 -> 3,582, builds 3,513 -> 3,586,
        // ammo 3,462 -> 3,604 (first 3441 -> 3599), deaths 3,475 -> 3,675,
        // groups 3,490 -> 3,585, guys 3,442 -> 3,583, leaders 3,446 -> 3,585,
        // cities 3,576 -> 3,751, items 8,480 -> 8,804, goods 4,002 -> 4,054
        // (first 3728 -> 3872), world 3,443 -> 3,574. The first parting moves
        // 3441 -> 3574, on world.
        // Moved by item 4689 (run1843's ranges): `Unit::process@00610bc0`
        // runs `Guy::process` over the guy array after the `+0x188` think
        // with no test between, so a unit killed on the map in its own work
        // takes its sixty-fourth-frame repaint after `Unit::close` cleared
        // its disc. On tick 3573 who=1's Heavy Fire Raft `1/139` (TI 335,
        // sea), standing since 3562, fires and sinks in its `fight`; 3573 +
        // 139 is 58 x 64. World on 3574, `block.body` records 1227, 1228,
        // 1287 and 1288: the 81 bits of unit cells (446..454, 330..338)
        // ours 0 -> 1, as theirs (record 1228's count ours 25 -> 67, theirs
        // 67). Units 3,582 -> 4,327 (first 4027), builds 3,586 -> 4,383
        // (first 3717), ammo 3,604 -> 4,187 (first 4166), deaths 3,675 ->
        // 4,443, groups 3,585 -> 4,368 (first 4363), guys 3,583 -> 4,384,
        // leaders 3,585 -> 4,199, cities 3,751 -> 4,488 (first 4486), items
        // 8,804 -> 9,597 (first 4135 -> 5885), goods 4,054 -> 4,679 (first
        // 4625), world 3,574 -> 4,394. The first parting moves 3574 -> 3717,
        // on builds.
        // Moved by item 4693 (run1846's ranges): a rider that dies still
        // aboard takes `Object::remove_from_inside@006480f0`, whose
        // `add_to_world` threads it on the point it boarded from, and
        // `Object::close`'s `remove_from_world` takes it off: the object it
        // lay on keeps `up_who` the rider's owner. On tick 3716 who=2's
        // Transport Barges `2/24` and `2/64` (TI 320) sink with King's
        // Longbowmen aboard; `2/88` (TI 178) stands retained on the Market
        // `2/2041`'s cell (47, 26). Builds on 3717, record 2041 `up_who`
        // ours -1 -> 2, as theirs. Units 4,327 -> 4,384 (first 4027 ->
        // 4384), builds 4,383 -> 4,422 (first 3717 -> 4422), items 9,597
        // -> 9,428 (first 5885 -> 5716; past the first parting), goods
        // 4,679 -> 4,684. The first parting moves 3717 -> 4166, on ammo,
        // which stood.
        // Moved by item 4743 (run1846's ranges): `Ammo::check_hit@00678d90`
        // writes the round's pair whatever it finds (`:42`-`44`, -1 on a
        // miss), and the puncture arm keeps the round with it. On tick 4165
        // who=1's Carrack `1/120` (TI 342, sea) round, slot 15, at the
        // Transport Barge `2/137` (TI 320, sea), dead and still on the round,
        // comes down on nothing and sticks. Ammo on 4166, slot 15 `whom, ox`
        // ours (2, 137) -> (-1, -1), as theirs. Ammo 4,187 -> 4,387 (first
        // 4166 -> 4387), leaders 4,199 -> 4,402 (first 4199 -> 4397). The
        // first parting moves 4166 -> 4363, on groups, which stood.
        // Moved by item 4746 (run1846's ranges): a push onto an army's
        // emptied, unrecounted slot is that slot's one record, whose `army`
        // still names the army, so the pusher's move writes the army's.
        // On tick 4362 who=2's army 3 (slot 11) has lost Pikemen `2/80`
        // and King's Longbowmen `2/106`, and the Despot `2/150` (TI 352,
        // land) is pushed onto it and moved. Groups on 4363, record 139
        // `order_num` ours 6 -> 7, `form_num` 2 -> 1, `(ox, oy)` (0, 0) ->
        // (38952, 25752), `o_angle` 0 -> 1850146816, as theirs. Groups
        // 4,368 -> 4,425 (first 4363 -> 4412). The first parting moves
        // 4363 -> 4384, on units and guys, which stood.
        // Moved by item 4751 (run1846's ranges): `come_out`'s
        // `set_new_location(spot, 1, 1)` snaps every figure to the unit's
        // angle (`Guy::set_angle(+0x50, 1)`). who=1's General `1/101` (TI
        // 54) out of `1/2011` on 4384: both figures' `angle`/`last_angle`
        // ours 1757755093 -> 2110717952, as theirs. Units 4,384 -> 4,568,
        // builds 4,422 -> 4,568, ammo 4,387 -> 4,415, deaths 4,443 ->
        // 4,574, groups 4,425 -> 4,581, guys 4,384 -> 4,568, leaders 4,402
        // -> 4,568, cities 4,488 -> 4,644, items 9,428 -> 9,478, goods 4,684
        // -> 5,497, world 4,394 -> 4,568. The first parting moves 4384 ->
        // 4387, on ammo, which stood.
        // Then item 4755 (row 133's word: a building's round leaves from its
        // stored `z`, `Object::fire_ammo@0064c8b0:147`): on 4387 ammo record
        // 8, who=2's building `2/2014`'s shot at `1/75`, launch `z` ours
        // 348, theirs 380 (item 4751's read), theirs now. Ammo 4,415 ->
        // 4,590 (first 4387 -> 4569); no other line moves. The first
        // parting moves 4387 -> 4568, on units, builds, guys, leaders and
        // world.
        // Item 4785 (`fight` chases the order's target, not `combat.target`):
        // past the first parting, which stays 4568, items 5,616 -> 7,924
        // (the base's tree, the fix mutated away, prints 7,498 and goods
        // 6,716; with the fix goods holds 4,746).
        // Item 4789 (the chase review's `is_on_map`): past the first
        // parting, which stays 4568, items 7,430 -> 7,303 (the rule mutated
        // away prints 7,430).
        // Moved by item 4756 (run1846's ranges): a tower's garrison limit
        // is `garrison_max` plus `(level − 1)` steps at 1 plus the owner's
        // highest `FORTGARRISON2..4` (`get_garrison_limit@00633f50`); the
        // nation level ours read was never written. who=2's tower `2/2014`
        // (five Citizens, limit 5 -> 7) seats the Citizen `2/38` (TI 50,
        // land) on 4568: its `down` 2014 -> -1, `inside_up` -1 -> 43,
        // `orders.count` 2 -> 1, `order.type` 26 -> 7, the order's `ox` 2000
        // -> 2009; `2/2014` `up` 38 -> -1, as theirs. Units 4,568 -> 4,921,
        // builds 4,568 -> 4,921, ammo 4,569 -> 4,891, deaths 4,574 ->
        // 4,937, groups 4,581 -> 4,920, guys 4,568 -> 4,921, leaders 4,568 ->
        // 4,920, cities 4,644 -> 4,920, items 7,303 -> 9,971, goods 4,746 ->
        // 5,191, world 4,568 -> 4,916. The first parting moves 4568 -> 4885,
        // on world.
        // Moved by item 4808 (`capture_city`'s `local_98` pass: every swapped
        // building `Wall::mask_me(1, REGEN_SIMPLE)`, its ring laid again and
        // a gatherer's footprint cleared of road): world range 3624's mask on
        // 4885, bytes 52216..52222 ours 0x00, theirs 0x10, agrees. World
        // 4,916 -> 4,922 (first 4885 -> 4922). The first parting moves 4885
        // -> 4890, on ammo; the base's tree prints 4885.
        moved: Some(Score {
            states: 12001,
            agreed: [
                4921, 4921, 12001, 4891, 4937, 4920, 4921, 4920, 4920, 9971, 5191, 4922,
            ],
            first: &[
                ("units", (4921, Some(801788224), 3823659861)),
                ("builds", (4920, Some(3611469112), 1756538290)),
                ("ammo", (4890, Some(368055112), 3415872728)),
                ("deaths", (4937, Some(3106460450), 3346780963)),
                ("groups", (4920, Some(1231430443), 3955041164)),
                ("guys", (4921, Some(1786445130), 54394141)),
                ("leaders", (4920, Some(3190130763), 2410055833)),
                ("cities", (4920, Some(1992580013), 2116377622)),
                ("items", (6208, Some(3506767995), 3512535165)),
                ("goods", (5088, Some(2145514060), 2226254414)),
                ("world", (4922, Some(2593587608), 2599092632)),
            ],
            over: None,
        }),
    }),
    // run1809
    // row 108, as found 2026-11-23: 2 lines whole; units 7,421 of 12,001, first 7421; builds 7,421
    // of 12,001, first 7421; ammo 11,543 of 12,001, first 8370; groups 7,421 of 12,001, first 7421;
    // guys 7,421 of 12,001, first 7421; leaders 7,551 of 12,001, first 7551; cities 7,583 of
    // 12,001, first 7583; items 8,392 of 12,001, first 7585; goods 9,009 of 12,001, first 8784;
    // world 7,422 of 12,001, first 7422; reach 7,421 of 12,001 states, 6,001 of 6,001 in the first
    // 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                7421, 7421, 12001, 11543, 12001, 7421, 7421, 7551, 7583, 8392, 9009, 7422,
            ],
            first: &[
                ("units", (7421, Some(3393241865), 1901678766)),
                ("builds", (7421, Some(331793807), 2606286225)),
                ("ammo", (8370, Some(1), 921766682)),
                ("groups", (7421, Some(2172338358), 1917123)),
                ("guys", (7421, Some(4128971196), 1422531110)),
                ("leaders", (7551, Some(1473370479), 814143512)),
                ("cities", (7583, Some(539043893), 624109624)),
                ("items", (7585, Some(1328428020), 1345729526)),
                ("goods", (8784, Some(3873929020), 3876812606)),
                ("world", (7422, Some(4189256067), 281868672)),
            ],
            over: None,
        },
        // Moved by item 4616 (`Army::find_target`'s probe marks the human's
        // Farm `0/2007` seen by the prober before `action_attack`: on 7421
        // `ever_seen` ours 1 against theirs 3, and each of the six took a
        // MOVE_TO for theirs' ATTACK, `unit_masks` +4, `guy_flags` +0x20):
        // 2 -> 12 lines whole, the row whole; every line's first parting
        // (7421, 7422, 7551, 7583, 7585, 8370, 8784) -> whole.
        moved: Some(Score {
            states: 12001,
            agreed: [12001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run1810
    // row 128, as found 2026-11-23 (item 4611, on `6fa43acc3`'s tree): 11 lines whole; leaders
    // 8,154 of 12,001, first 3338; reach 3,338 of 12,001 states, 3,338 of 6,001 in the first
    // 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                12001, 12001, 12001, 12001, 12001, 12001, 12001, 8154, 12001, 12001, 12001, 12001,
            ],
            first: &[("leaders", (3338, Some(2712824495), 2415749278))],
            over: None,
        },
        // Moved by item 4635 (`Leader::gain_tech`'s border arm: who=1, the
        // Russians, enters the Classical age on 3336 and theirs' fix
        // restarts every region's count; on 3338 `reg_terr[1]` ours 198,
        // 495, 447 against theirs 0, 104, 0): 11 -> 12 lines whole, the row
        // whole; leaders 8,154 -> 12,001, first 3338 -> whole.
        moved: Some(Score {
            states: 12001,
            agreed: [
                12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001,
            ],
            first: &[],
            over: None,
        }),
    }),
    // run1811
    // row 148, as found 2026-11-23 (item 4611, on `6fa43acc3`'s tree): 1 line whole; units 10,879
    // of 12,001, first 10879; builds 10,930 of 12,001, first 10908; ammo 10,970 of 12,001, first
    // 10888; deaths 10,994 of 12,001, first 10994; groups 11,045 of 12,001, first 10933; guys
    // 10,909 of 12,001, first 10909; leaders 10,944 of 12,001, first 10908; cities 10,964 of
    // 12,001, first 10908; items 11,556 of 12,001, first 11459; goods 11,695 of 12,001, first
    // 11198; world 10,913 of 12,001, first 10912; reach 10,879 of 12,001 states, 6,001 of 6,001
    // in the first 6,001.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [
                10879, 10930, 12001, 10970, 10994, 11045, 10909, 10944, 10964, 11556, 11695, 10913,
            ],
            first: &[
                ("units", (10879, Some(3473404783), 2285826991)),
                ("builds", (10908, Some(3337499215), 3915461255)),
                ("ammo", (10888, Some(2756447483), 379062916)),
                ("deaths", (10994, Some(2387741884), 2392132797)),
                ("groups", (10933, Some(907293491), 3971560240)),
                ("guys", (10909, Some(1753099358), 2173644070)),
                ("leaders", (10908, Some(1527486154), 257660620)),
                ("cities", (10908, Some(3068282017), 1805141196)),
                ("items", (11459, Some(1489378100), 1460542256)),
                ("goods", (11198, Some(4110382930), 4015224652)),
                ("world", (10912, Some(304981228), 1792976066)),
            ],
            over: None,
        },
        // Item 4618 (piece 37's three bays, the Xopilli Atlatl's 143 rounds
        // from 10888): 1 -> 11 lines whole; units part first on 10879 still.
        // Item 4637 (the Aztec slayer's mark, `unit_masks & 0x4000` on the
        // Citizen `0/1` struck by the Pikemen `2/49` on 10878): units
        // 10,879 -> 12,001; 11 -> 12 lines whole.
        moved: Some(Score {
            states: 12001,
            agreed: [
                12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001,
            ],
            first: &[],
            over: None,
        }),
    }),
];

/// The seventh battery's line: games whole of the eight, and games taken.
/// As found: row 68 whole to the original's end 3,948, six taken.
/// Item 4630 made row 28 whole to the original's end 4,247 (piece 1812's
/// bays): 1 -> 2. Item 4611 took rows 128 and 148 (run1810, run1811):
/// six taken -> eight. Item 4635 made row 128 whole to 12,000 (the
/// Russian age's border fix): 2 -> 3. Item 4637 made row 148 whole to
/// 12,000 (the Aztec slayer's mark): 3 -> 4. Item 4770 made row 8 whole
/// to 12,000 (a packer's re-search is `find_new_target` whole): 4 -> 5.
/// Item 4616 made row 108 whole to 12,000 (the probe marks the Farm seen
/// before it attacks): 5 -> 6.
#[cfg(test)]
pub(crate) const HELD_OUT_SEVENTH_LINE: (usize, usize) = (6, 8);

/// The seventh battery (item 4600): the sixth's recipe, the human ordering
/// every 600 frames to 11,400.
#[cfg(test)]
pub(crate) const SEVENTH: Battery = Battery {
    label: "Parity held out, seventh",
    item: 4600,
    run: 1804,
    table: &HELD_OUT_SEVENTH,
    scores: &SCORES_SEVENTH,
    scores_name: "SCORES_SEVENTH",
    line: HELD_OUT_SEVENTH_LINE,
    frames: SEVENTH_FRAMES,
};
