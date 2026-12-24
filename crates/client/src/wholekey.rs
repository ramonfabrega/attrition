//! **The window's whole key** (item 5366, `docs/CLIENT_INPUT.md` §70,
//! `docs/PLAY.md` P21): a press as `KeyMap::lookup@007d4780` matches it,
//! the Windows virtual key in the low word with `0x1_0000` shift,
//! `0x2_0000` ctrl and `0x4_0000` alt, and what the window does with it. Its test is in `play::keys`.
//!
//! The window's arms below this match on winit's logical key, which drops
//! the modifiers: ctrl alt P reached the `p` arm and paused. [`action`]
//! runs first, on the whole key, and answers the original's entries that
//! do nothing in a retail game with nothing: `Console::exec_keymap@007c2ce0`'s
//! empty arm (§67.1, Nothing) and its arms behind `Console::cheat_keys`,
//! which `System::init@00599700` sets from `prefs2_get` with the default 0
//! (`xor edx, edx` at `0x5997e1`).

use winit::keyboard::{Key, NamedKey};

use crate::frame::resources::Area;
use crate::input::Mods;

/// The shift bit of a whole key.
pub const SHIFT: i32 = 0x1_0000;
/// The ctrl bit of a whole key.
pub const CTRL: i32 = 0x2_0000;
/// The alt bit of a whole key.
pub const ALT: i32 = 0x4_0000;

/// **The entries whose arm is the switch's epilogue** (§67.1's Nothing,
/// item 5358), `(entry, key)`: the press does nothing in the original.
/// 27 and 61 share alt F3; `lookup` finds 27. 85, ctrl alt T, is the one
/// with an option, 3275, which no `OptionIndex` names (item 5506, §113.1).
pub const DOES_NOTHING: [(usize, i32); 37] = [
    (6, 0x6002d),
    (12, 0x50057),
    (13, 0x40021),
    (14, 0x40022),
    (15, 0x60021),
    (16, 0x60022),
    (17, 0x60024),
    (18, 0x60023),
    (21, 0x60050),
    (23, 0x4004b),
    (26, 0x40071),
    (27, 0x40072),
    (28, 0x6004d),
    (29, 0x7004d),
    (34, 0x60051),
    (37, 0x50048),
    (39, 0x5004f),
    (40, 0x50042),
    (46, 0x40047),
    (48, 0x50044),
    (49, 0x40044),
    (52, 0x400bb),
    (54, 0x400bd),
    (55, 0x40041),
    (56, 0x50041),
    (59, 0x4002e),
    (60, 0x60071),
    (61, 0x40072),
    (64, 0x40075),
    (65, 0x40076),
    (66, 0x60076),
    (67, 0x40079),
    (68, 0x40077),
    (76, 0x70044),
    (78, 0x60079),
    (79, 0x60078),
    (85, 0x60054),
];

/// **The entries behind `Console::cheat_keys`** (§67.1's Cheat), off in a
/// retail game, `(entry, key)`: all 21. Entries 2 and 3
/// (`SYSTEM_TOGGLE_DEBUG_CONSOLE`, `` ` `` and shift `` ` ``) toggle the
/// console window under the switch (`Console::exec_keymap@007c2ce0`, case 2
/// to 4), and do nothing at 0; ours holds the switch as its own, off in the
/// app (item 5472, `docs/CLIENT_INPUT.md` §106; [`CONSOLE`]).
pub const CHEAT_OFF: [(usize, i32); 21] = [
    (2, 0xc0),
    (3, 0x100c0),
    (4, 0x40070),
    (7, 0x60046),
    (8, 0x50046),
    (19, 0x6004c),
    (20, 0x40050),
    (22, 0x60044),
    (24, 0x5004a),
    (25, 0x4004a),
    (30, 0x60008),
    (35, 0x40051),
    (38, 0x4004f),
    (62, 0x60074),
    (63, 0x40074),
    (69, 0x40078),
    (70, 0x6007a),
    (71, 0x4007a),
    (72, 0x50053),
    (81, 0x50045),
    (82, 0x60041),
];

/// **The debug console's three** of [`CHEAT_OFF`] (item 5472, §106; entry 4,
/// alt F1, item 5495, `exec_keymap`'s same case, run on the packet): under ours' `cheat_keys` (`--cheat-keys`, or `CheatKeys=1` in the
/// app's settings file) the window toggles the console on them; at 0 they
/// do nothing, as the original's retail game.
pub const CONSOLE: [usize; 3] = [2, 3, 4];

/// **The entries of `exec_keymap`'s acting arms the window builds**
/// (item 5369, §71), `(entry, key, action)`: `SYSTEM_END_SCENARIO_TEST`
/// (73), which acts only inside a scenario test (`semaphore[1] & 0x40`)
/// and so does nothing in a game; `SYSTEM_HILITE_UP` and `_DOWN` (83, 84),
/// the selection's hilite index ([`crate::hilite`]); `OPTION_NEXT_MESSAGE`
/// and `_PREV_MESSAGE` (108, 109), `MessageWin::next_event(1)` and `(0)`
/// ([`crate::event_walk`]). Item 5376 (§75): three of the six windows,
/// `SYSTEM_SCREENSHOT` (9), the scene's `SCREENSHOT` flag toggled for the
/// next drawn frame, and `SYSTEM_SAVE_GAME` and `_LOAD_GAME` (103, 104),
/// the save and load screens, here the menu's SAVE GAME and LOAD GAME.
pub const ACTS: [(usize, i32, Action); 8] = [
    (9, 0x60053, Action::Screenshot),
    (73, 0x6007b, Action::Nothing(73)),
    (83, 0x40026, Action::Hilite { up: true }),
    (84, 0x40028, Action::Hilite { up: false }),
    (103, 0x40053, Action::Save),
    (104, 0x4004c, Action::Load),
    (108, 0x20, Action::Event { forward: true }),
    (109, 0x10020, Action::Event { forward: false }),
];

/// **The strip's three entries** (item 5560, `docs/CLIENT_INPUT.md`
/// §124.5), `(entry, key, area)`: `OPTION_TOGGLE_IFACE_RESOURCES`, `_INFRA`
/// and `_MARKET`, alt R, alt E and alt M, of kind −1. `exec_keymap`'s
/// default arm plays `S_FEEDBACK` and runs options 314, 316 and 315.
pub const STRIP: [(usize, i32, Area); 3] = [
    (132, 0x40052, Area::Resource),
    (133, 0x40045, Area::Infra),
    (134, 0x4004d, Area::Market),
];

/// **The bar's entry** (item 5562, `docs/CLIENT_INPUT.md` §124.6):
/// `OPTION_TOGGLE_IFACE_MAIN`, alt I, of kind −1, option 317.
pub const BAR: (usize, i32) = (131, 0x40049);

/// **The score list's ten entries** (item 5589, `docs/CLIENT_INPUT.md`
/// §137), `(entry, key, page)`: alt shift 1 to 9 and 0, of kind −1, options
/// 135 to 144. Nine write `stat_mode`, not in the keys' order, and show the
/// list; the tenth hides it, `None`, and keeps the page.
pub const STATS: [(usize, i32, Option<u32>); 10] = [
    (121, 0x50031, Some(0)),
    (122, 0x50032, Some(2)),
    (123, 0x50033, Some(3)),
    (124, 0x50034, Some(1)),
    (125, 0x50035, Some(4)),
    (126, 0x50036, Some(5)),
    (127, 0x50037, Some(6)),
    (128, 0x50038, Some(7)),
    (129, 0x50039, Some(8)),
    (130, 0x50030, None),
];

/// **The score list's two steps** (item 5620, `docs/CLIENT_INPUT.md`
/// §137.1), `(entry, key, forward)`: F12 and shift F12, of kind −1, options
/// 123 and 124 ([`stat_step`]).
pub const STAT_STEPS: [(usize, i32, bool); 2] = [(119, 0x7b, true), (120, 0x1_007b, false)];

/// **`Options::exec@007188c0`'s options 123 and 124** (:908 to :942): the
/// page and whether the list is hidden after a step from `page`. A hidden
/// list is shown, at the first page or the last; the step past either end
/// goes round and hides it.
pub fn stat_step(page: u32, hidden: bool, forward: bool) -> (u32, bool) {
    match (forward, hidden) {
        (true, true) => (0, false),
        (true, false) => ((page + 1) % 9, page == 8),
        (false, true) => (8, false),
        (false, false) => (page.checked_sub(1).unwrap_or(8), page == 0),
    }
}

/// **The entries of `exec_keymap`'s default arm with no option** (§67.1's
/// Default, item 5397, §76.6), `(entry, key)`: `SYSTEM_TOGGLE_GAME_CONSOLE`
/// (31), `_INCREASE_NET_RATIO` and `_DECREASE_NET_RATIO` (51, 53),
/// `_SCRIPT_EDITOR_EDIT_MODE` (80), `_MARWAN_START` and `_STOP` (459,
/// 460). The arm plays `S_FEEDBACK` and runs `Options::exec@0072c4b0`
/// with option −1: no order, the panel's armed spot and placement
/// cleared ([`crate::input::Input::exec_no_option`]).
pub const DEFAULT: [(usize, i32); 6] = [
    (31, 0x60047),
    (51, 0x600bb),
    (53, 0x600bd),
    (80, 0x60045),
    (459, 0x600db),
    (460, 0x600dd),
];

/// **The help keys, options 126 and 127** (`OPTION_TOGGLE_HELP` and
/// `OPTION_PREV_HELP`, items 5400 and 5427, `docs/CLIENT_INPUT.md` §80 and
/// §84.2), `(entry, key, option, object)`: `OPTION_TOGGLE_HELP` (114,
/// ctrl Z) and `OPTIONS_HELP_LOW`, `_MEDIUM`, `_HIGH` (116 to 118, ctrl
/// alt 1 to 3), each with the object `keymap_options` gives it, and the
/// step down (`KEYMAP_OPTION_PREV_HELP`, 115, ctrl shift Z, option 127). `exec_keymap`'s default arm
/// plays `S_FEEDBACK` and runs `Options::exec@007188c0` with the option
/// and the object (`LeaderData::get_key_type` returns a negative object
/// as it is, and passes 1 to 3, no type, through): its common block
/// clears the armed spot and placement, and its shared arm for 126 and
/// 127 sets `prefs.verbosity` ([`help_level`]), says the level and plays
/// `S_PREF_CHANGE`.
pub const HELP: [(usize, i32, i16, i32); 5] = [
    (114, 0x2005a, HELP_TOGGLE, -1),
    (115, 0x3005a, HELP_DOWN, -1),
    (116, 0x60031, HELP_TOGGLE, 1),
    (117, 0x60032, HELP_TOGGLE, 2),
    (118, 0x60033, HELP_TOGGLE, 3),
];

/// `OptionIndex`'s `OPTION_TOGGLE_HELP` (126): a step up, or a level.
pub const HELP_TOGGLE: i16 = 126;
/// `OPTION_PREV_HELP` (127), `Options::exec`'s step down in the same arm;
/// entry 115, `KEYMAP_OPTION_PREV_HELP`, is its one key.
pub const HELP_DOWN: i16 = 127;

/// **The arrows of `OPTION_ADVANCE` and `OPTION_ABOUT`** (item 5411,
/// `docs/CLIENT_INPUT.md` §80.6), `(entry, key, back, kind)`:
/// `OPTION_FORWARD2` (157, ctrl Up, option 24) and `OPTION_DOWN` (169,
/// ctrl Down, option 23). `exec_keymap`'s default arm plays `S_FEEDBACK`
/// and runs `Options::exec@007188c0`, whose shared arm steps the
/// selection ([`crate::input::Event::Advance`]). Plain F (156) is the
/// layer's. The kind is the entry's `default_types` (item 5427, §84.1):
/// `KeyMap::lookup@007d4780` takes 157's −3 only on a select group with
/// members and no building ([`UNITS`]), 169's −1 on any.
pub const ADVANCE: [(usize, i32, bool, i32); 2] =
    [(157, 0x20026, false, UNITS), (169, 0x20028, true, ANY)];

/// `KeyMap::lookup`'s kind −1: any selection, an empty one included.
pub const ANY: i32 = -1;
/// `KeyMap::lookup`'s kind −3: a select group whose `get_num` is not zero
/// and whose `+0x49` (buildings) is clear.
pub const UNITS: i32 = -3;

/// **`Options::exec`'s arm for `OPTION_TOGGLE_HELP`** (§80): with a
/// negative object the level steps by one, four wrapping to none and none
/// read as low, so a press walks low, medium, high, low; with an object it
/// is that level, high at most.
pub fn next_verbosity(verbosity: i32, object: i32) -> i32 {
    if object < 0 {
        match (verbosity + 1) % 4 {
            0 => 1,
            v => v,
        }
    } else {
        object.min(3)
    }
}

/// **The shared arm of options 126 and 127** (§80, §84.2): 126 is
/// [`next_verbosity`]; 127 takes none to high, else one down, none read
/// as high, so a press walks high, medium, low, high; it reads no object.
pub fn help_level(verbosity: i32, option: i16, object: i32) -> i32 {
    if option == HELP_TOGGLE {
        next_verbosity(verbosity, object)
    } else {
        match verbosity - 1 {
            v if v <= 0 => 3,
            v => v,
        }
    }
}

/// **The acting arms that open a screen v1 cuts** (item 5376, §75;
/// CLAUDE.md, "Cut from v1"), `(entry, key)`: `SYSTEM_TOGGLE_MP_STAT_WIN`
/// (5, the multiplayer stats window, `mp_stat_win`), `SYSTEM_SCRIPT_EDITOR`
/// (74, `ScriptEditor::exec`) and `SYSTEM_SCRIPT_LOG` (75,
/// `ScriptLogWin::exec`). The window takes the key and does nothing, so no
/// arm below reads it without its modifiers; they are not counted in
/// `play::keys::ORIGINAL_KEYS`.
pub const CUT: [(usize, i32); 3] = [(5, 0x5004e), (74, 0x6005a), (75, 0x60058)];

/// What the window does with a whole key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The original's entry takes the key and does nothing in a retail
    /// game: the window does nothing either.
    Nothing(usize),
    /// Entries 83 and 84: the hilite index stepped.
    Hilite { up: bool },
    /// Entries 108 and 109: the message window's events walked.
    Event { forward: bool },
    /// Entry 9: the next drawn frame's shot owed, toggled.
    Screenshot,
    /// Entry 103: the menu's SAVE GAME.
    Save,
    /// Entry 104: the menu's LOAD GAME.
    Load,
    /// Item 5560: an area of the resources strip opened or closed.
    Strip(Area),
    /// [`BAR`]: the bar opened or closed.
    Bar,
    /// A [`STATS`] entry: the score list's page, or the list hidden.
    Stats(Option<u32>),
    /// A [`STAT_STEPS`] entry: the score list's page stepped.
    StatStep { forward: bool },
    /// A [`CUT`] entry: a screen v1 cuts; the window does nothing.
    Cut(usize),
    /// A [`DEFAULT`] entry: the feedback sound, and the armed option
    /// cleared.
    Default(usize),
    /// A [`HELP`] entry, with its option and object: the feedback sound,
    /// the armed option cleared, the help's level set ([`help_level`])
    /// and the preference sound.
    Help {
        entry: usize,
        option: i16,
        object: i32,
    },
    /// An [`ADVANCE`] entry, with its kind: the feedback sound, the
    /// armed option cleared, and the selection's step, behind it for
    /// `back`; an entry of kind [`UNITS`] only where the selection
    /// reaches it ([`crate::input::Input::units_selected`]).
    Advance { back: bool, kind: i32 },
    /// The window's own arms answer the key, by its logical key.
    Window,
}

/// The whole key of a virtual key with the held modifiers.
pub fn whole(vk: i32, mods: Mods) -> i32 {
    vk | if mods.shift { SHIFT } else { 0 }
        | if mods.ctrl { CTRL } else { 0 }
        | if mods.alt { ALT } else { 0 }
}

/// **The keys the map holds an entry for** (item 5526,
/// `docs/CLIENT_INPUT.md` §119.3), `(virtual key, modifiers)`: bit `m` of
/// the second is the whole key `vk | m << 16` bound by an entry of a mode a
/// game's panel reaches (`play::keys::script_ide`'s are left out), whatever
/// its kind. `driven::press` checks it against the install's `default_keys`.
/// The virtual keys are decimal: `docs_guard` reads a hex literal as a
/// constant built, and a row here builds none a specification names.
///
/// The first row is virtual key 0, no key of a keyboard: the unbound entries
/// hold it, bare or as a modifier a parent never gave a key, and the
/// original's lookup answers a message of it with the first (§121.1).
pub const BOUND: [(i32, u8); 79] = [
    (0, 0b0000_0111),
    (8, 0b0100_0001),
    (9, 0b0000_0001),
    (13, 0b0001_0111),
    (19, 0b0000_0001),
    (27, 0b0000_0001),
    (32, 0b0000_0011),
    (33, 0b0101_0101),
    (34, 0b0101_0101),
    (35, 0b0100_0000),
    (36, 0b0101_0111),
    (37, 0b0000_0100),
    (38, 0b0001_0100),
    (39, 0b0000_0100),
    (40, 0b0001_0100),
    (45, 0b0100_0001),
    (46, 0b0001_0101),
    (48, 0b0010_0000),
    (49, 0b0110_0000),
    (50, 0b0110_0000),
    (51, 0b0110_0000),
    (52, 0b0010_0000),
    (53, 0b0010_0000),
    (54, 0b0010_0000),
    (55, 0b0010_0000),
    (56, 0b0010_0000),
    (57, 0b0010_0000),
    (65, 0b0111_0111),
    (66, 0b0011_0111),
    (67, 0b0001_0111),
    (68, 0b1111_0111),
    (69, 0b0111_0111),
    (70, 0b0111_0111),
    (71, 0b0101_0111),
    (72, 0b0011_0111),
    (73, 0b0001_0111),
    (74, 0b0011_0011),
    (75, 0b0001_0111),
    (76, 0b0111_0111),
    (77, 0b1101_0111),
    (78, 0b0011_0111),
    (79, 0b0011_0111),
    (80, 0b0101_0001),
    (81, 0b0101_0111),
    (82, 0b0011_0011),
    (83, 0b0111_0111),
    (84, 0b0101_0011),
    (85, 0b0001_0111),
    (86, 0b0001_0001),
    (87, 0b0011_0001),
    (88, 0b0100_0111),
    (89, 0b0000_0111),
    (90, 0b0101_1111),
    (99, 0b0000_0001),
    (105, 0b0000_0001),
    (107, 0b0000_0001),
    (109, 0b0000_0001),
    (112, 0b0001_0000),
    (113, 0b0101_0000),
    (114, 0b0001_0000),
    (116, 0b0101_0000),
    (117, 0b0001_0000),
    (118, 0b0101_0000),
    (119, 0b0001_0000),
    (120, 0b0101_0001),
    (121, 0b0101_0101),
    (122, 0b0101_0001),
    (123, 0b0100_0011),
    (186, 0b0000_0111),
    (187, 0b0101_0001),
    (188, 0b0000_0111),
    (189, 0b0101_0001),
    (190, 0b0111_0111),
    (191, 0b0000_0111),
    (192, 0b0000_0011),
    (219, 0b0100_0101),
    (220, 0b0000_0001),
    (221, 0b0100_0101),
    (222, 0b0000_0111),
];

/// **The bound keys no selection is sure to find** (item 5551,
/// `docs/CLIENT_INPUT.md` §121.1), `(virtual key, modifiers, on a build
/// page, kinds)`: every key of [`BOUND`] with no mode-0 entry of kind −1,
/// the `default_types` of its mode-0 entries, and whether an entry of the
/// build page's mode holds it too. `driven::press` checks it against the
/// install's tables.
pub const SCOPED: [(i32, i32, bool, &[i32]); 41] = [
    (38, 2, false, &[-3]),
    (
        65,
        0,
        true,
        &[
            -6, -5, 414, 420, 423, 424, 425, 427, 428, 430, 432, 437, 438, 439, 443,
        ],
    ),
    (65, 1, false, &[-3]),
    (65, 2, false, &[351, 427, 428, 430, 432]),
    (
        66,
        0,
        true,
        &[
            -34, 50, 54, 58, 73, 423, 424, 425, 430, 432, 436, 437, 438, 439, 443, 447, 520,
        ],
    ),
    (66, 1, true, &[50]),
    (66, 2, false, &[50, 430, 432, 447]),
    (66, 4, false, &[447]),
    (69, 0, true, &[351, 414, 427, 432, 435, 447]),
    (69, 1, false, &[-3]),
    (69, 2, false, &[-3, 427, 432]),
    (70, 0, true, &[-3, 414, 427, 432, 436, 443, 447]),
    (70, 1, false, &[436]),
    (70, 2, false, &[427, 432, 447]),
    (70, 4, false, &[-3, 351, 447]),
    (71, 0, true, &[-6, 427, 428, 436, 447, 520]),
    (71, 1, false, &[-3, 436]),
    (71, 2, false, &[427, 428, 520]),
    (72, 0, true, &[-3, 427, 428, 432, 443, 447, 520]),
    (72, 1, false, &[-3]),
    (72, 2, false, &[427, 428, 432, 447, 520]),
    (72, 4, false, &[447]),
    (76, 5, false, &[-3]),
    (77, 0, true, &[-3, 414, 427, 428, 436]),
    (77, 1, false, &[436]),
    (77, 2, false, &[428]),
    (78, 4, false, &[-3]),
    (81, 0, true, &[-4, 50, 52, 54, 66, 435]),
    (82, 0, true, &[-6, -2, 435]),
    (82, 1, false, &[-3, -2]),
    (82, 5, false, &[-3]),
    (84, 0, true, &[-6, -5, 432, 435, 436]),
    (84, 1, false, &[-3, 436]),
    (86, 0, false, &[50, 54, 73, 414, 420, 436]),
    (86, 4, false, &[-3]),
    (87, 0, true, &[50, 58, 69, 414, 430, 435]),
    (87, 4, false, &[-3]),
    (89, 0, false, &[-5, 50, 54, 58, 351, 414, 447]),
    (90, 0, true, &[-3, 414]),
    (90, 1, false, &[-3]),
    (90, 4, false, &[50]),
];

/// Kind −3 on an entry of option 34, attack ground: `lookup` asks besides
/// whether the group's leader `can_attack_ground`.
pub const GROUND: i32 = -34;

/// `\\`, the one key of option `0xa6` (entry 190): `lookup` compares it with
/// shift and ctrl masked.
pub const STOP_SPELL_KEY: i32 = 220;

/// **Insert**, plain: `KEYMAP_OPTION_PING`, entry 101, option 86 (item
/// 5592, `docs/CLIENT_INPUT.md` §138.2). `_PING2` holds no key.
pub const PING: (usize, i32) = (101, 0x2d);

/// Whether a whole key is entry 190's, shift and ctrl masked.
pub fn stops_spell(whole: i32) -> bool {
    whole & !(SHIFT | CTRL) == STOP_SPELL_KEY
}

/// **Whether `KeyMap::lookup@007d4780` finds an entry for a whole key**
/// (item 5551, §121.1): one the map binds, whose kind the selection passes
/// (`holds`) or which the open build page has; else, by the entry's option,
/// one the key matches with a modifier masked: shift on a train key
/// (`0x2f`), shift and ctrl on `0xa6`. A key it finds nowhere does nothing.
pub fn finds(whole: i32, page: bool, holds: impl Fn(i32) -> bool) -> bool {
    let scoped = SCOPED.iter().find(|r| r.0 | r.1 << 16 == whole);
    let kinds = |r: &(i32, i32, bool, &[i32])| r.2 && page || r.3.iter().any(|&k| holds(k));
    bound(whole) && scoped.is_none_or(kinds)
        || stops_spell(whole)
        || crate::input::typed_rows().iter().any(|r| {
            r.4 == crate::input::OPTION_TRAIN && char_vk(r.1) == Some(whole & !SHIFT) && holds(r.3)
        })
}

/// Whether [`BOUND`] holds a whole key.
pub fn bound(whole: i32) -> bool {
    BOUND
        .iter()
        .any(|&(vk, mods)| vk == whole & 0xffff && mods >> (whole >> 16) & 1 != 0)
}

/// The Windows virtual key of a press: a named key's, or the bare
/// character's (`key_without_modifiers`, which alt and shift do not
/// compose), else the logical character's. `None` for a key with none
/// here.
pub fn virtual_key(key: &Key, bare: Option<char>) -> Option<i32> {
    match key {
        Key::Named(n) => named_vk(*n),
        Key::Character(c) => char_vk(bare.or_else(|| c.chars().next())?),
        _ => None,
    }
}

/// **The key a virtual key is pressed by**, [`virtual_key`] the other way
/// about: a function key or a character's. `None` for one no keyboard here
/// has.
pub fn key_of(vk: i32) -> Option<Key> {
    let named = usize::try_from(vk - 0x70).ok().and_then(|i| F_KEYS.get(i));
    let typed = || ('!'..='~').find(|&c| char_vk(c) == Some(vk));
    match named {
        Some(&n) => Some(Key::Named(n)),
        None => typed().map(|c| Key::Character(c.to_string().into())),
    }
}

/// **The key a keypad key arrives as** (item 5525, `docs/CLIENT_INPUT.md`
/// §113.6): `d3dgl.dll`'s window procedure turns `VK_NUMPAD0` to `9` into
/// `0` to `9` and `VK_DECIMAL` into `VK_OEM_PERIOD` (`0x10012750`) before
/// `SysMessageHandler::OnKey@00549450`, whatever character a layout puts on
/// the point. `pad` is `Delivered::Key`'s.
pub fn folded(pad: u8) -> char {
    char::from_digit(pad.into(), 10).unwrap_or('.')
}

/// The function keys, `VK_F1` (`0x70`) on, in order.
pub const F_KEYS: [NamedKey; 12] = [
    NamedKey::F1,
    NamedKey::F2,
    NamedKey::F3,
    NamedKey::F4,
    NamedKey::F5,
    NamedKey::F6,
    NamedKey::F7,
    NamedKey::F8,
    NamedKey::F9,
    NamedKey::F10,
    NamedKey::F11,
    NamedKey::F12,
];

fn named_vk(n: NamedKey) -> Option<i32> {
    use NamedKey as N;
    if let Some(i) = F_KEYS.iter().position(|&f| f == n) {
        return Some(0x70 + i as i32);
    }
    Some(match n {
        N::Backspace => 0x08,
        N::Tab => 0x09,
        N::Enter => 0x0d,
        N::Pause => 0x13,
        N::Escape => 0x1b,
        N::Space => 0x20,
        N::PageUp => 0x21,
        N::PageDown => 0x22,
        N::End => 0x23,
        N::Home => 0x24,
        N::ArrowLeft => 0x25,
        N::ArrowUp => 0x26,
        N::ArrowRight => 0x27,
        N::ArrowDown => 0x28,
        N::Insert => 0x2d,
        N::Delete => 0x2e,
        _ => return None,
    })
}

fn char_vk(c: char) -> Option<i32> {
    Some(match c {
        'a'..='z' | 'A'..='Z' | '0'..='9' => c.to_ascii_uppercase() as i32,
        ' ' => 0x20,
        ';' => 0xba,
        '=' => 0xbb,
        ',' => 0xbc,
        '-' => 0xbd,
        '.' => 0xbe,
        '/' => 0xbf,
        '`' => 0xc0,
        '[' => 0xdb,
        '\\' => 0xdc,
        ']' => 0xdd,
        '\'' => 0xde,
        _ => return None,
    })
}

/// **What the window does with a whole key**: the first entry of
/// [`DOES_NOTHING`], [`CHEAT_OFF`], [`CUT`], [`DEFAULT`], [`HELP`],
/// [`ADVANCE`], [`STRIP`], [`BAR`], [`STATS`], [`STAT_STEPS`] or [`ACTS`] on it, as `lookup` walks them in enum order, by its action
/// ([`Action::Nothing`] for the first two, [`Action::Cut`] for the third,
/// [`Action::Default`] for the fourth, [`Action::Help`] for the fifth);
/// else [`Action::Window`].
pub fn action(whole: i32) -> Action {
    let mut taken: Option<(usize, Action)> = None;
    let nothing = DOES_NOTHING
        .iter()
        .chain(&CHEAT_OFF)
        .map(|&(e, k)| (e, k, Action::Nothing(e)));
    let cut = CUT.iter().map(|&(e, k)| (e, k, Action::Cut(e)));
    let default = DEFAULT.iter().map(|&(e, k)| (e, k, Action::Default(e)));
    let help = HELP.iter().map(|&(e, k, option, object)| {
        (
            e,
            k,
            Action::Help {
                entry: e,
                option,
                object,
            },
        )
    });
    let advance = ADVANCE
        .iter()
        .map(|&(e, k, back, kind)| (e, k, Action::Advance { back, kind }));
    for (e, k, a) in nothing
        .chain(cut)
        .chain(default)
        .chain(help)
        .chain(advance)
        .chain(STRIP.map(|(e, k, area)| (e, k, Action::Strip(area))))
        .chain([(BAR.0, BAR.1, Action::Bar)])
        .chain(STATS.map(|(e, k, page)| (e, k, Action::Stats(page))))
        .chain(STAT_STEPS.map(|(e, k, forward)| (e, k, Action::StatStep { forward })))
        .chain(ACTS)
    {
        if k == whole && taken.is_none_or(|(t, _)| e < t) {
            taken = Some((e, a));
        }
    }
    taken.map_or(Action::Window, |(_, a)| a)
}
