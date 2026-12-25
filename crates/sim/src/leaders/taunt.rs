//! **The taunts** — item 4159's step VII-b2 (`docs/LEADERS.md` §9): an
//! allied human's taunt-order chat line reaches a computer through an
//! eight-slot ring (`Leader::receive_taunt@006b8bf0`), fires on its due
//! frame from the drain at the tail of `Leaders::process_all@006ed2a0`'s
//! slot step, and `Leader::process_taunt@006b8cc0` stamps it and acts:
//! for a resource request, a third of the computer's stock as a gift
//! ([`Sim::action_respond`]'s commit and exchange, `docs/LEADERS.md` §8.2).
//!
//! The leaves: `last_taunt` (`+0x354`) and `taunt_frame` (`+0x374`), by
//! sender; the ring `incoming_taunt` (`+0x394`), `incoming_taunt_who`
//! (`+0x3b4`), `incoming_taunt_frame` (`+0x3d4`) and its cursor `incoming`
//! (`+0x3f4`).

use crate::economy::Resource;
use crate::orders::MoveKind;
use crate::{Player, Pos, Sim};

/// `TAUNT_HELP` (`TauntRequest` 16, `rise.pdb`): due on its receiving frame.
pub const TAUNT_HELP: i32 = 16;

/// The delay of every other request: `frame + 0x3c`.
const TAUNT_DELAY: i64 = 60;

/// `process_taunt`'s refusal window after the last gift: `0x1194`.
const GIFT_WINDOW: i64 = 4500;

/// `process_taunt`'s gift floor: a stock over `0x95`.
const GIFT_FLOOR: i32 = 149;

/// The resource requests `TAUNT_FOOD` .. `TAUNT_OIL` (1..5, `rise.pdb`'s
/// `TauntRequest`) and the good each asks for.
const GOODS: [Resource; 5] = [
    Resource::Food,
    Resource::Timber,
    Resource::Wealth,
    Resource::Metal,
    Resource::Oil,
];

/// The ring's length and the stamps' width: one per leader slot.
const RING: usize = 8;

/// The leaves [`Sim::leader_taunt_leaf`] answers and the leaders line emits:
/// `last_taunt` and `taunt_frame`, which move on run1575's block 967, and
/// the ring (`incoming_taunt`, `incoming_taunt_frame`, `incoming`), written
/// on 906 and 966 and witnessed on run1575's packet at 1090, which our walk
/// holds unstaged since step VII-c computes the accept of 1027.
/// `incoming_taunt_who`, the ring's senders, joins them at item 4313: every
/// sender before was who 0, the reset value, and run1645 seats the human at
/// who 1, whose `NEED_FOOD` the French ring holds as 1 on its packet at 1000
/// (`docs/LEADERS.md` §9.3).
pub const TAUNT_LEAVES: [&str; 6] = [
    "last_taunt",
    "taunt_frame",
    "incoming_taunt",
    "incoming_taunt_who",
    "incoming_taunt_frame",
    "incoming",
];

/// One leader's taunt leaves (`docs/LEADERS.md` §9.1). All zero at game
/// start; nothing in a match resets them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taunts {
    /// `last_taunt` (`+0x354`), by sender: the request last processed.
    pub last_taunt: [i32; RING],
    /// `taunt_frame` (`+0x374`), by sender: the frame it was processed.
    pub taunt_frame: [i64; RING],
    /// `incoming_taunt` (`+0x394`): the ring's requests.
    pub incoming_taunt: [i32; RING],
    /// `incoming_taunt_who` (`+0x3b4`): the ring's senders, a leader `who`.
    pub incoming_taunt_who: [i32; RING],
    /// `incoming_taunt_frame` (`+0x3d4`): the ring's due frames.
    pub incoming_taunt_frame: [i64; RING],
    /// `incoming` (`+0x3f4`): the ring's write cursor, 0..7.
    pub incoming: i32,
    /// `chat_status` (`+0x54`) as the last `chat_set` wrote it, by the
    /// other leader; `None` until one does, and the words are
    /// `Game::init_teams`' own ([`Sim::chat_status`]).
    pub chat_status: Option<[i32; RING]>,
}

/// `chat_status` 0: the sender's lines go to this leader.
const CHAT_ON: i32 = 0;
/// `chat_status` 2: this leader's lines are not received.
const CHAT_BLOCKED: i32 = 2;
/// The frames a help request stands for a ping (`Leader::action_ping`'s
/// `+ 0xe1`).
const HELP_WINDOW: i64 = 225;
/// `Army::human_frame` as a ping sets it (`0xa8c`).
const PING_HOLD: i32 = 2_700;

impl Sim {
    /// One of [`TAUNT_LEAVES`] as the leaders line prints it: the arrays
    /// eight words, `incoming` one.
    pub fn leader_taunt_leaf(&self, who: Player, name: &str) -> Option<Vec<i64>> {
        let t = self.leaders.taunts.get(who as usize)?;
        let wide = |a: &[i32; RING]| a.iter().map(|&x| i64::from(x)).collect();
        match name {
            "last_taunt" => Some(wide(&t.last_taunt)),
            "taunt_frame" => Some(t.taunt_frame.to_vec()),
            "incoming_taunt" => Some(wide(&t.incoming_taunt)),
            "incoming_taunt_who" => Some(wide(&t.incoming_taunt_who)),
            "incoming_taunt_frame" => Some(t.incoming_taunt_frame.to_vec()),
            "incoming" => Some(vec![i64::from(t.incoming)]),
            _ => None,
        }
    }

    /// **`CommandPackage::process_chat_set@009458e0`**: the package's
    /// leader takes the command's eight bytes as its `chat_status`, whole
    /// (item 5530).
    pub fn process_chat_set(&mut self, who: Player, status: [u8; RING]) {
        if let Some(t) = self.leaders.taunts.get_mut(who as usize) {
            t.chat_status = Some(status.map(i32::from));
        }
    }

    /// The gate a plain line and a ping of `s` share toward `k`: `s` sends
    /// to `k` and `k` does not block `s`, or the game is decided
    /// (`semaphore[0] & 0x40`).
    fn chat_open(&self, s: Player, k: Player) -> bool {
        self.leaders.victory_checked
            || (self.chat_status(s, k) == CHAT_ON && self.chat_status(k, s) != CHAT_BLOCKED)
    }

    /// **`CommandPackage::process_chat@009454f0`'s taunt** (item 5530,
    /// `docs/LEADERS.md` §9.2): `s`'s request `taunt` delivered to every
    /// seat its line reaches. `bits` −1 is the plain line, under
    /// [`Self::chat_open`]; a masked one asks its bit, and the receiver's
    /// block alone. The line's text and its cheats are the window's.
    pub fn process_chat(&mut self, s: Player, bits: i32, taunt: i32) {
        for k in 0..self.leader_seats().min(RING) as Player {
            let reached = if bits == -1 {
                self.chat_open(s, k)
            } else {
                self.leaders.victory_checked
                    || (bits & (1 << k) != 0 && self.chat_status(k, s) != CHAT_BLOCKED)
            };
            if reached {
                self.receive_taunt(k, taunt, s);
            }
        }
    }

    /// **`CommandPackage::process_ping@009453f0`** and the one arm of
    /// `Leader::action_ping@006d18a0` the simulation keeps (item 5530): a
    /// human `s` pinging for itself. Each other seated computer allied with
    /// `s`, whose last request from `s` is a `HELP` not over
    /// [`HELP_WINDOW`] frames old, sends its useful army to the spot and
    /// holds it there [`PING_HOLD`] frames. The mark on the map and the
    /// answer's line are the window's (`internal_random`).
    pub fn process_ping(&mut self, s: Player, at: Pos) {
        let (y, seats) = (s as usize, self.leader_seats().min(RING));
        if y >= seats || !self.chat_open(s, s) || !self.cities.nation[y].human {
            return;
        }
        let at = self.restrict(at);
        for x in 0..seats {
            let k = x as Player;
            let t = &self.leaders.taunts[x];
            let asked =
                t.last_taunt[y] == TAUNT_HELP && self.frame <= t.taunt_frame[y] + HELP_WINDOW;
            if x == y || self.cities.nation[x].human || !self.is_ally(s, k) || !asked {
                continue;
            }
            if let Some(a) = self.find_useful_army(k, at) {
                self.send_here(k, a, at, MoveKind::MoveTo);
                self.ai.armies[x].list[a].human_frame = PING_HOLD;
            }
        }
    }

    /// Whether `who` is a slot in play and live (`leader_flags & 2`).
    fn taunt_live(&self, who: usize) -> bool {
        who < self.leaders.taunts.len().min(RING) && !self.leaders.defeated[who]
    }

    /// **`Leader::receive_taunt@006b8bf0(r, req, s)`**: `s`'s request
    /// `req` queued on `r`'s ring. Refused unless `req > 0` (signed), `s`
    /// is live, `r` is a live computer, and `r` is `s`'s mutual ally and
    /// not `s`. A `HELP` is due this frame, every other request 60 frames
    /// on; the cursor steps on every accepted request and nothing tests
    /// occupancy.
    pub fn receive_taunt(&mut self, r: Player, req: i32, s: Player) {
        let (x, y) = (r as usize, s as usize);
        if req <= 0 || !self.taunt_live(y) || !self.taunt_live(x) {
            return;
        }
        if self.cities.nation[x].human || !self.is_ally(r, s) || x == y {
            return;
        }
        let due = if req == TAUNT_HELP {
            self.frame
        } else {
            self.frame + TAUNT_DELAY
        };
        let t = &mut self.leaders.taunts[x];
        let i = (t.incoming & 7) as usize;
        t.incoming_taunt[i] = req;
        t.incoming_taunt_who[i] = i32::from(s);
        t.incoming_taunt_frame[i] = due;
        t.incoming = (t.incoming + 1) & 7;
    }

    /// **The drain**, `Leaders::process_all@006ed2a0`'s last act of a live
    /// slot's step, off frame 0: every ring slot due this frame, in slot
    /// order, to [`Sim::process_taunt`]. Nothing is cleared.
    pub(crate) fn drain_taunts(&mut self, r: Player) {
        let x = r as usize;
        if self.frame == 0 || !self.taunt_live(x) {
            return;
        }
        for k in 0..RING {
            let t = &self.leaders.taunts[x];
            if t.incoming_taunt_frame[k] == self.frame {
                let (req, s) = (t.incoming_taunt[k], t.incoming_taunt_who[k]);
                self.process_taunt(r, req, s as Player);
            }
        }
    }

    /// **`Leader::process_taunt@006b8cc0(r, req, s)`**: on a live computer
    /// `r` still allied both ways with `s` (re-tested now), `last_taunt[s]
    /// = req` and `taunt_frame[s]` this frame, before the request's range
    /// test. Then the goods arm, for `TAUNT_FOOD` .. `TAUNT_OIL`: both
    /// leaders must have the good; under unlocked teams (or `r` neutral) a
    /// gift inside 4500 frames of `gift_stamp[s]` is refused; a stock over
    /// 149 is given a third of — `gift_stamp[s]` stamped first under the
    /// same lock test, then [`Sim::action_clear_all`],
    /// [`Sim::action_offer`] and [`Sim::action_respond`]`(r, s, 1)`: a pure
    /// gift, executed at once. The refusals' chat lines are the
    /// interface's.
    ///
    /// SEAM: `TAUNT_NEED` and the production requests (6..15, the AI's
    /// weights and `TAUNT_DEFEND`'s draw) are not carried; their head
    /// stores are.
    pub fn process_taunt(&mut self, r: Player, req: i32, s: Player) {
        let (x, y) = (r as usize, s as usize);
        if !self.taunt_live(x) || self.cities.nation[x].human || y >= RING || x == y {
            return;
        }
        if self.diplos(x, y) != 2 || self.diplos(y, x) != 2 {
            return;
        }
        let frame = self.frame;
        self.leaders.taunts[x].last_taunt[y] = req;
        self.leaders.taunts[x].taunt_frame[y] = frame;
        let Some(&good) = usize::try_from(req - 1).ok().and_then(|i| GOODS.get(i)) else {
            return;
        };
        let g = good.index();
        if !self.economy.holdings[x].available[g] || !self.economy.holdings[y].available[g] {
            return;
        }
        // `teams_locked() == 0`, or `r` on team 8 under team style 7 (`:81`,
        // `:89`, item 5641).
        let unlocked = matches!(self.ai.lobby.team_style, 0 | 8 | 11) || self.is_neutral(x);
        let last = self.leaders.tribute[x].gift_stamp[y];
        if unlocked && last != 0 && frame - last < GIFT_WINDOW {
            return;
        }
        let stock = self.economy.ledgers[x].bucket[g];
        if stock <= GIFT_FLOOR {
            return;
        }
        if unlocked {
            self.leaders.tribute[x].gift_stamp[y] = frame;
        }
        self.action_clear_all(r, s);
        self.action_offer(r, s, good, stock / 3);
        self.action_respond(r, s, 1);
    }
}

#[cfg(test)]
mod tests;
