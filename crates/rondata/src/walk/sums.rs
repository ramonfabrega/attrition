//! **The sums' rider**: the twelve state checksums to the take's last state, against
//! the original's (`checksum::playback`'s comparison), each line on the states the
//! ask names ([`Stride`]).

use super::{At, Rider, Stride, Tables};
use crate::checksum::{CHECKSUM_LINES, state};
use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

pub(super) struct Sums<'a> {
    tables: &'a Tables,
    /// The original's first set of each state.
    theirs: HashMap<i32, [u32; 12]>,
    last: i32,
    /// How far apart line `i`'s compared states are.
    every: [i32; 12],
    lines: [Line; 12],
}

/// What one line has said.
#[derive(Default)]
struct Line {
    compared: u32,
    agreed: u32,
    first: Option<(i32, Option<u32>, u32)>,
    /// `(from, to)`: the compared states it is apart on, a run of them.
    apart: Vec<(i32, i32)>,
    spent: Duration,
}

impl<'a> Sums<'a> {
    pub(super) fn of(
        tables: &'a Tables,
        take: &Path,
        last: i32,
        stride: &Stride,
    ) -> Result<Self, String> {
        let bytes =
            crate::trace::Log::read(take).map_err(|e| format!("{}: {e}", take.display()))?;
        let sets = crate::trace::checksums::complete_sets(&bytes, None)?;
        // The original tags a state's first set with the frame that just ran
        // (setup is -1).
        let theirs: HashMap<i32, [u32; 12]> = crate::trace::checksums::per_frame(&sets)
            .into_iter()
            .filter_map(|(f, set)| Some((i32::try_from(f + 1).ok()?, *set.lines.first_chunk()?)))
            .collect();
        if let Some(gone) = (0..=last).find(|f| !theirs.contains_key(f)) {
            return Err(format!("missing checksum set for state {gone}"));
        }
        Ok(Sums {
            tables,
            theirs,
            last,
            every: std::array::from_fn(|i| stride.of(CHECKSUM_LINES[i].0)),
            lines: Default::default(),
        })
    }
}

impl Rider for Sums<'_> {
    fn name(&self) -> &'static str {
        "sums"
    }

    fn state(&mut self, at: &At) -> bool {
        // The first state and the last are every line's.
        let due = |i: &usize| at.frame % self.every[*i] == 0 || at.frame == self.last;
        let want = (0..12).filter(due).fold(0u16, |m, i| m | 1 << i);
        let theirs = self.theirs[&at.frame];
        let (mut since, lines) = (Instant::now(), &mut self.lines);
        let (look, tribes) = (&self.tables.look, &self.tables.tribes);
        let ours = state::adlers_of(&at.built.sim, look, tribes, want, |i| {
            let now = Instant::now();
            lines[i].spent += now - since;
            since = now;
        });
        for (i, line) in lines.iter_mut().enumerate() {
            if want >> i & 1 == 0 {
                continue;
            }
            line.compared += 1;
            if ours[i] == Some(theirs[i]) {
                line.agreed += 1;
                continue;
            }
            line.first.get_or_insert((at.frame, ours[i], theirs[i]));
            // The state it was compared on before this one: the last may stand
            // nearer than a stride.
            let before = (at.frame - 1).div_euclid(self.every[i]) * self.every[i];
            match line.apart.last_mut() {
                Some(run) if run.1 == before => run.1 = at.frame,
                _ => line.apart.push((at.frame, at.frame)),
            }
        }
        at.frame < self.last
    }

    fn lines(&self) -> Vec<String> {
        let mut out = vec![format!("states | {}", self.last + 1)];
        for (i, line) in self.lines.iter().enumerate() {
            let parted = line.first.map_or_else(String::new, |(f, ours, theirs)| {
                let ours = ours.map_or_else(|| "unemitted".to_owned(), |v| v.to_string());
                format!(" | {f} | {ours} | {theirs}")
            });
            let (name, every) = (CHECKSUM_LINES[i].0, self.every[i]);
            let (compared, agreed) = (line.compared, line.agreed);
            out.push(format!(
                "line | {name} | {every} | {compared} | {agreed}{parted}"
            ));
        }
        for (i, line) in self.lines.iter().enumerate() {
            let runs = line.apart.iter();
            out.extend(runs.map(|(a, z)| format!("apart | {} | {a} | {z}", CHECKSUM_LINES[i].0)));
        }
        out
    }

    fn spent(&self) -> Vec<(&'static str, Duration)> {
        let names = CHECKSUM_LINES.iter().map(|l| l.0);
        names.zip(self.lines.iter().map(|l| l.spent)).collect()
    }
}
