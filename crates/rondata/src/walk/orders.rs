//! **The orders' rider**: what a term's packages find in ours on the frame they
//! land. It judges none of them: a reader does, by its battery's terms. Each line
//! names its package by the place it has in the file.

use super::{At, Rider};
use crate::commands::Command;
use sim::cities::build::Ident;

#[derive(Default)]
pub(super) struct Orders {
    lines: Vec<String>,
}

/// Whom a patrol's group holds: soldiers, planes, both, or no live unit.
fn who(s: &sim::Sim, objects: &[i16]) -> &'static str {
    let live = |o: &i16| {
        s.units
            .iter()
            .position(|u| u.owner == 0 && u.alive() && u.index == *o)
    };
    let planes: Vec<bool> = objects
        .iter()
        .filter_map(live)
        .map(|k| s.is_plane(k))
        .collect();
    match (planes.contains(&false), planes.contains(&true)) {
        (true, false) => "foot",
        (false, true) => "air",
        (true, true) => "both",
        (false, false) => "nobody",
    }
}

/// What a Disband's building is, or why it is none the original takes.
fn razed(s: &sim::Sim, objects: &[i16]) -> String {
    let [o] = objects[..] else {
        return format!("not one building: {objects:?}");
    };
    let Some(b) = s.building_by_o(0, o) else {
        return format!("no building {o}");
    };
    let at = &s.buildings[b];
    let (Some(ty), Some(city)) = (at.ty, at.city) else {
        return format!("{o} has no type or no city");
    };
    if !at.active {
        return format!("{o} is a site");
    }
    if s.disband_refused(&[b]) {
        return format!("{o} is refused");
    }
    let c = &s.cities.cities[city];
    let own = c.owner == 0 && c.race == Some(0) && !c.capital;
    let ident: Ident = s.tables.build_types[ty].ident;
    let whose = match (own, s.building_unassimilated(b)) {
        (_, true) => "a city not yet assimilated",
        (true, false) => "a second city of its own",
        (false, false) => "another city",
    };
    format!("{ident:?} in {whose}")
}

impl Rider for Orders {
    fn name(&self) -> &'static str {
        "orders"
    }

    fn state(&mut self, at: &At) -> bool {
        if at.over || at.frame > at.closing {
            return false;
        }
        let (s, f) = (&at.built.sim, at.frame);
        for (p, (_, _, cmds)) in at.sent.iter().enumerate() {
            let p = at.first + p;
            let line = match cmds.as_slice() {
                [
                    Command::Group { objects, .. },
                    Command::Patrol { queued: 1, .. },
                ] => format!("patrol | {f} | {p} | {}", who(s, objects)),
                [
                    Command::Group { objects, .. },
                    Command::Attack {
                        ox,
                        whom,
                        ignore: 1,
                        queued,
                    },
                ] => {
                    let enemy = u8::try_from(*whom).is_ok_and(|w| s.is_enemy(0, w));
                    let stands = |w| s.building_by_o(w, *ox as i16).is_some();
                    let at = match (enemy, u8::try_from(*whom).is_ok_and(stands)) {
                        (true, true) => "an enemy's building",
                        (true, false) => "no building",
                        _ => "no enemy",
                    };
                    format!("spared | {f} | {p} | {queued} | {} | {at}", objects.len())
                }
                [Command::Chat { text, bits, .. }] if text.starts_with("CHEAT") => {
                    format!("typed | {f} | {p} | {bits} | {text}")
                }
                [Command::Group { objects, .. }, Command::Disband { all: 0 }] => {
                    format!("disband | {f} | {p} | {}", razed(s, objects))
                }
                [Command::CheatAiToggle] => format!("toggle | {f} | {p}"),
                _ => continue,
            };
            self.lines.push(line);
        }
        true
    }

    fn lines(&self) -> Vec<String> {
        self.lines.clone()
    }
}
