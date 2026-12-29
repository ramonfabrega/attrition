//! **The original's default keys**, read off the install's executable and
//! linker map (`docs/PLAY.md` P21), and the key a button's card names
//! (item 5753, `docs/CLIENT_INPUT.md` §154.6). `play::keys` lists them
//! against the keys the client answers.
use crate::cards::Of;
use crate::input;

/// The `KEYMAP_OPTION_*` enum's entries: each static table's length
/// (item 4868, `docs/RENDERER.md` §6.28).
pub const ENTRIES: usize = 461;

/// A symbol's virtual address in the linker map's text: the line naming
/// `symbol` as its second field, its third the address.
pub fn map_address(map: &str, symbol: &str) -> Option<u32> {
    map.lines().find_map(|line| {
        let mut w = line.split_whitespace();
        let _section = w.next()?;
        (w.next()? == symbol)
            .then(|| w.next())
            .flatten()
            .and_then(|va| u32::from_str_radix(va, 16).ok())
    })
}

/// A dependent entry's key or'd with the key of the last entry before it
/// that is not a dependent (`KeyMap::close@007d5de0`'s walk).
pub fn resolve_dependents(keys: &mut [(i32, i32)], dependent: &[u8]) {
    let mut of = 0;
    for (e, flag) in dependent.iter().enumerate().take(keys.len()) {
        if *flag == 0 {
            of = e;
        } else {
            keys[e].0 |= keys[of].0;
        }
    }
}

/// The original's default key map, `(key, type)` per entry, a
/// dependent's key or'd with its entry's ([`resolve_dependents`]); and
/// `KeyMap::keymap_options`, each entry's `(option, param)`.
pub type Tables = (Vec<(i32, i32)>, Vec<(i16, i16)>);

/// The [`Tables`] from the install's linker map and executable.
pub fn default_tables(install: &std::path::Path) -> Result<Tables, String> {
    let map_path = install.join("sbl/rise_z.map");
    let bytes = std::fs::read(&map_path).map_err(|e| format!("{}: {e}", map_path.display()))?;
    let map = String::from_utf8_lossy(&bytes);
    let at = |s: &str| map_address(&map, s).ok_or_else(|| format!("{s} not in the map"));
    let keys_va = at("?default_keys@KeyMap@@2PAHA")?;
    let types_va = at("?default_types@KeyMap@@2PAHA")?;
    let exe = install.join("riseofnations.exe");
    let pe = rondata::pe::Pe::open(&exe.to_string_lossy()).ok_or("riseofnations.exe: not a PE")?;
    let keys = pe
        .i32s(keys_va, ENTRIES)
        .ok_or("default_keys: out of the image")?;
    let types = pe
        .i32s(types_va, ENTRIES)
        .ok_or("default_types: out of the image")?;
    let dependent = pe
        .bytes_at(at("?default_dependent@KeyMap@@2PAEA")?, ENTRIES)
        .ok_or("default_dependent: out of the image")?;
    let options = pe
        .bytes_at(at("?keymap_options@KeyMap@@2PAY01FA")?, ENTRIES * 4)
        .ok_or("keymap_options: out of the image")?;
    let options = options
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| {
            (
                i16::from_le_bytes([c[0], c[1]]),
                i16::from_le_bytes([c[2], c[3]]),
            )
        })
        .collect();
    let mut map: Vec<(i32, i32)> = keys.into_iter().zip(types).collect();
    resolve_dependents(&mut map, dependent);
    Ok((map, options))
}

/// [`default_tables`], or none on an install without them.
#[derive(Debug, Default)]
pub struct Keys {
    /// `(key, type selected, option, param)` by entry.
    entries: Vec<(i32, i32, i32, i32)>,
}

impl Keys {
    pub fn load(install: &std::path::Path) -> Keys {
        let (keys, options) = default_tables(install).unwrap_or_default();
        let of = |(k, o): ((i32, i32), (i16, i16))| (k.0, k.1, o.0.into(), o.1.into());
        let entries = keys.into_iter().zip(options).map(of).collect();
        Keys { entries }
    }

    /// **`KeyMap::get_hotkey_string@007d4fd0`**: the key of the first entry
    /// for `option` whose selection `of` has and whose param resolves to
    /// `object`, in the words [`name`] has; empty for none.
    pub fn of(&self, option: i32, object: i32, of: &Of, words: &[String]) -> String {
        let object = if option == crate::frame::buttons::OPTION_QUEUE {
            -1
        } else {
            object
        };
        let hit = self.entries.iter().find(|e| {
            e.2 == option && selected(e.1, option, of) && resolves(e.3, option, object, of)
        });
        hit.map_or(String::new(), |e| name(e.0, words))
    }
}

/// Whether the selection is one an entry of `default_types` `ty` is for.
fn selected(ty: i32, option: i32, of: &Of) -> bool {
    let buildings = of.buildings();
    let units = of.units();
    let sim = of.sim;
    // `COUNT_DOMAIN` 2, and the Helicopter, whose own type is asked apart.
    let plane = |&&u: &&usize| sim.is_plane(u);
    match ty {
        -2 | -4 => buildings,
        // The bombard's own test, `can_attack_ground`, is its button's.
        _ if option == input::OPTION_ATTACK_GROUND => true,
        -3 => !buildings,
        -5 => !buildings && units.iter().any(|u| plane(&u)),
        -6 => !buildings && units.iter().any(|u| !plane(&u)),
        ..0 => true,
        _ => {
            let base = rondata::load::BASE_BUILDTYPES;
            let tree = of.names.tree_id_of_type_index(ty);
            let is = |t: usize| tree.is_some_and(|x| sim.tables.tech_tree.is(t, x, false));
            of.sel.iter().any(|id| {
                let b = sim.building_by_o(id.who, id.o);
                let of_build = b.and_then(|b| sim.buildings[b].ty);
                of_build.is_some_and(|t| {
                    let own = t as i32 + base;
                    own == ty || of.names.tree_id_of_type_index(own).is_some_and(is)
                })
            }) || units.iter().any(|&u| sim.units[u].type_index == ty)
        }
    }
}

/// Whether an entry's `param` is `object`: `LeaderData::get_key_type
/// @006d6ac0`'s answer, a building by its line.
fn resolves(param: i32, option: i32, object: i32, of: &Of) -> bool {
    let own = [input::Button {
        option,
        ty: object,
        disable: 0,
    }];
    let t = input::key_type(Some(of.sim), of.player.into(), option, param, &own);
    if t == object {
        return true;
    }
    let builds = rondata::load::BASE_BUILDTYPES..rondata::load::BASE_TECHTYPES;
    let tree = |t| of.names.tree_id_of_type_index(t);
    builds.contains(&t)
        && builds.contains(&object)
        && tree(t)
            .zip(tree(object))
            .is_some_and(|(t, x)| of.sim.tables.tech_tree.is(t, x, false))
}

/// `translated_strings.xml`'s slots of the keys the original names itself.
const NAMED: [(i32, usize); 10] = [
    (0x20, 2187),
    (0x13, 2188),
    (0x6f, 2189),
    (0xdb, 2190),
    (0xdd, 2191),
    (0x09, 2192),
    (0x1b, 2193),
    (0x0d, 2194),
    (0x65, 2195),
    (0x0c, 2195),
];
/// The rest are Windows' own (`GetKeyNameTextW`), here a US keyboard's.
const WINDOWS: [(i32, &str); 20] = [
    (0x08, "BACKSPACE"),
    (0x21, "PAGE UP"),
    (0x22, "PAGE DOWN"),
    (0x23, "END"),
    (0x24, "HOME"),
    (0x25, "LEFT"),
    (0x26, "UP"),
    (0x27, "RIGHT"),
    (0x28, "DOWN"),
    (0x2d, "INSERT"),
    (0x2e, "DELETE"),
    (0xba, ";"),
    (0xbb, "="),
    (0xbc, ","),
    (0xbd, "-"),
    (0xbe, "."),
    (0xbf, "/"),
    (0xc0, "`"),
    (0xdc, "\\"),
    (0xde, "'"),
];

/// **`KeyMap::get_key_string@007d5430`**: ctrl, alt and shift, then the key,
/// in capitals.
fn name(key: i32, words: &[String]) -> String {
    let mut out = String::new();
    for (bit, held) in [(0x2_0000, "CTRL"), (0x4_0000, "ALT"), (0x1_0000, "SHIFT")] {
        if key & bit != 0 {
            out.push_str(held);
            out.push_str(" + ");
        }
    }
    let vk = key & 0xffff;
    let own = NAMED.iter().find(|n| n.0 == vk);
    let own = own.and_then(|n| words.get(n.1)).map(String::as_str);
    let windows = || WINDOWS.iter().find(|n| n.0 == vk).map(|n| n.1);
    if let Some(n) = own.or_else(windows) {
        out.push_str(n);
    } else if (0x70..0x7c).contains(&vk) {
        out.push_str(&format!("F{}", vk - 0x6f));
    } else if let Some(c) = u8::try_from(vk).ok().filter(u8::is_ascii_alphanumeric) {
        out.push(c.into());
    } else {
        return String::new();
    }
    out
}
