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
/// 489,494 (+3,396): `Constants`, from `rules.xml` through the PDB.
/// 523,886 (+34,392): the 24 tribes.
/// 524,326 (+440): the markers, `Game`'s run state and the semaphore.
/// 535,794 (+11,468, item 4807): the 122 bonuses of the Types stretch.
/// 544,962 (+9,168, item 4811): the 55 spells and the item.
/// 565,735 (+20,773, item 4821): the 85 techs, `ai` summed by
/// `sim::ai::ai_load::compute_ai_values` (§16.4).
/// 582,427 (+16,692, item 4825): the 50 goods (§16.5).
/// 626,226 (+43,799, item 4826): the 129 buildings (§16.6).
pub const RULES_FROM_INSTALL: usize = 1_024_660;

/// One lent class: its name, its wire bytes, and the install's build of it
/// (`Err` says why the install does not build it).
pub struct Class {
    pub name: &'static str,
    pub wire: usize,
    pub built: Result<Vec<u8>, String>,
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

/// How `Constants::init` turns a `rules.xml` tag into a field, for every
/// field that is not the plain `get_item` (the written integer, or a
/// rational's numerator) or, for an array, the plain `convert_int` of each
/// `entryN`. Read off the loader (`Constants::init@00569a90`), one call at
/// a time; `docs/RECGAME.md` §16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    /// `get_fraction(tag, d)` (an array's `String::fraction(entry, d)`):
    /// `num * d / den`.
    Fraction(i32),
    /// `get_item(tag) * k`.
    Times(i32),
    /// `americans_marine_entrench = v - v / 15 + 2`: seconds of idling
    /// written, frames-ish held.
    MarineEntrench,
    /// No writer at all (`aztec_move_speed`, read by `Unit::update_speed`
    /// alone): the global's zero.
    Unwritten,
}

/// The fields whose load is not plain, by field name ([`Load`]).
pub const LOADS: [(&str, Load); 45] = [
    ("unit_formation_spacing", Load::Fraction(192)),
    ("unit_move_speed", Load::Fraction(192)),
    ("unit_turn_speed", Load::Fraction(256)),
    ("unit_block_radius", Load::Times(48)),
    ("unit_guy_spacing", Load::Fraction(192)),
    ("target_radius", Load::Fraction(192)),
    ("range_inaccuracy", Load::Fraction(256)),
    ("rocky_modifier", Load::Fraction(256)),
    ("overkill_damage", Load::Fraction(256)),
    ("entrenchment_modifier", Load::Fraction(256)),
    ("river_modifier", Load::Fraction(256)),
    ("recapture_city_modifier", Load::Fraction(256)),
    ("unit_train_distance", Load::Fraction(192)),
    ("unit_train_max_distance", Load::Fraction(192)),
    ("boat_train_distance", Load::Fraction(192)),
    ("boat_train_max_distance", Load::Fraction(192)),
    ("boat_garrison_max_distance", Load::Fraction(192)),
    ("unit_board_distance", Load::Fraction(192)),
    ("unit_disembark_distance", Load::Fraction(192)),
    ("unit_rate_base", Load::Fraction(100)),
    ("unit_rate_progression", Load::Fraction(100)),
    ("accel_train", Load::Fraction(100)),
    ("accel_construct", Load::Fraction(100)),
    ("accel_research", Load::Fraction(100)),
    ("peasant_rate", Load::Fraction(256)),
    ("scholar_rate", Load::Fraction(256)),
    ("oil_rate", Load::Fraction(256)),
    ("research_premium", Load::Fraction(256)),
    ("research_tick_premium", Load::Fraction(256)),
    ("lakota_cav_dmg_bonus", Load::Fraction(256)),
    ("alexander_forced_march_speed", Load::Fraction(256)),
    ("parmenio_radius_adjust", Load::Fraction(256)),
    ("parmenio_ambush_time", Load::Fraction(256)),
    ("parmenio_ambush_cost", Load::Fraction(256)),
    ("spitamenes_cav_speed", Load::Fraction(256)),
    ("porus_elephant_speed", Load::Fraction(256)),
    ("porus_decoys", Load::Fraction(256)),
    ("memnon_regen_rate", Load::Fraction(256)),
    ("antipater_entrench_bonus", Load::Fraction(256)),
    ("antipater_entrench_rate", Load::Fraction(256)),
    ("siege_out_of_supply_reload", Load::Fraction(256)),
    ("artillery_out_of_supply_reload", Load::Fraction(256)),
    ("caravan_attack_bonus", Load::Times(10)),
    ("americans_marine_entrench", Load::MarineEntrench),
    ("aztec_move_speed", Load::Unwritten),
];

/// The walked end of `Constants` (`Constants::walk_data`: +0x00 up to
/// `curr_element`, then the re-walk of `mongol_three_mil_cavalry`).
const CONSTANTS_WALKED: usize = 0xd40;
const CONSTANTS_REWALK: std::ops::Range<usize> = 0x804..0x808;

/// `Constants` as the recording writes it, from the install's `rules.xml`
/// through the install's own `rise.pdb` layout: every member of
/// +0x00..+0xd40 loaded as [`LOADS`] says, then the 4-byte re-walk.
///
/// A scalar whose tag the file does not have takes `get_item`'s `-1`
/// (`taj_caravan`, `kremlin_spy_instant`, `german_light_cavalry`,
/// `russian_uber_spies`, `ally_to_war_delay`, `ally_to_war_grace`). `Err`
/// names a member this does not know how to load.
pub fn constants(rules: &crate::Rules, types: &crate::pdb::Types) -> Result<Vec<u8>, String> {
    let members = types
        .members("Constants")
        .ok_or("no Constants in rise.pdb")?;
    let mut out = vec![0u8; CONSTANTS_WALKED];
    for m in members.iter().filter(|m| m.offset < CONSTANTS_WALKED) {
        if m.width != 4 || m.offset + m.size > CONSTANTS_WALKED {
            return Err(format!(
                "{} at {:#x} is not an int or int[N]",
                m.name, m.offset
            ));
        }
        let load = LOADS.iter().find(|(f, _)| *f == m.name).map(|l| l.1);
        let tag = rules
            .constants
            .records
            .iter()
            .map(|r| r.tag.as_str())
            .find(|t| crate::dump::field_of(t) == m.name);
        let written: Vec<crate::Scalar> = match tag {
            None => Vec::new(),
            Some(t) if m.count > 1 => rules.constant_entries(t).unwrap_or_default(),
            Some(t) => rules.constant(t).into_iter().collect(),
        };
        let value = |s: crate::Scalar| match load {
            None => s.written_int(),
            Some(Load::Fraction(d)) => s.fraction(d),
            Some(Load::Times(k)) => s.written_int().wrapping_mul(k),
            Some(Load::MarineEntrench) => {
                let v = s.written_int();
                v - v / 15 + 2
            }
            Some(Load::Unwritten) => 0,
        };
        for k in 0..m.count {
            let v = match (load, written.get(k)) {
                (Some(Load::Unwritten), _) => 0,
                (_, Some(&s)) => value(s),
                (None, None) if m.count == 1 => -1,
                (_, None) => {
                    return Err(format!("{}[{k}] has no value in rules.xml", m.name));
                }
            };
            let at = m.offset + 4 * k;
            out[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    let rewalk = out[CONSTANTS_REWALK].to_vec();
    out.extend(rewalk);
    Ok(out)
}

/// `primes`, the 50-entry table `String::generate_hash@00a1b6b0`
/// multiplies by: `rise.pdb`'s `S_LDATA32` at `0002:324864`, which is this
/// virtual address in `riseofnations.exe`.
pub const PRIMES_VA: u32 = 0x00B1_4500;

/// The case-insensitive half of `String::generate_hash@00a1b6b0`, walked
/// from the last character to the first: each step adds
/// `primes[lower(c) % 50] * k + lower(c) * primes[i % 50]` with `k` the
/// count of characters still unwalked. (The case-sensitive half, the same
/// shape on `c` with the two primes' roles swapped, is the `hash` attribute
/// `internal_strings.xml` writes beside every string.)
pub fn hash_insensitive(primes: &[u32], s: &str) -> u32 {
    let chars: Vec<u32> = s.encode_utf16().map(u32::from).collect();
    let mut k = chars.len() as u32;
    let mut h = 0u32;
    for (i, &c) in chars.iter().enumerate().rev() {
        let w = if (u32::from(b'A')..=u32::from(b'Z')).contains(&c) {
            c + 32
        } else {
            c
        };
        h = h
            .wrapping_add(primes[(w % 50) as usize].wrapping_mul(k))
            .wrapping_add(w.wrapping_mul(primes[i % 50]));
        k -= 1;
    }
    h
}

/// The case-sensitive half, which `internal_strings.xml` writes as each
/// string's `hash`: the check that [`hash_insensitive`]'s table and walk are
/// the program's.
pub fn hash_sensitive(primes: &[u32], s: &str) -> u32 {
    let chars: Vec<u32> = s.encode_utf16().map(u32::from).collect();
    let mut k = chars.len() as u32;
    let mut h = 0u32;
    for (i, &c) in chars.iter().enumerate().rev() {
        h = primes[i % 50]
            .wrapping_mul(c)
            .wrapping_add(h)
            .wrapping_add(primes[(c % 50) as usize].wrapping_mul(k));
        k -= 1;
    }
    h
}

/// The strings `SaveGame::walk_test@0043d840` marks a section with: it
/// writes the low byte of the string's case-insensitive hash. Named by
/// their walkers' internal-string offsets (`Game::walk_data` `0xd980`,
/// `GameInfo::walk_data` `0xdde0`, `Player::walk_data` `0x17a48`,
/// `Game::walk_rules_data` `0xd994` and `0x21d68`) and the strings at
/// those places in `internal_strings.xml`, beside `frame`, `playing` and
/// `loading` (the table's index runs five to eight ahead of the file's
/// element order there; §16).
pub const MARKER_STRINGS: [&str; 5] = ["Game", "GameInfo", "Player", "Game Rules", "Tribe rules"];

/// The executable's `primes` table, 50 ascending primes or `Err`.
pub fn primes(pe: &crate::pe::Pe) -> Result<Vec<u32>, String> {
    let p: Vec<u32> = pe
        .i32s(PRIMES_VA, 50)
        .ok_or("primes is not in the image")?
        .into_iter()
        .map(|v| v as u32)
        .collect();
    let prime = |n: u32| {
        n > 1
            && (2..)
                .take_while(|d| d * d <= n)
                .all(|d| !n.is_multiple_of(d))
    };
    if !p.windows(2).all(|w| w[0] < w[1]) || !p.iter().all(|&n| prime(n)) {
        return Err(format!("{PRIMES_VA:#x} does not hold 50 ascending primes"));
    }
    Ok(p)
}

/// The five section markers, [`MARKER_STRINGS`] through the hash.
pub fn markers(primes: &[u32]) -> [u8; 5] {
    MARKER_STRINGS.map(|s| hash_insensitive(primes, s) as u8)
}

/// `Game` +0x554..+0x6e4 as the header carries it: `frame_to_break` up to
/// `balance` (`Game::walk_data`'s `frame..balance` less `frame`, which the
/// recording keeps as its own field), in the state `Game::clear@005950b0`
/// leaves it: `frame_to_break` `-1`, and every other member zero (its two
/// `memset`s cover `market` through `flux_length` and `start_list` with
/// `start_index`). The header is written before the game's first frame.
pub fn run_state(types: &crate::pdb::Types) -> Result<Vec<u8>, String> {
    let members = types.members("Game").ok_or("no Game in rise.pdb")?;
    let at = |name: &str| {
        members
            .iter()
            .find(|m| m.name == name)
            .map(|m| m.offset)
            .ok_or(format!("no Game::{name}"))
    };
    let (lo, hi) = (at("frame_to_break")?, at("balance")?);
    let mut out = vec![0u8; hi - lo];
    out[..4].copy_from_slice(&(-1i32).to_le_bytes());
    Ok(out)
}

/// `Game::semaphore`, a `BitMask<256>`, as the header carries it: `bits`
/// and the 32 mask bytes. `Game::Game@00435d20` sets `bits` 0x100, `size`
/// 0x20 and every byte zero; `Game::run@00584590` sets bit 3 (recording)
/// just before it calls `RecordGame::init_record`, which writes the header.
pub fn semaphore() -> Vec<u8> {
    let mut out = 256u32.to_le_bytes().to_vec();
    let mut mask = [0u8; 32];
    mask[0] |= 1 << 3;
    out.extend(mask);
    out
}

/// The 24 `Tribe` records as the recording writes them, through the
/// install's own `rise.pdb` layout: the marker, then `Tribe::walk_rules_data`'s
/// two ranges, `tribe` up to `text_substitute` and `graft` to the end.
///
/// `Tribes::init@006ef430` reads each nation's own file (`tribes/<FILE>`)
/// and stores, per the listing (`llvm-objdump`, 0x6ef838..0x6ef8b0):
/// `UNIT_CONTINENT` at +0x68, `BUILD_CONTINENT` at +0x64,
/// `BACKUP_BUILD_CONTINENT` at +0x60 (each the text's leading integer),
/// zero at +0x58 (`barbarian`), the nation's index at +0x54 (`tribe`) and a
/// third of it at +0x5c (`people`); then lays `graft` down as the identity
/// from `BASE_UNITTYPES`, which `UnitType::init`'s passes fill
/// ([`crate::load::Loaded::tree`]'s tribes, diffed against run3's
/// `DUMP_ALL`). The PDB names the fields; the nation files come from
/// [`crate::Install::tribe_defs`].
pub fn tribes(
    loaded: &Loaded,
    defs: &[crate::TribeDef],
    types: &crate::pdb::Types,
    marker: u8,
) -> Result<Vec<u8>, String> {
    let members = types.members("Tribe").ok_or("no Tribe in rise.pdb")?;
    let size = types.size_of("Tribe").ok_or("no sizeof(Tribe)")?;
    let at = |name: &str| {
        members
            .iter()
            .find(|m| m.name == name)
            .map(|m| m.offset)
            .ok_or(format!("no Tribe::{name}"))
    };
    let (head, head_end, graft) = (at("tribe")?, at("text_substitute")?, at("graft")?);
    let people = at("people")?;
    let continents = [
        at("unit_continent")?,
        at("build_continent")?,
        at("backup_build_continent")?,
    ];
    if loaded.tree.tribes.len() != 24 || defs.len() != 24 {
        return Err(format!(
            "{} tribes loaded, {} nation files",
            loaded.tree.tribes.len(),
            defs.len()
        ));
    }
    let mut out = Vec::with_capacity(TRIBES_BYTES);
    for (i, tribe) in loaded.tree.tribes.iter().enumerate() {
        let mut t = vec![0u8; size];
        t[head..head + 4].copy_from_slice(&(i as i32).to_le_bytes());
        t[people..people + 4].copy_from_slice(&(i as i32 / 3).to_le_bytes());
        let d = &defs[i];
        for (o, v) in continents.iter().zip([
            d.unit_continent,
            d.build_continent,
            d.backup_build_continent,
        ]) {
            t[*o..*o + 4].copy_from_slice(&v.to_le_bytes());
        }
        for (k, slot) in t[graft..size].as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let r = *loaded
                .unit_tree
                .get(k)
                .ok_or(format!("no unit record {k}"))?;
            let v = tribe.graft.get(r).copied().flatten().unwrap_or(r);
            slot.copy_from_slice(&(v as u32).to_le_bytes());
        }
        out.push(marker);
        out.extend(&t[head..head_end]);
        out.extend(&t[graft..size]);
    }
    Ok(out)
}

/// Every lent class, in wire order, with what the install builds of it.
/// Every lent class as the install builds it, in the lobby `setup`: only the
/// units read it (§16.7, `Types::finalize_grafting@00669840`'s
/// `military_level`, `age` and `tribe_mask`).
pub fn classes(inst: &crate::Install, loaded: &Loaded, setup: &sim::tech::Setup) -> Vec<Class> {
    let types = inst.pdb().and_then(|p| crate::pdb::Types::open(&p));
    let rules = inst.rules().map_err(|e| e.to_string());
    let exe = inst.root().join("riseofnations.exe");
    let primes = crate::pe::Pe::open(&exe.display().to_string())
        .ok_or("riseofnations.exe is not a PE file".to_string())
        .and_then(|pe| primes(&pe));
    let marks: Result<[u8; 5], String> = primes.as_ref().map(|p| markers(p)).map_err(|e| e.clone());
    let tribe_marker = *marks.as_ref().map(|m| &m[4]).unwrap_or(&0);
    let engine = |f: &dyn Fn(&crate::pdb::Types) -> Result<Vec<u8>, String>| match &types {
        Some(t) => f(t),
        None => Err("no sbl/rise.pdb".to_string()),
    };
    let (constants, tribes) = match (&rules, &types) {
        (Ok(rules), Some(types)) => (
            constants(rules, types),
            inst.tribe_defs(rules)
                .map_err(|e| e.to_string())
                .and_then(|defs| tribes(loaded, &defs, types, tribe_marker)),
        ),
        (Err(e), _) => (Err(e.clone()), Err(e.clone())),
        (_, None) => (Err("no sbl/rise.pdb".into()), Err("no sbl/rise.pdb".into())),
    };
    vec![
        Class {
            name: "markers",
            wire: 3 + 1,
            built: marks.clone().map(|m| m[..4].to_vec()),
        },
        Class {
            name: "run_state",
            wire: 400,
            built: engine(&run_state),
        },
        Class {
            name: "semaphore",
            wire: 36,
            built: Ok(semaphore()),
        },
        Class {
            name: "rules.types.goods",
            wire: TYPE_CLASS_BYTES[0],
            built: engine(&|t| goods(inst, t)),
        },
        Class {
            name: "rules.types.units",
            wire: TYPE_CLASS_BYTES[1],
            built: match (&types, &primes) {
                (Some(t), Ok(p)) => units(inst, loaded, t, p, setup),
                (None, _) => Err("no sbl/rise.pdb".into()),
                (_, Err(e)) => Err(e.clone()),
            },
        },
        Class {
            name: "rules.types.builds",
            wire: TYPE_CLASS_BYTES[2],
            built: engine(&|t| builds(inst, loaded, t)),
        },
        Class {
            name: "rules.types.item",
            wire: TYPE_CLASS_BYTES[3],
            built: engine(&|t| item(inst, t)),
        },
        Class {
            name: "rules.types.techs",
            wire: TYPE_CLASS_BYTES[4],
            built: engine(&|t| techs(inst, loaded, t)),
        },
        Class {
            name: "rules.types.spells",
            wire: TYPE_CLASS_BYTES[5],
            built: engine(&|t| spells(inst, loaded, t)),
        },
        Class {
            name: "rules.types.bonuses",
            wire: TYPE_CLASS_BYTES[6],
            built: engine(&|t| bonuses(inst, t)),
        },
        Class {
            name: "rules.constants",
            wire: CONSTANTS_BYTES,
            built: constants,
        },
        Class {
            name: "rules.balance",
            wire: BALANCE_BYTES,
            built: Ok(balance(loaded)),
        },
        Class {
            name: "rules.tribes",
            wire: TRIBES_BYTES,
            built: tribes,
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
        c if c.starts_with("rules.types.") => {
            let Ok(spans) = type_spans(&r.types) else {
                return Vec::new();
            };
            let mine: Vec<&TypeSpan> = spans
                .iter()
                .filter(|s| format!("rules.types.{}", s.class.name()) == c)
                .collect();
            match (mine.first(), mine.last()) {
                (Some(a), Some(z)) => r.types[a.bytes.start..z.bytes.end].to_vec(),
                _ => Vec::new(),
            }
        }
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

/// **What a recording carries that its own lobby's install build does not**
/// (item 5722, `docs/RECGAME.md` §285): each class of `lobby`, [`classes`] in
/// [`setup_of`]'s lobby, that parts from `rec`'s, a line each. The units'
/// line counts their `military_level` words apart from their other bytes. A
/// playback takes the recording's rules over the lobby's
/// (`RecordGame::read_rules@00953610`), so a file that parts here is played
/// by the original on another lobby's rules.
///
/// Ahead of them the header's random-game blob, which a playback reads and
/// frees unused (§4.1): each active seat's team and nation, and the map
/// style, the lobby's own in every file a lobby wrote.
#[cfg(test)]
pub(crate) fn parted(rec: &crate::recgame::RecGame, lobby: &[Class]) -> Vec<String> {
    /// The unit's last stretch, `research_premium_cost` through
    /// `relative_value`; `military_level` is the word ahead of it.
    const BEHIND_LEVEL: usize = 0x2f4;
    let mut out = Vec::new();
    let seats: Vec<(i8, u32)> = rec
        .active()
        .filter(|s| s.who < 8)
        .map(|s| (s.team, u32::from(s.tribe)))
        .collect();
    if rec.random_info != seats {
        out.push("random_info: another lobby's seats".to_string());
    }
    let style = u32::from(rec.options[1]);
    if rec.world_style != style {
        out.push(format!("world_style: {} for {style}", rec.world_style));
    }
    for class in lobby {
        let ours = class.built.as_ref().expect("the install builds it");
        let theirs = lent(rec, class.name);
        if theirs.len() != ours.len() {
            out.push(format!(
                "{}: {} bytes for {}",
                class.name,
                theirs.len(),
                ours.len()
            ));
            continue;
        }
        let off = |r: std::ops::Range<usize>| r.filter(|&i| ours[i] != theirs[i]).count();
        let bytes = off(0..ours.len());
        if bytes == 0 {
            continue;
        }
        if class.name != "rules.types.units" {
            out.push(format!("{}: {bytes} bytes", class.name));
            continue;
        }
        let spans = type_spans(&rec.rules.as_ref().expect("a units class").types).unwrap();
        let units = spans.iter().filter(|s| s.class == TypeClass::Unit);
        let ends: Vec<usize> = units.map(|s| s.bytes.end).collect();
        let base = ends[ends.len() - 1] - ours.len();
        let levels: Vec<usize> = ends
            .iter()
            .map(|end| end - base - BEHIND_LEVEL)
            .map(|end| off(end - 4..end))
            .filter(|&n| n > 0)
            .collect();
        out.push(format!(
            "{}: {} military_level words, {} other bytes",
            class.name,
            levels.len(),
            bytes - levels.iter().sum::<usize>()
        ));
    }
    out
}

/// **A mint's draft carries its own lobby's rules, or is refused** (item
/// 5722): [`parted`] against the install's build of `rec`'s lobby, empty.
#[cfg(test)]
pub(crate) fn of_its_lobby(
    inst: &crate::Install,
    loaded: &Loaded,
    rec: &crate::recgame::RecGame,
) -> Result<(), String> {
    let off = parted(rec, &classes(inst, loaded, &setup_of(rec)));
    if off.is_empty() {
        return Ok(());
    }
    Err(format!("another lobby's rules: {}", off.join("; ")))
}

/// **What a donor lends, built from the install** (item 4834,
/// `docs/RECGAME.md` §16.8): the three section markers, `Game`'s run-state
/// stretch, the semaphore and the whole rules section, assembled from
/// [`classes`] in the lobby `setup`. The fields
/// [`crate::recgame::from_install`] fills where [`crate::recgame::from_lobby`]
/// copies a donor's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lent {
    pub markers: crate::recgame::Markers,
    pub run_state: Vec<u8>,
    pub semaphore_bits: u32,
    pub semaphore: Vec<u8>,
    pub rules: crate::recgame::Rules,
}

impl Lent {
    /// A recording's lent sections, as it carries them; `None` when it
    /// carries no rules section.
    pub fn of(rec: &crate::recgame::RecGame) -> Option<Lent> {
        Some(Lent {
            markers: rec.markers,
            run_state: rec.run_state.clone(),
            semaphore_bits: rec.semaphore_bits,
            semaphore: rec.semaphore.clone(),
            rules: rec.rules.clone()?,
        })
    }
}

/// [`Lent`] from the install, in the lobby `setup`: every class of
/// [`classes`] laid into the header's fields, the Types stretch the seven
/// type classes in `TypeIndex` order (§16.2). A class the install does not
/// build refuses, naming it.
pub fn lent_from_install(
    inst: &crate::Install,
    loaded: &Loaded,
    setup: &sim::tech::Setup,
) -> Result<Lent, String> {
    let mut by_name = std::collections::HashMap::new();
    for c in classes(inst, loaded, setup) {
        let built = c.built.map_err(|e| format!("{}: {e}", c.name))?;
        if built.len() != c.wire {
            return Err(format!(
                "{} builds {} bytes of {}",
                c.name,
                built.len(),
                c.wire
            ));
        }
        by_name.insert(c.name, built);
    }
    let mut take = |name: &str| by_name.remove(name).ok_or(format!("no class {name}"));
    let marks = take("markers")?;
    let run_state = take("run_state")?;
    let sem = take("semaphore")?;
    let mut types = Vec::with_capacity(TYPES_BYTES);
    for class in [
        "goods", "units", "builds", "item", "techs", "spells", "bonuses",
    ] {
        types.extend(take(&format!("rules.types.{class}"))?);
    }
    let mut constants = take("rules.constants")?;
    constants.truncate(0xd40);
    let balance = take("rules.balance")?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    let tribe_bytes = take("rules.tribes")?;
    let tribes: Vec<Vec<u8>> = tribe_bytes
        .as_chunks::<{ 1 + 0x598 }>()
        .0
        .iter()
        .map(|t| t[1..].to_vec())
        .collect();
    Ok(Lent {
        markers: crate::recgame::Markers {
            game: marks[0],
            info: marks[1],
            player: marks[2],
        },
        run_state,
        semaphore_bits: u32::from_le_bytes(sem[..4].try_into().unwrap()),
        semaphore: sem[4..].to_vec(),
        rules: crate::recgame::Rules {
            marker: marks[3],
            types,
            constants,
            balance,
            tribe_marker: tribe_bytes[0],
            tribes,
        },
    })
}

/// The wire bytes of each class of the Types stretch, as every finished
/// recording on disk spans them (`the_types_stretch_walks_by_index`): goods,
/// units, builds, the item, techs, spells, bonuses.
pub const TYPE_CLASS_BYTES: [usize; 7] = [16_692, 398_434, 43_799, 272, 20_773, 8_896, 11_468];

/// One type's walked head, `TypeData` +0x04..+0x5e (`type` through
/// `grid_y`), laid out by `rise.pdb` and holding what `Type::Type@00663010`
/// leaves: `tribe_mask`, the three `preq`, `from`, `where`, `upgrade` and
/// `jump` `-1`, `obs` and both `show` `-2`, every other member zero.
pub struct TypeHead {
    members: Vec<crate::pdb::Member>,
    image: Vec<u8>,
}

impl TypeHead {
    pub fn new(types: &crate::pdb::Types) -> Result<TypeHead, String> {
        let members = types.members("TypeData").ok_or("no TypeData in rise.pdb")?;
        let size = types.size_of("TypeData").ok_or("no sizeof(TypeData)")?;
        let mut head = TypeHead {
            members,
            image: vec![0; size],
        };
        for name in ["tribe_mask", "from", "where", "upgrade", "jump"] {
            head.set(name, 0, -1)?;
        }
        for i in 0..3 {
            head.set("preq", i, -1)?;
        }
        head.set("obs", 0, -2)?;
        head.set("show", 0, -2)?;
        head.set("show", 1, -2)?;
        Ok(head)
    }

    /// Writes element `i` of member `name`, at the member's own width.
    pub fn set(&mut self, name: &str, i: usize, v: i32) -> Result<(), String> {
        let m = self
            .members
            .iter()
            .find(|m| m.name == name)
            .ok_or(format!("no TypeData::{name}"))?;
        if i >= m.count.max(1) {
            return Err(format!("TypeData::{name}[{i}] is past its {}", m.count));
        }
        let at = m.offset + i * m.width;
        self.image[at..at + m.width].copy_from_slice(&v.to_le_bytes()[..m.width]);
        Ok(())
    }

    /// The walked bytes, `type` through `grid_y`.
    pub fn wire(&self) -> Result<&[u8], String> {
        let at = |name: &str| {
            self.members
                .iter()
                .find(|m| m.name == name)
                .map(|m| (m.offset, m.offset + m.size))
                .ok_or(format!("no TypeData::{name}"))
        };
        Ok(&self.image[at("type")?.0..at("grid_y")?.1])
    }
}

/// `String::walk_data`'s wire form: a u32 count of UTF-16 units, then the
/// units.
fn walk_string(out: &mut Vec<u8>, s: &str) {
    let units: Vec<u16> = s.encode_utf16().collect();
    out.extend((units.len() as u32).to_le_bytes());
    for u in units {
        out.extend(u.to_le_bytes());
    }
}

/// The first bonus's `TypeIndex` (`0x2ac`, `Types::init`'s last range).
pub const BASE_BONUSTYPES: i32 = 0x2ac;

/// The six government bonuses whose second prerequisite
/// `BonusType::init@00670280` sets to the index before them: `DESPOTISM_2`,
/// `DESPOTISM_3`, `REPUBLIC_2`, `REPUBLIC_3`, `MONARCHY_2`, `DEMOCRACY_2`.
pub const GOVERNMENT_BONUSES: [i32; 6] = [0x31b, 0x31c, 0x31e, 0x31f, 0x321, 0x323];

/// The 122 bonuses, `TypeIndex` `0x2ac..0x326`, as `Type::walk_rules_data`
/// writes them (§16.2). `BonusType::init@00670280` reads `rules.xml`'s
/// `TECHBONUSES` in order: `type` the index, `preq[0]` the `PREQ` element's
/// `preq0` through `Types::tech_key` (a tech's `NAME` in `techrules.xml`
/// order from `0x220`; `none` is `TYPE_NONE`), and `preq[1]` the index less
/// `NUM_ITEMTYPES` for [`GOVERNMENT_BONUSES`]. It sets `desc` and nothing
/// the walk writes, so the walked `display_name` stays empty.
pub fn bonuses(inst: &crate::Install, types: &crate::pdb::Types) -> Result<Vec<u8>, String> {
    let bonuses = inst
        .records_in("rules.xml", Some("TECHBONUSES"), "BONUS")
        .map_err(|e| e.to_string())?;
    let techs = inst.techs().map_err(|e| e.to_string())?;
    let count = TYPE_CLASSES[6].1;
    if bonuses.len() != count {
        return Err(format!("{} BONUS elements, not {count}", bonuses.len()));
    }
    let mut out = Vec::new();
    for (i, b) in bonuses.iter() {
        let index = BASE_BONUSTYPES + i as i32;
        let mut head = TypeHead::new(types)?;
        head.set("type", 0, index)?;
        let preq = b.field("PREQ").and_then(|f| f.attr("preq0")).unwrap_or("");
        head.set("preq", 0, tech_key(&techs, preq)?)?;
        if GOVERNMENT_BONUSES.contains(&index) {
            head.set("preq", 1, index - 1)?;
        }
        out.extend(head.wire()?);
        walk_string(&mut out, "");
    }
    Ok(out)
}

/// The item's `TypeIndex` (`0x21f`, `Types::init`'s fourth range).
pub const ITEM_TYPE: i32 = 0x21f;

/// The `ObjectTypeData` members `ObjectType::ObjectType@0065f880` sets to
/// −1 (the listing's stores, 0x65f8d3..0x65fa3b); every other member of the
/// walked `obj_masks..=age` it zeroes.
pub const OBJECT_MINUS_ONE: [&str; 10] = [
    "hits",
    "armor",
    "domain",
    "x_spacing",
    "y_spacing",
    "abil",
    "graft",
    "special_upgrade",
    // Both words of the pair, 0x268 and 0x26c; `support_cost` after it
    // is zeroed (0x65fa31, 0x65fa45).
    "support",
    "age",
];

/// `ObjectTypeData` `obj_masks` through `age` (+0x1e4..+0x27c) as
/// `ObjectType::ObjectType` leaves them, laid out by `rise.pdb`.
pub fn object_defaults(types: &crate::pdb::Types) -> Result<Vec<u8>, String> {
    let members = types
        .members("ObjectTypeData")
        .ok_or("no ObjectTypeData in rise.pdb")?;
    let member = |name: &str| {
        members
            .iter()
            .find(|m| m.name == name)
            .ok_or(format!("no ObjectTypeData::{name}"))
    };
    let (from, age) = (member("obj_masks")?.offset, member("age")?);
    let mut image = vec![0u8; age.offset + age.size - from];
    for name in OBJECT_MINUS_ONE {
        let m = member(name)?;
        image[m.offset - from..m.offset - from + m.size].fill(0xff);
    }
    Ok(image)
}

/// **The item**, `TypeIndex` `0x21f`, as `ObjectType::walk_rules_data@0065fba0`
/// writes it (§16.2): `ItemType::init@00677bc0` sets `type` and, by
/// `Type::set_name`, the name from `itemrules.xml`'s one `ITEM`, and writes
/// nothing else the walk reaches. So the head is `Type::Type`'s, the object
/// block `ObjectType::ObjectType`'s, and `is_list` and `is_strict_list` empty.
pub fn item(inst: &crate::Install, types: &crate::pdb::Types) -> Result<Vec<u8>, String> {
    let items = inst
        .records_in("itemrules.xml", Some("ITEMS"), "ITEM")
        .map_err(|e| e.to_string())?;
    let [(_, r)] = items.iter().collect::<Vec<_>>()[..] else {
        return Err(format!("{} ITEM elements, not 1", items.records.len()));
    };
    let mut head = TypeHead::new(types)?;
    head.set("type", 0, ITEM_TYPE)?;
    let mut out = head.wire()?.to_vec();
    walk_string(&mut out, r.text("NAME").map(str::trim).unwrap_or(""));
    out.extend(object_defaults(types)?);
    // Two empty `SimpleArray<u16>`: a zero count each.
    out.extend([0u8; 8]);
    Ok(out)
}

/// The six basic resources, `TypeIndex` `0..6`: `GoodType::init@0066ea20`'s
/// second pass reads their five conversion pairs, and the 44 rare goods'
/// two bonus pairs instead.
pub const NUM_RESOURCES: i32 = 6;

/// `Types::good_key@006691c0`: a good's `TypeIndex` by its `type_name`
/// (which `GoodType::init`'s first pass sets to the name), `none` is
/// `TYPE_NONE` and `disable` `TYPE_ANY_BUILDING`; anything else is the
/// loader's error, so it refuses here. `String::operator==` ignores case.
fn good_key(goods: &crate::Table, name: &str) -> Result<i32, String> {
    let same = |t: &str| t.trim().eq_ignore_ascii_case(name);
    if let Some((i, _)) = goods.iter().find(|(_, g)| g.text("NAME").is_some_and(same)) {
        return Ok(i as i32);
    }
    if same("none") {
        return Ok(-1);
    }
    if same("disable") {
        return Ok(-2);
    }
    Err(format!("no good named {name:?}"))
}

/// **The 50 goods**, `TypeIndex` `0x000..0x032`, as `GoodType::walk_rules_data@0066fab0`
/// writes them (§16.5): `ObjectType::walk_rules_data`'s head, name, object
/// block and two lists, then `GoodTypeData` `undiscovered_cost_good`
/// through `exclude_ctw` (+0x2b4..+0x2f8). `GoodType::GoodType@0066ff80`
/// zeroes that tail over `ObjectType::ObjectType`'s defaults, and
/// `GoodType::init@0066ea20` reads `resourcerules.xml`'s `RESOURCE` twice:
/// - the first pass: `type` the index, the name from `NAME`, `X_SIZE` and
///   `Y_SIZE` (at least 1) into the object block's `x_size`/`y_size`,
///   `BLOCK` and `EXCLUDE_CTW` (at least 0), and `PREQ0`, `PREQ1` and `OBS`
///   by `tech_key`;
/// - the second: a basic resource's five `*_GOOD` by [`good_key`] and five
///   `*_RATE` by `String::fraction(…, 0x100)`, its `bonus_type` −1 and
///   `bonus_num` 0; a rare good's `BONUS_TYPEk` by `good_key` and
///   `BONUS_NUMk` by `get_text_num(…, -1)`; and `largest_gather` 0.
///
/// Then `Lands::init` runs `GoodType::compute_largest_gather@0066e920` on
/// the six basic resources alone (its loop ends at `0x18`, six pointers), so
/// theirs is `sim::world::largest_gather`'s 1 and the rares' stays 0.
pub fn goods(inst: &crate::Install, types: &crate::pdb::Types) -> Result<Vec<u8>, String> {
    let goods = inst.resources().map_err(|e| e.to_string())?;
    let techs = inst.techs().map_err(|e| e.to_string())?;
    let count = TYPE_CLASSES[0].1;
    if goods.len() != count {
        return Err(format!("{} RESOURCE elements, not {count}", goods.len()));
    }
    let object = types
        .members("ObjectTypeData")
        .ok_or("no ObjectTypeData in rise.pdb")?;
    let obj_from = object
        .iter()
        .find(|m| m.name == "obj_masks")
        .ok_or("no ObjectTypeData::obj_masks")?
        .offset;
    let members = types
        .members("GoodTypeData")
        .ok_or("no GoodTypeData in rise.pdb")?;
    let member = |name: &str| {
        members
            .iter()
            .find(|m| m.name == name)
            .ok_or(format!("no GoodTypeData::{name}"))
    };
    let (tail_from, ctw) = (
        member("undiscovered_cost_good")?.offset,
        member("exclude_ctw")?,
    );
    let tail_to = ctw.offset + ctw.size;
    let size = types
        .size_of("GoodTypeData")
        .ok_or("no sizeof(GoodTypeData)")?;
    let mut out = Vec::new();
    for (i, r) in goods.iter() {
        let index = i as i32;
        let text = |tag: &str| r.text(tag).map(str::trim).unwrap_or("");
        let mut head = TypeHead::new(types)?;
        head.set("type", 0, index)?;
        head.set("preq", 0, tech_key(&techs, text("PREQ0"))?)?;
        head.set("preq", 1, tech_key(&techs, text("PREQ1"))?)?;
        head.set("obs", 0, tech_key(&techs, text("OBS"))?)?;
        out.extend(head.wire()?);
        walk_string(&mut out, text("NAME"));
        let mut block = object_defaults(types)?;
        for (name, tag) in [("x_size", "X_SIZE"), ("y_size", "Y_SIZE")] {
            let m = object
                .iter()
                .find(|m| m.name == name)
                .ok_or(format!("no ObjectTypeData::{name}"))?;
            let at = m.offset - obj_from;
            block[at..at + 4].copy_from_slice(&text_num(r, tag).max(1).to_le_bytes());
        }
        out.extend(block);
        // `is_list` and `is_strict_list`: two empty `SimpleArray<u16>`.
        out.extend([0u8; 8]);
        let mut tail = vec![0u8; size];
        let mut put = |name: &str, k: usize, v: i32| -> Result<(), String> {
            let m = member(name)?;
            if k >= m.count.max(1) {
                return Err(format!("GoodTypeData::{name}[{k}] is past its {}", m.count));
            }
            let at = m.offset + k * m.width;
            tail[at..at + m.width].copy_from_slice(&v.to_le_bytes()[..m.width]);
            Ok(())
        };
        put("block", 0, text_num(r, "BLOCK").max(0))?;
        put("exclude_ctw", 0, text_num(r, "EXCLUDE_CTW").max(0))?;
        if index < NUM_RESOURCES {
            for (field, tag) in [
                ("undiscovered_cost", "UNDISC_COST"),
                ("obsolete_cost", "OBS_COST"),
                ("undiscovered_support", "UNDISC_SUPPORT"),
                ("obsolete_support", "OBS_SUPPORT"),
                ("obsolete_production", "OBS_PROD"),
            ] {
                put(
                    &format!("{field}_good"),
                    0,
                    good_key(&goods, text(&format!("{tag}_GOOD")))?,
                )?;
                let rate = text(&format!("{tag}_RATE"));
                let rate = crate::Scalar::parse(rate)
                    .ok_or(format!("{tag}_RATE {rate:?} is not a fraction"))?
                    .fraction(0x100);
                put(&format!("{field}_rate"), 0, rate)?;
            }
            put("bonus_type", 0, -1)?;
            put("bonus_type", 1, -1)?;
            put("largest_gather", 0, sim::world::largest_gather(i))?;
        } else {
            for k in 0..2 {
                put(
                    "bonus_type",
                    k,
                    good_key(&goods, text(&format!("BONUS_TYPE{k}")))?,
                )?;
                put("bonus_num", k, text_num(r, &format!("BONUS_NUM{k}")))?;
            }
        }
        out.extend(&tail[tail_from..tail_to]);
    }
    Ok(out)
}

/// `SimpleArray<u16>::walk_data@00476610`'s wire form as
/// `ObjectType::init_is_list@00661dd0` leaves a list: the count, then (when
/// it is not zero) the capacity, which grows by one per push and so equals
/// the count, the grow step 1, the flags byte 0, and the entries.
fn walk_list(out: &mut Vec<u8>, list: &[i32]) {
    out.extend((list.len() as u32).to_le_bytes());
    if list.is_empty() {
        return;
    }
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.push(0);
    for t in list {
        out.extend((*t as u16).to_le_bytes());
    }
}

// The first building's `TypeIndex` (`0x19e`, `Types::init`'s third range).
use crate::load::BASE_BUILDTYPES;

/// `String::number`: the leading integer of `s` (an optional sign, then
/// digits), 0 when there is none.
fn leading_int(s: &str) -> i32 {
    let s = s.trim_start();
    let sign = usize::from(s.starts_with(['-', '+']));
    let end = sign + s[sign..].bytes().take_while(u8::is_ascii_digit).count();
    s[..end].parse().unwrap_or(0)
}

/// `String::convert_int` of a tag's text, or −1 when the text is empty:
/// `BuildType::init`'s inline read of `SUPPORTVALUEk`, `PLUNDER` and
/// `BEHIND_HEIGHT`.
fn convert_or_minus_one(r: &crate::Record, tag: &str) -> i32 {
    match r.text(tag) {
        None | Some("") => -1,
        Some(t) => leading_int(t),
    }
}

/// A `0`/`1` string read most significant first, as `BuildType::init`
/// reads `TRIBE_MASK`: the leading run of binary digits.
fn binary(s: &str) -> i32 {
    s.bytes()
        .take_while(|c| matches!(c, b'0' | b'1'))
        .fold(0i32, |m, c| m.wrapping_mul(2) + i32::from(c - b'0'))
}

/// `OBJ_MASKS` as `BuildType::init` folds it: upper-cased, `A`..`Z` bits
/// 0..25, `1`..`9` bits 26 on; any other character takes `c − 'A'`'s low
/// five bits.
fn obj_mask_letters(s: &str) -> i32 {
    let mut m = 0u32;
    for c in s.to_uppercase().encode_utf16() {
        let bit = if (0x31..=0x39).contains(&c) {
            u32::from(c) - 0x17
        } else {
            u32::from(c).wrapping_sub(0x41)
        };
        m |= 1 << (bit & 0x1f);
    }
    m as i32
}

/// **The 129 buildings**, `TypeIndex` `0x19e..0x21f`, as `BuildType::walk_rules_data@00631f50`
/// writes them (§16.6): `ObjectType::walk_rules_data`'s head, name, object
/// block and two lists, then `BuildTypeData` `town_hits` through
/// `civ_graph_mask` (+0x2b4..+0x2e5). `Types::init@00669cc0` runs
/// `BuildType::init@00632340` over `buildingrules.xml`'s `BUILDING`s twice
/// (the first pass the names, `upgrade` and `to` −1; the second every
/// other field), then each building's `domain` by `set_domain` and the
/// upgrade-line bit on both ends of a `FROM`.
pub fn builds(
    inst: &crate::Install,
    loaded: &Loaded,
    types: &crate::pdb::Types,
) -> Result<Vec<u8>, String> {
    let builds = inst.buildings().map_err(|e| e.to_string())?;
    let techs = inst.techs().map_err(|e| e.to_string())?;
    let goods = inst.resources().map_err(|e| e.to_string())?;
    let count = TYPE_CLASSES[2].1;
    if builds.len() != count || loaded.build_types.len() != count {
        return Err(format!("{} BUILDING elements, not {count}", builds.len()));
    }
    let object = types
        .members("ObjectTypeData")
        .ok_or("no ObjectTypeData in rise.pdb")?;
    let obj_from = object
        .iter()
        .find(|m| m.name == "obj_masks")
        .ok_or("no ObjectTypeData::obj_masks")?
        .offset;
    let members = types
        .members("BuildTypeData")
        .ok_or("no BuildTypeData in rise.pdb")?;
    let member = |name: &str| {
        members
            .iter()
            .find(|m| m.name == name)
            .ok_or(format!("no BuildTypeData::{name}"))
    };
    let (tail_from, civ) = (member("town_hits")?.offset, member("civ_graph_mask")?);
    let tail_to = civ.offset + civ.size;
    let size = types
        .size_of("BuildTypeData")
        .ok_or("no sizeof(BuildTypeData)")?;
    let records: Vec<&crate::Record> = builds.iter().map(|(_, r)| r).collect();
    let text = |i: usize, tag: &str| records[i].text(tag).map(str::trim).unwrap_or("");
    let key = |t: &str| {
        crate::load::build_key(&loaded.build_type_names, t)
            .ok_or(format!("no building named {t:?}"))
    };
    // The second pass's cross-record stores, in record order: `B[from].to`
    // unless this record is a hero (`OBJ_MASKS` bit 0x4000000), and
    // `B[from].upgrade` when this record's written `BUILD_FLAGS` carries
    // `c` (bit 2, the value 4); then this record's own `upgrade` is its `JUMP` when one
    // is named.
    let mut to = vec![-1i32; count];
    let mut upgrade = vec![-1i32; count];
    for i in 0..count {
        let index = BASE_BUILDTYPES + i as i32;
        let from = key(text(i, "FROM"))?;
        let hero = obj_mask_letters(text(i, "OBJ_MASKS")) & 0x0400_0000 != 0;
        if !hero && from >= 0 {
            let f = (from - BASE_BUILDTYPES) as usize;
            to[f] = index;
            if sim::cities::build::flags::parse(text(i, "BUILD_FLAGS").to_lowercase().as_str()) & 4
                != 0
            {
                upgrade[f] = index;
            }
        }
        let jump = key(text(i, "JUMP"))?;
        if jump >= 0 {
            upgrade[i] = jump;
        }
    }
    let mut out = Vec::new();
    for i in 0..count {
        let r = records[i];
        let index = BASE_BUILDTYPES + i as i32;
        let num = |tag: &str| text_num(r, tag);
        let mut head = TypeHead::new(types)?;
        head.set("type", 0, index)?;
        head.set("job_time", 0, num("JOB_TIME"))?;
        head.set("res_time", 0, num("JOB_TIME"))?;
        head.set("tribe_mask", 0, binary(text(i, "TRIBE_MASK")))?;
        head.set("cat", 0, *loaded.build_cat.get(i).ok_or("no build_cat")?)?;
        let mut costs = [0; 6];
        crate::load::load_cost(text(i, "COST"), &mut costs);
        for (k, c) in costs.iter().enumerate() {
            head.set("costs", k, *c)?;
        }
        for k in 0..3 {
            head.set("preq", k, tech_key(&techs, text(i, &format!("PREQ{k}")))?)?;
        }
        let from = key(text(i, "FROM"))?;
        head.set("from", 0, from)?;
        head.set("where", 0, if from >= 0 { from } else { -1 })?;
        head.set("upgrade", 0, upgrade[i])?;
        head.set("jump", 0, key(text(i, "JUMP"))?)?;
        head.set("obs", 0, tech_key(&techs, text(i, "OBSOLETE"))?)?;
        head.set("grid_x", 0, num("GRID_X"))?;
        head.set("grid_y", 0, num("GRID_Y"))?;
        out.extend(head.wire()?);
        walk_string(&mut out, text(i, "NAME"));
        let mut block = object_defaults(types)?;
        let flags = loaded.build_types[i].flags as i32;
        let range = text(i, "RANGE");
        let min_range = leading_int(range);
        let max_range = match range.find('-') {
            Some(at) => leading_int(&range[at + 1..]),
            None => min_range,
        };
        let mut set = |name: &str, k: usize, v: i32| -> Result<(), String> {
            let m = object
                .iter()
                .find(|m| m.name == name)
                .ok_or(format!("no ObjectTypeData::{name}"))?;
            let at = m.offset - obj_from + k * m.width;
            block[at..at + m.width].copy_from_slice(&v.to_le_bytes()[..m.width]);
            Ok(())
        };
        set("obj_masks", 0, obj_mask_letters(text(i, "OBJ_MASKS")))?;
        set("attack", 0, num("ATTACK").wrapping_mul(10))?;
        for (name, tag) in [
            ("to_hit", "TO_HIT"),
            ("attenuate", "ATTENUATE"),
            ("recharge", "RECHARGE"),
            ("splash_area", "SPLASH_AREA"),
            ("splash_percent", "SPLASH_PERCENT"),
            ("ammo_per_att", "AMMO_PER_ATT"),
            ("proj_speed", "PROJ_SPEED"),
            ("hits", "HITS"),
            ("armor", "ARMOR"),
            ("los", "LOS"),
            ("science_los", "SCIENCE_LOS"),
            ("x_size", "X_SIZE"),
            ("y_size", "Y_SIZE"),
            ("fly_high", "FLY_HIGH"),
            ("fly_low", "FLY_LOW"),
        ] {
            set(name, 0, num(tag))?;
        }
        // `Types::finalize_grafting@00669840`: every building's `age` is its
        // `ObjectTypeData::get_age_slow@00661a00`, the loader's `age_of_tree`.
        let age = loaded.build_types[i]
            .combat
            .as_ref()
            .ok_or("no combat profile")?
            .age;
        set("age", 0, age)?;
        set("min_range", 0, min_range)?;
        set("max_range", 0, max_range)?;
        // `BuildType::set_domain@00633390`, from the written `b` and `a`.
        set(
            "domain",
            0,
            if flags & 2 != 0 { (flags & 1) + 1 } else { 0 },
        )?;
        for k in 0..2 {
            set(
                "support",
                k,
                good_key(&goods, text(i, &format!("SUPPORT{k}")))?,
            )?;
            set(
                "support_cost",
                k,
                convert_or_minus_one(r, &format!("SUPPORTVALUE{k}")),
            )?;
        }
        out.extend(block);
        // `ObjectType::init_is_list@00661dd0`: every `TypeIndex` this
        // building `is` (itself and its `FROM` chain), ascending, and the
        // strict list, itself alone.
        let mut is_list = vec![index];
        let mut cur = from;
        while cur >= 0 && is_list.len() <= count {
            is_list.push(cur);
            cur = key(text((cur - BASE_BUILDTYPES) as usize, "FROM"))?;
        }
        is_list.sort_unstable();
        walk_list(&mut out, &is_list);
        walk_list(&mut out, &[index]);
        let mut tail = vec![0u8; size];
        let mut put = |name: &str, v: i32| -> Result<(), String> {
            let m = member(name)?;
            tail[m.offset..m.offset + m.width].copy_from_slice(&v.to_le_bytes()[..m.width]);
            Ok(())
        };
        put("town_hits", num("TOWN_HITS"))?;
        put("min_city_size", 0)?;
        put("misery_rate", num("MISERY"))?;
        put("build_flags", flags)?;
        put("most_shots", num("MOST_SHOTS"))?;
        put("garrison_max", num("GARRISON_MAX"))?;
        put("base_arrows", num("BASE_ARROWS"))?;
        put("wonder_val", num("WONDER_VAL"))?;
        put("plunder_value", convert_or_minus_one(r, "PLUNDER"))?;
        put("plunder_good", good_key(&goods, text(i, "PLUNDER_GOOD"))?)?;
        put("behind_height", convert_or_minus_one(r, "BEHIND_HEIGHT"))?;
        put("to", to[i])?;
        put("civ_graph_mask", 0)?;
        out.extend(&tail[tail_from..tail_to]);
    }
    Ok(out)
}

// The first unit's `TypeIndex` (`0x32`, `Types::init`'s second range).
use crate::load::BASE_UNITTYPES;

/// The first of the twelve gaia animals (`0x192`): `init_is_list` and
/// `Types::finalize_grafting@00669840` stop short of them, so their lists
/// stay empty and their `age` and `military_level` keep −1.
const BASE_GAIATYPES: i32 = 0x192;

/// `ObjectType::load_support@00661160`'s fold of a `SUPPORT` text: up to
/// two `/`-separated segments, each a leading integer and the letter after
/// its digits (`t` slot 1, `g` 2, `k` 3, `m` 4, `o` 5, any other 0); a zero
/// amount is skipped. The pairs start at −1 and 0.
fn load_support(text: &str) -> ([i32; 2], [i32; 2]) {
    let (mut good, mut cost) = ([-1; 2], [0; 2]);
    let mut n = 0;
    for seg in text.split('/') {
        let amount = leading_int(seg);
        if amount != 0 {
            let rest = seg.trim_start();
            let rest = rest.trim_start_matches(['-', '+']);
            let letter = rest
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .chars()
                .next();
            good[n] = match letter {
                Some('t') => 1,
                Some('g') => 2,
                Some('k') => 3,
                Some('m') => 4,
                Some('o') => 5,
                _ => 0,
            };
            cost[n] = amount;
            n += 1;
        }
        if n > 1 {
            break;
        }
    }
    (good, cost)
}

/// `OBJ_MASK` as `UnitType::init@0061ab50` folds it: upper-cased, `A`..`Z`
/// bits 0..25, `1`..`9` bits 26 on, anything else skipped.
fn unit_mask_letters(s: &str) -> u32 {
    s.to_uppercase().chars().fold(0, |m, c| match c {
        'A'..='Z' => m | 1 << (c as u32 - 'A' as u32),
        '1'..='9' => m | 1 << (c as u32 - 0x17),
        _ => m,
    })
}

/// `JOB_EXTRA_TIME` as `UnitType::init` reads it: `_wtoi` of the text
/// times 100, over `_wtoi` of what follows its first `/` (1 without one, and
/// 0 when that is 0); an empty text is 0.
fn job_extra_time(text: &str) -> i32 {
    if text.is_empty() {
        return 0;
    }
    let num = leading_int(text);
    let den = match text.find('/') {
        None => 1,
        Some(at) => leading_int(&text[at + 1..]),
    };
    if den == 0 {
        0
    } else {
        num.wrapping_mul(100) / den
    }
}

/// `Type::lookup_display_name@006677f0`, which `Type::set_name` stores
/// into `display_name` (+0x74): the `STRING` under the class's element of
/// `typenames.xml` whose `hash` is the name's case-sensitive
/// `String::generate_hash`, when its text is not empty; else the name
/// itself (the original then appends the name to the file, which this
/// does not). The one unit it renames on the shipped files is
/// `Arqimmortal`, whose hash is the second `Arquebus Immortal`'s.
pub fn lookup_display_name(
    typenames: &str,
    primes: &[u32],
    section: &str,
    name: &str,
) -> Result<String, String> {
    let doc = roxmltree::Document::parse(typenames).map_err(|e| format!("typenames.xml: {e}"))?;
    let want = hash_sensitive(primes, name).to_string();
    let found = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name(section))
        .and_then(|sec| {
            sec.children()
                .find(|n| n.has_tag_name("STRING") && n.attribute("hash") == Some(want.as_str()))
        })
        .and_then(|n| n.text())
        .filter(|t| !t.is_empty());
    Ok(found.unwrap_or(name).to_string())
}

/// The lobby a recording was played in, as the tech tree reads it: its
/// `STARTING_TECHNOLOGY`, `STARTING_TECHNOLOGY2` and `ENDING_TECHNOLOGY`
/// (options 16, 17, 18), its `GAME_RULES` (option 6), and "No Unique Units"
/// (`info.flags & 8`).
///
/// The game rules are there for one arm: under 8, Barbarians at the Gates,
/// `TypeData::get_preq@00668700` starts from the smaller of the two starts, so
/// the unit levels a file carries do too (item 5728, `docs/RECGAME.md`
/// §285.5).
pub fn setup_of(rec: &crate::recgame::RecGame) -> sim::tech::Setup {
    setup_from(&rec.options, rec.flags)
}

/// [`setup_of`] from the header's option bytes and `GameInfo.flags`.
pub fn setup_from(options: &[u8; 30], flags: u32) -> sim::tech::Setup {
    sim::tech::Setup {
        starting_age: i32::from(options[16]),
        starting_age2: i32::from(options[17]),
        ending: i32::from(options[18]),
        rules: sim::tech::Rules::from_game_rules(i32::from(options[6])),
        no_unique_units: flags & 8 != 0,
        ..sim::tech::Setup::STANDARD
    }
}

/// **The 364 units**, `TypeIndex` `0x32..0x19e`, as `UnitType::walk_rules_data@0061d190`
/// writes them (§16.7): `ObjectType::walk_rules_data`'s head, name, object
/// block and two lists, then `UnitTypeData` `unit_flags..=role`
/// (+0x2b4..+0x2cc), `carry..=military_level` (+0x2d4..+0x2e0) and
/// `research_premium_cost` through `relative_value[352]` (+0x2e0..+0x5d4).
/// `fire_proj` and `second_max_range` are not walked.
///
/// `UnitType::init@0061ab50`'s first passes read each record's own `NAME`,
/// `WHERE`, `FROM`, `JUMP`, `TRIBE_MASK` and `GRAFT`; the second reads every
/// other column from the record's name-group leader (`load::name_group_leaders`).
/// `Types::finalize_grafting@00669840` then writes `tribe_mask`, `age` and
/// `military_level` **in the game's lobby**, so the class is built for a
/// [`sim::tech::Setup`]: `military_level` is the field 274 records take two
/// values of across the recordings on disk, by `STARTING_TECHNOLOGY`.
pub fn units(
    inst: &crate::Install,
    loaded: &Loaded,
    types: &crate::pdb::Types,
    primes: &[u32],
    setup: &sim::tech::Setup,
) -> Result<Vec<u8>, String> {
    use crate::load::{UNIT_BLOCK_RADIUS, UNIT_FORMATION_SPACING, UNIT_GUY_SPACING};
    let typenames = std::fs::read_to_string(inst.root().join("Data/typenames.xml"))
        .map_err(|e| format!("Data/typenames.xml: {e}"))?;
    let units = inst.units().map_err(|e| e.to_string())?;
    let techs = inst.techs().map_err(|e| e.to_string())?;
    let count = TYPE_CLASSES[1].1;
    if units.len() != count || loaded.unit_types.len() != count {
        return Err(format!("{} UNIT elements, not {count}", units.len()));
    }
    let object = types
        .members("ObjectTypeData")
        .ok_or("no ObjectTypeData in rise.pdb")?;
    let obj_from = object
        .iter()
        .find(|m| m.name == "obj_masks")
        .ok_or("no ObjectTypeData::obj_masks")?
        .offset;
    let members = types
        .members("UnitTypeData")
        .ok_or("no UnitTypeData in rise.pdb")?;
    let member = |name: &str| {
        members
            .iter()
            .find(|m| m.name == name)
            .ok_or(format!("no UnitTypeData::{name}"))
    };
    let size = types
        .size_of("UnitTypeData")
        .ok_or("no sizeof(UnitTypeData)")?;
    let records: Vec<&crate::Record> = units.iter().map(|(_, r)| r).collect();
    let leader = crate::load::name_group_leaders(&loaded.unit_names);
    let own = |i: usize, tag: &str| records[i].text(tag).map(str::trim).unwrap_or("");
    let lead = |i: usize, tag: &str| records[leader[i]].text(tag).map(str::trim).unwrap_or("");
    let num = |i: usize, tag: &str| text_num(records[leader[i]], tag);
    let ukey = |t: &str| {
        crate::load::unit_key(&loaded.unit_type_names, t).ok_or(format!("no unit named {t:?}"))
    };
    let bkey = |t: &str| {
        crate::load::build_key(&loaded.build_type_names, t)
            .ok_or(format!("no building named {t:?}"))
    };
    let from: Vec<i32> = (0..count)
        .map(|i| ukey(own(i, "FROM")))
        .collect::<Result<_, _>>()?;
    let graft: Vec<i32> = (0..count)
        .map(|i| ukey(own(i, "GRAFT")))
        .collect::<Result<_, _>>()?;
    let masks: Vec<u32> = (0..count)
        .map(|i| unit_mask_letters(lead(i, "OBJ_MASK")))
        .collect();
    let letters: Vec<u32> = (0..count)
        .map(|i| crate::load::unit_flags(&lead(i, "FLAGS").to_lowercase()))
        .collect();
    let at = |t: i32| (t - BASE_UNITTYPES) as usize;
    // The second pass's cross-record stores, in record order: the `FROM`'s
    // `upgrade` is this unit unless it is a hero, when it has no graft, its
    // `FROM` has one, or its letters carry `h`; then a grafted unit takes its
    // graft's grid cell and, lacking an `upgrade`, its graft's. The fourth
    // pass stores the `FROM`'s `upgrade` again, by the same test.
    let mut upgrade = vec![-1i32; count];
    let mut grid: Vec<(i32, i32)> = vec![(0, 0); count];
    let feeds_from = |i: usize| -> bool {
        let f = from[i];
        f >= 0
            && masks[i] & 0x0400_0000 == 0
            && (graft[i] < 0 || graft[at(f)] >= 0 || letters[i] & 0x80 != 0)
    };
    for i in 0..count {
        grid[i] = (num(i, "GRID_X") as i8 as i32, num(i, "GRID_Y") as i8 as i32);
        if feeds_from(i) {
            upgrade[at(from[i])] = BASE_UNITTYPES + i as i32;
        }
        if graft[i] >= 0 {
            grid[i] = grid[at(graft[i])];
            if upgrade[i] < 0 {
                upgrade[i] = upgrade[at(graft[i])];
            }
        }
    }
    for i in 0..count {
        if feeds_from(i) {
            upgrade[at(from[i])] = BASE_UNITTYPES + i as i32;
        }
    }
    // `ObjectTypeData::is_slow@00661ae0`, unlenient: `is(x, 0)` is the type,
    // its graft, or what its `FROM` is; `is(x, 1)` the type, or its graft
    // when that graft's `unit_flags` lack `0x1000000`.
    fn is_of(t: usize, from: &[i32], graft: &[i32], out: &mut std::collections::BTreeSet<i32>) {
        out.insert(BASE_UNITTYPES + t as i32);
        if graft[t] >= 0 {
            out.insert(graft[t]);
        }
        if from[t] >= 0 && out.len() <= from.len() {
            is_of((from[t] - BASE_UNITTYPES) as usize, from, graft, out);
        }
    }
    let mut out = Vec::new();
    for i in 0..count {
        let index = BASE_UNITTYPES + i as i32;
        let u = &loaded.unit_types[i];
        if u.type_index != index {
            return Err(format!("unit {i} is TypeIndex {:#x}", u.type_index));
        }
        let gaia = index >= BASE_GAIATYPES;
        let attack = num(i, "ATTACK").wrapping_mul(10);
        let mut head = TypeHead::new(types)?;
        head.set("type", 0, index)?;
        head.set("job_time", 0, num(i, "JOB_TIME"))?;
        head.set("res_time", 0, num(i, "JOB_TIME"))?;
        let mask = match u.tree {
            Some(t) => loaded.tree.live_tribe_mask(setup, t) as i32,
            None => binary(own(i, "TRIBE_MASK")),
        };
        head.set("tribe_mask", 0, mask)?;
        head.set("cat", 0, u.cols.cat)?;
        let mut costs = [0; 6];
        crate::load::load_cost(lead(i, "COST"), &mut costs);
        for (k, c) in costs.iter().enumerate() {
            head.set("costs", k, *c)?;
        }
        let preq0 = tech_key(&techs, lead(i, "PREQ0"))?;
        let mut preq1 = tech_key(&techs, lead(i, "PREQ1"))?;
        if preq0 >= 0 && preq1 == -1 && (0x220..0x227).contains(&preq0) && attack != 0 {
            preq1 = preq0 + 0x1c;
        }
        head.set("preq", 0, preq0)?;
        head.set("preq", 1, preq1)?;
        head.set("from", 0, from[i])?;
        head.set("where", 0, bkey(own(i, "WHERE"))?)?;
        head.set("upgrade", 0, upgrade[i])?;
        head.set("jump", 0, ukey(own(i, "JUMP"))?)?;
        head.set("grid_x", 0, grid[i].0)?;
        head.set("grid_y", 0, grid[i].1)?;
        out.extend(head.wire()?);
        walk_string(
            &mut out,
            &lookup_display_name(&typenames, primes, "UNITS", own(i, "NAME"))?,
        );

        let mut block = object_defaults(types)?;
        let mut set = |name: &str, k: usize, v: i32| -> Result<(), String> {
            let m = object
                .iter()
                .find(|m| m.name == name)
                .ok_or(format!("no ObjectTypeData::{name}"))?;
            let at = m.offset - obj_from + k * m.width;
            block[at..at + m.width].copy_from_slice(&v.to_le_bytes()[..m.width]);
            Ok(())
        };
        let range = lead(i, "RANGE");
        let min_range = leading_int(range);
        let mut max_range = match range.find('-') {
            Some(at) => leading_int(&range[at + 1..]),
            None => min_range,
        };
        if letters[i] & 0x400 != 0 {
            max_range = 0;
        }
        let mut proj_speed = num(i, "PROJ_SPEED");
        if attack != 0 && max_range != 0 && proj_speed == 0 {
            proj_speed = 200;
        }
        let domain = {
            let d = lead(i, "DOMAIN").to_lowercase();
            if d.contains("sea") || d.contains("water") {
                1
            } else if d.contains("air") {
                2
            } else {
                0
            }
        };
        let circle = num(i, "CIRCLE_RADIUS").min(10);
        let block_raw = num(i, "BLOCK_RADIUS");
        let guy_spacing = num(i, "GUY_SPACING").wrapping_mul(UNIT_GUY_SPACING);
        let squad = 1;
        let guy_radius = block_raw.wrapping_mul(UNIT_BLOCK_RADIUS);
        let big_radius = (squad - 1) * guy_spacing / 2 + guy_radius;
        set("obj_masks", 0, masks[i] as i32)?;
        set("attack", 0, attack)?;
        set("to_hit", 0, num(i, "TO_HIT"))?;
        set("attenuate", 0, num(i, "ATTENUATE").wrapping_abs())?;
        set("recharge", 0, num(i, "RECHARGE"))?;
        set("min_range", 0, min_range)?;
        set("max_range", 0, max_range)?;
        set("splash_area", 0, num(i, "SPLASH"))?;
        set("splash_percent", 0, num(i, "SPLASH_PERCENT"))?;
        set("ammo_per_att", 0, num(i, "AMMO_PER_ATT"))?;
        set("proj_speed", 0, proj_speed)?;
        set("hits", 0, num(i, "HITS"))?;
        set("armor", 0, num(i, "ARMOR"))?;
        set("domain", 0, domain)?;
        set("los", 0, num(i, "LOS"))?;
        set("science_los", 0, num(i, "SCIENCE_LOS"))?;
        set("guy_spacing", 0, guy_spacing)?;
        set(
            "x_spacing",
            0,
            num(i, "X_SPACING").wrapping_mul(UNIT_FORMATION_SPACING),
        )?;
        set(
            "y_spacing",
            0,
            num(i, "Y_SPACING").wrapping_mul(UNIT_FORMATION_SPACING),
        )?;
        set("x_size", 0, circle)?;
        set("y_size", 0, circle)?;
        set("guy_radius", 0, guy_radius)?;
        set("block_radius", 0, guy_radius)?;
        set("big_radius", 0, big_radius)?;
        set("new_block_radius", 0, block_raw)?;
        set("new_big_radius", 0, big_radius / UNIT_BLOCK_RADIUS)?;
        set("fly_high", 0, num(i, "FLY_HIGH"))?;
        set("fly_low", 0, num(i, "FLY_LOW"))?;
        set("block_points", 0, if block_raw > 1 { 12 } else { 8 })?;
        set("graft", 0, graft[i])?;
        let (good, cost) = load_support(lead(i, "SUPPORT"));
        for k in 0..2 {
            set("support", k, good[k])?;
            set("support_cost", k, cost[k])?;
        }
        let age = match (gaia, u.tree) {
            (false, Some(t)) => loaded.tree.age_in(setup, t),
            _ => -1,
        };
        set("age", 0, age)?;
        out.extend(block);

        if gaia {
            out.extend([0u8; 8]);
        } else {
            let mut is = std::collections::BTreeSet::new();
            is_of(i, &from, &graft, &mut is);
            let is: Vec<i32> = is.into_iter().collect();
            walk_list(&mut out, &is);
            let mut strict = vec![index];
            let g = graft[i];
            if g >= 0 && loaded.unit_types[at(g)].cols.unit_flags & 0x0100_0000 == 0 {
                strict.push(g);
                strict.sort_unstable();
            }
            walk_list(&mut out, &strict);
        }

        let mut tail = vec![0u8; size];
        let mut put = |name: &str, k: usize, v: i32| -> Result<(), String> {
            let m = member(name)?;
            let at = m.offset + k * m.width;
            tail[at..at + m.width].copy_from_slice(&v.to_le_bytes()[..m.width]);
            Ok(())
        };
        put("unit_flags", 0, u.cols.unit_flags as i32)?;
        put("unit_flags2", 0, u.cols.unit_flags2 as i32)?;
        put("mode", 0, 0)?;
        put("moves", 0, num(i, "MOVES"))?;
        put(
            "turn_speed",
            0,
            sim::movement::degrees_to_angle(num(i, "TURN_SPEED")).0,
        )?;
        put("role", 0, u.cols.role as i32)?;
        put("carry", 0, num(i, "CARRY"))?;
        put("carry_size", 0, num(i, "CARRY_SIZE"))?;
        let level = match (gaia, u.tree) {
            (false, Some(t)) => loaded.tree.military_level_in(setup, t),
            _ => -1,
        };
        put("military_level", 0, level)?;
        let fraction =
            |tag: &str| crate::Scalar::parse(lead(i, tag)).map_or(0, |s| s.fraction(0x100));
        put(
            "research_premium_cost",
            0,
            fraction("RESEARCH_PREMIUM_COST"),
        )?;
        put(
            "research_premium_time",
            0,
            fraction("RESEARCH_PREMIUM_TIME"),
        )?;
        put(
            "job_extra_time",
            0,
            job_extra_time(lead(i, "JOB_EXTRA_TIME")),
        )?;
        put("mana", 0, num(i, "MANA"))?;
        put("control_cost", 0, num(i, "POP"))?;
        put("progression", 0, num(i, "PROGRESSION"))?;
        let circles = num(i, "PUSH_CIRCLES").clamp(1, 100);
        let push = if circles == 1 {
            block_raw
        } else {
            num(i, "PUSH_SIZE").clamp(1, 100)
        };
        put("push_size", 0, push.wrapping_mul(UNIT_BLOCK_RADIUS))?;
        put("push_circles", 0, circles)?;
        put(
            "target_size",
            0,
            num(i, "TARGET_SIZE").wrapping_mul(UNIT_BLOCK_RADIUS),
        )?;
        put("squad_size", 0, squad)?;
        put("uber_size", 0, num(i, "UBER_SIZE"))?;
        put("crew_size", 0, num(i, "CREW_SIZE"))?;
        put("base_form", 0, 0)?;
        for k in 0..(BASE_GAIATYPES - BASE_UNITTYPES) as usize {
            let v = sim::ai::relative_value::relative_value(&u.rel, &loaded.unit_types[k].rel);
            put("relative_value", k, v)?;
        }
        let span = |a: &str, z: &str| -> Result<std::ops::Range<usize>, String> {
            let z = member(z)?;
            Ok(member(a)?.offset..z.offset + z.size)
        };
        out.extend(&tail[span("unit_flags", "role")?]);
        out.extend(&tail[span("carry", "military_level")?]);
        out.extend(&tail[span("research_premium_cost", "relative_value")?]);
    }
    Ok(out)
}

/// The first spell's `TypeIndex` (`0x275`, `Types::init`'s sixth range).
pub const BASE_SPELLTYPES: i32 = 0x275;

/// `XMLElement::get_text_num(tag, -1)`: the element's leading integer, the
/// default when it is missing or empty.
fn text_num(r: &crate::Record, tag: &str) -> i32 {
    match r.text(tag).map(str::trim) {
        None | Some("") => -1,
        Some(t) => crate::Scalar::parse(t).map_or(-1, crate::Scalar::written_int),
    }
}

/// `Types::object_key@00668ae0`: `unit_key`, then `build_key`; anything else
/// is the loader's error, so it refuses here.
fn object_key(loaded: &Loaded, text: &str) -> Result<i32, String> {
    crate::load::unit_key(&loaded.unit_type_names, text)
        .or_else(|| crate::load::build_key(&loaded.build_type_names, text))
        .ok_or(format!("no object named {text:?}"))
}

/// **The 55 spells**, `TypeIndex` `0x275..0x2ac`, as `SpellType::walk_rules_data@00675400`
/// writes them (§16.2): the `TypeData` head, `display_name`, and
/// `SpellTypeData` `spell_flags` through `use[6]`. `SpellType::init@00674a80`
/// reads `craftrules.xml`'s `CRAFT` records in order: `JOB_TIME`,
/// `RES_TIME`, `GRID_X`, `GRID_Y` and `MANA` by `get_text_num(…, -1)`,
/// `DURATION` and `DURATION_UPGRADE` ×15, `SPELL_RANGE` ×0xc0, `FLAGS`
/// lower-cased into `UnitType`'s letter fold, `TRIBE_MASK` as binary, `COST`
/// and `COST2` (into `use`) by `Type::load_cost`, `FROM` and `FROM2` by
/// `object_key`, `PREQ0` by `tech_key`. `where` is a unit caster's own
/// `where`, a building caster itself, and −1 with no caster.
pub fn spells(
    inst: &crate::Install,
    loaded: &Loaded,
    types: &crate::pdb::Types,
) -> Result<Vec<u8>, String> {
    let crafts = inst
        .records_in("craftrules.xml", None, "CRAFT")
        .map_err(|e| e.to_string())?;
    let techs = inst.techs().map_err(|e| e.to_string())?;
    let count = TYPE_CLASSES[5].1;
    if crafts.len() != count {
        return Err(format!("{} CRAFT elements, not {count}", crafts.len()));
    }
    let members = types
        .members("SpellTypeData")
        .ok_or("no SpellTypeData in rise.pdb")?;
    let member = |name: &str| {
        members
            .iter()
            .find(|m| m.name == name)
            .ok_or(format!("no SpellTypeData::{name}"))
    };
    let (tail_from, use_at) = (member("spell_flags")?.offset, member("use")?);
    let tail_to = use_at.offset + use_at.size;
    let mut out = Vec::new();
    for (i, r) in crafts.iter() {
        let index = BASE_SPELLTYPES + i as i32;
        let text = |tag: &str| r.text(tag).map(str::trim).unwrap_or("");
        let mut head = TypeHead::new(types)?;
        head.set("type", 0, index)?;
        head.set("job_time", 0, text_num(r, "JOB_TIME"))?;
        head.set("res_time", 0, text_num(r, "RES_TIME"))?;
        head.set("grid_x", 0, text_num(r, "GRID_X"))?;
        head.set("grid_y", 0, text_num(r, "GRID_Y"))?;
        let from = object_key(loaded, text("FROM"))?;
        head.set("from", 0, from)?;
        head.set("preq", 0, tech_key(&techs, text("PREQ0"))?)?;
        let mut costs = [0; 6];
        crate::load::load_cost(text("COST"), &mut costs);
        for (k, c) in costs.iter().enumerate() {
            head.set("costs", k, *c)?;
        }
        // `TRIBE_MASK`: the leading run of `0`/`1`, most significant first.
        let mask = text("TRIBE_MASK")
            .bytes()
            .take_while(|c| matches!(c, b'0' | b'1'))
            .fold(0i32, |m, c| m.wrapping_mul(2) + i32::from(c - b'0'));
        head.set("tribe_mask", 0, mask)?;
        let unit = loaded.unit_of_type_index(from);
        let where_ = match (unit, loaded.build_of_type_index(from)) {
            (Some(u), _) => *loaded.unit_where.get(u).ok_or("no unit where")?,
            (None, Some(_)) => from,
            (None, None) => -1,
        };
        head.set("where", 0, where_)?;
        out.extend(head.wire()?);
        walk_string(&mut out, text("NAME"));
        let mut tail = vec![
            0u8;
            types
                .size_of("SpellTypeData")
                .ok_or("no sizeof(SpellTypeData)")?
        ];
        let mut put = |name: &str, k: usize, v: i32| -> Result<(), String> {
            let m = member(name)?;
            let at = m.offset + k * m.width;
            tail[at..at + m.width].copy_from_slice(&v.to_le_bytes()[..m.width]);
            Ok(())
        };
        put(
            "spell_flags",
            0,
            crate::load::unit_flags(&text("FLAGS").to_lowercase()) as i32,
        )?;
        put(
            "spell_range",
            0,
            text_num(r, "SPELL_RANGE").wrapping_mul(0xc0),
        )?;
        put("mana", 0, text_num(r, "MANA"))?;
        put("duration", 0, text_num(r, "DURATION").wrapping_mul(15))?;
        put(
            "duration_upgrade",
            0,
            text_num(r, "DURATION_UPGRADE").wrapping_mul(15),
        )?;
        put("from2", 0, object_key(loaded, text("FROM2"))?)?;
        let mut uses = [0; 6];
        crate::load::load_cost(text("COST2"), &mut uses);
        for (k, c) in uses.iter().enumerate() {
            put("use", k, *c)?;
        }
        out.extend(&tail[tail_from..tail_to]);
    }
    Ok(out)
}

/// The first library tech's `TypeIndex`: `0x227..0x243` are the 28 epoch
/// techs (`TypeData::is_epoch_type`), four lines of seven; `0x220..0x227`
/// are the seven ages.
pub const FIRST_EPOCH_TECH: i32 = 0x227;

/// A tech's `cat` as `TechType::set_research@0066cba0` writes it: an epoch
/// tech's line, `(index - 0x227) / 7`, the first line 3, the second 2, the
/// third 1, the fourth 0; every other tech 3.
pub fn tech_cat(index: i32) -> i32 {
    if !(FIRST_EPOCH_TECH..FIRST_EPOCH_TECH + 28).contains(&index) {
        return 3;
    }
    match (index - FIRST_EPOCH_TECH) / 7 {
        0 => 3,
        1 => 2,
        2 => 1,
        _ => 0,
    }
}

/// **The 85 techs**, `TypeIndex` `0x220..0x275`, as `TechType::walk_rules_data@0066d5c0`
/// writes them (§16.4): the `TypeData` head, `display_name`, `TechTypeData`
/// `age`, `ai[11]` and `leader_off` (+0x1c8..+0x1e3), and the eight
/// `alternate_name`s. Three writers fill them, in `Types::init@00669cc0`'s
/// order:
/// - `TechType::init@0066c7b0` reads `techrules.xml`'s `TECH`: `type`, the
///   name, `GRID_X`/`GRID_Y`, `PREQ0..2` and `SHOW0`/`SHOW1` by `tech_key`,
///   `AGE`, `job_time` = `res_time` = `JOB_TIME`, `COST` by
///   `Type::load_cost`, `TRIBE_MASK` by `String::binary`; it zeroes `ai` and
///   `leader_off`.
/// - `Types::init`'s `alternatenames.xml` pass gives each epoch tech, in file
///   order, its `EPOCHTYPE`'s eight `STRING`s.
/// - `TechType::set_research@0066cba0`, over the same `TECH` records, sets
///   `where` to `WHERE` by `build_key` and `cat` by [`tech_cat`].
///
/// `TechType::compute_ai_values@0066cdc0` then adds to `ai`: those sums are
/// the loader's own, `sim::ai::ai_load::compute_ai_values` run over the
/// install's units, buildings, techs, goods, spells and bonuses
/// (`Loaded::tree`), written as they stand (§16.4).
pub fn techs(
    inst: &crate::Install,
    loaded: &Loaded,
    types: &crate::pdb::Types,
) -> Result<Vec<u8>, String> {
    let techs = inst.techs().map_err(|e| e.to_string())?;
    let count = TYPE_CLASSES[4].1;
    if techs.len() != count {
        return Err(format!("{} TECH elements, not {count}", techs.len()));
    }
    let alternates = inst
        .records_in("alternatenames.xml", Some("ALTERNATENAMES"), "EPOCHTYPE")
        .map_err(|e| e.to_string())?;
    if alternates.len() != 28 {
        return Err(format!("{} EPOCHTYPE elements, not 28", alternates.len()));
    }
    let members = types
        .members("TechTypeData")
        .ok_or("no TechTypeData in rise.pdb")?;
    let member = |name: &str| {
        members
            .iter()
            .find(|m| m.name == name)
            .ok_or(format!("no TechTypeData::{name}"))
    };
    let (tail_from, off) = (member("age")?.offset, member("leader_off")?);
    let tail_to = off.offset + off.size;
    let mut out = Vec::new();
    for (i, r) in techs.iter() {
        let index = crate::load::BASE_TECHTYPES + i as i32;
        let text = |tag: &str| r.text(tag).map(str::trim).unwrap_or("");
        let mut head = TypeHead::new(types)?;
        head.set("type", 0, index)?;
        head.set("grid_x", 0, text_num(r, "GRID_X"))?;
        head.set("grid_y", 0, text_num(r, "GRID_Y"))?;
        for k in 0..3 {
            head.set("preq", k, tech_key(&techs, text(&format!("PREQ{k}")))?)?;
        }
        for k in 0..2 {
            head.set("show", k, tech_key(&techs, text(&format!("SHOW{k}")))?)?;
        }
        let job = text_num(r, "JOB_TIME");
        head.set("job_time", 0, job)?;
        head.set("res_time", 0, job)?;
        let mut costs = [0; 6];
        crate::load::load_cost(text("COST"), &mut costs);
        for (k, c) in costs.iter().enumerate() {
            head.set("costs", k, *c)?;
        }
        let mask = text("TRIBE_MASK")
            .bytes()
            .take_while(|c| matches!(c, b'0' | b'1'))
            .fold(0i32, |m, c| m.wrapping_mul(2) + i32::from(c - b'0'));
        head.set("tribe_mask", 0, mask)?;
        let where_ = crate::load::build_key(&loaded.build_type_names, text("WHERE"))
            .ok_or(format!("no building named {:?}", text("WHERE")))?;
        head.set("where", 0, where_)?;
        head.set("cat", 0, tech_cat(index))?;
        out.extend(head.wire()?);
        walk_string(&mut out, text("NAME"));
        let mut tail = vec![
            0u8;
            types
                .size_of("TechTypeData")
                .ok_or("no sizeof(TechTypeData)")?
        ];
        let age = member("age")?;
        tail[age.offset..age.offset + 4].copy_from_slice(&text_num(r, "AGE").to_le_bytes());
        let ai = member("ai")?;
        let sums = loaded
            .tech_tree
            .get(i)
            .map(|&t| loaded.tree.types[t].ai)
            .ok_or(format!("tech record {i} has no tree id"))?;
        if ai.count != sums.len() || ai.width != 2 {
            return Err(format!(
                "TechTypeData::ai is {}×{}, not 11 shorts",
                ai.count, ai.width
            ));
        }
        for (k, v) in sums.iter().enumerate() {
            tail[ai.offset + 2 * k..ai.offset + 2 * k + 2].copy_from_slice(&v.to_le_bytes());
        }
        out.extend(&tail[tail_from..tail_to]);
        let epoch = index - FIRST_EPOCH_TECH;
        let names: Vec<&str> = match alternates.records.get(epoch as usize) {
            Some(e) if (0..28).contains(&epoch) => e
                .fields
                .iter()
                .filter(|f| f.tag == "STRING")
                .map(|f| f.text.as_str())
                .collect(),
            _ => Vec::new(),
        };
        if !names.is_empty() && names.len() != 8 {
            return Err(format!(
                "EPOCHTYPE {epoch} holds {} STRINGs, not 8",
                names.len()
            ));
        }
        for k in 0..8 {
            walk_string(&mut out, names.get(k).copied().unwrap_or(""));
        }
    }
    Ok(out)
}

/// `Types::tech_key@00669610`: a tech's `TypeIndex` by its name, `none` is
/// `TYPE_NONE` and `disable` `TYPE_ANY_BUILDING`; anything else is the loader's error, so it refuses here.
/// Each comparison is `String::operator==@00a1cbb0`'s `_wcsicmp`, so case
/// does not count (`rules.xml` writes `None`).
fn tech_key(techs: &crate::Table, name: &str) -> Result<i32, String> {
    let same = |t: &str| t.eq_ignore_ascii_case(name);
    if let Some((i, _)) = techs.iter().find(|(_, t)| t.text("NAME").is_some_and(same)) {
        return Ok(crate::load::BASE_TECHTYPES + i as i32);
    }
    if same("none") {
        return Ok(-1);
    }
    // Its second key, `TYPE_ANY_BUILDING` (`TYPE_NOT_AVAIL`, -2): the
    // string `techrules.xml` writes for a prerequisite never met.
    if same("disable") {
        return Ok(-2);
    }
    Err(format!("no tech named {name:?}"))
}

/// The classes of the Types stretch, in wire order. `Types::walk_rules_data@00669800`
/// walks `types.list` by type index, and `Types::init@00669cc0` fills each class
/// into a fixed index range, its count checked against the class's XML
/// (§16.2). The wire carries no class tag: the index says the class.
pub const TYPE_CLASSES: [(TypeClass, usize); 7] = [
    (TypeClass::Good, 50),
    (TypeClass::Unit, 364),
    (TypeClass::Build, 129),
    (TypeClass::Item, 1),
    (TypeClass::Tech, 85),
    (TypeClass::Spell, 55),
    (TypeClass::Bonus, 122),
];

/// A class of the Types stretch, by its `walk_rules_data`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeClass {
    Good,
    Unit,
    Build,
    Item,
    Tech,
    Spell,
    Bonus,
}

impl TypeClass {
    pub fn name(self) -> &'static str {
        match self {
            TypeClass::Good => "goods",
            TypeClass::Unit => "units",
            TypeClass::Build => "builds",
            TypeClass::Item => "item",
            TypeClass::Tech => "techs",
            TypeClass::Spell => "spells",
            TypeClass::Bonus => "bonuses",
        }
    }
}

/// One record's span of the Types stretch: its type index, its class and
/// its byte range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeSpan {
    pub index: usize,
    pub class: TypeClass,
    pub bytes: std::ops::Range<usize>,
}

/// Walks the Types stretch by each index's class, as the walkers write it
/// (§16.2): every record opens with `Type` +0x04..+0x5e (90 raw) and the
/// name `String`; `ObjectType` adds +0x1e4..+0x27c (152) and two
/// `SimpleArray<u16>`; a good +0x2b4..+0x2f8 (68), a unit 792 in four
/// stretches, a build +0x2b4..+0x2e5 (49); a tech +0x1c8..+0x1e3 (27) and
/// eight `String`s; a spell +0x1c8..+0x1f8 (48); a bonus nothing more.
/// `Err` names the record whose walk runs off the stretch or leaves bytes.
pub fn type_spans(b: &[u8]) -> Result<Vec<TypeSpan>, String> {
    let mut at = 0usize;
    let mut out = Vec::with_capacity(806);
    let take = |at: &mut usize, n: usize| -> Result<(), String> {
        if *at + n > b.len() {
            return Err(format!("runs off at {:#x} + {n}", *at));
        }
        *at += n;
        Ok(())
    };
    let u32_at = |at: usize| -> Result<usize, String> {
        b.get(at..at + 4)
            .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]) as usize)
            .ok_or_else(|| format!("runs off at {at:#x}"))
    };
    let string = |at: &mut usize| -> Result<(), String> {
        let n = u32_at(*at)?;
        take(at, 4 + 2 * n)
    };
    let array = |at: &mut usize| -> Result<(), String> {
        let n = u32_at(*at)?;
        take(at, 4)?;
        if n != 0 {
            take(at, 7 + 2 * n)?;
        }
        Ok(())
    };
    let mut index = 0;
    for (class, count) in TYPE_CLASSES {
        for _ in 0..count {
            let start = at;
            take(&mut at, 90)?;
            string(&mut at)?;
            match class {
                TypeClass::Tech => {
                    take(&mut at, 27)?;
                    for _ in 0..8 {
                        string(&mut at)?;
                    }
                }
                TypeClass::Spell => take(&mut at, 48)?,
                TypeClass::Bonus => {}
                _ => {
                    take(&mut at, 152)?;
                    array(&mut at)?;
                    array(&mut at)?;
                    match class {
                        TypeClass::Good => take(&mut at, 68)?,
                        TypeClass::Unit => take(&mut at, 24 + 8 + 4 + 0x2f4)?,
                        TypeClass::Build => take(&mut at, 49)?,
                        _ => {}
                    }
                }
            }
            out.push(TypeSpan {
                index,
                class,
                bytes: start..at,
            });
            index += 1;
        }
    }
    if at != b.len() {
        return Err(format!("806 records end at {at:#x} of {:#x}", b.len()));
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod levels;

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
    /// Each tech record's `ai[11]` byte range in the techs' wire bytes: the
    /// 90-byte head, the walked `display_name`, `age`, then the 22 bytes.
    fn tech_ai_ranges(b: &[u8]) -> Vec<std::ops::Range<usize>> {
        let word = |at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize;
        let mut at = 0;
        let mut out = Vec::new();
        while at < b.len() {
            at += 90;
            at += 4 + 2 * word(at);
            out.push(at + 4..at + 4 + 22);
            at += 27;
            for _ in 0..8 {
                at += 4 + 2 * word(at);
            }
        }
        out
    }

    /// **The techs equal every finished recording outside `ai[11]`**
    /// (item 4816, §16.4): `TechType::init`, the `alternatenames.xml` pass
    /// and `TechType::set_research` are whole, and only
    /// `TechType::compute_ai_values@0066cdc0`'s sums are not built. Prints
    /// each tech whose `ai` parts, ours and theirs. Seen red: `cat` 3 on
    /// every tech parts the second, third and fourth lines' 21.
    #[test]
    fn the_techs_part_only_on_ai() {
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
        let pdb = crate::pdb::Types::open(&inst.pdb().unwrap()).unwrap();
        let ours = techs(&inst, &loaded, &pdb).unwrap();
        let ai = tech_ai_ranges(&ours);
        assert_eq!(ai.len(), TYPE_CLASSES[4].1);
        let masked = |b: &[u8]| {
            let mut v = b.to_vec();
            for r in &ai {
                v[r.clone()].fill(0);
            }
            v
        };
        let mut parted_ai = 0;
        for (path, rec) in &recs {
            let theirs = lent(rec, "rules.types.techs");
            assert_eq!(theirs.len(), ours.len(), "{path}");
            let (a, b) = (masked(&ours), masked(&theirs));
            let off = (0..a.len()).find(|&i| a[i] != b[i]);
            assert_eq!(
                off.map(|i| (i, a[i], b[i])),
                None,
                "{path}: a tech parts outside ai"
            );
            parted_ai = ai
                .iter()
                .filter(|r| ours[(*r).clone()] != theirs[(*r).clone()])
                .count();
        }
        let theirs = lent(&recs[0].1, "rules.types.techs");
        let shorts = |b: &[u8]| -> Vec<i16> {
            b.chunks(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]))
                .collect()
        };
        for (i, r) in ai.iter().enumerate() {
            if ours[r.clone()] != theirs[r.clone()] {
                eprintln!(
                    "tech {:#x}: ai ours {:?} theirs {:?}",
                    crate::load::BASE_TECHTYPES + i as i32,
                    shorts(&ours[r.clone()]),
                    shorts(&theirs[r.clone()])
                );
            }
        }
        eprintln!("techs whose ai parts: {parted_ai} of {}", ai.len());
        assert_eq!(parted_ai, TECHS_AI_PARTED, "re-pin TECHS_AI_PARTED");
    }

    /// The techs whose `ai[11]` parts from the recordings: none since item
    /// 4821, whose sums are `sim::ai::ai_load::compute_ai_values` over the
    /// install (§16.4); 85 before it.
    const TECHS_AI_PARTED: usize = 0;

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
        // One build per lobby the recordings were played in (§16.7).
        let mut lobbies: Vec<(sim::tech::Setup, Vec<Class>)> = Vec::new();
        for (_, rec) in &recs {
            let setup = setup_of(rec);
            if !lobbies.iter().any(|(s, _)| *s == setup) {
                let built = classes(&inst, &loaded, &setup);
                lobbies.push((setup, built));
            }
        }
        let built_for = |rec: &RecGame, k: usize| -> &Class {
            let setup = setup_of(rec);
            &lobbies.iter().find(|(s, _)| *s == setup).unwrap().1[k]
        };
        let mut counted = 0;
        for (k, class) in lobbies[0].1.iter().enumerate() {
            let ours = match &class.built {
                Ok(b) => b,
                Err(why) => {
                    eprintln!("{}: {} bytes, not built: {why}", class.name, class.wire);
                    continue;
                }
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
                let Ok(ours) = &built_for(rec, k).built else {
                    panic!("{} builds in one lobby and not another", class.name);
                };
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

    /// **Window headers from the install**: `(equal, served)` — the lobbies
    /// on disk (`lobby::lobbies_on_disk`, the start track's 161) that a
    /// finished recording serves as a donor ([`crate::recgame::from_lobby`]
    /// accepts it), and of those, the ones whose donor-free header
    /// ([`crate::recgame::from_install`]'s path) writes every byte the
    /// donor-built one writes. Item 4834, §16.8.
    const WINDOW_HEADERS: (usize, usize) = (12, 12);

    /// **The window's header from the install equals the donor's** (item
    /// 4834, §16.8): every lobby a finished recording on disk serves, its
    /// header built twice, once with the first donor that serves it and
    /// once with no donor, each written whole (`recgame::write`, no
    /// packages). The first lobby that parts prints its first byte, both
    /// sides. Seen red: one tribe byte bent in the install's build.
    #[test]
    fn the_window_header_from_the_install_equals_the_donor_s() {
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let recs = finished();
        if recs.is_empty() {
            eprintln!("skipping: no finished .rcx on disk");
            return;
        }
        let loaded = crate::load::load(&inst).unwrap();
        let lobbies = crate::lobby::lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree())
            .expect("the logs");
        let bend = std::env::var_os("RON_4834_BEND").is_some();
        let mut built: Vec<(sim::tech::Setup, Lent)> = Vec::new();
        let (mut served, mut equal) = (0, 0);
        let mut first: Option<String> = None;
        for (n, on) in lobbies.iter().enumerate() {
            let lobby = crate::lobby::Lobby::parse(&on.block).expect("the dump's block parses");
            let (info, players) = lobby.borrowed();
            let Some((donor, theirs)) = recs.iter().find_map(|(p, r)| {
                crate::recgame::from_lobby(&info, &players, r, Vec::new())
                    .ok()
                    .map(|h| (p, h))
            }) else {
                continue;
            };
            served += 1;
            let ours = crate::recgame::from_built(
                &info,
                &players,
                &mut |setup| {
                    if let Some((_, l)) = built.iter().find(|(s, _)| s == setup) {
                        return Ok(l.clone());
                    }
                    let mut l = lent_from_install(&inst, &loaded, setup)?;
                    if bend {
                        l.rules.tribes[0][0] ^= 1;
                    }
                    built.push((*setup, l.clone()));
                    Ok(l)
                },
                Vec::new(),
            )
            .unwrap_or_else(|e| panic!("lobby {n}: {e}"));
            let (a, b) = (crate::recgame::write(&ours), crate::recgame::write(&theirs));
            if a == b {
                equal += 1;
            } else if first.is_none() {
                let at = (0..a.len().min(b.len()))
                    .find(|&i| a[i] != b[i])
                    .unwrap_or(a.len().min(b.len()));
                first = Some(format!(
                    "lobby {n} ({}), donor {}: {} bytes ours, {} theirs; first at +{at:#x}: ours {:?} theirs {:?}",
                    on.captures[0],
                    donor.rsplit('/').next().unwrap_or(donor),
                    a.len(),
                    b.len(),
                    a.get(at),
                    b.get(at),
                ));
            }
        }
        eprintln!(
            "window headers from the install: {equal} of {served} lobbies served, of {}; builds (start, start2, end, no uniques) {:?}; first parting {first:?}",
            lobbies.len(),
            built
                .iter()
                .map(|(s, _)| (s.starting_age, s.starting_age2, s.ending, s.no_unique_units))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            (equal, served),
            WINDOW_HEADERS,
            "re-pin WINDOW_HEADERS; first parting {first:?}"
        );
    }

    /// **The units take their lobby** (item 4830, §16.7): built in the full
    /// game's lobby, they part from a recording played from a later
    /// `STARTING_TECHNOLOGY` on [`UNITS_TWO_VALUED`] records, each on its
    /// `military_level` word alone, and built in that recording's own lobby
    /// they equal it. Seen red: the counter with every recording compared
    /// to the full game's build counts 626,226 (3 of 48 part).
    #[test]
    fn the_units_take_their_lobby() {
        let recs = finished();
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let Some((path, late)) = recs.iter().find(|(_, r)| r.options[16] != 0) else {
            eprintln!("skipping: no recording from a later start on disk");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let pdb = crate::pdb::Types::open(&inst.pdb().unwrap()).unwrap();
        let p = primes_of(&inst);
        let full = units(&inst, &loaded, &pdb, &p, &sim::tech::Setup::STANDARD).unwrap();
        let own = units(&inst, &loaded, &pdb, &p, &setup_of(late)).unwrap();
        let theirs = lent(late, "rules.types.units");
        assert_eq!(own, theirs, "{path}: the units in its own lobby");
        assert_eq!(full.len(), own.len());
        // `military_level` is the tail's word at wire offset 24 + 8, so a
        // record's last 792 bytes hold it at 32..36.
        let spans = type_spans(&late.rules.as_ref().unwrap().types).unwrap();
        let base = spans[BASE_UNITTYPES as usize].bytes.start;
        let mut two = 0;
        for s in &spans[BASE_UNITTYPES as usize..BASE_BUILDTYPES as usize] {
            let r = s.bytes.start - base..s.bytes.end - base;
            if full[r.clone()] == own[r.clone()] {
                continue;
            }
            two += 1;
            let level = r.end - 792 + 32..r.end - 792 + 36;
            let off: Vec<usize> = r.clone().filter(|&i| full[i] != own[i]).collect();
            assert!(
                off.iter().all(|i| level.contains(i)),
                "{:#x} parts outside military_level: {:?}",
                s.index,
                off.iter().map(|i| i - r.start).collect::<Vec<_>>()
            );
            if two == 1 {
                let word = |b: &[u8]| i32::from_le_bytes(b[level.clone()].try_into().unwrap());
                eprintln!(
                    "{:#x} military_level: full game {}, start {} {}",
                    s.index,
                    word(&full),
                    late.options[16],
                    word(&own)
                );
            }
        }
        eprintln!("unit records with two values: {two} of 364");
        assert_eq!(two, UNITS_TWO_VALUED, "re-pin UNITS_TWO_VALUED");
    }

    /// The unit records whose bytes the lobby moves between the recordings
    /// on disk (§16.2, item 4807's census; §16.7).
    const UNITS_TWO_VALUED: usize = 274;

    /// **The hash is the program's**: the case-sensitive half reproduces
    /// the `hash` `internal_strings.xml` writes beside each marker string,
    /// so the table at [`PRIMES_VA`] and the walk are `generate_hash`'s.
    /// Seen red with the walk run forwards.
    #[test]
    fn the_marker_strings_hash_as_internal_strings_says() {
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let exe = inst.root().join("riseofnations.exe");
        let pe = crate::pe::Pe::open(&exe.display().to_string()).expect("a PE file");
        let p = primes(&pe).expect("primes");
        let text = std::fs::read_to_string(inst.root().join("Data/internal_strings.xml")).unwrap();
        for name in MARKER_STRINGS {
            let close = format!(">{name}</STRING>");
            let at = text
                .find(&close)
                .unwrap_or_else(|| panic!("{name} is not in the file"));
            let open = text[..at].rfind("<STRING").unwrap();
            let attr = &text[open..at];
            let h: u32 = attr
                .split("hash=\"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .and_then(|v| v.parse().ok())
                .unwrap();
            assert_eq!(hash_sensitive(&p, name), h, "{name}");
        }
        assert_eq!(markers(&p), [0x16, 0x42, 0x50, 0x92, 0x8f]);
    }

    /// **The Types stretch walks by index** (item 4807, §16.2): on every
    /// finished recording, 806 records, each walked by its index's class,
    /// end exactly at the stretch's end. Prints each class's span on the
    /// first recording of each `STARTING_TECHNOLOGY`, and how many of its
    /// records take more than one value across all of them.
    #[test]
    fn the_types_stretch_walks_by_index() {
        let recs = finished();
        if recs.is_empty() {
            eprintln!("skipping: no finished .rcx on disk");
            return;
        }
        assert_eq!(TYPE_CLASSES.iter().map(|c| c.1).sum::<usize>(), 806);
        assert_eq!(TYPE_CLASS_BYTES.iter().sum::<usize>(), TYPES_BYTES);
        let walks: Vec<(u8, &[u8], Vec<TypeSpan>)> = recs
            .iter()
            .map(|(path, r)| {
                let t = &r.rules.as_ref().unwrap().types;
                let spans = type_spans(t).unwrap_or_else(|e| panic!("{path}: {e}"));
                (r.options[16], t.as_slice(), spans)
            })
            .collect();
        for (class, _) in TYPE_CLASSES {
            for opt in [0u8, 3] {
                let Some((_, _, s)) = walks.iter().find(|w| w.0 == opt) else {
                    continue;
                };
                let of: Vec<&TypeSpan> = s.iter().filter(|x| x.class == class).collect();
                let (a, z) = (of[0], of[of.len() - 1]);
                eprintln!(
                    "{} (option {opt}): records {}..={}, bytes {:#x}..{:#x} ({})",
                    class.name(),
                    a.index,
                    z.index,
                    a.bytes.start,
                    z.bytes.end,
                    z.bytes.end - a.bytes.start
                );
            }
            let first = &walks[0];
            let varies = first
                .2
                .iter()
                .filter(|x| x.class == class)
                .filter(|x| {
                    walks.iter().any(|w| {
                        let y = &w.2[x.index];
                        w.1[y.bytes.clone()] != first.1[x.bytes.clone()]
                    })
                })
                .count();
            eprintln!(
                "{}: {varies} records take more than one value",
                class.name()
            );
        }
    }

    fn primes_of(inst: &crate::Install) -> Vec<u32> {
        let exe = inst.root().join("riseofnations.exe");
        primes(&crate::pe::Pe::open(&exe.display().to_string()).expect("a PE file"))
            .expect("primes")
    }

    fn classes_wire() -> usize {
        [
            4,
            400,
            36,
            TYPE_CLASS_BYTES.iter().sum::<usize>(),
            CONSTANTS_BYTES,
            BALANCE_BYTES,
            TRIBES_BYTES,
        ]
        .iter()
        .sum()
    }
}
