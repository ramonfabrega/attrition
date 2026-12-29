//! **The sums' rider**: the twelve state checksums on every state to the take's
//! last, against the original's (`checksum::playback`'s comparison).

use super::{At, Rider, Tables};
use crate::checksum::{CHECKSUM_LINES, state};
use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

pub(super) struct Sums<'a> {
    tables: &'a Tables,
    /// The original's first set of each state.
    theirs: HashMap<i32, [u32; 12]>,
    last: i32,
    agreed: [u32; 12],
    first: [Option<(i32, Option<u32>, u32)>; 12],
    /// `(from, to, mask)`: the lines that agree, bit `i` line `i`'s, a run of
    /// states.
    runs: Vec<(i32, i32, u16)>,
    /// What each line has cost.
    spent: [Duration; 12],
}

/// The states between two compared.
const STRIDE: i32 = 1;

impl<'a> Sums<'a> {
    pub(super) fn of(tables: &'a Tables, take: &Path, last: i32) -> Result<Self, String> {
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
            agreed: [0; 12],
            first: [None; 12],
            runs: Vec::new(),
            spent: [Duration::ZERO; 12],
        })
    }
}

impl Rider for Sums<'_> {
    fn name(&self) -> &'static str {
        "sums"
    }

    fn state(&mut self, at: &At) -> bool {
        let theirs = self.theirs[&at.frame];
        let (mut since, spent) = (Instant::now(), &mut self.spent);
        let (look, tribes) = (&self.tables.look, &self.tables.tribes);
        let ours = state::adlers_marked(&at.built.sim, look, tribes, |i| {
            let now = Instant::now();
            spent[i] += now - since;
            since = now;
        });
        let mut mask = 0;
        for (i, (&ours, theirs)) in ours.iter().zip(theirs).enumerate() {
            if ours == Some(theirs) {
                self.agreed[i] += 1;
                mask |= 1 << i;
            } else if self.first[i].is_none() {
                self.first[i] = Some((at.frame, ours, theirs));
            }
        }
        match self.runs.last_mut() {
            Some(run) if run.2 == mask => run.1 = at.frame,
            _ => self.runs.push((at.frame, at.frame, mask)),
        }
        at.frame < self.last
    }

    fn lines(&self) -> Vec<String> {
        let mut out = vec![
            format!("stride | {STRIDE}"),
            format!("states | {}", self.last + 1),
        ];
        for (i, line) in CHECKSUM_LINES.iter().take(12).enumerate() {
            let parted = self.first[i].map_or_else(String::new, |(f, ours, theirs)| {
                let ours = ours.map_or_else(|| "unemitted".to_owned(), |v| v.to_string());
                format!(" | {f} | {ours} | {theirs}")
            });
            out.push(format!("line | {} | {}{parted}", line.0, self.agreed[i]));
        }
        let runs = self.runs.iter();
        out.extend(runs.map(|(a, z, mask)| format!("agree | {a} | {z} | {mask:03x}")));
        out
    }

    fn spent(&self) -> Vec<(&'static str, Duration)> {
        let names = CHECKSUM_LINES.iter().map(|l| l.0);
        names.zip(self.spent).collect()
    }
}
