//! A recording's composed map, draw for draw, against a draw-site trace of
//! the original playing that recording (item 5387).
//!
//! ```text
//! mask_draws INSTALL GAME.rcx rontrace.log
//! ```
//!
//! The lobby is the recording's header; the chain is
//! `rondata::mapgen::lakes::composed_map`, whose log is every draw from
//! `map.cpp` 7805 on; the trace's side is `rondata::mapgen::setup_draws`,
//! the draws before its first `FRAME`. Ours is aligned on the trace by its
//! first draw, site and word, and walked while site and word agree. One line: the lobby,
//! both lengths, and the first parting with each side's site and word.
//! Where the map is whole, the rest of the setup walk follows
//! (`rondata::diff::from_lobby`): its notes, and each word it lands on at a
//! setup checkpoint or after a `build_empire` step, looked for in the
//! trace's stream past the map; the first word the trace never holds is
//! where the walk parted. **A word found is not a step agreed**: the
//! stream passes every word a walk that is ahead or behind will land on,
//! so a found word says only that the draw count is one the trace
//! reaches. `MASK_DRAWS_WORDS=1` prints each word's draw, to set beside
//! the trace's own boundaries (a seat's `Build::find_gather_tiles` run
//! opens its `build_empire`); item 5387's two quiet partings were placed
//! that way. The walk's last word stands before no setup draw and is
//! never found, on a whole game too, so the words are printed and never
//! judged: exit 0 when the map is the trace's stream, 1 when it parts or
//! the chain refuses, 2 on an error.
use rondata::mapgen::lakes::{LakesLobby, Style, composed_map};
use std::path::Path;

fn run() -> Result<bool, String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [install, recording, trace] = args.as_slice() else {
        return Err("usage: mask_draws INSTALL GAME.rcx rontrace.log".into());
    };
    let root = Path::new(install);
    let loaded = rondata::load::load(&rondata::Install::new(root)).map_err(|e| e.to_string())?;
    let rec = rondata::recgame::read(&Path::new(recording).to_string_lossy())
        .map_err(|e| e.to_string())?;
    let (info, players) = rondata::diff::sample::header_lobby(&rec);
    let int = |key: &str| -> Option<i64> {
        info.iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| v.trim().parse().ok())
    };
    let row = |p: &Vec<(String, String)>, key: &str| -> Option<i64> {
        p.iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| v.trim().parse().ok())
    };
    let (style, size) = (
        int("MAP_STYLE").unwrap_or(-1),
        int("MAP_SIZE").unwrap_or(-1),
    );
    let which = Style::of(style).ok_or(format!("style {style} has no composed chain"))?;
    let n = rondata::diff::world_extent(root, size as i32, style as i32).ok_or("no extent")?;
    let mut rng = sim::combat::Rng::new(int("(int)seed").unwrap_or(0) as u32);
    let game_seed = rng.get(0, 0xffff) % 0xffff + 1;
    let mut teams = [None; 8];
    for p in &players {
        if let Some(w) = row(p, "who").filter(|w| (0..8).contains(w)) {
            teams[w as usize] = Some(row(p, "team").unwrap_or(8) as i32);
        }
    }
    let lobby = LakesLobby {
        at_716: rng.seed,
        xs: n,
        ys: n,
        nations: players.len() as i32,
        map_size: size,
        seed: game_seed,
        teams,
        team_style: int("TEAM_STYLE").unwrap_or(0),
        // Not a random style: the style's own file (item 5386's field).
        info_style: None,
    };
    let range = loaded
        .unit_of_type_index(349)
        .map(|i| loaded.unit_types[i].combat.max_range)
        .ok_or("no unit type 349")?;
    let head = format!(
        "style {style} size {size} nations {} extent {n}",
        players.len()
    );
    let mut lines = Vec::new();
    let map = match composed_map(root, which, &lobby, range, |c| lines.push((c.file, c.line))) {
        Ok(m) => m,
        Err(e) => {
            println!("{head}: the chain refused, {e:?}, after {:?}", lines.last());
            return Ok(false);
        }
    };
    let ours = &map.draws.log;
    let theirs = rondata::mapgen::setup_draws(Path::new(trace))
        .map_err(|e| e.to_string())?
        .ok_or("not a trace")?;
    let Some(first) = ours.first() else {
        return Err("the chain drew nothing".into());
    };
    // Site and word: a resources row with a spread draws on the lobby's
    // seed before `build_game` seeds the stream with it again, so the
    // map's first word stands twice in such a trace.
    let Some(at) = theirs.iter().position(|d| d == first) else {
        println!(
            "{head}: ours opens on {:#x} word {:#x}, which the trace's {} setup draws never hold",
            first.0,
            first.1,
            theirs.len()
        );
        return Ok(false);
    };
    let seg = &theirs[at..];
    let parting = (0..ours.len().min(seg.len())).find(|&i| ours[i] != seg[i]);
    match parting {
        None if ours.len() <= seg.len() => {
            println!(
                "{head}: whole, ours {} draws of the trace's {} from its draw {at}",
                ours.len(),
                seg.len()
            );
            // Past the map: the walk's own words, each looked for in the
            // trace's stream after the one before it.
            let lobby = rondata::lobby::Lobby { info, players };
            let (info, players) = lobby.borrowed();
            let walk = rondata::diff::from_lobby(&loaded, &info, &players, sim::Tuning::RON);
            for n in walk
                .notes
                .iter()
                .filter(|n| !n.starts_with("anim:") && !n.starts_with("crafts:"))
            {
                println!("  note: {n}");
            }
            // Each word on its own, from the map's end: the empire steps
            // and the checkpoints interleave, so no order is asked.
            let named = walk
                .empire_words
                .iter()
                .map(|&(seat, step, w)| (format!("seat {seat} {step}"), w))
                .chain(walk.words.iter().map(|&(f, l, w)| (format!("{f} {l}"), w)));
            let rest = &seg[ours.len().min(seg.len())..];
            for (step, carried) in walk.steps.iter().filter(|s| !s.1) {
                println!("  step not carried: {step} ({carried})");
            }
            let verbose = std::env::var_os("MASK_DRAWS_WORDS").is_some();
            let (mut found, mut missing) = (0, Vec::new());
            // The trace's draw each found word stands before, and the
            // last of them: where the original went on from our walk.
            let mut last = None;
            for (name, w) in named {
                match rest.iter().position(|d| d.1 == w) {
                    Some(k) => {
                        found += 1;
                        if verbose {
                            println!("    {name}: {w:#x} before the trace's draw {k}");
                        }
                        if last.as_ref().is_none_or(|(at, _)| k >= *at) {
                            last = Some((k, name));
                        }
                    }
                    None => missing.push(format!("{name} ({w:#x})")),
                }
            }
            if let Some((k, name)) = &last {
                println!(
                    "  the last word found: {name}, before the trace's draw {k} past the map; \
                     the sites from there: {:x?}",
                    rest[*k..rest.len().min(k + 24)]
                        .iter()
                        .map(|d| d.0)
                        .collect::<Vec<_>>()
                );
            }
            let whole = missing.is_empty();
            println!(
                "  the walk's words: {found} found in the trace's {} draws past the map, {} not{}",
                rest.len(),
                missing.len(),
                if whole {
                    String::new()
                } else {
                    format!(
                        ": first {}, last {}",
                        missing[0],
                        missing[missing.len() - 1]
                    )
                }
            );
            Ok(true)
        }
        _ => {
            let i = parting.unwrap_or(seg.len());
            let say = |v: &[(u32, u32)]| {
                v.get(i)
                    .map_or("none".to_string(), |&(s, w)| format!("{s:#x} word {w:#x}"))
            };
            println!(
                "{head}: parts on draw {i} of ours {} / theirs {}: ours {}, theirs {}; \
                 the three before: {:x?}",
                ours.len(),
                seg.len(),
                say(ours),
                say(seg),
                &ours[i.saturating_sub(3)..i]
            );
            Ok(false)
        }
    }
}

fn main() {
    match run() {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("mask_draws: {e}");
            std::process::exit(2);
        }
    }
}
