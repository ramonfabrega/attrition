//! The checksum hook's records (item 4214, step H): the original's fifteen
//! `check_all` lines and their `total`, every frame, from a `rontrace.log`
//! written by a `RON_CHECKSUMS` build of `tools/trace/`
//! (`tools/trace/checksums.h` has the hook and the fold).
//!
//! `CheckSums::check_all@00936560` runs on every turn and prints only
//! inside a dump window. The hook reads each line at the entry of
//! `SyncLogger::logToMemory<unsigned_long_&>@00463930`, where `check_all`
//! hands it, and writes a set whenever its frame or any of its sixteen
//! words differs from the last set written. A set's `frame` is the
//! tracer's: `Game::frame` at the last `Game::do_frame` entry, `-1`
//! before the first — so every set tagged `f` was taken after frame `f`'s
//! tick and its `end_frame`, and its `ordinal` 0 is the first `check_all`
//! after it (`docs/CHECKSUM.md` §24).

use super::records;

/// The record kind the hook writes (`tracer.c`'s `K_CSUM`).
pub const K_CSUM: u32 = 13;

/// One of `check_all`'s sets as the hook wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set {
    /// The tracer's frame: `Game::frame` at the last `do_frame` entry.
    pub frame: i64,
    /// The set's place among the frame's `check_all` calls, 0 the first.
    pub ordinal: u32,
    /// `check_all`'s return address into `process_turn`, at the image
    /// base [`super::IMAGE_BASE`]: which of its two calls made the set.
    pub caller: u32,
    /// The frame's `check_all` calls up to and including this one.
    pub calls: u32,
    /// The fifteen lines, in [`crate::checksum::CHECKSUM_LINES`]' order.
    pub lines: [u32; 15],
    /// `check_all`'s wrapping sum of the fifteen.
    pub total: u32,
}

/// The hook's attach-to-detach count: `(sets written, torn sets, whether
/// the stub passed esp)` — `I_CSUM` (INFO 35), written at detach. `None`
/// for a log that never detached or no `RON_CHECKSUMS` build wrote.
pub fn summary(log: &super::Log) -> Option<(u32, u32, bool)> {
    log.took("sums");
    let bytes: &[u8] = log;
    records(bytes)
        .rfind(|r| r[0] == 5 && r[1] == 35)
        .map(|r| (r[2], r[3], r[4] == 1))
}

/// A clean tracer shutdown ends with INFO I_DETACH after its checksum summary.
fn detached(bytes: &[u8]) -> bool {
    records(bytes).next_back().is_some_and(|r| r[..2] == [5, 7])
}

/// Step R's detach receipt: sets due, file capped, file opened.
pub(crate) fn ranges_summary(log: &super::Log) -> Option<(u32, bool, bool)> {
    log.took("sums");
    let bytes: &[u8] = log;
    records(bytes)
        .rfind(|r| r[0] == 5 && r[1] == 36)
        .map(|r| (r[2], r[5] != 0, r[6] == 1))
}

/// Every set the log holds, in log order. A set is four records, parts 0
/// to 3, written back to back from one call; a part out of order drops
/// the set it would have joined, so a set is whole or absent.
pub fn sets(log: &super::Log) -> Vec<Set> {
    log.took("sums");
    let bytes: &[u8] = log;
    let base = if bytes.len() >= 32 {
        u32::from_le_bytes(bytes[8..12].try_into().unwrap())
    } else {
        super::IMAGE_BASE
    };
    let mut out = Vec::new();
    let mut parts: Vec<[u32; 8]> = Vec::new();
    for r in records(bytes).filter(|r| r[0] == K_CSUM) {
        let part = r[1] & 0xff;
        if part as usize != parts.len() || parts.first().is_some_and(|p| p[1] >> 8 != r[1] >> 8) {
            parts.clear();
            if part != 0 {
                continue;
            }
        }
        parts.push(r);
        if parts.len() < 4 {
            continue;
        }
        let w: Vec<u32> = [
            &parts[0][3..7],
            &parts[1][2..7],
            &parts[2][2..7],
            &parts[3][2..3],
        ]
        .concat();
        let caller = parts[0][2];
        out.push(Set {
            frame: i64::from(parts[0][7] as i32),
            ordinal: parts[0][1] >> 8,
            caller: if caller == 0 {
                0
            } else {
                caller.wrapping_sub(base).wrapping_add(super::IMAGE_BASE)
            },
            calls: parts[3][4],
            lines: w.try_into().unwrap(),
            total: parts[3][3],
        });
        parts.clear();
    }
    out
}

/// Verify transport, detach and the checksum hook's count before using its sets
/// as an oracle. A capture receipt also fixes the inclusive native frame bounds.
pub(crate) fn complete_sets(log: &super::Log, last: Option<i32>) -> Result<Vec<Set>, String> {
    let frames = super::Trace::validated_frames(log).map_err(|e| e.to_string())?;
    let bytes: &[u8] = log;
    if let Some(last) = last
        && frames != Some((0, i64::from(last)))
    {
        return Err(format!(
            "capture receipt ends on {last}, trace frames {frames:?}"
        ));
    }
    if !detached(bytes) {
        return Err("incomplete checksum take: missing trace detach".into());
    }
    let trace_sets = sets(log);
    if summary(log) != Some((trace_sets.len() as u32, 0, true)) {
        return Err("incomplete checksum take".into());
    }
    if let Some(bad) = trace_sets
        .iter()
        .find(|s| s.total != s.lines.iter().copied().fold(0, u32::wrapping_add))
    {
        return Err(format!(
            "checksum set total disagrees at trace frame {} ordinal {}",
            bad.frame, bad.ordinal
        ));
    }
    Ok(trace_sets)
}

/// The first set of each frame, in frame order: the state at the end of
/// that frame's tick, before any package of the next turn.
pub fn per_frame(sets: &[Set]) -> std::collections::BTreeMap<i64, &Set> {
    let mut out = std::collections::BTreeMap::new();
    for s in sets {
        out.entry(s.frame).or_insert(s);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(kind: u32, a: u32, rest: [u32; 5], frame: i32) -> [u8; 32] {
        let words = [
            kind,
            a,
            rest[0],
            rest[1],
            rest[2],
            rest[3],
            rest[4],
            frame as u32,
        ];
        let mut out = [0u8; 32];
        for (i, w) in words.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        out
    }

    /// The four parts of one set, as `tracer.c`'s `on_hook` writes them.
    fn set(frame: i32, ordinal: u32, first: u32) -> Vec<[u8; 32]> {
        let v: Vec<u32> = (0..16).map(|i| first + i).collect();
        let o = ordinal << 8;
        vec![
            rec(K_CSUM, o, [0x0093_fb68, v[0], v[1], v[2], v[3]], frame),
            rec(K_CSUM, o | 1, [v[4], v[5], v[6], v[7], v[8]], frame),
            rec(K_CSUM, o | 2, [v[9], v[10], v[11], v[12], v[13]], frame),
            rec(K_CSUM, o | 3, [v[14], v[15], ordinal + 1, 0, 0], frame),
        ]
    }

    fn log(recs: impl IntoIterator<Item = [u8; 32]>) -> Vec<u8> {
        let mut out = rec(0x544E_4F52, 2, [0x0040_0000, 0x1000, 0, 0, 0], 0).to_vec();
        for r in recs {
            out.extend_from_slice(&r);
        }
        out
    }

    /// A set is read whole, in the line order the hook wrote it; a torn
    /// one is dropped; the per-frame fold keeps each frame's first.
    #[test]
    fn a_set_is_four_records_read_whole() {
        let mut recs = set(90, 0, 100);
        // A part 2 with no part 1 before it: the set it began is dropped.
        let torn = set(90, 1, 200);
        recs.extend([torn[0], torn[2], torn[3]]);
        recs.extend(set(90, 3, 300));
        recs.extend(set(91, 0, 400));
        recs.push(rec(5, 35, [3, 0, 1, 0, 0], 91));
        let bytes = log(recs);
        let got = sets(&crate::trace::Log::authored((bytes).to_vec()));
        assert_eq!(got.len(), 3, "{got:?}");
        assert_eq!(got[0].frame, 90);
        assert_eq!(got[0].lines[0], 100);
        assert_eq!(got[0].lines[14], 114);
        assert_eq!(got[0].total, 115);
        assert_eq!(got[0].caller, 0x0093_fb68);
        assert_eq!((got[1].ordinal, got[1].calls, got[1].lines[0]), (3, 4, 300));
        let first = per_frame(&got);
        assert_eq!(first[&90].lines[0], 100, "the frame's first set");
        assert_eq!(first[&91].lines[5], 405);
        assert_eq!(
            summary(&crate::trace::Log::authored((bytes).to_vec())),
            Some((3, 0, true))
        );
    }
    #[test]
    fn a_receipted_trace_requires_its_endpoint_checksum_and_detach() {
        let mut rows = set(-1, 0, 1);
        // The original's total is the wrapping sum of its fifteen lines.
        rows[3][12..16].copy_from_slice(&120u32.to_le_bytes());
        rows.extend([
            rec(2, 0, [0; 5], 0),
            rec(5, 35, [1, 0, 1, 0, 0], 0),
            rec(5, 7, [0; 5], 0),
        ]);
        let bytes = log(rows);
        assert_eq!(
            complete_sets(&crate::trace::Log::authored((bytes).to_vec()), Some(0))
                .unwrap()
                .len(),
            1
        );
        assert!(
            complete_sets(&crate::trace::Log::authored((bytes).to_vec()), Some(1))
                .unwrap_err()
                .contains("receipt")
        );
        assert!(
            complete_sets(
                &crate::trace::Log::authored((bytes[..bytes.len() - 1]).to_vec()),
                Some(0)
            )
            .is_err()
        );
        assert!(
            complete_sets(
                &crate::trace::Log::authored((bytes[..bytes.len() - 32]).to_vec()),
                Some(0)
            )
            .unwrap_err()
            .contains("detach")
        );
        let mut changed = bytes;
        changed[32 + 12] ^= 1;
        assert!(
            complete_sets(&crate::trace::Log::authored((changed).to_vec()), Some(0))
                .unwrap_err()
                .contains("total")
        );
    }
}
