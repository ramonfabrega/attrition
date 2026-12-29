//! **The end's rider**: the first state ours is over on, who won, and who fell
//! how and to whom (`diff::game_end`'s walk).

use super::{At, Rider};

/// How far past the recording's close ours is stepped looking for its own.
const SLACK: i32 = 64;

#[derive(Default)]
pub(super) struct End {
    lines: Vec<String>,
}

impl Rider for End {
    fn name(&self) -> &'static str {
        "end"
    }

    fn state(&mut self, at: &At) -> bool {
        if !at.over && at.frame <= at.closing + SLACK {
            return true;
        }
        let (s, l) = (&at.built.sim, &at.built.sim.leaders);
        let over = at.over.then(|| at.frame.to_string());
        self.lines
            .push(format!("over | {}", over.as_deref().unwrap_or("never")));
        // What `Built`'s own drop asks of a test's walk (`docs/COMBAT.md` §46.3).
        self.lines
            .push(format!("ground | {}", s.trace.ground_inexact));
        for (j, e) in l.endgame.iter().enumerate().take(8) {
            if e.won {
                self.lines.push(format!("won | {j} | {}", e.victory_type));
            }
        }
        for (j, e) in l.endgame.iter().enumerate().take(8) {
            if l.defeated.get(j).copied().unwrap_or(false) {
                let armed = s.ai.armies[j].list.iter().any(|a| a.valid);
                let armed = if armed { "an army" } else { "no army" };
                self.lines.push(format!(
                    "fell | {j} | {} | {} | {armed}",
                    e.defeat_type, e.defeated_by
                ));
            }
        }
        false
    }

    fn lines(&self) -> Vec<String> {
        self.lines.clone()
    }
}
