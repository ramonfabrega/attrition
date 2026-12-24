//! **The diplomacy screen** (item 5329, `docs/CLIENT_INPUT.md` §52,
//! `docs/PLAY.md` P26's second step): peace, war and alliance with each
//! other leader, the offers and the tribute, minted as the nine orders of
//! §50.1 and issued through the runner like any other.
//!
//! The original's two screens are the overview (`IFaceDiplo`, a row per
//! other leader) and the negotiation screen (`IFaceDiploNeg`, one leader
//! `whom`). This module is their state and their click handlers, with no
//! pixels: a [`Click`] in, an [`Outcome`] out, and the order the
//! original's handler would mint, with `who` the console's own leader
//! (the stream reads `who` off the order, §51.1).
//!
//! **What is the original's**: which order a click mints, its values, and
//! the refusals `Options::do_declare_war` gives before it opens its
//! confirmation (§52.1). **What is ours**: the layout, look and wording,
//! the screen's lines ([`Diplomacy::lines`]), and that every check and
//! button stays offered where the original's `update_visibility` hides some
//! (§52.3).
//!
//! A computer answers an offer on its next `Leader::diplomacy` pass, so an
//! outcome shows on a later tick, never on the click: the screen reads the
//! sim afresh for every line it draws and every click it takes.

use rondata::commands::Command;
use rondata::recgame::Order;
use sim::economy::Resource;
use sim::leaders::declare::ALLY_TO_WAR_DELAY;
use sim::{Player, Sim};

/// A give or demand click with no modifier: `IFaceDiploNeg::on_button_
/// clicked`'s 100, and `Options::exec`'s `OPTION_TRIBUTE` arm.
pub const TRIBUTE_CLICK: i32 = 100;

/// The same with shift held (`GetKeyState(VK_SHIFT)`): 500.
pub const TRIBUTE_SHIFT: i32 = 500;

/// A demand with alt held (`GetKeyState(VK_MENU)`): 1000. A give with alt
/// offers the whole stock instead ([`Diplomacy::click`]).
pub const DEMAND_ALT: i32 = 1000;

/// `Game::teams_locked`'s free styles: a team style outside these locks
/// the teams, and `do_declare_war` refuses a declaration on a leader who
/// is not neutral.
const FREE_TEAM_STYLES: [i32; 3] = [0, 8, 11];

/// Team style 7, the one `LeaderData::is_neutral` answers in.
const NEUTRALS_STYLE: i32 = 7;

/// `LeaderData::is_neutral`'s team: 8, no team.
const NEUTRAL_TEAM: i32 = 8;

/// The modifiers the original reads with `GetKeyState` at the click.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub shift: bool,
    pub alt: bool,
}

/// What a person clicked on the screen, for one other leader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// The overview's declare, or the negotiation screen's
    /// (`Options::do_declare_war(whom)`): a refusal, or the confirmation.
    Declare,
    /// The peace check (`on_check_clicked`): peace asked, or the ask
    /// withdrawn when peace is already the ask.
    Peace,
    /// The alliance check: the same with the alliance.
    Alliance,
    /// The treaty spot `0`, `1` or `2` (`on_spot_left_click`): that treaty
    /// asked (spot 0 is −1, the ask withdrawn), unless it is the ask
    /// already.
    Spot(i32),
    /// An attack check on slot `whose`: the request toggled.
    Attack(Player),
    /// A good's give button.
    Give(Resource, Mods),
    /// A good's demand button.
    Demand(Resource, Mods),
    /// The accept button.
    Accept,
    /// The reject button: a reject when the other has committed the deal,
    /// the table cleared otherwise.
    Reject,
    /// `Options::exec`'s clear of the tributes alone (no button of the
    /// negotiation screen mints it).
    ClearTributes,
    /// The overview's status button (item 5592, `docs/CLIENT_INPUT.md`
    /// §138.1): who of the two hears the other's lines.
    Status,
}

/// Why `do_declare_war` gave a feedback line and minted nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Inside `ally_to_war_delay` frames of an alliance broken between the
    /// two (the string at `+0xe72c`).
    TooSoon,
    /// The lobby's team style locks the teams and the leader is not
    /// neutral (`+0xe740`).
    TeamsLocked,
    /// `LeaderData::afford_dow` refused: the purse cannot pay the
    /// declaration (`LeaderOut::warn_resources`).
    CannotAfford,
    /// A war under rush rules not yet run out (`Game::say_no_war`).
    NoWarYet,
}

/// The confirmation `do_declare_war` opens: popup 1 breaks an alliance,
/// popup 0 declares war; `extra_data` is the leader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Confirm {
    pub whom: Player,
    /// 1 an alliance broken to peace, 0 war.
    pub level: i32,
}

/// What a click did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// An order, to be issued through the runner.
    Order(Order),
    /// A confirmation is open; [`Diplomacy::answer`] closes it.
    Confirm(Confirm),
    /// A feedback line and no order.
    Refused(Refusal),
    /// Nothing at all: the original's handler returns without a word.
    Nothing,
}

/// One other leader's row: what the screen shows of the two records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub whom: Player,
    /// `diplos[me][whom]` as the console's leader holds it: 0 war, 1
    /// peace, 2 allied.
    pub relation: i32,
    /// The treaty the console's leader asks of `whom`, −1 none.
    pub asked: i32,
    /// The treaty `whom` asks of the console's leader, −1 none.
    pub offered: i32,
    /// The console's leader has committed the deal.
    pub committed: bool,
    /// `whom` has committed it.
    pub they_committed: bool,
    /// The goods on the table, by good, as the console's record holds
    /// them: positive the console gives, negative it asks.
    pub offers: [i32; 6],
    /// The slots the console's leader asks `whom` to attack.
    pub attacks: Vec<Player>,
}

/// The screen: closed, the overview, or one leader's negotiation, with a
/// confirmation or a refusal open over it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diplomacy {
    /// Open at all.
    pub open: bool,
    /// The negotiation screen's leader; `None` is the overview.
    pub whom: Option<Player>,
    /// The declaration awaiting its yes or no.
    pub confirm: Option<Confirm>,
    /// The last refusal, shown until the next click.
    pub refused: Option<Refusal>,
}

/// `diplos[a][b]`, from the sim's two tables as [`Sim::diplos`] reads
/// them: 2 allied (and a leader's own slot), 0 at war, else 1.
fn diplos(sim: &Sim, a: Player, b: Player) -> i32 {
    let (x, y) = (a as usize, b as usize);
    if x == y || sim.leaders.allied[x][y] {
        2
    } else if sim.leaders.at_war[x][y] {
        0
    } else {
        1
    }
}

/// A leader in play: `leaders.list[x] & 1`, which every
/// `CommandManager::issue_*` asks of both parties before it mints.
fn live(sim: &Sim, x: Player) -> bool {
    sim.leaders
        .defeated
        .get(x as usize)
        .is_some_and(|&gone| !gone)
}

/// `LeaderData::is_neutral`: team style 7 and the leader on no team.
/// The seat's `flags & 1` the original also asks is not carried; a seated
/// leader is taken to have it.
fn neutral(sim: &Sim, x: Player) -> bool {
    sim.ai.lobby.team_style == NEUTRALS_STYLE
        && sim.leaders.team.get(x as usize) == Some(&NEUTRAL_TEAM)
}

impl Diplomacy {
    /// The overview, opened.
    pub fn open(&mut self) {
        *self = Diplomacy {
            open: true,
            ..Diplomacy::default()
        };
    }

    /// Closed, and whatever was open over it.
    pub fn close(&mut self) {
        *self = Diplomacy::default();
    }

    /// The overview's row button that opens the negotiation screen
    /// (`Options::set_mode(DIPLO_NEGOTIATE_OPTIONS, whom)`).
    pub fn negotiate(&mut self, whom: Player) {
        self.open = true;
        self.whom = Some(whom);
        self.confirm = None;
        self.refused = None;
    }

    /// The negotiation screen's back (`Options::exec(OPTION_DIPLO)`).
    pub fn back(&mut self) {
        self.whom = None;
        self.confirm = None;
        self.refused = None;
    }

    /// The other leaders in play, in slot order.
    pub fn others(sim: &Sim, me: Player) -> Vec<Player> {
        (0..sim.leaders.defeated.len())
            .map(|x| x as Player)
            .filter(|&x| x != me && live(sim, x))
            .collect()
    }

    /// One other leader's row, read off the two records now.
    pub fn row(sim: &Sim, me: Player, whom: Player) -> Option<Row> {
        let mine = sim
            .leaders
            .tribute
            .get(me as usize)?
            .dip
            .get(whom as usize)?;
        let theirs = sim
            .leaders
            .tribute
            .get(whom as usize)?
            .dip
            .get(me as usize)?;
        Some(Row {
            whom,
            relation: diplos(sim, me, whom),
            asked: mine.treaty,
            offered: theirs.treaty,
            committed: mine.agree == 1,
            they_committed: theirs.agree == 1,
            offers: mine.offers,
            attacks: (0..mine.attacks.len())
                .filter(|&s| mine.attacks[s] != 0)
                .map(|s| s as Player)
                .collect(),
        })
    }

    /// A click on leader `whom`'s row or negotiation screen, by the
    /// console's leader `me`, on `frame`. An [`Outcome::Order`] is the
    /// order to issue; the screen keeps a confirmation or a refusal open.
    pub fn click(
        &mut self,
        sim: &Sim,
        me: Player,
        whom: Player,
        frame: i32,
        click: Click,
    ) -> Outcome {
        self.refused = None;
        let out = mint(sim, me, whom, frame, click);
        match &out {
            Outcome::Confirm(c) => self.confirm = Some(*c),
            Outcome::Refused(r) => self.refused = Some(*r),
            _ => {}
        }
        out
    }

    /// The confirmation's yes or no. A yes is `Options::exec`'s
    /// `OPTION_DECLARE` arm, read against the records as they stand at the
    /// yes: allies, the alliance broken (`issue_declare(whom, 1)`); at
    /// peace, war (`issue_declare(whom, 0)`); anything else, nothing. Then
    /// `LeaderOut::issue_declare` asks `afford_dow` once more.
    pub fn answer(&mut self, sim: &Sim, me: Player, frame: i32, yes: bool) -> Option<Order> {
        let c = self.confirm.take()?;
        if !yes {
            return None;
        }
        let whom = c.whom;
        let level = if sim.is_ally(me, whom) {
            1
        } else if is_peace(sim, me, whom) {
            0
        } else {
            return None;
        };
        if !sim.afford_dow(me, whom, level) {
            self.refused = Some(Refusal::CannotAfford);
            return None;
        }
        order(
            sim,
            me,
            whom,
            frame,
            Command::Declare {
                who: i32::from(me),
                whom: i32::from(whom),
                treaty: level,
            },
        )
    }

    /// The screen's text, ours: a line per other leader on the overview,
    /// the table on the negotiation screen, and the confirmation or the
    /// refusal under it. `name` is a leader's nation as the scene names it.
    pub fn lines(&self, sim: &Sim, me: Player, name: &dyn Fn(Player) -> String) -> Vec<String> {
        if !self.open {
            return Vec::new();
        }
        let relation = |r: i32| match r {
            0 => "war",
            2 => "allied",
            _ => "peace",
        };
        let treaty = |t: i32| match t {
            1 => "peace",
            2 => "alliance",
            _ => "nothing",
        };
        let mut out = Vec::new();
        match self.whom {
            None => {
                out.push("Diplomacy".to_string());
                for whom in Self::others(sim, me) {
                    let Some(r) = Self::row(sim, me, whom) else {
                        continue;
                    };
                    let mut line = format!("{}: {}", name(whom), relation(r.relation));
                    if r.offered != -1 {
                        line.push_str(&format!(", asks {}", treaty(r.offered)));
                    }
                    out.push(line);
                }
            }
            Some(whom) => {
                if let Some(r) = Self::row(sim, me, whom) {
                    out.push(format!("{}: {}", name(whom), relation(r.relation)));
                    out.push(format!(
                        "You ask {}; they ask {}",
                        treaty(r.asked),
                        treaty(r.offered)
                    ));
                    for g in Resource::ALL {
                        let v = r.offers[g.index()];
                        if v > 0 {
                            out.push(format!("You give {v} {g:?}"));
                        } else if v < 0 {
                            out.push(format!("You ask {} {g:?}", -v));
                        }
                    }
                    for s in &r.attacks {
                        out.push(format!("You ask them to attack {}", name(*s)));
                    }
                    out.push(match (r.committed, r.they_committed) {
                        (true, true) => "Both agree".to_string(),
                        (true, false) => "You agree; awaiting their answer".to_string(),
                        (false, true) => "They agree; awaiting yours".to_string(),
                        (false, false) => "No one has agreed".to_string(),
                    });
                }
            }
        }
        if let Some(c) = self.confirm {
            out.push(match c.level {
                1 => format!("Break the alliance with {}? yes / no", name(c.whom)),
                _ => format!("Declare war on {}? yes / no", name(c.whom)),
            });
        }
        if let Some(r) = self.refused {
            out.push(
                match r {
                    Refusal::TooSoon => "Too soon after the alliance ended",
                    Refusal::TeamsLocked => "Teams are locked",
                    Refusal::CannotAfford => "Not enough resources to declare",
                    Refusal::NoWarYet => "War is not yet allowed",
                }
                .to_string(),
            );
        }
        out
    }
}

/// **What a line of the drawn screen does** (item 5333, `docs/CLIENT_INPUT.md`
/// §54; ours, the layout): the overview's and the negotiation screen's
/// buttons, each a line under [`Diplomacy::lines`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// The overview's row button: that leader's negotiation screen.
    Negotiate(Player),
    /// The negotiation screen's back to the overview.
    Back,
    /// The screen shut.
    Close,
    /// A [`Click`] on leader `whom`'s row or screen. A give's or a
    /// demand's modifiers are the press's, read at [`Diplomacy::act`].
    Do(Player, Click),
    /// The confirmation's yes.
    Yes,
    /// The confirmation's no.
    No,
}

/// A leader's name on the screen (ours): the slot, counted from one.
pub fn name(p: Player) -> String {
    format!("Player {}", i32::from(p) + 1)
}

/// The panel's top-left corner on a window of `size` (ours): a third of
/// the way across and an eighth down, clear of the console's top bar.
pub fn origin(size: (i32, i32)) -> (i32, i32) {
    (size.0 / 3, size.1 / 8)
}

impl Diplomacy {
    /// Which screen a chat line is typed under (item 5545, §117.6).
    pub fn chat_screen(&self) -> crate::input::ChatScreen {
        use crate::input::ChatScreen;
        match (self.open, self.whom) {
            (false, _) => ChatScreen::Shut,
            (true, None) => ChatScreen::Overview,
            (true, Some(whom)) => ChatScreen::Negotiation(whom),
        }
    }

    /// The screen's buttons, ours: the confirmation's yes and no while it
    /// is open; else the overview's negotiate and declaration per other
    /// leader, or the negotiation screen's checks, goods, attacks, answers
    /// and declaration; and the way back and out.
    pub fn buttons(
        &self,
        sim: &Sim,
        me: Player,
        name: &dyn Fn(Player) -> String,
    ) -> Vec<(String, Act)> {
        if !self.open {
            return Vec::new();
        }
        if self.confirm.is_some() {
            return vec![("[Yes]".into(), Act::Yes), ("[No]".into(), Act::No)];
        }
        let declare = |whom: Player| -> Option<String> {
            match Self::row(sim, me, whom)?.relation {
                0 => None,
                2 => Some(format!("[Break the alliance with {}]", name(whom))),
                _ => Some(format!("[Declare war on {}]", name(whom))),
            }
        };
        let mut out = Vec::new();
        match self.whom {
            None => {
                for whom in Self::others(sim, me) {
                    out.push((
                        format!("[Negotiate with {}]", name(whom)),
                        Act::Negotiate(whom),
                    ));
                    if let Some(label) = declare(whom) {
                        out.push((label, Act::Do(whom, Click::Declare)));
                    }
                    // Laid for every leader in play, met or not
                    // (`IFaceDiplo::update_visibility@008004f0` :99-:133);
                    // a word that is neither 0 nor 1 draws the third
                    // picture.
                    let status = match sim.chat_status(me, whom) {
                        0 => "on",
                        1 => "off",
                        _ => "blocked",
                    };
                    out.push((
                        format!("[Chat with {}: {status}]", name(whom)),
                        Act::Do(whom, Click::Status),
                    ));
                }
            }
            Some(whom) => {
                let row = Self::row(sim, me, whom);
                let none = Mods::default();
                out.push(("[Ask peace]".into(), Act::Do(whom, Click::Peace)));
                out.push(("[Ask an alliance]".into(), Act::Do(whom, Click::Alliance)));
                out.push(("[Withdraw the ask]".into(), Act::Do(whom, Click::Spot(0))));
                for g in Resource::ALL {
                    out.push((format!("[Give {g:?}]"), Act::Do(whom, Click::Give(g, none))));
                }
                for g in Resource::ALL {
                    out.push((
                        format!("[Demand {g:?}]"),
                        Act::Do(whom, Click::Demand(g, none)),
                    ));
                }
                for s in Self::others(sim, me).into_iter().filter(|&s| s != whom) {
                    let on = row.as_ref().is_some_and(|r| r.attacks.contains(&s));
                    out.push((
                        format!(
                            "[{} them to attack {}]",
                            if on { "Stop asking" } else { "Ask" },
                            name(s)
                        ),
                        Act::Do(whom, Click::Attack(s)),
                    ));
                }
                out.push(("[Accept]".into(), Act::Do(whom, Click::Accept)));
                out.push(("[Reject]".into(), Act::Do(whom, Click::Reject)));
                out.push((
                    "[Clear the tributes]".into(),
                    Act::Do(whom, Click::ClearTributes),
                ));
                if let Some(label) = declare(whom) {
                    out.push((label, Act::Do(whom, Click::Declare)));
                }
                out.push(("[Back]".into(), Act::Back));
            }
        }
        out.push(("[Close]".into(), Act::Close));
        out
    }

    /// The screen as drawn: [`Diplomacy::lines`], then [`Diplomacy::buttons`],
    /// each line with what a click on it does.
    pub fn drawn(
        &self,
        sim: &Sim,
        me: Player,
        name: &dyn Fn(Player) -> String,
    ) -> Vec<(String, Option<Act>)> {
        self.lines(sim, me, name)
            .into_iter()
            .map(|l| (l, None))
            .chain(
                self.buttons(sim, me, name)
                    .into_iter()
                    .map(|(l, a)| (l, Some(a))),
            )
            .collect()
    }

    /// A button pressed, by the console's leader `me` on `frame`, with the
    /// press's modifiers: the screen moved, or the order its click mints,
    /// to be issued through the runner.
    pub fn act(
        &mut self,
        sim: &Sim,
        me: Player,
        frame: i32,
        act: Act,
        mods: Mods,
    ) -> Option<Order> {
        match act {
            Act::Negotiate(whom) => {
                self.negotiate(whom);
                None
            }
            Act::Back => {
                self.back();
                None
            }
            Act::Close => {
                self.close();
                None
            }
            Act::Yes => self.answer(sim, me, frame, true),
            Act::No => self.answer(sim, me, frame, false),
            Act::Do(whom, click) => {
                let click = match click {
                    Click::Give(g, _) => Click::Give(g, mods),
                    Click::Demand(g, _) => Click::Demand(g, mods),
                    c => c,
                };
                match self.click(sim, me, whom, frame, click) {
                    Outcome::Order(o) => Some(o),
                    _ => None,
                }
            }
        }
    }
}

/// `LeaderData::is_peace`: another leader, neither side at war, and not
/// allied both ways.
fn is_peace(sim: &Sim, me: Player, whom: Player) -> bool {
    let (a, b) = (diplos(sim, me, whom), diplos(sim, whom, me));
    me != whom && a != 0 && b != 0 && !(a == 2 && b == 2)
}

/// The order, as the console's leader issues it, when both leaders are in
/// play (`CommandManager::issue_*`'s check; an `Error::report` and no
/// order otherwise).
fn order(sim: &Sim, me: Player, whom: Player, frame: i32, cmd: Command) -> Option<Order> {
    (live(sim, me) && live(sim, whom)).then(|| (frame, i32::from(me), vec![cmd]))
}

/// What one click mints: the handlers of §52.1.
fn mint(sim: &Sim, me: Player, whom: Player, frame: i32, click: Click) -> Outcome {
    let Some(mine) = sim
        .leaders
        .tribute
        .get(me as usize)
        .and_then(|t| t.dip.get(whom as usize))
    else {
        return Outcome::Nothing;
    };
    let (who, w) = (i32::from(me), i32::from(whom));
    let cmd = match click {
        Click::Declare => return declare_war(sim, me, whom),
        // `on_check_clicked`: the check's treaty when it is not the ask,
        // else −1.
        Click::Peace | Click::Alliance => {
            let t = if click == Click::Peace { 1 } else { 2 };
            Command::Treaty {
                who,
                whom: w,
                treaty: if mine.treaty != t { t } else { -1 },
            }
        }
        // `on_spot_left_click`: the spot's treaty unless it is the ask
        // already, when the click mints nothing.
        Click::Spot(spot) => {
            let t = match spot {
                0 => -1,
                1 | 2 => spot,
                _ => return Outcome::Nothing,
            };
            if mine.treaty == t {
                return Outcome::Nothing;
            }
            Command::Treaty {
                who,
                whom: w,
                treaty: t,
            }
        }
        // The attack check: `onoff` is the request's new state.
        Click::Attack(whose) => Command::ProposeAttack {
            who,
            whom: w,
            whose: i32::from(whose),
            onoff: i32::from(mine.attacks.get(whose as usize).is_some_and(|&a| a == 0)),
        },
        // `on_button_clicked`'s give: 100, 500 with shift, the whole
        // stock with alt; then `LeaderOut::issue_tribute` clamps it to
        // the stock less what is already offered, and to 0 when that is
        // negative.
        Click::Give(good, mods) => {
            let g = good.index();
            let stock = sim
                .economy
                .ledgers
                .get(me as usize)
                .map_or(0, |l| l.bucket[g]);
            let asked = if mods.alt {
                stock
            } else if mods.shift {
                TRIBUTE_SHIFT
            } else {
                TRIBUTE_CLICK
            };
            let left = stock - mine.offers[g];
            let amount = if left < 0 || asked < 0 {
                0
            } else {
                asked.min(left)
            };
            Command::Tribute {
                who,
                whom: w,
                good: g as i32,
                amount,
            }
        }
        // The demand: 100, 500 with shift, 1000 with alt, unclamped.
        Click::Demand(good, mods) => Command::DemandTribute {
            who,
            whom: w,
            good: good.index() as i32,
            amount: if mods.alt {
                DEMAND_ALT
            } else if mods.shift {
                TRIBUTE_SHIFT
            } else {
                TRIBUTE_CLICK
            },
        },
        // `LeaderOut::issue_accept`: a deal already committed is withdrawn
        // (a reject); otherwise the accept.
        Click::Accept if mine.agree == 1 => Command::Reject { who, whom: w },
        Click::Accept => Command::Accept { who, whom: w },
        // `on_button_clicked`'s reject: `reject_concept` 1 or 2, which
        // `update_visibility` sets when the other has committed, is the
        // reject; anything else clears the table.
        Click::Reject => {
            let theirs = sim
                .leaders
                .tribute
                .get(whom as usize)
                .and_then(|t| t.dip.get(me as usize));
            if theirs.is_some_and(|d| d.agree == 1) {
                Command::Reject { who, whom: w }
            } else {
                Command::ClearAll { who, whom: w }
            }
        }
        Click::ClearTributes => Command::ClearTributes { who, whom: w },
        // `IFaceDiplo::on_button_clicked@00800160` :33-:46: the word one
        // up, 3 alone to 0; `issue_chat_set@00941490` sends the eight
        // words cut to bytes, that one in its place (run, §138.1).
        Click::Status => {
            let mut status: [u8; 8] =
                std::array::from_fn(|k| sim.chat_status(me, k as Player) as u8);
            let Some(word) = status.get_mut(whom as usize) else {
                return Outcome::Nothing;
            };
            *word = match sim.chat_status(me, whom).wrapping_add(1) {
                3 => 0,
                up => up as u8,
            };
            Command::ChatSet { status }
        }
    };
    order(sim, me, whom, frame, cmd).map_or(Outcome::Nothing, Outcome::Order)
}

/// **`Options::do_declare_war(whom)`**, which mints nothing itself: its
/// refusals in the original's order, then the confirmation. The
/// scenario's `war_blocked` test it opens with is not carried (no
/// scenario is).
fn declare_war(sim: &Sim, me: Player, whom: Player) -> Outcome {
    let (m, x) = (me as usize, whom as usize);
    let allied = me == whom || (diplos(sim, me, whom) == 2 && diplos(sim, whom, me) == 2);
    let level = if allied {
        1
    } else {
        // `max(broke_alliance)` of the two records; refused while
        // `frame − stamp < ally_to_war_delay`.
        let (Some(a), Some(b)) = (sim.leaders.declare.get(m), sim.leaders.declare.get(x)) else {
            return Outcome::Nothing;
        };
        let stamp = a.broke_alliance[x].max(b.broke_alliance[m]);
        if stamp != 0 && sim.frame - stamp < ALLY_TO_WAR_DELAY {
            return Outcome::Refused(Refusal::TooSoon);
        }
        0
    };
    let style = sim.ai.lobby.team_style;
    if !FREE_TEAM_STYLES.contains(&style) && !neutral(sim, me) && !neutral(sim, whom) {
        return Outcome::Refused(Refusal::TeamsLocked);
    }
    if !sim.afford_dow(me, whom, level) {
        return Outcome::Refused(Refusal::CannotAfford);
    }
    if level == 0 && !sim.war_allowed() {
        return Outcome::Refused(Refusal::NoWarYet);
    }
    if allied {
        return Outcome::Confirm(Confirm { whom, level: 1 });
    }
    let (a, b) = (diplos(sim, me, whom), diplos(sim, whom, me));
    if a == 0 || b == 0 || (a == 2 && b == 2) {
        return Outcome::Nothing;
    }
    Outcome::Confirm(Confirm { whom, level: 0 })
}

#[cfg(test)]
mod tests;
