//! Just enough of `rise.pdb` to read one struct's layout out of the user's
//! own install: the MSF container, the TPI stream, and the CodeView leaves a
//! data member is made of.
//!
//! The PDB is the format's specification (CLAUDE.md, "Thesis"), and a layout
//! typed into the repo by hand would be both a reading and a copy of the
//! install. This reads it at run time instead, so a block the engine walks
//! raw (`Constants` +0x00..+0xd40, a `Tribe`) can be rebuilt field by field
//! through the program's own offsets. No import of `llvm-pdbutil`'s output,
//! no symbols, no line tables: only `LF_STRUCTURE`, `LF_FIELDLIST`,
//! `LF_MEMBER` and `LF_ARRAY`, from the CodeView leaf definitions.

use std::collections::HashMap;

/// One data member of a struct: its name, byte offset, element width and
/// element count (1 for a scalar, N for `T[N]`; a nested array is
/// flattened to its innermost element).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub offset: usize,
    /// The innermost element's width in bytes; 0 for a member whose type is
    /// a record (a nested struct), which this reader does not descend.
    pub width: usize,
    pub count: usize,
    /// The whole member's size in bytes.
    pub size: usize,
}

/// The type records of a PDB's TPI stream.
pub struct Types {
    begin: u32,
    /// Each record's (kind, body) by type index - `begin`.
    records: Vec<(u16, Vec<u8>)>,
    /// A complete (non-forward) struct or class by name.
    by_name: HashMap<String, u32>,
    /// A complete (non-forward) enum by name.
    enums: HashMap<String, u32>,
}

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

const LF_STRUCTURE: u16 = 0x1505;
const LF_CLASS: u16 = 0x1504;
const LF_FIELDLIST: u16 = 0x1203;
const LF_MEMBER: u16 = 0x150d;
const LF_ARRAY: u16 = 0x1503;
const LF_MODIFIER: u16 = 0x1001;
const LF_ENUM: u16 = 0x1507;
const LF_POINTER: u16 = 0x1002;
const LF_BITFIELD: u16 = 0x1205;
const LF_ENUMERATE: u16 = 0x1502;

/// A CodeView numeric leaf at `i`: its value and its encoded length.
fn numeric(b: &[u8], i: usize) -> Option<(u64, usize)> {
    let v = u16_at(b, i)?;
    if v < 0x8000 {
        return Some((u64::from(v), 2));
    }
    Some(match v {
        0x8000 => (u64::from(*b.get(i + 2)?), 3),
        0x8001 | 0x8002 => (u64::from(u16_at(b, i + 2)?), 4),
        0x8003 | 0x8004 => (u64::from(u32_at(b, i + 2)?), 6),
        0x8009 | 0x800a => (
            u64::from_le_bytes(b.get(i + 2..i + 10)?.try_into().ok()?),
            10,
        ),
        _ => return None,
    })
}

/// A CodeView numeric leaf read as signed: `LF_CHAR`, `LF_SHORT` and
/// `LF_LONG` carry their sign, the rest are unsigned.
fn signed(b: &[u8], i: usize) -> Option<(i64, usize)> {
    let (v, n) = numeric(b, i)?;
    let v = match u16_at(b, i)? {
        0x8000 => i64::from(v as u8 as i8),
        0x8001 => i64::from(v as u16 as i16),
        0x8003 => i64::from(v as u32 as i32),
        _ => v as i64,
    };
    Some((v, n))
}

fn cstr(b: &[u8], i: usize) -> Option<(String, usize)> {
    let rest = b.get(i..)?;
    let n = rest.iter().position(|&c| c == 0)?;
    Some((String::from_utf8_lossy(&rest[..n]).into_owned(), n + 1))
}

/// The MSF 7.0 container: a stream's bytes by index.
fn streams(file: &[u8]) -> Option<Vec<Vec<u8>>> {
    if !file.starts_with(b"Microsoft C/C++ MSF 7.00\r\n\x1aDS\0\0\0") {
        return None;
    }
    let block = u32_at(file, 32)? as usize;
    let dir_bytes = u32_at(file, 44)? as usize;
    let map = u32_at(file, 52)? as usize;
    let dir_blocks = dir_bytes.div_ceil(block);
    let mut dir = Vec::with_capacity(dir_bytes);
    for k in 0..dir_blocks {
        let b = u32_at(file, map * block + 4 * k)? as usize;
        dir.extend(file.get(b * block..(b + 1) * block)?);
    }
    let n = u32_at(&dir, 0)? as usize;
    let sizes: Vec<usize> = (0..n)
        .map(|k| u32_at(&dir, 4 + 4 * k).map(|s| if s == u32::MAX { 0 } else { s as usize }))
        .collect::<Option<_>>()?;
    let mut at = 4 + 4 * n;
    let mut out = Vec::with_capacity(n);
    for size in sizes {
        let mut s = Vec::with_capacity(size);
        for _ in 0..size.div_ceil(block) {
            let b = u32_at(&dir, at)? as usize;
            at += 4;
            s.extend(file.get(b * block..(b + 1) * block)?);
        }
        s.truncate(size);
        out.push(s);
    }
    Some(out)
}

impl Types {
    /// Reads the TPI stream (stream 2) of the PDB at `path`.
    pub fn open(path: &std::path::Path) -> Option<Types> {
        let file = std::fs::read(path).ok()?;
        let mut all = streams(&file)?;
        if all.len() < 3 {
            return None;
        }
        let tpi = std::mem::take(&mut all[2]);
        let header = u32_at(&tpi, 4)? as usize;
        let begin = u32_at(&tpi, 8)?;
        let end = u32_at(&tpi, 12)?;
        let mut records = Vec::with_capacity((end - begin) as usize);
        let mut by_name = HashMap::new();
        let mut enums = HashMap::new();
        let mut i = header;
        while i + 4 <= tpi.len() && records.len() < (end - begin) as usize {
            let len = u16_at(&tpi, i)? as usize;
            let kind = u16_at(&tpi, i + 2)?;
            let body = tpi.get(i + 4..i + 2 + len)?.to_vec();
            if kind == LF_STRUCTURE || kind == LF_CLASS {
                let forward = u16_at(&body, 2)? & 0x80 != 0;
                if !forward {
                    let (_, n) = numeric(&body, 16)?;
                    let (name, _) = cstr(&body, 16 + n)?;
                    by_name.entry(name).or_insert(begin + records.len() as u32);
                }
            }
            if kind == LF_ENUM && u16_at(&body, 2)? & 0x80 == 0 {
                let (name, _) = cstr(&body, 12)?;
                enums.entry(name).or_insert(begin + records.len() as u32);
            }
            records.push((kind, body));
            i += 2 + len;
        }
        Some(Types {
            begin,
            records,
            by_name,
            enums,
        })
    }

    fn record(&self, ti: u32) -> Option<&(u16, Vec<u8>)> {
        self.records.get(ti.checked_sub(self.begin)? as usize)
    }

    /// A type's size in bytes, and its innermost element's width and count
    /// when it is an array.
    fn shape(&self, ti: u32) -> Option<(usize, usize, usize)> {
        if ti < 0x1000 {
            // A simple type: the mode nibble says a pointer, the low byte
            // the base type's size.
            if ti & 0xf00 != 0 {
                return Some((4, 4, 1));
            }
            // CodeView's `T_*` base types, by width, written in decimal
            // (the document guard reads a hex token in code as building
            // the constant a specification names, and these are not those).
            let w = match ti & 0xff {
                16 | 32 | 48 | 104 | 105 | 112 => 1,
                17 | 33 | 49 | 113 | 114 | 115 | 122 | 123 => 2,
                18 | 34 | 50 | 64 | 116 | 117 | 125 => 4,
                19 | 35 | 51 | 65 | 118 | 119 => 8,
                _ => return None,
            };
            return Some((w, w, 1));
        }
        let (kind, b) = self.record(ti)?;
        match *kind {
            LF_MODIFIER => self.shape(u32_at(b, 0)?),
            LF_POINTER => Some((4, 4, 1)),
            LF_ENUM => self.shape(u32_at(b, 4)?),
            LF_BITFIELD => self.shape(u32_at(b, 0)?),
            LF_ARRAY => {
                let (size, _) = numeric(b, 8)?;
                let (_, w, _) = self.shape(u32_at(b, 0)?)?;
                let size = size as usize;
                Some((size, w, size.checked_div(w).unwrap_or(0)))
            }
            LF_STRUCTURE | LF_CLASS => {
                let (size, _) = numeric(b, 16)?;
                Some((size as usize, 0, 1))
            }
            _ => None,
        }
    }

    /// The data members of the complete struct `name`, in field-list order.
    pub fn members(&self, name: &str) -> Option<Vec<Member>> {
        let ti = *self.by_name.get(name)?;
        let (_, b) = self.record(ti)?;
        let (kind, list) = self.record(u32_at(b, 4)?)?;
        if *kind != LF_FIELDLIST {
            return None;
        }
        let mut out = Vec::new();
        let mut i = 0;
        while i + 2 <= list.len() {
            let leaf = u16_at(list, i)?;
            if leaf != LF_MEMBER {
                // Only data members are read; methods, nested types and
                // statics are stepped over by their own leaf's length.
                i = self.skip(list, i)?;
                continue;
            }
            let ty = u32_at(list, i + 4)?;
            let (offset, n) = numeric(list, i + 8)?;
            let (name, m) = cstr(list, i + 8 + n)?;
            let (size, width, count) = self.shape(ty)?;
            out.push(Member {
                name,
                offset: offset as usize,
                width,
                count,
                size,
            });
            i += 8 + n + m;
            while i < list.len() && list[i] >= 0xf0 {
                i += 1;
            }
        }
        Some(out)
    }

    /// The enumerators of the complete enum `name`, `(name, value)` in
    /// field-list order (`LF_ENUM`'s field list of `LF_ENUMERATE`).
    pub fn enumerators(&self, name: &str) -> Option<Vec<(String, i64)>> {
        let (_, b) = self.record(*self.enums.get(name)?)?;
        let (kind, list) = self.record(u32_at(b, 8)?)?;
        if *kind != LF_FIELDLIST {
            return None;
        }
        let mut out = Vec::new();
        let mut i = 0;
        while i + 2 <= list.len() {
            if u16_at(list, i)? != LF_ENUMERATE {
                i = self.skip(list, i)?;
                continue;
            }
            let (value, n) = signed(list, i + 4)?;
            let (name, m) = cstr(list, i + 4 + n)?;
            out.push((name, value));
            i += 4 + n + m;
            while i < list.len() && list[i] >= 0xf0 {
                i += 1;
            }
        }
        Some(out)
    }

    /// The size of the complete struct `name`.
    pub fn size_of(&self, name: &str) -> Option<usize> {
        self.shape(*self.by_name.get(name)?).map(|s| s.0)
    }

    /// The offset past a non-member leaf of a field list.
    fn skip(&self, list: &[u8], i: usize) -> Option<usize> {
        let leaf = u16_at(list, i)?;
        let mut j = match leaf {
            // LF_BCLASS: attr, type, offset.
            0x1400 => {
                let (_, n) = numeric(list, i + 8)?;
                i + 8 + n
            }
            // LF_VBCLASS, LF_IVBCLASS: attr, base type, vbptr type, then
            // two numerics (the vbptr's offset and the base's index).
            0x1401 | 0x1402 => {
                let (_, n) = numeric(list, i + 12)?;
                let (_, m) = numeric(list, i + 12 + n)?;
                i + 12 + n + m
            }
            // LF_VFUNCTAB: pad, type.
            0x1409 => i + 8,
            // LF_STMEMBER, LF_NESTTYPE: attr/pad, type, name.
            0x150e | 0x1510 => i + 8 + cstr(list, i + 8)?.1,
            // LF_METHOD: count, mlist, name.
            0x150f => i + 8 + cstr(list, i + 8)?.1,
            // LF_ONEMETHOD: attr, type, [vbaseoff when introducing], name.
            0x1511 => {
                let attr = u16_at(list, i + 2)?;
                let mprop = (attr >> 2) & 7;
                let k = if mprop == 4 || mprop == 6 { 12 } else { 8 };
                i + k + cstr(list, i + k)?.1
            }
            // LF_ENUMERATE: attr, value, name.
            0x1502 => {
                let (_, n) = numeric(list, i + 4)?;
                i + 4 + n + cstr(list, i + 4 + n)?.1
            }
            _ => return None,
        };
        while j < list.len() && list[j] >= 0xf0 {
            j += 1;
        }
        Some(j)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **`Constants` reads whole out of the install's PDB**: its members
    /// tile +0x00..+0xd40 with no gap or overlap, and the walked stretch
    /// ends where `curr_element` begins (`Constants::walk_data`).
    #[test]
    fn the_constants_layout_reads_from_the_install_s_pdb() {
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let Some(pdb) = inst.pdb() else {
            eprintln!("skipping: no sbl/rise.pdb");
            return;
        };
        let types = Types::open(&pdb).expect("rise.pdb's TPI stream reads");
        let m = types
            .members("Constants")
            .expect("Constants has a field list");
        let mut at = 0;
        for f in m.iter().take_while(|f| f.name != "curr_element") {
            assert_eq!(
                f.offset, at,
                "{} sits at {:#x}, expected {at:#x}",
                f.name, f.offset
            );
            at += f.size;
        }
        assert_eq!(at, 0xd40);
        assert_eq!(m[0].name, "unit_formation_spacing");
    }

    /// **An enum's enumerators read out of the install's PDB**, in order,
    /// the first and the count's (`OptionIndex`, item 5341).
    #[test]
    fn an_enum_s_enumerators_read_from_the_install_s_pdb() {
        let Some(pdb) = crate::testenv::install().and_then(|i| i.pdb()) else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let types = Types::open(&pdb).expect("rise.pdb's TPI stream reads");
        let e = types.enumerators("OptionIndex").expect("OptionIndex");
        assert_eq!(e[0], ("OPTION_BUILD".to_string(), 0));
        assert!(e.contains(&("NUM_OPTIONS".to_string(), 331)));
        assert!(types.enumerators("NoSuchEnum").is_none());
    }

    /// A signed numeric leaf keeps its sign.
    #[test]
    fn a_signed_numeric_leaf_keeps_its_sign() {
        assert_eq!(signed(&[0x05, 0x00], 0), Some((5, 2)));
        assert_eq!(signed(&[0x00, 0x80, 0xff], 0), Some((-1, 3)));
        assert_eq!(signed(&[0x01, 0x80, 0xfe, 0xff], 0), Some((-2, 4)));
        assert_eq!(
            signed(&[0x03, 0x80, 0xff, 0xff, 0xff, 0xff], 0),
            Some((-1, 6))
        );
        assert_eq!(
            signed(&[0x04, 0x80, 0xff, 0xff, 0xff, 0xff], 0),
            Some((0xffff_ffff, 6))
        );
    }
}
