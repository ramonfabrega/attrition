//! **The lobby, a plain page** (item 4184; `docs/LOBBY.md`; DECISIONS 128
//! §6). The client opens on it under `--lobby`: one row a choice — every
//! setting the `GAMEINFO` block prints, the seed, the flags, and each
//! seat's kind, nation, name, team and handicap — moved through with the
//! arrows, typed into for a seed or a name, and started with Enter on its
//! last row through the client's `--lobby` door
//! (`rondata::free::FreeRunner::from_choices`). It is not the original's
//! interface; it is drawn in the debug overlay's font.
//!
//! Every change the page makes is one `rondata::lobby::Event`, applied to
//! its `Choices` and nothing else: what the page holds is what its events
//! made.

use rondata::lobby::{Choices, Event, NOT_OFFERED, PLAYERS, Roster, SETTINGS};

/// One row of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Setting(usize),
    Seed,
    Flag(u8),
    Kind(usize),
    Nation(usize),
    Name(usize),
    Team(usize),
    Handicap(usize),
    AddSeat,
    RemoveSeat,
    Start,
}

/// A key the page reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Backspace,
    Char(char),
}

/// What a key did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// The event the key made, applied.
    Event(Event),
    /// The event refused, and why.
    Refused(Event, String),
    /// Enter on the last row: start the game from the page's choices.
    Start,
}

/// The page: its choices, the install's lists, the row the cursor is on,
/// and the text typed into a seed or name row since the cursor came to it.
pub struct Page {
    pub choices: Choices,
    pub roster: Roster,
    pub row: usize,
    draft: Option<String>,
    /// The last refusal, or the start's notes, shown under the rows.
    pub note: Option<String>,
    /// The first row drawn, once the wheel or a press has said it
    /// ([`Page::scroll`], [`Page::hold`]); `None` keeps the cursor's row
    /// in the middle, and a key that moves the cursor lets go of it.
    top: Option<usize>,
}

/// The rows a window `height` pixels high has room for: its text lines at
/// the page's scale less the seven the title, the count, the keys and a
/// note take. The harness lobby's 52 rows fit a 1080-line window whole.
pub fn room(height: i32) -> usize {
    (height.max(0) as usize / 18).saturating_sub(7)
}

impl Page {
    /// The page on the harness lobby, the client's own start.
    pub fn new(roster: Roster) -> Result<Page, String> {
        let choices = Choices::harness(&roster)?;
        Ok(Page::on(choices, roster))
    }

    /// **The page set to a capture's lobby by its own keys** (item 4215,
    /// `--page-of`): a blank page, and for each of the lobby's events
    /// (`rondata::lobby::events_for`) the keys a person presses to make it
    /// (`keys_for`), pressed one by one. Refused when a key is refused or
    /// the page does not end on the capture's `GAMEINFO` block, field for
    /// field.
    pub fn of_capture(path: &std::path::Path, roster: Roster) -> Result<Page, String> {
        use std::io::BufRead;
        let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut text = String::new();
        for line in std::io::BufReader::new(file).split(b'\n') {
            let line = line.map_err(|e| e.to_string())?;
            let line: String = line.iter().map(|&b| b as char).collect();
            let line = line.trim_end_matches('\r');
            if line == "BEGIN GAME" || line.trim_start().starts_with("BEGIN FRAME") {
                break;
            }
            text.push_str(line);
            text.push('\n');
        }
        let lobby = rondata::lobby::Lobby::parse(&text)
            .ok_or_else(|| format!("{}: no GAMEINFO block", path.display()))?;
        let mut page = Page::on(Choices::blank(), roster);
        let roster = page.roster.clone();
        for e in rondata::lobby::events_for(&lobby, &roster) {
            for k in page.keys_for(&e) {
                if let Outcome::Refused(e, why) = page.key(k) {
                    return Err(format!("{e:?} refused: {why}"));
                }
            }
        }
        let parted = page.choices.lobby().partings(&lobby);
        if !parted.is_empty() {
            return Err(format!("the page parts: {}", parted.join("; ")));
        }
        Ok(page)
    }

    /// **One event made by the page's own keys** (item 4527): the keys a
    /// person presses for `e` (`keys_for`), each through `key`, and the
    /// page's choices afterwards asserted to be what `Choices::apply` of
    /// `e` alone gives. `--seat` and `--team` add the fifth battery's seat
    /// and team to a `--page-of` lobby this way.
    pub fn press(&mut self, e: &Event) -> Result<(), String> {
        let mut want = self.choices.clone();
        want.apply(e, &self.roster)?;
        for k in self.keys_for(e) {
            if let Outcome::Refused(e, why) = self.key(k) {
                return Err(format!("{e:?} refused: {why}"));
            }
        }
        if self.choices != want {
            return Err(format!("{e:?}: the page's keys made another lobby"));
        }
        Ok(())
    }

    /// The page holding `choices`.
    pub fn on(choices: Choices, roster: Roster) -> Page {
        Page {
            choices,
            roster,
            row: 0,
            draft: None,
            note: None,
            top: None,
        }
    }

    /// The rows, top to bottom.
    pub fn rows(&self) -> Vec<Row> {
        let mut r: Vec<Row> = (0..SETTINGS.len())
            .filter(|&i| i != PLAYERS && !NOT_OFFERED.contains(&i))
            .map(Row::Setting)
            .collect();
        r.push(Row::Seed);
        r.extend((0..self.roster.flags().len() as u8).map(Row::Flag));
        for s in 0..self.choices.seats.len() {
            r.extend([
                Row::Kind(s),
                Row::Nation(s),
                Row::Name(s),
                Row::Team(s),
                Row::Handicap(s),
            ]);
        }
        r.extend([Row::AddSeat, Row::RemoveSeat, Row::Start]);
        r
    }

    /// One key.
    pub fn key(&mut self, k: Key) -> Outcome {
        let rows = self.rows();
        let row = rows[self.row.min(rows.len() - 1)];
        match k {
            Key::Up | Key::Down => {
                let n = rows.len();
                self.row = if k == Key::Up {
                    (self.row + n - 1) % n
                } else {
                    (self.row + 1) % n
                };
                self.draft = None;
                self.top = None;
                return Outcome::Nothing;
            }
            // Enter plays, from any row (the page's last line says so);
            // on the two rows that are an act, it is the act.
            Key::Enter => {
                return match row {
                    Row::AddSeat => self.event(Event::AddSeat),
                    Row::RemoveSeat => self.event(Event::RemoveSeat),
                    _ => Outcome::Start,
                };
            }
            _ => {}
        }
        let step = |n: usize, v: usize| -> usize {
            if n == 0 {
                v
            } else if k == Key::Left {
                (v + n - 1) % n
            } else {
                (v + 1) % n
            }
        };
        let arrow = matches!(k, Key::Left | Key::Right);
        let c = &self.choices;
        let e = match row {
            Row::Setting(i) if arrow => Event::Set {
                setting: i,
                value: step(self.roster.entries(i), usize::from(c.entry(i))) as u8,
            },
            Row::Flag(b) if arrow => Event::Flag {
                bit: b,
                on: c.flags & (1 << b) == 0,
            },
            Row::Kind(s) if arrow => Event::Kind {
                seat: s,
                human: !c.seats[s].human,
            },
            Row::Nation(s) if arrow => Event::Nation {
                seat: s,
                tribe: step(self.roster.nations.len(), usize::from(c.seats[s].tribe)) as u8,
            },
            Row::Name(s) if arrow => {
                let leaders = self.leaders(s);
                let at = leaders.iter().position(|l| *l == c.seats[s].name);
                let index = match at {
                    Some(i) => step(leaders.len(), i),
                    None if k == Key::Left => leaders.len().saturating_sub(1),
                    None => 0,
                };
                self.draft = None;
                Event::Leader { seat: s, index }
            }
            Row::Team(s) if arrow => Event::Team {
                seat: s,
                team: step(
                    rondata::lobby::NO_TEAM as usize + 1,
                    c.seats[s].team as usize,
                ) as i32,
            },
            Row::Handicap(s) if arrow => Event::Handicap {
                seat: s,
                handicap: step(
                    self.roster
                        .category("handicaps")
                        .map_or(0, |c| c.names.len()),
                    c.seats[s].handicap as usize,
                ) as i32,
            },
            Row::Seed | Row::Name(_) => {
                let mut d = self.draft.take().unwrap_or_else(|| match row {
                    Row::Seed => c.seed.to_string(),
                    Row::Name(s) => c.seats[s].name.clone(),
                    _ => unreachable!(),
                });
                match (row, k) {
                    (_, Key::Backspace) => {
                        d.pop();
                    }
                    (Row::Seed, Key::Char(ch)) if ch.is_ascii_digit() => {
                        if d == "0" {
                            d.clear();
                        }
                        d.push(ch);
                    }
                    (Row::Name(_), Key::Char(ch)) => d.push(ch),
                    _ => {
                        self.draft = Some(d);
                        return Outcome::Nothing;
                    }
                }
                let e = match row {
                    Row::Seed => match d.parse::<u32>() {
                        Ok(v) => Some(Event::Seed(v)),
                        Err(_) if d.is_empty() => Some(Event::Seed(0)),
                        Err(_) => None,
                    },
                    Row::Name(s) => Some(Event::Name {
                        seat: s,
                        name: d.clone(),
                    }),
                    _ => None,
                };
                self.draft = Some(d);
                // A draft the block cannot print yet — an empty name, a
                // trailing space — waits for the next key, and says why.
                return match e {
                    Some(e) => match self.choices.apply(&e, &self.roster) {
                        Ok(()) => {
                            self.note = None;
                            Outcome::Event(e)
                        }
                        Err(why) => {
                            self.note = Some(why);
                            Outcome::Nothing
                        }
                    },
                    None => Outcome::Nothing,
                };
            }
            _ => return Outcome::Nothing,
        };
        self.event(e)
    }

    fn event(&mut self, e: Event) -> Outcome {
        match self.choices.apply(&e, &self.roster) {
            Ok(()) => {
                self.note = None;
                let n = self.rows().len();
                self.row = self.row.min(n - 1);
                Outcome::Event(e)
            }
            Err(why) => {
                self.note = Some(why.clone());
                Outcome::Refused(e, why)
            }
        }
    }

    fn leaders(&self, seat: usize) -> &[String] {
        self.roster
            .nations
            .get(usize::from(self.choices.seats[seat].tribe))
            .map_or(&[][..], |n| n.leaders.as_slice())
    }

    /// A row's text: its title and its value.
    fn text(&self, row: Row) -> String {
        let c = &self.choices;
        let entry = |id: &str, v: usize| -> String {
            self.roster
                .category(id)
                .and_then(|c| c.names.get(v))
                .cloned()
                .unwrap_or_else(|| v.to_string())
        };
        match row {
            Row::Setting(i) => {
                let id = rondata::lobby::CATEGORY[i].unwrap_or("");
                let title = self
                    .roster
                    .category(id)
                    .map(|c| c.title.trim_end_matches(':').to_string())
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| SETTINGS[i].replace('_', " "));
                format!("{title}: {}", entry(id, usize::from(c.entry(i))))
            }
            Row::Seed => format!("Seed: {}", self.draft_or(row, c.seed.to_string())),
            Row::Flag(b) => format!(
                "{}: {}",
                self.roster.flags()[usize::from(b)],
                if c.flags & (1 << b) != 0 { "on" } else { "off" }
            ),
            Row::Kind(s) => format!(
                "Seat {}: {}",
                s + 1,
                if c.seats[s].human {
                    "a person"
                } else {
                    "the computer"
                }
            ),
            Row::Nation(s) => format!(
                "  Nation: {}",
                self.roster
                    .nations
                    .get(usize::from(c.seats[s].tribe))
                    .map_or("?", |n| n.name.as_str())
            ),
            Row::Name(s) => format!("  Name: {}", self.draft_or(row, c.seats[s].name.clone())),
            Row::Team(s) => match c.seats[s].team {
                rondata::lobby::NO_TEAM => "  Team: none".to_string(),
                t => format!("  Team: {}", t + 1),
            },
            Row::Handicap(s) => format!(
                "  Handicap: {}",
                entry("handicaps", c.seats[s].handicap as usize)
            ),
            Row::AddSeat => "Add a seat".into(),
            Row::RemoveSeat => "Remove the last seat".into(),
            Row::Start => "Start".into(),
        }
    }

    fn draft_or(&self, row: Row, value: String) -> String {
        if self.rows().get(self.row) == Some(&row) {
            self.draft.clone().unwrap_or(value)
        } else {
            value
        }
    }

    /// **The rows drawn in `room` lines**: the first row of the scrolled
    /// window and its length. Start, the last row, is not scrolled: it
    /// stands in the room's last line whatever the window shows, so the
    /// page a window opens on draws it (item 5389, `docs/CLIENT_INPUT.md`
    /// §78.6). The window follows the cursor unless the wheel or a press
    /// holds it.
    fn window(&self, room: usize) -> (usize, usize) {
        let scrolled = self.rows().len() - 1;
        let span = room.max(1).min(scrolled + 1) - 1;
        let centred = self
            .row
            .min(scrolled.saturating_sub(1))
            .saturating_sub(span / 2);
        (self.top.unwrap_or(centred).min(scrolled - span), span)
    }

    /// The wheel: the window `by` rows down the list (up when negative),
    /// held there; the cursor and the settings stay.
    pub fn scroll(&mut self, room: usize, by: i32) {
        let (first, span) = self.window(room);
        let last = (self.rows().len() - 1 - span) as i32;
        self.top = Some((first as i32 + by).clamp(0, last) as usize);
    }

    /// The window held where it stands: a press moves the cursor to the
    /// row under it, and the rows do not move under the pointer.
    pub fn hold(&mut self, room: usize) {
        self.top = Some(self.window(room).0);
    }

    /// The page's lines: a title, the count of rows above and below the
    /// window when any is, at most `room` rows (the window's and Start),
    /// the keys, and the note.
    pub fn lines(&self, room: usize) -> Vec<String> {
        let rows = self.rows();
        let (first, span) = self.window(room);
        let below = rows.len() - 1 - first - span;
        let more = if first + below == 0 {
            String::new()
        } else {
            format!("  {first} ROWS ABOVE AND {below} BELOW: WHEEL OR UP/DOWN")
        };
        let mut out = vec!["ATTRITION - THE LOBBY".to_string(), more];
        let shown = (first..first + span).chain([rows.len() - 1]);
        for i in shown {
            let mark = if i == self.row { "> " } else { "  " };
            out.push(format!("{mark}{}", self.text(rows[i])));
        }
        out.push(String::new());
        out.push(
            "UP/DOWN OR CLICK: A ROW. WHEEL: SCROLL. LEFT/RIGHT OR CLICK: VALUE. TYPE: SEED/NAME."
                .into(),
        );
        out.push("ENTER OR CLICK START TO PLAY. ENTER ON ADD OR REMOVE A SEAT DOES THAT.".into());
        if let Some(n) = &self.note {
            out.push(n.clone());
        }
        out
    }

    /// Map a visible line index in [`Self::lines`] (0-based, where rows begin
    /// at line 2) back to the index into [`Self::rows`].
    pub fn row_at_line(&self, room: usize, line_idx: usize) -> Option<usize> {
        let (first, span) = self.window(room);
        let offset = line_idx.checked_sub(2)?;
        match offset.cmp(&span) {
            std::cmp::Ordering::Less => Some(first + offset),
            std::cmp::Ordering::Equal => Some(self.rows().len() - 1),
            std::cmp::Ordering::Greater => None,
        }
    }

    /// Click row `idx`: moves the cursor there and activates/cycles it
    /// (`right == true` steps backward on choice rows).
    pub fn click_row(&mut self, idx: usize, right: bool) -> Outcome {
        let rows = self.rows();
        let Some(&target) = rows.get(idx) else {
            return Outcome::Nothing;
        };
        self.row = idx;
        self.draft = None;
        match target {
            Row::Start | Row::AddSeat | Row::RemoveSeat => self.key(Key::Enter),
            Row::Seed | Row::Name(_) => Outcome::Nothing,
            _ => self.key(if right { Key::Left } else { Key::Right }),
        }
    }

    /// **The keys a person presses to make `e`** from where the page
    /// stands: down to its row, then the arrows, the typing or Enter that
    /// row takes. The door that replays a lobby as key presses: the tests'
    /// and `--page-of`'s ([`Page::of_capture`], item 4215).
    pub fn keys_for(&self, e: &Event) -> Vec<Key> {
        let c = &self.choices;
        let (row, mut keys) = match e {
            Event::Set { setting, value } => {
                let n = self.roster.entries(*setting);
                let (from, to) = (usize::from(c.entry(*setting)), usize::from(*value));
                // The two age rows are tied (`Choices::apply`), and every
                // press on the way is an event of its own: the keys take
                // the way on which the presses leave what the one event
                // leaves. Straight there, never round the list's end; but a
                // Random start is reached from the first entry backwards and
                // left for an age forwards, so that neither passes All
                // Technologies, which sets the end age.
                let random = usize::from(rondata::lobby::RANDOM_AGE_ENTRY);
                let straight = |from: usize, to: usize| {
                    if to >= from {
                        vec![Key::Right; to - from]
                    } else {
                        vec![Key::Left; from - to]
                    }
                };
                let keys = match *setting {
                    rondata::lobby::ENDING_TECHNOLOGY => straight(from, to),
                    rondata::lobby::STARTING_TECHNOLOGY if to == random && from != random => {
                        vec![Key::Left; from + 1]
                    }
                    rondata::lobby::STARTING_TECHNOLOGY if from == random && to + 1 < random => {
                        vec![Key::Right; to + 1]
                    }
                    rondata::lobby::STARTING_TECHNOLOGY => straight(from, to),
                    _ => vec![Key::Right; (to + n - from) % n.max(1)],
                };
                (Row::Setting(*setting), keys)
            }
            Event::Seed(v) => {
                let now = c.seed.to_string();
                let mut k = vec![Key::Backspace; now.len()];
                k.extend(v.to_string().chars().map(Key::Char));
                (Row::Seed, k)
            }
            Event::Flag { bit, on } => {
                let is = c.flags & (1 << bit) != 0;
                (
                    Row::Flag(*bit),
                    if is == *on { vec![] } else { vec![Key::Right] },
                )
            }
            Event::AddSeat => (Row::AddSeat, vec![Key::Enter]),
            Event::RemoveSeat => (Row::RemoveSeat, vec![Key::Enter]),
            Event::Kind { seat, human } => (
                Row::Kind(*seat),
                if c.seats[*seat].human == *human {
                    vec![]
                } else {
                    vec![Key::Right]
                },
            ),
            Event::Nation { seat, tribe } => {
                let n = self.roster.nations.len();
                let d = (usize::from(*tribe) + n - usize::from(c.seats[*seat].tribe)) % n;
                (Row::Nation(*seat), vec![Key::Right; d])
            }
            Event::Leader { seat, index } => {
                let leaders = self.leaders(*seat);
                let n = leaders.len();
                let d = match leaders.iter().position(|l| *l == c.seats[*seat].name) {
                    Some(at) => (index + n - at) % n,
                    None => index + 1,
                };
                (Row::Name(*seat), vec![Key::Right; d])
            }
            Event::Name { seat, name } => {
                let mut k = vec![Key::Backspace; c.seats[*seat].name.chars().count()];
                k.extend(name.chars().map(Key::Char));
                (Row::Name(*seat), k)
            }
            Event::Team { seat, team } => {
                let n = rondata::lobby::NO_TEAM as usize + 1;
                let d = (*team as usize + n - c.seats[*seat].team as usize) % n;
                (Row::Team(*seat), vec![Key::Right; d])
            }
            Event::Handicap { seat, handicap } => {
                let n = self
                    .roster
                    .category("handicaps")
                    .map_or(1, |c| c.names.len());
                let d = (*handicap as usize + n - c.seats[*seat].handicap as usize) % n;
                (Row::Handicap(*seat), vec![Key::Right; d])
            }
        };
        let to = self.rows().iter().position(|r| *r == row).expect("the row");
        let mut nav: Vec<Key> = if to >= self.row {
            vec![Key::Down; to - self.row]
        } else {
            vec![Key::Up; self.row - to]
        };
        // A typed row starts its draft afresh: leave and come back.
        if matches!(row, Row::Seed | Row::Name(_)) && nav.is_empty() {
            nav = vec![Key::Down, Key::Up];
        }
        nav.append(&mut keys);
        nav
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rondata::lobby::{Lobby, events_for, lobbies_on_disk};
    use std::path::PathBuf;

    fn install() -> Option<PathBuf> {
        let root = PathBuf::from(std::env::var_os("RON_INSTALL")?);
        root.join("Data/rules.xml").is_file().then_some(root)
    }

    /// **`press` adds a seat and a team by the page's keys** (item 4527):
    /// the harness lobby, a third seat of nation 0 and the human and that
    /// seat on team 0, as `--seat 0 --team 0=0 --team 2=0` does. The block
    /// prints three rows, the third the Aztecs' first leader, and the two
    /// on team 0. A team past `NO_TEAM` is refused and leaves the page.
    #[test]
    fn press_adds_a_seat_and_a_team_by_the_page_s_keys() {
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let mut page = Page::new(Roster::read(&root).unwrap()).unwrap();
        assert_eq!(page.choices.seats.len(), 2);
        page.press(&Event::AddSeat).unwrap();
        page.press(&Event::Nation { seat: 2, tribe: 0 }).unwrap();
        page.press(&Event::Team { seat: 0, team: 0 }).unwrap();
        page.press(&Event::Team { seat: 2, team: 0 }).unwrap();
        let teams: Vec<i32> = page.choices.seats.iter().map(|s| s.team).collect();
        assert_eq!(teams, [0, rondata::lobby::NO_TEAM, 0]);
        let block = page.choices.block();
        assert_eq!(block.matches("BEGIN PLAYER").count(), 3);
        assert!(block.contains("PLAYERS 2"), "{block}");
        let before = page.choices.clone();
        assert!(page.press(&Event::Team { seat: 1, team: 9 }).is_err());
        assert_eq!(page.choices, before);
    }

    /// **The age rows' keys make what the one event makes** (item 5388,
    /// arm a; `docs/LOBBY.md` §2.1): from every state the two tied rows
    /// reach, each entry of each row pressed through `press`, which refuses
    /// when the keys' presses leave another lobby than `Choices::apply` of
    /// the event alone. Early Info Age is refused and leaves the page.
    #[test]
    fn the_age_rows_keys_make_what_the_event_makes() {
        use rondata::lobby::{EARLY_INFO_AGE, ENDING_TECHNOLOGY, STARTING_TECHNOLOGY};
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = Roster::read(&root).unwrap();
        let ages = |c: &Choices| {
            (
                c.settings[STARTING_TECHNOLOGY],
                c.settings[ENDING_TECHNOLOGY],
            )
        };
        let mut seen = std::collections::BTreeSet::new();
        let mut open = vec![Page::new(roster.clone()).unwrap().choices];
        let mut pressed = 0;
        while let Some(c) = open.pop() {
            if !seen.insert(ages(&c)) {
                continue;
            }
            let sets = (0..roster.entries(STARTING_TECHNOLOGY) as u8)
                .map(|v| (STARTING_TECHNOLOGY, v))
                .chain((0..EARLY_INFO_AGE).map(|v| (ENDING_TECHNOLOGY, v)));
            for (setting, value) in sets {
                let mut page = Page::on(c.clone(), roster.clone());
                page.press(&Event::Set { setting, value })
                    .unwrap_or_else(|e| panic!("{:?} then {setting}={value}: {e}", ages(&c)));
                pressed += 1;
                open.push(page.choices);
            }
            let mut page = Page::on(c.clone(), roster.clone());
            assert!(
                page.press(&Event::Set {
                    setting: ENDING_TECHNOLOGY,
                    value: EARLY_INFO_AGE,
                })
                .is_err()
            );
            assert_eq!(page.choices, c);
        }
        assert_eq!(seen.len(), 43, "{seen:?}");
        assert_eq!(pressed, 43 * 17);
        // The survey's s038, as `--set` presses it: the end age's third
        // entry, then the start age's fourth.
        let mut page = Page::new(roster).unwrap();
        for (setting, value) in [(ENDING_TECHNOLOGY, 2), (STARTING_TECHNOLOGY, 3)] {
            page.press(&Event::Set { setting, value }).unwrap();
        }
        assert_eq!(ages(&page.choices), (3, 3));
    }

    /// **P18, the page's rows answer the mouse** (`docs/PLAY.md`): a
    /// click on a drawn line is the row drawn there, scrolled or not, and
    /// none above the rows or below them; a click on a choice row steps its
    /// value, a right click steps it back, on the seed it only moves the
    /// cursor, and on Start it starts.
    #[test]
    fn a_click_on_a_page_line_is_the_row_drawn_there() {
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let mut page = Page::new(Roster::read(&root).unwrap()).unwrap();
        let rows = page.rows();
        for room in [5, rows.len()] {
            for cursor in [0, 10, rows.len() - 1] {
                page.row = cursor;
                let lines = page.lines(room);
                assert_eq!(page.row_at_line(room, 0), None);
                assert_eq!(page.row_at_line(room, 1), None);
                assert_eq!(page.row_at_line(room, room.min(rows.len()) + 2), None);
                for (line, drawn) in lines
                    .iter()
                    .enumerate()
                    .take(room.min(rows.len()) + 2)
                    .skip(2)
                {
                    let row = page.row_at_line(room, line).expect("a row line");
                    assert!(
                        drawn.ends_with(&page.text(rows[row])),
                        "room {room}, cursor {cursor}: line {line} draws {:?}, the click took row {row}",
                        drawn
                    );
                    assert_eq!(drawn.starts_with("> "), row == cursor);
                }
            }
        }
        let setting = rows
            .iter()
            .position(|r| matches!(r, Row::Setting(_)))
            .expect("a setting row");
        let before = page.choices.clone();
        assert!(matches!(page.click_row(setting, false), Outcome::Event(_)));
        assert_eq!(page.row, setting);
        assert_ne!(page.choices, before, "a click steps the value");
        page.click_row(setting, true);
        assert_eq!(page.choices, before, "a right click steps it back");
        let seed = rows.iter().position(|r| *r == Row::Seed).expect("the seed");
        assert_eq!(page.click_row(seed, false), Outcome::Nothing);
        assert_eq!((page.row, &page.choices), (seed, &before));
        assert_eq!(page.click_row(rows.len() - 1, false), Outcome::Start);
        assert_eq!(page.click_row(rows.len(), false), Outcome::Nothing);
    }

    /// **The page's own keys set every lobby on disk** (item 4184): for
    /// each lobby, a blank page is driven by the key presses a person would
    /// make — `keys_for` each of the lobby's events, pressed one by one —
    /// and only the events the page itself emits are kept. Its choices must
    /// then print the dump's `GAMEINFO` block, line for line and field for
    /// field, and the events it emitted must be the lobby's.
    #[test]
    fn the_page_s_keys_set_every_lobby_on_disk() {
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let dir = crate::world::gamelog_dir();
        // The tree's lobbies, not the machine's (`rondata::corpus`).
        let Ok(lobbies) = lobbies_on_disk(&dir, rondata::corpus::Ledger::of_tree()) else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        if lobbies.is_empty() {
            eprintln!("skipping: no lobbies under {}", dir.display());
            return;
        }
        let roster = Roster::read(&root).unwrap();
        let mut set = 0;
        let mut parted = Vec::new();
        for l in &lobbies {
            let theirs = Lobby::parse(&l.block).unwrap();
            let mut page = Page::on(Choices::blank(), roster.clone());
            let mut emitted = Vec::new();
            for e in events_for(&theirs, &roster) {
                for k in page.keys_for(&e) {
                    match page.key(k) {
                        Outcome::Event(e) => emitted.push(e),
                        Outcome::Refused(e, why) => {
                            panic!("{}: {e:?} refused: {why}", l.captures[0])
                        }
                        _ => {}
                    }
                }
            }
            let ours = page.choices.lobby();
            if ours == theirs && page.choices.lines() == l.lines {
                set += 1;
            } else {
                parted.push((l.captures[0].clone(), ours.partings(&theirs)));
            }
            // What the page holds is its emitted events' doing alone.
            let mut replay = Choices::blank();
            for e in &emitted {
                replay.apply(e, &roster).unwrap();
            }
            assert_eq!(replay, page.choices, "{}", l.captures[0]);
        }
        println!("the page's keys set {set} of {} lobbies", lobbies.len());
        assert!(parted.is_empty(), "{parted:#?}");
        assert_eq!(set, rondata::lobby::LOBBY_PAGE);
    }

    /// **East Indies from the page, through the client** (item 4215): the
    /// first East Indies lobby on disk set by the page's own keys, opened
    /// as Start opens it (`Game::Page`), against the lobby's built start
    /// (`FreeRunner::from_lobby` on its capture): the scene on frame 0 and
    /// after `LOBBY_WALK` frames walked off-screen, and the ground the
    /// client draws — the built start's own tileset and `World.seed`, the
    /// capture's `WORLD seed`, not the pair's Great Lakes.
    #[test]
    fn east_indies_from_the_page_opens_its_own_start() {
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let dir = crate::world::gamelog_dir();
        let Ok(lobbies) = lobbies_on_disk(&dir, rondata::corpus::Ledger::of_tree()) else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((l, theirs)) = lobbies
            .iter()
            .filter_map(|l| Some((l, Lobby::parse(&l.block)?)))
            .find(|(_, b)| b.get("MAP_STYLE") == Some("18"))
        else {
            eprintln!("skipping: no East Indies lobby under {}", dir.display());
            return;
        };
        let roster = Roster::read(&root).unwrap();
        let page = Page::of_capture(&dir.join(&l.captures[0]), roster).unwrap();
        assert_eq!(page.choices.lobby(), theirs, "{}", l.captures[0]);
        let mut ours = crate::world::World::open_game(
            &root,
            &dir,
            crate::world::Game::Page(Box::new(page.choices.clone())),
        )
        .unwrap();
        let loaded = rondata::load::load(&rondata::Install::new(&root)).unwrap();
        let capture = dir.join(&l.captures[0]);
        let mut built =
            rondata::free::FreeRunner::from_lobby(&loaded, &capture, sim::Tuning::RON).unwrap();
        let seed: u32 = rondata::capture::indexed::IndexedCapture::open(&capture)
            .unwrap()
            .with_replay_initial(|init| {
                init.world
                    .iter()
                    .find(|(k, _)| *k == "seed")
                    .and_then(|(_, v)| v.trim().parse().ok())
            })
            .unwrap()
            .expect("the start's WORLD seed");
        let ground = ours.ground_art().map(|(t, s)| (t.to_string(), s));
        println!(
            "{}: the client's ground {ground:?}, the dump's WORLD seed {seed}",
            l.captures[0]
        );
        assert_eq!(
            ground.as_ref().map(|g| (g.0.as_str(), g.1)),
            built.ground(),
            "the client draws the built start's ground"
        );
        assert_eq!(ground.map(|g| g.1), Some(seed), "World.seed");
        assert!(ours.runner.scene(None) == built.scene(None), "frame 0");
        let walk = rondata::lobby::LOBBY_WALK as i64;
        ours.run_to(walk);
        while built.frame() < walk {
            built.step();
        }
        assert!(ours.runner.scene(None) == built.scene(None), "frame {walk}");
        assert!(!built.scene(None).units.is_empty(), "a scene with units");
    }

    /// **Start on the page opens the minted lobby's game**: the page's
    /// opening through `Game::Page` (the window's Start) against
    /// `Game::Lobby` (run53's dump's block, the headless `--lobby`'s door
    /// before item 4780), the scene
    /// compared on frame 0 and after 40 frames.
    #[test]
    fn start_on_the_page_opens_the_minted_lobby_s_game() {
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let logs = crate::world::gamelog_dir();
        if !logs.join(rondata::script::LOBBY_DUMP).is_file() {
            eprintln!("skipping: no {}", rondata::script::LOBBY_DUMP);
            return;
        }
        let mut page = Page::new(Roster::read(&root).unwrap()).unwrap();
        page.key(Key::Up);
        assert_eq!(page.key(Key::Enter), Outcome::Start);
        let open = |g| crate::world::World::open_game(&root, &logs, g).unwrap();
        let mut ours = open(crate::world::Game::Page(Box::new(page.choices.clone())));
        let mut theirs = open(crate::world::Game::Lobby);
        // Item 4215: a built start draws its own ground; on the harness
        // lobby that is the ground the client drew before from the pair's
        // start dump (the same map: Great Lakes, seed 12345).
        let start = logs.join(crate::world::START_DUMP);
        let pair = (
            crate::world::lobby_tileset(&root, &start),
            rondata::mapgen::start_head(&start)
                .ok()
                .flatten()
                .map(|h| rondata::mapgen::start_grid(&h).seed as u32),
        );
        let built = theirs.ground_art().map(|(t, s)| (t.to_string(), s));
        println!("the harness lobby's ground {built:?}, the pair's {pair:?}");
        assert_eq!(built.as_ref().map(|g| g.0.clone()), pair.0);
        assert_eq!(built.map(|g| g.1), pair.1);
        assert_eq!(ours.ground_art(), theirs.ground_art());
        assert!(
            ours.runner.scene(None) == theirs.runner.scene(None),
            "frame 0"
        );
        ours.run_to(40);
        theirs.run_to(40);
        assert!(
            ours.runner.scene(None) == theirs.runner.scene(None),
            "frame 40"
        );
        assert!(
            !ours.runner.scene(None).units.is_empty(),
            "a scene with units"
        );
    }

    /// **Every lobby starts from the install alone** (item 4780,
    /// `docs/START.md` §5): each lobby on disk set on a blank page by its
    /// events (the test's read of the logs: the list and each `GAMEINFO`
    /// block), then opened as the window's Start opens it
    /// (`World::open_game` of `Game::Page`) with the logs directory an
    /// empty one, and walked `LOBBY_WALK` frames. Each start draws its own
    /// composed ground, and the empty directory is still empty after. It
    /// can fail: the pair's game on the same empty directory is refused.
    #[test]
    fn every_lobby_starts_from_the_install_alone() {
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let dir = crate::world::gamelog_dir();
        let Ok(lobbies) = lobbies_on_disk(&dir, rondata::corpus::Ledger::of_tree()) else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        if lobbies.is_empty() {
            eprintln!("skipping: no lobbies under {}", dir.display());
            return;
        }
        let empty = std::env::temp_dir().join(format!("attrition-4780-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();
        assert!(
            crate::world::World::open_game(&root, &empty, crate::world::Game::Pair).is_err(),
            "the pair's game reads the logs: an empty directory refuses it"
        );
        let roster = Roster::read(&root).unwrap();
        let walk = rondata::lobby::LOBBY_WALK as i64;
        let chunks: Vec<&[rondata::lobby::OnDisk]> =
            lobbies.chunks(lobbies.len().div_ceil(4)).collect();
        let results: Vec<(String, Result<(), String>)> = std::thread::scope(|s| {
            let handles: Vec<_> = chunks
                .iter()
                .map(|chunk| {
                    let (root, empty, roster) = (&root, &empty, &roster);
                    s.spawn(move || {
                        chunk
                            .iter()
                            .map(|l| {
                                let name = l.captures[0].clone();
                                let theirs = Lobby::parse(&l.block).unwrap();
                                let mut choices = Choices::blank();
                                for e in events_for(&theirs, roster) {
                                    choices.apply(&e, roster).unwrap();
                                }
                                let r = crate::world::World::open_game(
                                    root,
                                    empty,
                                    crate::world::Game::Page(Box::new(choices)),
                                )
                                .and_then(|mut w| {
                                    if w.ground_art().is_none() {
                                        return Err("no ground of its own".into());
                                    }
                                    w.run_to(walk);
                                    let f = w.runner.frame();
                                    let units = w.runner.scene(None).units.len();
                                    (f == walk && units > 0)
                                        .then_some(())
                                        .ok_or(format!("frame {f}, {units} units"))
                                });
                                (name, r)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        let left: Vec<_> = std::fs::read_dir(&empty).unwrap().collect();
        assert!(left.is_empty(), "the start wrote into the logs directory");
        let _ = std::fs::remove_dir_all(&empty);
        let started = results.iter().filter(|(_, r)| r.is_ok()).count();
        let failed: Vec<_> = results.iter().filter(|(_, r)| r.is_err()).collect();
        println!(
            "from the install alone: {started} of {} lobbies started and walked {walk} frames",
            lobbies.len()
        );
        assert!(failed.is_empty(), "{failed:#?}");
        assert_eq!(started, rondata::lobby::LOBBY_FROM_INSTALL);
        assert_eq!(lobbies.len(), rondata::diff::START_LOBBIES);
    }

    /// The page opens on the harness lobby and starts on its last row.
    #[test]
    fn the_page_opens_on_the_harness_lobby_and_starts_from_its_last_row() {
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = Roster::read(&root).unwrap();
        let mut page = Page::new(roster.clone()).unwrap();
        assert_eq!(page.choices, Choices::harness(&roster).unwrap());
        assert_eq!(page.key(Key::Up), Outcome::Nothing);
        assert_eq!(page.rows()[page.row], Row::Start);
        assert_eq!(page.key(Key::Enter), Outcome::Start);
        // The map style's row moves Great Lakes on by one, and back.
        page.row = 1;
        let Outcome::Event(Event::Set { setting: 1, value }) = page.key(Key::Right) else {
            panic!("the style's row")
        };
        assert_eq!(value, 15);
        page.key(Key::Left);
        assert_eq!(page.choices, Choices::harness(&roster).unwrap());
        let lines = page.lines(40);
        assert!(
            lines.iter().any(|l| l == "> Map Style: Great Lakes"),
            "{lines:#?}"
        );
        // Every character the page prints has a glyph.
        let all: Vec<String> = (0..page.rows().len())
            .flat_map(|r| {
                page.row = r;
                page.lines(80)
            })
            .collect();
        for ch in all.iter().flat_map(|l| l.chars()).filter(|c| *c != ' ') {
            assert!(crate::overlay::has_glyph(ch), "no glyph for {ch:?}");
        }
    }

    /// **A whole game from the page, on each map** (item 4799,
    /// `docs/START.md` §5; `rondata::lobby::LOBBY_WHOLE_GAMES`): for each
    /// of `WHOLE_GAME_STYLES`, the first lobby on disk of that `MAP_STYLE`
    /// (the test's read), its events on `Choices::blank`, opened as the
    /// window's Start opens it (`World::open_game` of `Game::Page`) with the
    /// logs directory empty, and walked `WHOLE_GAME_WALK` frames or to the
    /// game's end (`Sim::game_over`), no input; a walk that ends ends on the
    /// frame `WHOLE_GAME_ENDS` pins, the original's own. A panic is caught with the
    /// frame it stopped on and its message (the default hook prints its
    /// place on stderr): the walk's finding, parked; the count pins what
    /// walks. Four threads.
    #[test]
    fn a_whole_game_from_the_page_on_each_map() {
        use rondata::lobby::{LOBBY_WHOLE_GAMES, WHOLE_GAME_STYLES, WHOLE_GAME_WALK};
        use std::sync::atomic::{AtomicI64, Ordering};
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let dir = crate::world::gamelog_dir();
        let Ok(lobbies) = lobbies_on_disk(&dir, rondata::corpus::Ledger::of_tree()) else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        if lobbies.is_empty() {
            eprintln!("skipping: no lobbies under {}", dir.display());
            return;
        }
        let roster = Roster::read(&root).unwrap();
        let style_of = |l: &rondata::lobby::OnDisk| -> Option<i32> {
            Lobby::parse(&l.block)?
                .get("MAP_STYLE")?
                .trim()
                .parse()
                .ok()
        };
        let picks: Vec<(i32, &rondata::lobby::OnDisk)> = WHOLE_GAME_STYLES
            .iter()
            .map(|&id| {
                let l = lobbies
                    .iter()
                    .find(|l| style_of(l) == Some(id))
                    .unwrap_or_else(|| panic!("no lobby of MAP_STYLE {id} on disk"));
                (id, l)
            })
            .collect();
        let empty = std::env::temp_dir().join(format!("attrition-4799-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();
        let last = WHOLE_GAME_WALK as i64;
        let chunks: Vec<&[(i32, &rondata::lobby::OnDisk)]> =
            picks.chunks(picks.len().div_ceil(4)).collect();
        type Walked = Result<(i64, bool, usize, f64), String>;
        let results: Vec<(i32, String, Walked)> = std::thread::scope(|s| {
            let handles: Vec<_> = chunks
                .iter()
                .map(|chunk| {
                    let (root, empty, roster) = (&root, &empty, &roster);
                    s.spawn(move || {
                        chunk
                            .iter()
                            .map(|&(id, l)| {
                                let name = l.captures[0].clone();
                                let theirs = Lobby::parse(&l.block).unwrap();
                                let mut choices = Choices::blank();
                                for e in events_for(&theirs, roster) {
                                    choices.apply(&e, roster).unwrap();
                                }
                                let t0 = std::time::Instant::now();
                                let at = AtomicI64::new(0);
                                let walk =
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        let mut w = crate::world::World::open_game(
                                            root,
                                            empty,
                                            crate::world::Game::Page(Box::new(choices)),
                                        )?;
                                        while w.runner.frame() < last && !w.runner.sim().game_over()
                                        {
                                            let f = w.runner.frame() + 1;
                                            at.store(f, Ordering::Relaxed);
                                            w.run_to(f);
                                        }
                                        Ok::<_, String>((
                                            w.runner.frame(),
                                            w.runner.sim().game_over(),
                                            w.runner.scene(None).units.len(),
                                        ))
                                    }));
                                let secs = t0.elapsed().as_secs_f64();
                                let r = match walk {
                                    Ok(Ok((f, over, units))) => Ok((f, over, units, secs)),
                                    Ok(Err(e)) => Err(format!("refused to open: {e}")),
                                    Err(p) => {
                                        let msg = p
                                            .downcast_ref::<String>()
                                            .cloned()
                                            .or_else(|| {
                                                p.downcast_ref::<&str>().map(|s| s.to_string())
                                            })
                                            .unwrap_or_default();
                                        Err(format!(
                                            "panicked on frame {}: {msg}",
                                            at.load(Ordering::Relaxed)
                                        ))
                                    }
                                };
                                (id, name, r)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        let left: Vec<_> = std::fs::read_dir(&empty).unwrap().collect();
        assert!(left.is_empty(), "the walk wrote into the logs directory");
        let _ = std::fs::remove_dir_all(&empty);
        for (id, name, r) in &results {
            let style = rondata::mapgen::lakes::Style::of(i64::from(*id));
            match r {
                Ok((f, over, units, secs)) => println!(
                    "{style:?} ({id}) {name}: frame {f}, over {over}, {units} units, {secs:.1} s"
                ),
                Err(e) => println!("{style:?} ({id}) {name}: {e}"),
            }
        }
        let whole = results
            .iter()
            .filter(|(_, _, r)| r.as_ref().is_ok_and(|(f, over, _, _)| *f == last || *over))
            .count();
        println!(
            "a whole game on {whole} of {} maps, walked {last} frames or to the game's end",
            WHOLE_GAME_STYLES.len()
        );
        assert_eq!(whole, LOBBY_WHOLE_GAMES);
        let ends: Vec<(i32, i64)> = results
            .iter()
            .filter_map(|(id, _, r)| match r {
                Ok((f, true, _, _)) => Some((*id, *f)),
                _ => None,
            })
            .collect();
        assert_eq!(ends, rondata::lobby::WHOLE_GAME_ENDS, "the walks that end");
    }

    /// **The harness lobby's page start walked a whole game** (item 4799's
    /// first act, `docs/START.md` §5): `Choices::harness` opened as the
    /// window's Start opens it (`World::open_game` of `Game::Page`) with the
    /// logs directory empty, and walked to `RON_WHOLE_FRAMES` (24,000) or
    /// the game's end (`Sim::game_over`), timed. Ignored: the walk is
    /// minutes, not a gate's seconds. Run it under `zsh tools/check.sh
    /// test` for the host budget's peak.
    #[test]
    #[ignore]
    fn the_harness_lobby_s_page_start_walked_a_whole_game() {
        let Some(root) = install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let last: i64 = std::env::var("RON_WHOLE_FRAMES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(24_000);
        let empty = std::env::temp_dir().join(format!("attrition-4799-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();
        let roster = Roster::read(&root).unwrap();
        let choices = Choices::harness(&roster).unwrap();
        let t0 = std::time::Instant::now();
        let mut w = crate::world::World::open_game(
            &root,
            &empty,
            crate::world::Game::Page(Box::new(choices)),
        )
        .unwrap();
        println!("opened in {:.2} s", t0.elapsed().as_secs_f64());
        let mut lap = std::time::Instant::now();
        while w.runner.frame() < last && !w.runner.sim().game_over() {
            let next = (w.runner.frame() + 1000).min(last);
            while w.runner.frame() < next && !w.runner.sim().game_over() {
                let f = w.runner.frame() + 1;
                w.run_to(f);
            }
            println!(
                "frame {}: {} units, {:.2} s this lap, {:.1} s in all",
                w.runner.frame(),
                w.runner.scene(None).units.len(),
                lap.elapsed().as_secs_f64(),
                t0.elapsed().as_secs_f64()
            );
            lap = std::time::Instant::now();
        }
        let left: Vec<_> = std::fs::read_dir(&empty).unwrap().collect();
        let _ = std::fs::remove_dir_all(&empty);
        assert!(left.is_empty(), "the walk wrote into the logs directory");
        println!(
            "whole game: frame {} of {last}, over {}, {:.1} s",
            w.runner.frame(),
            w.runner.sim().game_over(),
            t0.elapsed().as_secs_f64()
        );
    }
}
