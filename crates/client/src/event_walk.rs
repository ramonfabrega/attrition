//! **The message window's events, walked** (item 5369,
//! `docs/CLIENT_INPUT.md` §71, `docs/PLAY.md` P21): `OPTION_NEXT_MESSAGE`
//! (entry 108, Space) and `_PREV_MESSAGE` (109, shift Space), whose arms
//! in `Console::exec_keymap@007c2ce0` call `MessageWin::next_event@007e9190`
//! with 1 and 0.
//!
//! `MessageWin::add_event@007e9b70` puts each event at the head of a
//! circular list (`LinkListBase::add@00498050` links the node before the
//! old head and makes it the head), so index 0 is the newest; past 200 it
//! drops the oldest; and it sets `cur_event` to the list's length, one
//! past the oldest. `add_message@007e9fb0` adds an event for every message
//! with a place (`x ≥ 0`). An event's `loc_used` is `x != −1`.
//!
//! `next_event`, with `n` events: none, nothing. With `cur_event` −1, the
//! oldest, and `cur_event` `n − 1`. Else it takes the node at `cur_event`
//! (the oldest when `cur_event` is past it) and steps, 1 to the next older
//! with `cur_event + 1` wrapping to 0 at `n`, 0 to the next newer with
//! `cur_event − 1` wrapping to `n − 1` below 0, until an event with a place
//! or the node it began on. The two counts part once: from `cur_event = n`
//! the step to a newer node lands on index `n − 2` while `cur_event`
//! reads `n − 1`. The camera pans to the node's place when it has one
//! (unless `scroll_lock_flags & 1`).

use sim::observe::alerts::Alert;

/// `add_event`'s cap: past it the oldest is dropped.
pub const MAX_EVENTS: usize = 200;

/// One event: its place and `loc_used`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub x: i32,
    pub y: i32,
    pub loc_used: bool,
}

/// The console's events, newest first, as `add_event` keeps them: every
/// alert the sim told `console`, the 200 newest.
pub fn events(alerts: &[Alert], console: sim::Player) -> Vec<Event> {
    alerts
        .iter()
        .rev()
        .filter(|a| a.tells(console))
        .take(MAX_EVENTS)
        .map(|a| Event {
            x: a.x,
            y: a.y,
            loc_used: a.x != -1,
        })
        .collect()
}

/// `MessageWin::cur_event`, and how many events the walk has seen added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Walk {
    pub cur: i32,
    pub seen: usize,
}

impl Walk {
    /// `add_event`'s write: when the console has been told of more events
    /// than last seen, `cur_event` is the list's length.
    pub fn sync(&mut self, told: usize) {
        if told > self.seen {
            self.cur = told.min(MAX_EVENTS) as i32;
            self.seen = told;
        }
    }

    /// One press, `next_event(forward)`: the place the camera pans to.
    pub fn step(&mut self, events: &[Event], forward: bool) -> Option<(i32, i32)> {
        let n = events.len() as i32;
        if n == 0 {
            return None;
        }
        let mut node;
        if self.cur == -1 {
            node = n - 1;
            self.cur = n - 1;
        } else {
            node = self.cur.clamp(0, n - 1);
            let start = node;
            loop {
                if forward {
                    node = (node + 1) % n;
                    self.cur += 1;
                    if n <= self.cur {
                        self.cur = 0;
                    }
                } else {
                    node = (node + n - 1) % n;
                    self.cur = if self.cur == 0 { n } else { self.cur } - 1;
                }
                if node == start || events[node as usize].loc_used {
                    break;
                }
            }
        }
        let e = events[node as usize];
        e.loc_used.then_some((e.x, e.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(xs: &[i32]) -> Vec<Event> {
        xs.iter()
            .map(|&x| Event {
                x,
                y: x * 10,
                loc_used: x != -1,
            })
            .collect()
    }

    /// The walk, as `next_event` reads: after an add, Space is the newest
    /// and then each older, round to the newest; shift Space from an add
    /// lands on the second oldest while `cur_event` reads the oldest, so the
    /// next lands there again; an
    /// event with no place is stepped over; −1 is the oldest.
    #[test]
    fn next_event_walks_newest_first() {
        let ev = at(&[3, 2, 1]);
        let mut w = Walk::default();
        w.sync(3);
        assert_eq!(w.cur, 3);
        let fwd: Vec<_> = (0..4).map(|_| w.step(&ev, true)).collect();
        assert_eq!(
            fwd,
            [Some((3, 30)), Some((2, 20)), Some((1, 10)), Some((3, 30))]
        );
        let mut w = Walk { cur: 3, seen: 3 };
        assert_eq!(w.step(&ev, false), Some((2, 20)));
        assert_eq!(w.cur, 2);
        // The parting: the node is re-read from `cur_event`, index 2,
        // and the step lands on index 1 again.
        assert_eq!(w.step(&ev, false), Some((2, 20)));
        assert_eq!(w.cur, 1);
        assert_eq!(w.step(&ev, false), Some((3, 30)));
        assert_eq!(w.cur, 0);
        assert_eq!(w.step(&ev, false), Some((1, 10)));
        let holed = at(&[3, -1, 1]);
        let mut w = Walk { cur: 0, seen: 3 };
        assert_eq!(w.step(&holed, true), Some((1, 10)));
        assert_eq!(w.cur, 2);
        let mut w = Walk { cur: -1, seen: 3 };
        assert_eq!(w.step(&ev, true), Some((1, 10)));
        assert_eq!(w.cur, 2);
        assert_eq!(Walk::default().step(&[], true), None);
        let mut w = Walk::default();
        w.sync(250);
        assert_eq!(w.cur, 200);
        w.sync(250);
        w.cur = 5;
        w.sync(250);
        assert_eq!(w.cur, 5);
    }
}
