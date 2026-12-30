//! **What a held-out battery's tests read off its games' rows** (`rondata::walk`;
//! items 5767 and 5773): the ends, the arms, the gates, the orders held and the
//! sums, by the battery's pins as data. What a term's orders must be is the
//! battery's own ([`Held::orders`]), and so are the gates of one whose rules are
//! built ([`Held::gates`]).

use super::held_gates::Rule;
use super::held_out::Battery;
use super::held_thirty_ninth::tests::IDLE;
use crate::recgame::Order;
use crate::walk::reader::{self, Row, number};

/// What a reader says of one game's row, against row `k`'s pins.
pub(crate) type Judge = fn(usize, &Row) -> Vec<String>;
/// Words, each with its count.
type Counts = &'static [(&'static str, usize)];
/// A field of a row: its section, its line's word and its place behind it.
pub(crate) type Field = (&'static str, &'static str, usize);

/// A battery's pins and its two own readers.
pub(crate) struct Held {
    pub battery: &'static Battery,
    /// The last frame ours ends each game on, −1 where it does not, and how.
    pub predicted: &'static [(i32, u8, u8, i32, i32); 8],
    pub falls: &'static [&'static [(usize, i32, i32)]; 8],
    pub arms: &'static [&'static [(&'static str, Counts)]; 8],
    pub skips: &'static [Counts; 8],
    pub mlrs: &'static [&'static [i32]; 8],
    /// The kinds one file's arm is enough of; every other acts on two or more.
    pub once: &'static [&'static str],
    /// What its readers ask beside every row's lines (`crate::walk::ALSO`).
    pub also: &'static [&'static str],
    pub gates: Judge,
    pub orders: Judge,
}

impl Held {
    /// What the walk is asked of each of the eight this machine has a file of: one ask
    /// a game for every reader, `game_end`'s too, so one row.
    pub(crate) fn asks(&self) -> Vec<(usize, crate::walk::Ask)> {
        let to = |k: usize| Some(self.predicted[k].0).filter(|&f| f >= 0);
        let ask = |k| {
            let mut ask = reader::ask(self.battery, k, to(k), &reader::kinds())?;
            ask.also = self.also.iter().map(|w| (*w).to_owned()).collect();
            Some((k, ask))
        };
        (0..8).filter_map(ask).collect()
    }

    /// The eight games' rows, each beside its place; a game this machine has no
    /// file of is left out, as the walks' tests do. **A game with no row is red**, by
    /// `wrong`.
    pub(crate) fn walked(&self, wrong: &mut Vec<String>) -> Vec<(usize, Row)> {
        if crate::testenv::install().is_none() {
            return Vec::new();
        }
        let (places, asks): (Vec<usize>, Vec<_>) = self.asks().into_iter().unzip();
        let mut out = Vec::new();
        for (k, row) in places.into_iter().zip(reader::rows(&asks)) {
            match row {
                Ok(row) => out.push((k, row)),
                Err(why) => wrong.push(format!("{why}, of row {}", self.battery.table[k].row)),
            }
        }
        out
    }

    /// `judge` on every game's row, each fault under its row's number.
    pub(crate) fn judged(&self, judge: impl Fn(usize, &Row) -> Vec<String>) {
        let mut wrong = Vec::new();
        for (k, r) in self.walked(&mut wrong) {
            let row = self.battery.table[k].row;
            let faults = judge(k, &r).into_iter();
            wrong.extend(faults.map(|why| format!("row {row}: {why}")));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The last frame the arms', the gates' and the orders' tests ask of row `k`.
    pub(crate) fn last(&self, k: usize) -> i32 {
        match self.predicted[k].0 {
            -1 => self.battery.frames,
            last => last,
        }
    }

    /// Whether `section`'s rider came to the first state past [`Self::last`].
    pub(crate) fn bounded(&self, k: usize, r: &Row, section: &str) -> Vec<String> {
        r.bounded(section, self.last(k) + 1).into_iter().collect()
    }

    /// Ours ends as predicted, and each leader falls as pinned.
    pub(crate) fn end(&self, k: usize, r: &Row) -> Vec<String> {
        let mut wrong = Vec::new();
        let e = r.ended();
        let last = e.over.map_or(-1, |o| o - 1);
        // The end's walk goes 64 frames past the close looking for ours'.
        let bound = e.over.unwrap_or(self.battery.frames + 65);
        wrong.extend(r.bounded("end", bound));
        let got = (last, e.won, e.defeated, e.victory_type, e.defeat_type);
        let want = self.predicted[k];
        if got != want {
            wrong.push(format!("{got:?}, not {want:?}"));
        }
        if e.fell != self.falls[k] {
            wrong.push(format!("fell {:?}, not {:?}", e.fell, self.falls[k]));
        }
        wrong
    }

    /// The arms, the skips and the MLRS packages are the pinned.
    pub(crate) fn arms(&self, k: usize, r: &Row) -> Vec<String> {
        let mut wrong = self.bounded(k, r, "arms");
        let mlrs = r.all("arms", "mlrs");
        let mlrs: Vec<i32> = mlrs.iter().map(|l| number(l[0])).collect();
        if mlrs != self.mlrs[k] {
            wrong.push(format!("the MLRS packages are {mlrs:?}"));
        }
        let skips = r.all("arms", "skipped");
        for kind in reader::kinds() {
            let skipped = skips.iter().filter(|l| l[1] == kind).count();
            let want = self.skips[k].iter().find(|s| s.0 == kind);
            if skipped != want.map_or(0, |s| s.1) {
                wrong.push(format!("the stream skips {skipped} {kind}"));
            }
        }
        let have = arms_of(r);
        let want = self.arms[k].iter().map(|a| (a.0, a.1.to_vec()));
        let want: Vec<_> = want.collect();
        if have != want {
            let other = have.iter().find(|a| !want.contains(a));
            wrong.push(format!("its arms are not the pinned: {other:?}"));
        }
        wrong
    }

    /// The arms of every row, and each kind acting on two files or more.
    pub(crate) fn enter_each_kind(&self) {
        self.judged(|k, r| self.arms(k, r));
        let rows = self.walked(&mut Vec::new());
        for kind in reader::kinds().into_iter().filter(|_| rows.len() == 8) {
            let acts = |r: &Row| {
                let arms = arms_of(r).into_iter().find(|a| a.0 == kind);
                arms.is_some_and(|a| a.1.iter().any(|a| !IDLE.contains(&a.0)))
            };
            let n = rows.iter().filter(|(_, r)| acts(r)).count();
            let least = 2 - usize::from(self.once.contains(&kind));
            assert!(n >= least, "{kind} acts on {n} files");
        }
    }

    /// The gate of `own`, the row's term's rule, opens on `at` and on one frame or
    /// more, and those of the other rules on `others`: the row holds every rule's
    /// openings.
    pub(crate) fn opens(
        &self,
        (k, r): (usize, &Row),
        own: Rule,
        at: &[i32],
        others: &[(i32, Rule)],
    ) -> Vec<String> {
        let mut wrong = self.bounded(k, r, "gates");
        let (mine, beside) = openings(r, own);
        let want = others.iter().map(|o| (o.0, format!("{:?}", o.1)));
        if beside != want.collect::<Vec<_>>() {
            wrong.push(format!("another term's gate opens on {beside:?}"));
        }
        if mine.is_empty() || mine != at {
            wrong.push(format!("its gate opens on {mine:?}"));
        }
        wrong
    }

    /// The sums against the row's pin, by the scorer's own verdict.
    pub(crate) fn sums(&self, k: usize, r: &Row) -> Vec<String> {
        let score = match r.score() {
            Ok(score) => score,
            Err(why) => return vec![why],
        };
        let Some(pin) = &self.battery.scores[k] else {
            return vec!["it is taken and unpinned".to_owned()];
        };
        let last = pin.last.unwrap_or(self.battery.frames);
        let mut wrong: Vec<String> = r.bounded("sums", last).into_iter().collect();
        let want = pin.moved.unwrap_or(pin.found);
        let (fails, drift) = super::held_out::held_verdict(&want, &score);
        for d in &drift {
            eprintln!("HELD OUT DRIFT {k}: {d} (printed, not held)");
        }
        if !fails.is_empty() {
            wrong.push(format!("{}; got {score:?}", fails.join("; ")));
        }
        wrong
    }

    /// **Each field of a row is seen red in a reader by another value in it**, on
    /// some line of some game's, or is named in `unread`. No walk.
    pub(crate) fn every_field_is_read(&self, unread: &[Field]) {
        let faults = |k: usize, r: &Row| {
            !(self.sums(k, r).is_empty()
                && self.end(k, r).is_empty()
                && self.arms(k, r).is_empty()
                && (self.gates)(k, r).is_empty()
                && (self.orders)(k, r).is_empty())
        };
        let mut wrong = Vec::new();
        let rows = self.walked(&mut wrong);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        let mut read = std::collections::BTreeMap::new();
        for (k, r) in &rows {
            assert!(
                !faults(*k, r),
                "row {} is red as it stands",
                self.battery.table[*k].row
            );
            for (at, field, other) in r.perturbed() {
                let red = read.entry((at.0, at.1, field)).or_insert(false);
                *red = *red || faults(*k, &other);
            }
        }
        println!("READ {read:?}");
        let blind = read.iter().filter(|(_, red)| !**red);
        let blind: Vec<_> = blind
            .map(|((s, w, n), _)| (s.as_str(), w.as_str(), *n))
            .collect();
        assert!(rows.is_empty() || blind == unread, "{blind:?}");
    }
}

/// Row `r`'s arms by kind, in the kinds' order, each arm with its count.
fn arms_of(r: &Row) -> Vec<(&'static str, Vec<(&str, usize)>)> {
    let mut out: Vec<(&'static str, Vec<(&str, usize)>)> = Vec::new();
    let given = r.all("arms", "arm");
    for kind in reader::kinds() {
        let mut arms: Vec<(&str, usize)> = Vec::new();
        for l in given.iter().filter(|l| l[1] == kind) {
            match arms.iter_mut().find(|a| a.0 == l[2]) {
                Some(a) => a.1 += 1,
                None => arms.push((l[2], 1)),
            }
        }
        if !arms.is_empty() {
            out.push((kind, arms));
        }
    }
    out
}

/// The frames `own`'s gate opens on, and the other rules' openings.
pub(crate) fn openings(r: &Row, own: Rule) -> (Vec<i32>, Vec<(i32, String)>) {
    let own = format!("{own:?}");
    let open = r.all("gates", "open");
    let (mine, others): (Vec<_>, Vec<_>) = open.iter().partition(|l| l[1] == own);
    let others = others.iter().map(|l| (number(l[0]), l[1].to_owned()));
    let others = others.collect();
    (mine.iter().map(|l| number(l[0])).collect(), others)
}

/// The lines of `section` under `word`, each of a package of `orders`, the file's
/// behind its frame-0 order; those of `base`, the building human's, are left out. A
/// line whose frame is not its package's names another, and is a fault.
pub(crate) fn packages<'a>(
    r: &'a Row,
    (section, word): (&str, &str),
    orders: &[Order],
    base: &[Order],
    wrong: &mut Vec<String>,
) -> Vec<Vec<&'a str>> {
    let mut war = Vec::new();
    for l in r.all(section, word) {
        let sent = number::<usize>(l[1]).checked_sub(1);
        match sent.and_then(|p| orders.get(p)) {
            Some(o) if o.0 == number::<i32>(l[0]) => {
                if !base.contains(o) {
                    war.push(l);
                }
            }
            _ => wrong.push(format!("{word}: no such package: {l:?}")),
        }
    }
    war
}
