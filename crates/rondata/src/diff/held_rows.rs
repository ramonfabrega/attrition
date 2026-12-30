//! **What a held-out battery's tests read off its games' rows** (`rondata::walk`;
//! items 5767, 5772 and 5773): the ends, the arms, the gates, the orders held and the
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

/// Each fallen slot of a game, its `defeat_type` and its `defeated_by`.
type Fallen = &'static [(usize, i32, i32)];

/// The packages the stream skips of each game, by kind.
pub(crate) enum Skips {
    /// So many.
    Count(&'static [Counts; 8]),
    /// Each by its frame.
    On(&'static [&'static [(&'static str, &'static [i32])]; 8]),
}

/// The kinds a battery's arms are read of, and what it holds of them beside the pins.
pub(crate) struct Kinds {
    pub all: fn() -> Vec<&'static str>,
    /// The files each acts on, and the takes the original enters it on, at least.
    pub least: usize,
    /// Those the stream skips every package of: they act on no file, and the
    /// original alone is their witness.
    pub untaken: &'static [&'static str],
    /// Whether game `k` ends an alliance, by one `declare` and no other kind.
    pub breaks: Option<fn(usize) -> bool>,
}

impl Kinds {
    /// The forty-third's and every later battery's.
    pub(crate) const LATER: Kinds = Kinds {
        all: reader::kinds,
        least: 2,
        untaken: &[],
        breaks: None,
    };

    /// Of a battery that is read for its ends alone: its rows have no arms, no gates
    /// and no orders (`crate::walk::TERMS`).
    const NONE: Kinds = Kinds {
        all: Vec::new,
        least: 0,
        untaken: &[],
        breaks: None,
    };
}

/// The gates or the orders of a battery that holds none.
pub(crate) fn unheld(_: usize, _: &Row) -> Vec<String> {
    Vec::new()
}

/// A battery's pins and its two own readers.
pub(crate) struct Held {
    pub battery: &'static Battery,
    /// The last frame ours ends each game on, −1 where it does not, and how.
    pub predicted: &'static [(i32, u8, u8, i32, i32); 8],
    /// None for a battery that pins only the lowest loser's.
    pub falls: Option<&'static [Fallen; 8]>,
    pub arms: &'static [&'static [(&'static str, Counts)]; 8],
    pub skips: Skips,
    pub mlrs: &'static [&'static [i32]; 8],
    pub kinds: Kinds,
    /// The kinds one file's arm is enough of; every other acts on [`Kinds::least`].
    pub once: &'static [&'static str],
    /// What its readers ask beside every row's lines (`crate::walk::ALSO`).
    pub also: &'static [&'static str],
    pub gates: Judge,
    pub orders: Judge,
}

impl Held {
    /// A battery that pins how its games end and no more.
    pub(crate) const fn of_ends(
        battery: &'static Battery,
        predicted: &'static [(i32, u8, u8, i32, i32); 8],
    ) -> Held {
        Held {
            battery,
            predicted,
            falls: None,
            arms: &[&[]; 8],
            skips: Skips::Count(&[&[]; 8]),
            mlrs: &[&[]; 8],
            kinds: Kinds::NONE,
            once: &[],
            also: &[],
            gates: unheld,
            orders: unheld,
        }
    }

    /// What the walk is asked of each of the eight this machine has a file of: one ask
    /// a game for every reader, `game_end`'s too, so one row.
    pub(crate) fn asks(&self) -> Vec<(usize, crate::walk::Ask)> {
        let to = |k: usize| Some(self.predicted[k].0).filter(|&f| f >= 0);
        let ask = |k| {
            let mut ask = reader::ask(self.battery, k, to(k), &(self.kinds.all)())?;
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
        if let Some(want) = self.falls.map(|f| f[k])
            && e.fell != want
        {
            wrong.push(format!("fell {:?}, not {want:?}", e.fell));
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
        let have = self.arms_of(r);
        for kind in (self.kinds.all)() {
            let skipped = skips.iter().filter(|l| l[1] == kind);
            let skipped: Vec<i32> = skipped.map(|l| number(l[0])).collect();
            let as_pinned = match self.skips {
                Skips::Count(pins) => {
                    let want = pins[k].iter().find(|s| s.0 == kind);
                    skipped.len() == want.map_or(0, |s| s.1)
                }
                Skips::On(pins) => {
                    let want = pins[k].iter().find(|s| s.0 == kind);
                    skipped == want.map_or(&[][..], |s| s.1)
                }
            };
            if !as_pinned {
                wrong.push(format!("the stream skips {kind} on {skipped:?}"));
            }
            let arms = have.iter().find(|a| a.0 == kind);
            let arms = arms.map_or(&[][..], |a| &a.1);
            let sent: usize = arms.iter().map(|a| a.1).sum();
            if self.kinds.untaken.contains(&kind) && skipped.len() != sent {
                wrong.push(format!("the stream takes {kind}"));
            }
            if let Some(breaks) = self.kinds.breaks {
                let ended = arms.iter().find(|a| a.0 == "an alliance ended");
                let n = ended.map_or(0, |a| a.1);
                if n != usize::from(kind == "declare" && breaks(k)) {
                    wrong.push(format!("{n} alliances ended by a {kind}"));
                }
            }
        }
        let want = self.arms[k].iter().map(|a| (a.0, a.1.to_vec()));
        let want: Vec<_> = want.collect();
        if have != want {
            let other = have.iter().find(|a| !want.contains(a));
            wrong.push(format!("its arms are not the pinned: {other:?}"));
        }
        wrong
    }

    /// Row `r`'s arms by kind, in the kinds' order, each arm with its count.
    fn arms_of<'r>(&self, r: &'r Row) -> Vec<(&'static str, Vec<(&'r str, usize)>)> {
        let mut out: Vec<(&'static str, Vec<(&str, usize)>)> = Vec::new();
        let given = r.all("arms", "arm");
        for kind in (self.kinds.all)() {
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

    /// The files `kind` is to be on.
    fn least(&self, kind: &str) -> usize {
        match self.once.contains(&kind) {
            true => 1,
            false => self.kinds.least,
        }
    }

    /// The arms of every row, and each kind acting on as many files as it is to.
    pub(crate) fn enter_each_kind(&self) {
        self.judged(|k, r| self.arms(k, r));
        let rows = self.walked(&mut Vec::new());
        let all = (self.kinds.all)().into_iter();
        let taken = all.filter(|k| !self.kinds.untaken.contains(k));
        for kind in taken.filter(|_| rows.len() == 8) {
            let acts = |r: &Row| {
                let arms = self.arms_of(r).into_iter().find(|a| a.0 == kind);
                arms.is_some_and(|a| a.1.iter().any(|a| !IDLE.contains(&a.0)))
            };
            let n = rows.iter().filter(|(_, r)| acts(r)).count();
            assert!(n >= self.least(kind), "{kind} acts on {n} files");
        }
    }

    /// **The original enters each kind on as many of the eight takes as it is to, and
    /// `count` handlers between them, ahead of the state each parts on**
    /// (`handlers::takes_enter`): the digest is the original's, the parting the
    /// walk's; and the same of the pins' own partings. **The walk's are a dense row's**:
    /// off a landing's rows the pins' alone are asked, and it says so.
    pub(crate) fn enters(&self, count: usize) {
        use super::handlers::{own_takes_enter, takes_enter};
        let mut wrong = Vec::new();
        let rows = self.walked(&mut wrong);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        if rows.len() < 8 {
            return;
        }
        let dense = rows.iter().all(|(_, r)| r.dense());
        let mut bounds: Vec<(String, Option<i32>)> = Vec::new();
        for (k, r) in rows.iter().filter(|_| dense) {
            let run = format!("run{}", self.battery.run_of(*k));
            match r.parting() {
                Ok(parting) => bounds.push((run, parting)),
                Err(why) => wrong.push(format!("{run}: {why}")),
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        if !dense {
            reader::aloud("the walk's partings are not asked: these rows are sampled");
        }
        let (once, rest): (Vec<&str>, Vec<&str>) = (self.kinds.all)()
            .into_iter()
            .partition(|k| self.once.contains(k));
        for (least, kinds) in [(1, once), (self.kinds.least, rest)] {
            if dense {
                wrong.extend(takes_enter(&bounds, &kinds, least, count));
            }
            wrong.extend(own_takes_enter(self.battery, &kinds, least, count));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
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

    /// **Each word's lines are the file's packages of its shape, one for one**, to the
    /// last frame the orders are read on: a package the rider left out is one nobody
    /// judged, and no field of what is left says so. `orders` are the file's behind its
    /// frame-0 order, the building human's among them.
    pub(crate) fn whole(&self, k: usize, r: &Row, orders: &[Order]) -> Vec<String> {
        let mut wrong = Vec::new();
        for word in WORDS {
            let asked = !crate::walk::ALSO.contains(&word) || self.also.contains(&word);
            let mine = |(o, _): &(&Order, usize)| {
                asked && o.0 <= self.last(k) && self.word(o) == Some(word)
            };
            let want = orders.iter().zip(1..).filter(mine);
            let want: Vec<(i32, usize)> = want.map(|(o, p)| (o.0, p)).collect();
            let got = r.all("orders", word);
            let got: Vec<(i32, usize)> = got.iter().map(|l| (number(l[0]), number(l[1]))).collect();
            if got != want {
                let gone: Vec<_> = want.iter().filter(|w| !got.contains(w)).collect();
                let more: Vec<_> = got.iter().filter(|g| !want.contains(g)).collect();
                wrong.push(format!(
                    "{word}: {} lines for the file's {}: {gone:?} left out, {more:?} not its",
                    got.len(),
                    want.len()
                ));
            }
        }
        wrong
    }

    /// The word this battery's rows hold `o` under: a Disband's is `airbase` where
    /// that is asked.
    fn word(&self, o: &Order) -> Option<&'static str> {
        match shape(o) {
            Some("disband") if self.also.contains(&"airbase") => Some("airbase"),
            word => word,
        }
    }

    /// The sums against the row's pin ([`super::held_all::judge_sums`]).
    pub(crate) fn sums(&self, k: usize, r: &Row) -> Vec<String> {
        super::held_all::judge_sums(self.battery, k, r)
    }

    /// **Each field of a row is seen red in a reader by another value in it**, on
    /// some line of some game's, or is named in `unread`. No walk.
    pub(crate) fn every_field_is_read(&self, unread: &[Field]) {
        self.fields_are_read(&crate::walk::RIDERS, unread);
    }

    /// [`Self::every_field_is_read`] of `sections` alone: of a battery that holds no
    /// gate and no order, the riders' lines of them are nobody's.
    pub(crate) fn fields_are_read(&self, sections: &[&str], unread: &[Field]) {
        // The rows of a battery of no kinds have no arms.
        let armed = !(self.kinds.all)().is_empty();
        let faults = |k: usize, r: &Row| {
            !(self.sums(k, r).is_empty()
                && self.end(k, r).is_empty()
                && (!armed || self.arms(k, r).is_empty())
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
            let of = |p: &((String, String), usize, Row)| sections.contains(&p.0.0.as_str());
            for (at, field, other) in r.perturbed().into_iter().filter(of) {
                let red = read.entry((at.0, at.1, field)).or_insert(false);
                *red = *red || faults(*k, &other);
            }
            // A line of an order left out, of every word the row has.
            for (word, other) in r.without_a_line("orders") {
                let red = !sections.contains(&"orders") || !(self.orders)(*k, &other).is_empty();
                assert!(
                    red,
                    "run{}: green with a `{word}` left out",
                    self.battery.run_of(*k)
                );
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

/// The orders' words, each a shape of package.
const WORDS: [&str; 10] = [
    "patrol", "spared", "typed", "disband", "raze", "garrison", "toggle", "airbase", "landed",
    "come_out",
];

/// The word of `o`'s shape. **Said again here and not asked of `walk::orders`**: a
/// shape the rider passes over would be passed over by both.
fn shape(o: &Order) -> Option<&'static str> {
    use crate::commands::Command as C;
    Some(match o.2.as_slice() {
        [C::Group { .. }, C::Patrol { queued: 1, .. }] => "patrol",
        [C::Group { .. }, C::Attack { ignore: 1, .. }] => "spared",
        [C::Chat { text, .. }] if text.starts_with("CHEAT") => "typed",
        [C::Group { .. }, C::Disband { all: 0 }] => "disband",
        [C::Group { .. }, C::QueueUp { unit, .. }]
            if *unit == sim::cities::queue_disband::DISBAND =>
        {
            "raze"
        }
        [_, C::Garrison { .. }] => "garrison",
        [C::Group { .. }, C::MoveTo { disembark: 1, .. }] => "landed",
        [C::ComeOut { .. }] => "come_out",
        [C::CheatAiToggle] => "toggle",
        _ => return None,
    })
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
