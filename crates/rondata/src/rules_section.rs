//! What the window's recording lends from a donor, built from the install
//! instead (`docs/RECGAME.md` §16).
//!
//! `recgame::from_lobby` copies the engine bytes and the whole rules section
//! from the first finished recording it finds. Item 4798 classed every lent
//! field over the recordings on disk and found each one constant but the
//! Types stretch. This module builds those classes from the user's own
//! install, one at a time, and [`RULES_FROM_INSTALL`] counts the wire bytes
//! of the classes whose build equals **every** recording on disk, byte for
//! byte. Nothing here holds a recording's bytes: each class is composed at
//! run time from the install's files.

use crate::load::Loaded;

/// What a donor lends, on the wire: the three section markers (3), `Game`'s
/// run-state stretch (400), the semaphore's `bits` and mask (36), and the rules section
/// (1,024,221: its marker, the Types stretch, `Constants` and its re-walk,
/// the combat table, the 24 tribes with their markers).
pub const LENT_BYTES: usize = 3 + 400 + 36 + RULES_SECTION_BYTES;

/// The rules section on the wire, `Game::walk_rules_data` (§4.2).
pub const RULES_SECTION_BYTES: usize =
    1 + TYPES_BYTES + CONSTANTS_BYTES + BALANCE_BYTES + TRIBES_BYTES;

/// The Types stretch: 806 loaded type records (§16).
pub const TYPES_BYTES: usize = 500_334;
/// `Constants` +0x00..+0xd40 and the 4-byte re-walk of +0x804..+0x808.
pub const CONSTANTS_BYTES: usize = 0xd40 + 4;
/// The composed 493 × 493 combat table, u16 cells.
pub const BALANCE_BYTES: usize = 493 * 493 * 2;
/// The 24 `Tribe` records, each its marker and 0x598 walked bytes.
pub const TRIBES_BYTES: usize = 24 * (1 + 0x598);

/// **`rules bytes from the install`**: the lent wire bytes whose class the
/// install builds equal to every finished recording on disk, of
/// [`LENT_BYTES`]. A class counts whole or not at all.
///
/// 486,098 (item 4800's first act, 2026-11-28): the combat table alone.
pub const RULES_FROM_INSTALL: usize = 486_098;

/// One lent class: its name, its wire bytes, and the install's build of it
/// (`None` while the install does not build it).
pub struct Class {
    pub name: &'static str,
    pub wire: usize,
    pub built: Option<Vec<u8>>,
}

/// The combat table as the recording writes it: row-major, units then
/// buildings, each cell the u16 `Balance::walk_rules_data` writes
/// (`docs/COMBAT.md` §5).
pub fn balance(loaded: &Loaded) -> Vec<u8> {
    let n = loaded.unit_types.len();
    let side = 493;
    let at = |i: usize| {
        if i < n {
            sim::combat::TypeRef::Unit(i)
        } else {
            sim::combat::TypeRef::Build(i - n)
        }
    };
    let mut out = Vec::with_capacity(side * side * 2);
    for a in 0..side {
        for b in 0..side {
            out.extend((loaded.table.pct_of(at(a), at(b)) as u16).to_le_bytes());
        }
    }
    out
}

/// Every lent class, in wire order, with what the install builds of it.
pub fn classes(loaded: &Loaded) -> Vec<Class> {
    vec![
        Class {
            name: "markers",
            wire: 3 + 1,
            built: None,
        },
        Class {
            name: "run_state",
            wire: 400,
            built: None,
        },
        Class {
            name: "semaphore",
            wire: 36,
            built: None,
        },
        Class {
            name: "rules.types",
            wire: TYPES_BYTES,
            built: None,
        },
        Class {
            name: "rules.constants",
            wire: CONSTANTS_BYTES,
            built: None,
        },
        Class {
            name: "rules.balance",
            wire: BALANCE_BYTES,
            built: Some(balance(loaded)),
        },
        Class {
            name: "rules.tribes",
            wire: TRIBES_BYTES,
            built: None,
        },
    ]
}

/// A recording's bytes for one class, as it lent them.
pub fn lent(rec: &crate::recgame::RecGame, class: &str) -> Vec<u8> {
    let Some(r) = rec.rules.as_ref() else {
        return Vec::new();
    };
    match class {
        "markers" => vec![
            rec.markers.game,
            rec.markers.info,
            rec.markers.player,
            r.marker,
        ],
        "run_state" => rec.run_state.clone(),
        "semaphore" => {
            // `bits` and the mask; the walked size between them is the
            // mask's own length, so it is not lent (§16 counts 4 + 32).
            let mut v = rec.semaphore_bits.to_le_bytes().to_vec();
            v.extend(&rec.semaphore);
            v
        }
        "rules.types" => r.types.clone(),
        "rules.constants" => {
            let mut v = r.constants.clone();
            v.extend(r.constants.get(0x804..0x808).unwrap_or(&[0; 4]));
            v
        }
        "rules.balance" => r.balance.iter().flat_map(|c| c.to_le_bytes()).collect(),
        "rules.tribes" => {
            let mut v = Vec::with_capacity(TRIBES_BYTES);
            for t in &r.tribes {
                v.push(r.tribe_marker);
                v.extend(t);
            }
            v
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recgame::{RecGame, read};

    /// The finished recordings on disk that carry a rules section.
    fn finished() -> Vec<(String, RecGame)> {
        crate::recgame::tests::recordings_on_disk()
            .into_iter()
            .filter_map(|f| read(&f).ok().map(|r| (f, r)))
            .filter(|(_, r)| r.truncated.is_empty() && r.rules.is_some())
            .collect()
    }

    /// **`rules bytes from the install` is the pinned count** (item 4800):
    /// each lent class the install builds is compared with every finished
    /// recording on disk, byte for byte, and counts whole when none parts.
    /// A class that parts prints its first differing bytes, both sides.
    /// Seen red: one cell of the combat table bent.
    #[test]
    fn the_rules_bytes_from_the_install_are_counted() {
        assert_eq!(classes_wire(), LENT_BYTES);
        assert_eq!(RULES_SECTION_BYTES, 1_024_221);
        let recs = finished();
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        if recs.is_empty() {
            eprintln!("skipping: no finished .rcx on disk");
            return;
        }
        let loaded = crate::load::load(&inst).unwrap();
        let mut counted = 0;
        for class in classes(&loaded) {
            let Some(ours) = &class.built else {
                eprintln!("{}: {} bytes, not built", class.name, class.wire);
                continue;
            };
            assert_eq!(
                ours.len(),
                class.wire,
                "{} builds the wrong length",
                class.name
            );
            let mut parted = 0;
            let mut first = Vec::new();
            for (path, rec) in &recs {
                let theirs = lent(rec, class.name);
                let off: Vec<usize> = (0..class.wire).filter(|&i| ours[i] != theirs[i]).collect();
                if !off.is_empty() {
                    parted += 1;
                    if first.is_empty() {
                        let name = path.rsplit('/').next().unwrap_or(path);
                        first = off
                            .iter()
                            .take(8)
                            .map(|&i| {
                                format!("+{i:#x} ours {:#04x} theirs {:#04x}", ours[i], theirs[i])
                            })
                            .collect();
                        first.insert(0, format!("{name}: {} bytes part", off.len()));
                    }
                }
            }
            eprintln!(
                "{}: {} bytes, built, {} of {} recordings equal {first:?}",
                class.name,
                class.wire,
                recs.len() - parted,
                recs.len()
            );
            if parted == 0 {
                counted += class.wire;
            }
        }
        eprintln!("rules bytes from the install: {counted} of {LENT_BYTES}");
        assert_eq!(
            counted, RULES_FROM_INSTALL,
            "re-pin `rules_section::RULES_FROM_INSTALL` to {counted}"
        );
    }

    fn classes_wire() -> usize {
        [
            4,
            400,
            36,
            TYPES_BYTES,
            CONSTANTS_BYTES,
            BALANCE_BYTES,
            TRIBES_BYTES,
        ]
        .iter()
        .sum()
    }
}
