//! Step R's record (item 4248, `docs/CHECKSUM.md` §25): every range the
//! original's checksum fold took on the open lines, on every frame of one
//! playback, from a `rontrace.ranges` written by a `RON_CHECKSUMS
//! RON_RANGES` build of `tools/trace/` (`tools/trace/ranges.h` has the hook
//! and the format; `tools/trace/ranges.py` is the same reader in Python).
//!
//! Per due `check_all` set — the same sets the checksum hook writes to
//! `rontrace.log` ([`super::checksums`]) — the set's sixteen words and, for
//! each line in the record's mask, every range `CheckSum::walk_function`
//! (and `check_groups`' zlib `adler32`) took, in fold order, with its call
//! site and its bytes as folded. A set is the original's memory on one
//! frame boundary, line by line, without a packet.
//!
//! The record is gigabytes and never enters the repo; it is opened by path
//! and read set by set. Past a gigabyte it is kept in pieces beside that
//! path ([`Pieces`]), which this reader opens as one.
//!
//! **A slice** (`rontrace.ranges.slice`, `tools/trace/slice.py`, item
//! 5036) is a record in the same format that keeps every set's header and
//! only the ranges its tests read: header word 4 is [`SLICE`], word 5 is 1
//! when the record it was cut from ended inside a set, and a set whose
//! ranges stayed in the record carries [`HEADER_ONLY`] and none. This
//! reader opens a slice as the record; [`Record::ranges`] refuses a set
//! the slice does not keep, so a test that asks a new set fails loud
//! rather than reading nothing.

use std::io::{Read, Seek, SeekFrom};

const MAGIC: u32 = 0x524e_4752;
const SET_MAGIC: u32 = 0x5445_5352;
const VERSION: u32 = 1;
/// A set whose ranges did not fit the hook's buffer carries none.
pub const OVER: u32 = 1;
/// Header word 4 of a slice ("SLCE"); a record writes 0 there.
const SLICE: u32 = 0x4543_4c53;
/// A slice's set whose ranges stayed in the record. A record never
/// writes it, and the reader takes it off [`RangeSet::flags`].
const HEADER_ONLY: u32 = 2;
const SET_WORDS: usize = 24;
const ENTRY_BYTES: usize = 16;

/// One due set's header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeSet {
    /// The tracer's frame, as a checksum set's ([`super::checksums::Set`]).
    pub frame: i64,
    /// The set's place among the frame's `check_all` calls.
    pub ordinal: u32,
    /// `check_all`'s return into `process_turn`, at [`super::IMAGE_BASE`].
    pub caller: u32,
    /// The frame's `check_all` calls up to and including this one.
    pub calls: u32,
    /// [`OVER`] when its ranges did not fit.
    pub flags: u32,
    /// The fifteen lines, in [`crate::checksum::CHECKSUM_LINES`]' order.
    pub lines: [u32; 15],
    /// `check_all`'s wrapping sum of the fifteen.
    pub total: u32,
    offset: u64,
    nranges: u32,
    nbytes: u32,
    /// False on a slice's set whose ranges stayed in the record.
    kept: bool,
}

/// One range the fold took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Range {
    /// `check_all`'s line index, 0 = units.
    pub line: u8,
    /// 0 = `CheckSum::walk_function`, 1 = `check_groups`' zlib `adler32`.
    pub via: u8,
    /// The fold's return address, at [`super::IMAGE_BASE`].
    pub site: u32,
    /// The range's address in the original's process.
    pub start: u32,
    pub bytes: Vec<u8>,
}

/// An open record: its header and every set's, indexed by one pass over
/// the headers.
pub struct Record {
    file: Pieces,
    base: u32,
    /// The path it was opened by: the lister's rows name it.
    path: std::path::PathBuf,
    /// The lines whose ranges the record keeps, a bit each.
    pub mask: u32,
    /// Every set's header, in the record's order: [`Record::sets`].
    sets: Vec<RangeSet>,
    /// The record ends inside a set (a take killed mid-write).
    pub truncated: bool,
}

/// Piece `k` of the record at `path`: the path itself, then `.1`, `.2`, ….
pub(crate) fn piece(path: &std::path::Path, k: usize) -> std::path::PathBuf {
    if k == 0 {
        return path.to_path_buf();
    }
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{k}"));
    name.into()
}

/// A record's bytes across its pieces. The archive is compressed in
/// place and the compressor takes no file of 2^31 bytes or more, so a
/// record past a gigabyte is kept as `rontrace.ranges`,
/// `rontrace.ranges.1`, … (`tools/trace/split.py`, DECISIONS 149 §1). The
/// pieces in order are the record; one file is one piece.
///
/// **A text dump past 2^31 bytes is kept the same way** (item 5034,
/// `tools/trace/split.py`), and [`crate::capture`]'s source opens it here:
/// the first piece keeps the dump's name, so a walker that lists names and
/// a reader of the head before the first `FRAME` read it unchanged.
pub(crate) struct Pieces {
    /// Each piece, the offset it starts at and its length.
    files: Vec<(std::fs::File, u64, u64)>,
    at: u64,
}

impl Pieces {
    pub(crate) fn open(path: &std::path::Path) -> std::io::Result<Pieces> {
        let mut files = Vec::new();
        let mut start = 0u64;
        for k in 0.. {
            let file = match std::fs::File::open(piece(path, k)) {
                Ok(file) => file,
                Err(e) if k > 0 && e.kind() == std::io::ErrorKind::NotFound => break,
                Err(e) => return Err(e),
            };
            let len = file.metadata()?.len();
            files.push((file, start, len));
            start += len;
        }
        Ok(Pieces { files, at: 0 })
    }

    /// The first piece: the file the path names, whose metadata keys the
    /// capture index's caches.
    pub(crate) fn first(&self) -> &std::fs::File {
        &self.files[0].0
    }

    pub(crate) fn len(&self) -> u64 {
        self.files.last().map_or(0, |(_, start, len)| start + len)
    }
}

impl Read for Pieces {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let at = self.at;
        let Some((file, start, len)) = self.files.iter_mut().find(|(_, s, l)| at < s + l) else {
            return Ok(0);
        };
        let n = buf.len().min((*start + *len - at) as usize);
        file.seek(SeekFrom::Start(at - *start))?;
        let got = file.read(&mut buf[..n])?;
        self.at += got as u64;
        Ok(got)
    }
}

impl Seek for Pieces {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        let at = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(d) => self.at.checked_add_signed(d),
            SeekFrom::End(d) => self.len().checked_add_signed(d),
        };
        self.at = at.ok_or_else(|| std::io::Error::other("a seek before the record's start"))?;
        Ok(self.at)
    }
}

fn words<const N: usize>(b: &[u8]) -> [u32; N] {
    std::array::from_fn(|i| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()))
}

impl Record {
    /// Opens a record and reads every set's header.
    pub fn open(path: &std::path::Path) -> std::io::Result<Record> {
        // A test opens a record the fixture audit has counted, or the
        // record reads as one no test asks for (item 5032).
        #[cfg(test)]
        assert!(
            crate::testenv::asked(path),
            "{} opened past `testenv::experiment`: the fixture audit cannot see this reader",
            path.display()
        );
        let mut file = Pieces::open(path)?;
        let size = file.len();
        let mut head = [0u8; 32];
        file.read_exact(&mut head)?;
        let h: [u32; 8] = words(&head);
        if h[0] != MAGIC || h[1] != VERSION {
            return Err(std::io::Error::other(format!(
                "{}: not a step R record (magic {:#x}, version {})",
                path.display(),
                h[0],
                h[1]
            )));
        }
        let (base, mask) = (h[2], h[3]);
        let slice = h[4] == SLICE;
        let mut sets = Vec::new();
        let mut at = 32u64;
        let mut truncated = slice && h[5] != 0;
        let mut raw = [0u8; SET_WORDS * 4];
        while at + raw.len() as u64 <= size {
            file.seek(SeekFrom::Start(at))?;
            file.read_exact(&mut raw)?;
            let w: [u32; SET_WORDS] = words(&raw);
            if w[0] != SET_MAGIC {
                return Err(std::io::Error::other(format!(
                    "{}: no set at offset {at}",
                    path.display()
                )));
            }
            let (nranges, nbytes) = (w[6], w[7]);
            let len = raw.len() as u64
                + u64::from(nranges) * ENTRY_BYTES as u64
                + u64::from(nbytes)
                + u64::from((4 - (nbytes & 3)) & 3);
            if at + len > size {
                truncated = true;
                break;
            }
            let kept = !(slice && w[5] & HEADER_ONLY != 0);
            sets.push(RangeSet {
                frame: i64::from(w[1] as i32),
                ordinal: w[2],
                caller: w[3].wrapping_sub(base).wrapping_add(super::IMAGE_BASE),
                calls: w[4],
                flags: if slice { w[5] & !HEADER_ONLY } else { w[5] },
                lines: std::array::from_fn(|i| w[8 + i]),
                total: w[23],
                offset: at,
                nranges,
                nbytes,
                kept,
            });
            at += len;
        }
        truncated |= at < size;
        Ok(Record {
            file,
            base,
            path: path.to_path_buf(),
            mask,
            sets,
            truncated,
        })
    }

    /// Whether the record keeps line `i`'s ranges.
    pub fn keeps(&self, i: usize) -> bool {
        i < 32 && (self.mask >> i) & 1 == 1
    }

    /// Every set's header, in the record's order. **A wide reader**: under
    /// test it writes the lister's `headers` row (item 5036), since a
    /// slice of the record must then keep every header.
    pub fn sets(&self) -> &[RangeSet] {
        #[cfg(test)]
        crate::testenv::set_row("headers", &self.path, None);
        &self.sets
    }

    /// The first set of trace frame `frame`, as §24.1 pairs a set with a
    /// packet: logger frame `frame + 1`, our `sim.frame == frame + 1`.
    pub fn first_of(&self, frame: i64) -> Option<&RangeSet> {
        let i = self.sets.partition_point(|s| s.frame < frame);
        let found = self.sets.get(i).filter(|s| s.frame == frame);
        #[cfg(test)]
        crate::testenv::set_row("first", &self.path, found.map(|_| i));
        found
    }

    /// The path the record was opened by.
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// `set`'s place in this record, by its offset.
    #[cfg(test)]
    fn index_of(&self, set: &RangeSet) -> Option<usize> {
        self.sets
            .binary_search_by_key(&set.offset, |s| s.offset)
            .ok()
    }

    /// A set's ranges, in fold order. Under test it writes the lister's
    /// `body` row for the set (item 5036): a slice keeps that set's ranges.
    pub fn ranges(&mut self, set: &RangeSet) -> std::io::Result<Vec<Range>> {
        #[cfg(test)]
        crate::testenv::set_row("body", &self.path, self.index_of(set));
        if !set.kept {
            return Err(std::io::Error::other(format!(
                "{}: the slice keeps trace frame {} ordinal {} as its header only; \
                 thaw the record and re-slice it (tools/trace/slice.py, item 5036)",
                self.path.display(),
                set.frame,
                set.ordinal
            )));
        }
        self.file
            .seek(SeekFrom::Start(set.offset + (SET_WORDS * 4) as u64))?;
        let mut ents = vec![0u8; set.nranges as usize * ENTRY_BYTES];
        self.file.read_exact(&mut ents)?;
        let mut data = vec![0u8; set.nbytes as usize];
        self.file.read_exact(&mut data)?;
        let mut out = Vec::with_capacity(set.nranges as usize);
        let mut k = 0usize;
        for e in ents.as_chunks::<ENTRY_BYTES>().0 {
            let w: [u32; 4] = words(e);
            let n = w[3] as usize;
            let Some(bytes) = data.get(k..k + n) else {
                return Err(std::io::Error::other("a set's ranges run past its bytes"));
            };
            out.push(Range {
                line: e[0],
                via: e[1],
                site: w[1].wrapping_sub(self.base).wrapping_add(super::IMAGE_BASE),
                start: w[2],
                bytes: bytes.to_vec(),
            });
            k += n;
        }
        if k != data.len() {
            return Err(std::io::Error::other(
                "range lengths do not cover the set's bytes",
            ));
        }
        Ok(out)
    }

    /// Reads `set`'s ranges into caller-owned reusable buffers, grouping
    /// `(site, byte_range)` slices by `check_all` line index (`0..15`) with
    /// zero per-range heap allocations. Fires the same `body` fixture-audit
    /// row and validation checks as [`Record::ranges`].
    pub fn ranges_by_line(
        &mut self,
        set: &RangeSet,
        ents: &mut Vec<u8>,
        data: &mut Vec<u8>,
        by_line: &mut [Vec<(u32, std::ops::Range<usize>)>; 15],
    ) -> std::io::Result<()> {
        #[cfg(test)]
        crate::testenv::set_row("body", &self.path, self.index_of(set));
        if !set.kept {
            return Err(std::io::Error::other(format!(
                "{}: the slice keeps trace frame {} ordinal {} as its header only; \
                 thaw the record and re-slice it (tools/trace/slice.py, item 5036)",
                self.path.display(),
                set.frame,
                set.ordinal
            )));
        }
        self.file
            .seek(SeekFrom::Start(set.offset + (SET_WORDS * 4) as u64))?;
        ents.resize(set.nranges as usize * ENTRY_BYTES, 0);
        self.file.read_exact(ents)?;
        data.resize(set.nbytes as usize, 0);
        self.file.read_exact(data)?;
        for bucket in by_line.iter_mut() {
            bucket.clear();
        }
        let mut k = 0usize;
        for e in ents.as_chunks::<ENTRY_BYTES>().0 {
            let w: [u32; 4] = words(e);
            let n = w[3] as usize;
            if k + n > data.len() {
                return Err(std::io::Error::other("a set's ranges run past its bytes"));
            }
            // A line past the fifteen is a corrupt or foreign record, and
            // it stops the walk as it did when the reader indexed the
            // lines' table with it (the pass of 2026-12-17): dropped, the
            // range's bytes would be compared by nothing.
            let line = e[0] as usize;
            if line >= by_line.len() {
                return Err(std::io::Error::other(format!(
                    "a range names line {line}, past the {} lines",
                    by_line.len()
                )));
            }
            let site = w[1].wrapping_sub(self.base).wrapping_add(super::IMAGE_BASE);
            by_line[line].push((site, k..k + n));
            k += n;
        }
        if k != data.len() {
            return Err(std::io::Error::other(
                "range lengths do not cover the set's bytes",
            ));
        }
        Ok(())
    }
}

/// Adler-32 over a line's ranges, as the fold sums them.
pub fn adler(ranges: &[Range], line: u8) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for r in ranges.iter().filter(|r| r.line == line) {
        for &x in &r.bytes {
            a = (a + u32::from(x)) % 65521;
            b = (b + a) % 65521;
        }
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push(out: &mut Vec<u8>, w: &[u32]) {
        for x in w {
            out.extend_from_slice(&x.to_le_bytes());
        }
    }

    /// A record as `ranges.h` writes one: base 0x500000, two sets.
    fn record(cut: usize) -> std::path::PathBuf {
        let mut b = Vec::new();
        push(&mut b, &[MAGIC, VERSION, 0x50_0000, 0xff, 0, 0, 0, 0]);
        for (frame, ord, data) in [(-1i32, 0u32, &b"abc"[..]), (0, 0, &b"wxyz"[..])] {
            let mut lines = [1u32; 16];
            let fold = vec![Range {
                line: 5,
                via: 0,
                site: 0,
                start: 0,
                bytes: data.to_vec(),
            }];
            lines[5] = adler(&fold, 5);
            push(
                &mut b,
                &[
                    SET_MAGIC,
                    frame as u32,
                    ord,
                    0x53_fb68,
                    1,
                    0,
                    1,
                    data.len() as u32,
                ],
            );
            push(&mut b, &lines);
            b.extend_from_slice(&[5, 0, 0, 0]);
            push(&mut b, &[0x80_8419, 0x1234, data.len() as u32]);
            b.extend_from_slice(data);
            b.resize(b.len() + ((4 - (data.len() & 3)) & 3), 0);
        }
        b.truncate(b.len() - cut);
        // One name a call: the tests run at once, and each removes its own.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("ranges-{}-{cut}-{n}.bin", std::process::id()));
        std::fs::write(&p, &b).unwrap();
        p
    }

    #[test]
    fn a_record_reads_back_set_by_set() {
        let p = record(0);
        let mut r = Record::open(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        assert!(!r.truncated);
        assert_eq!(r.sets().len(), 2);
        assert!(r.keeps(7) && !r.keeps(8));
        let s = r.first_of(0).unwrap().clone();
        assert_eq!((s.frame, s.ordinal, s.caller), (0, 0, 0x43_fb68));
        let got = r.ranges(&s).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(
            (got[0].line, got[0].site, got[0].start),
            (5, 0x70_8419, 0x1234)
        );
        assert_eq!(got[0].bytes, b"wxyz");
        assert_eq!(
            adler(&got, 5),
            s.lines[5],
            "the ranges sum to the set's word"
        );
        assert!(r.first_of(1).is_none());
        let s = r.first_of(-1).unwrap().clone();
        assert_eq!(r.ranges(&s).unwrap()[0].bytes, b"abc");
    }

    /// A record past a gigabyte is kept in pieces (`tools/trace/split.py`),
    /// and the pieces in order are the record: 264 bytes at 100 a piece
    /// puts each cut inside a set's header.
    #[test]
    fn a_record_in_pieces_reads_as_the_whole_one() {
        let p = record(0);
        let bytes = std::fs::read(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        let whole = p.with_extension("pieces");
        let names: Vec<std::path::PathBuf> = (0..3).map(|k| piece(&whole, k)).collect();
        for (name, part) in names.iter().zip(bytes.chunks(100)) {
            std::fs::write(name, part).unwrap();
        }
        let r = Record::open(&whole);
        let got = r.and_then(|mut r| {
            let sets = r.sets().to_vec();
            let bodies: Vec<_> = sets.iter().map(|s| r.ranges(s)).collect::<Result<_, _>>()?;
            Ok((r.truncated, sets.len(), bodies))
        });
        for name in &names {
            let _ = std::fs::remove_file(name);
        }
        let (truncated, sets, bodies) = got.unwrap();
        assert!(!truncated, "the last piece ends the record");
        assert_eq!(sets, 2);
        assert_eq!(bodies[0][0].bytes, b"abc");
        assert_eq!(bodies[1][0].bytes, b"wxyz");
    }

    /// **The lister** (item 5036): `first_of` names the set it found,
    /// `ranges` the set it read, and `sets` the whole headers, each a row
    /// naming the record — what `tools/trace/slice.py` keeps.
    #[test]
    fn a_record_s_readers_write_the_lister_s_rows() {
        let p = record(0);
        let (_, rows) = crate::testenv::set_rows(|| {
            let mut r = Record::open(&p).unwrap();
            let s = r.first_of(0).unwrap().clone();
            r.ranges(&s).unwrap();
            assert!(r.first_of(7).is_none());
            assert_eq!(r.sets().len(), 2);
        });
        let _ = std::fs::remove_file(&p);
        let named: Vec<(String, String)> = rows
            .iter()
            .map(|row| {
                let cells: Vec<&str> = row.trim_end().split('\t').collect();
                assert_eq!(cells.len(), 4, "{row}");
                (cells[0].to_owned(), cells[2].to_owned())
            })
            .collect();
        let want = [
            ("first", "1"),
            ("body", "1"),
            ("first", "-"),
            ("headers", "-"),
        ];
        assert_eq!(
            named,
            want.map(|(k, i)| (k.to_owned(), i.to_owned())).to_vec()
        );
        let path: String = p
            .to_string_lossy()
            .bytes()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert!(
            rows.iter()
                .all(|row| row.split('\t').nth(1) == Some(&path[..]))
        );
    }

    /// **A slice** (item 5036): `slice.py` keeps every header and the
    /// sets the lister named. Its sets are the record's for `first_of` and
    /// `sets`, a kept set's ranges are the record's, and a header-only
    /// set's refuse to read, naming the frame.
    #[test]
    fn a_slice_reads_as_its_record_and_refuses_a_set_it_left() {
        let p = record(0);
        let whole = std::fs::read(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        // Set 0 is 96 + 16 + 4 bytes ("abc" padded), at offset 32; keep set 1.
        let mut b = whole[..32].to_vec();
        b[16..24].copy_from_slice(&[0x53, 0x4c, 0x43, 0x45, 0, 0, 0, 0]);
        let mut first = whole[32..32 + 96].to_vec();
        first[20] |= HEADER_ONLY as u8;
        first[24..32].fill(0);
        b.extend_from_slice(&first);
        b.extend_from_slice(&whole[32 + 116..]);
        let s = std::env::temp_dir().join(format!("ranges-{}-slice.bin", std::process::id()));
        std::fs::write(&s, &b).unwrap();
        let got = Record::open(&s).map(|mut r| {
            let sets = r.sets().to_vec();
            let left = r.first_of(-1).cloned().map(|x| r.ranges(&x).map(|_| ()));
            let kept = r.first_of(0).cloned().map(|x| r.ranges(&x));
            (r.truncated, sets, left, kept)
        });
        let _ = std::fs::remove_file(&s);
        let (truncated, sets, left, kept) = got.unwrap();
        assert!(!truncated);
        assert_eq!(sets.len(), 2, "every header");
        assert_eq!(sets[0].flags, 0, "HEADER_ONLY is taken off the flags");
        assert_eq!((sets[0].frame, sets[1].frame), (-1, 0));
        let err = left.unwrap().unwrap_err().to_string();
        assert!(
            err.contains("trace frame -1") && err.contains("header only"),
            "{err}"
        );
        assert_eq!(kept.unwrap().unwrap()[0].bytes, b"wxyz");
    }

    #[test]
    fn a_record_cut_inside_a_set_says_so() {
        let p = record(3);
        let r = Record::open(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        assert!(r.truncated);
        assert_eq!(r.sets().len(), 1, "the whole set before the cut is read");
    }

    #[test]
    fn ranges_by_line_matches_ranges_and_refuses_header_only_slice() {
        let p = record(0);
        let whole = crate::capture::read_bytes(&p).unwrap();
        let mut r = Record::open(&p).unwrap();
        let sets = r.sets().to_vec();
        let mut ents = Vec::new();
        let mut data = Vec::new();
        let mut by_line: [Vec<(u32, std::ops::Range<usize>)>; 15] = Default::default();
        for s in &sets {
            let expected = r.ranges(s).unwrap();
            r.ranges_by_line(s, &mut ents, &mut data, &mut by_line)
                .unwrap();
            let mut got = Vec::new();
            for (line, bucket) in by_line.iter().enumerate() {
                for (site, span) in bucket {
                    got.push((line as u8, *site, data[span.clone()].to_vec()));
                }
            }
            let want: Vec<(u8, u32, Vec<u8>)> = expected
                .iter()
                .map(|x| (x.line, x.site, x.bytes.clone()))
                .collect();
            assert_eq!(
                got, want,
                "ranges_by_line matches ranges on frame {}",
                s.frame
            );
        }
        let _ = std::fs::remove_file(&p);

        // A range whose line byte is past the fifteen stops the read. The
        // first set's one entry stands after the file's header (32 bytes),
        // the set's eight words and its sixteen sums.
        let mut foreign = whole.clone();
        assert_eq!(foreign[32 + 96], 5, "the fixture's entry names line 5");
        foreign[32 + 96] = 15;
        let f =
            std::env::temp_dir().join(format!("ranges-{}-byline-foreign.bin", std::process::id()));
        std::fs::write(&f, &foreign).unwrap();
        let mut fr = Record::open(&f).unwrap();
        let f0 = fr.first_of(-1).cloned().unwrap();
        let err = fr
            .ranges_by_line(&f0, &mut ents, &mut data, &mut by_line)
            .unwrap_err()
            .to_string();
        let _ = std::fs::remove_file(&f);
        assert!(err.contains("names line 15"), "{err}");

        // Header-only slice set must fail just like `ranges()`.
        let mut b = whole[..32].to_vec();
        b[16..24].copy_from_slice(&[0x53, 0x4c, 0x43, 0x45, 0, 0, 0, 0]);
        let mut first = whole[32..32 + 96].to_vec();
        first[20] |= HEADER_ONLY as u8;
        first[24..32].fill(0);
        b.extend_from_slice(&first);
        b.extend_from_slice(&whole[32 + 116..]);
        let s =
            std::env::temp_dir().join(format!("ranges-{}-byline-slice.bin", std::process::id()));
        std::fs::write(&s, &b).unwrap();
        let mut sr = Record::open(&s).unwrap();
        let s0 = sr.first_of(-1).cloned().unwrap();
        let err = sr
            .ranges_by_line(&s0, &mut ents, &mut data, &mut by_line)
            .unwrap_err()
            .to_string();
        let _ = std::fs::remove_file(&s);
        assert!(err.contains("header only"), "{err}");
    }
}
