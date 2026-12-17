//! **The pointer's cursors, as the original loads them** (`docs/PLAY.md`
//! P22; item 5308, `docs/CLIENT_INPUT.md` §42).
//!
//! `Cursors::init@007d0270` reads one table from the install, every element
//! of it in file order into `cursors`, an `ObjectArray<Cursor>` of 0x60 a
//! cursor: a cursor's number is its position in the file. Each element
//! gives a name, eight numbers and an image file, and `Cursor::init
//! @00526a30` makes the pointer from that image (`Texture::init`, then the
//! graphics system's slot `+0xc` with the eight numbers). The `.cur` files
//! beside the executable are not what the game shows: the numbers include a
//! GDI resource id (`gdi_id`), which no reader here follows.
//!
//! `Cursors::set@007d06e0` takes a number and shows `max(n, 0)`: −1, the
//! number every "nothing to do here" arm passes, is the first cursor.
//!
//! The file, the element and every attribute are named in
//! `internal_strings.xml` by slot (`int_str_array +0x10`, 0x14 a slot), and
//! read from the install by those slots: nothing of either file is in this
//! module.

use std::path::{Path, PathBuf};

/// `internal_strings.xml`'s slot of the table's file name (`+0xcb48`).
pub const SLOT_FILE: usize = 2602;
/// The element (`+0xcb5c`).
pub const SLOT_ELEMENT: usize = 2603;
/// The name attribute (`+0xfb4`).
pub const SLOT_NAME: usize = 201;
/// The image attribute (`+0x3a0c`).
pub const SLOT_IMAGE: usize = 743;
/// The eight numbers, in the order `Cursor::init` takes them: `+0x1c0c`,
/// `+0x1c20`, then `+0xcb70` to `+0xcbd4` a slot apart.
pub const SLOT_NUMBERS: [usize; 8] = [359, 360, 2604, 2605, 2606, 2607, 2608, 2609];

/// One cursor of the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    /// The element's name attribute.
    pub name: String,
    /// The image, relative to the install, `\` turned to `/`.
    pub image: PathBuf,
    /// The eight numbers as `Cursors::init` passes them, the first two
    /// rewritten as it rewrites a negative one: `1 − (size + 1)·n`, a cell
    /// of a sheet. Each absent number is −1.
    pub numbers: [i32; 8],
}

impl Cursor {
    /// The cell's left and top in the image, its width and height, and the
    /// hot spot: `numbers[0..6]`.
    pub fn cell(&self) -> (i32, i32, i32, i32, i32, i32) {
        let n = self.numbers;
        (n[0], n[1], n[2], n[3], n[4], n[5])
    }
}

/// The number `Cursors::set` shows for `n`: `max(n, 0)`.
pub fn shown(n: i32) -> usize {
    n.max(0) as usize
}

/// The install's cursor table, in file order. `None` when a file is
/// missing or not XML.
pub fn read(install: &Path) -> Option<Vec<Cursor>> {
    let strings = crate::help::internal_strings(install)?;
    let slot = |s: usize| strings.get(s).map(String::as_str);
    let path = install.join("Data").join(slot(SLOT_FILE)?);
    let text = crate::read(&path).ok()?;
    let doc = crate::parse(&path, &text).ok()?;
    let element = slot(SLOT_ELEMENT)?;
    let name = slot(SLOT_NAME)?;
    let image = slot(SLOT_IMAGE)?;
    let numbers: Vec<&str> = SLOT_NUMBERS
        .iter()
        .map(|&s| slot(s))
        .collect::<Option<_>>()?;
    let num = |n: roxmltree::Node, a: &str| {
        n.attribute(a)
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(-1)
    };
    Some(
        doc.descendants()
            .filter(|n| n.has_tag_name(element))
            .map(|n| {
                let mut v = [0i32; 8];
                for (i, a) in numbers.iter().enumerate() {
                    v[i] = num(n, a);
                }
                for i in 0..2 {
                    if v[i] < 0 {
                        v[i] = 1 - (v[i + 2] + 1) * v[i];
                    }
                }
                let file = n.attribute(image).unwrap_or("").replace('\\', "/");
                Cursor {
                    name: n.attribute(name).unwrap_or("").to_string(),
                    image: PathBuf::from(file.trim_start_matches("./")),
                    numbers: v,
                }
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testenv::install_root;

    /// The table reads whole from the install: every cursor named, every
    /// image on disk, and `set`'s −1 the first.
    #[test]
    fn the_cursor_table_reads_from_the_install() {
        let Some(install) = install_root().map(std::path::PathBuf::from) else {
            eprintln!("no install: skipped");
            return;
        };
        let table = read(&install).expect("the cursor table");
        assert!(table.len() > 0x1b, "{} cursors", table.len());
        for (i, c) in table.iter().enumerate() {
            assert!(!c.name.is_empty(), "cursor {i} unnamed");
            assert!(
                install.join(&c.image).is_file(),
                "cursor {i}: {:?}",
                c.image
            );
        }
        assert_eq!(shown(-1), 0);
        assert_eq!(shown(0x1b), 0x1b);
    }
}
