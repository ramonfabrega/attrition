//! **The Adler solve** (item 4899; the probe of items 4889, 4893 and 4896,
//! graduated on its third reach): a line the original's `RON_CHECKSUMS`
//! hook prints as an Adler-32 alone, with no ranges record on its frame,
//! is solved against ours' bytes rather than captured.
//!
//! Adler-32 is linear in its bytes. Over `n` bytes `x₀..x₍ₙ₋₁₎` seeded with
//! 1, `a = 1 + Σ xᵢ` and `b = n + Σ (n − i)·xᵢ`, both mod 65521. So where
//! theirs' bytes are ours' with a few changed and the length kept, theirs'
//! `(Δa, Δb)` against ours names the change: one byte `i` moved by `d` gives
//! `Δa = d` and `Δb = (n − i)·d`; two adjacent bytes `i, i + 1` moved by
//! `(d₀, d₁)` give `Δa = d₀ + d₁` and `Δb = (n − i)·Δa − d₁`, which fixes
//! `d₁` for every `i`. A record dropped, added or one step behind is
//! checked by rebuilding ours' line that way and comparing the sum.
//!
//! [`solve`] is the arithmetic, on ours' line now, ours' line one state
//! before, and theirs' sum; [`walk`] takes any built start, its order
//! stream and a hook to the state the word names, and solves one line
//! there. `tools/adler_solve.py` runs it on a recording and a take
//! ([`take_sets`]), or on the sample by default
//! (`sample::tests::the_sample_s_line_solved_on_a_frame`).
//!
//! What it does not do: a length change moves `n` itself and a reorder
//! keeps `Δa` at 0 (item 4893's leaders list); the report prints both
//! sides' byte counts and `Δa`, and a reorder is left to a permutation
//! search over the list the reading names.

use sim::checksum::{Line, Range};
use std::fmt::Write as _;

/// Adler-32's modulus.
const M: i64 = 65521;

/// One record's ranges, in walk order.
type Record = (Key, Vec<Range>);

/// A record's key: its `o` and which of the line's records with that `o`
/// it is, 0 the first — a unit's `o` is its player's, so the units line
/// holds one `o` once per leader.
pub type Key = (i16, usize);

/// A byte position's fit: the range's index in the line, the record, the
/// field, the byte within the range, ours' byte and the byte theirs would
/// hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteFit {
    pub range: usize,
    pub record: i16,
    pub field: &'static str,
    pub byte: usize,
    pub ours: u8,
    pub theirs: u8,
}

/// A range by its record and its place in the record, and its field.
pub type RangeAt = (Key, usize, &'static str);

/// What [`solve`] found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Solve {
    /// Ours' and theirs' sums.
    pub ours: u32,
    pub theirs: u32,
    /// Ours' bytes, now and one state before.
    pub bytes: usize,
    pub bytes_before: Option<usize>,
    /// Theirs' `a` and `b` less ours', mod 65521.
    pub da: i64,
    pub db: i64,
    /// Every one-byte change that turns ours' sum into theirs'.
    pub one_byte: Vec<ByteFit>,
    /// Every change to two adjacent bytes (both nonzero) that does.
    pub two_byte: Vec<(ByteFit, ByteFit)>,
    /// Ours' records that are new, changed or gone against the state
    /// before, each changed one with the fields that moved.
    pub new: Vec<Key>,
    pub changed: Vec<(Key, Vec<String>)>,
    pub gone: Vec<Key>,
    /// The records whose byte count moved: `(record, before, now)`, the
    /// length change no sum shows.
    pub resized: Vec<(Key, usize, usize)>,
    /// The records whose drop from ours' line gives theirs' sum.
    pub drop_fits: Vec<Key>,
    /// The records whose state before (restored where gone) gives it.
    pub revert_fits: Vec<Key>,
    /// One range of a record held at its state before (the same field and
    /// length at the same place in the record), alone or two together,
    /// that gives it: `(record, range within the record, field)`.
    pub range_reverts: Vec<RangeAt>,
    pub range_revert_pairs: Vec<(RangeAt, RangeAt)>,
}

fn records(line: &Line) -> Vec<Record> {
    let mut out: Vec<Record> = Vec::new();
    let mut seen: std::collections::HashMap<i16, usize> = Default::default();
    for r in &line.ranges {
        match out.last_mut() {
            Some(((o, _), v)) if *o == r.record => v.push(r.clone()),
            _ => {
                let n = seen.entry(r.record).or_default();
                out.push(((r.record, *n), vec![r.clone()]));
                *n += 1;
            }
        }
    }
    out
}

fn adler(recs: &[Record]) -> u32 {
    recs.iter()
        .flat_map(|(_, v)| v)
        .fold(1, |a, r| sim::checksum::adler32(a, &r.bytes))
}

/// The fields of a record that moved, `field[byte]: old -> new` for a range
/// of the same length, `field: n bytes -> m` otherwise.
fn moved_fields(old: &[Range], new: &[Range]) -> Vec<String> {
    let mut out = Vec::new();
    if old.len() != new.len() {
        out.push(format!("ranges {} -> {}", old.len(), new.len()));
    }
    // A field a record repeats (leaders' 62 `encrypt` words) is named with
    // its ordinal among the record's ranges of that name: `encrypt#4`.
    let mut seen: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (o, n) in old.iter().zip(new) {
        let k = *seen.entry(n.field).and_modify(|c| *c += 1).or_insert(0);
        if o == n {
            continue;
        }
        let repeated = new.iter().filter(|r| r.field == n.field).count() > 1;
        let name = if repeated {
            format!("{}#{k}", n.field)
        } else {
            n.field.to_string()
        };
        if o.field != n.field || o.bytes.len() != n.bytes.len() {
            out.push(format!(
                "{}({}) -> {}({})",
                o.field,
                o.bytes.len(),
                n.field,
                n.bytes.len()
            ));
            continue;
        }
        let le = |b: &[u8]| -> i64 {
            match b.len() {
                1 => b[0] as i64,
                2 => i16::from_le_bytes([b[0], b[1]]) as i64,
                4 => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as i64,
                _ => i64::MIN,
            }
        };
        let (a, b) = (le(&o.bytes), le(&n.bytes));
        if a != i64::MIN {
            out.push(format!("{name} {a} -> {b}"));
        } else {
            let at: Vec<String> = o
                .bytes
                .iter()
                .zip(&n.bytes)
                .enumerate()
                .filter(|(_, (x, y))| x != y)
                .map(|(i, (x, y))| format!("[{i}] {x} -> {y}"))
                .collect();
            out.push(format!("{} {}", n.field, at.join(", ")));
        }
    }
    out
}

/// A byte change `d` at `ours` that stays a byte.
fn shifted(ours: u8, d: i64) -> Option<u8> {
    let v = ours as i64 + d;
    (d != 0 && (0..256).contains(&v)).then_some(v as u8)
}

/// `d` mod 65521 as the signed byte change it can stand for, if any.
fn small(d: i64) -> Option<i64> {
    let d = d.rem_euclid(M);
    if d <= 255 {
        Some(d)
    } else if d >= M - 255 {
        Some(d - M)
    } else {
        None
    }
}

/// **The solve**: ours' line `now` against theirs' sum, with ours' line one
/// state `before` for the record diff and the reverts.
pub fn solve(before: Option<&Line>, now: &Line, theirs: u32) -> Solve {
    let ours = now.adler();
    let mut s = Solve {
        ours,
        theirs,
        bytes: now.bytes(),
        bytes_before: before.map(Line::bytes),
        da: ((theirs & 0xffff) as i64 - (ours & 0xffff) as i64).rem_euclid(M),
        db: ((theirs >> 16) as i64 - (ours >> 16) as i64).rem_euclid(M),
        ..Solve::default()
    };
    let at: Vec<(usize, usize)> = now
        .ranges
        .iter()
        .enumerate()
        .flat_map(|(k, r)| (0..r.bytes.len()).map(move |b| (k, b)))
        .collect();
    let n = at.len() as i64;
    let fit = |i: usize, theirs: u8| {
        let (k, b) = at[i];
        let r = &now.ranges[k];
        ByteFit {
            range: k,
            record: r.record,
            field: r.field,
            byte: b,
            ours: r.bytes[b],
            theirs,
        }
    };
    let byte = |i: usize| {
        let (k, b) = at[i];
        now.ranges[k].bytes[b]
    };
    if ours != theirs {
        // One byte: Δa = d, Δb = (n − i)·d.
        for d in [s.da, s.da - M] {
            if d.abs() > 255 || d == 0 {
                continue;
            }
            for i in 0..at.len() {
                if ((n - i as i64) * d).rem_euclid(M) == s.db
                    && let Some(v) = shifted(byte(i), d)
                {
                    s.one_byte.push(fit(i, v));
                }
            }
        }
        // Two adjacent bytes: d₁ = (n − i)·Δa − Δb, d₀ = Δa − d₁.
        for i in 0..at.len().saturating_sub(1) {
            let Some(d1) = small((n - i as i64) * s.da - s.db) else {
                continue;
            };
            let Some(d0) = small(s.da - d1) else { continue };
            if let (Some(v0), Some(v1)) = (shifted(byte(i), d0), shifted(byte(i + 1), d1)) {
                s.two_byte.push((fit(i, v0), fit(i + 1, v1)));
            }
        }
    }
    let rn = records(now);
    if let Some(before) = before {
        let ro = records(before);
        let find = |v: &[Record], o: Key| v.iter().position(|(p, _)| *p == o);
        for (o, v) in &rn {
            match find(&ro, *o) {
                None => s.new.push(*o),
                Some(j) if ro[j].1 != *v => {
                    let len = |v: &[Range]| v.iter().map(|r| r.bytes.len()).sum::<usize>();
                    if len(&ro[j].1) != len(v) {
                        s.resized.push((*o, len(&ro[j].1), len(v)));
                    }
                    s.changed.push((*o, moved_fields(&ro[j].1, v)));
                }
                _ => {}
            }
        }
        for (j, (o, w)) in ro.iter().enumerate() {
            let mut m = rn.clone();
            match find(&rn, *o) {
                Some(k) if rn[k].1 == *w => continue,
                Some(k) => m[k].1 = w.clone(),
                None => {
                    s.gone.push(*o);
                    // Where it stood: after the record before it in the
                    // state before that ours still holds.
                    let at = ro[..j]
                        .iter()
                        .rev()
                        .find_map(|(p, _)| find(&rn, *p))
                        .map_or(0, |k| k + 1);
                    m.insert(at, (*o, w.clone()));
                }
            }
            if adler(&m) == theirs {
                s.revert_fits.push(*o);
            }
        }
    }
    if let Some(before) = before {
        range_reverts(&mut s, &records(before), &rn, n);
    }
    for k in 0..rn.len() {
        let mut m = rn.clone();
        let (o, _) = m.remove(k);
        if adler(&m) == theirs {
            s.drop_fits.push(o);
        }
    }
    s
}

/// **The range reverts**: a same-length substitution moves the sum
/// linearly — `Δa = Σ (old − new)`, `Δb = Σ (n − i)·(old − new)` over its
/// bytes at their places `i` in ours' line — so every changed range's
/// revert is one `(Δa, Δb)`, and a pair is a lookup of the target less one.
fn range_reverts(s: &mut Solve, ro: &[Record], rn: &[Record], n: i64) {
    if s.ours == s.theirs {
        return;
    }
    let mut cands: Vec<((i64, i64), RangeAt)> = Vec::new();
    let mut pos = 0i64;
    for (key, v) in rn {
        let old = ro.iter().find(|(k, _)| k == key).map(|(_, w)| w);
        for (j, r) in v.iter().enumerate() {
            if let Some(w) = old.and_then(|w| w.get(j))
                && w.field == r.field
                && w.bytes.len() == r.bytes.len()
                && w.bytes != r.bytes
            {
                let (mut da, mut db) = (0i64, 0i64);
                for (k, (x, y)) in w.bytes.iter().zip(&r.bytes).enumerate() {
                    let d = *x as i64 - *y as i64;
                    da += d;
                    db += (n - pos - k as i64) * d;
                }
                cands.push(((da.rem_euclid(M), db.rem_euclid(M)), (*key, j, r.field)));
            }
            pos += r.bytes.len() as i64;
        }
    }
    let want = (s.da, s.db);
    let mut by: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
    for (i, (d, at)) in cands.iter().enumerate() {
        if *d == want {
            s.range_reverts.push(*at);
        }
        by.entry(*d).or_default().push(i);
    }
    for (i, (d, at)) in cands.iter().enumerate() {
        let rest = ((want.0 - d.0).rem_euclid(M), (want.1 - d.1).rem_euclid(M));
        for &j in by.get(&rest).map_or(&[][..], |v| &v[..]) {
            if j > i {
                s.range_revert_pairs.push((*at, cands[j].1));
            }
        }
    }
}

impl Solve {
    /// The report, one `SOLVE` line a finding, the fits capped at `cap`
    /// each.
    pub fn report(&self, cap: usize) -> String {
        let mut o = String::new();
        let _ = writeln!(
            o,
            "SOLVE sums: ours {} theirs {} {}; bytes {} (before {:?}); da {} db {}",
            self.ours,
            self.theirs,
            if self.ours == self.theirs {
                "agree"
            } else {
                "part"
            },
            self.bytes,
            self.bytes_before,
            self.da,
            self.db
        );
        let fit = |f: &ByteFit| {
            format!(
                "range {} record {} {}[{}] {} -> {}",
                f.range, f.record, f.field, f.byte, f.ours, f.theirs
            )
        };
        let _ = writeln!(o, "SOLVE one byte: {} fits", self.one_byte.len());
        for f in self.one_byte.iter().take(cap) {
            let _ = writeln!(o, "SOLVE   {}", fit(f));
        }
        let _ = writeln!(o, "SOLVE two adjacent bytes: {} fits", self.two_byte.len());
        for (a, b) in self.two_byte.iter().take(cap) {
            let _ = writeln!(o, "SOLVE   {} ; {}", fit(a), fit(b));
        }
        let _ = writeln!(
            o,
            "SOLVE records against the state before: new {:?}, gone {:?}, changed {}",
            self.new,
            self.gone,
            self.changed.len()
        );
        let _ = writeln!(
            o,
            "SOLVE resized (record, bytes before, now): {:?}",
            self.resized
        );
        for (r, f) in self.changed.iter().take(cap) {
            let _ = writeln!(o, "SOLVE   changed {r:?}: {}", f.join("; "));
        }
        let _ = writeln!(o, "SOLVE drop fits: {:?}", self.drop_fits);
        let _ = writeln!(o, "SOLVE revert fits: {:?}", self.revert_fits);
        let _ = writeln!(o, "SOLVE range revert fits: {:?}", self.range_reverts);
        let _ = writeln!(
            o,
            "SOLVE range revert pairs: {} fits",
            self.range_revert_pairs.len()
        );
        for (a, b) in self.range_revert_pairs.iter().take(cap) {
            let _ = writeln!(o, "SOLVE   {a:?} ; {b:?}");
        }
        o
    }
}

/// Ours' line `i` of [`crate::checksum::CHECKSUM_LINES`] on `sim`; builds
/// takes the data layer's pieces. An empty line where ours holds none.
pub(in crate::diff) fn our_line(
    sim: &sim::Sim,
    pieces: &super::checksum_lines::packets::Pieces,
    i: usize,
) -> Line {
    match i {
        0 => sim.checksum_units(),
        1 => super::checksum_lines::packets::our_lines(sim, pieces)[1].clone(),
        2 => Line::default(),
        3 => sim.checksum_ammo().unwrap_or_default(),
        4 => sim.checksum_deaths().unwrap_or_default(),
        5 => sim.checksum_groups(),
        6 => sim.checksum_guys(),
        7 => sim.checksum_leaders(),
        8 => sim.checksum_cities(),
        9 => sim.checksum_items(),
        10 => sim.checksum_goods(),
        11 => sim.checksum_world(),
        _ => panic!("line {i} is not one of the twelve state lines"),
    }
}

/// The line `name` names, by its index in
/// [`crate::checksum::CHECKSUM_LINES`].
pub(in crate::diff) fn line_index(name: &str) -> Option<usize> {
    crate::checksum::CHECKSUM_LINES[..12]
        .iter()
        .position(|(n, ..)| *n == name)
}

/// **A take's sums** (item 4886): the `RON_CHECKSUMS` hook's sets of a
/// take's directory (its `rontrace.log`, as `score_recording` reads a
/// take), of a run's directory holding one `map-*` take (as the batteries'
/// `paths` find it), or of the trace itself.
pub(in crate::diff) fn take_sets(
    take: &std::path::Path,
) -> Result<Vec<crate::trace::checksums::Set>, String> {
    let path = if take.join("rontrace.log").is_file() {
        take.join("rontrace.log")
    } else if take.is_dir() {
        let maps: Vec<std::path::PathBuf> = std::fs::read_dir(take)
            .map_err(|e| format!("{}: {e}", take.display()))?
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
                    && p.join("rontrace.log").is_file()
            })
            .collect();
        match maps.as_slice() {
            [one] => one.join("rontrace.log"),
            _ => {
                return Err(format!(
                    "{}: no rontrace.log, and {} map-* takes holding one",
                    take.display(),
                    maps.len()
                ));
            }
        }
    } else {
        take.to_path_buf()
    };
    let bytes = crate::trace::Log::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (written, torn, ok) = crate::trace::checksums::summary(&bytes)
        .ok_or_else(|| format!("{}: no RON_CHECKSUMS close", path.display()))?;
    let sets = crate::trace::checksums::sets(&bytes);
    if !ok || torn != 0 || sets.len() != written as usize {
        return Err(format!(
            "{}: {} sets read of {written} written, {torn} torn, esp {ok}",
            path.display(),
            sets.len()
        ));
    }
    Ok(sets)
}

/// **The walk**: `built` under `stream` to our state `at` (the hook's
/// frame `at − 1`, [`super::checksum_frames`]' pairing), and each line of
/// `lines` there: ours' line one state before, ours' line on `at`, and the
/// hook's sum. `None` where the hook holds no set on that frame or the
/// pieces are missing.
pub(in crate::diff) fn walk(
    mut built: super::Built,
    mut stream: crate::input::Stream,
    trace: &[crate::trace::checksums::Set],
    lines: &[usize],
    at: i64,
) -> Option<Vec<(Line, Line, u32)>> {
    let pieces = super::checksum_lines::packets::Pieces::read()?;
    let first = crate::trace::checksums::per_frame(trace);
    let theirs = first.get(&(at - 1))?;
    let mut before = Vec::new();
    while built.sim.frame <= at {
        let f = built.sim.frame;
        #[cfg(test)]
        super::harness::debug_watch(&built, f);
        #[cfg(test)]
        super::harness::debug_ammo(&built, f);
        #[cfg(test)]
        super::harness::debug_armies(&built, f);
        #[cfg(test)]
        super::harness::debug_leader(&built, f);
        #[cfg(test)]
        super::harness::debug_builds(&built, f);
        // PROBE 5122: one building's capture inputs over a window.
        #[cfg(test)]
        if let Some((spec, lo, hi)) = std::env::var("RON_PROBE_5122").ok().and_then(|v| {
            let (s, w) = v.split_once('@')?;
            let (a, b) = w.split_once('-')?;
            Some((s.to_string(), a.parse::<i64>().ok()?, b.parse::<i64>().ok()?))
        }) && (lo..=hi).contains(&f)
        {
            let (w, o) = spec.split_once('/').unwrap();
            let (w, o): (u8, i16) = (w.parse().unwrap(), o.parse().unwrap());
            for (i, b) in built.sim.buildings.iter().enumerate() {
                if b.index == o && (w == 255 || b.owner as u8 == w) {
                    let g: Vec<String> = b.garrison.iter().map(|&u| {
                        let x = &built.sim.units[u];
                        format!("{}/{}ty{:?}", x.owner, x.index, x.ty)
                    }).collect();
                    eprintln!(
                        "SOLVE PROBE f{f} b{i} {}/{o} alive{} active{} hits{} dmg{} level{} elig{} garrison{:?} eject{} ua{} marked{} city{:?} pos({},{})",
                        b.owner, u8::from(b.alive), u8::from(b.active), b.hits_now(), b.damage,
                        sim::cities::city::health_level(b.hits_now(), b.damage),
                        u8::from(built.sim.capture_eligible(i)), g, u8::from(b.eject_pending),
                        b.under_attack, u8::from(b.damage_marked), b.city, b.pos.x, b.pos.y
                    );
                }
            }
        }
        if f == at - 1 {
            before = lines
                .iter()
                .map(|&i| our_line(&built.sim, &pieces, i))
                .collect();
        }
        if f == at {
            return Some(
                lines
                    .iter()
                    .zip(before)
                    .map(|(&i, b)| (b, our_line(&built.sim, &pieces, i), theirs.lines[i]))
                    .collect(),
            );
        }
        stream.apply(f as i32, &mut built);
        built.tick();
    }
    None
}

/// One record [`joint`] places: its key, where its ranges in the inner
/// line start there and in the outer line, and the change's first moment
/// inside it, `Σ rᵢ·dᵢ` mod 65521 as the signed residue (`rᵢ` the byte's
/// offset from the record's start in the inner line).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub key: Key,
    pub inner_at: usize,
    pub outer_at: usize,
    pub moment: i64,
}

/// **The joint solve**: two lines one of which (`inner`, the guys line)
/// is a run of each record's ranges inside the other (`outer`, the units
/// line), parted with the same `Δa`. Where theirs differs inside one
/// record's run alone, by the same bytes in both and with both lengths
/// kept, `Δb_outer − Δb_inner = (n_outer − n_inner − shift)·Δa`, `shift`
/// the run's offset from the inner line to the outer: the records that
/// satisfy it. `None` where the two `Δa` differ, or are 0.
pub fn joint(outer: &Line, t_outer: u32, inner: &Line, t_inner: u32) -> Option<Vec<Placed>> {
    let (so, si) = (solve(None, outer, t_outer), solve(None, inner, t_inner));
    if so.da != si.da || so.da == 0 {
        return None;
    }
    let (no, ni) = (outer.bytes() as i64, inner.bytes() as i64);
    let rhs = (so.db - si.db).rem_euclid(M);
    let mut starts_o: Vec<(Key, usize, &[Range])> = Vec::new();
    let mut pos = 0;
    let ro = records(outer);
    for (k, v) in &ro {
        starts_o.push((*k, pos, v));
        pos += v.iter().map(|r| r.bytes.len()).sum::<usize>();
    }
    let mut out = Vec::new();
    let mut pi = 0usize;
    for (k, v) in records(inner) {
        let len: usize = v.iter().map(|r| r.bytes.len()).sum();
        if let Some((_, po, w)) = starts_o.iter().find(|(ko, ..)| *ko == k)
            && let Some(j) =
                (0..=w.len().saturating_sub(v.len())).find(|&j| w[j..j + v.len()] == v[..])
        {
            let shift =
                (po + w[..j].iter().map(|r| r.bytes.len()).sum::<usize>()) as i64 - pi as i64;
            if ((no - ni - shift) * so.da).rem_euclid(M) == rhs {
                let m = ((ni - pi as i64) * si.da - si.db).rem_euclid(M);
                out.push(Placed {
                    key: k,
                    inner_at: pi,
                    outer_at: (pi as i64 + shift) as usize,
                    moment: if m > M / 2 { m - M } else { m },
                });
            }
        }
        pi += len;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Any recording's line solved against its take's hook** (item
    /// 4904): `RON_ADLER_SOLVE=<line>:<state>` with `RON_ADLER_SOLVE_RCX`
    /// (the file) and `RON_ADLER_SOLVE_TAKE` (its `RON_CHECKSUMS` take's
    /// `rontrace.log`), walked from `checksum::playback`'s own start and
    /// pump, so an orders' file's sums take names its leaf before a ranges
    /// take is booked (DECISIONS 167 §6). Nothing without the three.
    #[test]
    fn a_recording_s_line_solved_on_a_frame() {
        let (Ok(arg), Ok(rcx), Ok(take)) = (
            std::env::var("RON_ADLER_SOLVE"),
            std::env::var("RON_ADLER_SOLVE_RCX"),
            std::env::var("RON_ADLER_SOLVE_TAKE"),
        ) else {
            return;
        };
        let (name, at) = arg
            .split_once(':')
            .and_then(|(n, f)| Some((n, f.parse::<i64>().ok()?)))
            .expect("RON_ADLER_SOLVE=<line>:<state>");
        let i = line_index(name).expect("one of the twelve state lines");
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install");
            return;
        };
        let rec = crate::recgame::read(&rcx).expect("the recording parses");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let built = crate::checksum::playback::recording_start(&loaded, &rec);
        let stream = crate::input::Stream::pump(&rec);
        let bytes = crate::trace::Log::read(std::path::Path::new(&take)).expect("the take reads");
        let sets = crate::trace::checksums::complete_sets(&bytes, None).expect("the hook's sets");
        let cap = std::env::var("RON_ADLER_SOLVE_CAP")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(40);
        let walked = walk(built, stream, &sets, &[i], at).expect("the hook holds the frame");
        let (before, now, theirs) = &walked[0];
        eprintln!("SOLVE {name} on state {at} ({take} frame {})", at - 1);
        eprint!("{}", solve(Some(before), now, *theirs).report(cap));
        if let Some(o) = std::env::var("RON_ADLER_SOLVE_RECORD")
            .ok()
            .and_then(|v| v.parse::<i16>().ok())
        {
            for r in now.ranges.iter().filter(|r| r.record == o) {
                eprintln!("SOLVE record {o} on {name}: {} {:?}", r.field, r.bytes);
            }
        }
    }

    fn range(record: i16, field: &'static str, bytes: &[u8]) -> Range {
        Range {
            record,
            field,
            bytes: bytes.to_vec(),
        }
    }

    fn line(ranges: Vec<Range>) -> Line {
        Line {
            name: "units",
            ranges,
        }
    }

    /// Three records of two fields each, the second's `hp` the one a
    /// perturbation moves.
    fn ours() -> Line {
        line(vec![
            range(0, "x", &[10, 0]),
            range(0, "hp", &[100, 0]),
            range(1, "x", &[20, 1]),
            range(1, "hp", &[90, 0]),
            range(2, "x", &[30, 2]),
            range(2, "hp", &[80, 0]),
        ])
    }

    fn with(mut l: Line, k: usize, b: usize, v: u8) -> Line {
        l.ranges[k].bytes[b] = v;
        l
    }

    /// A one-byte change on theirs' side is named, at its byte, and no other
    /// byte fits.
    #[test]
    fn a_one_byte_change_is_named_at_its_byte() {
        let theirs = with(ours(), 3, 0, 87).adler();
        let s = solve(None, &ours(), theirs);
        // Byte 6 of 12 (weight 6) moved by −3.
        assert_eq!((s.da, s.db), (M - 3, M - 18));
        assert_eq!(
            s.one_byte,
            vec![ByteFit {
                range: 3,
                record: 1,
                field: "hp",
                byte: 0,
                ours: 90,
                theirs: 87
            }]
        );
    }

    /// **The solve can fail**: theirs perturbed by a second byte far from
    /// the first has no one-byte fit, and the agreeing sum has none at all.
    #[test]
    fn a_perturbed_side_has_no_one_byte_fit() {
        let two = with(with(ours(), 3, 0, 87), 0, 0, 12).adler();
        assert!(solve(None, &ours(), two).one_byte.is_empty());
        let same = solve(None, &ours(), ours().adler());
        assert_eq!(same.ours, same.theirs);
        assert!(same.one_byte.is_empty() && same.two_byte.is_empty());
    }

    /// A little-endian word moved across its byte boundary (300 → 250, the
    /// low byte up and the high down) is a two-byte fit at its field.
    #[test]
    fn a_word_across_its_byte_boundary_is_a_two_byte_fit() {
        let mut ours = ours();
        ours.ranges[3].bytes = vec![44, 1]; // 300
        let theirs = with(ours.clone(), 3, 0, 250);
        let theirs = with(theirs, 3, 1, 0).adler();
        let s = solve(None, &ours, theirs);
        assert!(s.one_byte.is_empty());
        assert!(
            s.two_byte.iter().any(
                |(a, b)| (a.range, a.byte, a.theirs, b.range, b.byte, b.theirs)
                    == (3, 0, 250, 3, 1, 0)
            ),
            "{:?}",
            s.two_byte
        );
    }

    /// A record ours added that theirs has not is a drop fit; one ours
    /// moved that theirs held still is a revert fit; one ours lost is
    /// restored where it stood.
    #[test]
    fn a_record_added_moved_or_lost_is_named() {
        let before = ours();
        // Added: record 3 at the tail.
        let mut now = ours();
        now.ranges.push(range(3, "x", &[40, 3]));
        let s = solve(Some(&before), &now, before.adler());
        assert_eq!(
            (s.new.clone(), s.drop_fits.clone()),
            (vec![(3, 0)], vec![(3, 0)])
        );
        // Moved: record 1's hp 90 → 85 on ours alone.
        let now = with(ours(), 3, 0, 85);
        let s = solve(Some(&before), &now, before.adler());
        assert_eq!(s.revert_fits, vec![(1, 0)]);
        assert_eq!(s.changed, vec![((1, 0), vec!["hp 90 -> 85".to_string()])]);
        // Lost: record 1 gone from ours, theirs keeps it in the middle.
        let mut now = ours();
        now.ranges.drain(2..4);
        let s = solve(Some(&before), &now, before.adler());
        assert_eq!(
            (s.gone.clone(), s.revert_fits.clone()),
            (vec![(1, 0)], vec![(1, 0)])
        );
        // Resized: record 2 loses its hp range; theirs keeps it.
        let mut now = ours();
        now.ranges.pop();
        let s = solve(Some(&before), &now, before.adler());
        assert_eq!(
            (s.resized.clone(), s.revert_fits.clone()),
            (vec![((2, 0), 4, 2)], vec![(2, 0)])
        );
        // A second leader's record of the same `o` is its own key.
        let mut before = ours();
        before.ranges.push(range(0, "x", &[50, 5]));
        let now = with(before.clone(), 6, 0, 51);
        let s = solve(Some(&before), &now, before.adler());
        assert_eq!(
            s.changed,
            vec![((0, 1), vec!["x 1330 -> 1331".to_string()])]
        );
        assert_eq!(s.revert_fits, vec![(0, 1)]);
        let before = ours();
        // Two ranges of two records moved on ours alone: no record revert
        // fits, the range pair does, and a perturbed theirs fits neither.
        let now = with(with(ours(), 1, 0, 101), 5, 1, 7);
        let s = solve(Some(&before), &now, before.adler());
        assert!(s.revert_fits.is_empty() && s.range_reverts.is_empty());
        assert_eq!(
            s.range_revert_pairs,
            vec![(((0, 0), 1, "hp"), ((2, 0), 1, "hp"))]
        );
        let s = solve(Some(&before), &now, with(ours(), 0, 0, 11).adler());
        assert!(s.range_revert_pairs.is_empty());
        // And a perturbed theirs fits none of them.
        let other = with(ours(), 1, 0, 99).adler();
        let s = solve(Some(&before), &now, other);
        assert!(s.revert_fits.is_empty() && s.drop_fits.is_empty());
    }

    /// **The joint solve places the record**: the inner line is each
    /// record's tail inside the outer; theirs moved two bytes of record
    /// 1's tail in both, and only record 1 satisfies the shift; theirs
    /// perturbed in the outer line alone places none.
    #[test]
    fn the_joint_solve_places_the_record_whose_run_both_lines_carry() {
        let outer = ours();
        let inner = line(vec![
            range(0, "hp", &[100, 0]),
            range(1, "hp", &[90, 0]),
            range(2, "hp", &[80, 0]),
        ]);
        let theirs_o = with(with(outer.clone(), 3, 0, 80), 3, 1, 1);
        let theirs_i = with(with(inner.clone(), 1, 0, 80), 1, 1, 1);
        let placed = joint(&outer, theirs_o.adler(), &inner, theirs_i.adler()).unwrap();
        assert_eq!(
            placed.iter().map(|p| p.key).collect::<Vec<_>>(),
            vec![(1, 0)]
        );
        // Δa = −10 + 1 = −9; the moment Σ r·d = 0·(−10) + 1·1 = 1.
        assert_eq!(
            (placed[0].inner_at, placed[0].outer_at, placed[0].moment),
            (2, 6, 1)
        );
        let theirs_o = with(with(outer.clone(), 1, 0, 91), 1, 1, 1);
        let p = joint(&outer, theirs_o.adler(), &inner, theirs_i.adler());
        assert!(
            p.as_ref().is_none_or(|v| v.iter().all(|p| p.key != (1, 0))),
            "{p:?}"
        );
    }
}
