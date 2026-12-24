//! **The original's keys beside the client's** (`docs/PLAY.md` P21): a
//! lister of the executable's default key map, read from the install at
//! test time, against the keys the client answers as the original does.
//!
//! The map is three static tables of `KeyMap`, one int per entry of the
//! `KEYMAP_OPTION_*` enum: `default_keys`, `default_types` and
//! `default_modes` (`KeyMap::close@007d5de0` sets each entry from them;
//! item 4868, [`crate::input::KEYMAP_DEFAULTS`]). Their addresses are read
//! from the install's own linker map (`sbl/rise_z.map`), and the tables from
//! `riseofnations.exe`; nothing of either is in this file but the entry
//! numbers the client answers and the count.
//!
//! A key is the Windows virtual key in the low word, with `0x10000` shift
//! (`KeyMap::get_key_string@007d5430`), `0x20000` ctrl and `0x40000` alt.
//! An entry is **bound** when its default key holds a virtual key (a
//! positive key whose low word is not zero); the original binds `M` of its
//! entries, and the client answers `K` of those with the original's key:
//! [`ORIGINAL_KEYS`]. Thirteen dependents of unbound entries resolve to a
//! bare modifier bit and answer no key and no button (`docs/CLIENT_INPUT.md`
//! §47.5), so they are not in `M`; nor are the script editor's 40, bound in
//! a mode no call sets, and the three that open a screen v1 cuts
//! ([`left_out`], item 5379, §76). A `dependent` entry (the fourth
//! table, `default_dependent`, a byte flag) takes the key of the last entry
//! before it that is not one or'd into its own: `KeyMap::close` sets its
//! `dependent` to that entry, and `KeyMap::lookup@007d4780` matches the two
//! keys or'd (item 5309: a cycle's ctrl twin is `0x20000` on the plain
//! entry's key).

use crate::input::{
    AIRSTRIKE_KEY, ATTACK_GROUND_ENTRIES, ATTACK_GROUND_KEY, BACK_TO_WORK_KEY, DELETE, FORM_KEYS,
    FORWARD_KEY, KEYMAP_DEFAULTS, MARKET_KEYS, OPTION_FORM, OPTION_STANCE, PAGE_KEYS, PAGE_OPENERS,
    PANEL_KEYS, REPAIR_KEY, SPELL_KEYS, STANCE_KEYS, TRAIN_KEY_TYPES, TRAIN_KEYS, TYPED_RESEARCHES,
    TYPED_TRAINS,
};
use crate::playfeel::{
    CYCLE_KEYS, GENERAL_CYCLES, MILITARY_CYCLES, OPTION_CYCLE_ALL, OPTION_CYCLE_BUILDTYPE,
    OPTION_CYCLE_NOZOOM, UNIT_CYCLES,
};

/// The `KEYMAP_OPTION_*` enum's entries: each static table's length
/// (item 4868, `docs/RENDERER.md` §6.28).
pub const ENTRIES: usize = 461;

/// The shift bit of a key in the map.
pub const SHIFT: i32 = 0x1_0000;

/// **`(answered, bound)`**: the bound entries of the original's default key
/// map whose key the client answers as the original does, of every bound
/// entry. The row's cell in `docs/PLAY.md` is this, K of M. M was 403 to
/// item 5379, which took [`LEFT_OUT`]'s 43 out of it (DECISIONS 198 §5).
/// It compares two tables; what the window does on each key is
/// `driven::press`'s count (item 5512).
pub const ORIGINAL_KEYS: (usize, usize) = (331, 360);

/// **The bound entries that leave M** (item 5379, `docs/CLIENT_INPUT.md`
/// §76; DECISIONS 198 §5), `(the script editor's, the cut screens')`:
/// [`script_ide`]'s that hold a key, and [`crate::wholekey::CUT`]. A key no
/// press of a game reaches is not a key (the rule of §47.5), and a screen
/// v1 cuts is not a key the client owes.
pub const LEFT_OUT: (usize, usize) = (40, 3);

/// **The sites of the executable that reach `Options::set_mode@0072bca0`**
/// ([`rondata::pe::Pe::references`]): the 29 calls the export shows, in
/// `Options::exec`, `Options::exec_editor`, `IFaceDiplo::on_button_clicked`
/// and `IFaceDiploBase::on_key_click`, each naming its mode, none of them
/// `SCRIPT_IDE_OPTIONS`. A site the reading did not see moves the count.
pub const SET_MODE_SITES: usize = 29;

/// The entries of [`SCRIPT_IDE_OPTIONS`]' mode, bound or not:
/// `KeyMap::lookup@007d4780` walks the panel's mode and then mode 0, and
/// no call sets the panel to this one ([`SET_MODE_SITES`]).
pub fn script_ide(modes: &[i32]) -> Vec<usize> {
    (0..modes.len())
        .filter(|&e| modes[e] == SCRIPT_IDE_OPTIONS)
        .collect()
}

/// The entries of [`crate::wholekey::CUT`].
pub fn cut_screens() -> Vec<usize> {
    crate::wholekey::CUT.iter().map(|c| c.0).collect()
}

/// **The entries that are in neither K nor M** ([`LEFT_OUT`]):
/// [`script_ide`]'s and [`cut_screens`]'. `modes` is [`default_modes`].
pub fn left_out(modes: &[i32]) -> Vec<usize> {
    let mut out = script_ide(modes);
    out.extend(cut_screens());
    out
}

/// The entries [`KEYMAP_DEFAULTS`] answers, in its order:
/// `KEYMAP_OPTION_DISBAND`, `_STANCE`, `_INFINITE` and
/// `_VILLAGE_GATHER_FARM`, `_WOOD`, `_MINE`, `_ALL`.
pub const DEFAULT_ENTRIES: [usize; 7] = [147, 176, 193, 277, 278, 279, 280];

/// The entries [`TRAIN_KEYS`] answers, in its order, each on a building of
/// [`TRAIN_KEY_TYPES`]' type (item 5307, `docs/CLIENT_INPUT.md` §41):
/// `KEYMAP_OPTION_VILLAGE_PEASANT` (V, a city's Citizen),
/// `_LIBRARY_MILITARY` (W, The Art of War) and `_ARMORY_LIGHT` (G, the
/// Barracks' Slingers); the typed trains' (item 5341, §58) and the typed
/// researches' (item 5347, §61). The window walks them in enum order
/// ([`crate::input::typed_rows`]), so they live beside their tables.
pub use crate::input::{TRAIN_ENTRIES, TYPED_RESEARCH_ENTRIES, TYPED_TRAIN_ENTRIES};

/// The entries [`PAGE_KEYS`](crate::input::PAGE_KEYS) answers, in its order: `KEYMAP_OPTION_BUILD_*`
/// 194 to 217 (208's neighbour 209 is unbound) and `_NEXT`, `_BACK`.
pub const PAGE_KEY_ENTRIES: [usize; 25] = [
    194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 210, 211, 212, 213,
    214, 215, 216, 217, 218, 219,
];

/// The entries [`PAGE_OPENERS`](crate::input::PAGE_OPENERS) answers, in its order.
pub const PAGE_OPENER_ENTRIES: [usize; 5] = [387, 388, 389, 390, 391];

/// The alt bit of a key in the map.
pub const ALT: i32 = 0x4_0000;

/// The entries [`FORM_KEYS`](crate::input::FORM_KEYS) answers, in its
/// order: `KEYMAP_OPTION_FORM` and `_FORM_LINE` to `_FORM_E_LEFT`.
pub const FORM_KEY_ENTRIES: [usize; 6] = [170, 171, 172, 173, 174, 175];

/// The entries [`STANCE_KEYS`](crate::input::STANCE_KEYS) answers, in
/// its order: `KEYMAP_OPTION_STANCE_AGGRESSIVE` to `_HOLDFIRE`.
pub const STANCE_KEY_ENTRIES: [usize; 6] = [177, 178, 179, 180, 181, 182];

/// `OPTION_RESEARCH`, the option every [`TYPED_RESEARCH_ENTRIES`] entry runs.
pub const OPTION_RESEARCH: i16 = 48;

/// `OPTION_TRAIN`, the option every [`TYPED_TRAIN_ENTRIES`] entry runs.
pub const OPTION_TRAIN: i16 = 47;

/// The building cycles' entries the window answers (item 5309,
/// `docs/CLIENT_INPUT.md` §43), in [`CYCLE_KEYS`]' order: `(plain, ctrl,
/// shift)`, the plain `KEYMAP_OPTION_CYCLE_*` (option 101), its `_NOZOOM`
/// twin (116) and its `_ALL` twin (109). The Senate's ctrl twin is 446,
/// option 101; it has no shift twin (447 is unbound). The University's,
/// 249 to 251, since item 5313 (§45).
pub const CYCLE_ENTRIES: [(usize, usize, Option<usize>); 11] = [
    (222, 223, Some(224)),
    (225, 226, Some(227)),
    (228, 229, Some(230)),
    (231, 232, Some(233)),
    (234, 235, Some(236)),
    (237, 238, Some(239)),
    (240, 241, Some(242)),
    (243, 244, Some(245)),
    (246, 247, Some(248)),
    (445, 446, None),
    (249, 250, Some(251)),
];

/// Y's and E's entries on the air (item 5442, `docs/CLIENT_INPUT.md` §90),
/// beside the layer that answers them.
pub use crate::input::{AIR_KEY_ENTRIES, CARRIER_RECALL_ENTRY, RETURN_ENTRY};

/// The ctrl bit of a key in the map.
pub const CTRL: i32 = 0x2_0000;

/// **The unanswered entries, by the option each reaches** (item 5341,
/// `docs/CLIENT_INPUT.md` §58): the bound entries the client does not
/// answer, counted by their `keymap_options` option, the five largest
/// groups `(option, entries)` in [`unanswered_by_option`]'s order, and
/// every unanswered entry. Option −1 is no option: `Console::exec_keymap`
/// answers those entries by their own number (the `SYSTEM_*` debug keys
/// among them) and hands every other to `Options::exec` through
/// `LeaderData::get_key_type`. Options 47, 48 and 50 share one arm of
/// `Options::exec@007188c0`, `GroupOut::issue_queue_up`.
/// Since item 5347 (§61) no `OPTION_RESEARCH` entry is among them, and
/// since item 5351 (§63) of `OPTION_BUILD` and `_BUILD_MILITARY` only
/// 387, B on a citizen; and no `_BUILD_WONDER`.
///
/// Since item 5366 (§70) the 36 no-option entries that do nothing and
/// 19 of the 21 behind the cheat switch are answered
/// ([`crate::wholekey`]): option −1 holds 59. Since item 5369 (§71) five
/// of the 11 that act: 54. Since item 5372 (§73) the 13 spell keys
/// (option 4): 145. Since item 5376 (§75) three of the six windows: 51;
/// the other three ([`crate::wholekey::CUT`]) open screens v1 cuts and
/// stay unanswered, 142; then the Market's eight (options 57 and 60): 134.
/// Since item 5379 (§76) the script editor's 40 and the three cut are in
/// neither count ([`LEFT_OUT`]): option −1 holds 8, the default arm's six
/// and the console's two, and 91 in all. Since item 5397 (§76.6) the
/// default arm's six ([`crate::wholekey::DEFAULT`]): option −1 holds the
/// console's two, and 85 in all. Since item 5400 (§80) the help keys,
/// option 126's four ([`crate::wholekey::HELP`]): 81. Since item 5411
/// (§80.6) option 24's two and option 23's one: 78. Since item 5417
/// (§80.8) option 34's two, B on units and on the Missile Silo: 76.
/// Since item 5421 (§80.9) option 36's 160, A on planes: 75, and 163
/// (ctrl A, the Carrier's) is option 36's one left. Since item 5427
/// (§84.2) option 127's one, ctrl shift Z, the help's step down: 74.
/// Since item 5433 (§88.2) option 3's one, V on a citizen: 73.
/// Since item 5442 (§90.4) options 44 and 46's two each and option 45's
/// one, Y and E on the air: 68. Since item 5472 (§106) option −1's two,
/// the console's key under ours' `cheat_keys`: option −1 holds none, 66.
/// Since item 5506 (§113.4) the panel's twelve ([`PANEL_KEYS`]), 387, and
/// 85, 143 and 144: 50. Since item 5564 (§128.1) J, G and `\`: 47. Since
/// item 5560 (§124.5) the strip's three, options 314 to 316: 44; item 5562 the bar's, 317: 43.
/// Since item 5577 (§131.2) option 30's one, shift J: 42. Since item 5589
/// (§137) options 135 to 144, the score list's ten: 32; item 5620 its two
/// steps, options 123 and 124: 30. Since item 5592 (§138.2) option 86's one,
/// Insert: 29. The total is what
/// [`ORIGINAL_KEYS`] leaves of M, so a key answered moves that pin alone.
pub const UNANSWERED: ([(i16, usize); 5], usize) = (
    [(6, 1), (8, 1), (21, 1), (22, 1), (35, 1)],
    ORIGINAL_KEYS.1 - ORIGINAL_KEYS.0,
);

/// `KEYMAP_OPTION_FORWARD`, plain F, option 24 (item 5411, §80.6): the
/// layer answers it for every selection of units
/// ([`crate::input::Event::Advance`]).
pub const OPTION_FORWARD_ENTRY: usize = 156;

/// `KEYMAP_OPTION_AIRSTRIKE`, plain A, option 36 (item 5421, §80.9): the
/// layer answers it for a unit selection whose air members less its
/// helicopters are not zero, once entry 155 (`OPTION_ATTACK_TO`, kind −6)
/// has failed (`crate::input::Input::airstrike_reach`).
pub const AIRSTRIKE_ENTRY: usize = 160;

/// `KEYMAP_OPTION_REPAIR`, plain V, kind 0x32, option 3 (item 5433,
/// `docs/CLIENT_INPUT.md` §88.2): the layer answers it for a selection
/// holding a citizen (`crate::input::Input::repair_reach`).
pub const REPAIR_ENTRY: usize = 392;

/// `OptionIndex`'s `OPTION_TOGGLE_HELP` (the PDB's enumerator): the option
/// of [`crate::wholekey::HELP`]'s entries.
pub const OPTION_TOGGLE_HELP: i16 = 126;

/// The entries the window answers outside [`KEYMAP_DEFAULTS`], with the
/// virtual key it answers them on and where: `KEYMAP_OPTION_CANCEL` on
/// Escape (`input::Event::Escape`, item 4696), `_PAUSE` on Pause
/// (`input::Event::Pause`, item 4252) and `_CHAT` on Enter (the entry
/// line, item 4250); and, item 5298, `_MENU` on F10 (the menu), `_QUIT` on
/// ctrl Q (asked, then the game left for the page), `_PAUSE2` on P (the
/// Pause key's toggle), `_ZOOM_IN` and `_ZOOM_OUT` on PageDown and PageUp
/// (a step of the camera); `_CYCLE_PEASANT` on `.` is
/// [`UNIT_CYCLES`]' since item 5324; and, item 5299, `_FASTER` on `=` and `_FASTER2` on the keypad's `+`,
/// `_SLOWER` on `-` and `_SLOWER2` on the keypad's `-` (a `speed_up` or
/// `speed_down` order, the speed as `CommandPackage::process_speed_up`
/// clamps it), and `_ALL_CURRENT` on Home (every one of the selection's
/// types, `Options::do_all_current@00721190`); and, item 5333, `_DIPLO`
/// on F9 (the diplomacy screen, `docs/CLIENT_INPUT.md` §54), counted
/// since item 5335; and, item 5506, `_ZOOM_IN2` and `_ZOOM_OUT2` on the
/// keypad's 3 and 9 (143, 144, §113.4), keys no press hands the console in
/// either (item 5525, §113.6).
pub const WINDOW_ENTRIES: [(usize, i32); 16] = [
    (107, 0x1b),
    (89, 0x13),
    (96, 0x0d),
    (86, 0x79),
    (106, 0x2_0051),
    (90, 0x50),
    (141, 0x22),
    (142, 0x21),
    (143, 0x63),
    (144, 0x69),
    (93, 0xbb),
    (94, 0x6b),
    (91, 0xbd),
    (92, 0x6d),
    (220, 0x24),
    (100, 0x78),
];

/// **The keys that are ours**, each a virtual key the client answers with a
/// meaning the original gives it no entry for, or another entry's: none.
/// F3 is no longer ours (item 5509, §116.4): it recalls hot-key group 12,
/// and the pause is P's and the Pause key's. B is no longer ours (item 5506, §113.4): `OPTION_BUILD` (387)
/// opens the economic page; nor the arrows, the original's own
/// (`Camera::check_scroll@008440f0`), with no entry. `~` is no longer ours (item 5472, §106): the original's
/// entries 2 and 3, behind ours' `cheat_keys`. F is no longer ours (item 5411,
/// §80.6): `OPTION_FORWARD` (156) takes it for every unit selection. The train keys `c`, `a` and `s` are no longer ours
/// (item 5307): the original's are V, W and G, typed. Q is no longer ours (item 5298): it quits nothing;
/// nor `=`, `-` and Home (item 5299): the speed and `_ALL_CURRENT`; nor
/// Space (item 5369): `OPTION_NEXT_MESSAGE`, but in a stopped viewer.
pub const OURS: [i32; 0] = [];

/// The virtual key of a [`KEYMAP_DEFAULTS`] key: a letter's capital,
/// [`DELETE`] the Delete key's `0x2e`, and `[` `VK_OEM_4`, `0xdb` (the
/// Senate's, item 5351).
pub fn virtual_key(key: char, shift: bool) -> i32 {
    let vk = match key {
        DELETE => 0x2e,
        '[' => 0xdb,
        _ => key.to_ascii_uppercase() as i32,
    };
    vk | if shift { SHIFT } else { 0 }
}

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

/// **Each entry's mode**, `KeyMap::default_modes`: the panel's
/// `Options::mode` `KeyMap::lookup@007d4780` walks it under first (0
/// `STANDARD_OPTIONS`, 1 `BUILD_OPTIONS`, the citizen's build page), read
/// from the install's linker map and executable as [`default_tables`]'.
pub fn default_modes(install: &std::path::Path) -> Result<Vec<i32>, String> {
    let map_path = install.join("sbl/rise_z.map");
    let bytes = std::fs::read(&map_path).map_err(|e| format!("{}: {e}", map_path.display()))?;
    let map = String::from_utf8_lossy(&bytes);
    let va =
        map_address(&map, "?default_modes@KeyMap@@2PAHA").ok_or("default_modes not in the map")?;
    let exe = install.join("riseofnations.exe");
    let pe = rondata::pe::Pe::open(&exe.to_string_lossy()).ok_or("riseofnations.exe: not a PE")?;
    pe.i32s(va, ENTRIES)
        .ok_or_else(|| "default_modes: out of the image".into())
}

/// **The unanswered bound entries, grouped by option**: each bound entry
/// (`pressable`, and not of `out`, [`left_out`]) that `answered` does not
/// name with the map's key, under its `keymap_options` option; the groups
/// largest first, a tie by the lower option, each group's entries in enum
/// order.
pub fn unanswered_by_option(
    map: &[(i32, i32)],
    options: &[(i16, i16)],
    answered: &[(usize, i32)],
    out: &[usize],
) -> Vec<(i16, Vec<usize>)> {
    let mut groups: std::collections::BTreeMap<i16, Vec<usize>> = Default::default();
    for (e, &(k, _)) in map.iter().enumerate() {
        if pressable(k) && !out.contains(&e) && !answered.contains(&(e, k)) {
            groups.entry(options[e].0).or_default().push(e);
        }
    }
    let mut out: Vec<_> = groups.into_iter().collect();
    out.sort_by_key(|(o, es)| (std::cmp::Reverse(es.len()), *o));
    out
}

/// **What `Console::exec_keymap@007c2ce0` does with an entry** (item
/// 5358, `docs/CLIENT_INPUT.md` §67): `Console::on_key_down@007cc210`
/// hands every entry `KeyMap::lookup@007d4780` finds to it, and it
/// switches on the entry's number through a byte table and a jump table
/// for entries `0..=0x6f`; every other entry takes the switch's default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Arm {
    /// The switch's empty arm, the function's own epilogue: the press does
    /// nothing.
    Nothing,
    /// An arm whose first test is `Console::cheat_keys` (offset
    /// [`CHEAT_KEYS_OFFSET`]), after `semaphore[0] & 4` where that comes
    /// first: off unless a debug switch turned it on (`System::init` reads
    /// it from the preferences, `ConsoleWin::run_cmd`'s console command
    /// sets it).
    Cheat,
    /// An arm that acts with no `cheat_keys` test.
    Acts,
    /// The switch's default: the feedback sound, `accum_hotkeys`, and
    /// `Options::exec@0072c4b0` with the entry's option and
    /// `LeaderData::get_key_type`'s object, −1 and −1 for no option.
    Default,
    /// An entry of [`SCRIPT_IDE_OPTIONS`]: `lookup` walks the panel's mode
    /// and then mode 0, and no `Options::set_mode` caller in the export
    /// passes this mode, so a game's press never reaches the entry.
    ScriptIde,
}

/// `Console::cheat_keys`' offset in `Console` (the PDB's field list).
pub const CHEAT_KEYS_OFFSET: u32 = 0x1cf0;

/// `OptionMode`'s `SCRIPT_IDE_OPTIONS` (the PDB's enumerator).
pub const SCRIPT_IDE_OPTIONS: i32 = 4;

/// **The no-option entries by [`Arm`]** (item 5358,
/// `docs/CLIENT_INPUT.md` §67): the 114 unanswered bound entries whose
/// option is −1, each under the arm `exec_keymap` runs for it, read from
/// the executable's own jump table.
/// The 114 as item 5358 found them, before item 5366 answered the
/// Nothing and Cheat arms' ([`crate::wholekey`]).
pub const NO_OPTION_ENTRIES: usize = 114;

pub const NO_OPTION_ARMS: [(Arm, usize); 5] = [
    (Arm::Nothing, 36),
    (Arm::Cheat, 21),
    (Arm::Acts, 11),
    (Arm::Default, 6),
    (Arm::ScriptIde, 40),
];

/// The one entry of the switch's empty arm that holds an option, `(entry,
/// key, option)`: ctrl alt T's 3275, which no `OptionIndex` names (item
/// 5506, `docs/CLIENT_INPUT.md` §113.1).
#[cfg_attr(not(test), expect(dead_code, reason = "the arms' test reads it"))]
pub const EMPTY_WITH_OPTION: (usize, i32, i16) = (85, 0x6_0054, 3275);

/// `exec_keymap`'s epilogue: `mov ecx, [ebp−0xc]`, `pop edi`, `mov
/// fs:[0], ecx`, `pop esi`, `mov esp, ebp`, `pop ebp`, `ret 8`.
const EPILOGUE: [u8; 18] = [
    0x8b, 0x4d, 0xf4, 0x5f, 0x64, 0x89, 0x0d, 0, 0, 0, 0, 0x5e, 0x8b, 0xe5, 0x5d, 0xc2, 0x08, 0,
];

/// **Each entry's [`Arm`]**: `exec_keymap`'s switch read from the
/// install's executable (its address from the linker map): `cmp esi,
/// imm8`, `ja` the default, `movzx eax, byte [esi + table]`, `jmp [eax·4 +
/// jumps]`. An arm is [`Arm::Nothing`] when its bytes are the epilogue,
/// [`Arm::Cheat`] when it opens on `cmp dword [ecx + cheat_keys], 0; je`
/// (or on `semaphore[0] & 4`'s `jne` and then that), else
/// [`Arm::Acts`]. `modes` is [`default_modes`].
pub fn exec_keymap_arms(install: &std::path::Path, modes: &[i32]) -> Result<Vec<Arm>, String> {
    let map_path = install.join("sbl/rise_z.map");
    let bytes = std::fs::read(&map_path).map_err(|e| format!("{}: {e}", map_path.display()))?;
    let map = String::from_utf8_lossy(&bytes);
    let va =
        map_address(&map, "?exec_keymap@Console@@QAEXHH@Z").ok_or("exec_keymap not in the map")?;
    let exe = install.join("riseofnations.exe");
    let pe = rondata::pe::Pe::open(&exe.to_string_lossy()).ok_or("riseofnations.exe: not a PE")?;
    let code = pe
        .bytes_at(va, 0x40)
        .ok_or("exec_keymap: out of the image")?;
    let word = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let at = |pat: &[u8]| code.windows(pat.len()).position(|w| w == pat);
    let cmp = at(&[0x83, 0xfe]).ok_or("no cmp esi")?;
    let last = code[cmp + 2] as usize;
    let ja = cmp + 3;
    if code[ja..ja + 2] != [0x0f, 0x87] {
        return Err("no ja after the cmp".into());
    }
    let default = (va + ja as u32 + 6).wrapping_add(word(&code[ja + 2..]));
    let table = word(&code[at(&[0x0f, 0xb6, 0x86]).ok_or("no movzx")? + 3..]);
    let jumps = word(&code[at(&[0xff, 0x24, 0x85]).ok_or("no jmp")? + 3..]);
    let index = pe
        .bytes_at(table, last + 1)
        .ok_or("the byte table: out of the image")?;
    let mut cheat = vec![0x83, 0xb9];
    cheat.extend(CHEAT_KEYS_OFFSET.to_le_bytes());
    cheat.extend([0x00, 0x0f, 0x84]);
    let semaphore = [0xf6, 0x80, 0x20, 0x08, 0, 0, 0x04, 0x0f, 0x85];
    let mut arms = Vec::with_capacity(ENTRIES);
    for (e, &mode) in modes.iter().enumerate().take(ENTRIES) {
        if mode == SCRIPT_IDE_OPTIONS {
            arms.push(Arm::ScriptIde);
            continue;
        }
        let target = match index.get(e) {
            Some(&i) => {
                let j = pe
                    .bytes_at(jumps + 4 * u32::from(i), 4)
                    .ok_or("the jump table")?;
                word(j)
            }
            None => default,
        };
        let b = pe.bytes_at(target, 32).ok_or("an arm: out of the image")?;
        arms.push(if target == default {
            Arm::Default
        } else if b.starts_with(&EPILOGUE) {
            Arm::Nothing
        } else if b.starts_with(&cheat)
            || (b[0] == 0xa1 && b[5..14] == semaphore && b[18..].starts_with(&cheat))
        {
            Arm::Cheat
        } else {
            Arm::Acts
        });
    }
    Ok(arms)
}

/// **Each entry's name**, `KeyMap::keymap_strings`: the wide string its
/// dynamic initializer stores into the entry's `String` (`mov [abs],
/// imm32`, `C7 05`, into `keymap_strings + entry · sizeof(String)`, the
/// string's data at its offset 0), read from the install's executable,
/// with `sizeof(String)` from its PDB. An entry whose store is not of
/// that shape is `None`.
pub fn entry_names(install: &std::path::Path) -> Result<Vec<Option<String>>, String> {
    let map_path = install.join("sbl/rise_z.map");
    let bytes = std::fs::read(&map_path).map_err(|e| format!("{}: {e}", map_path.display()))?;
    let map = String::from_utf8_lossy(&bytes);
    let at = |s: &str| map_address(&map, s).ok_or_else(|| format!("{s} not in the map"));
    let strings = at("?keymap_strings@KeyMap@@2PAVString@@A")?;
    let init = at("??__E?keymap_strings@KeyMap@@2PAVString@@A@@YAXXZ")?;
    // The initializer ends where the next function of the map begins.
    let end = map
        .lines()
        .filter_map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            (w.get(3) == Some(&"f"))
                .then(|| u32::from_str_radix(w.get(2)?, 16).ok())
                .flatten()
        })
        .filter(|&va| va > init)
        .min()
        .ok_or("no function after the initializer")?;
    let pdb = install.join("sbl/rise.pdb");
    let size = rondata::pdb::Types::open(&pdb)
        .and_then(|t| t.size_of("String"))
        .ok_or("String: not in rise.pdb")? as u32;
    let exe = install.join("riseofnations.exe");
    let pe = rondata::pe::Pe::open(&exe.to_string_lossy()).ok_or("riseofnations.exe: not a PE")?;
    let code = pe
        .bytes_at(init, (end - init) as usize)
        .ok_or("the initializer: out of the image")?;
    let mut names = vec![None; ENTRIES];
    for i in 0..code.len().saturating_sub(10) {
        if code[i..i + 2] != [0xc7, 0x05] {
            continue;
        }
        let word = |j: usize| u32::from_le_bytes([code[j], code[j + 1], code[j + 2], code[j + 3]]);
        let (to, data) = (word(i + 2), word(i + 6));
        let Some(d) = to.checked_sub(strings) else {
            continue;
        };
        let e = (d / size) as usize;
        if d % size != 0 || e >= ENTRIES || names[e].is_some() {
            continue;
        }
        let Some(wide) = pe.bytes_at(data, 256) else {
            continue;
        };
        let units: Vec<u16> = wide
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .take_while(|&u| u != 0)
            .collect();
        let name = String::from_utf16_lossy(&units);
        if !name.is_empty() && name.bytes().all(|b| b.is_ascii_graphic()) {
            names[e] = Some(name);
        }
    }
    Ok(names)
}

/// Whether a resolved key is one a person can press: positive, with a
/// virtual key in its low word. A bare modifier bit is a dependent of an
/// unbound entry, and the original's lookup matches it on no press.
pub fn pressable(key: i32) -> bool {
    key > 0 && key & 0xffff != 0
}

/// `(answered, bound)` of a default map: the bound entries that are not
/// of `out` ([`left_out`]), and those of them `answered` names with the
/// map's own key.
pub fn count(map: &[(i32, i32)], answered: &[(usize, i32)], out: &[usize]) -> (usize, usize) {
    let counted = |e: usize, k: i32| pressable(k) && !out.contains(&e);
    let bound = (0..map.len()).filter(|&e| counted(e, map[e].0)).count();
    let held = answered
        .iter()
        .filter(|&&(e, vk)| map.get(e).is_some_and(|&(k, _)| counted(e, k) && k == vk))
        .count();
    (held, bound)
}

/// Every entry the client answers, with the key it answers it on.
pub fn answered() -> Vec<(usize, i32)> {
    DEFAULT_ENTRIES
        .iter()
        .zip(KEYMAP_DEFAULTS)
        .map(|(&e, (key, shift, _))| (e, virtual_key(key, shift)))
        .chain(
            TRAIN_ENTRIES
                .iter()
                .zip(TRAIN_KEYS)
                .map(|(&e, &(key, _))| (e, virtual_key(key, false))),
        )
        .chain(
            TYPED_TRAIN_ENTRIES
                .iter()
                .zip(TYPED_TRAINS)
                .map(|(&e, (key, _, _))| (e, virtual_key(key, false))),
        )
        .chain(TYPED_RESEARCH_ENTRIES.iter().zip(TYPED_RESEARCHES).map(
            |(&e, (key, ctrl, _, _))| (e, virtual_key(key, false) | if ctrl { CTRL } else { 0 }),
        ))
        .chain(
            PAGE_KEY_ENTRIES
                .iter()
                .zip(PAGE_KEYS)
                .map(|(&e, (key, shift, _, _))| (e, virtual_key(key, shift))),
        )
        .chain(
            PAGE_OPENER_ENTRIES
                .iter()
                .zip(PAGE_OPENERS)
                .map(|(&e, (key, shift, ctrl, _))| {
                    (e, virtual_key(key, shift) | if ctrl { CTRL } else { 0 })
                }),
        )
        .chain(
            FORM_KEY_ENTRIES
                .iter()
                .zip(FORM_KEYS)
                .map(|(&e, (key, shift, _))| (e, virtual_key(key, shift) | ALT)),
        )
        .chain(
            STANCE_KEY_ENTRIES
                .iter()
                .zip(STANCE_KEYS)
                .map(|(&e, (key, _))| (e, virtual_key(key, true))),
        )
        .chain(WINDOW_ENTRIES)
        .chain(cycle_answered().into_iter().map(|(e, vk, _)| (e, vk)))
        .chain(UNIT_CYCLES.iter().map(|c| (c.entry, c.key)))
        .chain(GENERAL_CYCLES.iter().map(|c| (c.entry, c.key)))
        .chain(MILITARY_CYCLES.iter().map(|c| (c.entry, c.key)))
        .chain(crate::wholekey::DOES_NOTHING)
        .chain(crate::wholekey::CHEAT_OFF)
        .chain(crate::wholekey::ACTS.iter().map(|&(e, k, _)| (e, k)))
        .chain(crate::wholekey::DEFAULT)
        .chain(crate::wholekey::HELP.iter().map(|&(e, k, ..)| (e, k)))
        .chain(crate::wholekey::ADVANCE.iter().map(|&(e, k, ..)| (e, k)))
        .chain(crate::wholekey::STRIP.iter().map(|&(e, k, _)| (e, k)))
        .chain([crate::wholekey::BAR])
        .chain(crate::wholekey::STATS.iter().map(|&(e, k, _)| (e, k)))
        .chain(crate::wholekey::STAT_STEPS.map(|(e, k, _)| (e, k)))
        .chain([(OPTION_FORWARD_ENTRY, virtual_key(FORWARD_KEY, false))])
        .chain(ATTACK_GROUND_ENTRIES.map(|e| (e, virtual_key(ATTACK_GROUND_KEY, false))))
        .chain([(AIRSTRIKE_ENTRY, virtual_key(AIRSTRIKE_KEY, false))])
        .chain([(REPAIR_ENTRY, virtual_key(REPAIR_KEY, false))])
        .chain(PANEL_KEYS.iter().map(|&(e, key, ctrl, alt, ..)| {
            let mods = if ctrl { CTRL } else { 0 } | if alt { ALT } else { 0 };
            (e, virtual_key(key, false) | mods)
        }))
        .chain([BACK_TO_WORK_KEY].map(|(e, k)| (e, virtual_key(k, true))))
        .chain(AIR_KEY_ENTRIES.map(|(e, k)| (e, virtual_key(k, false))))
        .chain([
            (190, crate::wholekey::STOP_SPELL_KEY),
            crate::wholekey::PING,
        ])
        .chain(
            SPELL_KEYS
                .iter()
                .map(|&(e, key, _, _)| (e, virtual_key(key, false))),
        )
        .chain(
            MARKET_KEYS
                .iter()
                .map(|&(e, key, shift, _, _)| (e, virtual_key(key, shift))),
        )
        .collect()
}

/// The cycles' entries the client answers, `(entry, key, (option, type))`.
pub fn cycle_answered() -> Vec<(usize, i32, (u16, i32))> {
    let mut out = Vec::new();
    for (&(plain, ctrl, shift), &(_, vk, ty)) in CYCLE_ENTRIES.iter().zip(&CYCLE_KEYS) {
        out.push((plain, vk, (OPTION_CYCLE_BUILDTYPE, ty)));
        let ctrl_option = if shift.is_some() {
            OPTION_CYCLE_NOZOOM
        } else {
            OPTION_CYCLE_BUILDTYPE
        };
        out.push((ctrl, vk | CTRL, (ctrl_option, ty)));
        if let Some(shift) = shift {
            out.push((shift, vk | SHIFT, (OPTION_CYCLE_ALL, ty)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The driven tests' install ([`crate::driven::install`]), or a path
    /// that holds none.
    fn install() -> std::path::PathBuf {
        crate::driven::install().unwrap_or_else(|| std::path::PathBuf::from("../../game"))
    }

    /// The skip, on a machine with no install alone: tables that do not
    /// read off an install that stands are a red (item 5489).
    fn skip(e: impl std::fmt::Display) {
        assert!(!install().join("data").is_dir(), "{e}");
        println!("skipping: {e}");
    }

    /// **The original's keys do here what they do there, K of M** (P21):
    /// every entry the client answers carries the original's default key
    /// for that entry, and the selection kind [`KEYMAP_DEFAULTS`] gives
    /// each is the entry's `default_types`; the count is the pin. A key
    /// of [`OURS`] is never one the client claims as the original's.
    #[test]
    fn the_original_s_keys_are_answered_k_of_m() {
        let (map, options) = match default_tables(&install()) {
            Ok(m) => m,
            Err(e) => {
                skip(e);
                return;
            }
        };
        for &(entry, vk) in &answered() {
            assert_eq!(
                map[entry].0, vk,
                "entry {entry}: the client answers {vk:#x}, the original binds {:#x}",
                map[entry].0
            );
        }
        for (&entry, &(_, _, kind)) in DEFAULT_ENTRIES.iter().zip(&KEYMAP_DEFAULTS) {
            assert_eq!(map[entry].1, kind, "entry {entry}'s selection kind");
        }
        for (&entry, &ty) in TRAIN_ENTRIES.iter().zip(&TRAIN_KEY_TYPES) {
            assert_eq!(map[entry].1, ty, "entry {entry}'s building type");
        }
        // A typed train's entry (item 5341): its building type, and the
        // option and param the window queues through `get_key_type`.
        for (&entry, (_, ty, unit)) in TYPED_TRAIN_ENTRIES.iter().zip(TYPED_TRAINS) {
            assert_eq!(map[entry].1, ty, "entry {entry}'s building type");
            assert_eq!(
                options[entry],
                (OPTION_TRAIN, unit as i16),
                "entry {entry}'s option and unit"
            );
        }
        // A typed research's entry (item 5347): its building type, and
        // the option and param `get_key_type` resolves.
        for (&entry, (_, _, ty, param)) in TYPED_RESEARCH_ENTRIES.iter().zip(TYPED_RESEARCHES) {
            assert_eq!(map[entry].1, ty, "entry {entry}'s building type");
            assert_eq!(
                options[entry],
                (OPTION_RESEARCH, param as i16),
                "entry {entry}'s option and param"
            );
        }
        // The build page's entries (item 5351): mode 1, for any
        // selection, the option and param the window arms or turns; the
        // openers: mode 0, a citizen's (50), no type. No earlier entry on
        // an opener's key is one a citizen's selection passes: another
        // mode's, or a kind that is neither −1, −3 nor 50.
        let modes = default_modes(&install()).expect("default_modes reads");
        for (&entry, (_, _, option, param)) in PAGE_KEY_ENTRIES.iter().zip(PAGE_KEYS) {
            assert_eq!(
                (map[entry].1, modes[entry]),
                (-1, 1),
                "entry {entry}'s kind and mode"
            );
            assert_eq!(
                options[entry],
                (option as i16, param as i16),
                "entry {entry}'s option and param"
            );
        }
        // The stance keys (item 5354): units' (−3), mode 0, on shift. No
        // entry before one is on its key, of any mode, and no mode-1 entry
        // is on it at all: `lookup` reaches it first with the page open or
        // shut.
        for (&entry, &(key, option)) in STANCE_KEY_ENTRIES.iter().zip(&STANCE_KEYS) {
            assert_eq!(
                (map[entry].0, map[entry].1, modes[entry]),
                (virtual_key(key, true), -3, 0),
                "entry {entry}'s key, kind and mode"
            );
            assert_eq!(
                options[entry],
                (OPTION_STANCE as i16, option as i16),
                "entry {entry}'s option and param"
            );
            for e in (0..ENTRIES).filter(|&e| e != entry && map[e].0 == map[entry].0) {
                assert!(
                    e > entry && modes[e] != 1,
                    "entry {e} (mode {}) is on stance entry {entry}'s key",
                    modes[e]
                );
            }
        }
        // The form keys (item 5354): units' (−3), mode 0, on alt; the
        // same walk as the stance keys', but for entry 164 on alt F, a
        // selection holding the Aircraft Carrier's (`CARRIER`), which
        // `Input::form_key` yields to.
        for (&entry, &(key, shift, form)) in FORM_KEY_ENTRIES.iter().zip(&FORM_KEYS) {
            assert_eq!(
                (map[entry].0, map[entry].1, modes[entry]),
                (virtual_key(key, shift) | ALT, -3, 0),
                "entry {entry}'s key, kind and mode"
            );
            assert_eq!(
                options[entry],
                (OPTION_FORM as i16, form as i16),
                "entry {entry}'s option and param"
            );
            for e in (0..ENTRIES).filter(|&e| e != entry && map[e].0 == map[entry].0) {
                if (e, entry) == (164, 170) {
                    assert_eq!(
                        (modes[e], map[e].1),
                        (0, crate::input::CARRIER),
                        "entry 164"
                    );
                    continue;
                }
                assert!(
                    e > entry && modes[e] != 1,
                    "entry {e} (mode {}, kind {}, option {:?}) is on form entry {entry}'s key",
                    modes[e],
                    map[e].1,
                    options[e]
                );
            }
        }
        for (&entry, (.., option)) in PAGE_OPENER_ENTRIES.iter().zip(PAGE_OPENERS) {
            assert_eq!(
                (map[entry].1, modes[entry]),
                (50, 0),
                "entry {entry}'s kind and mode"
            );
            assert_eq!(
                options[entry],
                (option as i16, -1),
                "entry {entry}'s option"
            );
            for e in 0..entry {
                assert!(
                    map[e].0 != map[entry].0
                        || modes[e] != 0
                        || ![-1, -3, 50].contains(&map[e].1)
                        // B's 159 asks its leader too (`can_attack_ground`),
                        // and the layer asks it first (item 5417, §80.8).
                        || (e, entry) == (ATTACK_GROUND_ENTRIES[0], 387),
                    "entry {e} comes before opener {entry} for a citizen"
                );
            }
        }
        // The spell keys (item 5372, §73): mode 0, `OPTION_SPELL` with
        // the row's spell, the row's caster type. Every other entry a
        // unit selection can reach on the key before a row: another row,
        // a mode-1 page key (walked first, and only with a citizen's page
        // open), or one answered ahead of the walk. A building
        // type's entry, or a buildings-only kind (−2, −4), no unit
        // selection counts.
        for &(entry, key, ty, spell) in &SPELL_KEYS {
            assert_eq!(
                (map[entry].0, map[entry].1, modes[entry]),
                (virtual_key(key, false), ty, 0),
                "spell entry {entry}'s key, caster and mode"
            );
            assert_eq!(
                options[entry],
                (4, spell as i16),
                "spell entry {entry}'s option and spell"
            );
            let building =
                |k: i32| k == -2 || k == -4 || (rondata::load::BASE_BUILDTYPES..0x21f).contains(&k);
            let ahead: Vec<usize> = (0..ENTRIES)
                .filter(|&e| map[e].0 == map[entry].0 && (e < entry || modes[e] == 1))
                .filter(|&e| modes[e] <= 1 && !building(map[e].1))
                .filter(|&e| modes[e] == 0 || !PAGE_KEY_ENTRIES.contains(&e))
                .filter(|&e| !SPELL_KEYS.iter().any(|r| r.0 == e))
                .collect();
            for e in &ahead {
                assert!(
                    [RETURN_ENTRY, CARRIER_RECALL_ENTRY].contains(e)
                        || *e == ATTACK_GROUND_ENTRIES[0],
                    "entry {e} (mode {}, kind {}, option {:?}) is ahead of spell entry {entry}",
                    modes[*e],
                    map[*e].1,
                    options[*e]
                );
            }
        }
        // Y and E on the air (item 5442, §90.1), answered ahead of the
        // spell rows, and B's 159 (item 5417): their keys and kinds.
        // The key is the one the reach reads (item 5445, reader C's
        // F-11), and the kinds are the layer's own constants.
        use crate::input::{AIRPORT, CARRIER};
        assert_eq!(
            AIR_KEY_ENTRIES.map(|(e, k)| {
                let vk = virtual_key(k, false);
                (e, map[e].0, vk, map[e].1, modes[e], options[e])
            }),
            [
                (162, 0x59, 0x59, -5, 0, (45, -1)),
                (165, 0x59, 0x59, CARRIER, 0, (46, -1)),
                (166, 0x45, 0x45, CARRIER, 0, (44, -1)),
                (324, 0x59, 0x59, AIRPORT, 0, (46, -1)),
                (325, 0x45, 0x45, AIRPORT, 0, (44, -1)),
            ],
            "return, carrier recall and repeat, airbase recall and repeat"
        );
        // The mode-0 entries ahead of each on its key (§90.1, §90.4):
        // none before 162 on Y, only 162 before 165, none before 166 on E,
        // and on a building the city's (274, 276) and the typed rows (185,
        // 292, 313), which the walk answers by entry.
        for (e, k) in AIR_KEY_ENTRIES.map(|(e, k)| (e, virtual_key(k, false))) {
            let ahead: Vec<(usize, i32)> = (0..e)
                .filter(|&a| map[a].0 == k && modes[a] == 0)
                .map(|a| (a, map[a].1))
                .collect();
            let want: &[(usize, i32)] = match e {
                165 => &[(162, -5)],
                324 => &[(162, -5), (165, 351), (274, 0x19e)],
                325 => &[(166, 351), (185, 435), (276, 0x19e), (292, 427), (313, 432)],
                _ => &[],
            };
            assert_eq!(ahead, want, "the mode-0 entries ahead of {e}");
        }
        assert_eq!(
            ATTACK_GROUND_ENTRIES.map(|e| (map[e].0, map[e].1, modes[e], options[e])),
            [(0x42, -3, 0, (34, -1)), (0x42, 0x208, 0, (34, -1))],
            "attack ground on units, on the Missile Silo"
        );
        // The panel's twelve, the zoom's twins and the empty 85 (item
        // 5506, §113.1): the install's key, kind and mode, and the option
        // whose arm each event is.
        let rows = PANEL_KEYS
            .iter()
            .zip([16, 26, 14, 33, 9, 10, 25, 31, 51, 29, 28, 279, 43, 27]);
        for (&(e, key, ctrl, alt, kind, _), option) in rows {
            let mods = if ctrl { CTRL } else { 0 } | if alt { ALT } else { 0 };
            assert_eq!(
                (map[e], modes[e], options[e].0),
                ((virtual_key(key, false) | mods, kind), 0, option),
                "panel entry {e}"
            );
        }
        let (e, key) = BACK_TO_WORK_KEY;
        assert_eq!(
            (map[e], modes[e], options[e]),
            ((virtual_key(key, true), -1), 0, (30, -1)),
            "Back to Work on shift J"
        );
        assert_eq!(
            [141, 142, 143, 144].map(|e| (map[e].1, modes[e], options[e].0)),
            [148, 149, 148, 149].map(|o| (-1, 0, o)),
            "the zoom's keys and their twins"
        );
        // F, ctrl Up and ctrl Down (item 5427, §84.3): 156 and 157 are
        // kind −3 (`crate::input::Input::units_selected`), 169 is −1;
        // mode 0; option 24 for the step ahead and 23 for the step back,
        // no object. The kinds are the window's own table's.
        assert_eq!(
            (map[OPTION_FORWARD_ENTRY].0, map[OPTION_FORWARD_ENTRY].1),
            (virtual_key(FORWARD_KEY, false), crate::wholekey::UNITS),
            "F's key and kind"
        );
        let advance = |e: usize, back: bool| (modes[e], options[e], back);
        assert_eq!(advance(OPTION_FORWARD_ENTRY, false), (0, (24, -1), false));
        for &(e, k, back, kind) in &crate::wholekey::ADVANCE {
            assert_eq!((map[e].0, map[e].1), (k, kind), "entry {e}'s key and kind");
            let option = if back { 23 } else { 24 };
            assert_eq!(advance(e, back), (0, (option, -1), back), "entry {e}");
        }
        assert_eq!(
            crate::wholekey::ADVANCE.map(|r| (r.0, map[r.0].1, options[r.0].0)),
            [(157, -3, 24), (169, -1, 23)],
            "ctrl Up and ctrl Down, as the install has them"
        );
        // A on planes (item 5421, §80.9): 160 is kind −5, mode 0,
        // option 36; 155 (kind −6, option 10) comes before it on A.
        assert_eq!(
            [155, AIRSTRIKE_ENTRY].map(|e| (map[e].0, map[e].1, modes[e], options[e])),
            [(0x41, -6, 0, (10, -1)), (0x41, -5, 0, (36, -1))],
            "attack-to and airstrike on A"
        );
        // V on a citizen (item 5433, §88.2): 392 is kind 0x32, mode 0,
        // option 3; the entries before it on V are three building kinds
        // and two spell rows ([`SPELL_KEYS`]' 381 and 386).
        assert_eq!(
            (
                map[REPAIR_ENTRY],
                modes[REPAIR_ENTRY],
                options[REPAIR_ENTRY]
            ),
            ((0x56, 0x32), 0, (3, -1)),
            "repair on V"
        );
        let before: Vec<(usize, i32)> = (0..REPAIR_ENTRY)
            .filter(|&e| map[e].0 == 0x56 && modes[e] == 0)
            .map(|e| (e, map[e].1))
            .collect();
        assert_eq!(
            before,
            [(273, 414), (282, 420), (351, 436), (381, 0x36), (386, 0x49)],
            "the entries ahead of repair on V"
        );
        // The Market's keys (item 5376, §75): each row's key, kind (the
        // Market, `0x1b4`), mode 0 and `(option, good)` the install's; and
        // the entries ahead of a row on its key, in mode 0 or masked, are
        // none a Market selection reaches: a unit kind (−3, −5, −6, each
        // asking `lookup`'s `+0x49` clear, no building selection), the
        // city (`0x19e`) or another building type.
        for &(e, key, shift, good, buy) in &MARKET_KEYS {
            let vk = virtual_key(key, shift);
            assert_eq!(map[e], (vk, 0x1b4), "Market entry {e}'s key and kind");
            assert_eq!(modes[e], 0, "Market entry {e}'s mode");
            let option = if buy { 57 } else { 60 };
            assert_eq!(
                options[e],
                (option, good as i16),
                "Market entry {e}'s option"
            );
            let ahead: Vec<(usize, i32, i16)> = (0..e)
                .filter(|&f| modes[f] == 0)
                .filter(|&f| {
                    let k = map[f].0;
                    k == vk
                        || (options[f].0 == OPTION_TRAIN && vk & !SHIFT == k)
                        || (options[f].0 == 0xa6 && vk & !(SHIFT | CTRL) == k)
                })
                .map(|f| (f, map[f].1, options[f].0))
                .collect();
            println!("Market entry {e} on {vk:#x}: ahead {ahead:?}");
            for &(f, kind, _) in &ahead {
                assert!(
                    matches!(kind, -3 | -5 | -6) || (kind >= 0 && kind != 0x1b4),
                    "entry {f} (kind {kind}) is ahead of Market entry {e} on {vk:#x}"
                );
            }
        }
        // A cycle's entry is for any selection, and its option and type
        // are the ones the window runs on its key.
        for (entry, _, (option, ty)) in cycle_answered() {
            assert_eq!(map[entry].1, -1, "cycle entry {entry}'s selection kind");
            assert_eq!(
                options[entry],
                (option as i16, ty as i16),
                "cycle entry {entry}'s option and type"
            );
        }
        // A unit cycle's entry is for any selection, and its option is
        // the one whose arm the window's arguments are (item 5324).
        for c in UNIT_CYCLES {
            assert_eq!(map[c.entry].1, -1, "unit cycle entry {}'s kind", c.entry);
            assert_eq!(
                options[c.entry],
                (c.option as i16, -1),
                "unit cycle entry {}'s option",
                c.entry
            );
        }
        // A general cycle's entry (item 5332): the original's key, for any
        // selection, and the option whose arm the arguments are; in
        // [`answered`] since the window runs it (item 5335).
        for c in GENERAL_CYCLES {
            assert_eq!(
                (map[c.entry].0, map[c.entry].1),
                (c.key, -1),
                "general cycle entry {}'s key and kind",
                c.entry
            );
            assert_eq!(
                options[c.entry],
                (c.option as i16, -1),
                "general cycle entry {}'s option",
                c.entry
            );
        }
        // A military cycle's entry (item 5338): the original's key, for
        // any selection, and the option whose arm the arguments are.
        for c in MILITARY_CYCLES {
            assert_eq!(
                (map[c.entry].0, map[c.entry].1),
                (c.key, -1),
                "military cycle entry {}'s key and kind",
                c.entry
            );
            assert_eq!(
                options[c.entry],
                (c.option as i16, -1),
                "military cycle entry {}'s option",
                c.entry
            );
        }
        // A key ours in one selection may be the original's in another (a
        // city's A gathers, a building's a trains); never on an entry the
        // original binds for every selection in the standard panel.
        for vk in OURS {
            for &(entry, _) in answered().iter().filter(|&&(_, k)| k == vk) {
                assert!(
                    map[entry].1 != -1 || modes[entry] != 0,
                    "{vk:#x} is ours and claimed as the original's entry {entry} for any selection"
                );
            }
        }
        let ours_bound = OURS
            .iter()
            .map(|&vk| map.iter().filter(|(k, _)| *k == vk).count())
            .sum::<usize>();
        // The two exclusions (item 5379, §76; DECISIONS 198 §5): the
        // script editor's mode holds 40 bound entries and the cut screens
        // are three, none of either answered; each alone takes its own
        // number out of the 403 the map binds, and both leave the pin.
        let (ide, cut, out) = (script_ide(&modes), cut_screens(), left_out(&modes));
        let bound = |es: &[usize]| es.iter().filter(|&&e| pressable(map[e].0)).count();
        assert_eq!(
            (bound(&ide), bound(&cut)),
            LEFT_OUT,
            "the entries that leave M"
        );
        for e in &out {
            assert!(
                answered().iter().all(|a| a.0 != *e),
                "entry {e} leaves M and the client claims it"
            );
        }
        assert!(
            cut.iter().all(|e| !ide.contains(e)),
            "a cut entry of the editor's mode"
        );
        let (k, m) = ORIGINAL_KEYS;
        assert_eq!(
            count(&map, &answered(), &[]),
            (k, m + LEFT_OUT.0 + LEFT_OUT.1)
        );
        assert_eq!(count(&map, &answered(), &ide), (k, m + LEFT_OUT.1));
        assert_eq!(count(&map, &answered(), &cut), (k, m + LEFT_OUT.0));
        println!(
            "keys: {} of {} bound entries answered; the {} keys that are ours carry {ours_bound} of the original's bindings",
            count(&map, &answered(), &out).0,
            count(&map, &answered(), &out).1,
            OURS.len()
        );
        assert_eq!(count(&map, &answered(), &out), ORIGINAL_KEYS);
    }

    /// **The unanswered entries, by the option each reaches** (item 5341,
    /// P21): every bound entry the client does not answer, read from the
    /// install, grouped by its `keymap_options` option and named by the
    /// install's own `OptionIndex` and `keymap_strings`. The print is the
    /// table; the five largest groups and the total are the pin.
    #[test]
    fn the_unanswered_entries_by_the_option_each_reaches() {
        let (map, options) = match default_tables(&install()) {
            Ok(m) => m,
            Err(e) => {
                skip(e);
                return;
            }
        };
        let names = entry_names(&install()).expect("keymap_strings reads");
        let option_names: std::collections::HashMap<i64, String> =
            rondata::pdb::Types::open(&install().join("sbl/rise.pdb"))
                .and_then(|t| t.enumerators("OptionIndex"))
                .expect("OptionIndex reads")
                .into_iter()
                .rev()
                .map(|(n, v)| (v, n))
                .collect();
        // The names read are the entries': the ones the client answers
        // by name in its own tables.
        assert_eq!(names[252].as_deref(), Some("OPTION_CYCLE_MILITARY"));
        assert_eq!(names[273].as_deref(), Some("OPTION_VILLAGE_PEASANT"));
        let out = left_out(&default_modes(&install()).expect("default_modes reads"));
        let groups = unanswered_by_option(&map, &options, &answered(), &out);
        let total: usize = groups.iter().map(|g| g.1.len()).sum();
        println!(
            "unanswered: {total} of {} bound entries",
            count(&map, &answered(), &out).1
        );
        for (option, entries) in &groups {
            let named = option_names
                .get(&i64::from(*option))
                .map_or("no option", String::as_str);
            let list: Vec<String> = entries
                .iter()
                .map(|&e| {
                    let n = names[e].as_deref().unwrap_or("?");
                    format!("{e} {n} {:#x} {} {}", map[e].0, map[e].1, options[e].1)
                })
                .collect();
            println!(
                "{option:>5} {named:<34} {:>3}: {}",
                entries.len(),
                list.join(", ")
            );
        }
        assert_eq!(
            total + count(&map, &answered(), &out).0,
            count(&map, &answered(), &out).1
        );
        assert!(
            groups
                .iter()
                .all(|g| g.0 != OPTION_TRAIN && g.0 != OPTION_RESEARCH),
            "every OPTION_TRAIN and OPTION_RESEARCH entry is answered"
        );
        let top: Vec<(i16, usize)> = groups.iter().take(5).map(|(o, e)| (*o, e.len())).collect();
        assert_eq!((top, total), (UNANSWERED.0.to_vec(), UNANSWERED.1));
    }

    /// **The help keys, by `exec_keymap`'s arm** (items 5400 and 5427,
    /// `docs/CLIENT_INPUT.md` §80, §84.2): the bound entries of options
    /// `OPTION_TOGGLE_HELP` and `OPTION_PREV_HELP` are
    /// [`crate::wholekey::HELP`] entry for entry, on the install's keys,
    /// of kind −1 and with `keymap_options`' options and objects; each takes
    /// the switch's default, is the first mode-0 entry on its key with no
    /// entry of another mode a game reaches there, is the window's
    /// `Action::Help` with its object, and is answered once. The two
    /// sounds are the PDB's `SoundGlobalCat` slots the window plays by
    /// name (`dynamic_initializer_for_'sound_global_cat_names'@00410fc0`
    /// writes `FEEDBACK` at 0x25 and `PREF_CHANGE` at 0x60).
    #[test]
    fn the_help_keys_by_exec_keymap_s_arm() {
        let (map, options) = match default_tables(&install()) {
            Ok(m) => m,
            Err(e) => {
                skip(e);
                return;
            }
        };
        let modes = default_modes(&install()).expect("default_modes reads");
        let arms = exec_keymap_arms(&install(), &modes).expect("exec_keymap reads");
        let pdb = rondata::pdb::Types::open(&install().join("sbl/rise.pdb")).expect("rise.pdb");
        let named = |e: &str, n: &str| {
            pdb.enumerators(e)
                .and_then(|v| v.into_iter().find(|(m, _)| m == n))
                .map(|v| v.1)
        };
        assert_eq!(
            named("OptionIndex", "OPTION_TOGGLE_HELP"),
            Some(i64::from(OPTION_TOGGLE_HELP))
        );
        assert_eq!(
            [
                named("OptionIndex", "OPTION_TOGGLE_HELP"),
                named("OptionIndex", "OPTION_PREV_HELP"),
                named("KeyMapType", "KEYMAP_OPTION_PREV_HELP"),
            ],
            [
                Some(i64::from(crate::wholekey::HELP_TOGGLE)),
                Some(i64::from(crate::wholekey::HELP_DOWN)),
                Some(115)
            ]
        );
        assert_eq!(named("SoundGlobalCat", "S_FEEDBACK"), Some(0x25));
        assert_eq!(named("SoundGlobalCat", "S_PREF_CHANGE"), Some(0x60));
        let help: Vec<(usize, i32, i16, i32)> = (0..ENTRIES)
            .filter(|&e| {
                let o = options[e].0;
                (o == crate::wholekey::HELP_TOGGLE || o == crate::wholekey::HELP_DOWN)
                    && pressable(map[e].0)
            })
            .map(|e| (e, map[e].0, options[e].0, i32::from(options[e].1)))
            .collect();
        assert_eq!(
            help,
            crate::wholekey::HELP.to_vec(),
            "options 126's and 127's entries"
        );
        for &(e, k, option, object) in &crate::wholekey::HELP {
            assert_eq!((map[e].1, modes[e]), (-1, 0), "entry {e}'s kind and mode");
            assert_eq!(arms[e], Arm::Default, "entry {e}'s arm");
            let first = (0..ENTRIES).find(|&f| modes[f] == 0 && map[f].0 == k);
            assert_eq!(first, Some(e), "entry {e} is first on {k:#x}");
            for f in (0..ENTRIES).filter(|&f| map[f].0 == k && f != e) {
                assert!(
                    modes[f] == 0 || modes[f] == SCRIPT_IDE_OPTIONS,
                    "entry {f} of mode {} is on entry {e}'s key {k:#x}",
                    modes[f]
                );
            }
            assert_eq!(
                crate::wholekey::action(k),
                crate::wholekey::Action::Help {
                    entry: e,
                    option,
                    object
                }
            );
            assert!(
                answered().iter().filter(|x| x.1 == k).count() == 1,
                "the window answers one entry on entry {e}'s key {k:#x}"
            );
        }
    }

    /// **The 114 no-option entries, by what `exec_keymap` does with
    /// each** (item 5358, `docs/CLIENT_INPUT.md` §67): each unanswered
    /// bound entry of option −1 under its [`Arm`], read from the
    /// executable's jump table, named by the PDB's `KeyMapType`. The
    /// arms' counts are the pin. No masked match (`lookup`'s
    /// `OPTION_TRAIN` arm with shift masked, `OPTION_QUEUE`'s with shift
    /// and ctrl; parked 5354a) takes any of their keys; one is behind an
    /// earlier entry on its own key in its own mode (61 behind 27), and
    /// the script editor's that a mode-0 entry binds are counted.
    #[test]
    fn the_no_option_entries_by_exec_keymap_s_arm() {
        let (map, options) = match default_tables(&install()) {
            Ok(m) => m,
            Err(e) => {
                skip(e);
                return;
            }
        };
        let modes = default_modes(&install()).expect("default_modes reads");
        let arms = exec_keymap_arms(&install(), &modes).expect("exec_keymap reads");
        let pdb = rondata::pdb::Types::open(&install().join("sbl/rise.pdb")).expect("rise.pdb");
        let offset = pdb
            .members("Console")
            .and_then(|m| m.into_iter().find(|m| m.name == "cheat_keys"))
            .map(|m| m.offset);
        assert_eq!(
            offset,
            Some(CHEAT_KEYS_OFFSET as usize),
            "Console::cheat_keys"
        );
        let names: std::collections::HashMap<i64, String> = pdb
            .enumerators("KeyMapType")
            .expect("KeyMapType reads")
            .into_iter()
            .map(|(n, v)| (v, n))
            .collect();
        let ide = pdb
            .enumerators("OptionMode")
            .and_then(|e| e.into_iter().find(|(n, _)| n == "SCRIPT_IDE_OPTIONS"));
        assert_eq!(ide.map(|i| i.1), Some(SCRIPT_IDE_OPTIONS as i64));
        let out = left_out(&modes);
        let left: Vec<usize> = unanswered_by_option(&map, &options, &answered(), &out)
            .into_iter()
            .find(|g| g.0 == -1)
            .map(|g| g.1)
            .unwrap_or_default();
        let no_option = UNANSWERED.0.iter().find(|g| g.0 == -1).map_or(0, |g| g.1);
        assert_eq!(left.len(), no_option);
        // The entries out of M that hold a key (item 5379, §76): each a
        // no-option entry, so the 114 item 5358 found are these, the
        // answered and what is left.
        let gone: Vec<usize> = out
            .iter()
            .copied()
            .filter(|&e| pressable(map[e].0))
            .collect();
        for &e in &gone {
            assert_eq!(options[e].0, -1, "entry {e} leaves M with an option");
        }
        let whole: Vec<(usize, i32)> = crate::wholekey::DOES_NOTHING
            .iter()
            .chain(&crate::wholekey::CHEAT_OFF)
            .copied()
            .filter(|w| w.0 != EMPTY_WITH_OPTION.0)
            .collect();
        // Entry 85 (item 5506, §113.1) runs the empty arm and names an
        // option all the same, so the no-option count is not its.
        let (e, k, option) = EMPTY_WITH_OPTION;
        assert_eq!((map[e].0, options[e].0, arms[e]), (k, option, Arm::Nothing));
        let mut none = left.clone();
        none.extend(&gone);
        none.extend(whole.iter().map(|w| w.0));
        none.extend(crate::wholekey::ACTS.iter().map(|a| a.0));
        none.extend(crate::wholekey::DEFAULT.iter().map(|a| a.0));
        none.sort_unstable();
        let mut by: std::collections::BTreeMap<Arm, Vec<usize>> = Default::default();
        for &e in &none {
            by.entry(arms[e]).or_default().push(e);
        }
        for (arm, es) in &by {
            let list: Vec<String> = es
                .iter()
                .map(|&e| {
                    let n = names.get(&(e as i64)).map_or("?", String::as_str);
                    format!("{e} {} {:#x}", n.trim_start_matches("KEYMAP_"), map[e].0)
                })
                .collect();
            println!("{arm:?} {}: {}", es.len(), list.join(", "));
        }
        // `lookup`'s masked arms (mode 0 only): an `OPTION_TRAIN` (47)
        // entry matches the key with shift masked, an `OPTION_QUEUE`
        // (0xa6) entry with shift and ctrl masked.
        for &e in &none {
            let k = map[e].0;
            for f in (0..ENTRIES).filter(|&f| pressable(map[f].0) && map[f].0 != k) {
                let train = options[f].0 == OPTION_TRAIN && k & !SHIFT == map[f].0;
                let queue = options[f].0 == 0xa6 && k & !(SHIFT | CTRL) == map[f].0;
                assert!(
                    !train && !queue,
                    "entry {f} takes entry {e}'s key {k:#x} masked"
                );
            }
        }
        let behind: Vec<(usize, usize)> = none
            .iter()
            .filter_map(|&e| {
                (0..e)
                    .find(|&f| map[f].0 == map[e].0 && modes[f] == modes[e])
                    .map(|f| (e, f))
            })
            .collect();
        assert_eq!(behind, vec![(61, 27)], "an entry behind another on its key");
        let ide_bound = by[&Arm::ScriptIde]
            .iter()
            .filter(|&&e| (0..ENTRIES).any(|f| modes[f] == 0 && map[f].0 == map[e].0))
            .count();
        println!("the script editor's entries a mode-0 entry binds: {ide_bound}");
        assert_eq!(ide_bound, 18);
        let counts: Vec<(Arm, usize)> = by.iter().map(|(a, es)| (*a, es.len())).collect();
        assert_eq!(counts, NO_OPTION_ARMS.to_vec());
        assert_eq!(none.len(), NO_OPTION_ENTRIES);
        // Item 5379 (§76): the exclusion by mode is the script editor's arm,
        // entry for entry; what stayed unanswered with no option was the
        // default arm's six and the two on the console's key; and the
        // executable reaches `Options::set_mode` from the sites the reading
        // of the mode's callers covered, no more.
        let ide_gone: Vec<usize> = script_ide(&modes)
            .into_iter()
            .filter(|&e| pressable(map[e].0))
            .collect();
        assert_eq!(by[&Arm::ScriptIde], ide_gone, "the script editor's entries");
        // Item 5397 (§76.6): the default arm's six are answered, so what
        // stayed was the console's two; item 5472 (§106) answers those
        // behind ours' `cheat_keys`, and none stays.
        assert_eq!(left, Vec::<usize>::new(), "no option's entries unanswered");
        let pe = rondata::pe::Pe::open(&install().join("riseofnations.exe").to_string_lossy())
            .expect("riseofnations.exe");
        let map_text = std::fs::read(install().join("sbl/rise_z.map")).expect("rise_z.map");
        let set_mode = map_address(
            &String::from_utf8_lossy(&map_text),
            "?set_mode@Options@@QAEXW4OptionMode@@HH@Z",
        )
        .expect("Options::set_mode in the map");
        assert_eq!(
            pe.references(set_mode).len(),
            SET_MODE_SITES,
            "the sites that reach Options::set_mode"
        );
        // Item 5366 (§70): the window's whole key answers the Nothing arm's
        // entries and the Cheat arm's, each on the install's key; and each
        // key's first entry in `lookup`'s walk is one of them, in every
        // mode a game reaches. Since item 5472 (§106) the Cheat arm's 21,
        // the console's three among them, under ours' switch.
        let keyed =
            |arm: Arm| -> Vec<(usize, i32)> { by[&arm].iter().map(|&e| (e, map[e].0)).collect() };
        let mut empty = keyed(Arm::Nothing);
        empty.push((e, k));
        empty.sort_unstable();
        assert_eq!(empty, crate::wholekey::DOES_NOTHING.to_vec());
        let cheat = keyed(Arm::Cheat);
        assert_eq!(cheat, crate::wholekey::CHEAT_OFF.to_vec());
        let console: Vec<(usize, i32)> = cheat
            .into_iter()
            .filter(|(e, _)| crate::wholekey::CONSOLE.contains(e))
            .collect();
        // `exec_keymap`'s case 2, 3 and 4 (item 5495, §104.5: alt F1 too).
        assert_eq!(
            console,
            vec![(2, 0xc0), (3, 0x100c0), (4, 0x40070)],
            "the console's keys"
        );
        // The acting arms built (item 5369, §71): each of the install's
        // Acts arm on its key, and the first mode-0 entry there.
        let acts = keyed(Arm::Acts);
        for &(e, k, a) in &crate::wholekey::ACTS {
            assert!(acts.contains(&(e, k)), "entry {e} acts on {k:#x}");
            let first = (0..ENTRIES).find(|&f| modes[f] == 0 && map[f].0 == k);
            assert_eq!(first, Some(e), "entry {e} is first on {k:#x}");
            assert_eq!(crate::wholekey::action(k), a, "entry {e}'s action");
            assert!(
                answered().iter().filter(|x| x.1 == k).count() == 1,
                "the window answers one entry on entry {e}'s key {k:#x}"
            );
        }
        // The default arm's six (item 5397, §76.6): `DEFAULT` entry for
        // entry on the install's keys, each the first mode-0 entry on its
        // key and the only one of any mode a game reaches, answered once.
        assert_eq!(keyed(Arm::Default), crate::wholekey::DEFAULT.to_vec());
        for &(e, k) in &crate::wholekey::DEFAULT {
            assert_eq!(options[e].0, -1, "entry {e} has no option");
            let first = (0..ENTRIES).find(|&f| modes[f] == 0 && map[f].0 == k);
            assert_eq!(first, Some(e), "entry {e} is first on {k:#x}");
            for f in (0..ENTRIES).filter(|&f| map[f].0 == k && f != e) {
                assert!(
                    modes[f] == 0 || modes[f] == SCRIPT_IDE_OPTIONS,
                    "entry {f} of mode {} is on entry {e}'s key {k:#x}",
                    modes[f]
                );
            }
            assert_eq!(
                crate::wholekey::action(k),
                crate::wholekey::Action::Default(e)
            );
            assert!(
                answered().iter().filter(|x| x.1 == k).count() == 1,
                "the window answers one entry on entry {e}'s key {k:#x}"
            );
        }
        // The six windows (item 5376, §75): the Acts arm is `ACTS` and
        // `CUT`, entry for entry on the install's keys; each cut entry is
        // the first mode-0 entry on its key, taken and answered nothing,
        // and not counted.
        let mut built: Vec<(usize, i32)> = crate::wholekey::ACTS
            .iter()
            .map(|&(e, k, _)| (e, k))
            .chain(crate::wholekey::CUT)
            .collect();
        built.sort_unstable();
        assert_eq!(built, acts, "the Acts arm is ACTS and CUT");
        for &(e, k) in &crate::wholekey::CUT {
            let first = (0..ENTRIES).find(|&f| modes[f] == 0 && map[f].0 == k);
            assert_eq!(first, Some(e), "entry {e} is first on {k:#x}");
            assert_eq!(crate::wholekey::action(k), crate::wholekey::Action::Cut(e));
            assert!(
                answered().iter().all(|x| x.1 != k),
                "the window answers an entry on cut entry {e}'s key {k:#x}"
            );
        }
        let others: Vec<(usize, i32)> = answered()
            .into_iter()
            .filter(|a| !whole.contains(a))
            .collect();
        for &(e, k) in &whole {
            let first = (0..ENTRIES)
                .find(|&f| modes[f] == 0 && map[f].0 == k)
                .expect("an entry on the key");
            assert_eq!(
                crate::wholekey::action(k),
                crate::wholekey::Action::Nothing(first),
                "entry {e}'s key {k:#x}"
            );
            assert!(
                whole.iter().any(|w| w.0 == first),
                "entry {first} is first on entry {e}'s key {k:#x}"
            );
            for f in (0..ENTRIES).filter(|&f| map[f].0 == k && f != e) {
                assert!(
                    modes[f] == 0 || modes[f] == SCRIPT_IDE_OPTIONS,
                    "entry {f} of mode {} is on entry {e}'s key {k:#x}",
                    modes[f]
                );
            }
            assert!(
                others.iter().all(|a| a.1 != k),
                "the window answers another entry on entry {e}'s key {k:#x}"
            );
        }
    }

    /// The pieces the lister rests on, with no install: a map line's
    /// address, a key's virtual key, and a count that refuses a wrong key
    /// and an unbound entry.
    #[test]
    fn the_key_lister_reads_a_map_and_counts() {
        let map = " 0002:000294f0       ?default_keys@KeyMap@@2PAHA 00aee4f0     keymap.obj\n";
        assert_eq!(
            map_address(map, "?default_keys@KeyMap@@2PAHA"),
            Some(0xaee4f0)
        );
        assert_eq!(map_address(map, "?default_modes@KeyMap@@2PAHA"), None);
        assert_eq!(virtual_key(DELETE, false), 0x2e);
        assert_eq!(virtual_key('t', true), 0x10054);
        assert_eq!(virtual_key('q', false), 0x51);
        let mut twins = [(0x43, -1), (CTRL, -1), (SHIFT, -1), (0xdb, -1)];
        resolve_dependents(&mut twins, &[0, 1, 1, 0]);
        assert_eq!(twins.map(|t| t.0), [0x43, 0x2_0043, 0x1_0043, 0xdb]);
        let table = [(0x51, -4), (0, -1), (0x10054, -3)];
        assert_eq!(count(&table, &[(0, 0x51), (2, 0x10054)], &[]), (2, 2));
        assert_eq!(count(&table, &[(0, 0x45), (1, 0)], &[]), (0, 2));
        // An entry left out is neither bound nor answerable, and one left
        // out that binds nothing moves no count.
        assert_eq!(count(&table, &[(0, 0x51), (2, 0x10054)], &[2]), (1, 1));
        assert_eq!(count(&table, &[(0, 0x51), (2, 0x10054)], &[1]), (2, 2));
        assert_eq!(
            script_ide(&[0, SCRIPT_IDE_OPTIONS, 1, SCRIPT_IDE_OPTIONS]),
            [1, 3]
        );
        assert_eq!(left_out(&[SCRIPT_IDE_OPTIONS, 0]), [0, 5, 74, 75]);
        // The twins of an unbound entry are a bare modifier each: no key
        // reaches them, so they are neither bound nor answerable.
        let mut bare = [(0, -1), (CTRL, -1), (SHIFT, -1), (0x51, -1)];
        resolve_dependents(&mut bare, &[0, 1, 1, 0]);
        assert_eq!(bare.map(|t| t.0), [0, CTRL, SHIFT, 0x51]);
        assert_eq!(count(&bare, &[(1, CTRL), (3, 0x51)], &[]), (1, 1));
        // The unanswered, by option: an answered entry and an unbound one
        // are in no group; a wrong key answers nothing; the larger group
        // first, a tie by the lower option.
        let table = [
            (0x41, -1),
            (0x42, -1),
            (0, -1),
            (0x43, -1),
            (0x44, -1),
            (0x45, -1),
        ];
        let options = [(47, 50), (48, 1), (47, 2), (-1, -1), (47, 3), (-1, -1)];
        assert_eq!(
            unanswered_by_option(&table, &options, &[(0, 0x41), (1, 0x99)], &[]),
            vec![(-1, vec![3, 5]), (47, vec![4]), (48, vec![1])]
        );
        assert_eq!(
            unanswered_by_option(&table, &options, &[(0, 0x41), (1, 0x99)], &[3, 4]),
            vec![(-1, vec![5]), (48, vec![1])]
        );
    }

    /// The pure function, with no install: ctrl alt P is entry 21's and
    /// does nothing; P alone, ctrl P and alt P (cheat 20's) by their arms;
    /// alt F3 is 27's, ahead of 61; a key with a named key and the bare
    /// character of a composed one.
    #[test]
    fn the_whole_key_answers_the_original_s_empty_entries() {
        use crate::input::Mods;
        use crate::wholekey::{Action, action, virtual_key, whole};
        use winit::keyboard::{Key, NamedKey};
        let p = Key::Character(winit::keyboard::SmolStr::new("p"));
        let vk = virtual_key(&p, None).unwrap();
        let m = |shift, ctrl, alt| Mods { shift, ctrl, alt };
        assert_eq!(action(whole(vk, m(false, true, true))), Action::Nothing(21));
        assert_eq!(action(whole(vk, m(false, false, false))), Action::Window);
        assert_eq!(action(whole(vk, m(false, true, false))), Action::Window);
        assert_eq!(
            action(whole(vk, m(false, false, true))),
            Action::Nothing(20)
        );
        let f3 = virtual_key(&Key::Named(NamedKey::F3), None).unwrap();
        assert_eq!(
            action(whole(f3, m(false, false, true))),
            Action::Nothing(27)
        );
        assert_eq!(action(f3), Action::Window);
        // Alt W composed as `∑`: the bare key is the letter.
        let sigma = Key::Character(winit::keyboard::SmolStr::new("∑"));
        assert_eq!(virtual_key(&sigma, None), None);
        let w = virtual_key(&sigma, Some('w')).unwrap();
        assert_eq!(action(whole(w, m(true, false, true))), Action::Nothing(12));
    }
}
