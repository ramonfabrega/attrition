//! Physical files or explicitly named experimental archives. No auto-discovery,
//! but one: a dump past 2^31 bytes kept in pieces beside its name (`<name>`,
//! `<name>.1`, …; `tools/trace/split.py`, item 5034) is opened as one file.
use super::archive::Archive;
use crate::trace::ranges::{Pieces, piece};
use std::fs::{File, Metadata};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

pub(super) enum Source {
    Plain(File),
    Archive(Archive),
    /// The dump's pieces in order; the first keeps its name.
    Pieces(Pieces),
}
impl Source {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        if path.extension().is_some_and(|s| s == "rcap") {
            Ok(Self::Archive(Archive::open(path)?))
        } else if piece(path, 1).is_file() {
            Ok(Self::Pieces(Pieces::open(path)?))
        } else {
            Ok(Self::Plain(File::open(path)?))
        }
    }
    pub(super) fn metadata(&self) -> io::Result<Metadata> {
        match self {
            Self::Plain(f) => f.metadata(),
            Self::Archive(a) => a.file.metadata(),
            Self::Pieces(p) => p.first().metadata(),
        }
    }
    pub(super) fn length(&self) -> io::Result<u64> {
        match self {
            Self::Plain(f) => Ok(f.metadata()?.len()),
            Self::Archive(a) => Ok(a.length()),
            Self::Pieces(p) => Ok(p.len()),
        }
    }
}
impl Read for Source {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(f) => f.read(out),
            Self::Archive(a) => a.read(out),
            Self::Pieces(p) => p.read(out),
        }
    }
}
impl Seek for Source {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        match self {
            Self::Plain(f) => f.seek(from),
            Self::Archive(a) => a.seek(from),
            Self::Pieces(p) => p.seek(from),
        }
    }
}

/// **A dump opened by its path**, whole or in pieces (item 5097): the one
/// door every reader of a dump's bytes goes through, so a dump split by
/// `tools/trace/split.py --dumps` reads as the file it was. A reader that
/// opens the path itself reads the first piece, a gigabyte, as the whole
/// dump and says nothing: `diff::transfer`'s leaf test read 470,512 pairs
/// against 481,848 that way at the pass of 2026-12-06 (DECISIONS 177 §9).
/// [`crate::capture::readers`]' lister holds every other open to a reason.
pub struct Dump(Source);

impl Dump {
    /// The dump's length: every piece's.
    pub fn len(&self) -> io::Result<u64> {
        self.0.length()
    }

    /// Whether the dump holds no bytes, in any piece.
    pub fn is_empty(&self) -> io::Result<bool> {
        Ok(self.len()? == 0)
    }
}

impl Read for Dump {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.0.read(out)
    }
}

impl Seek for Dump {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.0.seek(from)
    }
}

/// Opens the dump at `path`: its pieces as one file when `<path>.1`
/// stands beside it, a `.rcap` archive decoded, the file otherwise.
pub fn open(path: impl AsRef<Path>) -> io::Result<Dump> {
    Source::open(path.as_ref()).map(Dump)
}

/// The dump's bytes, every piece's.
pub fn read_bytes(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    let mut dump = open(path)?;
    let mut out = Vec::with_capacity(dump.len()? as usize);
    dump.read_to_end(&mut out)?;
    Ok(out)
}

/// The dump's text, every piece's; a dump that is not UTF-8 is an error,
/// as `std::fs::read_to_string` makes it.
pub fn read_string(path: impl AsRef<Path>) -> io::Result<String> {
    String::from_utf8(read_bytes(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
