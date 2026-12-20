//! **A person's input, as orders** (item 4145, `docs/CLIENT_INPUT.md`): a press,
//! a right press and a key, under the camera the client draws with, turned
//! into packages in the minted script's own vocabulary
//! (`rondata::recgame::Order`: a frame, the issuing slot, a `group` and one
//! command behind it), which reach the walk through the turn pump
//! (`rondata::free::FreeRunner::issue`) and a recording through
//! `recgame::minted_packages` — the door the script uses
//! (`docs/RECGAME.md` §9.2). Nothing here needs a window.
//!
//! - **A press selects** the unit, of any slot the issuing slot sees
//!   (item 5365, §69), whose figures' bounding
//!   spheres the pixel's sight passes nearest ([`unit_score`], item 5345,
//!   `docs/CLIENT_INPUT.md` §60), failing one the drawn object whose anchor
//!   (its point at its own height, through `world_to_screen`) is nearest
//!   the pixel, within [`PICK_RADIUS`]; a press on nothing clears the
//!   selection. A press while a building is chosen places it instead.
//! - **A drag selects a box** ([`View::boxed_seen`], item 4180,
//!   `docs/CLIENT_INPUT.md` §7, §64, §69): every unit of the first slot,
//!   from the issuing slot's own, that it holds a seen unit of, one of
//!   whose figures' volume centres falls within [`BOX_MARGIN`] of the
//!   dragged rectangle ([`unit_around`]; its anchor where it declares none), as
//!   `Console::on_left_up@007cde90` takes them — in object order, listed by
//!   `TypeIndex` as `SelectGroup::add@00716c10` inserts them, and filtered
//!   by the default profile's civilian rule.
//! - **A right press** on the ground, with units selected, moves them: a
//!   `move_to` with the right-click's fields the script carries, and for
//!   more than one unit the formation `Console::down@007cd8f0` reads off
//!   the selection ([`View::formation`]). On an
//!   object it gives what `Console::execute_at_cursor` issues there
//!   ([`Input::on_object`], item 4179, `docs/CLIENT_INPUT.md` §6): help to
//!   build one's own site, gather at one's own camp with room, repair, or
//!   attack another slot's object.
//! - **A key** with a building selected trains the unit [`TRAIN_KEYS`]
//!   binds it to on a building of its type; with units selected it chooses the building
//!   [`BUILD_KEYS`] binds, which the next press places.
//!
//! **The ground under a pixel** ([`ground_at`]) is the camera's inverse
//! onto the heightfield, and an integer point: the continuous solution is
//! rounded to the nearest integer (`f64::round`), and kept only when the
//! original's own forward arithmetic (`render::camera::world_to_screen`)
//! takes it back to the same pixel; otherwise the nearest integer point
//! that does is taken, and where none does (a pixel finer than the integer
//! grid, at a close zoom) the rounded point stands. No float reaches an
//! order's bytes but through that rounding.

use rondata::commands::Command;
use rondata::recgame::Order;
use sim::Pos;
use sim::observe::{ObjId, Scene, TerrainScene};

/// The world units of one tile (`UNITS_PER_TILE`), the grain of the tile
/// heights an object stands at.
pub(crate) const TILE: i32 = 192;
/// The tiles of one cell.
pub(crate) const TILES_PER_CELL: i32 = 4;

/// How near a press must fall to an object's anchor to select it, in
/// pixels. Ours: the original scores bounding volumes in world units
/// (`docs/CLIENT_INPUT.md` §60), which a left press follows for a unit
/// with a sphere; this radius stands for boxes, buildings and the right
/// press's looks.
pub const PICK_RADIUS: i32 = 24;

/// The keys that train or research, and what — each a `queue_up` of the
/// `TypeIndex` on the selected building of [`TRAIN_KEY_TYPES`]' type: the
/// Citizen (50) on V at a city, `KEYMAP_OPTION_VILLAGE_PEASANT` (273);
/// The Art of War (572) on W at a Library, `_LIBRARY_MILITARY` (184), the
/// attacked script's research; the Slingers (82) on G at a Barracks,
/// `_ARMORY_LIGHT` (283), its soldier (item 4195). **The original's
/// defaults** (item 5307, `docs/CLIENT_INPUT.md` §41): until then C, A
/// and S were ours, and C and S are the original's building cycles.
pub const TRAIN_KEYS: &[(char, i32)] = &[('v', 50), ('w', 572), ('g', 82)];
/// The building type each [`TRAIN_KEYS`] row is scoped to, the entry's
/// `default_types`: the city (`0x19e`, any of the scene's `village`
/// buildings), the Library (`0x1b3`) and the Barracks (`0x1ab`).
/// `KeyMap::lookup@007d4780` answers a typed entry only when the
/// selection holds one of its type.
pub const TRAIN_KEY_TYPES: [i32; 3] = [0x19e, 0x1b3, 0x1ab];
/// **The rest of the original's train keys** (item 5341,
/// `docs/CLIENT_INPUT.md` §58): every `OPTION_TRAIN` entry (option 47)
/// [`TRAIN_KEYS`] does not answer, in enum order, each `(key, building
/// type, unit)`: the entry's default key, `default_types` and
/// `keymap_options` param, the param before `LeaderData::get_key_type`
/// resolves it ([`trained_as`]). The entries are
/// `crate::play::keys::TYPED_TRAIN_ENTRIES`. Every [`TRAIN_KEYS`] entry
/// on a key of this table comes before it in the enum, so a key walks
/// [`TRAIN_KEYS`] first and this after, as `KeyMap::lookup` walks the enum.
/// Not on the menu: [`crate::hud::menu`] draws [`TRAIN_KEYS`] alone.
pub const TYPED_TRAINS: [(char, i32, i32); 28] = [
    ('v', 420, 52),
    ('h', 427, 132),
    ('a', 427, 170),
    ('f', 427, 69),
    ('m', 427, 131),
    ('e', 427, 123),
    ('g', 428, 209),
    ('h', 428, 227),
    ('a', 428, 187),
    ('m', 428, 261),
    ('b', 430, 265),
    ('w', 430, 63),
    ('a', 430, 281),
    ('b', 432, 346),
    ('h', 432, 340),
    ('f', 432, 334),
    ('e', 432, 323),
    ('a', 432, 351),
    ('t', 432, 317),
    ('f', 447, 287),
    ('b', 447, 304),
    ('h', 447, 310),
    ('h', 520, 315),
    ('g', 520, 313),
    ('f', 443, 54),
    ('h', 443, 58),
    ('v', 436, 59),
    ('b', 436, 61),
];

/// The entries [`TRAIN_KEYS`] answers, in its order (item 5307): the
/// city's V (273), the Library's W (184) and the Barracks' G (283).
pub const TRAIN_ENTRIES: [usize; 3] = [273, 184, 283];

/// The entries [`TYPED_TRAINS`] answers, in its order (item 5341,
/// `docs/CLIENT_INPUT.md` §58): the rest of `OPTION_TRAIN`'s.
pub const TYPED_TRAIN_ENTRIES: [usize; 28] = [
    282, 285, 287, 289, 291, 292, 294, 296, 298, 300, 302, 304, 305, 307, 309, 311, 313, 315, 317,
    318, 320, 322, 331, 333, 343, 344, 351, 352,
];

/// **The original's research keys** (item 5347, `docs/CLIENT_INPUT.md`
/// §61): every `OPTION_RESEARCH` entry (option 48) of the default map, in
/// enum order, each `(key, ctrl, building type, param)`: the entry's
/// default key (ctrl its `0x20000` bit), `default_types` and
/// `keymap_options` param, the param before `LeaderData::get_key_type`
/// resolves it ([`key_type`]). A unit param is a ctrl `_UPGRADE` entry (and
/// the Tower's A, the Militia's), resolved through the panel; a technology
/// param is resolved through the leader's state. The entries are
/// [`TYPED_RESEARCH_ENTRIES`].
pub const TYPED_RESEARCHES: [(char, bool, i32, i32); 40] = [
    ('q', false, 435, 544),
    ('e', false, 435, 565),
    ('r', false, 435, 558),
    ('t', false, 435, 551),
    ('a', false, 420, 615),
    ('g', true, 427, 82),
    ('h', true, 427, 132),
    ('a', true, 427, 170),
    ('f', true, 427, 69),
    ('e', true, 427, 123),
    ('g', true, 428, 209),
    ('h', true, 428, 227),
    ('a', true, 428, 187),
    ('m', true, 428, 261),
    ('b', true, 430, 265),
    ('a', true, 430, 281),
    ('b', true, 432, 346),
    ('h', true, 432, 340),
    ('f', true, 432, 334),
    ('e', true, 432, 323),
    ('a', true, 432, 351),
    ('f', true, 447, 287),
    ('b', true, 447, 304),
    ('h', true, 447, 310),
    ('h', true, 520, 315),
    ('g', true, 520, 313),
    ('a', false, 423, 612),
    ('b', false, 423, 603),
    ('a', false, 424, 609),
    ('b', false, 424, 600),
    ('a', false, 425, 620),
    ('b', false, 425, 606),
    ('a', false, 443, 593),
    ('b', false, 443, 583),
    ('a', false, 439, 66),
    ('b', false, 439, 596),
    ('a', false, 437, 586),
    ('b', false, 437, 589),
    ('a', false, 438, 623),
    ('b', false, 438, 624),
];

/// The entries [`TYPED_RESEARCHES`] answers, in its order.
pub const TYPED_RESEARCH_ENTRIES: [usize; 40] = [
    183, 185, 186, 187, 281, 284, 286, 288, 290, 293, 295, 297, 299, 301, 303, 306, 308, 310, 312,
    314, 316, 319, 321, 323, 332, 334, 335, 336, 337, 338, 339, 340, 341, 342, 345, 346, 347, 348,
    349, 350,
];

/// **The build page's keys** (item 5351, `docs/CLIENT_INPUT.md` §63): the
/// entries `KeyMap::default_modes` puts in mode 1, `BUILD_OPTIONS`, which
/// `KeyMap::lookup@007d4780` walks first while a citizen's page is open,
/// each `(key, shift, option, param)` in enum order. Every one is for any
/// selection (`default_types` −1). A building's entry (option 0 or 1, a
/// building `TypeIndex`) arms the placement of `get_key_type`'s answer,
/// [`built_as`]; `_NEXT` (B) and `_BACK` (shift B) turn the page, as the
/// page's own buttons do ([`turn`]). A key no row binds falls to mode 0.
pub const PAGE_KEYS: [(char, bool, i32, i32); 25] = [
    ('a', false, OPTION_BUILD_MILITARY, 521),
    ('f', false, OPTION_BUILD, 417),
    ('g', false, OPTION_BUILD, 423),
    ('m', false, OPTION_BUILD, 419),
    ('h', false, OPTION_BUILD, 425),
    ('u', false, OPTION_BUILD, 420),
    ('w', false, OPTION_BUILD, 418),
    ('j', false, OPTION_BUILD, 424),
    ('z', false, OPTION_BUILD, 421),
    ('q', false, OPTION_BUILD, 426),
    ('n', false, OPTION_BUILD, 436),
    ('k', false, OPTION_BUILD_MILITARY, 427),
    ('s', false, OPTION_BUILD_MILITARY, 428),
    ('o', false, OPTION_BUILD_MILITARY, 430),
    ('c', false, OPTION_BUILD, 414),
    ('e', false, OPTION_BUILD, 437),
    ('l', false, OPTION_BUILD, 435),
    ('r', false, OPTION_BUILD_MILITARY, 443),
    ('t', false, OPTION_BUILD_MILITARY, 439),
    ('i', false, OPTION_BUILD_MILITARY, 447),
    ('d', false, OPTION_BUILD_MILITARY, 432),
    ('x', false, OPTION_BUILD_MILITARY, 520),
    ('[', false, OPTION_BUILD, 438),
    ('b', false, OPTION_NEXT, -1),
    ('b', true, OPTION_BACK, -1),
];

/// **The page keys of the standard panel** (item 5351, §63): mode-0
/// entries for a selection holding a citizen (`default_types` 50, which
/// `lookup` counts as `COUNT_PEASANTS` for options 0 to 3), each `(key,
/// shift, ctrl, option)` with no type, so `Options::exec`'s cases 0 to 2
/// open that page: Y and shift B the military page, W and ctrl B the
/// wonders'. B itself (387, the economic page) is ours' Barracks
/// ([`BUILD_KEYS`]), and V (392, `OPTION_REPAIR`) is not built.
pub const PAGE_OPENERS: [(char, bool, bool, i32); 4] = [
    ('y', false, false, OPTION_BUILD_MILITARY),
    ('b', true, false, OPTION_BUILD_MILITARY),
    ('w', false, false, OPTION_BUILD_WONDER),
    ('b', false, true, OPTION_BUILD_WONDER),
];

/// **`OPTION_STANCE`**, `Options::exec@007188c0`'s case `0x11`:
/// `Options::do_stance@00721480(object)` (item 5354, §65).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the keys test reads it; the window keys on the rows"
    )
)]
pub const OPTION_STANCE: i32 = 0x11;

/// **The stance keys** (item 5354, `docs/CLIENT_INPUT.md` §65): the
/// mode-0 entries 177 to 182 for units (`default_types` −3), each `(key,
/// option)` on shift, `OPTION_STANCE` with the combat stance as its param.
/// `LeaderData::get_key_type@006d6ac0` hands a param of 0 to 5 back as it
/// is (a goods type, which no arm of it claims), so the param is
/// `do_stance`'s option: aggressive, raid, raze, defensive, stand ground
/// and hold fire, in the enum's order.
pub const STANCE_KEYS: [(char, i32); 6] =
    [('a', 0), ('r', 3), ('z', 4), ('e', 1), ('g', 2), ('h', 5)];

/// **`OPTION_FORM`**, `Options::exec@007188c0`'s case `0x13`:
/// `Options::do_formation@007215b0(object)` (item 5354, §65).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the keys test reads it; the window keys on the rows"
    )
)]
pub const OPTION_FORM: i32 = 0x13;

/// **The form keys** (item 5354, `docs/CLIENT_INPUT.md` §65): the mode-0
/// entries 170 to 175 for units (−3), each `(key, shift, form)` on alt,
/// `OPTION_FORM` with the formation as its param (`get_key_type` hands
/// −1 and 0 to 4 back as they are): `KEYMAP_OPTION_FORM` (the cycle, −1),
/// `_FORM_LINE`, `_REFUSED`, `_ENVELOP`, `_E_RIGHT` and `_E_LEFT`.
pub const FORM_KEYS: [(char, bool, i32); 6] = [
    ('f', false, -1),
    ('n', false, 0),
    ('v', false, 1),
    ('w', false, 2),
    ('r', true, 3),
    ('l', true, 4),
];

/// **The form row on a key**: the [`FORM_KEYS`] row whose key and shift
/// these are (a capital is shift), its formation.
pub fn form_row(k: char, shift: bool) -> Option<i32> {
    let shift = shift || k.is_ascii_uppercase();
    let k = k.to_ascii_lowercase();
    FORM_KEYS
        .iter()
        .find(|r| r.0 == k && r.1 == shift)
        .map(|r| r.2)
}

/// **The Aircraft Carrier** (`TypeIndex` 351): `default_types` of entry
/// 164 (option 42), which `KeyMap::lookup@007d4780` reaches before alt F's
/// form cycle (170) for a selection that counts one (`GroupData::count
/// (COUNT_TYPE, get_graft(351))`).
pub const CARRIER: i32 = 351;

/// **The spell keys** (item 5372, `docs/CLIENT_INPUT.md` §73): the 13
/// `OPTION_SPELL` (4) entries of the default key map, `(entry, key,
/// caster type, spell)`, in enum order, each plain (no shift, ctrl or
/// alt) and mode 0. `KeyMap::lookup@007d4780` takes the first whose
/// caster type the selection counts (`GroupData::count(COUNT_TYPE,
/// get_graft(type))`, the lineage test); `Console::exec_keymap@007c2ce0`
/// hands its spell through `LeaderData::get_key_type` (a spell is
/// itself) to `Options::exec@007188c0`'s `OPTION_SPELL` arm,
/// `do_spell(t, 0)`: the craft button's path ([`Event::Spell`]). The
/// Spy's Bribe, Counterintelligence and Informer; the General's Forced
/// March, Ambush, Decoy and Entrench; the Scout's Counterintelligence;
/// the Commando's Sabotage and Sniper; the Citizen's and the Scholar's To
/// Arms; the Militia's return to work.
pub const SPELL_KEYS: [(usize, char, i32, i32); 13] = [
    (377, 'b', 0x3a, 0x275),
    (378, 'w', 0x3a, 0x277),
    (379, 'y', 0x3a, 0x27f),
    (380, 'q', 0x36, 0x27c),
    (381, 'v', 0x36, 0x27b),
    (382, 'y', 0x36, 0x27a),
    (383, 'b', 0x36, 0x27d),
    (384, 'w', 0x45, 0x277),
    (385, 'b', 0x49, 0x280),
    (386, 'v', 0x49, 0x281),
    (394, 'q', 0x32, 0x294),
    (395, 'q', 0x34, 0x294),
    (396, 'q', 0x42, 0x293),
];

/// `HELICOPTER` (`0x136`): entry 162's walk (kind −5) counts the air
/// units less the helicopters.
const HELICOPTER: usize = 0x136;

/// **The Market's keys** (item 5376, `docs/CLIENT_INPUT.md` §75):
/// `OPTION_SELL_FOOD` to `OPTION_BUY_OIL`, entries 353 to 360, `(entry,
/// key, shift, good, buy)`. Each is kind `0x1b4` (the Market), option 60
/// (`OPTION_SELL`) or 57 (`OPTION_BUY`) with the good as its object, which
/// `LeaderData::get_key_type@006d6ac0` passes through (a good is no
/// building, unit or technology type). Shift is the purchase.
pub const MARKET_KEYS: [(usize, char, bool, usize, bool); 8] = [
    (353, 'f', false, 0, false),
    (354, 'f', true, 0, true),
    (355, 't', false, 1, false),
    (356, 't', true, 1, true),
    (357, 'm', false, 4, false),
    (358, 'm', true, 4, true),
    (359, 'g', false, 5, false),
    (360, 'g', true, 5, true),
];

/// **Every typed key a building selection answers**, in enum order:
/// `(entry, key, ctrl, building type, option, param)` of [`TRAIN_KEYS`],
/// [`TYPED_TRAINS`] and [`TYPED_RESEARCHES`] merged by entry, as
/// `KeyMap::lookup@007d4780` walks the enum: at a University and a
/// Barracks together A is the University's research (281) before the
/// Barracks' train (287).
pub fn typed_rows() -> Vec<(usize, char, bool, i32, i32, i32)> {
    let mut rows: Vec<_> = TRAIN_ENTRIES
        .iter()
        .zip(TRAIN_KEYS.iter().zip(TRAIN_KEY_TYPES))
        .map(|(&e, (&(k, unit), ty))| (e, k, false, ty, OPTION_TRAIN, unit))
        .chain(
            TYPED_TRAIN_ENTRIES
                .iter()
                .zip(TYPED_TRAINS)
                .map(|(&e, (k, ty, unit))| (e, k, false, ty, OPTION_TRAIN, unit)),
        )
        .chain(
            TYPED_RESEARCH_ENTRIES
                .iter()
                .zip(TYPED_RESEARCHES)
                .map(|(&e, (k, ctrl, ty, param))| (e, k, ctrl, ty, OPTION_RESEARCH, param)),
        )
        .collect();
    rows.sort_unstable_by_key(|r| r.0);
    rows
}

/// **`LeaderData::get_key_type@006d6ac0`** for the typed rows' options
/// (item 5347, `docs/CLIENT_INPUT.md` §61): the object
/// `Console::exec_keymap@007c2ce0` hands `Options::exec` for an entry's
/// `(option, param)`. A param below 0 is itself. A unit type
/// (`0x32..=0x19d`) under `OPTION_TRAIN` is [`trained_as`]; under
/// `OPTION_RESEARCH` it is the first of the panel's buttons
/// (`MiscAccess::options`, here [`Input::panel`]'s) with option 48 whose
/// type is a unit type that `is(param, 0)` (the unit type's vslot `+0x60`,
/// `ObjectTypeData::is@0065f7d0`), else −1. A technology (`0x220..=0x274`)
/// under `OPTION_RESEARCH` is [`researched_as`]. Anything else is the
/// param. A building type (`0x19e..0x21f`), under any option and first,
/// is [`built_as`] (item 5351, §63).
pub fn key_type(
    sim: Option<&sim::Sim>,
    who: usize,
    option: i32,
    param: i32,
    panel: &[Button],
) -> i32 {
    use rondata::load::{BASE_BUILDTYPES, BASE_UNITTYPES};
    let unit = |ti: i32| (BASE_UNITTYPES..BASE_BUILDTYPES).contains(&ti);
    if param < 0 {
        return param;
    }
    // The first arm: a building type, under any option (item 5351).
    if (BASE_BUILDTYPES..0x21f).contains(&param) {
        return built_as(sim, who, param);
    }
    if unit(param) {
        return match option {
            OPTION_TRAIN => trained_as(sim, who, param),
            OPTION_RESEARCH => {
                let tree_of = |sim: &sim::Sim, ti: i32| {
                    sim.tables
                        .unit_types
                        .get(usize::try_from(ti - BASE_UNITTYPES).ok()?)?
                        .tree
                };
                let is = |ty: i32| match sim {
                    Some(sim) => tree_of(sim, ty)
                        .zip(tree_of(sim, param))
                        .is_some_and(|(t, x)| sim.tables.tech_tree.is(t, x, false)),
                    None => ty == param,
                };
                panel
                    .iter()
                    .find(|b| b.option == OPTION_RESEARCH && unit(b.ty) && is(b.ty))
                    .map_or(-1, |b| b.ty)
            }
            _ => param,
        };
    }
    if (0x220..=0x274).contains(&param) && option == OPTION_RESEARCH {
        return researched_as(sim, who, param);
    }
    param
}

/// **The technology a research key queues** (item 5347,
/// `docs/CLIENT_INPUT.md` §61): `LeaderData::get_key_type@006d6ac0`'s
/// arm for `OPTION_RESEARCH` on a technology, through `TypeData`'s vslots
/// as the type record names them (`+0x34` `is_age_type`, `+0x38`
/// `is_epoch_type`, `+0x2c` `is_gov_type`, `+0x40`
/// `is_plain_tech_type`; `TechTypeData` overrides none):
///
/// - **an age**: the next, `0x220 + ages`, at most the Information Age
///   (`0x226`);
/// - **a library epoch**: its line's next, `get_epoch_base(cat) +
///   epoch[cat]` while the level is under 7, else the line's final,
///   `0x243 + cat` (`get_epoch_base@006d6ff0`: military `0x23c`, civic
///   `0x235`, commerce `0x22e`, science `0x227`);
/// - **a government**: the param while `type_avail(t, 1)` and not had,
///   else `t + 2` (`WEALTH`) on the same test, else `t + 4`;
/// - **any other**: of the param and the seven types after it
///   (`NUM_ITEMTYPES`, 1, a step), the first that is a plain tech below
///   `0x275` and not had and is the param itself or has the param in its
///   prerequisite closure (`TechType::is_ultimate_preq@0066c410`); else
///   the param.
///
/// A game with no sim, or a type the tree does not carry, is the param.
pub fn researched_as(sim: Option<&sim::Sim>, who: usize, ti: i32) -> i32 {
    use rondata::load::BASE_TECHTYPES;
    let Some(sim) = sim else {
        return ti;
    };
    let Some(p) = sim.tech.get(who) else {
        return ti;
    };
    let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
    // A technology's tree id: the first technology's, plus its offset.
    let Some(first) = (0..tree.types.len()).find(|&t| tree.kind(t).is_tech()) else {
        return ti;
    };
    let id = |x: i32| {
        usize::try_from(x - BASE_TECHTYPES)
            .ok()
            .map(|i| first + i)
            .filter(|&t| t < tree.types.len() && tree.kind(t).is_tech())
    };
    let had = |x: i32| id(x).is_some_and(|t| tree.has_tech(setup, p, t));
    match ti {
        0x220..=0x226 => (0x220 + p.ages).min(0x226),
        0x227..=0x242 => {
            let Some(sim::tech::Kind::Epoch { line, .. }) = id(ti).map(|t| tree.kind(t)) else {
                return ti;
            };
            let cat = line.index();
            let base = match cat {
                1 => 0x235,
                2 => 0x22e,
                3 => 0x227,
                _ => 0x23c,
            };
            let level = p.epoch[cat];
            if level < 7 {
                base + level
            } else {
                0x243 + cat as i32
            }
        }
        0x26f..=0x274 => {
            for x in [ti, ti + 2] {
                if id(x).is_some_and(|t| sim.type_avail(who as _, t) != 0) && !had(x) {
                    return x;
                }
            }
            ti + 4
        }
        _ => {
            let Some(t) = id(ti) else {
                return ti;
            };
            for x in ti..ti + 8 {
                if !(0x243..0x275).contains(&x) || had(x) {
                    continue;
                }
                if x == ti {
                    return ti;
                }
                if id(x).is_some_and(|y| tree.is_ultimate_preq(setup, t, y, 0)) {
                    return x;
                }
            }
            ti
        }
    }
}

/// **The building a build key places** (item 5351, `docs/CLIENT_INPUT.md`
/// §63): `LeaderData::get_key_type@006d6ac0`'s first arm, a building type
/// (`TypeData::is_build_type`, vslot `+0x14`: `0x19d < t < 0x21f`) under
/// any option, `current_upgrade(param)` of the console's leader, with no
/// graft. Any other type, and a game with no sim or no tree for the type,
/// is the param.
pub fn built_as(sim: Option<&sim::Sim>, who: usize, ti: i32) -> i32 {
    use rondata::load::BASE_BUILDTYPES;
    if !(BASE_BUILDTYPES..0x21f).contains(&ti) {
        return ti;
    }
    let Some(sim) = sim else {
        return ti;
    };
    let types = &sim.tables.build_types;
    let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
    let resolved = (|| {
        let p = sim.tech.get(who)?;
        let t = types
            .get(usize::try_from(ti - BASE_BUILDTYPES).ok()?)?
            .tree?;
        if t >= tree.types.len() {
            return None;
        }
        let up = tree.current_upgrade(setup, p, t);
        let b = types.iter().position(|b| b.tree == Some(up))?;
        Some(b as i32 + BASE_BUILDTYPES)
    })();
    resolved.unwrap_or(ti)
}

/// **The unit a train key queues** (item 5341, `docs/CLIENT_INPUT.md`
/// §58): `LeaderData::get_key_type@006d6ac0`'s arm for `OPTION_TRAIN` on
/// a unit type (`0x32..=0x19d`), `current_upgrade(get_graft(param))` of
/// the console's leader: this nation's variant of the line, at the newest
/// of the line it has. `Console::exec_keymap@007c2ce0` hands what it
/// answers to `Options::exec` as the option's object, and the arm of 47
/// queues it (`GroupOut::issue_queue_up`). Any other type, and a game
/// with no sim or no tree for the type, is the param itself.
pub fn trained_as(sim: Option<&sim::Sim>, who: usize, ti: i32) -> i32 {
    use rondata::load::{BASE_BUILDTYPES, BASE_UNITTYPES};
    if !(BASE_UNITTYPES..BASE_BUILDTYPES).contains(&ti) {
        return ti;
    }
    let Some(sim) = sim else {
        return ti;
    };
    let types = &sim.tables.unit_types;
    let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
    let resolved = (|| {
        let p = sim.tech.get(who)?;
        let t = types
            .get(usize::try_from(ti - BASE_UNITTYPES).ok()?)?
            .tree?;
        if t >= tree.types.len() {
            return None;
        }
        let up = tree.current_upgrade(setup, p, tree.get_graft(setup, p, Some(t))?);
        let u = types.iter().position(|u| u.tree == Some(up))?;
        Some(u as i32 + BASE_UNITTYPES)
    })();
    resolved.unwrap_or(ti)
}
/// The keys that choose a building to place: the Farm (`TypeIndex` 417)
/// and the Barracks (427, item 4195). Ours, not the original's hotkeys.
///
/// The HUD's two buttons are laid from it, labelled by the key. Since item
/// 5411 (§80.6) F reaches `OPTION_FORWARD` first on every unit selection,
/// so the Farm's row is the button's alone.
pub const BUILD_KEYS: &[(char, i32)] = &[('f', 417), ('b', 427)];

/// **How far `OPTION_ADVANCE` steps** (`Options::exec@007188c0`'s
/// `case 0x18`, `local_34 = 0x480`; item 5411, §80.6): one and a half
/// cells ahead.
pub const ADVANCE: i32 = 0x480;

/// **How far `OPTION_ABOUT` steps** (`case 0x17`, `0xffffff40`): a
/// quarter cell behind.
pub const ABOUT: i32 = -0xc0;

/// How far the box test reaches past the dragged rectangle, in pixels: the
/// original's own, `BoundingBox::around_bounding_volume@00544860`'s ±30
/// (`0x41f00000`) on each side of the sorted `select_x`..`select_x2`,
/// `select_y`..`select_y2`.
pub const BOX_MARGIN: i32 = 30;
/// The most members a selection takes: `SelectGroup::add`'s `num < 0x80`.
pub const SELECT_CAP: usize = 0x80;
/// **The four mouse thresholds** (`docs/CLIENT_FIDELITY.md` §3, F01, F02
/// and F04; `docs/CLIENT_INPUT.md` §83): the console's
/// `click_drag_timing`, `click_drag_low_sensitive`,
/// `click_drag_high_sensitive` and `click_drag_right_sensitive`, in that
/// order from `+0x1cf4`, which `Console::on_mouse_move@007cef20` tests a
/// move against. `System::init@00599700` loads them from `rise2.ini`'s
/// [`ClickDrag::KEYS`] (listing 599807–5998ab), each through
/// `prefs2_get@00a2b2a0` with a fallback and a write-back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClickDrag {
    /// Graphic ticks through which a left move is held to [`Self::high`]:
    /// `elapsed <= timing` (a signed compare, `jle` at `7cf141`).
    pub timing: i32,
    /// The left threshold past [`Self::timing`], in the octagonal
    /// `vector_dist` of the move from the press.
    pub low: i32,
    /// The left threshold through [`Self::timing`].
    pub high: i32,
    /// The right button's threshold, at any tick.
    pub right: i32,
}

impl ClickDrag {
    /// `prefs2_get`'s fallbacks, the `edx` each call is given (`5`, `0x14`,
    /// `0x40`, `6`): a profile with none of the keys. Four runs' packets
    /// hold these four (§3), and the oracle prefix's `rise2.ini` holds them
    /// written back under [`Self::KEYS`].
    pub const FALLBACKS: ClickDrag = ClickDrag {
        timing: 5,
        low: 20,
        high: 64,
        right: 6,
    };
    /// The keys, in the loader's order and the fields': `int_str_array`
    /// `+0x1f004`, `+0x1f018`, `+0x1f02c`, `+0x1f040`, settled by the
    /// oracle prefix's `rise2.ini`, whose four lines carry the four
    /// distinct fallbacks the game wrote back.
    pub const KEYS: [&'static str; 4] = [
        "ClickDragTiming",
        "ClickDragLowSensitive",
        "ClickDragHighSensitive",
        "ClickDragRightSensitive",
    ];
    /// `prefs2_file`'s section in `rise2.ini`.
    pub const SECTION: &'static str = "RISE OF NATIONS";

    /// The thresholds `text`, a `rise2.ini`, loads: each key's value
    /// through [`convert_int`], its fallback when [`profile_string`] finds
    /// no such key.
    pub fn from_prefs(text: &str) -> ClickDrag {
        let get = |k: usize, fallback: i32| {
            profile_string(text, Self::SECTION, Self::KEYS[k]).map_or(fallback, convert_int)
        };
        let f = Self::FALLBACKS;
        ClickDrag {
            timing: get(0, f.timing),
            low: get(1, f.low),
            high: get(2, f.high),
            right: get(3, f.right),
        }
    }

    /// The thresholds the file at `path` loads; [`Self::FALLBACKS`] when it
    /// cannot be read, as a missing `rise2.ini` gives every key its
    /// fallback. Ours does not write the file back (§83.4).
    pub fn load(path: &std::path::Path) -> ClickDrag {
        std::fs::read(path).map_or(Self::FALLBACKS, |b| {
            Self::from_prefs(&String::from_utf8_lossy(&b))
        })
    }

    /// The left move to `at`, `elapsed` graphic ticks after the press at
    /// `press`, crosses its threshold.
    pub fn left_crossed(&self, press: (i32, i32), at: (i32, i32), elapsed: i64) -> bool {
        let threshold = if elapsed <= i64::from(self.timing) {
            self.high
        } else {
            self.low
        };
        distance(press, at) > threshold
    }

    /// The right move from `press` to `at` crosses [`Self::right`].
    pub fn right_crossed(&self, press: (i32, i32), at: (i32, i32)) -> bool {
        distance(press, at) > self.right
    }
}

impl Default for ClickDrag {
    fn default() -> Self {
        Self::FALLBACKS
    }
}

/// **A value's integer** (`String::convert_int@00a15fc0`, which
/// `Prefs::get@00a2ab50` answers with): `0b`/`0B` the binary digits that
/// follow (`String::binary`), `0x`/`0X` the hex digits
/// (`String::hex@00a16060`), both to the first other character and
/// wrapping at 32 bits; `0d`/`0D` skips the two and reads the rest as any
/// other string, through the host's `_wtoi` ([`wtoi`]).
pub fn convert_int(s: &str) -> i32 {
    let c: Vec<char> = s.chars().collect();
    let digits = |radix: u32| {
        c[2..]
            .iter()
            .map_while(|d| d.to_digit(radix))
            .fold(0u32, |n, d| n.wrapping_mul(radix).wrapping_add(d)) as i32
    };
    match (c.first(), c.get(1)) {
        (Some('0'), Some('b' | 'B')) => digits(2),
        (Some('0'), Some('x' | 'X')) => digits(16),
        (Some('0'), Some('d' | 'D')) => wtoi(&s[2..]),
        _ => wtoi(s),
    }
}

/// **The host's `_wtoi`** (`api-ms-win-crt-convert-l1-1-0.dll`, the import
/// `convert_int` calls at `a16002`), as the UCRT documents it: leading
/// white space, one sign, the decimal digits to the first other character,
/// 0 when there are none, `INT_MAX` or `INT_MIN` past the range. Ours, from
/// the host's documentation, not a reading of the original (§83.3); the
/// sign, the stop and `INT_MAX` run on the oracle host (§83.5, §87.1), the
/// rest F39's.
fn wtoi(s: &str) -> i32 {
    let s = s.trim_start_matches([' ', '\t', '\n', '\u{b}', '\u{c}', '\r']);
    let (negative, s) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let n = s
        .chars()
        .map_while(|d| d.to_digit(10))
        .fold(0i64, |n, d| (n * 10 + i64::from(d)).min(1 << 32));
    let n = if negative { -n } else { n };
    n.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// **A key's value in an INI file** as the host's
/// `GetPrivateProfileStringW` gives it to `String::read_profile_string`:
/// the first line of the key under the first `[section]` whose name
/// matches, both names without case, the value trimmed of white space and
/// of one pair of enclosing quotes, an inline `;` kept as text. A line of
/// the key with no `=` is the key with no value: `None`, the caller's
/// default, and a later line of the key is not read. Run on the oracle
/// host (Wine) for the forms of run2817 (§83.5) and run2820 (§87).
pub fn profile_string<'a>(text: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[') {
            inside = name
                .split_once(']')
                .is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(section));
            continue;
        }
        if !inside {
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .map_or((line, None), |(k, v)| (k, Some(v)));
        if k.trim().eq_ignore_ascii_case(key) {
            let v = v?.trim();
            let unquoted = ['"', '\'']
                .iter()
                .find_map(|q| v.strip_prefix(*q).and_then(|v| v.strip_suffix(*q)));
            return Some(unquoted.unwrap_or(v));
        }
    }
    None
}

/// An ordinary single-button map gesture. The click flag only clears on
/// motion. The release and marquee must see the same history, even after
/// a return to the origin (docs/CLIENT_FIDELITY.md). It carries the
/// profile's [`ClickDrag`] it was pressed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub origin: (i32, i32),
    start_tick: i64,
    pub dragged: bool,
    drag: ClickDrag,
    /// A left stroke pressed under a held right drag that did not cycle
    /// the formation (`dragging` 3): the right press's pixel, from which
    /// the move is measured under the right threshold (§87.3).
    anchor: Option<(i32, i32)>,
}

impl Stroke {
    /// A stroke under [`ClickDrag::FALLBACKS`].
    pub fn new(origin: (i32, i32), tick: i64) -> Self {
        Self::under(origin, tick, ClickDrag::FALLBACKS)
    }

    /// A stroke under the profile's thresholds `drag` (§83).
    pub fn under(origin: (i32, i32), tick: i64, drag: ClickDrag) -> Self {
        Self {
            origin,
            start_tick: tick,
            dragged: false,
            drag,
            anchor: None,
        }
    }

    /// **A left press** at `origin` (§83, §87.3). With `held` the right
    /// stroke of a main-view drag the press did not cycle (`dragging` 3),
    /// `Console::on_mouse_move@007cef20` tests bit 2 of `dragging` first,
    /// so the move is the right threshold's, run (`click_drag.py --both`),
    /// and is measured from the right press's pixel, since `Console::down`
    /// writes `select_x` only from `dragging` 0 (a reading).
    pub fn left_press(
        origin: (i32, i32),
        tick: i64,
        drag: ClickDrag,
        held: Option<&Stroke>,
    ) -> Self {
        Self {
            anchor: held.map(|r| r.origin),
            ..Self::under(origin, tick, drag)
        }
    }

    /// Pressed under `dragging` 3: a held right drag's moves are its own.
    pub fn anchored(&self) -> bool {
        self.anchor.is_some()
    }

    /// Where a crossed left stroke's box starts: the right press's pixel
    /// under `dragging` 3 (`on_left_up@007cde90` boxes from
    /// `drag_x`/`drag_y`, a reading), else the press's own.
    pub fn box_origin(&self) -> (i32, i32) {
        self.anchor.unwrap_or(self.origin)
    }

    pub fn move_left(&mut self, at: (i32, i32), tick: i64) {
        // Only a move samples the elapsed ticks.
        self.dragged |= match self.anchor {
            Some(right) => self.drag.right_crossed(right, at),
            None => self
                .drag
                .left_crossed(self.origin, at, tick - self.start_tick),
        };
    }

    pub fn move_right(&mut self, at: (i32, i32)) {
        self.dragged |= self.drag.right_crossed(self.origin, at);
    }
}

fn distance(a: (i32, i32), b: (i32, i32)) -> i32 {
    sim::world::vector_dist(b.0 - a.0, b.1 - a.1)
}

/// ClickDragRightSensitive at its fallback: [`ClickDrag::right_crossed`]
/// under [`ClickDrag::FALLBACKS`]; the script's tests' slop.
#[cfg(test)]
pub fn right_dragged(press: (i32, i32), at: (i32, i32)) -> bool {
    ClickDrag::FALLBACKS.right_crossed(press, at)
}

/// **The command kinds this layer mints** (item 4249,
/// `docs/CLIENT_INPUT.md` §11), by `Command::name`: what [`Input::event`]
/// can put in an order. `the_layer_mints_what_it_says` reads this file's
/// own source and holds the list to the `Command::` values it builds.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the census and the source scan read it; the window does not"
    )
)]
pub const MINTS: &[&str] = &[
    "group",
    "move_to",
    "attack",
    "follow",
    "guard",
    "swarm_around",
    "gather",
    "build",
    "queue_up",
    "gather_point",
    "chat",
    "pause",
    "sell",
    "buy",
    "city_gather",
    "spell",
    "unqueue",
    "rename_city",
    "hotkey",
    "garrison",
    "buildmask",
    "come_out",
    "stance",
    "form",
    "cheat_ai_toggle",
    "disband",
    "unitmask",
    "leader_options",
    "halt",
    "alarm",
    "set_transport",
    "speed_up",
    "speed_down",
    // A plane's and a trader's right drag (item 5373, §74).
    "patrol",
    "trade",
    // B's pick (item 5417, §80.8).
    "attack_ground",
    // A's pick on a group with no plane (item 5421, §80.9).
    "launch_patrol",
    // A's pick on an object with a plane (item 5437, §88.4).
    "flight",
    // Y on the air (item 5442, §90.6).
    "recall",
];

/// **The auto-explore button's mask and set** (item 4288,
/// `docs/CLIENT_INPUT.md` §31): `Options::exec@007188c0` case `0x21` calls
/// `Options::do_auto_explore@0071cbf0` with the option's object, which
/// `UnitOut::make_options@00615fc0` adds as −1, and that calls
/// `GroupOut::issue_unitmask@00708880(0x100, −1)`: command `0x20`, 9 bytes.
/// `Group::action_unitmask@006fcb90` never reads the set; it toggles the
/// member's `unit_masks & 0x100`.
pub const AUTO_EXPLORE_MASK: i32 = 0x100;
pub const AUTO_EXPLORE_SET: i32 = -1;

/// **The disband button's `all`**: `Options::exec@007188c0` case `0xf`,
/// `Options::do_disband@0071df20(0)`, so `Group::action_disband@0070e260`
/// stops after the first member it disbands (item 4287,
/// `docs/CLIENT_INPUT.md` §29). Case `0x10` (`OPTION_DISBAND_ALL`) passes 1;
/// it is not minted.
pub const DISBAND_ONE: i32 = 0;

/// **The stance button's option**: `Options::do_stance@00721480`'s −1, the
/// cycle, which `Group::action_stance@0070d440` steps one option forward
/// from the group's modal one (item 4282, `docs/CLIENT_INPUT.md` §27).
pub const STANCE_CYCLE: i32 = -1;

/// **`OPTION_INFINITE`'s mask**, the infinite queue's bit of
/// `WallData::build_masks`, which `Options::exec@007188c0`'s case `0x40`
/// passes to `GroupOut::issue_buildmask@00708820` (item 4276,
/// `docs/CLIENT_INPUT.md` §24).
pub const INFINITE_MASK: i32 = 0x40;

/// **The Delete key** as the layer's [`Event::Key`]: ASCII's DEL, which no
/// typed character is. The window sends it for its named Delete key, the
/// virtual key `0x2e` `KeyMap::default_keys` binds to `OPTION_DISBAND`.
pub const DELETE: char = '\u{7f}';

/// **The keymap's defaults the HUD's seven boxes give** (item 4868,
/// `docs/RENDERER.md` §6.28): `(key, shift, kind)`, read off the
/// executable. `KeyMap::close@007d5de0` sets each entry from the static
/// `default_keys`, `default_modes` and `default_types` (`.rdata` `0002:169200`,
/// `:171104`, `:167328`, 461 entries each), and `KeyMap::load@007d39a0` lays
/// the profile's bindings over them only where `load_entry@007d43d0` finds
/// one; the shipped `playerprofile.xml` binds none. The key's bit `0x10000`
/// is shift (`KeyMap::get_key_string@007d5430` maps it to `VK_SHIFT`).
/// `kind` is `default_types`: −1 any selection, −3 units, −4 buildings, and
/// a type the selection must hold (`0x19e`, the city).
///
/// | entry | option | key | kind |
/// |---|---|---|---|
/// | 147 `KEYMAP_OPTION_DISBAND` | `0xf` (−1) | Delete | −1 |
/// | 176 `KEYMAP_OPTION_STANCE` | `0x11` (−1) | shift T | −3 |
/// | 193 `KEYMAP_OPTION_INFINITE` | `0x40` (−1) | Q | −4 |
/// | 277..280 `KEYMAP_OPTION_VILLAGE_GATHER_FARM`, `_WOOD`, `_MINE`, `_ALL` | `0x35`..`0x38` | F, W, M, A | `0x19e` |
///
/// `KeyMap::lookup@007d4780` takes the first entry in the enum's order whose
/// key matches and whose kind the selection passes. Before these, Q is
/// `KEYMAP_OPTION_LIBRARY_AGE` (183) and W `_LIBRARY_MILITARY` (184) for a
/// selection holding a Library; F, M and A's earlier entries are units'
/// (−3, −5, −6). So Q and W yield to a Library.
pub const KEYMAP_DEFAULTS: [(char, bool, i32); 7] = [
    (DELETE, false, -1),
    ('t', true, -3),
    ('q', false, -4),
    ('f', false, 0x19e),
    ('w', false, 0x19e),
    ('m', false, 0x19e),
    ('a', false, 0x19e),
];

/// **A player's hot-key slots**: `Console::on_key_down@007cc210` numbers a
/// group `who × 0x12` plus the key's, `0`..`9` and F1..F8 (item 4270,
/// `docs/CLIENT_INPUT.md` §22).
pub const HOTKEY_SLOTS: u8 = 0x12;
/// **The camera fields of a hot key that carries a selection**:
/// `CommandManager::issue_hotkey@00941fd0` writes `x` and `y` as −1.0
/// and `zoom` 0 when its camera flag is clear; the bits of −1.0f, a
/// constant the layer never computes.
pub const HOTKEY_NO_CAMERA: u32 = 0xbf80_0000;

/// **The entry line's text limit**, in UTF-16 units: `ChatBox::exec
/// @0093cf80` sets the edit box's `text_limit` to `0x80`.
pub const CHAT_LIMIT: usize = 0x80;
/// **The rename box's text limit**, in UTF-16 units: `Options::exec
/// @007188c0`'s `0x117` arm opens the city's name in `BasePop::edit` with
/// `0x15` (item 4268, `docs/CLIENT_INPUT.md` §21).
pub const RENAME_LIMIT: usize = 0x15;
/// **The units a rename carries**: `CommandManager::issue_rename_city
/// @009411d0` copies a name of more than `0x13` units as `0x14`.
pub const RENAME_SENT: usize = 0x14;
/// **The cheat prefix** `ChatBox::on_modal_end@0093d560` tests a line
/// against (`get_cheat_string@00497c00`, a localised string; the install's
/// `CHEAT `, compared without case by `String::ignore`'s `_wcsnicmp` over
/// its length). Every chat the recordings on disk carry begins with it
/// (`docs/CLIENT_INPUT.md` §12).
pub const CHEAT_PREFIX: &str = "CHEAT ";

/// One input event, at a screen pixel where it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Press {
        x: i32,
        y: i32,
    },
    /// A classified box, or a moved armed pick (which needs both points
    /// even below the box threshold). No distance test at release.
    Drag {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    },
    RightPress {
        x: i32,
        y: i32,
    },
    /// **A right drag** (item 4295, `docs/CLIENT_INPUT.md` §34): a right
    /// press at `(x0, y0)`, a drag past the window's slop, and the release
    /// at `(x1, y1)`. `Console::on_right_up@007cd3c0`'s drag arm: a
    /// `move_to` to the press's ground point, `set_angle` 1, and the angle
    /// `find_angle` takes from the press's ground point to the release's.
    RightDrag {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    },
    /// **A left press while the main view's right drag is held** (item
    /// 5418, `docs/CLIENT_INPUT.md` §82): `Console::down@007cd8f0` with
    /// `param_3` 0 and `dragging` 2. `dragged` is whether the right
    /// stroke has passed the slop (`clicking` cleared), `cursor` the
    /// number the pointer shows (`cursors.cursor`). It mints nothing:
    /// [`Input::cycles_form`] either cycles the formation the release
    /// mints or leaves `dragging` 3, which the release refuses.
    FormPress {
        dragged: bool,
        cursor: i32,
    },
    /// A right press on the minimap at the world point it names
    /// (`WorldMap::on_right_up@008c7050`, item 4194): a `move_to` with the
    /// minimap's `form`/`width` −1/−1, the fields the scripts before
    /// [`rondata::script::clicked_main_view`] carry. The window sends it
    /// from a press on the minimap at [`crate::minimap::to_world`]'s point
    /// (item 4581); the event carries the point rather than a pixel.
    /// `(x0, y0)` is the press's point and `(x, y)` the release's, the
    /// minimap's `down_x/down_y` and `down_x2/down_y2` (`+0x1328`,
    /// `+0x1330`): the trader arm searches at both (item 5410, §77.10),
    /// and every other arm reads the release's.
    MapRightPress {
        x0: i32,
        y0: i32,
        x: i32,
        y: i32,
    },
    Key(char),
    /// Return: opens the entry line, or sends what it holds
    /// (`OPTION_CHAT`, `Options::exec@007188c0`'s `ChatBox::exec(0)`; item
    /// 4250, `docs/CLIENT_INPUT.md` §12).
    Enter,
    /// Takes the entry line's last character.
    Backspace,
    /// Closes the entry line and sends nothing (`on_modal_end` with a
    /// nonzero `result`).
    Escape,
    /// The pause key (`OPTION_PAUSE`, `Options::exec@007188c0`'s
    /// `TurnControl::issue_toggle_pause@00956b40`; item 4252,
    /// `docs/CLIENT_INPUT.md` §13).
    Pause,
    /// The speed keys (item 5299, `docs/CLIENT_INPUT.md` §40.2):
    /// `KEYMAP_OPTION_FASTER` on `=` and `_FASTER2` on the keypad's `+`
    /// (93, 94, option 92), `Options::exec@007188c0`'s
    /// `TurnControl::issue_speed_up@00956bf0`: outside a playback a
    /// `speed_up` command in a package of its own.
    SpeedUp,
    /// `KEYMAP_OPTION_SLOWER` on `-` and `_SLOWER2` on the keypad's `-`
    /// (91, 92, option 91): `TurnControl::issue_speed_down@00956b90`'s
    /// `speed_down` command.
    SpeedDown,
    /// A press on the market's sell button for a good (`OPTION_SELL`,
    /// `Options::exec@007188c0`'s `LeaderOut::issue_sell@006d3eb0`; item
    /// 4259, `docs/CLIENT_INPUT.md` §16). The HUD's alone: no key sends it.
    Sell(usize),
    /// A press on the market's buy button for a good (`OPTION_BUY`,
    /// `LeaderOut::issue_buy@006d3ef0`).
    Buy(usize),
    /// A press on one of the city's four gather buttons, by the type it
    /// gathers to (`OPTION_CITY_FARM_GATHER` and its three,
    /// `Options::exec@007188c0`'s `do_city_gather(0x1a1, 0x1a2, 0x1a3 or
    /// −1)`; item 4261, `docs/CLIENT_INPUT.md` §17). The HUD's alone.
    CityGather(i32),
    /// A press on one of a unit's craft buttons, by the craft's row
    /// (`OPTION_SPELL`, `Options::exec@007188c0`'s
    /// `Options::do_spell@0071d7a0`; item 4264, `docs/CLIENT_INPUT.md`
    /// §18). An untargeted craft issues at once; a targeted one waits for
    /// the next left press, the pick. The HUD's alone.
    Spell(i32),
    /// **`OPTION_ADVANCE` and `OPTION_ABOUT`** (item 5411,
    /// `docs/CLIENT_INPUT.md` §80.6): F and ctrl Up (entries 156, 157),
    /// and ctrl Down (169, `back`), `Options::exec@007188c0`'s `case 0x18`
    /// and `0x17`: an attack-move [`ADVANCE`] ahead of the selection's
    /// leader, or [`ABOUT`] behind it, along its facing.
    Advance {
        back: bool,
    },
    /// A press on one of a building's queue buttons, by the slot it
    /// stands for (`OPTION_QUEUE`, `IFaceSelected::on_button_clicked
    /// @00826e00`'s `Options::exec(OPTION_QUEUE, slot)`, whose 0xa6 arm
    /// calls `BuildOut::issue_unqueue@00629e70` per finished building of
    /// the selection; item 4265, `docs/CLIENT_INPUT.md` §19). The HUD's
    /// alone.
    Unqueue(i32),
    /// A press on the city's name (`Options::exec@007188c0`'s option
    /// `0x117`, which opens the city's name in a popup, `popup_id` 6; item
    /// 4268, `docs/CLIENT_INPUT.md` §21): the entry line opens as the
    /// popup's edit box, and Return sends what it holds as
    /// `Popup::on_modal_end@007c13f0`'s case 6 does. The HUD's alone.
    Rename,
    /// Ctrl and a hot key, by the key's number: `0`..`9`, and F1..F8 as
    /// 10..17 (`Console::on_key_down@007cc210`; item 4270,
    /// `docs/CLIENT_INPUT.md` §22). With a selection it is
    /// `GroupOut::issue_hotkey@00708800`: the selection's `group` and
    /// `hotkey(who × 18 + key, 0, 0, −1.0, −1.0, 0)`. Ours: with none, the
    /// original's screen group (the camera's floats) is not sent.
    Hotkey(u8),
    /// A press on a unit's garrison button (`OPTION_GARRISON`,
    /// `Options::exec@007188c0`'s `Options::do_garrison@0071d6b0`; item
    /// 4273, `docs/CLIENT_INPUT.md` §23): with a selection of units it
    /// sets `selecting_spot`, and the next left press, the pick, names the
    /// building. The HUD's alone.
    Garrison,
    /// A press on a building's infinite-queue button (`OPTION_INFINITE`,
    /// `IFaceSelected::on_button_clicked@00826e00`; item 4276,
    /// `docs/CLIENT_INPUT.md` §24): `Options::exec@007188c0`'s case `0x40`
    /// with a selection of buildings is `GroupOut::issue_buildmask
    /// @00708820(0x40)`, the selection's `group` and `buildmask(0x40, 1)`.
    /// The HUD's alone.
    Infinite,
    /// A press on the `k`th garrisoned unit's icon of the selected
    /// buildings ([`garrisoned`]; item 4280, `docs/CLIENT_INPUT.md` §26):
    /// `Options::exec@007188c0` case `0xaa`, whose unit inside a building
    /// is `UnitOut::issue_come_out@00607be0`, command `0x31` with no
    /// group. The HUD's alone.
    ComeOut(usize),
    /// A press on the selection's stance button (item 4282,
    /// `docs/CLIENT_INPUT.md` §27): `Options::exec@007188c0` case `0x11`,
    /// `Options::do_stance@00721480(-1)`, which writes the selection's
    /// `group` and `stance(-1)` (`GroupOut::issue_stance@0070b100`
    /// inlined). The HUD's alone.
    Stance,
    /// A stance key (item 5354, `docs/CLIENT_INPUT.md` §65): the same case
    /// `0x11` with the key's param as the object, `do_stance(option)`,
    /// which issues a non-negative option only to a selection whose
    /// `GroupData::get_stance_type@0070d370` is `STANCE_COMBAT`.
    StanceTo(i32),
    /// A form key (item 5354, `docs/CLIENT_INPUT.md` §65):
    /// `Options::exec@007188c0` case `0x13`, `Options::do_formation
    /// @007215b0(form)`. A unit selection (the group's `buildings` byte,
    /// `+0x49`, clear: `cmpb $0x0, 0x49(%ecx)` at `00721623`) that
    /// `can_activate` writes its `group` and `form(form, 0, queue)`
    /// (`GroupOut::issue_form@0070b090`, command 3), the queue read off the
    /// keys held at the press: shift `QUEUE_LAST`, else alt `QUEUE_FIRST`,
    /// else `QUEUE_NEW`.
    Form(i32),
    /// A press on the selection's disband button (item 4287,
    /// `docs/CLIENT_INPUT.md` §29): `Options::exec@007188c0` case `0xf`,
    /// `Options::do_disband@0071df20(0)`, which writes the selection's
    /// `group` and `disband(0)` (`CommandManager::issue_disband@00941ad0`).
    /// The HUD's alone.
    Disband,
    /// A press on the selection's auto-explore button (item 4288,
    /// `docs/CLIENT_INPUT.md` §31): `Options::exec@007188c0` case `0x21`,
    /// `Options::do_auto_explore@0071cbf0(−1)`, which writes the
    /// selection's `group` and `unitmask(0x100, −1)`
    /// (`GroupOut::issue_unitmask@00708880`). The HUD's alone.
    AutoExplore,
    /// A press on a citizen's halt button (item 4346, §32.9):
    /// `Options::exec@007188c0` case `0x19`, `Options::do_halt@0071c580`,
    /// which for a unit selection that `can_activate` writes its `group`
    /// and `halt` (`GroupOut::issue_halt@0070ad70`). The HUD's alone.
    Halt,
    /// A press on a citizen's alarm button, `OPTION_ALARM_PEASANT` (item
    /// 4346, §32.9): `Options::exec@007188c0` case `0x1b`,
    /// `Options::do_alarm@0071c3f0`, which for a selection that
    /// `can_activate`, in a game whose semaphore's `0x10` bit is clear,
    /// writes its `group` and `alarm` (`0x1b`). The HUD's alone.
    Alarm,
    /// A press on the transport button, `OPTION_TRANSPORT` (item 4357,
    /// `docs/CLIENT_INPUT.md` §32.12): `Options::do_transport@0071c500`,
    /// which for a unit selection (`buildings` clear) that `can_activate`
    /// writes its `group` and `set_transport(can_transport == 0)`
    /// ([`group_can_transport`]); `issue_set_transport`'s own test is the
    /// semaphore's `0x10` bit. The HUD's alone, and only with the walk.
    Transport,
    /// A press on a standard-panel pick button, by its option (item 4349,
    /// `docs/CLIENT_INPUT.md` §32.10): `OPTION_MOVE_TO` and
    /// `OPTION_ATTACK_TO` (`Options::do_move_to@0071d260`) and
    /// `OPTION_REPAIR` (`Options::do_repair@0071ccb0`) set
    /// `selecting_spot`, and the next left press is
    /// `Options::picked_spot@00721c40`'s arm of the option
    /// ([`Input::picking`]). The HUD's alone. Item 4845: the bar's gather
    /// cell, `OPTION_GATHER` (`do_gather@0071cf20`), for a building
    /// selection that takes a gather point ([`Input::picked_gather`]).
    Pick(i32),
    /// A press on one of a building's train or research buttons, by the
    /// `TypeIndex` it queues (item 4290, `docs/CLIENT_INPUT.md` §32): the
    /// panel's `OPTION_TRAIN` and `OPTION_RESEARCH`, which
    /// `BuildOut::make_options@00629ed0` adds for every type
    /// `BuildTypeData::queue_here` admits; the `queue_up` a [`TRAIN_KEYS`]
    /// key writes. The HUD's alone ([`Input::panel`]).
    Train(i32),
    /// A press on one of the citizen's build buttons, by the `TypeIndex` it
    /// chooses (item 4290): `UnitOut::make_options@00615fc0`'s
    /// `BUILD_OPTIONS` page; the next press places it, as a
    /// [`BUILD_KEYS`] key's choice does. The HUD's alone.
    Place(i32),
    /// A press on one of the citizen's page buttons (item 4339, §32.7), by
    /// its option: [`OPTION_BUILD`], [`OPTION_BUILD_MILITARY`] or
    /// [`OPTION_BUILD_WONDER`] opens that page; on a page, [`OPTION_NEXT`],
    /// [`OPTION_BACK`] and [`OPTION_CANCEL`] turn it or close it, as
    /// `Options::exec@007188c0`'s cases 0 to 2, 0x41, 0x42 and 0x43 set the
    /// mode. The HUD's alone.
    Page(i32),
    /// The console's key (item 4283, `docs/CLIENT_INPUT.md` §28): opens
    /// the entry line as `ConsoleWin`'s, whose Return runs the line's
    /// word through `ConsoleWin::parse_cmd@007d6470` and `run_cmd
    /// @007d6a70`'s console half. Ours: the `~` key.
    Console,
}

impl Event {
    /// A right press and release on the minimap at one world point
    /// ([`Event::MapRightPress`] with both ends at `(x, y)`). The tests'
    /// alone: the window carries the press's point and the release's (item
    /// 5413).
    #[cfg(test)]
    pub const fn map_right_click(x: i32, y: i32) -> Event {
        Event::MapRightPress { x0: x, y0: y, x, y }
    }
}

/// `spell(type, ox, whom, x, y)`, as `CommandManager::issue_spell@00941b80`
/// writes it (item 4264).
pub(crate) fn spell(t: i32, ox: i32, whom: i32, at: Pos) -> Command {
    Command::Spell {
        ox,
        whom,
        spell: t,
        x: at.x,
        y: at.y,
    }
}

/// **The city's gather buttons' types** (item 4261): Farm, Woodcutter,
/// Mine and all three, in `make_options`' order, as `Options::exec` passes
/// each to `do_city_gather`.
pub const CITY_GATHER_TYPES: [i32; 4] = [0x1a1, 0x1a2, 0x1a3, -1];

/// **Whether the selection's panel is a city's** (item 4261,
/// `docs/CLIENT_INPUT.md` §17): one building of `player`'s own, a city's
/// centre (`+8 & 0x20`), whose panel `BuildOut::make_options@00629ed0`
/// gives the four gather buttons. The profile's preference the original
/// also asks (`prefs & 2`) is taken as set.
pub fn city_panel(scene: &Scene, player: u8, selection: &[ObjId]) -> bool {
    let [id] = selection else {
        return false;
    };
    scene
        .buildings
        .iter()
        .any(|b| b.id == *id && b.owner == player && b.city)
}

/// **The queue the selection's panel shows** (item 4265,
/// `docs/CLIENT_INPUT.md` §19): one building of `player`'s own, finished,
/// and the live entries of its production queue (`BuildData::queued`), one
/// queue button each; 0 for anything else. Ours: the panel's other rows
/// and a selection of several buildings are not drawn.
pub fn queue_panel(scene: &Scene, player: u8, selection: &[ObjId]) -> usize {
    let [id] = selection else {
        return 0;
    };
    scene
        .buildings
        .iter()
        .find(|b| b.id == *id && b.owner == player && b.active)
        .map_or(0, |b| b.queued)
}

/// **The city the selection can rename** (item 4268,
/// `docs/CLIENT_INPUT.md` §21): `Options::exec@007188c0`'s `0x117` arm
/// takes the group's first object (`GroupData::get_o`) and opens the
/// popup only for a building (`ObjectData +0x8 & 0x20`), finished (the
/// type's `is_active`), in a city (`BuildData +0x72 >= 0`). The layer asks
/// too that it be `player`'s own (`Group::can_activate` is not read), and
/// does not read the arm's `ObjectData::is` test. Its `o`, or none.
pub fn renames(scene: &Scene, player: u8, selection: &[ObjId]) -> Option<i16> {
    let id = selection.first()?;
    scene
        .buildings
        .iter()
        .find(|b| b.id == *id && b.owner == player && b.active && b.in_city)
        .map(|b| b.id.o)
}

/// **What a garrison pick issues** (item 4273, `docs/CLIENT_INPUT.md`
/// §23), on the building `b` it found: `Options::picked_spot@00721c40`'s
/// `OPTION_GARRISON` arm asks for a garrison limit
/// (`BuildTypeData::get_garrison_limit`, nonzero), then
/// `GroupData::test_garrison@0070b320`: a selection of units, not empty;
/// the first member on the map that `UnitData::can_garrison@006099a0`
/// admits (the building finished, `+0x4c`, and its type admitting the
/// member's, [`sim::observe::UnitScene::enters`]) decides, by whether
/// its slots fit (`num_inside + slots <= limit`). Then
/// `GroupOut::issue_garrison@0070a9b0(ox, whom, QUEUE_NEW)`. Ours: the
/// arm's second form, for a selection holding type `0x136`, is not read;
/// a building of an ally is not named, since the scene names no alliance.
pub fn garrisons(
    scene: &Scene,
    player: u8,
    selection: &[ObjId],
    b: &sim::observe::BuildingScene,
) -> Option<Command> {
    if b.garrison_limit == 0 || selection.is_empty() {
        return None;
    }
    let first = selection.iter().find_map(|id| {
        let u = scene
            .units
            .iter()
            .find(|u| u.id == *id && u.owner == player)?;
        (b.active && b.owner == u.owner && u.enters.contains(&b.id.o)).then_some(u)
    })?;
    (b.inside + first.garrison_cost <= b.garrison_limit).then_some(Command::Garrison {
        ox: i32::from(b.id.o),
        whom: i32::from(b.id.who),
        queued: QUEUE_NEW,
    })
}

/// **The `rename_city` a closed popup sends** (item 4268): `on_modal_end`'s
/// case 6 trims the spaces at both ends and sends nothing for a line left
/// empty; `CommandManager::issue_rename_city@009411d0` writes the console's
/// `who`, the object and the name cut to [`RENAME_SENT`] units, in a
/// package of its own. A command built here pads with zeros past the
/// terminator where the original's carries its stack (`after_nul`).
pub fn rename(who: u8, o: i16, line: &str) -> Option<Command> {
    let text = line.trim_matches(' ');
    if text.is_empty() {
        return None;
    }
    let mut name = String::new();
    for c in text.chars() {
        if name.encode_utf16().count() + c.len_utf16() > RENAME_SENT {
            break;
        }
        name.push(c);
    }
    Some(Command::RenameCity {
        who: i32::from(who),
        o: i32::from(o),
        name,
        after_nul: Vec::new(),
    })
}

/// **What a queue button issues** (item 4265): `Options::exec@007188c0`'s
/// `OPTION_QUEUE` arm walks the selection and, for each finished building
/// (`ObjectData::is_active_build`), calls `BuildOut::issue_unqueue
/// @00629e70(slot)`: `unqueue(who, o, slot, uid)`, with no `group`. The
/// layer asks that every member be a building of `player`'s in the scene
/// (`Group::can_activate` is not read); an unfinished one issues nothing,
/// and a selection with no finished building nothing at all.
pub fn unqueues(scene: &Scene, player: u8, selection: &[ObjId], slot: i32) -> Option<Vec<Command>> {
    let of = |id: &ObjId| scene.buildings.iter().find(|b| b.id == *id);
    if selection.is_empty()
        || !selection
            .iter()
            .all(|id| of(id).is_some_and(|b| b.owner == player))
    {
        return None;
    }
    let cmds: Vec<Command> = selection
        .iter()
        .filter_map(of)
        .filter(|b| b.active)
        .map(|b| Command::Unqueue {
            who: i32::from(b.owner),
            o: i32::from(b.id.o),
            unit: slot,
            uid: b.uid as i16,
        })
        .collect();
    (!cmds.is_empty()).then_some(cmds)
}

/// **The garrisoned units a building selection's panel shows** (item
/// 4280, `docs/CLIENT_INPUT.md` §26): of each selected building of the
/// slot's own, in selection order, the units its chain holds
/// ([`sim::observe::Scene::garrisons`]), each a unit of the slot's own.
/// Which of them the original's panel lays out, and in what order, is
/// read only as far as `Options::exec`'s arm: ours.
pub fn garrisoned(
    scene: &Scene,
    player: u8,
    selection: &[ObjId],
) -> Vec<sim::observe::GarrisonScene> {
    selection
        .iter()
        .filter(|id| {
            scene
                .buildings
                .iter()
                .any(|b| b.id == **id && b.owner == player)
        })
        .flat_map(|id| {
            scene
                .garrisons
                .iter()
                .filter(move |g| g.building == id.o && g.owner == player)
                .copied()
        })
        .collect()
}

/// **The icon's order** (item 4280): `Options::exec@007188c0` case
/// `0xaa` names the unit; `ObjectData::get_inside` finds its container,
/// and a container that is not a unit (vslot `0x18` answering 0, a
/// building) gives `UnitOut::issue_come_out@00607be0`: `come_out(who, o,
/// uid)`, the unit's own `+9`, `+0xa` and `+0x30`, with no group. A
/// container that is a unit is `do_eject_all`, which is not minted.
pub fn come_out(g: &sim::observe::GarrisonScene) -> Command {
    Command::ComeOut {
        who: i32::from(g.owner),
        o: i32::from(g.o),
        uid: g.uid as i16,
    }
}

/// **Whether a city's gather button issues** (item 4261): the gate of
/// `Options::do_city_gather@0071cdb0`, a selection of buildings
/// (`GroupData::buildings`) of which one takes a gather point
/// (`COUNT_GATHER_POINT`, its training arm as [`View::takes_gather_point`]
/// reads it) and one is a `VILLAGE` (`COUNT_TYPE` 0x19e).
/// **The selection holds a building of `ty`** (a `TypeIndex`), as
/// `KeyMap::lookup@007d4780`'s typed arm asks it (`GroupData::count` of
/// `COUNT_TYPE`): the city (`0x19e`) is any `village` building, whatever
/// its size; any other type its own index.
pub fn holds_type(scene: &Scene, selection: &[ObjId], ty: i32) -> bool {
    selection.iter().any(|id| {
        scene
            .buildings
            .iter()
            .any(|b| b.id == *id && is_of_type(b, ty))
    })
}

/// **A building is of `ty`** (a `TypeIndex`), as [`holds_type`] asks it of
/// each member: the city (`0x19e`) is any `village` building, whatever its
/// size; any other type its own index.
pub fn is_of_type(b: &sim::observe::BuildingScene, ty: i32) -> bool {
    if ty == 0x19e {
        b.village
    } else {
        b.ty.map(|t| t as i32 + rondata::load::BASE_BUILDTYPES) == Some(ty)
    }
}

pub fn city_gathers(scene: &Scene, selection: &[ObjId]) -> bool {
    let of = |id: &ObjId| scene.buildings.iter().find(|b| b.id == *id);
    !selection.is_empty()
        && selection.iter().all(|id| of(id).is_some())
        && selection.iter().any(|id| of(id).is_some_and(|b| b.trains))
        && selection.iter().any(|id| of(id).is_some_and(|b| b.village))
}

/// **The market the selection is** (item 4259, `docs/CLIENT_INPUT.md`
/// §16): one building of `player`'s own, a finished market, whose panel
/// `BuildOut::make_options@00629ed0` fills; the leader's offer per good,
/// `(buy, sell)` where it has a button ([`sim::observe::LeaderScene::market`]).
pub fn market(scene: &Scene, player: u8, selection: &[ObjId]) -> Option<[Option<(i32, i32)>; 6]> {
    let [id] = selection else {
        return None;
    };
    let b = scene.buildings.iter().find(|b| b.id == *id)?;
    if b.owner != player || !b.market || !b.active {
        return None;
    }
    Some(scene.leaders.iter().find(|l| l.who == player)?.market)
}

/// Whether the market's button for `good` is live, as `make_options` adds
/// it: a sale with a hundred of the good in the bucket, a purchase with
/// the wealth for its price. A button the original adds disabled mints
/// nothing here.
pub fn trades(scene: &Scene, player: u8, selection: &[ObjId], good: usize, buy: bool) -> bool {
    let Some((price, _)) = market(scene, player, selection).and_then(|m| *m.get(good)?) else {
        return false;
    };
    let Some(l) = scene.leaders.iter().find(|l| l.who == player) else {
        return false;
    };
    if buy {
        l.bucket[sim::economy::Resource::Wealth as usize] >= price
    } else {
        l.bucket[good] >= 100
    }
}

/// What the layer sees: the camera's matrix and screen as the draw takes
/// them, the frame's scene and the ground's tile heights.
pub struct View<'a> {
    pub matrix: render::camera::Mat4,
    pub screen: render::Screen,
    /// The size `world_to_screen` is called with: `None` takes `graphsys`'s.
    pub size: Option<(i32, i32)>,
    pub scene: &'a Scene,
    pub terrain: &'a TerrainScene,
    /// The walk itself, when the window has one: what a building's panel
    /// asks of the leader ([`Roster::offered`], item 4334). `None` in a
    /// scene built by hand, whose panel is the static roster.
    pub sim: Option<&'a sim::Sim>,
    /// The bar's cells where the window draws them (item 4845,
    /// [`crate::frame::laid_cells`]): a press inside one is the option it
    /// lays ([`crate::hud::Cell::event`]). Empty where no frame is drawn,
    /// and the plain HUD's boxes stand alone.
    pub cells: &'a [crate::hud::Cell],
    /// Whether the bar's art is laid (item 4910, [`crate::frame::bar_laid`]):
    /// then `cells` is the original's whole panel, even when it lays
    /// nothing, and the keyed boxes and RENAME stand down.
    pub bar: bool,
}

impl View<'_> {
    /// A world point at height `z`, as a pixel.
    /// **The line of sight through a pixel** (item 5345, §60), what
    /// `Console::find_cam_vec@007c63a0` builds for `left_click`: a world
    /// point the projection puts on `(px, py)` and the unit direction of
    /// the line of such points, from the matrix's inverse at two heights
    /// (as [`ground_at`]'s, which solves one). `None` where the matrix is
    /// singular there.
    pub fn sight(&self, px: i32, py: i32) -> Option<Sight> {
        let m = self.matrix.0.map(f64::from);
        let (w, h) = self.size.unwrap_or((
            self.screen.scaled_xs,
            (self.screen.scaled_ys as f32 * self.screen.natural_ratio) as i32,
        ));
        let sx = 2.0 * f64::from(px) / f64::from(w) - 1.0;
        let sy = 1.0 - 2.0 * f64::from(py - i32::from(self.screen.console_y)) / f64::from(h);
        let at = |z: f64| {
            let (a, b) = (m[0] - sx * m[3], m[4] - sx * m[7]);
            let (c, d) = (m[1] - sy * m[3], m[5] - sy * m[7]);
            let e = sx * (m[11] * z + m[15]) - (m[8] * z + m[12]);
            let f = sy * (m[11] * z + m[15]) - (m[9] * z + m[13]);
            let det = a * d - b * c;
            (det != 0.0).then(|| [(e * d - b * f) / det, (a * f - e * c) / det, z])
        };
        let (p, q) = (at(0.0)?, at(SIGHT_RISE)?);
        let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        Some(Sight {
            at: p,
            dir: d.map(|v| v / n),
        })
    }

    /// **A world point as an unrounded pixel** (item 5349, §62.1): what
    /// `BoundingBox::distance@005440e0` projects a box's corner to,
    /// `world_to_screen`'s arithmetic without its rounding, in the frame
    /// [`View::pixel`] answers in. `None` where the point's `w` is 0.
    pub fn project(&self, p: [f64; 3]) -> Option<(f64, f64)> {
        let m = self.matrix.0.map(f64::from);
        let (w, h) = self.size.unwrap_or((
            self.screen.scaled_xs,
            (self.screen.scaled_ys as f32 * self.screen.natural_ratio) as i32,
        ));
        let r = m[7] * p[1] + m[3] * p[0] + m[11] * p[2] + m[15];
        if r == 0.0 {
            return None;
        }
        let sx = (m[4] * p[1] + m[0] * p[0] + m[8] * p[2] + m[12]) / r;
        let sy = (m[5] * p[1] + m[1] * p[0] + m[9] * p[2] + m[13]) / r;
        Some((
            (sx + 1.0) * f64::from(w) * 0.5,
            (1.0 - sy) * f64::from(h) * 0.5 + f64::from(self.screen.console_y),
        ))
    }

    pub fn pixel(&self, x: i32, y: i32, z: i32) -> (i32, i32) {
        let p = render::camera::world_to_screen(&self.matrix, &self.screen, x, y, z, self.size);
        (p.x, p.y)
    }

    /// The map's extent in world units, `(width, height)`: the bound the
    /// minimap's right press holds its point to (`worldc +0x18`, `+0x1c`
    /// cells of `0xc0`, `WorldMap::on_right_up@008c7050`).
    pub fn map_extent(&self) -> (i32, i32) {
        let t = self.terrain;
        (
            t.width * TILES_PER_CELL * TILE,
            t.height * TILES_PER_CELL * TILE,
        )
    }

    /// The height an object stands at on the ground at `(x, y)`: its
    /// tile's height, never below zero (`sim::World::object_z`, whose
    /// ocean arm is not carried by the scene: `docs/CLIENT_INPUT.md` §4).
    pub fn ground_z(&self, x: i32, y: i32) -> i32 {
        let t = self.terrain;
        let (w, h) = (t.width * TILES_PER_CELL, t.height * TILES_PER_CELL);
        let (tx, ty) = (x.div_euclid(TILE), y.div_euclid(TILE));
        if tx < 0 || ty < 0 || tx >= w || ty >= h {
            return 0;
        }
        t.tile_z
            .get((ty * w + tx) as usize)
            .copied()
            .unwrap_or(0)
            .max(0)
    }

    /// Every drawn object of `who`, with its anchor pixel.
    fn anchors(&self, who: u8) -> impl Iterator<Item = (ObjId, bool, (i32, i32))> + '_ {
        let units = self.scene.units.iter().map(|u| (u.id, false, u.pos, u.z));
        let builds = self
            .scene
            .buildings
            .iter()
            .map(|b| (b.id, true, b.pos, b.z));
        units
            .chain(builds)
            .filter(move |(id, ..)| id.who == who)
            .map(|(id, b, p, z)| (id, b, self.pixel(p.x, p.y, z)))
    }
}

/// The second height [`View::sight`] solves the pixel at, in world units.
const SIGHT_RISE: f64 = 1000.0;

/// **A pixel's line of sight** ([`View::sight`]): a world point on it and
/// its unit direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub at: [f64; 3],
    pub dir: [f64; 3],
}

/// The XML's scale into world units: `GraphicPieces::init_bounding_volumes
/// @00904380` multiplies each attribute by 3 (`lea (%eax,%eax,2)`, listing
/// `90463f`–`904696`), and the packet's `internal_scale` stays the 1.0
/// `BoundingVolumePacket::BoundingVolumePacket@004ad650` writes.
const VOLUME_SCALE: i32 = 3;

/// The trailing pair `left_click` hands `UnitOut::distance_to_bounding_volume`
/// (`0.5, 0.5`): a sphere's score is halved inside half its radius.
pub const UNIT_HALVING: (f64, f64) = (0.5, 0.5);

/// The pair `WallOut::distance_to_bounding_volume@0063dab0` passes (`0.0,
/// 0.0`, listing `63dc08`–`63dc18`): never halved (item 5349, §62).
pub const NOT_HALVED: (f64, f64) = (0.0, 0.0);

/// `BoundingBox::init@00543e50`'s twelve triangles over the eight corners
/// it appends for `x`, `y`, `z` each in `{−½, +½}`, `z` fastest: corner `i`
/// is `(i >> 2 & 1, i >> 1 & 1, i & 1)` (item 5349, §62.1).
const BOX_FACES: [[usize; 3]; 12] = [
    [0, 1, 3],
    [0, 3, 2],
    [4, 5, 1],
    [4, 1, 0],
    [6, 7, 5],
    [6, 5, 4],
    [2, 3, 7],
    [2, 7, 6],
    [3, 1, 5],
    [3, 5, 7],
    [0, 2, 6],
    [0, 6, 4],
];

/// The distance of a world point from a line of sight, `|(c − p) × v|`,
/// as `BoundingSphere::distance@00545630` and `BoundingBox::distance
/// @005440e0` both take it (`v` of unit length: `find_cam_vec`'s
/// normalise, listing `7c65e7`–`7c661e`).
fn sight_distance(s: &Sight, c: [f64; 3]) -> f64 {
    let w = [c[0] - s.at[0], c[1] - s.at[1], c[2] - s.at[2]];
    let x = [
        w[1] * s.dir[2] - w[2] * s.dir[1],
        w[2] * s.dir[0] - w[0] * s.dir[2],
        w[0] * s.dir[1] - w[1] * s.dir[0],
    ];
    (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt()
}

/// **The turn a box's corners take** (item 5349, §62.1):
/// `Transform::rotate_z(-(int)angle)` into `Quat<float>::set@00420c70`,
/// which brings a negative angle `a` to `359 − (−a mod 360)` — one short
/// of the circle, the original's own off-by-one (listing `420c7e`–`420c8f`)
/// — and a positive one to `a mod 360`.
pub fn box_turn(angle: f64) -> i32 {
    let a = -(angle as i32);
    if a < 0 { 359 - (-a) % 360 } else { a % 360 }
}

/// Whether the pick pixel lies in the projected triangle `a b c`, as
/// `BoundingBox::distance@005440e0`'s face loop solves it: `d = s·(b − a) +
/// t·(c − a)`, inside when `s ≥ 0`, `t ≥ 0` and `s + t ≤ 1`, a degenerate
/// face admitting only a pixel on its line.
fn in_face(a: (f64, f64), b: (f64, f64), c: (f64, f64), p: (f64, f64)) -> bool {
    let (e1x, e1y, e2x, e2y) = (b.0 - a.0, b.1 - a.1, c.0 - a.0, c.1 - a.1);
    let (dx, dy) = (p.0 - a.0, p.1 - a.1);
    let (num, den) = if e1x == 0.0 {
        (dx * e1y - dy * e1x, e2x * e1y - e2y * e1x)
    } else {
        (dy * e1x - dx * e1y, e2y * e1x - e2x * e1y)
    };
    let t = match (den == 0.0, num == 0.0) {
        (true, false) => return false,
        (true, true) => 0.0,
        _ => num / den,
    };
    let s = if e1x != 0.0 {
        (dx - e2x * t) / e1x
    } else if e1y != 0.0 {
        (dy - e2y * t) / e1y
    } else if dy - e2y * t != 0.0 {
        return false;
    } else {
        0.0
    };
    s >= 0.0 && t >= 0.0 && s + t <= 1.0
}

/// **A box's score** (item 5349, `docs/CLIENT_INPUT.md` §62.1),
/// `BoundingBox::distance@005440e0`, in world units: the sight's distance
/// from the box's centre (`point + at`, unturned), a miss past the box's
/// radius (`√Σ(w/2)²`, `BoundingBox::init@00543e50`); then the eight
/// corners, `±w/2` turned by [`box_turn`] about the centre, projected, and
/// the distance when the pick pixel `(px, py)` lies in any of the twelve
/// faces ([`BOX_FACES`]), else a miss. Never halved.
#[allow(clippy::too_many_arguments)]
pub fn box_score(
    view: &View,
    s: &Sight,
    point: [f64; 3],
    angle: f64,
    at: [f64; 3],
    width: [f64; 3],
    px: i32,
    py: i32,
) -> Option<f64> {
    let c = [point[0] + at[0], point[1] + at[1], point[2] + at[2]];
    let dist = sight_distance(s, c);
    let radius = width.iter().map(|w| (w * 0.5).powi(2)).sum::<f64>().sqrt();
    if dist > radius {
        return None;
    }
    let (sin, cos) = f64::from(box_turn(angle)).to_radians().sin_cos();
    let mut corners = [(0.0, 0.0); 8];
    for (i, k) in corners.iter_mut().enumerate() {
        let half = |bit: usize, w: f64| if i >> bit & 1 == 1 { 0.5 * w } else { -0.5 * w };
        let (x, y, z) = (half(2, width[0]), half(1, width[1]), half(0, width[2]));
        *k = view.project([x * cos + y * sin + c[0], y * cos - x * sin + c[1], z + c[2]])?;
    }
    let p = (f64::from(px), f64::from(py));
    BOX_FACES
        .iter()
        .any(|f| in_face(corners[f[0]], corners[f[1]], corners[f[2]], p))
        .then_some(dist)
}

/// **One volume's score** (items 5345, 5349, §60.1, §62.1): the XML's
/// attributes ×3. A sphere is `BoundingSphere::distance@00545630` — a miss
/// past the radius, and inside `radius × halve.0` the distance times
/// `halve.1`; a box is [`box_score`].
#[allow(clippy::too_many_arguments)]
fn volume_score(
    view: &View,
    s: &Sight,
    point: [f64; 3],
    angle: f64,
    v: &rondata::artdata::Volume,
    halve: (f64, f64),
    px: i32,
    py: i32,
) -> Option<f64> {
    let k = f64::from(VOLUME_SCALE);
    match *v {
        rondata::artdata::Volume::Sphere { at, rad } => {
            let c = [0, 1, 2].map(|i| point[i] + k * f64::from(at[i]));
            let dist = sight_distance(s, c);
            let r = k * f64::from(rad);
            (dist <= r).then_some(if dist < r * halve.0 {
                dist * halve.1
            } else {
                dist
            })
        }
        rondata::artdata::Volume::Box { at, width } => box_score(
            view,
            s,
            point,
            angle,
            at.map(|a| k * f64::from(a)),
            width.map(|w| k * f64::from(w)),
            px,
            py,
        ),
    }
}

/// **A piece's `BoundingVolumePacket@00918b20`**: each volume in order,
/// keeping the **last** that hits, not the least (listing `918bac`–`918bb6`).
#[allow(clippy::too_many_arguments)]
pub fn packet_score(
    view: &View,
    s: &Sight,
    point: [f64; 3],
    angle: f64,
    volumes: &[rondata::artdata::Volume],
    halve: (f64, f64),
    px: i32,
    py: i32,
) -> Option<f64> {
    volumes
        .iter()
        .rev()
        .find_map(|v| volume_score(view, s, point, angle, v, halve, px, py))
}

/// **A figure's score along a line of sight** (items 5345, 5349, §60,
/// §62), as `GuyOut::distance_to_bounding_volume@005dbe30` asks its piece's
/// packet ([`packet_score`]): the figure's point, its facing in degrees
/// plus 180 (`__real_43340000`), and [`UNIT_HALVING`]. `None` when every
/// volume misses.
pub fn figure_score(
    view: &View,
    s: &Sight,
    f: &sim::observe::FigureScene,
    volumes: &[rondata::artdata::Volume],
    px: i32,
    py: i32,
) -> Option<f64> {
    let point = [f.pos.x, f.pos.y, f.z].map(f64::from);
    let angle = f64::from(render::figure::facing_degrees(f.facing.0 as u32) + 180);
    packet_score(view, s, point, angle, volumes, UNIT_HALVING, px, py)
}

/// Whether any of a unit's figures stands on a piece that declares a
/// volume: the units [`unit_score`] scores.
fn scored(
    u: &sim::observe::UnitScene,
    volumes: &std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>,
) -> bool {
    u.figures
        .iter()
        .any(|f| volumes.get(&f.gpiece).is_some_and(|v| !v.is_empty()))
}

/// **A unit's score** (item 5345, §60), `UnitOut::distance_to_bounding_volume
/// @00608c00`: the least of its figures' [`figure_score`]s (`minss`,
/// listing `608df3`). `None` when it declares no volume ([`scored`]), and
/// `Some(None)` when it does and the line misses them all.
pub fn unit_score(
    view: &View,
    s: &Sight,
    u: &sim::observe::UnitScene,
    volumes: &std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>,
    px: i32,
    py: i32,
) -> Option<Option<f64>> {
    if !scored(u, volumes) {
        return None;
    }
    Some(
        u.figures
            .iter()
            .filter_map(|f| figure_score(view, s, f, volumes.get(&f.gpiece)?, px, py))
            .min_by(f64::total_cmp),
    )
}

/// **What a building is scored against** (item 5349, §62.1):
/// `WallOut::distance_to_bounding_volume@0063dab0` takes its render piece
/// while it is active, and `GraphicPieces::get_construct_gpiece@00907840`'s
/// construction piece while it is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildKey {
    /// A finished building's piece, its volumes the `<BUILD>`'s.
    Piece(i32),
    /// An unfinished one's construction slot ([`construction_box`]).
    Construction(u8),
}

/// **The box `GraphicPieces::init_construct_data@008ee2e0` gives
/// construction slot `slot`** (item 5349, §62.1): no XML, a centre 25.0 over
/// the point and a height of 50.0 (`0xb6967c`), its widths `(slot + 1) ×
/// 192.0` (`0xb696c4`) but for slots 8 (960 × 1728), 9 (768 × 768) and 10
/// (576 × 1152), read from the PE (listing `8ee507`–`8ee57c`). `(at, width)`
/// in world units; `None` past slot 11, where the loader stops.
pub fn construction_box(slot: u8) -> Option<([f64; 3], [f64; 3])> {
    let (x, y) = match slot {
        8 => (960.0, 1728.0),
        9 => (768.0, 768.0),
        10 => (576.0, 1152.0),
        0..=11 => {
            let w = f64::from(slot + 1) * 192.0;
            (w, w)
        }
        _ => return None,
    };
    Some(([0.0, 0.0, 25.0], [x, y, 50.0]))
}

/// **A building's score** (item 5349, §62.1), `WallOut::distance_to_bounding
/// _volume@0063dab0`: its point, angle 0 and [`NOT_HALVED`] into the
/// packet of its [`BuildKey`].
pub fn building_score(
    view: &View,
    s: &Sight,
    b: &sim::observe::BuildingScene,
    key: BuildKey,
    volumes: &std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>,
    px: i32,
    py: i32,
) -> Option<f64> {
    let point = [b.pos.x, b.pos.y, b.z].map(f64::from);
    match key {
        BuildKey::Piece(p) => {
            packet_score(view, s, point, 0.0, volumes.get(&p)?, NOT_HALVED, px, py)
        }
        BuildKey::Construction(slot) => {
            let (at, width) = construction_box(slot)?;
            box_score(view, s, point, 0.0, at, width, px, py)
        }
    }
}

/// **Whether a volume's centre is around the box** (item 5352,
/// `docs/CLIENT_INPUT.md` §64.1): `BoundingBox::around_bounding_volume
/// @00544860`, which a sphere's vslot `+8` is too (the linker folded the
/// two, `vtables.txt`). The centre, `point + offset` unturned (`+4..+c` of
/// `BoundingVolume`, listing `544870`–`5448a9`), projected unrounded, lies
/// strictly within [`BOX_MARGIN`] of the sorted rectangle on every side.
pub fn around_point(view: &View, c: [f64; 3], (x0, y0): (i32, i32), (x1, y1): (i32, i32)) -> bool {
    let m = f64::from(BOX_MARGIN);
    let (l, r) = (f64::from(x0.min(x1)), f64::from(x0.max(x1)));
    let (t, b) = (f64::from(y0.min(y1)), f64::from(y0.max(y1)));
    view.project(c)
        .is_some_and(|(x, y)| -m < x - l && x - r < m && -m < y - t && y - b < m)
}

/// **A piece's packet around the box** (item 5352, §64.1),
/// `BoundingVolumePacket::around_bounding_volume@00918860`: true at the
/// first volume whose centre (the XML's offset ×3, a sphere's and a box's
/// alike) is [`around_point`]; the scale is `internal_scale` × 1.0
/// (`0xb69514`, read from the PE, listing `5dbde7`).
pub fn packet_around(
    view: &View,
    point: [f64; 3],
    volumes: &[rondata::artdata::Volume],
    p0: (i32, i32),
    p1: (i32, i32),
) -> bool {
    let k = f64::from(VOLUME_SCALE);
    volumes.iter().any(|v| {
        let (rondata::artdata::Volume::Sphere { at, .. }
        | rondata::artdata::Volume::Box { at, .. }) = *v;
        around_point(
            view,
            [0, 1, 2].map(|i| point[i] + k * f64::from(at[i])),
            p0,
            p1,
        )
    })
}

/// **Whether a box takes a unit** (item 5352, §64.1),
/// `UnitOut::around_bounding_volume@00608a30`: any of its figures
/// (`GuyOut::around_bounding_volume@005dbd20`, the figure's point) whose
/// packet is [`packet_around`]. `None` when it declares no volume
/// ([`scored`]): the anchor stands in (ours).
pub fn unit_around(
    view: &View,
    u: &sim::observe::UnitScene,
    volumes: &std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>,
    p0: (i32, i32),
    p1: (i32, i32),
) -> Option<bool> {
    scored(u, volumes).then(|| {
        u.figures.iter().any(|f| {
            volumes.get(&f.gpiece).is_some_and(|v| {
                packet_around(view, [f.pos.x, f.pos.y, f.z].map(f64::from), v, p0, p1)
            })
        })
    })
}

/// **Whether a box takes a building** (item 5352, §64.1),
/// `WallOut::around_bounding_volume@0063d920`: its point, and the packet of
/// its [`BuildKey`] — the `<BUILD>`'s volumes while active, the
/// construction slot's synthesised box while not. `None` when it has no
/// key or its piece declares no volume: the anchor stands in (ours).
pub fn building_around(
    view: &View,
    b: &sim::observe::BuildingScene,
    key: Option<BuildKey>,
    volumes: &std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>,
    p0: (i32, i32),
    p1: (i32, i32),
) -> Option<bool> {
    let point = [b.pos.x, b.pos.y, b.z].map(f64::from);
    match key? {
        BuildKey::Piece(p) => {
            let v = volumes.get(&p).filter(|v| !v.is_empty())?;
            Some(packet_around(view, point, v, p0, p1))
        }
        BuildKey::Construction(slot) => {
            let (at, _) = construction_box(slot)?;
            Some(around_point(
                view,
                [0, 1, 2].map(|i| point[i] + at[i]),
                p0,
                p1,
            ))
        }
    }
}

/// The issuing slot's boxes read: what [`View::boxed_seen`] and
/// [`View::boxed_buildings_seen`] test each object against (item 5352, §64).
#[derive(Clone, Copy)]
pub struct Volumes<'a> {
    /// [`Input::volumes`].
    pub units: &'a std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>,
    /// [`Input::build_volumes`].
    pub builds: &'a std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>,
    /// [`Input::buildings`].
    pub keys: &'a std::collections::BTreeMap<ObjId, BuildKey>,
}

/// `ObjectData::is_worker@0046fa10`: the type is `0x32`..`0x35`, the
/// Citizens and the Scholars.
fn is_worker(ti: i32) -> bool {
    (0x32..=0x35).contains(&ti)
}

/// `UnitData::is_merchant@0046d370`: the three merchant types.
fn is_merchant(ti: i32) -> bool {
    matches!(ti, 0x3d | 0x3e | 400)
}

/// The Merchant and the fishermen, `GroupData::count(COUNT_TYPE, ·)`'s two
/// types in `Console::on_left_up`'s civilian rule (`MERCHANT`, `FISHERMEN`).
const MERCHANT: i32 = 0x3d;
const FISHERMEN: i32 = 0x13d;
const MERCHANT_FLEET: i32 = 0x13e;

impl View<'_> {
    /// **A box** (`Console::on_left_up@007cde90`, `docs/CLIENT_INPUT.md`
    /// §7): the issuing slot's units the dragged rectangle takes, in the
    /// order the selection lists them.
    ///
    /// 1. The rectangle is sorted, and a unit is in it when one of its
    ///    figures' volume centres, projected, is within [`BOX_MARGIN`] of
    ///    it ([`unit_around`], item 5352, §64); a unit that declares no
    ///    volume, by its anchor (ours).
    /// 2. The units are walked in object order, as the loop walks the
    ///    object array, and the first [`SELECT_CAP`] are added. Each add
    ///    inserts the unit before the first member whose `TypeIndex` is
    ///    greater (`SelectGroup::add`), so the list is sorted by type and
    ///    in object order within one.
    /// 3. The default profile sets `0x200000` (`PlayerProfile::default_mouse
    ///    @005d01f0`), so the box is filtered: when every member but the
    ///    Merchants and fishermen is a worker, and there is a worker, only
    ///    the workers stay; otherwise the civilians go — the workers, the
    ///    merchants and the fishing and merchant fleets.
    ///
    /// Slot `who`'s units, and only those the
    /// issuing slot sees unless `own` (item 5365, §69): the candidate
    /// test of `Console::on_left_up@007cde90`'s walk, `is_seen` (vslot
    /// `+0x48`) by the console's slot, as the scene's `seen` carries it.
    pub fn boxed_seen(
        &self,
        who: u8,
        own: bool,
        (x0, y0): (i32, i32),
        (x1, y1): (i32, i32),
        volumes: Volumes,
    ) -> Vec<ObjId> {
        let (l, r) = (x0.min(x1) - BOX_MARGIN, x0.max(x1) + BOX_MARGIN);
        let (t, b) = (y0.min(y1) - BOX_MARGIN, y0.max(y1) + BOX_MARGIN);
        let mut inside: Vec<_> = self
            .scene
            .units
            .iter()
            .filter(|u| u.id.who == who && (own || u.seen))
            .filter(|u| {
                unit_around(self, u, volumes.units, (x0, y0), (x1, y1)).unwrap_or_else(|| {
                    let (ax, ay) = self.pixel(u.pos.x, u.pos.y, u.z);
                    l < ax && ax < r && t < ay && ay < b
                })
            })
            .map(|u| (u.id, u.type_index))
            .collect();
        inside.sort_by_key(|&(id, _)| id.o);
        inside.truncate(SELECT_CAP);
        inside.sort_by_key(|&(_, ti)| ti);
        let workers = inside.iter().filter(|(_, ti)| is_worker(*ti)).count();
        let special = inside
            .iter()
            .filter(|(_, ti)| matches!(*ti, MERCHANT | FISHERMEN))
            .count();
        let keep: fn(i32) -> bool = if inside.len() - special == workers {
            if workers == 0 { |_| true } else { is_worker }
        } else {
            |ti| !(is_worker(ti) || is_merchant(ti) || matches!(ti, FISHERMEN | MERCHANT_FLEET))
        };
        inside
            .into_iter()
            .filter(|&(_, ti)| keep(ti))
            .map(|(id, _)| id)
            .collect()
    }

    /// **The box's buildings** (`Console::on_left_up@007cde90`, §7.1's
    /// second step; item 4318): walked only when the box took no unit.
    /// The issuing slot's buildings whose volume centre is within
    /// [`BOX_MARGIN`] of the rectangle ([`building_around`], item 5352;
    /// by the anchor where it has none, ours), in object order, the first [`SELECT_CAP`], each
    /// inserted before the first member of a greater type
    /// (`SelectGroup::add`): sorted by type, the building's `ty` being its
    /// `TypeIndex` less `BASE_BUILDTYPES`, and in object order within one.
    ///
    /// Slot `who`'s buildings, and only those the issuing slot sees
    /// unless `own` (item 5365, §69).
    pub fn boxed_buildings_seen(
        &self,
        who: u8,
        own: bool,
        (x0, y0): (i32, i32),
        (x1, y1): (i32, i32),
        volumes: Volumes,
    ) -> Vec<ObjId> {
        let (l, r) = (x0.min(x1) - BOX_MARGIN, x0.max(x1) + BOX_MARGIN);
        let (t, b) = (y0.min(y1) - BOX_MARGIN, y0.max(y1) + BOX_MARGIN);
        let mut inside: Vec<_> =
            self.scene
                .buildings
                .iter()
                .filter(|b| b.id.who == who && (own || b.seen))
                .filter(|bd| {
                    let key = volumes.keys.get(&bd.id).copied();
                    building_around(self, bd, key, volumes.builds, (x0, y0), (x1, y1))
                        .unwrap_or_else(|| {
                            let (ax, ay) = self.pixel(bd.pos.x, bd.pos.y, bd.z);
                            l < ax && ax < r && t < ay && ay < b
                        })
                })
                .map(|b| (b.id, b.ty))
                .collect();
        inside.sort_by_key(|&(id, _)| id.o);
        inside.truncate(SELECT_CAP);
        inside.sort_by_key(|&(_, ty)| ty);
        inside.into_iter().map(|(id, _)| id).collect()
    }

    /// **The formation a right press moves a selection in**: what
    /// `Console::down@007cd8f0` writes when the right button goes down,
    /// `drag_form` and `drag_form_mod`, which `Console::execute_at_cursor`
    /// hands `GroupOut::issue_move_to` as the order's `form` and `width`.
    ///
    /// - `form` is `GroupData::get_form@0070b9f0` clamped up to 0: the
    ///   `form` byte every member shares, −1 as soon as two differ.
    /// - `width` is `GroupData::get_form_mod_option@0070bd00`: for more
    ///   than one member the mean of their `form_width` bytes that are not
    ///   −1, and 50 (`0x32`) when none is; for one, its own byte, or 50.
    ///
    /// The members are the selection's units on the map; a plane's own
    /// test in the width's mean is not carried (`docs/CLIENT_INPUT.md` §7.4).
    pub fn formation(&self, selection: &[ObjId]) -> (i8, i8) {
        let members: Vec<_> = selection
            .iter()
            .filter_map(|id| self.scene.units.iter().find(|u| u.id == *id))
            .collect();
        let mut form = -1;
        for (k, u) in members.iter().enumerate() {
            if k > 0 && u.form != form {
                form = -1;
                break;
            }
            form = u.form;
        }
        let set: Vec<i32> = members
            .iter()
            .map(|u| i32::from(u.form_width))
            .filter(|&w| w != -1)
            .collect();
        let width = if set.is_empty() {
            0x32
        } else {
            set.iter().sum::<i32>() / set.len() as i32
        };
        (form.max(0), width as i8)
    }
}

/// What a right press finds under the cursor ([`View::target`]): another
/// slot's unit or building, or one of the issuing slot's own buildings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// Another slot's unit or building: `Console::execute_at_cursor`'s
    /// enemy arm (`docs/CLIENT_INPUT.md` §6), and for a unit the follow
    /// arm of a selection that cannot attack (§10).
    Enemy { id: ObjId, unit: bool },
    /// One of the issuing slot's own units: the guard arm (§10).
    Friend(ObjId),
    /// One of the issuing slot's buildings, as the dispatch tests it: built
    /// (`is_active`), damaged (`ObjectData +0x24`), and for a gather type
    /// whether a gatherer can join (`num_gatherers < gather_max`).
    Own {
        id: ObjId,
        active: bool,
        damaged: bool,
        /// `None` for a building that is not a gather type; `Some(true)`
        /// for one with room.
        room: Option<bool>,
    },
}

/// What a building selection's right press finds ([`View::gather_target`],
/// item 4301): a building of any slot, or one of the slot's own units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GatherHit {
    /// The first look's building: its position is the gather point's,
    /// `action` 2 when its owner is the issuer's enemy and 1 otherwise.
    /// `university` is an active University (`is(0x1a4)`, `is_active`).
    Building {
        id: ObjId,
        pos: Pos,
        enemy: bool,
        university: bool,
    },
    /// The second look's unit: the point is `(captain, who)`, `action` 3.
    /// `o` is its object, the point the gather pick writes instead (item
    /// 4845).
    Unit { captain: i16, who: u8, o: i16 },
}

/// **The trader's search flags** (item 5429, §86.1): the `push $0x802` at
/// `7c5904` that `find_first_target` and `find_second_target` hand
/// `Console::find_target_daemon@007c5930`. Bit 0 clear starts its object
/// classes at the buildings, and `0x800` admits only a building whose
/// `is_trade` answers, a city ([`Input::trade_pick`]).
const TRADE_SEARCH_FLAGS: u32 = 0x802;

/// **A's searches' flags** (item 5437, §88.4): `find_target(…, 3,
/// FILTER_ALL)` in `Console::execute_at_cursor@007c6630`'s air arm
/// (`SEARCH_ALL`) and its ground arm's first look (`SEARCH_NON_FRIENDLY`,
/// whose `0x10` and `0x20` the daemon never reads): units, then
/// buildings.
const UNITS_AND_BUILDINGS: u32 = 3;

/// The ground arm's second look, `find_target(SEARCH_ALL, 1, FILTER_ALL)`:
/// units alone (bit 1 clear stops the daemon's classes at the units).
const UNITS_ONLY: u32 = 1;

impl View<'_> {
    /// The object a right press at `(px, py)` names for `who`, as
    /// `Console::execute_at_cursor` looks: another slot's unit first
    /// (`find_target(SEARCH_ENEMY, units)`), then a building of `who`'s
    /// (`find_target(SEARCH_ALLIED, buildings)`), then another slot's
    /// building (the attack's search, units and buildings), then one of
    /// `who`'s own units (the follow arm's `find_target(SEARCH_ALL, units)`,
    /// which `LeaderData::is_ally` answers yes for the slot itself: item
    /// 4202). Each look takes the nearest anchor within [`PICK_RADIUS`], as
    /// a press does (ours: the original's ±5 px box and bounding volumes are
    /// not read), and only an object the viewer sees:
    /// `Console::find_target_daemon@007c5930` admits none whose `is_seen`
    /// (vslot `+0x48`) answers no, so a press on what the fog hides falls
    /// to the ground (§10).
    pub fn target(&self, who: u8, px: i32, py: i32) -> Option<Hit> {
        self.look(who, px, py, true)
    }

    /// [`View::target`]'s looks, one's own buildings asked or not: the
    /// Attack pick's search (item 4349, §32.10) skips them.
    pub fn look(&self, who: u8, px: i32, py: i32, own_buildings: bool) -> Option<Hit> {
        let near = |p: Pos, z: i32| {
            let (ax, ay) = self.pixel(p.x, p.y, z);
            let d = i64::from(ax - px).pow(2) + i64::from(ay - py).pow(2);
            (d <= i64::from(PICK_RADIUS).pow(2)).then_some(d)
        };
        let nearest =
            |it: &mut dyn Iterator<Item = (i64, ObjId)>| it.min_by_key(|&(d, id)| (d, id));
        let enemy_unit = nearest(
            &mut self
                .scene
                .units
                .iter()
                .filter(|u| u.id.who != who && u.seen)
                .filter_map(|u| Some((near(u.pos, u.z)?, u.id))),
        );
        if let Some((_, id)) = enemy_unit {
            return Some(Hit::Enemy { id, unit: true });
        }
        let own = self
            .scene
            .buildings
            .iter()
            .filter(|b| own_buildings && b.id.who == who)
            .filter_map(|b| Some((near(b.pos, b.z)?, b)))
            .min_by_key(|&(d, b)| (d, b.id));
        if let Some((_, b)) = own {
            return Some(Hit::Own {
                id: b.id,
                active: b.active,
                damaged: b.health < b.hits,
                room: b.gather.map(|(n, max)| max.is_none_or(|m| n < m)),
            });
        }
        let enemy_building = nearest(
            &mut self
                .scene
                .buildings
                .iter()
                .filter(|b| b.id.who != who && b.seen)
                .filter_map(|b| Some((near(b.pos, b.z)?, b.id))),
        );
        if let Some((_, id)) = enemy_building {
            return Some(Hit::Enemy { id, unit: false });
        }
        let friend = nearest(
            &mut self
                .scene
                .units
                .iter()
                .filter(|u| u.id.who == who)
                .filter_map(|u| Some((near(u.pos, u.z)?, u.id))),
        );
        friend.map(|(_, id)| Hit::Friend(id))
    }

    /// The unit a Move pick at `(px, py)` names (item 4349, §32.10):
    /// `execute_at_cursor`'s mode 3 asks `find_target(SEARCH_ALL, units)`,
    /// any slot's unit the viewer sees, the nearest anchor within
    /// [`PICK_RADIUS`].
    pub fn any_unit(&self, who: u8, px: i32, py: i32) -> Option<ObjId> {
        self.scene
            .units
            .iter()
            .filter(|u| u.id.who == who || u.seen)
            .filter_map(|u| {
                let (ax, ay) = self.pixel(u.pos.x, u.pos.y, u.z);
                let d = i64::from(ax - px).pow(2) + i64::from(ay - py).pow(2);
                (d <= i64::from(PICK_RADIUS).pow(2)).then_some((d, u.id))
            })
            .min_by_key(|&(d, id)| (d, id))
            .map(|(_, id)| id)
    }

    /// The building of `who`'s a pick at `(px, py)` names, as
    /// `Options::picked_spot@00721c40`'s `OPTION_GARRISON` arm looks
    /// (`find_target(SEARCH_ALLIED, buildings)`): the nearest anchor within
    /// [`PICK_RADIUS`], as [`View::target`]'s own look takes it (item 4273).
    pub fn own_building(&self, who: u8, px: i32, py: i32) -> Option<&sim::observe::BuildingScene> {
        self.scene
            .buildings
            .iter()
            .filter(|b| b.id.who == who)
            .filter_map(|b| {
                let (ax, ay) = self.pixel(b.pos.x, b.pos.y, b.z);
                let d = i64::from(ax - px).pow(2) + i64::from(ay - py).pow(2);
                (d <= i64::from(PICK_RADIUS).pow(2)).then_some((d, b))
            })
            .min_by_key(|&(d, b)| (d, b.id))
            .map(|(_, b)| b)
    }

    /// `GroupData::count(COUNT_GATHER_POINT)` of a building selection, as
    /// far as nonzero, on its training arm alone: whether a selected
    /// building trains ([`sim::observe::BuildingScene::trains`]; item 4249,
    /// `docs/CLIENT_INPUT.md` §11). Ours: the garrison-limit and type-ability
    /// arms of the count are not read.
    pub fn takes_gather_point(&self, selection: &[ObjId]) -> bool {
        selection
            .iter()
            .any(|id| self.scene.buildings.iter().any(|b| b.id == *id && b.trains))
    }

    /// [`trades`] on the view's scene.
    pub fn trades(&self, player: u8, selection: &[ObjId], good: usize, buy: bool) -> bool {
        trades(self.scene, player, selection, good, buy)
    }

    /// Whether a right press at `(px, py)` names any object the viewer
    /// sees, of any slot, unit or building: the gather point's first look,
    /// `find_target(SEARCH_ALL, …, FILTER_ALL)`, then its friendly one
    /// (item 4249). Each look is [`View::target`]'s nearest anchor within
    /// [`PICK_RADIUS`]. The tests' alone since item 5373: the trader's
    /// drag asks [`View::trade_target`].
    #[cfg(test)]
    pub fn names_object(&self, px: i32, py: i32) -> bool {
        let near = |p: Pos, z: i32| {
            let (ax, ay) = self.pixel(p.x, p.y, z);
            i64::from(ax - px).pow(2) + i64::from(ay - py).pow(2) <= i64::from(PICK_RADIUS).pow(2)
        };
        self.scene.units.iter().any(|u| u.seen && near(u.pos, u.z))
            || self
                .scene
                .buildings
                .iter()
                .any(|b| b.seen && near(b.pos, b.z))
    }

    /// **What a building selection's right press names** (item 4301,
    /// `docs/CLIENT_INPUT.md` §11.4), as `Console::execute_at_cursor`'s
    /// gather arm looks: first `find_target(SEARCH_ALL, buildings)`, a seen
    /// building of any slot; then `find_target(SEARCH_FRIENDLY, units)`,
    /// one of `who`'s own units (`Search::valid_search` case 1: the slot
    /// itself). Each look takes the nearest anchor within [`PICK_RADIUS`],
    /// as [`View::target`]'s do (ours: not the ±5 px box and bounding
    /// volumes). `None` is the ground.
    pub fn gather_target(&self, who: u8, px: i32, py: i32) -> Option<GatherHit> {
        let near = |p: Pos, z: i32| {
            let (ax, ay) = self.pixel(p.x, p.y, z);
            let d = i64::from(ax - px).pow(2) + i64::from(ay - py).pow(2);
            (d <= i64::from(PICK_RADIUS).pow(2)).then_some(d)
        };
        let building = self
            .scene
            .buildings
            .iter()
            .filter(|b| b.seen)
            .filter_map(|b| Some((near(b.pos, b.z)?, b)))
            .min_by_key(|&(d, b)| (d, b.id));
        if let Some((_, b)) = building {
            let enemy = self
                .scene
                .leaders
                .iter()
                .find(|l| l.who == who)
                .is_some_and(|l| l.enemies.contains(&b.owner));
            return Some(GatherHit::Building {
                id: b.id,
                pos: b.pos,
                enemy,
                university: b.university && b.active,
            });
        }
        self.scene
            .units
            .iter()
            .filter(|u| u.id.who == who && u.seen)
            .filter_map(|u| Some((near(u.pos, u.z)?, u)))
            .min_by_key(|&(d, u)| (d, u.id))
            .map(|(_, u)| GatherHit::Unit {
                captain: u.captain,
                who: u.id.who,
                o: u.id.o,
            })
    }

    /// `GroupData::count(COUNT_TYPE, VILLAGE)` of a selection, as far as
    /// nonzero: a selected building of the Village lineage, a city
    /// ([`sim::observe::BuildingScene::village`]; item 4301).
    pub fn selects_city(&self, selection: &[ObjId]) -> bool {
        selection.iter().any(|id| {
            self.scene
                .buildings
                .iter()
                .any(|b| b.id == *id && b.village)
        })
    }

    /// `GroupData::count(COUNT_ATTACK)` of a selection, as far as nonzero:
    /// whether any member on the map attacks ([`sim::observe::UnitScene::attacks`]).
    pub fn attacks(&self, selection: &[ObjId]) -> bool {
        selection
            .iter()
            .any(|id| self.scene.units.iter().any(|u| u.id == *id && u.attacks))
    }

    /// `Console::on_right_up@007cd3c0`'s first look (item 4295, §34.1):
    /// `GroupData::count(COUNT_TYPE, 0x3b)`, then `(COUNT_TYPE, 0x13e)`,
    /// a Caravan or a Merchant Fleet among the members on the map. Ours:
    /// the member's own `TypeIndex`, not the lineage `ObjectData::is`
    /// reads.
    pub fn trades_drag(&self, selection: &[ObjId]) -> bool {
        let traders = [
            sim::ids::ty::CARAVAN as i32,
            sim::ids::ty::MERCHANTFLEET as i32,
        ];
        selection.iter().any(|id| {
            self.scene
                .units
                .iter()
                .any(|u| u.id == *id && traders.contains(&u.type_index))
        })
    }

    /// `GroupData::count(COUNT_DOMAIN, 4)@00711720` of a selection, as far
    /// as nonzero: a member whose slot is open (`flags & 1`,
    /// [`sim::units::unit::Unit::open`]), on the map or off it, that
    /// `UnitData::is_plane` ([`sim::Sim::is_plane`]; items 5373, 5413,
    /// §74, §77.10). Each object number is the newest unit given it, as
    /// [`View::leads_caravan`] reads it. Ours: with no walk (a scene built
    /// by hand) the scene's members, which are those on the map
    /// ([`sim::observe::UnitScene::plane`]).
    pub fn has_plane(&self, selection: &[ObjId]) -> bool {
        let Some(sim) = self.sim else {
            return selection
                .iter()
                .any(|id| self.scene.units.iter().any(|u| u.id == *id && u.plane));
        };
        selection.iter().any(|id| {
            sim.units
                .iter()
                .rposition(|u| u.owner == id.who && u.index == id.o)
                .is_some_and(|u| sim.units[u].open() && sim.is_plane(u))
        })
    }

    /// **`SubObjectData::is_seen` (vslot `+0x48`) of an object on the
    /// scene** (item 5437, §88.4): its `seen`, of the viewer the scene was
    /// observed for; false for an object the scene does not hold.
    pub fn seen(&self, id: ObjId) -> bool {
        self.scene.units.iter().any(|u| u.id == id && u.seen)
            || self.scene.buildings.iter().any(|b| b.id == id && b.seen)
    }

    /// **`Console::find_first_target@007c5870` and `find_second_target
    /// @007c57b0` with `SEARCH_NON_ENEMY`** (item 5373, §74): the nearest
    /// seen building within [`PICK_RADIUS`] of the pixel whose slot
    /// `Search::valid_search(7)` admits for `who`, its own or one not at
    /// war with it, and that is not `except` (the second's
    /// `FILTER_NOT_ME`). Buildings only: the search's flags leave
    /// bit 0 clear (§72.2, one reading). Ours: the anchor's radius, not the
    /// ±5 px box and the bounding volumes (F05). **The tests' alone since
    /// item 5429**: the drag asks [`Input::trade_pick`], and this, item
    /// 5373's search, is the red its comparison keeps (§86).
    #[cfg(test)]
    pub fn trade_target(&self, who: u8, px: i32, py: i32, except: Option<ObjId>) -> Option<ObjId> {
        let near = |p: Pos, z: i32| {
            let (ax, ay) = self.pixel(p.x, p.y, z);
            let d = i64::from(ax - px).pow(2) + i64::from(ay - py).pow(2);
            (d <= i64::from(PICK_RADIUS).pow(2)).then_some(d)
        };
        let enemies = self
            .scene
            .leaders
            .iter()
            .find(|l| l.who == who)
            .map_or(&[][..], |l| &l.enemies[..]);
        self.scene
            .buildings
            .iter()
            .filter(|b| b.seen && Some(b.id) != except)
            .filter(|b| b.owner == who || !enemies.contains(&b.owner))
            .filter_map(|b| Some((near(b.pos, b.z)?, b.id)))
            .min_by_key(|&(d, id)| (d, id))
            .map(|(_, id)| id)
    }

    /// **`Console::verify_trade@007c4fa0`** as the walk answers it
    /// ([`sim::Sim::verify_trade`]; item 5373, §74): whether the trade
    /// from `first` to `second` is refused. Ours: refused where the view
    /// has no walk, a scene built by hand.
    pub fn trade_refused(&self, who: u8, first: ObjId, second: Option<ObjId>) -> bool {
        self.sim
            .is_none_or(|s| s.verify_trade(who, (first.who, first.o), second.map(|b| (b.who, b.o))))
    }

    /// **Whether the selection's leader is a caravan** (item 5410,
    /// `docs/CLIENT_INPUT.md` §77.10): `GroupData::find_leader@0070ccb0`
    /// ([`sim::Sim::group_find_leader`]) of `who`'s units the selection
    /// names, and the leader's vslot `+0xd0`, `UnitData::is_caravan
    /// @0046ce90`, its type's `unit_flags2 & 8` (`FLAG2_CARAVAN`). Each
    /// object number is the newest unit given it, as the sound's leader
    /// reads it. Ours: `false` where the view has no walk, a scene built
    /// by hand, whose trade `verify_trade` would refuse in any case.
    pub fn leads_caravan(&self, who: u8, selection: &[ObjId]) -> bool {
        let Some(sim) = self.sim else {
            return false;
        };
        let mut group = sim::groups::group::Group::stack(who);
        group.list = selection
            .iter()
            .filter(|id| id.who == who)
            .filter_map(|id| {
                sim.units
                    .iter()
                    .rposition(|u| u.owner == who && u.index == id.o)
            })
            .collect();
        sim.group_find_leader(&group)
            .and_then(|u| sim.units[u].ty)
            .is_some_and(|t| {
                sim.tables.unit_types[t]
                    .cols
                    .flag2(sim::ai::ai_load::uflags2::FLAG2_CARAVAN)
            })
    }

    /// **`ObjectsData::find_building@0065d260(x, y, 0, −1, 0xc00, 0, 2,
    /// VILLAGE, 0)`**, the minimap trader arm's search (item 5410,
    /// `docs/CLIENT_INPUT.md` §77.10): of any slot, the cells
    /// `circle_x/y[..circle_radius[4]]` round the point's cell (`(0xc00 +
    /// 0x2ff) / 0x300`), each live, finished building (vslots `+0xc`,
    /// `+0x4c`) that is a city (filter 2, `is(VILLAGE, 0)`), the nearest
    /// by `vector_dist` of the two points' tiles with `<=`, so a tie goes
    /// to the last met. The walk is the original's cell by cell; within a
    /// cell ours takes the scene's slot order where the original walks the
    /// chain from its head, which no two cities in one cell can tell
    /// apart. The `<= 0xc00` bound is in tiles and never binds inside four
    /// cells.
    pub fn city_near(&self, at: Pos) -> Option<ObjId> {
        const RADIUS: i32 = 0xc00;
        let circ = sim::ai::ai_place::circle();
        let n = circ.radius[((RADIUS + 0x2ff) / 0x300) as usize];
        let home = at.cell();
        let a = at.tile();
        let mut met: Vec<(usize, usize)> = self
            .scene
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| b.active && b.village)
            .filter_map(|(i, b)| {
                let c = b.pos.cell();
                let (dx, dy) = (c.x - home.x, c.y - home.y);
                (0..n)
                    .find(|&k| circ.x[k] == dx && circ.y[k] == dy)
                    .map(|k| (k, i))
            })
            .collect();
        met.sort_unstable();
        let mut best: Option<(i32, ObjId)> = None;
        for (_, i) in met {
            let b = &self.scene.buildings[i];
            let p = b.pos.tile();
            let d = sim::world::vector_dist(p.x - a.x, p.y - a.y);
            if d <= RADIUS && best.is_none_or(|(e, _)| d <= e) {
                best = Some((d, b.id));
            }
        }
        best.map(|(_, id)| id)
    }
}

/// `OrderIndex::BUILD_AT` and `REPAIR`, the `swarm_around` kinds
/// (`sim::ids::order`).
const BUILD_AT: i32 = sim::ids::order::BUILD_AT as i32;
const REPAIR: i32 = sim::ids::order::REPAIR as i32;
/// The attack-move's `orders` byte, `OrderIndex::ATTACK_TO` (item 4297).
const ATTACK_TO: i8 = sim::ids::order::ATTACK_TO as i8;
/// `QUEUE_NEW`: every arm's queue with no modifier held.
const QUEUE_NEW: i32 = 2;
/// `QUEUE_LAST`: the shift's queue, the order after the ones standing
/// (item 4293, `docs/CLIENT_INPUT.md` §33).
const QUEUE_LAST: i32 = 1;
/// `QUEUE_FIRST`: the shift with alt in the dispatch, alt alone on the
/// minimap and in the placement (§33.1).
const QUEUE_FIRST: i32 = 0;

/// **The modifiers held at an event** (item 4293, `docs/CLIENT_INPUT.md`
/// §33): the three `GetKeyState` reads, shift `0x10`, ctrl `0x11` and alt
/// `0x12`, that each issuer takes at the press. The window sets them;
/// the layer reads them where the original's issuer does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

/// The continuous ground point under a pixel: the camera's equations
/// solved for `(x, y)` at a height, the height re-read at the solution
/// until it holds.
fn continuous(view: &View, px: i32, py: i32) -> Option<(f64, f64)> {
    let m = view.matrix.0.map(f64::from);
    let (w, h) = view.size.unwrap_or((
        view.screen.scaled_xs,
        (view.screen.scaled_ys as f32 * view.screen.natural_ratio) as i32,
    ));
    let sx = 2.0 * f64::from(px) / f64::from(w) - 1.0;
    let sy = 1.0 - 2.0 * f64::from(py - i32::from(view.screen.console_y)) / f64::from(h);
    let mut z = 0.0;
    let mut at = None;
    for _ in 0..16 {
        // sx·(m3 x + m7 y + m11 z + m15) = m0 x + m4 y + m8 z + m12, and
        // the same in y: linear in (x, y) for either projection.
        let (a, b) = (m[0] - sx * m[3], m[4] - sx * m[7]);
        let (c, d) = (m[1] - sy * m[3], m[5] - sy * m[7]);
        let e = sx * (m[11] * z + m[15]) - (m[8] * z + m[12]);
        let f = sy * (m[11] * z + m[15]) - (m[9] * z + m[13]);
        let det = a * d - b * c;
        if det == 0.0 {
            return None;
        }
        let (x, y) = ((e * d - b * f) / det, (a * f - e * c) / det);
        let nz = f64::from(view.ground_z(x.round() as i32, y.round() as i32));
        at = Some((x, y));
        if nz == z {
            break;
        }
        z = nz;
    }
    at
}

/// **The ground under a pixel**, as an integer point the forward
/// projection takes back to that pixel (the module note).
pub fn ground_at(view: &View, px: i32, py: i32) -> Option<Pos> {
    let (x, y) = continuous(view, px, py)?;
    let (rx, ry) = (x.round() as i32, y.round() as i32);
    let back = |x: i32, y: i32| view.pixel(x, y, view.ground_z(x, y)) == (px, py);
    if back(rx, ry) {
        return Some(Pos { x: rx, y: ry });
    }
    let mut best: Option<(f64, Pos)> = None;
    for dy in -16..=16 {
        for dx in -16..=16 {
            let (qx, qy) = (rx + dx, ry + dy);
            if back(qx, qy) {
                let d = (f64::from(qx) - x).powi(2) + (f64::from(qy) - y).powi(2);
                if best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, Pos { x: qx, y: qy }));
                }
            }
        }
    }
    // A pixel finer than the integer grid holds no point of its own: the
    // rounded solution, whose pixel is a neighbour's.
    Some(best.map_or(Pos { x: rx, y: ry }, |(_, p)| p))
}

/// Every integer point within `r` of `at` the forward projection puts on
/// the pixel `at` projects to: one pixel's footprint on the ground there.
#[cfg(test)]
pub fn footprint(view: &View, at: Pos, r: i32) -> Vec<Pos> {
    let px = view.pixel(at.x, at.y, view.ground_z(at.x, at.y));
    let mut out = Vec::new();
    for dy in -r..=r {
        for dx in -r..=r {
            let (x, y) = (at.x + dx, at.y + dy);
            if view.pixel(x, y, view.ground_z(x, y)) == px {
                out.push(Pos { x, y });
            }
        }
    }
    out
}

/// A right press's `move_to` at `at`, the script's right-click fields with
/// the arm's `form` and `width`, and the issuer's queue.
fn move_to(at: Pos, form: i8, width: i8, queued: i32) -> Command {
    Command::MoveTo {
        to_x: at.x,
        to_y: at.y,
        set_angle: 0,
        angle: 0,
        orders: 1,
        queued: queued as i8,
        form,
        width,
        disembark: 0,
    }
}

/// **The attack-move's `move_to`** (item 4297, `docs/CLIENT_INPUT.md`
/// §35.1): `ATTACK_TO` to `at`, no facing, `form` and `width` −1, as
/// `Console::execute_at_cursor@007c6630` and `WorldMap::on_right_up@008c7050`
/// both issue it under ctrl, with the issuer's queue.
fn attack_to(at: Pos, queued: i32) -> Command {
    Command::MoveTo {
        to_x: at.x,
        to_y: at.y,
        set_angle: 0,
        angle: 0,
        orders: ATTACK_TO,
        queued: queued as i8,
        form: -1,
        width: -1,
        disembark: 0,
    }
}

/// **The building types whose minimap press launches a patrol** (item
/// 4302, §36.2): `WorldMap::on_right_up@008c7050` counts the selection's
/// `TypeIndex` `0x1bf` and `0x208` and issues `launch_patrol` for either,
/// the gather point for neither; as indices into the building types.
const PATROL_LAUNCHERS: [usize; 2] = [
    (0x1bf - rondata::load::BASE_BUILDTYPES) as usize,
    (0x208 - rondata::load::BASE_BUILDTYPES) as usize,
];

/// **One turn's package** (item 4302, `docs/CLIENT_INPUT.md` §36): every
/// order the turn's events minted, in the order they were issued, as one
/// package. The original's `issue_*` calls each append their `group` and
/// command to `CommandManager::local_package` (`add_group@0094bb60`,
/// `add_command@0094bae0`), and the single-player arm of
/// `process_turn@0093ef10` writes it once a turn when it holds anything.
/// The turn's orders share its frame and its seat; `None` when none was
/// minted.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the window writes no file; the tests mint turns")
)]
pub fn one_package(orders: impl IntoIterator<Item = Order>) -> Option<Order> {
    let mut out: Option<Order> = None;
    for (frame, play, cmds) in orders {
        match &mut out {
            None => out = Some((frame, play, cmds)),
            Some(o) => {
                assert_eq!((o.0, o.1), (frame, play), "one turn, one frame, one seat");
                o.2.extend(cmds);
            }
        }
    }
    out
}

/// **The placement's ghost** ([`Input::ghost`], item 4695): the armed
/// type, the site's centre as the build would place it, its footprint's
/// four corners on the ground, whether the site is clear there, and
/// `blocked_site`'s verdict when it is not (item 5389: the verdict picks
/// the footprint's colour, `docs/CLIENT_INPUT.md` §78.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ghost {
    pub ty: i32,
    pub at: Pos,
    pub corners: [(i32, i32, i32); 4],
    pub clear: bool,
    pub blocked: sim::cities::place::Blocked,
}

/// The session's input state: who issues, and what is selected or chosen.
#[derive(Clone, Debug, Default)]
pub struct Input {
    /// The issuing slot.
    pub player: u8,
    /// The selection, in the order it was made.
    pub selection: Vec<ObjId>,
    /// Whether the selection is a building.
    pub building: bool,
    /// The building chosen to place, by `TypeIndex`.
    pub placing: Option<i32>,
    /// The cursor's pixel, the window's last `CursorMoved`: where the
    /// placement's ghost is drawn ([`Input::ghost`], item 4695).
    pub hover: Option<(i32, i32)>,
    /// The citizen's panel (item 4339, §32.7): `None` is `STANDARD_OPTIONS`,
    /// the page buttons; `Some(k)` is `BUILD_OPTIONS` at `mode_data` `k`,
    /// page `k`'s buildings. A new selection returns it to `None`, as
    /// `SelectGroup::clear` and `update_info` reach `Options::reset`.
    pub page: Option<i32>,
    /// The chat entry line, open with what it holds, or closed (item 4250).
    pub line: Option<String>,
    /// Whether the slot's own pause stands (item 4252): the turn control's
    /// bit, as the layer last set it. While it stands the window steps no
    /// frame, and every order is minted on the frame it stopped on.
    pub paused: bool,
    /// The craft whose button was pressed and whose target the next left
    /// press picks (`Options::selecting_spot`, item 4264).
    pub casting: Option<i32>,
    /// The last group this session sent (item 4267).
    pub sent: Sent,
    /// The city building whose name the entry line edits, while the
    /// rename popup is open (item 4268); `None` while the line is chat's.
    pub renaming: Option<i16>,
    /// Whether the garrison button was pressed and the next left press
    /// picks the building (`Options::selecting_spot` with
    /// `OPTION_GARRISON`, item 4273).
    pub garrisoning: bool,
    /// The pick a standard-panel button armed (item 4349, §32.10):
    /// `OPTION_MOVE_TO`, `OPTION_ATTACK_TO` or `OPTION_REPAIR`, whose spot
    /// the next left press names (`Options::selecting_spot`). Item 4845:
    /// also the bar's gather cell, `OPTION_GATHER`.
    pub picking: Option<i32>,
    /// `Console::placing_gather_points` (item 4845): the gather pick's
    /// `add_to_end`. `Options::do_gather@0071cf20` clears it as it arms
    /// the pick, and `picked_spot`'s `OPTION_GATHER` arm sets it to
    /// whether ctrl or shift was held, so a pick that stands writes the
    /// next point after this one.
    pub placing_gather_points: bool,
    /// `Console::drag_form` and `drag_form_mod` (item 4349, §32.10): written
    /// only by a main-view right press (`Console::down@007cd8f0` with
    /// `param_3` 1, the selection's `get_form`, at least 0, and
    /// `get_form_mod_option`), and read by the Move pick's ground arm.
    /// `None` is `Console::clear@007cbc50`'s (0, −1), which
    /// `Game::init_console` runs.
    pub drag_form: Option<(i8, i8)>,
    /// The left presses that cycled `drag_form` since the right press
    /// (item 5418, §82): `Console::down@007cd8f0`'s `(drag_form + 1) % 5`
    /// each, applied by [`Input::press_form`] at the release.
    pub form_presses: u32,
    /// A left press during the right drag that did not cycle (item 5418,
    /// §82): `Console::down` left `dragging` 3, so
    /// `Console::on_right_up@007cd3c0`'s `dragging != 2` refuses the
    /// release, a press or a drag, whatever it would have minted.
    pub right_spoiled: bool,
    /// Whether the open entry line is the console's (item 4283): its
    /// Return runs a console word instead of sending a chat.
    pub console: bool,
    /// Whether the menu is open (item 4696, §40): Escape with nothing
    /// selected opens it, as `KEYMAP_OPTION_MENU` does, and so does F10,
    /// that entry's own key (item 5298); Escape again closes it.
    pub menu: bool,
    /// Whether ctrl Q's question stands (`KEYMAP_OPTION_QUIT`, item 5298,
    /// `docs/PLAY.md` P6): Enter leaves the game, Escape stays.
    pub quitting: bool,
    /// The player's profile prefs the frame-0 `leader_options` is made of
    /// (item 4289, `docs/CLIENT_INPUT.md` §26.1): the fresh profile's, and
    /// no control changes them (DECISIONS 136 §4).
    pub prefs: rondata::prefs::Prefs,
    /// **Each unit piece's bounding volumes** (item 5345,
    /// `docs/CLIENT_INPUT.md` §60), the window's copy of
    /// `crate::world::World::volumes`: what a left press scores a figure
    /// against ([`figure_score`]). Empty until the window sets it, and a
    /// figure whose piece has no sphere here is picked by its anchor.
    pub volumes: std::sync::Arc<std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>>,
    /// **Each building piece's bounding volumes** (item 5349,
    /// `docs/CLIENT_INPUT.md` §62, [`crate::world::World::build_volumes`]):
    /// what a left press scores a finished building against. Empty until
    /// the window sets it.
    pub build_volumes:
        std::sync::Arc<std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>>,
    /// Each building's [`BuildKey`] on the frame a press is read on,
    /// [`Input::set_buildings`]: a building with none is picked by its
    /// anchor (ours, §62.3).
    pub buildings: std::collections::BTreeMap<ObjId, BuildKey>,
    /// **The display reveal** (item 5437, `docs/CLIENT_INPUT.md` §88.4):
    /// `gamec->semaphore & 0x42`, which every pool lane's `StartReveal=1`
    /// sets and under which the window draws no fog (`World::fog` `None`).
    /// While it holds, `Console::find_target_daemon@007c5930` admits an
    /// object the seat does not see ([`Input::find_target`]).
    pub reveal: bool,
    /// The panel's roster (item 4290, `docs/CLIENT_INPUT.md` §32): what
    /// each building type's panel trains and researches and what the
    /// citizen's build pages offer. Empty until the window sets it from
    /// the install ([`Roster::new`]).
    pub roster: std::sync::Arc<Roster>,
    /// The modifiers held (item 4293, `docs/CLIENT_INPUT.md` §33), as the
    /// window last saw them.
    pub mods: Mods,
    /// The selection's hilite index (item 5369, [`crate::hilite`]).
    pub hilite: crate::hilite::Hilite,
    /// The unit a press selected under it ([`Input::press_select`]'s
    /// pick), until the window clears it for the next event: what the
    /// window's double click keys on (ours, `docs/PLAY.md` P10), never a
    /// selection a press on the panel left standing.
    pub picked: Option<ObjId>,
    /// **The select group's `who` byte** (item 5446, `docs/CLIENT_INPUT.md`
    /// §91.2, §93): `SelectGroup +0x4a`, which `Group::add` sets to the
    /// slot of the object it last added and `Group::clear` sets 0. A left
    /// press's walk reads it as the selection before the press left it:
    /// once a best exists, a later candidate is scored only when its slot
    /// is this byte ([`Input::press_select`]).
    pub group_who: u8,
}

/// **The panel's roster** (item 4290, `docs/CLIENT_INPUT.md` §32): the
/// buttons the original's panels offer, read from the type tables with
/// the panels' static predicates, so [`Roster::trains`] offers every type
/// its building may ever queue. [`Roster::offered`] runs the leader's
/// (items 4315, 4321 and 4323), and the HUD draws it when the window
/// hands it the sim (item 4334).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roster {
    /// Per building type (an index into the building types), the
    /// `TypeIndex`es its panel trains or researches, in `TypeIndex` order:
    /// every `t` for which `BuildTypeData::queue_here(b, t)` holds, within
    /// the two loops `BuildOut::make_options@00629ed0` runs it in (the
    /// units `0x32..0x192`, the technologies `BASE_AGETYPES..0x275`).
    pub trains: Vec<Vec<i32>>,
    /// The citizen's build pages (`UnitOut::make_options@00615fc0`'s
    /// `BUILD_OPTIONS` loop over `BASE_BUILDTYPES..=0x21e`), by their
    /// static predicates: `preq[0]` and `preq[1]` not disabled, and the
    /// line's base (no `FROM`) or a type with `BUILD_FLAGS & 4`. The page
    /// (`+0x14`), the leader's masks and `type_avail` are not read.
    pub builds: Vec<i32>,
    /// **The citizen's page loop's candidates** (item 4337,
    /// `docs/CLIENT_INPUT.md` §32.6): each building `TypeIndex` over
    /// `BASE_BUILDTYPES..=0x21e` whose `preq[0]` and `preq[1]` are not
    /// disabled, its `cat` (the page: `E` 0, `M` 1, `W` 2) and whether its
    /// `obj_masks` carries `0x4000000`. [`Roster::build_pages`] runs the
    /// leader's predicates over them.
    pub pages: Vec<(i32, i32, bool)>,
    /// The technologies `BuildOut::make_options@00629ed0`'s research loop
    /// runs over (`BASE_AGETYPES..0x275`, item 4323): each one's
    /// `TypeIndex`, tree id and `show[2]` (`SHOW0`, `SHOW1`).
    pub techs: Vec<(i32, usize, [sim::tech::Preq; 2])>,
    /// The Library's tree id: `make_options` adds every age and epoch
    /// (`0x220..0x243`) a Library's panel has not offered, greyed.
    pub library: Option<usize>,
}

/// `LIBRARY` (`enums/TypeIndex.txt` of the export), whose panel the
/// research loop's tail fills with the ages and the epochs.
const LIBRARY: i32 = 0x1b3;
/// `BASE_FINALTYPES`, the end of the Library's tail.
const BASE_FINALTYPES: i32 = 0x243;
/// The end of the research loop (the spells start at `0x275`).
const END_TECHTYPES: i32 = 0x275;
/// `TypeData::is_gov_type@004706a0`: `0x26e < type < 0x275`.
const GOV_TYPES: std::ops::Range<i32> = 0x26f..0x275;

/// The `TypeIndex`es `BuildOut::make_options@00629ed0`'s train loop names
/// (`enums/TypeIndex.txt` of the export).
const MILITIA: i32 = 0x42;
const RIFLEMAN: i32 = 0x64;
const INFANTRY: i32 = 0x66;
const MECHINFANTRY: i32 = 0x68;
const MACHINEGUN: i32 = 0x7b;
const BOMBARDSHIP: i32 = 0x15a;
const DREADNOUGHT: i32 = 0x15c;
const AIRCRAFTCARRIER: i32 = 0x15f;

/// `OPTION_TRAIN` and `OPTION_RESEARCH` (`OptionIndex`, the export's
/// `enums/`), the two kinds of button the panel's loops add.
pub const OPTION_TRAIN: i32 = 47;
pub const OPTION_RESEARCH: i32 = 48;
/// `OPTION_BUILD`, the citizen's first build page: what `UnitOut::make_options@00615fc0`
/// adds a page's buildings under (`mode_data`, 0), and, with type −1, the
/// standard panel's button that opens it (item 4339, §32.7).
pub const OPTION_BUILD: i32 = 0;
/// `OPTION_BUILD_MILITARY` and `OPTION_BUILD_WONDER`: the second and third
/// pages, as [`OPTION_BUILD`] the first (`mode_data` 1 and 2).
pub const OPTION_BUILD_MILITARY: i32 = 1;
pub const OPTION_BUILD_WONDER: i32 = 2;
/// The page's own buttons (item 4339, §32.7), as the page loop adds them
/// after its buildings: `OPTION_BACK` at grid (2, 3), `OPTION_NEXT` at
/// (3, 3) and `OPTION_CANCEL` at (4, 3) (`panels.py --citizens`' rows; the
/// values are the TSV's, not the add order).
pub const OPTION_NEXT: i32 = 65;
pub const OPTION_BACK: i32 = 66;
pub const OPTION_CANCEL: i32 = 67;
/// **The standard panel's other adds** (item 4346, `docs/CLIENT_INPUT.md`
/// §32.9), the PDB's `OptionType` (`LF_ENUMERATE`): what
/// `UnitOut::make_options@00615fc0` adds a citizen beside its page buttons.
pub const OPTION_REPAIR: i32 = 3;
pub const OPTION_SPELL: i32 = 4;
pub const OPTION_MOVE_TO: i32 = 9;
/// `OPTION_GATHER`, the rally point: the bar's cell (3, 3) for a city
/// (item 4845), which arms a pick ([`Event::Pick`]).
pub use crate::frame::slots::OPTION_GATHER;
pub const OPTION_ATTACK_TO: i32 = 10;
pub const OPTION_TRANSPORT: i32 = 14;
pub const OPTION_HALT: i32 = 25;
pub const OPTION_GARRISON: i32 = 26;
pub const OPTION_ALARM_PEASANT: i32 = 27;
pub const OPTION_AUTO_EXPLORE: i32 = 33;
/// `OPTION_ATTACK_GROUND` (item 5417, `docs/CLIENT_INPUT.md` §80.8): B's
/// option, entries 159 (a unit selection) and 330 (the Missile Silo's).
pub const OPTION_ATTACK_GROUND: i32 = 34;
/// The Missile Silo's `TypeIndex` (`0x208`), entry 330's kind and the type
/// `picked_spot`'s silo arm counts.
pub const MISSILE_SILO: i32 = 0x208;
/// `KEYMAP_OPTION_ATTACK_GROUND` and `KEYMAP_OPTION_SILO_GROUND`, B on units
/// and on the Missile Silo, both option 34 (§80.8).
pub const ATTACK_GROUND_ENTRIES: [usize; 2] = [159, 330];
/// B, the key of [`ATTACK_GROUND_ENTRIES`] (0x42): the one the reach reads
/// and `play::keys::answered` counts (item 5427, §84.3).
pub const ATTACK_GROUND_KEY: char = 'b';
/// A, entry 160's key (0x41; item 5427, §84.3).
pub const AIRSTRIKE_KEY: char = 'a';
/// F, entry 156's key (0x46, `OPTION_FORWARD`; item 5427, §84.3).
pub const FORWARD_KEY: char = 'f';
/// V, entry 392's key (0x56, `OPTION_REPAIR`, kind 0x32; item 5433,
/// `docs/CLIENT_INPUT.md` §88.2).
pub const REPAIR_KEY: char = 'v';
/// Y, the key of entries 162, 165 and 324 (0x59, `OPTION_RETURN` and
/// `OPTION_RECALL`; item 5442, `docs/CLIENT_INPUT.md` §90.4).
pub const RECALL_KEY: char = 'y';
/// E, the key of entries 166 and 325 (0x45, `OPTION_REPEAT`; item 5442,
/// §90.4).
pub const REPEAT_KEY: char = 'e';
/// **The Airport** (`TypeIndex` `0x1bf`): the kind of entries 324 and 325
/// (`OPTION_AIRBASE_RECALL`, `_REPEAT`; item 5442, §90.1).
pub const AIRPORT: i32 = 0x1bf;
/// **The mask `Options::set_air_repeat@0071c740` writes on a group of
/// units** (item 5442, §90.2): `unitmask(0x200000, 1)`,
/// `UnitData::has_repeat_air`'s bit.
pub const AIR_REPEAT_MASK: i32 = 0x20_0000;
/// **The mask it writes on a group of buildings** (§90.2):
/// `GroupOut::issue_buildmask@00708820(0x80)`, `buildmask(0x80, 1)`.
pub const AIRBASE_REPEAT_MASK: i32 = 0x80;
/// `KEYMAP_OPTION_RETURN`, plain Y, kind −5, option 45 (item 5442,
/// `docs/CLIENT_INPUT.md` §90): a unit selection whose air units less its
/// helicopters are not zero. With 165 it was the spell walk's yield list
/// (item 5372, §73.1) until this build answered both ahead of the rows.
pub const RETURN_ENTRY: usize = 162;
/// `KEYMAP_OPTION_CARRIER_RECALL`, plain Y on the Aircraft Carrier (351),
/// option 46 (§90).
pub const CARRIER_RECALL_ENTRY: usize = 165;
/// `KEYMAP_OPTION_CARRIER_REPEAT`, plain E on the Carrier, option 44 (§90).
pub const CARRIER_REPEAT_ENTRY: usize = 166;
/// `KEYMAP_OPTION_AIRBASE_RECALL`, plain Y on the Airport (`0x1bf`),
/// option 46 (§90).
pub const AIRBASE_RECALL_ENTRY: usize = 324;
/// `KEYMAP_OPTION_AIRBASE_REPEAT`, plain E on the Airport, option 44
/// (§90).
pub const AIRBASE_REPEAT_ENTRY: usize = 325;
/// **The entries [`Input::air_key`] answers** (item 5442,
/// §90.4), with their keys: Y (0x59) and E (0x45).
#[cfg(test)]
pub const AIR_KEY_ENTRIES: [(usize, i32); 5] = [
    (RETURN_ENTRY, 0x59),
    (CARRIER_RECALL_ENTRY, 0x59),
    (CARRIER_REPEAT_ENTRY, 0x45),
    (AIRBASE_RECALL_ENTRY, 0x59),
    (AIRBASE_REPEAT_ENTRY, 0x45),
];
/// `OPTION_AIRSTRIKE` (item 5421, `docs/CLIENT_INPUT.md` §80.9): A's
/// option on a group of planes, entries 160 (plain A, kind −5) and 163
/// (ctrl A, the Aircraft Carrier's, not built).
pub const OPTION_AIRSTRIKE: i32 = 36;

/// **A citizen's standard panel** (item 4346, §32.9): `UnitOut::make_options
/// @00615fc0` in `STANDARD_OPTIONS` mode for unit `u` of slot `who`, each
/// add `(event, button)` in the add order. The page buttons (item 4339);
/// `OPTION_REPAIR`; `OPTION_ALARM_PEASANT`, the unit not inside a carrier;
/// an `OPTION_SPELL` for each craft the unit offers
/// ([`sim::observe::UnitScene::crafts`]), typed with the craft; then
/// `OPTION_GARRISON`, `OPTION_HALT`, `OPTION_TRANSPORT` greyed while the
/// leader's transport level (`leader_flags` `0x100` gives 3, `0x200` 2,
/// `0x400` 1) is under the unit's `transport_type`, `OPTION_MOVE_TO`,
/// `OPTION_ATTACK_TO` and `OPTION_AUTO_EXPLORE`. The predicates of those
/// last six are a citizen's on every held packet (a land unit, not a plane,
/// with an attack, the profile's `prefs & 2` clear) and are not built for
/// another unit. `OPTION_REPAIR`, `OPTION_MOVE_TO`, `OPTION_ATTACK_TO` arm
/// a pick, [`Event::Pick`] (item 4349); `OPTION_TRANSPORT` writes
/// `set_transport`: [`Event::Transport`] (item 4357).
fn standard_panel(sim: &sim::Sim, scene: &Scene, u: usize) -> Vec<(Event, Button)> {
    let unit = &sim.units[u];
    let typeless = |option, disable| Button {
        ty: -1,
        option,
        disable,
    };
    let mut out: Vec<(Event, Button)> = (0..pages_of(sim))
        .map(|o| (Event::Page(o), typeless(o, 0)))
        .collect();
    out.push((Event::Pick(OPTION_REPAIR), typeless(OPTION_REPAIR, 0)));
    out.push((Event::Alarm, typeless(OPTION_ALARM_PEASANT, 0)));
    let id = ObjId {
        who: unit.owner,
        o: unit.index,
    };
    if let Some(s) = scene.units.iter().find(|s| s.id == id) {
        out.extend(s.crafts.iter().map(|c| {
            let b = Button {
                ty: c.t,
                option: OPTION_SPELL,
                disable: 0,
            };
            (Event::Spell(c.t), b)
        }));
    }
    out.push((Event::Garrison, typeless(OPTION_GARRISON, 0)));
    out.push((Event::Halt, typeless(OPTION_HALT, 0)));
    let low = sim.transport_level(unit.owner) < sim.unit_transport_type(u);
    out.push((Event::Transport, typeless(OPTION_TRANSPORT, i32::from(low))));
    out.push((Event::Pick(OPTION_MOVE_TO), typeless(OPTION_MOVE_TO, 0)));
    out.push((Event::Pick(OPTION_ATTACK_TO), typeless(OPTION_ATTACK_TO, 0)));
    out.push((Event::AutoExplore, typeless(OPTION_AUTO_EXPLORE, 0)));
    out
}

/// **The cell of a standard add** (item 4887, `docs/RENDERER.md` §6.28):
/// the grid `UnitOut::make_options@00615fc0` passes `Options::add` for
/// each of [`standard_panel`]'s typeless adds. `OPTION_REPAIR` stands at
/// `~(semaphore[2] >> 1) & 1 | 2`: (3, 1), or (2, 1) in a game of two
/// pages, where no `OPTION_BUILD_WONDER` takes it. `None` for an option
/// the standard arm does not add typeless: a spell's column comes off the
/// spell's own table entry ([`crate::frame::slots::spell_adds`], item
/// 4911).
pub(crate) fn standard_cell(option: i32, conquest: bool) -> Option<(i32, i32)> {
    Some(match option {
        OPTION_BUILD => (0, 1),
        OPTION_BUILD_MILITARY => (1, 1),
        OPTION_BUILD_WONDER => (2, 1),
        OPTION_REPAIR => (if conquest { 2 } else { 3 }, 1),
        OPTION_ALARM_PEASANT => (4, 0),
        OPTION_GARRISON => (1, 3),
        OPTION_HALT => (0, 3),
        OPTION_TRANSPORT => (1, 2),
        OPTION_MOVE_TO => (0, 0),
        OPTION_ATTACK_TO => (1, 0),
        OPTION_AUTO_EXPLORE => (0, 2),
        _ => return None,
    })
}

/// **The event a standard add's cell sends** (item 4887): the one
/// [`standard_panel`] pairs its button with, for a typeless option it
/// adds. `None` for any other.
pub(crate) fn standard_event(option: i32) -> Option<Event> {
    Some(match option {
        OPTION_BUILD..=OPTION_BUILD_WONDER => Event::Page(option),
        OPTION_REPAIR | OPTION_MOVE_TO | OPTION_ATTACK_TO => Event::Pick(option),
        OPTION_ALARM_PEASANT => Event::Alarm,
        OPTION_GARRISON => Event::Garrison,
        OPTION_HALT => Event::Halt,
        OPTION_TRANSPORT => Event::Transport,
        OPTION_AUTO_EXPLORE => Event::AutoExplore,
        _ => return None,
    })
}

/// **Unit `id` as one of `who`'s living citizens** (item 4887): its index
/// in `sim.units`, as [`Input::citizen`] finds one in a selection.
pub(crate) fn citizen_of(sim: &sim::Sim, who: sim::Player, id: ObjId) -> Option<usize> {
    if id.who != who {
        return None;
    }
    sim.units.iter().position(|u| {
        u.alive()
            && u.owner == who
            && u.index == id.o
            && u.ty
                .is_some_and(|t| CITIZENS.contains(&(t as i32 + rondata::load::BASE_UNITTYPES)))
    })
}

/// **Any other land unit's standard cells** (item 4901,
/// `docs/RENDERER.md` §6.28): `UnitOut::make_options@00615fc0` in
/// `STANDARD_OPTIONS` mode for unit `u`, one of `who`'s, alive, on land
/// and no citizen, each typeless add with the cell the export passes
/// `Options::add`, in the add order:
/// - `OPTION_GARRISON` (1, 3): the type's `unit_flags & 0x1800`
///   ([`sim::units::garrison::UnitTraits::fortify`]), or its trained-at
///   building (`+0x40`) a Barracks, a Stable or a Siege Factory by
///   `is`;
/// - `OPTION_HALT` (0, 3), any unit not of the air;
/// - `OPTION_TRANSPORT` (1, 2), where `ObjectData::is_cargo@00653600`
///   holds (on the map, a land unit), greyed under the leader's level as
///   the citizen's ([`standard_panel`]);
/// - `OPTION_MOVE_TO` (0, 0); `OPTION_ATTACK_TO` (1, 0) under the type's
///   attack (`+0x1e8`);
/// - `OPTION_AUTO_EXPLORE` (0, 2), unless the type is a caravan (type
///   vtable `+0x130`, `unit_flags2 & 8`).
///
/// The profile's `prefs & 2` is clear (the fresh profile's), so its arms
/// (DISBAND, PATROL, FORM, STANCE, GUARD, ADVANCE, ATTACK_GROUND) add
/// nothing. A spell's add is [`crate::frame::slots::spell_adds`]' (item
/// 4911).
/// Not built, and empty: a unit of the sea or the air, one carrying
/// others (`num_inside`), an aircraft carrier's `REPEAT`/`RECALL`, and the
/// type's `+0x1e4 & 0x8000000`, which returns before any add (unread).
/// Checked against the original's adds on every held packet
/// (`panels.py --units`, `HUD_UNIT_CELLS`).
pub(crate) fn other_unit_adds(
    sim: &sim::Sim,
    who: sim::Player,
    id: ObjId,
) -> Vec<(Button, (i32, i32))> {
    use sim::cities::build::{Ident, is};
    if id.who != who {
        return Vec::new();
    }
    let Some(u) = sim
        .units
        .iter()
        .position(|u| u.alive() && u.owner == who && u.index == id.o)
    else {
        return Vec::new();
    };
    let unit = &sim.units[u];
    let Some(t) = unit.ty else {
        return Vec::new();
    };
    if CITIZENS.contains(&(t as i32 + rondata::load::BASE_UNITTYPES)) {
        return Vec::new();
    }
    let ut = &sim.tables.unit_types[t];
    if !matches!(ut.kind.domain, sim::territory::attrition::Domain::Land) {
        return Vec::new();
    }
    let typeless = |option, disable| Button {
        ty: -1,
        option,
        disable,
    };
    let types = &sim.tables.build_types;
    let trained = ut.garrison.trained_at.is_some_and(|w| {
        [Ident::Barracks, Ident::Stable, Ident::SiegeFactory]
            .into_iter()
            .any(|i| is(types, w, i))
    });
    let mut out = Vec::new();
    if ut.garrison.fortify || trained {
        out.push((typeless(OPTION_GARRISON, 0), (1, 3)));
    }
    out.push((typeless(OPTION_HALT, 0), (0, 3)));
    if unit.on_map {
        let low = sim.transport_level(who) < sim.unit_transport_type(u);
        out.push((typeless(OPTION_TRANSPORT, i32::from(low)), (1, 2)));
    }
    out.push((typeless(OPTION_MOVE_TO, 0), (0, 0)));
    let me = sim::combat::Obj::Unit(u);
    if sim.profile(me).attack != 0 {
        out.push((typeless(OPTION_ATTACK_TO, 0), (1, 0)));
    }
    if !ut.cols.flag2(sim::ai::ai_load::uflags2::FLAG2_CARAVAN) {
        out.push((typeless(OPTION_AUTO_EXPLORE, 0), (0, 2)));
    }
    out
}

/// **A citizen's standard adds with no scene** (item 4887): [`standard_panel`]
/// for unit `u`, the crafts' spells aside (a scene's alone).
pub(crate) fn standard_adds(sim: &sim::Sim, u: usize) -> Vec<(Event, Button)> {
    standard_panel(sim, &Scene::default(), u)
}

/// Whether `sim`'s game turns two pages, not three ([`pages_of`]).
pub(crate) fn two_pages(sim: &sim::Sim) -> bool {
    pages_of(sim) == 2
}

/// `GroupData::can_transport@0070b5b0` (item 4357, `docs/CLIENT_INPUT.md`
/// §32.12): each member that is active and on the map, or a plane
/// (`UnitData::is_plane`, vslot `+0xc0`), must `UnitData::can_transport`
/// (`docs/TRANSPORT.md` §3.2: the bit `0x800000` unvetoed, or the type's
/// `unit_flags & 0x10`); a member that cannot answers 0 at once, and a
/// group with no such member answers 0. The `buildings` arm answers 0
/// before the walk; the press never reaches it.
pub fn group_can_transport(sim: &sim::Sim, members: &[usize]) -> bool {
    let mut any = false;
    for &u in members {
        let unit = &sim.units[u];
        if (unit.alive() && unit.on_map) || sim.is_plane(u) {
            if !sim.unit_can_transport(u) {
                return false;
            }
            any = true;
        }
    }
    any
}

/// The `TypeIndex`es `UnitOut::make_options@00615fc0`'s page loop names
/// (`enums/TypeIndex.txt` of the export): `VILLAGE`, the City line whose
/// types `at_city_limit` greys; `FORBIDDENCITY`, exempt; the wonders,
/// `BASE_WONDERTYPES..=SPACEPROGRAM` (`BuildTypeData::already_built`'s
/// range, and `is_wonder_type`'s).
const VILLAGE: i32 = 0x19e;
const FORBIDDENCITY: i32 = 0x213;
const WONDERS: std::ops::RangeInclusive<i32> = 0x20e..=0x21e;
/// `PEASANTS` and `PEASANTSKOREAN`: the citizens `make_options` offers the
/// build pages to.
const CITIZENS: [i32; 2] = [0x32, 0x33];

/// **The pages a citizen turns through** (item 4339, §32.7): three, or two
/// in a game whose `semaphore[2] & 2` is set (a Conquer-the-World or
/// scenario game, [`sim::ai::Lobby::conquest`]), where `make_options`
/// adds no `OPTION_BUILD_WONDER` and `Options::exec`'s `OPTION_NEXT` and
/// `OPTION_BACK` turn modulo `~(semaphore[2] >> 1) & 1 | 2`.
fn pages_of(sim: &sim::Sim) -> i32 {
    if sim.ai.lobby.conquest { 2 } else { 3 }
}

/// **One press of a typeless page button** (items 4339, 4343, §32.7,
/// §32.8): the page `Options::exec@007188c0` leaves a citizen's panel on,
/// `None` for `STANDARD_OPTIONS`, from `page` with `n` pages. Cases 0 to 2
/// open their page (under two pages, `OPTION_BUILD_WONDER` opens nothing);
/// 0x41 turns forward modulo `n`, 0x42 back with the wrap, both on a page
/// only; 0x43 returns a page to the standard panel. Every arm is run on
/// packets by `panels.py --turns` (`PAGE_TURNS_RUN`).
fn turn(option: i32, page: Option<i32>, n: i32) -> Option<i32> {
    match (option, page) {
        (OPTION_BUILD..=OPTION_BUILD_WONDER, _) if option < n => Some(option),
        (OPTION_NEXT, Some(k)) => Some((k + 1) % n),
        (OPTION_BACK, Some(k)) => Some(if k < 1 { n - 1 } else { k - 1 }),
        (OPTION_CANCEL, Some(_)) => None,
        (_, page) => page,
    }
}

/// **A panel button** (item 4326, `docs/CLIENT_INPUT.md` §32.4): what
/// `Options::add@0072c290` takes of one of `make_options`' train and
/// research adds, the grid aside: the type, the option and `disable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Button {
    pub ty: i32,
    pub option: i32,
    pub disable: i32,
}

impl Roster {
    /// **The panel through the leader's predicates** (items 4315 and 4321,
    /// `docs/CLIENT_INPUT.md` §32.4): building type `building`'s roster for
    /// slot `who` on `sim`'s state. An unfinished building (`active`
    /// false) offers nothing: both loops stand inside `make_options`'
    /// `is_active` block. `BuildOut::make_options@00629ed0`'s train loop
    /// over the units `0x32..0x192`, in its order:
    ///
    /// 1. `obj_masks & 0x4000000` (a patriot or hero) is never offered;
    /// 2. a unit whose line's predecessor (`+0x3c`, the type's `FROM`,
    ///    through `get_graft` when the tribe cannot have it) fails
    ///    `LeaderData::check_predecessor` is not offered, unless the unit
    ///    carries `unit_flags & 0x200` and the leader `has_preq` it;
    /// 3. a Bombard Ship's line short of the Dreadnought, once the
    ///    Aircraft Carrier is `type_avail`, is not offered; a Machine Gun's
    ///    line only while the leader owns the Rifleman, the Infantry or the
    ///    Mechanized Infantry (each through its graft);
    /// 4. `BuildData::can_make@0062db10`'s value, which for a unit on a
    ///    finished building is `type_avail(t, 1)`: 0 offers a greyed research button under `type_eligible(t, 1)`
    ///    and the age gate (`get_age` at most the leader's `ages + 1`, or
    ///    the type `is` the Militia), unless the unit is not `unit_flags &
    ///    0x80` without a `FROM` and is being researched; 2 offers research
    ///    unless `researching`; 4 offers training unless `unit_flags &
    ///    0x8000`.
    ///
    /// Then the technologies, [`Roster::researched`] (item 4323). Each
    /// button carries its option and `disable` (item 4326): `can_make` 0
    /// greys (`disable` 2), as `OPTION_TRAIN` for a unit `unit_flags &
    /// 0x80` without a `FROM` and `OPTION_RESEARCH` otherwise; 2 is
    /// `OPTION_RESEARCH` and 4 `OPTION_TRAIN`, both `disable` 0 on a
    /// building `is_neutralized` (vtable `+0x180`, `Build`'s answering 0)
    /// leaves clear. The HUD draws it ([`Input::panel`], item 4334).
    pub fn offered(&self, sim: &sim::Sim, who: usize, building: i32, active: bool) -> Vec<Button> {
        use rondata::load::{BASE_BUILDTYPES, BASE_UNITTYPES};
        let all = self
            .trains
            .get((building - BASE_BUILDTYPES) as usize)
            .cloned()
            .unwrap_or_default();
        let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
        // Both loops stand inside `make_options`' `is_active` block: an
        // unfinished building offers neither.
        if !active {
            return Vec::new();
        }
        let Some(p) = sim.tech.get(who) else {
            return all
                .into_iter()
                .map(|ty| Button {
                    ty,
                    option: OPTION_TRAIN,
                    disable: 0,
                })
                .collect();
        };
        // A unit's `TypeIndex` to its record and its tree id.
        let unit = |ti: i32| {
            let u = sim
                .tables
                .unit_types
                .get(usize::try_from(ti - BASE_UNITTYPES).ok()?)?;
            Some((u, u.tree?))
        };
        let id = |ti: i32| unit(ti).map(|(_, t)| t);
        let owns = |ti: i32| tree.get_graft(setup, p, id(ti)).is_some_and(|x| p.tech[x]);
        let button = |ty: i32, option: i32, disable: i32| {
            Some(Button {
                ty,
                option,
                disable,
            })
        };
        let mut out: Vec<Button> = all
            .into_iter()
            .filter_map(|ti| {
                if !(BASE_UNITTYPES..BASE_BUILDTYPES).contains(&ti) {
                    return None;
                }
                let (u, t) = unit(ti)?;
                let flags = u.cols.unit_flags;
                if u.combat.obj_masks & 0x400_0000 != 0 {
                    return None;
                }
                if !(flags & 0x200 != 0 && tree.has_preq(setup, p, t))
                    && !tree.check_predecessor(
                        setup,
                        p,
                        tree.get_graft(setup, p, tree.types[t].from),
                    )
                {
                    return None;
                }
                let is = |x: i32| id(x).is_some_and(|x| tree.is(t, x, false));
                if is(BOMBARDSHIP)
                    && !is(DREADNOUGHT)
                    && id(AIRCRAFTCARRIER).is_some_and(|c| sim.type_avail(who as _, c) != 0)
                {
                    return None;
                }
                if is(MACHINEGUN) && !(owns(RIFLEMAN) || owns(INFANTRY) || owns(MECHINFANTRY)) {
                    return None;
                }
                match sim.type_avail(who as _, t) {
                    0 => {
                        if tree.type_eligible(setup, p, t, true) == 0 {
                            return None;
                        }
                        let free = flags & 0x80 != 0 && tree.types[t].from.is_none();
                        if !free && sim.researching(who as _, t) {
                            return None;
                        }
                        if !(tree.age_in(setup, t) <= p.ages + 1 || is(MILITIA)) {
                            return None;
                        }
                        // `OPTION_RESEARCH - free`, greyed with 2.
                        button(ti, OPTION_RESEARCH - i32::from(free), 2)
                    }
                    2 => {
                        if sim.researching(who as _, t) {
                            return None;
                        }
                        button(ti, OPTION_RESEARCH, 0)
                    }
                    _ => {
                        if flags & 0x8000 != 0 {
                            return None;
                        }
                        button(ti, OPTION_TRAIN, 0)
                    }
                }
            })
            .collect();
        if let Some(b) = sim
            .tables
            .build_types
            .get((building - BASE_BUILDTYPES) as usize)
            .and_then(|b| b.tree)
        {
            out.extend(
                self.researched(sim, who, b)
                    .into_iter()
                    .map(|(ty, disable, _)| Button {
                        ty,
                        option: OPTION_RESEARCH,
                        disable,
                    }),
            );
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// **The citizen's build pages** (item 4337, `docs/CLIENT_INPUT.md`
    /// §32.6): what `UnitOut::make_options@00615fc0` adds in
    /// `BUILD_OPTIONS` mode for slot `who`, its three pages (`mode_data`
    /// 0, 1, 2, each button's option) at once. The loop reads only the
    /// citizen's slot. For each of [`Roster::pages`], in order:
    ///
    /// 1. a type with a `FROM` is offered only with `obj_masks &
    ///    0x4000000`, or with `BUILD_FLAGS & 4` and `type_avail(t, 1)` 4;
    /// 2. a type the leader's `obs_flags` marks, or whose `obs` (`+0x4c`)
    ///    the leader `has_tech`, is not;
    /// 3. a wonder `already_built` is not;
    /// 4. a type that `is(VILLAGE)`, not `is(FORBIDDENCITY)` nor the
    ///    Forbidden City itself, is greyed `at_city_limit`;
    /// 5. its page: `cat` 0 or 1 on page `cat` unless a wonder; `cat` 2
    ///    on page 2, a wonder only with no site of it placed
    ///    (`get_queued`);
    /// 6. `disable` 1 when `type_avail(t, 1)` is under 4 or the limit greys
    ///    it, else 0.
    pub fn build_pages(&self, sim: &sim::Sim, who: usize) -> Vec<Button> {
        use rondata::load::BASE_BUILDTYPES;
        let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
        let Some(p) = sim.tech.get(who) else {
            return Vec::new();
        };
        let rec = |ti: i32| usize::try_from(ti - BASE_BUILDTYPES).ok();
        let id = |ti: i32| sim.tables.build_types.get(rec(ti)?)?.tree;
        let (village, forbidden) = (id(VILLAGE), id(FORBIDDENCITY));
        let at_limit = sim.at_city_limit(who as sim::Player);
        let line = &tree.roles.wonder_line;
        let mut out = Vec::new();
        for &(ti, cat, hero) in &self.pages {
            let (Some(r), Some(t)) = (rec(ti), id(ti)) else {
                continue;
            };
            let bt = &sim.tables.build_types[r];
            let avail = sim.type_avail(who as sim::Player, t);
            if bt.from.is_some()
                && !hero
                && !(bt.has(sim::cities::build::flags::UPGRADES) && avail >= 4)
            {
                continue;
            }
            if p.obs[t] || tree.has_tech_p(setup, p, tree.types[t].obs) {
                continue;
            }
            let wonder = WONDERS.contains(&ti);
            let built = line
                .iter()
                .position(|&w| w == t)
                .is_some_and(|k| sim.cities.wonders_built & (1 << k) != 0);
            if wonder && built {
                continue;
            }
            let limited = village.is_some_and(|v| tree.is(t, v, false))
                && !forbidden.is_some_and(|f| tree.is(t, f, false))
                && ti != FORBIDDENCITY
                && at_limit;
            let on_page = match cat {
                0 | 1 => !wonder,
                2 => !wonder || sim.num_sites_of(who as sim::Player, r) == 0,
                _ => false,
            };
            if !on_page {
                continue;
            }
            out.push(Button {
                ty: ti,
                option: cat,
                disable: i32::from(avail < 4 || limited),
            });
        }
        out.sort_unstable();
        out
    }

    /// **The research loop** (item 4323, `docs/CLIENT_INPUT.md` §32.4):
    /// the technologies `BuildOut::make_options@00629ed0` offers on
    /// building `b` (a tree id) for slot `who`, its three passes over
    /// `BASE_AGETYPES..0x275` taken as one set (the passes order the
    /// buttons and grey them; each type reaching the add is added in
    /// exactly one). For each technology `t`:
    ///
    /// 1. held (`has_tech`) and queued here: offered only for a
    ///    government (`is_gov_type`, greyed);
    /// 2. else `researching` anywhere: not offered;
    /// 3. else, with `avail = type_avail(t, 1)`: not queued here, it is
    ///    offered only through the building's `upgrade` (`+0x44`, through
    ///    its graft) queueing it, and at `avail` 0 only with `show[0]` or
    ///    `show[1]` held;
    /// 4. `avail` under 2 asks `show[0]` or `show[1]` held, or
    ///    `BuildData::show_later_tech@0062d920` to depth 5, and of a
    ///    government `type_eligible(t, 1)`.
    ///
    /// Then a Library (`is(LIBRARY)`) adds every age and epoch
    /// (`0x220..0x243`) not yet on its panel, greyed.
    ///
    /// Each with its `disable` (item 4326): the arms gather flags, the
    /// `upgrade` arm 5 (and 8 at `avail` 1), the `avail < 2` arm 3, and a
    /// button is clear (0) only with no flag set, a type queued here at
    /// `avail` 2 or more; the governments and the Library's tail are 1.
    ///
    /// Each with its pass (item 4926), the order the adds reach
    /// `Options::add`: the loop runs its body three times (`local_c` 0, 1,
    /// 2), and a type is added on the pass its flags name: 0 with none
    /// (and a held government, which every pass adds and the first keeps),
    /// 1 with the `upgrade` arm's alone, 2 with the `avail < 2` arm's (bit
    /// 2); the Library's tail is 3. Within a pass, by type.
    pub fn researched(&self, sim: &sim::Sim, who: usize, b: usize) -> Vec<(i32, i32, u8)> {
        let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
        let Some(p) = sim.tech.get(who) else {
            return Vec::new();
        };
        let has = |q: sim::tech::Preq| tree.has_tech_p(setup, p, q);
        let up = tree.get_graft(setup, p, tree.types[b].upgrade);
        let mut out = Vec::new();
        for &(ti, t, show) in &self.techs {
            if tree.has_tech(setup, p, t) && tree.queue_here(b, t) {
                if GOV_TYPES.contains(&ti) {
                    out.push((ti, 1, 0));
                }
                continue;
            }
            if sim.researching(who as _, t) {
                continue;
            }
            let avail = sim.type_avail(who as _, t);
            let shown = has(show[0]) || has(show[1]);
            let here = tree.queue_here(b, t);
            if !here {
                if !up.is_some_and(|u| tree.queue_here(u, t)) {
                    continue;
                }
                if avail == 0 && !shown {
                    continue;
                }
            }
            if avail < 2 {
                if !shown && !self.show_later_tech(sim, p, b, t, 5) {
                    continue;
                }
                if GOV_TYPES.contains(&ti) && tree.type_eligible(setup, p, t, true) == 0 {
                    continue;
                }
            }
            let pass = match (here && avail >= 2, avail < 2) {
                (true, _) => 0,
                (false, false) => 1,
                (false, true) => 2,
            };
            out.push((ti, i32::from(!(here && avail >= 2)), pass));
        }
        // Stable: within a pass the loop's own order, by type.
        out.sort_by_key(|&(_, _, pass)| pass);
        if self.library.is_some_and(|l| tree.is(b, l, false)) {
            for &(ti, ..) in &self.techs {
                if ti < BASE_FINALTYPES && !out.iter().any(|&(x, ..)| x == ti) {
                    out.push((ti, 1, 3));
                }
            }
        }
        out
    }

    /// `BuildData::show_later_tech@0062d920`: technology `t` is shown
    /// ahead of its time on building `b` when the game's ending age
    /// reaches its `AGE` and each prerequisite (`get_preq(i, who)`) is
    /// held, or is itself shown later at `depth − 1` without being queued
    /// here or at the Library. A disabled slot answers no.
    fn show_later_tech(
        &self,
        sim: &sim::Sim,
        p: &sim::tech::PlayerTech,
        b: usize,
        t: usize,
        depth: i32,
    ) -> bool {
        use sim::tech::Preq;
        let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
        if setup.ending < tree.types[t].age {
            return false;
        }
        for i in 0..tree.num_preq(t) {
            match tree.get_preq(setup, Some(p), t, i) {
                Preq::Disabled => return false,
                Preq::None => {}
                Preq::Of(q) => {
                    if tree.has_tech(setup, p, q) {
                        continue;
                    }
                    if tree.queue_here(b, q)
                        || (tree.types[q].where_.is_some() && tree.types[q].where_ == self.library)
                        || depth - 1 < 0
                        || !self.show_later_tech(sim, p, b, q, depth - 1)
                    {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn new(loaded: &rondata::load::Loaded) -> Roster {
        use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES};
        let nb = loaded.build_types.len() as i32;
        let candidates: Vec<(i32, usize)> = (0x32..0x192)
            .chain(BASE_TECHTYPES..0x275)
            .filter_map(|t| Some((t, tree_id(loaded, t)?)))
            .collect();
        let trains = (0..nb)
            .map(|b| {
                let Some(bid) = tree_id(loaded, BASE_BUILDTYPES + b) else {
                    return Vec::new();
                };
                candidates
                    .iter()
                    .filter(|&&(_, t)| loaded.tree.queue_here(bid, t))
                    .map(|&(ti, _)| ti)
                    .collect()
            })
            .collect();
        let builds = (BASE_BUILDTYPES..=0x21e.min(BASE_BUILDTYPES + nb - 1))
            .filter(|&ti| {
                let (Some(t), Some(b)) = (tree_id(loaded, ti), loaded.build_of_type_index(ti))
                else {
                    return false;
                };
                let def = &loaded.tree.types[t];
                let bt = &loaded.build_types[b];
                def.preq[0] != sim::tech::Preq::Disabled
                    && def.preq[1] != sim::tech::Preq::Disabled
                    && (bt.from.is_none() || bt.has(sim::cities::build::flags::UPGRADES))
            })
            .collect();
        let pages = (BASE_BUILDTYPES..=0x21e.min(BASE_BUILDTYPES + nb - 1))
            .filter_map(|ti| {
                let (t, b) = (tree_id(loaded, ti)?, loaded.build_of_type_index(ti)?);
                let def = &loaded.tree.types[t];
                if def.preq[0] == sim::tech::Preq::Disabled
                    || def.preq[1] == sim::tech::Preq::Disabled
                {
                    return None;
                }
                let hero = loaded.build_types[b]
                    .combat
                    .as_ref()
                    .is_some_and(|c| c.obj_masks & 0x400_0000 != 0);
                Some((ti, *loaded.build_cat.get(b)?, hero))
            })
            .collect();
        let techs = (BASE_TECHTYPES..END_TECHTYPES)
            .filter_map(|ti| {
                let t = tree_id(loaded, ti)?;
                let show = *loaded.tech_show.get((ti - BASE_TECHTYPES) as usize)?;
                Some((ti, t, show))
            })
            .collect();
        let library = tree_id(loaded, LIBRARY);
        Roster {
            trains,
            builds,
            pages,
            techs,
            library,
        }
    }

    /// The building types (indices) whose panel queues `ti`.
    #[cfg_attr(not(test), expect(dead_code, reason = "the census reads it"))]
    pub fn trained_at(&self, ti: i32) -> Vec<usize> {
        (0..self.trains.len())
            .filter(|&b| self.trains[b].contains(&ti))
            .collect()
    }
}

/// The tree id a `TypeIndex` names: the inverse of
/// `rondata::load::Loaded::type_index`.
fn tree_id(loaded: &rondata::load::Loaded, ti: i32) -> Option<usize> {
    use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
    let (g, u) = (loaded.good_tree.len(), loaded.unit_tree.len());
    let b = u + loaded.build_tree.len();
    let id = if ti >= BASE_TECHTYPES {
        usize::try_from(ti - BASE_TECHTYPES).ok().map(|i| g + b + i)
    } else if ti >= BASE_BUILDTYPES {
        usize::try_from(ti - BASE_BUILDTYPES)
            .ok()
            .map(|i| g + u + i)
    } else {
        usize::try_from(ti - BASE_UNITTYPES).ok().map(|i| g + i)
    }?;
    (id < loaded.tree.types.len() && loaded.type_index(id) == ti).then_some(id)
}

/// **The last group sent** (item 4267, `docs/CLIENT_INPUT.md` §20):
/// `CommandPackage`'s `last_who_sent`, `last_objects_sent` and
/// `last_uids_sent`, which `init_class@0094c440` sets to −1 and no objects
/// when a game starts. `CommandPackage::add_group@0094bb60` writes a group
/// whose `who`, objects and their uids (`ObjectData +0x30`) all equal these
/// as a count of zero, and any other group in full, keeping it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub who: i8,
    /// Each object and its uid, in the group's order.
    pub objects: Vec<(i16, u16)>,
}

impl Default for Sent {
    fn default() -> Sent {
        Sent {
            who: -1,
            objects: Vec::new(),
        }
    }
}

impl Sent {
    /// `add_group`'s write: the `group` for `who`'s `objects`, as no
    /// objects when it repeats the last one sent.
    pub fn add_group(&mut self, who: i8, objects: Vec<(i16, u16)>) -> Command {
        if who == self.who && objects == self.objects {
            return Command::Group {
                who,
                objects: Vec::new(),
            };
        }
        let list = objects.iter().map(|&(o, _)| o).collect();
        (self.who, self.objects) = (who, objects);
        Command::Group { who, objects: list }
    }
}

/// An object's uid as the scene holds it; `u16::MAX` for one it does not
/// (ours: `add_group` drops a dead object, and the layer writes it).
fn uid_of(scene: &sim::observe::Scene, id: ObjId) -> u16 {
    scene
        .units
        .iter()
        .find(|u| u.id == id)
        .map(|u| u.uid)
        .or_else(|| scene.buildings.iter().find(|b| b.id == id).map(|b| b.uid))
        .unwrap_or(u16::MAX)
}

/// **The selection's craft** (item 4264, `docs/CLIENT_INPUT.md` §18): the
/// craft `t` as a unit of the selection offers it, `None` when no member
/// does — the layer's stand-in for `GroupData::get_spellcaster` and
/// `get_valid_spellcaster`, which `do_spell` asks before it issues.
pub fn selection_craft(
    scene: &sim::observe::Scene,
    selection: &[ObjId],
    t: i32,
) -> Option<sim::observe::Craft> {
    selection.iter().find_map(|id| {
        let u = scene.units.iter().find(|u| u.id == *id)?;
        u.crafts.iter().copied().find(|c| c.t == t)
    })
}

impl Input {
    pub fn new(player: u8) -> Input {
        Input {
            player,
            ..Input::default()
        }
    }

    /// **Whether a left press during the right drag cycles the formation**
    /// (item 5418, `docs/CLIENT_INPUT.md` §82):
    /// `Console::is_dragging_formation@007c62c0`, asked by
    /// `Console::down@007cd8f0` only with `dragging` exactly 2. The
    /// profile's `prefs & 0x400` clear, a selection of units (the group's
    /// `buildings` byte `+0x49` 0, its count nonzero, `can_activate`), and
    /// the drag past the slop (`clicking` 0) or the pointer showing −1
    /// (`cursors.cursor`). The editor's test is not ours.
    pub fn cycles_form(&self, dragged: bool, cursor: i32) -> bool {
        self.prefs.prefs & 0x400 == 0
            && !self.selection.is_empty()
            && !self.building
            && (dragged || cursor == crate::cursor::MAIN)
    }

    /// **The formation the right release mints** (item 5418, §82): the
    /// right press's `drag_form`/`drag_form_mod` ([`View::formation`]),
    /// the form cycled `(drag_form + 1) % 5` once for each left press
    /// that cycled it; the width is kept. The count is spent, and the
    /// pair is `drag_form`, which the Move pick's ground arm reads after.
    fn press_form(&mut self, view: &View) -> (i8, i8) {
        let (mut form, width) = view.formation(&self.selection);
        for _ in 0..std::mem::take(&mut self.form_presses) {
            form = (form + 1) % 5;
        }
        self.drag_form = Some((form, width));
        (form, width)
    }

    /// **The selection the bar lays cells for** (item 4887): the
    /// selection, or none while a citizen's build page is open, whose
    /// cells are not built (its rows stand in the roster).
    pub fn bar_selection(&self) -> &[ObjId] {
        if self.page.is_some() {
            &[]
        } else {
            &self.selection
        }
    }

    /// **The build page the bar lays as cells** (item 5392): the open
    /// page, for a unit selection holding one of the slot's own citizens,
    /// the selection [`Input::panel`] offers the pages to.
    pub fn bar_page(&self, sim: &sim::Sim) -> Option<i32> {
        self.page
            .filter(|_| !self.building && self.line.is_none() && self.citizen(sim).is_some())
    }

    /// The first of the slot's own live citizens in the selection, by its
    /// index in the walk's units: the selection a citizen's panel is made
    /// for (item 4337).
    pub(crate) fn citizen(&self, sim: &sim::Sim) -> Option<usize> {
        self.selection
            .iter()
            .find_map(|&id| citizen_of(sim, self.player, id))
    }

    /// **The placement's ghost** (item 4695, `docs/CLIENT_INPUT.md` §39):
    /// while a build is armed, the armed type's footprint at the ground
    /// point under the cursor, moved as `Group::action_build` moves the
    /// site it places ([`sim::Sim::snap_center_placed`]), and whether
    /// [`sim::Sim::blocked_site`] clears it there. `None` with nothing
    /// armed, no cursor, no walk, a pixel off the ground or a type that is
    /// no building record.
    pub fn ghost(&self, view: &View) -> Option<Ghost> {
        let ty = self.placing?;
        let sim = view.sim?;
        let (x, y) = self.hover?;
        let rec = usize::try_from(ty - rondata::load::BASE_BUILDTYPES).ok()?;
        let bt = sim.tables.build_types.get(rec)?;
        let at = ground_at(view, x, y)?;
        let at = sim.snap_center_placed(rec, at, Some(self.player));
        let blocked = sim.blocked_site(Some(self.player), rec, at, None);
        let clear = blocked == sim::cities::place::Blocked::Clear;
        let (hx, hy) = (bt.x_size * TILE / 2, bt.y_size * TILE / 2);
        let z = view.ground_z(at.x, at.y);
        Some(Ghost {
            ty,
            at,
            corners: [
                (at.x - hx, at.y - hy, z),
                (at.x + hx, at.y - hy, z),
                (at.x + hx, at.y + hy, z),
                (at.x - hx, at.y + hy, z),
            ],
            clear,
            blocked,
        })
    }

    /// **Whether a build of `ty` may be armed** (item 4695,
    /// `docs/CLIENT_INPUT.md` §39): a [`BUILD_KEYS`] key or a
    /// [`Event::Place`] is a press of a button on the citizen's build
    /// pages, so with the walk it arms only what [`Input::panel`] offers —
    /// a selection holding one of the slot's citizens, and `ty` on
    /// [`Roster::build_pages`] with `disable` 0. Without the walk (the
    /// scripts' views) every unit selection arms, as before.
    fn may_place(&self, ty: i32, sim: Option<&sim::Sim>) -> bool {
        let Some(sim) = sim else {
            return true;
        };
        // A roster read from no install (the scripts' default) has no
        // pages to ask: the citizen alone is asked.
        self.citizen(sim).is_some()
            && (self.roster.pages.is_empty()
                || self
                    .roster
                    .build_pages(sim, usize::from(self.player))
                    .iter()
                    .any(|b| b.ty == ty && b.disable == 0))
    }

    /// **The panel's buttons for the selection** (item 4290,
    /// `docs/CLIENT_INPUT.md` §32), each its event, its option and its
    /// `disable`: a [`Event::Train`] for a building selection and a
    /// [`Event::Place`] for units. A building selected, the panel of the
    /// first of the slot's own buildings in it: with `sim`, the original's
    /// ([`Roster::offered`] on the building's state, item 4334), and
    /// without, the static roster, every type a clear `OPTION_TRAIN`.
    /// Units selected: with `sim` and one of the slot's citizens among
    /// them, the original's three build pages at once ([`Roster::build_pages`],
    /// item 4337), else nothing; without `sim`, the static pages, clear,
    /// for any unit selection, as [`BUILD_KEYS`] does.
    pub fn panel(&self, scene: &Scene, sim: Option<&sim::Sim>) -> Vec<(Event, Button)> {
        if self.selection.is_empty() || self.line.is_some() || self.foreign() {
            return Vec::new();
        }
        let clear = |ty, option| Button {
            ty,
            option,
            disable: 0,
        };
        if !self.building {
            let Some(sim) = sim else {
                return self
                    .roster
                    .builds
                    .iter()
                    .map(|&t| (Event::Place(t), clear(t, OPTION_BUILD)))
                    .collect();
            };
            // With the walk (item 4337): the original's three pages, for a
            // selection holding one of the slot's own citizens.
            let Some(citizen) = self.citizen(sim) else {
                return Vec::new();
            };
            // One page at a time (item 4339): the standard arm's page
            // buttons, or page `k`'s buildings and its three buttons.
            let page = |option| Button {
                ty: -1,
                option,
                disable: 0,
            };
            // The standard panel whole (item 4346): the page buttons and
            // the citizen's other adds.
            let Some(k) = self.page else {
                return standard_panel(sim, scene, citizen);
            };
            let mut out: Vec<(Event, Button)> = self
                .roster
                .build_pages(sim, usize::from(self.player))
                .into_iter()
                .filter(|x| x.option == k)
                .map(|x| (Event::Place(x.ty), x))
                .collect();
            out.extend(
                [OPTION_BACK, OPTION_NEXT, OPTION_CANCEL].map(|o| (Event::Page(o), page(o))),
            );
            return out;
        }
        let Some(b) = self.selection.iter().find_map(|id| {
            scene
                .buildings
                .iter()
                .find(|b| b.id == *id && b.owner == self.player && b.ty.is_some())
        }) else {
            return Vec::new();
        };
        let ty = b.ty.unwrap_or_default();
        match sim {
            Some(sim) => self
                .roster
                .offered(
                    sim,
                    usize::from(self.player),
                    ty as i32 + rondata::load::BASE_BUILDTYPES,
                    b.active,
                )
                .into_iter()
                .map(|x| (Event::Train(x.ty), x))
                .collect(),
            None => self
                .roster
                .trains
                .get(ty)
                .map(|r| {
                    r.iter()
                        .map(|&t| (Event::Train(t), clear(t, OPTION_TRAIN)))
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    /// **The frame-0 order** (item 4289, `docs/CLIENT_INPUT.md` §26.1): no
    /// button issues it. `Game::run@00584590`'s `LeaderOptionOut::update`
    /// issues `MiscAccess::my_leader_option` once, at the game's start,
    /// after `LeaderOption::synch_with_prefs` has read the profile; the
    /// order's `who` is `MiscAccess::console->who`, the human player's
    /// `who`. That is not always the package's `play` ([`Input::player`]):
    /// the 2017 sample's human is `who` 3 on play 0, and every lobby of
    /// ours is `who` 0 on play 0.
    pub fn leader_options(&self, who: u8) -> Command {
        self.prefs.issue_leader_option(i32::from(who))
    }

    /// The `group` the selection makes, as `add_group` writes it: no
    /// objects when it repeats the last group sent ([`Sent`]).
    fn group(&mut self, scene: &sim::observe::Scene) -> Command {
        let objects = self
            .selection
            .iter()
            .map(|&id| (id.o, uid_of(scene, id)))
            .collect();
        self.sent.add_group(self.player as i8, objects)
    }

    /// **Each building's [`BuildKey`]** (item 5349, §62.1), from the pieces
    /// the draw resolves: its piece while it is active, its foundation's
    /// slot while it is not. A building with neither keeps none.
    pub fn set_buildings(&mut self, placed: &[render::draw::PlacedBuilding]) {
        self.buildings = placed
            .iter()
            .filter_map(|b| {
                let key = if b.active {
                    BuildKey::Piece((b.piece >= 0).then_some(b.piece)?)
                } else {
                    BuildKey::Construction(b.foundation?.slot)
                };
                Some((ObjId { who: b.who, o: b.o }, key))
            })
            .collect();
    }

    /// **The walks of a left press** (item 5446, §93): the scored pick
    /// [`Input::press_select`] takes before its anchor fallback. `reveal`
    /// admits every object, as `find_target` does under [`Input::reveal`];
    /// `owner` keeps the owner condition. The press takes `(false, true)`:
    /// the reveal, built and measured, loses 167 pixels (§93.3).
    fn walk_pick(
        &self,
        view: &View,
        x: i32,
        y: i32,
        reveal: bool,
        owner: bool,
    ) -> Option<(ObjId, bool)> {
        let units = &view.scene.units;
        let key = |id: ObjId| {
            self.buildings.get(&id).copied().filter(|k| match k {
                BuildKey::Piece(p) => self.build_volumes.get(p).is_some_and(|v| !v.is_empty()),
                BuildKey::Construction(slot) => construction_box(*slot).is_some(),
            })
        };
        // The gate (§93.1): its own, a seen object, or any under `reveal`.
        let admit = |who: u8, seen: bool| who == self.player || seen || reveal;
        view.sight(x, y).and_then(|s| {
            // The walks (§93.2): the buildings in the render tree's order
            // (`x + y`, `ObjectsOut::sort_all@00657320`; a tie to the lower
            // id, ours), then the units by row, `y` then `x` then the lower
            // id (ours: the drawn list follows the screen's tile list,
            // which is not read).
            let mut builds: Vec<_> = view
                .scene
                .buildings
                .iter()
                .filter(|b| admit(b.id.who, b.seen))
                .collect();
            builds.sort_by_key(|b| (b.pos.x + b.pos.y, b.id));
            let scored_builds = builds.into_iter().map(|b| {
                let d = key(b.id)
                    .and_then(|k| building_score(view, &s, b, k, &self.build_volumes, x, y));
                (d, b.id, true)
            });
            let mut us: Vec<_> = units.iter().filter(|u| admit(u.id.who, u.seen)).collect();
            us.sort_by_key(|u| (u.pos.y, u.pos.x, u.id));
            let scored_units = us.into_iter().map(|u| {
                (
                    unit_score(view, &s, u, &self.volumes, x, y).flatten(),
                    u.id,
                    false,
                )
            });
            // The owner condition (§91.2): once a best exists, a later
            // candidate counts only when its slot is the group's `who`
            // byte, and then only when its score is strictly less.
            let mut best: Option<(f64, ObjId, bool)> = None;
            for (d, id, b) in scored_builds.chain(scored_units) {
                let Some(d) = d else { continue };
                match best {
                    Some((least, ..)) if (owner && id.who != self.group_who) || d >= least => {}
                    _ => best = Some((d, id, b)),
                }
            }
            best.map(|(_, id, b)| (id, b))
        })
    }

    /// **A left press's selection** (`Console::on_left_up@007cde90`'s
    /// click into `Console::left_click@007c3bc0`, §1, §60, §62): of any
    /// slot's units the issuing slot sees (§69, `UnitData::is_seen`, the
    /// scene's `seen`) whose figures declare a volume
    /// ([`Input::volumes`]) and its buildings that have a [`BuildKey`], the
    /// one whose [`unit_score`] or [`building_score`] along the pixel's line
    /// of sight is least, in one world-unit comparison; failing one, of its
    /// objects that declare none, the object whose anchor is nearest the
    /// pixel within [`PICK_RADIUS`] (ours, §62.3); or none, which clears it.
    fn press_select(&mut self, view: &View, x: i32, y: i32) {
        let units = &view.scene.units;
        let key = |id: ObjId| {
            self.buildings.get(&id).copied().filter(|k| match k {
                BuildKey::Piece(p) => self.build_volumes.get(p).is_some_and(|v| !v.is_empty()),
                BuildKey::Construction(slot) => construction_box(*slot).is_some(),
            })
        };
        let figure = self.walk_pick(view, x, y, false, true);
        let anchored = |id: ObjId, b: bool| {
            if b {
                key(id).is_none()
            } else {
                !units.iter().any(|u| u.id == id && scored(u, &self.volumes))
            }
        };
        let hit = figure.or_else(|| {
            view.anchors(self.player)
                .filter(|&(id, b, _)| anchored(id, b))
                .map(|(id, b, (ax, ay))| {
                    let d = i64::from(ax - x).pow(2) + i64::from(ay - y).pow(2);
                    (d, id, b)
                })
                .filter(|(d, ..)| *d <= i64::from(PICK_RADIUS).pow(2))
                .min_by_key(|(d, id, _)| (*d, *id))
                .map(|(_, id, b)| (id, b))
        });
        match hit {
            Some((id, b)) => {
                self.selection = vec![id];
                self.building = b;
                self.group_who = id.who;
            }
            None => {
                self.selection.clear();
                self.group_who = 0;
            }
        }
        self.picked = hit.filter(|&(_, b)| !b).map(|(id, _)| id);
        self.page = None;
    }

    /// **`Console::find_first_target@007c5870` and `find_second_target
    /// @007c57b0`** (item 5429, `docs/CLIENT_INPUT.md` §86), the trader's
    /// two searches: `find_target_daemon@007c5930` with
    /// `SEARCH_NON_ENEMY` and flags `0x802` along the pixel's line of
    /// sight. The `±5` px box both build is only ever read for its centre,
    /// the pixel. Of the buildings the viewer sees whose slot
    /// `Search::valid_search(7)` admits for `who` (its own, or one not at
    /// war with it) and whose `is_trade` answers (flag `0x800`,
    /// `WallData::is_trade@006424e0`: `is(VILLAGE)`, the scene's
    /// `village`), and that are not `except` (the second's
    /// `FILTER_NOT_ME`), the one whose [`building_score`] is least, as the
    /// left click scores it (§62); failing one, of those that have no
    /// [`BuildKey`], the anchor nearest the pixel within [`PICK_RADIUS`]
    /// (ours, §62.3). A tie goes to the lower id (ours: the daemon keeps
    /// the first met, slots from `who`'s on).
    pub fn trade_pick(
        &self,
        view: &View,
        who: u8,
        x: i32,
        y: i32,
        except: Option<ObjId>,
    ) -> Option<ObjId> {
        let enemies = view
            .scene
            .leaders
            .iter()
            .find(|l| l.who == who)
            .map_or(&[][..], |l| &l.enemies[..]);
        let key = |id: ObjId| {
            self.buildings.get(&id).copied().filter(|k| match k {
                BuildKey::Piece(p) => self.build_volumes.get(p).is_some_and(|v| !v.is_empty()),
                BuildKey::Construction(slot) => construction_box(*slot).is_some(),
            })
        };
        let candidates = || {
            view.scene.buildings.iter().filter(move |b| {
                b.seen
                    && (b.village || TRADE_SEARCH_FLAGS & 0x800 == 0)
                    && Some(b.id) != except
                    && (b.owner == who || !enemies.contains(&b.owner))
            })
        };
        let scored = view.sight(x, y).and_then(|s| {
            candidates()
                .filter_map(|b| {
                    let d = building_score(view, &s, b, key(b.id)?, &self.build_volumes, x, y)?;
                    Some((d, b.id))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
                .map(|(_, id)| id)
        });
        scored.or_else(|| {
            candidates()
                .filter(|b| key(b.id).is_none())
                .filter_map(|b| {
                    let (ax, ay) = view.pixel(b.pos.x, b.pos.y, b.z);
                    let d = i64::from(ax - x).pow(2) + i64::from(ay - y).pow(2);
                    (d <= i64::from(PICK_RADIUS).pow(2)).then_some((d, b.id))
                })
                .min_by_key(|&(d, id)| (d, id))
                .map(|(_, id)| id)
        })
    }

    /// **`Console::find_target@007cba20` into `find_target_daemon
    /// @007c5930`** (item 5437, `docs/CLIENT_INPUT.md` §88.4), from the
    /// seat's slot, along the pixel's line of sight. The `±5` px box is
    /// read only for its centre, the pixel.
    ///
    /// - **The classes**: units, then, with `flags` bit 1, buildings (bit 0
    ///   set starts them at the units). Within a class, the slots from the
    ///   seat's own on (`(who + k) & 7`), each in index order.
    /// - **The slot**: `admit(slot)` is `Search::valid_search@0067daa0`
    ///   for the search the caller names.
    /// - **The gate**: an object on the map (vslot `+0xbc`, the scene's
    ///   units) that the seat sees (vslot `+0x48`, `is_seen`, the scene's
    ///   `seen`; its own always), unless [`Input::reveal`] holds
    ///   (`semaphore & 0x42`), which admits every object.
    /// - **The score**: a unit's [`unit_score`] (`UnitOut::distance_to
    ///   _bounding_volume`, halved `0.5, 0.5`), a building's
    ///   [`building_score`]; the least wins, and a tie keeps the first met
    ///   (`fVar12 < local_28`).
    ///
    /// Failing a score, of the admitted objects that declare no volume, the
    /// anchor nearest the pixel within [`PICK_RADIUS`] (ours, §62.3).
    pub fn find_target(
        &self,
        view: &View,
        x: i32,
        y: i32,
        flags: u32,
        admit: impl Fn(u8) -> bool,
    ) -> Option<ObjId> {
        let who = self.player;
        let order = |id: ObjId, class: u8| (class, id.who.wrapping_sub(who) & 7, id.o);
        let gate = |id: ObjId, seen: bool| admit(id.who) && (self.reveal || id.who == who || seen);
        let key = |id: ObjId| {
            self.buildings.get(&id).copied().filter(|k| match k {
                BuildKey::Piece(p) => self.build_volumes.get(p).is_some_and(|v| !v.is_empty()),
                BuildKey::Construction(slot) => construction_box(*slot).is_some(),
            })
        };
        let units = || {
            view.scene
                .units
                .iter()
                .filter(move |u| flags & 1 != 0 && gate(u.id, u.seen))
        };
        let builds = || {
            view.scene
                .buildings
                .iter()
                .filter(move |b| flags & 2 != 0 && gate(b.id, b.seen))
        };
        let hit = view.sight(x, y).and_then(|s| {
            let u = units().filter_map(|u| {
                let d = unit_score(view, &s, u, &self.volumes, x, y)??;
                Some((d, order(u.id, 0), u.id))
            });
            let b = builds().filter_map(|b| {
                let d = building_score(view, &s, b, key(b.id)?, &self.build_volumes, x, y)?;
                Some((d, order(b.id, 1), b.id))
            });
            u.chain(b)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
                .map(|(.., id)| id)
        });
        hit.or_else(|| {
            let u = units()
                .filter(|u| !scored(u, &self.volumes))
                .map(|u| (u.id, u.pos, u.z, 0));
            let b = builds()
                .filter(|b| key(b.id).is_none())
                .map(|b| (b.id, b.pos, b.z, 1));
            u.chain(b)
                .filter_map(|(id, p, z, class)| {
                    let (ax, ay) = view.pixel(p.x, p.y, z);
                    let d = i64::from(ax - x).pow(2) + i64::from(ay - y).pow(2);
                    (d <= i64::from(PICK_RADIUS).pow(2)).then_some((d, order(id, class), id))
                })
                .min()
                .map(|(.., id)| id)
        })
    }

    /// **`KeyMap::lookup@007d4780`'s kind −3** (item 5427, §84.1): the
    /// select group has members (`get_num`) and holds no building
    /// (`+0x49` clear). Entries 156 (F) and 157 (ctrl Up) ask it.
    pub fn units_selected(&self) -> bool {
        !self.selection.is_empty() && !self.building
    }

    /// **B's reach, `KeyMap::lookup@007d4780`** (item 5417,
    /// `docs/CLIENT_INPUT.md` §80.8): plain B with no ctrl, alt or shift. On
    /// units, entry 159 (kind −3) is the first mode-0 entry on B, and its
    /// option-34 test asks the select group's `find_leader` member's type
    /// `UnitTypeData::can_attack_ground@0061db20`. On buildings, the typed
    /// entries on B walk in enum order, and 330 is the Missile Silo's
    /// (`count(COUNT_TYPE, get_graft(0x208))`, no leader test); 302, 307
    /// and 320 come before it, the typed walk's. `typed` is the first
    /// typed row the selection holds on B, as the walk found it.
    fn attack_ground_reach(&self, k: char, view: &View, typed: Option<usize>) -> bool {
        if k != ATTACK_GROUND_KEY || self.mods != Mods::default() || self.selection.is_empty() {
            return false;
        }
        if self.building {
            return typed.is_none_or(|e| e > ATTACK_GROUND_ENTRIES[1])
                && holds_type(view.scene, &self.selection, MISSILE_SILO);
        }
        let Some(sim) = view.sim else {
            return false;
        };
        let who = self.selection[0].who;
        let mut g = sim::groups::group::Group::stack(who);
        g.list = self
            .selection
            .iter()
            .filter_map(|id| {
                sim.units
                    .iter()
                    .rposition(|u| u.owner == id.who && u.index == id.o)
            })
            .collect();
        sim.group_find_leader(&g)
            .is_some_and(|u| sim.can_attack_ground(u))
    }

    /// **A's reach, `KeyMap::lookup@007d4780`** (item 5421,
    /// `docs/CLIENT_INPUT.md` §80.9): plain A with no ctrl, alt or shift
    /// on a selection of units. Entry 155 (`OPTION_ATTACK_TO`, kind −6)
    /// comes first and takes a group holding a land or sea unit, else one
    /// holding a helicopter (`0x136`); ours does not build it, and A then
    /// does nothing. Entry 160 (kind −5) takes what is left: a group whose
    /// air units less its helicopters are not zero, which is a group of
    /// planes alone. `GroupData::count` asks every live member, a plane in
    /// its Airport included.
    fn airstrike_reach(&self, k: char, view: &View) -> bool {
        if k != AIRSTRIKE_KEY
            || self.mods != Mods::default()
            || self.building
            || self.selection.is_empty()
        {
            return false;
        }
        let (surface, helicopters, planes) = self.air_counts(view.sim);
        surface == 0 && helicopters == 0 && planes > 0
    }

    /// **The selection's live members as kinds −5 and −6 count them**
    /// (`KeyMap::lookup@007d4780`, `GroupData::count` over every live
    /// member, a plane in its Airport included): `(land or sea,
    /// helicopters, other air units)`. With no walk, none.
    fn air_counts(&self, sim: Option<&sim::Sim>) -> (usize, usize, usize) {
        let Some(sim) = sim else {
            return (0, 0, 0);
        };
        let (mut surface, mut helicopters, mut planes) = (0, 0, 0);
        for id in &self.selection {
            let Some(i) = sim
                .units
                .iter()
                .rposition(|u| u.owner == id.who && u.index == id.o)
                .filter(|&i| sim.units[i].alive())
            else {
                continue;
            };
            let Some(p) = sim.units[i].ty.and_then(|t| sim.tables.unit_types.get(t)) else {
                continue;
            };
            match p.combat.domain {
                sim::territory::attrition::Domain::Air if sim.unit_cycle_is(i, HELICOPTER) => {
                    helicopters += 1;
                }
                sim::territory::attrition::Domain::Air => planes += 1,
                _ => surface += 1,
            }
        }
        (surface, helicopters, planes)
    }

    /// **Y's and E's reach on the air** (item 5442,
    /// `docs/CLIENT_INPUT.md` §90.4), `KeyMap::lookup@007d4780` with no
    /// modifier, as the entry it answers or none:
    ///
    /// - on units, plain Y: 162 (`OPTION_RETURN`, kind −5) where the
    ///   live members' air units less their helicopters are not zero (no
    ///   −6 entry is on Y, so a mixed selection takes it too), else 165
    ///   (`OPTION_CARRIER_RECALL`) where the selection counts a Carrier;
    ///   plain E: 166 (`OPTION_CARRIER_REPEAT`) on a Carrier. The build
    ///   page's mode 1 is walked first ([`Self::page_key`]'s caller).
    /// - on buildings, plain Y: 324 (`OPTION_AIRBASE_RECALL`) on a
    ///   selection holding an Airport, unless the city's 274 comes first;
    ///   plain E: 325 (`_AIRBASE_REPEAT`), unless the city's 276 does.
    ///   The typed rows ahead of 325 on E (185, 292, 313) are the
    ///   caller's, by entry.
    fn air_key(&self, k: char, view: &View) -> Option<usize> {
        if (k != RECALL_KEY && k != REPEAT_KEY)
            || self.mods != Mods::default()
            || self.selection.is_empty()
        {
            return None;
        }
        let recall = k == RECALL_KEY;
        if self.building {
            let held = |ty| holds_type(view.scene, &self.selection, ty);
            if !held(AIRPORT) || held(0x19e) {
                return None;
            }
            return Some(if recall {
                AIRBASE_RECALL_ENTRY
            } else {
                AIRBASE_REPEAT_ENTRY
            });
        }
        if recall && self.air_counts(view.sim).2 > 0 {
            return Some(RETURN_ENTRY);
        }
        self.counts_type(CARRIER, view.scene, view.sim)
            .then_some(if recall {
                CARRIER_RECALL_ENTRY
            } else {
                CARRIER_REPEAT_ENTRY
            })
    }

    /// **`Options::recall_aircraft@0071c670`**, the arm of options 45 and
    /// 46 (item 5442, §90.2), after `Options::exec`'s common block: where
    /// `Group::can_activate(0, −1)` holds (the slot's own selection, with
    /// members), the selection's `group` and `recall`, on units or
    /// buildings alike. The sound is the console's.
    fn arm_recall(&mut self, frame: i32, view: &View) -> Option<Order> {
        self.exec_no_option();
        if self.selection.is_empty()
            || self.line.is_some()
            || self.selection.iter().any(|id| id.who != self.player)
        {
            return None;
        }
        let play = i32::from(self.player);
        Some((frame, play, vec![self.group(view.scene), Command::Recall]))
    }

    /// **`Options::set_air_repeat@0071c740`**, option 44's arm (item
    /// 5442, §90.2), after the common block: where `can_activate(0, −1)`
    /// holds, a group of buildings (`GroupData::buildings`, `+0x49`)
    /// writes its `group` and `buildmask(0x80, 1)`, any other its `group`
    /// and `unitmask(0x200000, 1)`. `set` is the function's own 1. The
    /// sounds and the flash are the console's.
    fn arm_air_repeat(&mut self, frame: i32, view: &View) -> Option<Order> {
        self.exec_no_option();
        if self.selection.is_empty()
            || self.line.is_some()
            || self.selection.iter().any(|id| id.who != self.player)
        {
            return None;
        }
        let cmd = if self.building {
            Command::Buildmask {
                mask: AIRBASE_REPEAT_MASK,
                set: 1,
            }
        } else {
            Command::Unitmask {
                mask: AIR_REPEAT_MASK,
                set: 1,
            }
        };
        let play = i32::from(self.player);
        Some((frame, play, vec![self.group(view.scene), cmd]))
    }

    /// The arm of the entry [`Self::air_key`] answers.
    fn arm_air_key(&mut self, entry: usize, frame: i32, view: &View) -> Option<Order> {
        if entry == CARRIER_REPEAT_ENTRY || entry == AIRBASE_REPEAT_ENTRY {
            self.arm_air_repeat(frame, view)
        } else {
            self.arm_recall(frame, view)
        }
    }

    /// **`Options::do_attack_ground` with `param` 0**, the key's
    /// arm (item 5417, §80.8): `Options::exec`'s common block, then, where
    /// `Group::can_activate(0, −1)` holds (the slot's own selection, with
    /// members), the pick: `selecting_spot` 1 under option 34.
    fn arm_attack_ground(&mut self) {
        self.exec_no_option();
        if !self.selection.is_empty() && self.selection.iter().all(|id| id.who == self.player) {
            self.picking = Some(OPTION_ATTACK_GROUND);
        }
    }

    /// **V's reach** (item 5433, `docs/CLIENT_INPUT.md` §88.2): entry 392,
    /// plain V, kind 0x32 with option 3, which `KeyMap::lookup@007d4780`
    /// answers on `GroupData::count(COUNT_PEASANTS)` alone: a selection
    /// holding a citizen, of any slot (`lookup` asks no owner), with no
    /// modifier. The entries before it on V are the city's, the
    /// University's and 436's (building kinds a unit selection never
    /// counts) and the Spy's and 0x49's spells, which
    /// [`Self::spell_key`] takes first.
    fn repair_reach(&self, k: char, scene: &Scene) -> bool {
        k == REPAIR_KEY
            && self.mods == Mods::default()
            && !self.building
            && scene
                .units
                .iter()
                .any(|u| self.selection.contains(&u.id) && u.spy.peasant)
    }

    /// **`exec_keymap`'s default arm for entry 392** (item 5433, §88.2):
    /// `Options::exec@007188c0`'s common block, then
    /// `Options::do_repair@0071ccb0(0)`: where `Group::can_activate(0, −1)`
    /// holds (the slot's own selection, with members), the selection is
    /// not of buildings and counts `COUNT_PEASANTS`, the pick, option 3.
    fn arm_repair(&mut self, scene: &Scene) {
        self.exec_no_option();
        let own =
            !self.selection.is_empty() && self.selection.iter().all(|id| id.who == self.player);
        let peasant = scene
            .units
            .iter()
            .any(|u| self.selection.contains(&u.id) && u.spy.peasant);
        if own && !self.building && peasant {
            self.picking = Some(OPTION_REPAIR);
        }
    }

    /// **`Options::do_airstrike@0071cb00` with `param` 0**, A's arm (item
    /// 5421, §80.9): `Options::exec`'s common block, then, where
    /// `Group::can_activate(0, −1)` holds (the slot's own selection, with
    /// members), the pick: `selecting_spot` 1 under option 36.
    fn arm_airstrike(&mut self) {
        self.exec_no_option();
        if !self.selection.is_empty() && self.selection.iter().all(|id| id.who == self.player) {
            self.picking = Some(OPTION_AIRSTRIKE);
        }
    }

    /// **`Options::picked_spot@00721c40`'s `OPTION_ATTACK_GROUND` arm**
    /// (item 5417, `docs/CLIENT_INPUT.md` §80.8), at the release's point.
    ///
    /// - The head's `Group::can_activate(1, −1)`: the slot's own
    ///   selection with a member alive on the map or of the air
    ///   ([`sim::Sim::unit_is_air`]); else nothing, and the pick stands.
    /// - `WorldData::is_valid@0043f360`: the point inside `tile_xs ·
    ///   0xc0` by `tile_ys · 0xc0`; else nothing, and the pick stands.
    /// - `reset`: the pick is spent, shift or not.
    /// - **The silo arm**: when every member is a Missile Silo or a unit
    ///   whose type has `unit_flags & 0x8000000` (`COUNT_TYPE` 0x208 and
    ///   `COUNT_MISSILES`), the point's cell owner, when it is a player
    ///   other than the seat, refuses where it holds
    ///   `MISSILE_DEFENSE_BONUS` ([`sim::Sim::missile_defense_held`]) or
    ///   where the seat is at peace with it.
    /// - **`GroupOut::issue_attack_ground`**: the cell's owner, a
    ///   player other than the group's at peace with it, refuses; else
    ///   command 9, `attack_ground(x, y, queue)` with the minimap's queue
    ///   ([`Self::map_queue`]), behind `CommandPackage::add_group`'s group
    ///   (the members alive, a unit only as its squad's captain).
    fn picked_attack_ground(
        &mut self,
        frame: i32,
        view: &View,
        (x, y): (i32, i32),
    ) -> Option<Order> {
        let sim = view.sim?;
        let who = self.player;
        if self.selection.is_empty() || self.selection.iter().any(|id| id.who != who) {
            return None;
        }
        let unit = |id: &ObjId| {
            sim.units
                .iter()
                .rposition(|u| u.owner == id.who && u.index == id.o)
        };
        let building = |id: &ObjId| {
            sim.buildings
                .iter()
                .rposition(|b| b.owner == id.who && b.index == id.o)
        };
        let activates = self.selection.iter().any(|id| {
            if self.building {
                building(id).is_some_and(|b| sim.buildings[b].alive)
            } else {
                unit(id).is_some_and(|u| {
                    sim.units[u].alive() && (sim.units[u].on_map || sim.unit_is_air(u))
                })
            }
        });
        if !activates {
            return None;
        }
        let at = ground_at(view, x, y)?;
        let (tw, th) = sim.world.tile_dims();
        if at.x < 0 || at.y < 0 || at.x >= tw * 0xc0 || at.y >= th * 0xc0 {
            return None;
        }
        self.picking = None;
        let owner = sim.world.owner_at(at).player().filter(|&o| o != who);
        let silo = self.selection.iter().all(|id| {
            if self.building {
                building(id).is_some_and(|b| {
                    sim.buildings[b]
                        .ty
                        .map(|t| t as i32 + rondata::load::BASE_BUILDTYPES)
                        == Some(MISSILE_SILO)
                })
            } else {
                unit(id).is_some_and(|u| {
                    sim.units[u]
                        .ty
                        .is_some_and(|t| sim.tables.unit_types[t].cols.flag(0x800_0000))
                })
            }
        });
        if silo && owner.is_some_and(|o| sim.missile_defense_held(o)) {
            return None;
        }
        if owner.is_some_and(|o| sim.is_peace(who, o)) {
            return None;
        }
        let kept: Vec<(i16, u16)> = self
            .selection
            .iter()
            .filter(|id| {
                if self.building {
                    building(id).is_none_or(|b| sim.buildings[b].alive)
                } else {
                    unit(id).is_none_or(|u| sim.units[u].alive() && sim.units[u].captain)
                }
            })
            .map(|&id| (id.o, uid_of(view.scene, id)))
            .collect();
        if kept.is_empty() {
            return None;
        }
        let group = self.sent.add_group(who as i8, kept);
        let cmd = Command::AttackGround {
            to_x: at.x,
            to_y: at.y,
            queued: self.map_queue() as i8,
        };
        Some((frame, i32::from(who), vec![group, cmd]))
    }

    /// **`Options::picked_spot@00721c40`'s `OPTION_AIRSTRIKE` arm** (item
    /// 5421, `docs/CLIENT_INPUT.md` §80.9), at the release's point.
    ///
    /// - The head's `Group::can_activate(1, −1)`: the slot's own
    ///   selection with a member alive on the map or of the air
    ///   ([`sim::Sim::unit_is_air`]); else nothing, and the pick stands.
    /// - `reset` unless shift is held; the point to `drag_x2`/`drag_y2`;
    ///   `Console::execute_at_cursor@007c6630(0, 2)`, whose queue is the
    ///   dispatch's ([`Self::dispatch_queue`]). No `is_valid`: a point off
    ///   the map is issued.
    /// - **The plane arm**: a group holding a plane (`count(COUNT_DOMAIN,
    ///   4)`, [`View::has_plane`]) looks with `find_target(SEARCH_ALL, 3,
    ///   FILTER_ALL)` ([`Input::find_target`], item 5437, §88.4). An ally's
    ///   object (the seat's own included, `LeaderData::is_ally`) or an
    ///   enemy's takes `flight(ox, whom, 0, 0, 0, ATTACK)`, but an ally's
    ///   falls to the patrol where the group counts a missile
    ///   (`COUNT_MISSILES`); an object of neither is `tell_no_war`, and
    ///   nothing is issued. No object: `patrol(x, y, queue)`.
    /// - **The ground arm** (any other group, §88.4): first
    ///   `find_target(SEARCH_NON_FRIENDLY, 3, …)`, any slot but the seat's.
    ///   An enemy's object the seat sees (vslot `+0x48`, the scene's
    ///   `seen`) takes `attack(ox, whom, 0, queue)`; one it does not see,
    ///   `S_INVALID_ORDER` and `move_to(x, y, queue, MOVE_TO, drag_form,
    ///   drag_form_mod)`; an object of neither, `tell_no_war`. Else
    ///   `find_target(SEARCH_ALL, 1, …)`, units alone: an ally's takes
    ///   `guard(ox, whom, queue)`, another's `follow`. Else `launch_patrol(x,
    ///   y, queue, 0, 0, 0)`; shift adds only sounds.
    fn picked_airstrike(&mut self, frame: i32, view: &View, (x, y): (i32, i32)) -> Option<Order> {
        let sim = view.sim?;
        let who = self.player;
        if self.selection.is_empty() || self.selection.iter().any(|id| id.who != who) {
            return None;
        }
        let activates = self.selection.iter().any(|id| {
            sim.units
                .iter()
                .rposition(|u| u.owner == id.who && u.index == id.o)
                .is_some_and(|u| {
                    sim.units[u].alive() && (sim.units[u].on_map || sim.unit_is_air(u))
                })
        });
        if !activates {
            return None;
        }
        if !self.mods.shift {
            self.picking = None;
        }
        let queued = self.dispatch_queue();
        let of = |t: ObjId| (i32::from(t.o), i32::from(t.who));
        let cmd = if view.has_plane(&self.selection) {
            let patrol = |at: Pos| Command::Patrol {
                to_x: at.x,
                to_y: at.y,
                queued: queued as i8,
            };
            match self.find_target(view, x, y, UNITS_AND_BUILDINGS, |_| true) {
                None => patrol(ground_at(view, x, y)?),
                Some(t) if sim.is_ally(who, t.who) && self.counts_missile(sim) => {
                    patrol(ground_at(view, x, y)?)
                }
                Some(t) if sim.is_ally(who, t.who) || sim.is_enemy(who, t.who) => {
                    let (ox, whom) = of(t);
                    Command::Flight {
                        ox,
                        whom,
                        shift: 0,
                        ctrl: 0,
                        alt: 0,
                        orders: i32::from(sim::ids::order::ATTACK),
                    }
                }
                Some(_) => return None,
            }
        } else {
            match self.find_target(view, x, y, UNITS_AND_BUILDINGS, |s| s != who) {
                Some(t) if sim.is_enemy(who, t.who) => {
                    let (ox, whom) = of(t);
                    if view.seen(t) {
                        Command::Attack {
                            ox,
                            whom,
                            ignore: 0,
                            queued,
                        }
                    } else {
                        let (form, width) = self.drag_form.unwrap_or((0, -1));
                        move_to(ground_at(view, x, y)?, form, width, queued)
                    }
                }
                Some(t) if !sim.is_ally(who, t.who) => return None,
                _ => match self.find_target(view, x, y, UNITS_ONLY, |_| true) {
                    Some(t) if sim.is_ally(who, t.who) => {
                        let (ox, whom) = of(t);
                        Command::Guard { ox, whom, queued }
                    }
                    Some(t) => {
                        let (ox, whom) = of(t);
                        Command::Follow { ox, whom, queued }
                    }
                    None => {
                        let at = ground_at(view, x, y)?;
                        Command::LaunchPatrol {
                            to_x: at.x,
                            to_y: at.y,
                            queued,
                            shift: 0,
                            ctrl: 0,
                            alt: 0,
                        }
                    }
                },
            }
        };
        Some((frame, i32::from(who), vec![self.group(view.scene), cmd]))
    }

    /// **`GroupData::count(COUNT_MISSILES)`** on the selection (item 5437,
    /// §88.4): a member whose type has `unit_flags & 0x8000000`, as
    /// [`Input::picked_attack_ground`]'s silo arm asks it.
    fn counts_missile(&self, sim: &sim::Sim) -> bool {
        self.selection.iter().any(|id| {
            sim.units
                .iter()
                .rposition(|u| u.owner == id.who && u.index == id.o)
                .is_some_and(|u| {
                    sim.units[u]
                        .ty
                        .is_some_and(|t| sim.tables.unit_types[t].cols.flag(0x800_0000))
                })
        })
    }

    /// **`Options::exec@007188c0`'s arm of `OPTION_ABOUT` and
    /// `OPTION_ADVANCE`** (`case 0x17`, `0x18`; item 5411,
    /// `docs/CLIENT_INPUT.md` §80.6). It returns unless
    /// `Group::can_activate(1, −1)` holds (the slot's own selection, a
    /// member on the map), the selection has members and holds no
    /// building. The point and angle are
    /// [`sim::Sim::group_advance_from`]'s, stepped [`ADVANCE`] or
    /// [`ABOUT`] along the angle (`project`, `sim::ai::army::step_along`).
    /// The copy drops each worker that gathers
    /// ([`sim::Sim::worker_is_gathering`], `Group::kill`); a copy with
    /// members issues `move_to(x, y, queue, 1, angle, ATTACK_TO, −1, −1,
    /// 0)` under [`Self::map_queue`]'s queue. `can_activate` takes a
    /// member alive and on the map or of the air (`count(COUNT_DOMAIN,
    /// 2)`, [`sim::Sim::unit_is_air`]), and the package's group is
    /// `CommandPackage::add_group@0094bb60`'s: the members alive, a unit
    /// only when it heads its squad (`is_captain`). Item 5415, §80.7.
    fn advance(&mut self, frame: i32, back: bool, view: &View) -> Option<Order> {
        // `Options::exec`'s common block (§80.1): the armed spot and
        // placement cleared, whatever the arm does.
        self.exec_no_option();
        let sim = view.sim?;
        if self.building || self.selection.iter().any(|id| id.who != self.player) {
            return None;
        }
        let owner = self.player;
        let index = |id: &ObjId| {
            sim.units
                .iter()
                .rposition(|u| u.owner == owner && u.index == id.o)
        };
        let mut g = sim::groups::group::Group::stack(owner);
        g.list = self.selection.iter().filter_map(index).collect();
        if !g
            .list
            .iter()
            .any(|&u| sim.units[u].alive() && (sim.units[u].on_map || sim.unit_is_air(u)))
        {
            return None;
        }
        let (from, angle) = sim.group_advance_from(&g)?;
        let to = sim::ai::army::step_along(from, angle, if back { ABOUT } else { ADVANCE });
        let kept: Vec<(i16, u16)> = self
            .selection
            .iter()
            .filter(|id| index(id).is_none_or(|u| !sim.worker_is_gathering(u)))
            // `add_group`'s write: alive, and a unit only as its captain.
            .filter(|id| index(id).is_none_or(|u| sim.units[u].alive() && sim.units[u].captain))
            .map(|&id| (id.o, uid_of(view.scene, id)))
            .collect();
        if kept.is_empty() {
            return None;
        }
        let group = self.sent.add_group(self.player as i8, kept);
        let cmd = Command::MoveTo {
            to_x: to.x,
            to_y: to.y,
            set_angle: 1,
            angle: angle.0,
            orders: ATTACK_TO,
            queued: self.map_queue() as i8,
            form: -1,
            width: -1,
            disembark: 0,
        };
        Some((frame, i32::from(self.player), vec![group, cmd]))
    }

    /// **The dispatch's queue** (item 4293, `docs/CLIENT_INPUT.md` §33.1):
    /// `Console::execute_at_cursor@007c6630` sets `QUEUE_NEW` and, with
    /// shift held, `alt ^ 1`: `QUEUE_LAST`, or `QUEUE_FIRST` with alt too.
    /// Alt is read only while the profile's `prefs & 0x400` is clear, as
    /// the fresh profile's is.
    fn dispatch_queue(&self) -> i32 {
        let alt = self.mods.alt && self.prefs.prefs & 0x400 == 0;
        match (self.mods.shift, alt) {
            (false, _) => QUEUE_NEW,
            (true, false) => QUEUE_LAST,
            (true, true) => QUEUE_FIRST,
        }
    }

    /// **The minimap's queue** (§33.1): `WorldMap::on_right_up@008c7050`
    /// sets `QUEUE_LAST` with shift, else `QUEUE_FIRST` with alt, else
    /// `QUEUE_NEW`; `Options::do_formation@007215b0` reads the same.
    fn map_queue(&self) -> i32 {
        if self.mods.shift {
            QUEUE_LAST
        } else if self.mods.alt {
            QUEUE_FIRST
        } else {
            QUEUE_NEW
        }
    }

    /// **The placement's queue, and whether it stays armed** (§33.1):
    /// `Options::picked_spot@00721c40`'s build arm. A wonder
    /// (`TypeData::is_wonder_type`) resets the placement and takes the
    /// minimap's queue. Any other type stays armed with shift or ctrl
    /// held, and then its queue is `QUEUE_FIRST` with ctrl, overruled by
    /// `QUEUE_LAST` with shift; with neither, it resets with the
    /// minimap's queue.
    fn placed_queue(&self, ty: i32) -> (i32, bool) {
        let q = self.map_queue();
        if sim::core::type_index::is_wonder_type(ty) || !(self.mods.shift || self.mods.ctrl) {
            return (q, false);
        }
        let q = if self.mods.shift {
            QUEUE_LAST
        } else {
            QUEUE_FIRST
        };
        (q, true)
    }

    /// **A right press on an object** (item 4179, `docs/CLIENT_INPUT.md` §6):
    /// the command `Console::execute_at_cursor` issues for a selection of
    /// units with no modifier held, or none.
    ///
    /// - another slot's unit or building, with a member that attacks:
    ///   `attack(ox, whom, ignore 0, QUEUE_NEW)` (`GroupOut::issue_attack`);
    /// - another slot's unit, with none (`COUNT_ATTACK` 0, item 4202):
    ///   `follow(ox, whom, QUEUE_NEW)` (`GroupOut::issue_follow`); the layer
    ///   names no ally, so it never draws the arm's `guard` there;
    /// - another slot's building, with none: nothing here, and the press
    ///   falls to the ground (ours: the arms past the follow are not read);
    /// - one of the slot's own units: `guard(ox, whom, QUEUE_NEW)`
    ///   (`GroupOut::issue_guard`; `is_ally` of the slot itself);
    /// - one's own unfinished building: `swarm_around(ox, whom, QUEUE_NEW,
    ///   BUILD_AT)`, citizens sent to help build it;
    /// - one's own finished gather building with room: `gather(ox,
    ///   QUEUE_NEW)`;
    /// - one's own finished building that is damaged, and full or not a
    ///   gather type: `swarm_around(…, REPAIR)`;
    /// - one's own finished building that is undamaged and not a gather
    ///   building with room (the city, a full camp): nothing.
    fn on_object(&self, hit: Hit, attacks: bool) -> Option<Command> {
        let queued = self.dispatch_queue();
        match hit {
            Hit::Enemy { id, .. } if attacks => Some(Command::Attack {
                ox: i32::from(id.o),
                whom: i32::from(id.who),
                ignore: 0,
                queued,
            }),
            Hit::Enemy { id, unit: true } => Some(Command::Follow {
                ox: i32::from(id.o),
                whom: i32::from(id.who),
                queued,
            }),
            Hit::Enemy { unit: false, .. } => None,
            Hit::Friend(id) => Some(Command::Guard {
                ox: i32::from(id.o),
                whom: i32::from(id.who),
                queued,
            }),
            Hit::Own {
                id,
                active,
                damaged,
                room,
            } => {
                let swarm = |orders| Command::SwarmAround {
                    ox: i32::from(id.o),
                    whom: i32::from(id.who),
                    queued,
                    orders,
                };
                if !active {
                    Some(swarm(BUILD_AT))
                } else if room == Some(true) {
                    Some(Command::Gather {
                        ox: i32::from(id.o),
                        queued,
                    })
                } else if damaged {
                    Some(swarm(REPAIR))
                } else {
                    None
                }
            }
        }
    }

    /// **The right press's spy arms** (item 4303, `docs/CLIENT_INPUT.md`
    /// §37): `Console::execute_at_cursor@007c6630`'s Scout-line arm and then
    /// its Spy arm, asked after the attack-move and before §6's arms, each
    /// on another slot's object under the cursor. Each issues
    /// `GroupOut::issue_spell(t, ox, whom, 0, 0)`, the point (0, 0):
    ///
    /// - **the Scout line** (a member `is(SCOUT)`): Counterintelligence on
    ///   a Spy; else, with a member `is(COMMANDO)`, Sabotage on a building,
    ///   Sabotage on a vehicle (`has_objmask(0x200000)`), the Sniper on any
    ///   other unit `is_valid_target` passes;
    /// - **the Spy** (a member `is(SPY)`): Counterintelligence on a Spy; on
    ///   another unit the Informer on a citizen (`is_peasant`), else Bribe
    ///   where `is_valid_target` passes; on a building Bribe when the cell
    ///   under it is the issuer's (`WorldData::get_whose`), else the
    ///   Informer.
    ///
    /// `None` when neither arm takes the object, and the dispatch goes on.
    /// `Some` of the commands when one does, which is empty when it
    /// refused: an arm that has taken the object sets the dispatch's flag
    /// (`local_34`), issued or not, and the dispatch returns. The Scout
    /// line's issue falls through to the Spy arm, so a selection holding
    /// both writes both, the second `group` the repeat (§20).
    fn spy_arms(&mut self, scene: &Scene, hit: Hit) -> Option<Vec<Command>> {
        use sim::ids::spell::{BRIBE, COUNTERINTEL, INFORMER, SABOTAGE, SNIPER};
        let Hit::Enemy { id, unit } = hit else {
            return None;
        };
        let (scout, commando, spy) = scene
            .units
            .iter()
            .filter(|u| self.selection.contains(&u.id))
            .fold((false, false, false), |(a, b, c), u| {
                (a || u.spy.scout_line, b || u.spy.commando, c || u.spy.spy)
            });
        let marks = if unit {
            scene.units.iter().find(|u| u.id == id)?.spy
        } else {
            scene.buildings.iter().find(|b| b.id == id)?.spy
        };
        let (mut taken, mut crafts) = (false, Vec::new());
        if scout && (marks.spy || commando) {
            taken = true;
            crafts.extend(if marks.spy {
                Some(COUNTERINTEL)
            } else if !unit || marks.vehicle {
                Some(SABOTAGE)
            } else {
                marks.sniper.then_some(SNIPER)
            });
        }
        if spy {
            taken = true;
            crafts.extend(if marks.spy {
                Some(COUNTERINTEL)
            } else if unit && marks.peasant {
                Some(INFORMER)
            } else if unit {
                marks.bribe.then_some(BRIBE)
            } else if marks.viewer_ground {
                Some(BRIBE)
            } else {
                Some(INFORMER)
            });
        }
        if !taken {
            return None;
        }
        let at = Pos { x: 0, y: 0 };
        let (ox, whom) = (i32::from(id.o), i32::from(id.who));
        let mut out = Vec::new();
        for t in crafts {
            out.push(self.group(scene));
            out.push(spell(t, ox, whom, at));
        }
        Some(out)
    }

    /// **A line sent from the entry line** (item 4250, `docs/CLIENT_INPUT.md`
    /// §12): the `chat` the original's chat box issues for it in a solo
    /// game, or none.
    ///
    /// - A line that begins with [`CHEAT_PREFIX`] is `on_modal_end`'s cheat
    ///   arm: `CommandManager::issue_chat(who, line, 0, 0, 1 << who)`.
    /// - Any other line is the plain box's (`special_flags` 0), through
    ///   `LeaderOut::issue_chat@006d2c50`'s default arm: the recipients are
    ///   the slot itself and every live leader whose `chat_status` toward
    ///   the slot is 0, which `Game::init_teams` leaves on every seated slot
    ///   of a game that is not cooperative; with fewer than three nations the
    ///   text goes unchanged; `taunt` is `Taunts::check_for_order`'s −1, no
    ///   taunt holding the index 0 that a line not beginning with a digit
    ///   converts to; `taunt_num` 0.
    /// - `CommandManager::issue_chat@00942b10` trims the spaces at both ends
    ///   and adds nothing for a line left empty.
    ///
    /// Ours, and none minted: a line whose first character picks the
    /// targeted arms (`*`, `!`, `;`, `:`, `@`), a game of three nations or
    /// more (the prefixes are localised strings not read), and a line that
    /// begins with a digit or a sign (a taunt, parked as 4250a). Every
    /// leader the scene carries is taken as live and seated.
    pub fn chat(&self, frame: i32, line: &str, view: &View) -> Option<Order> {
        let own = 1i32 << self.player;
        let text = line.trim_matches(' ').to_string();
        let cheat = line
            .get(..CHEAT_PREFIX.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(CHEAT_PREFIX));
        let cmd = if cheat {
            Command::Chat {
                bits: own,
                taunt: 0,
                taunt_num: 0,
                text,
            }
        } else {
            let first = line.chars().next()?;
            let starts_taunt = text
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit() || c == '-' || c == '+');
            if "*!;:@".contains(first) || view.scene.leaders.len() >= 3 || starts_taunt {
                return None;
            }
            let bits = view
                .scene
                .leaders
                .iter()
                .fold(own, |b, l| b | 1i32 << l.who);
            Command::Chat {
                bits,
                taunt: -1,
                taunt_num: 0,
                text,
            }
        };
        if matches!(&cmd, Command::Chat { text, .. } if text.is_empty()) {
            return None;
        }
        Some((frame, i32::from(self.player), vec![cmd]))
    }

    /// **The console's line, sent** (item 4283, `docs/CLIENT_INPUT.md`
    /// §28): `ConsoleWin::parse_cmd@007d6470` matches the line's first
    /// token against the command table and hands the rest to `run_cmd
    /// @007d6a70`, whose console half is the only one that holds `ai`
    /// (case `0xc`):
    ///
    /// - no argument: `CommandManager::issue_cheat_ai_toggle@00940fa0`;
    /// - `on`: the same, only while `GameAccess::ai_off` is set;
    /// - `off`: the same, only while it is clear;
    /// - `debug` and anything else: no command (the debug arm and
    ///   `invalid_use_msg`).
    ///
    /// The command is `0x40` alone, no group: the package carries it and
    /// nothing else. Every other console word mints nothing here: the
    /// console's other commands are a developer's, and none is an order a
    /// recording carries. Ours: the word and its argument compared without
    /// ASCII case, split on spaces.
    pub fn console_line(&self, frame: i32, line: &str, view: &View) -> Option<Order> {
        let mut words = line.split(' ').filter(|w| !w.is_empty());
        if !words.next()?.eq_ignore_ascii_case("ai") {
            return None;
        }
        let off = view.scene.ai_off;
        let issue = match words.next() {
            None => true,
            Some(a) if a.eq_ignore_ascii_case("on") => off,
            Some(a) if a.eq_ignore_ascii_case("off") => !off,
            Some(_) => false,
        };
        issue.then(|| (frame, i32::from(self.player), vec![Command::CheatAiToggle]))
    }

    /// **`Options::picked_spot@00721c40`, as the left button reaches it**
    /// (item 4304, `docs/CLIENT_INPUT.md` §38): `None` when no pick is
    /// armed, else what the armed pick does. `Console::left_click@007c3bc0`
    /// (a click) and `Console::on_left_up@007cde90` (a drag, ahead of the
    /// box) both call it as `picked_spot(drag_x2, drag_y2, drag_x, drag_y)`:
    /// the cursor's ground point at the release, then the press's.
    /// `Console::down@007cd8f0` writes the press's to both, and every
    /// `on_mouse_move` rewrites `drag_x2`. The garrison and the spell read
    /// the release's point alone; the build arm hands both to
    /// `issue_build`, its `(x, y)` and `(x2, y2)`.
    fn picked_spot(
        &mut self,
        frame: i32,
        view: &View,
        (x, y): (i32, i32),
        press: (i32, i32),
    ) -> Option<Option<Order>> {
        let play = i32::from(self.player);
        if let Some(option) = self.picking {
            return Some(self.picked_pick(frame, view, (x, y), option));
        }
        if self.garrisoning {
            // `picked_spot`'s `OPTION_GARRISON` arm: no building under the
            // pick returns before `reset`, and the pick stands; any other
            // spends it.
            let Some(b) = view.own_building(self.player, x, y) else {
                return Some(None);
            };
            self.garrisoning = false;
            let cmd = garrisons(view.scene, self.player, &self.selection, b);
            return Some(cmd.map(|cmd| (frame, play, vec![self.group(view.scene), cmd])));
        }
        if let Some(t) = self.casting.take() {
            // `picked_spot`'s `OPTION_SPELL` arm: `reset`, then a ground
            // craft (`& 8`) at the point, else the object
            // `SpellTypeData::find_target` names, at the point.
            let spelled = (|| {
                let at = ground_at(view, x, y)?;
                let craft = selection_craft(view.scene, &self.selection, t)?;
                let cmd = if craft.ground {
                    spell(t, -1, -1, at)
                } else {
                    let id = match view.target(self.player, x, y)? {
                        Hit::Enemy { id, .. } | Hit::Friend(id) | Hit::Own { id, .. } => id,
                    };
                    spell(t, i32::from(id.o), i32::from(id.who), at)
                };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            })();
            return Some(spelled);
        }
        let ty = self.placing?;
        // The build arm: `issue_build(x, y, x2, y2)`, the release's ground
        // point and the press's. `process_build@00948110` hands both to
        // `Group::action_build@00707510`, whose only reads of `x2, y2` are
        // its pushes into `GroupData::validate_build@00708620`, which reads
        // neither (the listing): the press's point is carried, never used.
        let (Some(at), Some(from)) = (ground_at(view, x, y), ground_at(view, press.0, press.1))
        else {
            return Some(None);
        };
        // A refused site issues nothing and the pick stands (item 5389,
        // §78.6): `Options::picked_spot@00721c40`'s build cases return
        // where `GroupData::validate_build@00708620` answers 0, ahead of
        // the issue and of the pick's reset; and it answers 0 where
        // `blocked_site`, asked with the group's leader at the snapped
        // point, is not `BLOCKED_NONE`. With the walk only: a script's
        // bare view has no ground to ask.
        if let Some(sim) = view.sim
            && let Ok(rec) = usize::try_from(ty - rondata::load::BASE_BUILDTYPES)
            && rec < sim.tables.build_types.len()
        {
            let site = sim.snap_center_placed(rec, at, Some(self.player));
            if sim.blocked_site(Some(self.player), rec, site, None)
                != sim::cities::place::Blocked::Clear
            {
                return Some(None);
            }
            // `validate_build`'s other 0 (item 5395, §78.7): on a clear
            // site it asks the type's `can_pay_cost` (its vtable `+0x84`,
            // `TypeData::can_pay_cost@00667570`) and answers 1 only where
            // that pays; else `LeaderOut::warn_resources`, and 0. The
            // price and the test are `Sim::place_building`'s own.
            let w = usize::from(self.player);
            if !sim::economy::cost::can_pay(
                &sim.building_price(self.player, rec),
                &sim.economy.ledgers[w],
                &sim.economy.holdings[w].available,
                1,
            ) {
                return Some(None);
            }
        }
        let (queued, armed) = self.placed_queue(ty);
        if !armed {
            self.placing = None;
        }
        let cmd = Command::Build {
            x: at.x,
            y: at.y,
            x2: from.x,
            y2: from.y,
            build: ty,
            queued,
        };
        Some(Some((frame, play, vec![self.group(view.scene), cmd])))
    }

    /// **The gather cell's spot** (item 4845, `docs/RENDERER.md` §6.28):
    /// `Options::picked_spot@00721c40`'s `OPTION_GATHER` arm, at the
    /// release's point. It `reset`s the pick unless ctrl or shift is held,
    /// then looks as the right press's gather arm looks
    /// ([`View::gather_target`]): a seen building of any slot, its
    /// position with `action` 2 on an enemy's and 1 otherwise; else one of
    /// the slot's own units, whose point is the object `find_target`
    /// returned and its owner, `(o, who)`, with `action` 3 (the right
    /// press's arm asks the unit's vtable `+0xe4` instead; this one does
    /// not); else the ground, `action` 0. `add_to_end` is
    /// `placing_gather_points`, which the arm then sets to whether ctrl or
    /// shift was held. None of the right press's refusals (a University,
    /// a selected building under the profile's `prefs & 0x202`) is in
    /// this arm.
    fn picked_gather(&mut self, frame: i32, view: &View, (x, y): (i32, i32)) -> Option<Order> {
        let play = i32::from(self.player);
        let held = self.mods.ctrl || self.mods.shift;
        if !held {
            self.picking = None;
        }
        let add_to_end = i32::from(std::mem::replace(&mut self.placing_gather_points, held));
        let cmd = match view.gather_target(self.player, x, y) {
            Some(GatherHit::Building { pos, enemy, .. }) => Command::GatherPoint {
                x: pos.x,
                y: pos.y,
                action: 1 + i32::from(enemy),
                add_to_end,
            },
            Some(GatherHit::Unit { o, who, .. }) => Command::GatherPoint {
                x: i32::from(o),
                y: i32::from(who),
                action: 3,
                add_to_end,
            },
            None => {
                let at = ground_at(view, x, y)?;
                Command::GatherPoint {
                    x: at.x,
                    y: at.y,
                    action: 0,
                    add_to_end,
                }
            }
        };
        Some((frame, play, vec![self.group(view.scene), cmd]))
    }

    /// **The pick buttons' spot** (item 4349, `docs/CLIENT_INPUT.md`
    /// §32.10): `Options::picked_spot@00721c40`'s `OPTION_MOVE_TO`,
    /// `OPTION_ATTACK_TO` and `OPTION_REPAIR` arms, at the release's point.
    ///
    /// - **Move and Attack** `reset` the pick unless shift is held, write
    ///   the point to `drag_x2`/`drag_y2` and call
    ///   `Console::execute_at_cursor@007c6630(0, 3)` or `(0, 1)`, whose
    ///   queue is the dispatch's ([`Input::dispatch_queue`]). Mode 3 asks
    ///   `find_target(SEARCH_ALL, units)` first, any slot's unit, and
    ///   issues `follow`; else the ground, `move_to(MOVE_TO, drag_form,
    ///   drag_form_mod)`. Mode 1, with a member that attacks, takes
    ///   another slot's unit or building (the attack search, which skips
    ///   one's own buildings) for `attack(ignore 0)`, then one's own unit
    ///   for `guard`, else the ground, `move_to(ATTACK_TO, −1, −1)`. Both
    ///   modes skip the dispatch's ctrl, spy, gather, build, repair and
    ///   garrison arms, each of which asks mode 0.
    /// - **Repair** `reset`s unless ctrl or shift is held, then takes one's
    ///   own building (`find_target(SEARCH_ALLIED, buildings)`, the layer
    ///   naming no ally): unfinished, `swarm_around(BUILD_AT)`; alive and
    ///   damaged, `swarm_around(REPAIR)`; else a built gather building with
    ///   room, `gather`; else nothing. Every arm's queue is `QUEUE_NEW`.
    fn picked_pick(
        &mut self,
        frame: i32,
        view: &View,
        (x, y): (i32, i32),
        option: i32,
    ) -> Option<Order> {
        let play = i32::from(self.player);
        if option == OPTION_GATHER {
            return self.picked_gather(frame, view, (x, y));
        }
        if option == OPTION_ATTACK_GROUND {
            return self.picked_attack_ground(frame, view, (x, y));
        }
        if option == OPTION_AIRSTRIKE {
            return self.picked_airstrike(frame, view, (x, y));
        }
        if option == OPTION_REPAIR {
            if !(self.mods.ctrl || self.mods.shift) {
                self.picking = None;
            }
            let b = view.own_building(self.player, x, y)?;
            let (ox, whom) = (i32::from(b.id.o), i32::from(b.id.who));
            let swarm = |orders| Command::SwarmAround {
                ox,
                whom,
                queued: QUEUE_NEW,
                orders,
            };
            let room = b.gather.map(|(n, max)| max.is_none_or(|m| n < m));
            let cmd = if !b.active {
                swarm(BUILD_AT)
            } else if b.health < b.hits {
                swarm(REPAIR)
            } else if room == Some(true) {
                Command::Gather {
                    ox,
                    queued: QUEUE_NEW,
                }
            } else {
                return None;
            };
            return Some((frame, play, vec![self.group(view.scene), cmd]));
        }
        if !self.mods.shift {
            self.picking = None;
        }
        let queued = self.dispatch_queue();
        let cmd = if option == OPTION_MOVE_TO {
            match view.any_unit(self.player, x, y) {
                Some(id) => Command::Follow {
                    ox: i32::from(id.o),
                    whom: i32::from(id.who),
                    queued,
                },
                None => {
                    let (form, width) = self.drag_form.unwrap_or((0, -1));
                    move_to(ground_at(view, x, y)?, form, width, queued)
                }
            }
        } else {
            match view.look(self.player, x, y, false) {
                Some(Hit::Enemy { id, .. }) => Command::Attack {
                    ox: i32::from(id.o),
                    whom: i32::from(id.who),
                    ignore: 0,
                    queued,
                },
                Some(Hit::Friend(id)) => Command::Guard {
                    ox: i32::from(id.o),
                    whom: i32::from(id.who),
                    queued,
                },
                _ => attack_to(ground_at(view, x, y)?, queued),
            }
        };
        Some((frame, play, vec![self.group(view.scene), cmd]))
    }

    /// One event on `frame` (the recording frame the package is consumed
    /// on): the order it makes, if any.
    /// **The keymap's arm of a key** (item 4868, [`KEYMAP_DEFAULTS`]): the
    /// event one of the seven defaults gives the selection, as
    /// `KeyMap::lookup@007d4780` chooses it, or none. Ctrl and alt match no
    /// entry. An upper-case letter is shift and the key, as the virtual key
    /// is one for both cases: `A` is not `a`. A selection with none of the
    /// slot's own members gives none (`Options::exec`'s orders ask
    /// `can_activate`).
    pub fn keymapped(&self, k: char, scene: &Scene) -> Option<Event> {
        let Mods { shift, ctrl, alt } = self.mods;
        if ctrl || alt || !self.selection.iter().any(|id| id.who == self.player) {
            return None;
        }
        let shift = shift || k.is_ascii_uppercase();
        let k = k.to_ascii_lowercase();
        let &(_, _, kind) = KEYMAP_DEFAULTS
            .iter()
            .find(|&&(key, sh, _)| key == k && sh == shift)?;
        let library = self.building
            && self.selection.iter().any(|id| {
                scene.buildings.iter().any(|b| {
                    b.id == *id
                        && b.ty.map(|t| t as i32 + rondata::load::BASE_BUILDTYPES) == Some(LIBRARY)
                })
            });
        let passes = match kind {
            -1 => true,
            -3 => !self.building,
            -4 => self.building && !library,
            _ => self.building && city_gathers(scene, &self.selection) && !(k == 'w' && library),
        };
        if !passes {
            return None;
        }
        Some(match k {
            DELETE => Event::Disband,
            't' => Event::Stance,
            'q' => Event::Infinite,
            'f' => Event::CityGather(CITY_GATHER_TYPES[0]),
            'w' => Event::CityGather(CITY_GATHER_TYPES[1]),
            'm' => Event::CityGather(CITY_GATHER_TYPES[2]),
            _ => Event::CityGather(CITY_GATHER_TYPES[3]),
        })
    }

    /// **The stance entry a key reaches** (item 5354, §65): on a unit
    /// selection holding one of the slot's own, the [`STANCE_KEYS`] row on
    /// the shifted key (shift, or a capital typed), with no ctrl or alt;
    /// its option. No entry of either mode comes before one on its key.
    pub fn stance_key(&self, k: char) -> Option<i32> {
        let Mods { shift, ctrl, alt } = self.mods;
        if ctrl || alt || self.building || !self.selection.iter().any(|id| id.who == self.player) {
            return None;
        }
        if !(shift || k.is_ascii_uppercase()) {
            return None;
        }
        let k = k.to_ascii_lowercase();
        STANCE_KEYS.iter().find(|r| r.0 == k).map(|r| r.1)
    }

    /// **The form entry a key reaches** (item 5354, §65): on a unit
    /// selection holding one of the slot's own, with alt and no ctrl, the
    /// [`FORM_KEYS`] row on the key and shift (held, or a capital typed);
    /// its formation. Only entry 164 comes before one on its key: alt F
    /// on a selection holding a [`CARRIER`] is that entry's, which the
    /// client does not build, and answers nothing.
    pub fn form_key(&self, k: char, scene: &Scene) -> Option<i32> {
        let Mods { shift, ctrl, alt } = self.mods;
        if !alt || ctrl || self.building || !self.selection.iter().any(|id| id.who == self.player) {
            return None;
        }
        let form = form_row(k, shift)?;
        let carrier = scene
            .units
            .iter()
            .any(|u| u.type_index == CARRIER && self.selection.contains(&u.id));
        (form != -1 || !carrier).then_some(form)
    }

    /// **`GroupData::get_stance_type@0070d370` of the selection**, with the
    /// walk: the slot's own selected units as the sim holds them (the
    /// newest unit given each object number), as
    /// [`sim::Sim::group_stance_type`] answers for a group.
    fn stance_type(&self, sim: &sim::Sim) -> sim::groups::group::StanceType {
        let mut group = sim::groups::group::Group::stack(self.player);
        group.list = self
            .selection
            .iter()
            .filter(|id| id.who == self.player)
            .filter_map(|id| {
                sim.units
                    .iter()
                    .rposition(|u| u.owner == self.player && u.index == id.o)
            })
            .collect();
        sim.group_stance_type(&group)
    }

    /// **The build page's entry a key reaches** (item 5351, §63), `(option,
    /// param)`: with a page open on a unit selection, the first
    /// [`PAGE_KEYS`] row on the whole key (shift as typed, no ctrl or alt).
    /// `None` with the page shut, a building selection, or no row: the key
    /// is mode 0's. The window asks it before the building cycles, whose
    /// keys are the page's buildings in mode 1 (§41.1).
    pub fn page_key(&self, k: char) -> Option<(i32, i32)> {
        let Mods { shift, ctrl, alt } = self.mods;
        if self.page.is_none() || self.building || self.selection.is_empty() || ctrl || alt {
            return None;
        }
        let shift = shift || k.is_ascii_uppercase();
        let k = k.to_ascii_lowercase();
        PAGE_KEYS
            .iter()
            .find(|r| r.0 == k && r.1 == shift)
            .map(|r| (r.2, r.3))
    }

    /// **The page a mode-0 key opens** (item 5351, §63): a [`PAGE_OPENERS`]
    /// row on the whole key, for a unit selection holding one of the slot's
    /// citizens (`lookup`'s `COUNT_PEASANTS` on type 50; any unit selection
    /// with no sim, as [`Input::may_place`]), the option `Options::exec`'s
    /// cases 1 and 2 open. No earlier mode-0 entry on these four keys is
    /// one a citizen selection passes (the keys test reads the tables).
    fn page_opener(&self, k: char, sim: Option<&sim::Sim>) -> Option<i32> {
        let Mods { shift, ctrl, alt } = self.mods;
        if self.building || alt {
            return None;
        }
        let shift = shift || k.is_ascii_uppercase();
        let k = k.to_ascii_lowercase();
        let &(.., option) = PAGE_OPENERS
            .iter()
            .find(|r| r.0 == k && r.1 == shift && r.2 == ctrl)?;
        if sim.is_some_and(|sim| self.citizen(sim).is_none()) {
            return None;
        }
        Some(option)
    }

    /// **The spell key a key reaches** (item 5372, `docs/CLIENT_INPUT.md`
    /// §73): on a unit selection holding one of the slot's own, with no
    /// modifier, the first [`SPELL_KEYS`] row on the key whose caster type
    /// the selection holds, as `KeyMap::lookup@007d4780` walks it.
    /// `None` when no row is the selection's. The entries ahead of a row
    /// on its key are answered before the walk reaches it: attack ground
    /// (159, B; item 5417), the air units' return and the Carrier's
    /// recall (162 and 165, Y; item 5442, §90.4).
    /// **The [`MARKET_KEYS`] row a key reaches** (item 5376, §75),
    /// `(entry, good, buy)`: no ctrl or alt, the row's shift (held, or a
    /// capital typed), on a selection one of whose buildings is a Market
    /// (`is(MARKET)`, the lineage `lookup`'s `COUNT_TYPE` asks), of any
    /// slot, as `lookup` asks no owner.
    pub fn market_key(&self, k: char, scene: &Scene) -> Option<(usize, usize, bool)> {
        let Mods { shift, ctrl, alt } = self.mods;
        if ctrl || alt {
            return None;
        }
        let shift = shift || k.is_ascii_uppercase();
        let k = k.to_ascii_lowercase();
        let &(entry, _, _, good, buy) = MARKET_KEYS.iter().find(|r| r.1 == k && r.2 == shift)?;
        let market = self
            .selection
            .iter()
            .any(|id| scene.buildings.iter().any(|b| b.id == *id && b.market));
        market.then_some((entry, good, buy))
    }

    /// **A Market key's press** (item 5376, §75): `Options::exec@0072c4b0`
    /// builds the key's `Option` with the panel button's `disable` when the
    /// panel holds `(option, good)`, else 0, and `Options::exec@007188c0`
    /// returns on a `disable` and otherwise calls `LeaderOut::issue_sell`
    /// or `issue_buy(good, 0)` on the console's leader. So with the button
    /// on the panel the key is the button ([`Event::Sell`], [`Event::Buy`]);
    /// with none it issues the order the button would, which
    /// `CommandPackage::process_sell` and `process_buy` refuse in the sim.
    fn market_press(&mut self, frame: i32, good: usize, buy: bool, view: &View) -> Option<Order> {
        let offered = market(view.scene, self.player, &self.selection)
            .is_some_and(|m| m.get(good).copied().flatten().is_some());
        if offered {
            let ev = if buy {
                Event::Buy(good)
            } else {
                Event::Sell(good)
            };
            return self.event(frame, ev, view);
        }
        let play = i32::from(self.player);
        let (who, good) = (play, good as i32);
        let cmd = if buy {
            Command::Buy {
                who,
                good,
                flags: 0,
            }
        } else {
            Command::Sell {
                who,
                good,
                flags: 0,
            }
        };
        Some((frame, play, vec![cmd]))
    }

    pub fn spell_key(&self, k: char, scene: &Scene, sim: Option<&sim::Sim>) -> Option<i32> {
        let Mods { shift, ctrl, alt } = self.mods;
        if shift || ctrl || alt || self.building || k.is_ascii_uppercase() {
            return None;
        }
        SPELL_KEYS
            .iter()
            .find(|r| r.1 == k && self.counts_type(r.2, scene, sim))
            .map(|r| r.3)
    }

    /// **`GroupData::count(COUNT_TYPE, get_graft(ty))`** on the slot's own
    /// selected units (item 5372, §73): the lineage of the nation's
    /// variant, each unit as the sim holds it (the newest given the object
    /// number); with no sim, the type itself.
    fn counts_type(&self, ty: i32, scene: &Scene, sim: Option<&sim::Sim>) -> bool {
        let own: Vec<&sim::observe::UnitScene> = scene
            .units
            .iter()
            .filter(|u| u.id.who == self.player && self.selection.contains(&u.id))
            .collect();
        // Each of the slot's own selected units as the sim holds it (the
        // newest unit given the object number), with its record.
        let index = |id: ObjId| {
            sim.and_then(|sim| {
                sim.units
                    .iter()
                    .rposition(|u| u.alive() && u.owner == self.player && u.index == id.o)
            })
        };
        // `count(COUNT_TYPE, get_graft(ty))`: the lineage of the nation's
        // variant; with no sim, the type itself.
        let counts = |ty: i32| {
            own.iter().any(|u| match (sim, index(u.id)) {
                (Some(sim), Some(i)) => {
                    let tree = &sim.tables.tech_tree;
                    let graft = sim
                        .tech
                        .get(usize::from(self.player))
                        .filter(|_| (ty as usize) < tree.types.len())
                        .and_then(|p| tree.get_graft(&sim.tables.setup, p, Some(ty as usize)))
                        .unwrap_or(ty as usize);
                    sim.unit_cycle_is(i, graft)
                }
                _ => u.type_index == ty,
            })
        };
        counts(ty)
    }

    /// **`Options::exec@007188c0` with option −1** (item 5397, §76.6), what
    /// `exec_keymap`'s default arm runs for an entry with no option: past
    /// `rebuild` and the feedback line, no arm of its switches takes −1, and
    /// what every option runs first is all it does: `selecting_spot` 0 and
    /// `drop_type` −1, so a pick, a craft, a garrison and a placement armed
    /// all go. The mode is not set, so a build page stays, and the
    /// selection stays. No order is minted.
    pub fn exec_no_option(&mut self) {
        self.placing = None;
        self.casting = None;
        self.garrisoning = false;
        self.picking = None;
    }

    /// An armed spot consumes both endpoints before selection is considered.
    pub fn armed(&self) -> bool {
        self.placing.is_some()
            || self.casting.is_some()
            || self.garrisoning
            || self.picking.is_some()
    }

    pub fn event(&mut self, frame: i32, ev: Event, view: &View) -> Option<Order> {
        // **Another slot's selection orders nothing** (item 5365, §69):
        // the original's receiver drops a group whose owner is not the
        // sender's slot (`CommandPackage::process_group@0094a0c0`), and
        // ours writes the issuing slot as the group's owner, so an order
        // made from it would move the slot's own object of that number.
        if !self.foreign() {
            return self.event_own(frame, ev, view);
        }
        let sent = self.sent.clone();
        let order = self.event_own(frame, ev, view);
        if order
            .as_ref()
            .is_some_and(|(_, _, cmds)| cmds.iter().any(|c| matches!(c, Command::Group { .. })))
        {
            self.sent = sent;
            return None;
        }
        order
    }

    /// Whether the selection holds another slot's object (item 5365,
    /// §69): what a press or a box on another slot's seen objects leaves.
    pub fn foreign(&self) -> bool {
        self.selection.iter().any(|id| id.who != self.player)
    }

    /// [`Input::event`] for a selection of the slot's own, or none.
    fn event_own(&mut self, frame: i32, ev: Event, view: &View) -> Option<Order> {
        let play = i32::from(self.player);
        match ev {
            Event::Enter => match (self.line.take(), self.renaming.take()) {
                (None, _) => {
                    self.line = Some(String::new());
                    None
                }
                (Some(line), Some(o)) => Some((frame, play, vec![rename(self.player, o, &line)?])),
                (Some(line), None) if std::mem::take(&mut self.console) => {
                    self.console_line(frame, &line, view)
                }
                (Some(line), None) => self.chat(frame, &line, view),
            },
            Event::Console => {
                // Ours: the key opens the console's line when no line is
                // open, and is a typed `~` inside one.
                if self.line.is_some() {
                    return None;
                }
                self.line = Some(String::new());
                self.console = true;
                None
            }
            Event::Backspace => {
                if let Some(line) = &mut self.line {
                    line.pop();
                }
                None
            }
            Event::Escape => {
                // An open line closes and sends nothing (item 4250).
                if self.line.is_some() || self.renaming.is_some() || self.console {
                    self.line = None;
                    self.renaming = None;
                    self.console = false;
                    return None;
                }
                // Ours: the menu, open, closes.
                if self.menu {
                    self.menu = false;
                    return None;
                }
                // `Console::on_key_down@007cc210`: Escape is
                // `KEYMAP_OPTION_CANCEL` (107), and with nothing selected
                // it is `KEYMAP_OPTION_MENU` (86) under the fresh
                // profile's `esc_key_goes_to_menu` (item 4696, §40).
                if self.selection.is_empty() {
                    self.menu = true;
                    return None;
                }
                // `Options::exec@007188c0` with `OPTION_CANCEL`: every
                // option first clears `selecting_spot` and `drop_type`, so
                // any arm goes; then a page or an arm returns the panel to
                // `STANDARD_OPTIONS`, and with neither `SelectGroup::clear`
                // drops the selection. No order is minted.
                let armed = self.armed();
                self.placing = None;
                self.casting = None;
                self.garrisoning = false;
                self.picking = None;
                if self.page.is_some() || armed {
                    self.page = None;
                } else {
                    self.selection.clear();
                    self.building = false;
                    self.group_who = 0;
                }
                None
            }
            Event::Rename => {
                // Option `0x117`: the popup opens on the city's name. Ours:
                // the box opens empty, because the scene does not carry the
                // founding name the original's box starts with.
                if !self.building || self.line.is_some() {
                    return None;
                }
                self.renaming = Some(renames(view.scene, self.player, &self.selection)?);
                self.line = Some(String::new());
                None
            }
            Event::Hotkey(key) => {
                // `on_key_down`'s ctrl arm with no shift and a selection:
                // `GroupOut::issue_hotkey(who × 0x12 + key)`, whose
                // `CommandManager::issue_hotkey` writes the group and the
                // command with `clear` 0 (a group rides) and no camera.
                if key >= HOTKEY_SLOTS || self.selection.is_empty() || self.line.is_some() {
                    return None;
                }
                let cmd = Command::Hotkey {
                    group: i32::from(self.player) * i32::from(HOTKEY_SLOTS) + i32::from(key),
                    clear: 0,
                    valid: 0,
                    x: HOTKEY_NO_CAMERA,
                    y: HOTKEY_NO_CAMERA,
                    zoom: 0,
                };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Pause => {
                // `issue_toggle_pause`: `pause(state)`, the bit's complement,
                // in a package of its own; the bit itself turns when the
                // package is processed, in a solo game the same turn.
                let state = u8::from(!self.paused);
                self.paused = !self.paused;
                Some((frame, play, vec![Command::Pause { state }]))
            }
            // `issue_speed_up`/`_down` issue the command whatever the
            // speed; `process_speed_up`/`_down` clamp it when it is
            // processed ([`crate::pace::speed_up`]).
            Event::SpeedUp => Some((frame, play, vec![Command::SpeedUp])),
            Event::SpeedDown => Some((frame, play, vec![Command::SpeedDown])),
            Event::Sell(good) | Event::Buy(good) => {
                // The market's options (item 4259): `issue_sell` and
                // `issue_buy` write the console's leader, the good and
                // the flags, 0 for the plain button, in a package of their
                // own with no group.
                let buy = matches!(ev, Event::Buy(_));
                if !view.trades(self.player, &self.selection, good, buy) {
                    return None;
                }
                let (who, good) = (play, good as i32);
                let cmd = if buy {
                    Command::Buy {
                        who,
                        good,
                        flags: 0,
                    }
                } else {
                    Command::Sell {
                        who,
                        good,
                        flags: 0,
                    }
                };
                Some((frame, play, vec![cmd]))
            }
            Event::CityGather(t) => {
                // `do_city_gather`: the selection's `group` and
                // `city_gather(t, 2)`, `GroupOut::issue_city_gather@0070ac70`'s
                // `queued` 2 whatever the keys.
                if !self.building || !city_gathers(view.scene, &self.selection) {
                    return None;
                }
                let cmd = Command::CityGather { t, queued: 2 };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Unqueue(slot) => {
                // `OPTION_QUEUE`: one `unqueue` per finished building of
                // the selection, in a package with no group.
                if !self.building {
                    return None;
                }
                let cmds = unqueues(view.scene, self.player, &self.selection, slot)?;
                Some((frame, play, cmds))
            }
            Event::Infinite => {
                // `Options::exec`'s case `0x40`: a selection of buildings
                // flashes and `issue_buildmask(0x40)` writes its `group` and
                // `buildmask(0x40, set 1)`; whether a member takes the bit
                // is `process_buildmask`'s (`WallData::valid_buildmask`).
                // Any other selection falls through to the formation arm,
                // which is not minted.
                if !self.building || self.selection.is_empty() || self.line.is_some() {
                    return None;
                }
                let cmd = Command::Buildmask {
                    mask: INFINITE_MASK,
                    set: 1,
                };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Stance => {
                // `do_stance(-1)`: a selection that `can_activate` writes
                // its `group` and `stance(-1)`; a negative option passes
                // the combat-only test. Whether a member takes the option
                // is `action_stance`'s (its stance kind).
                if self.selection.is_empty() || self.line.is_some() {
                    return None;
                }
                let cmd = Command::Stance {
                    stance: STANCE_CYCLE,
                };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Form(form) => {
                // `do_formation(form)`: a unit selection that
                // `can_activate`; the rotation 0.
                if self.selection.is_empty() || self.line.is_some() || self.building {
                    return None;
                }
                let queued = if self.mods.shift {
                    QUEUE_LAST
                } else if self.mods.alt {
                    QUEUE_FIRST
                } else {
                    QUEUE_NEW
                };
                let cmd = Command::Form {
                    form,
                    rotate: 0,
                    queued,
                };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::StanceTo(stance) => {
                // `do_stance(option)`: as the cycle, and a non-negative
                // option only where the selection's stance type is the
                // combat one. With no walk the test is not asked.
                if self.selection.is_empty() || self.line.is_some() {
                    return None;
                }
                let combat = sim::groups::group::StanceType::Combat;
                if stance >= 0 && view.sim.is_some_and(|sim| self.stance_type(sim) != combat) {
                    return None;
                }
                let cmd = Command::Stance { stance };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Disband => {
                // `do_disband(0)`: a selection that `can_activate`, in a
                // game whose semaphore's `0x10` bit is clear, writes its
                // `group` and `disband(0)` unless `validate_disband`
                // refuses — never for a unit group; for buildings, the
                // walk's `disband_refused`, which the layer leaves to the
                // walk as `action_disband` re-asks it.
                if self.selection.is_empty() || self.line.is_some() {
                    return None;
                }
                let cmd = Command::Disband { all: DISBAND_ONE };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::AutoExplore => {
                // `do_auto_explore(−1)`: a selection that `can_activate`,
                // in a game whose semaphore's `0x10` bit is clear
                // (`issue_unitmask`'s own test), writes its `group` and
                // `unitmask(0x100, −1)`. The flash and the two sounds are
                // the console's.
                if self.selection.is_empty() || self.line.is_some() || self.building {
                    return None;
                }
                let cmd = Command::Unitmask {
                    mask: AUTO_EXPLORE_MASK,
                    set: AUTO_EXPLORE_SET,
                };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Halt => {
                // `do_halt`: a unit selection (`+0x49` clear) that
                // `can_activate` writes its `group` and `halt`; the sound
                // is the console's.
                if self.selection.is_empty() || self.line.is_some() || self.building {
                    return None;
                }
                Some((frame, play, vec![self.group(view.scene), Command::Halt]))
            }
            Event::Alarm => {
                // `do_alarm`: a selection that `can_activate`, in a game
                // whose semaphore's `0x10` bit is clear, writes its `group`
                // and `alarm`; it asks nothing of the members' kind.
                if self.selection.is_empty() || self.line.is_some() {
                    return None;
                }
                Some((frame, play, vec![self.group(view.scene), Command::Alarm]))
            }
            Event::Transport => {
                // `do_transport`: a unit selection (`buildings` clear) that
                // `can_activate` writes its `group` and
                // `set_transport(can_transport == 0)`; the two acks are the
                // console's. Without the walk the members' bits are not
                // known, and nothing is written.
                if self.selection.is_empty() || self.line.is_some() || self.building {
                    return None;
                }
                let sim = view.sim?;
                let members: Vec<usize> = self
                    .selection
                    .iter()
                    .filter_map(|id| {
                        sim.units
                            .iter()
                            .position(|u| u.alive() && u.owner == id.who && u.index == id.o)
                    })
                    .collect();
                let flag = i32::from(!group_can_transport(sim, &members));
                let cmd = Command::SetTransport { flag };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Pick(option) => {
                // `do_move_to(9 or 10, 0)` and `do_repair(0)`: a unit
                // selection (`buildings` clear) that `can_activate` sets
                // `selecting_spot`. The Attack pick asks `COUNT_ATTACK`,
                // the Repair pick `COUNT_PEASANTS` (`is_peasant`). Ours:
                // the Attack pick's all-plane arm (`do_airstrike`) and its
                // all-`0x136` cursor are not read; the scene carries no
                // domain.
                if self.selection.is_empty() {
                    return None;
                }
                // Item 4845: the bar's gather cell, `Options::exec` case
                // `0x33`, `do_gather@0071cf20(0)`: a selection that
                // `can_activate`, holds buildings and counts
                // `COUNT_GATHER_POINT` sets `selecting_spot` and clears
                // `placing_gather_points`.
                if option == OPTION_GATHER {
                    if !self.building || !view.takes_gather_point(&self.selection) {
                        return None;
                    }
                    self.placing = None;
                    self.casting = None;
                    self.garrisoning = false;
                    self.placing_gather_points = false;
                    self.picking = Some(option);
                    return None;
                }
                if self.building {
                    return None;
                }
                let arms = match option {
                    OPTION_MOVE_TO => true,
                    OPTION_ATTACK_TO => view.attacks(&self.selection),
                    OPTION_REPAIR => view
                        .scene
                        .units
                        .iter()
                        .any(|u| self.selection.contains(&u.id) && u.spy.peasant),
                    _ => false,
                };
                if arms {
                    self.placing = None;
                    self.casting = None;
                    self.garrisoning = false;
                    self.picking = Some(option);
                }
                None
            }
            Event::ComeOut(k) => {
                if !self.building || self.line.is_some() {
                    return None;
                }
                let g = *garrisoned(view.scene, self.player, &self.selection).get(k)?;
                Some((frame, play, vec![come_out(&g)]))
            }
            Event::Garrison => {
                // `do_garrison`: a selection that can act and is not of
                // buildings sets `selecting_spot`.
                if self.building || self.selection.is_empty() {
                    return None;
                }
                self.placing = None;
                self.casting = None;
                self.picking = None;
                self.garrisoning = true;
                None
            }
            Event::Advance { back } => self.advance(frame, back, view),
            Event::Spell(t) => {
                // `do_spell`: a selection that can act, holding a caster of
                // the craft; an untargeted one is `target_spell(t, −1, −1,
                // 0, 0)`; a targeted one sets `selecting_spot`.
                if self.building {
                    return None;
                }
                let craft = selection_craft(view.scene, &self.selection, t)?;
                if craft.targeted {
                    self.placing = None;
                    self.garrisoning = false;
                    self.picking = None;
                    self.casting = Some(t);
                    return None;
                }
                Some((
                    frame,
                    play,
                    vec![self.group(view.scene), spell(t, -1, -1, Pos { x: 0, y: 0 })],
                ))
            }
            Event::Key(k) if self.line.is_some() => {
                let limit = if self.renaming.is_some() {
                    RENAME_LIMIT
                } else {
                    CHAT_LIMIT
                };
                let line = self.line.as_mut().unwrap();
                if line.encode_utf16().count() + k.len_utf16() <= limit {
                    line.push(k);
                }
                None
            }
            Event::Press { x, y } => {
                if let Some(o) = self.picked_spot(frame, view, (x, y), (x, y)) {
                    return o;
                }
                self.press_select(view, x, y);
                None
            }
            Event::Drag { x0, y0, x1, y1 } => {
                // `Console::on_left_up@007cde90`: an armed pick takes the
                // release before the box, `picked_spot` at the release with
                // the press beside it (item 4304, `docs/CLIENT_INPUT.md`
                // §38), a click's (`left_click`) or a drag's alike.
                if let Some(o) = self.picked_spot(frame, view, (x1, y1), (x0, y0)) {
                    return o;
                }
                // The units first; the buildings only when the box took
                // no unit (§7.1, item 4318).
                let volumes = Volumes {
                    units: &self.volumes,
                    builds: &self.build_volumes,
                    keys: &self.buildings,
                };
                // Each kind walks the slots from the console's own, and
                // the first slot the box takes anything of fills it
                // (§69, §64.1's walk).
                let slots = || (0..8u8).map(|i| (self.player + i) & 7);
                self.selection = slots()
                    .map(|w| view.boxed_seen(w, w == self.player, (x0, y0), (x1, y1), volumes))
                    .find(|s| !s.is_empty())
                    .unwrap_or_default();
                self.building = false;
                self.page = None;
                if self.selection.is_empty() {
                    self.selection = slots()
                        .map(|w| {
                            view.boxed_buildings_seen(
                                w,
                                w == self.player,
                                (x0, y0),
                                (x1, y1),
                                volumes,
                            )
                        })
                        .find(|s| !s.is_empty())
                        .unwrap_or_default();
                    self.building = !self.selection.is_empty();
                }
                // `Group::add` leaves the slot it last added; an empty box
                // leaves the clear's 0 (§93.1).
                self.group_who = self.selection.last().map_or(0, |id| id.who);
                None
            }
            Event::RightPress { x, y } => {
                // A left press that did not cycle left `dragging` 3:
                // `on_right_up` issues nothing (item 5418, §82).
                if std::mem::take(&mut self.right_spoiled) {
                    self.form_presses = 0;
                    return None;
                }
                self.casting = None;
                self.garrisoning = false;
                self.picking = None;
                // `Console::down` with `param_3` 1 writes the formation the
                // Move pick's ground arm reads (item 4349, §32.10), cycled
                // by the left presses since (item 5418, §82).
                let (form, width) = self.press_form(view);
                if self.selection.is_empty() {
                    return None;
                }
                if self.building {
                    // The building arm (`execute_at_cursor`, items 4249 and
                    // 4301, §11.4): a selection that takes a gather point
                    // names, in order, a building of any slot (`action` 2
                    // on an enemy's, 1 otherwise, at its position), one of
                    // the slot's own units (`action` 3, `(captain, who)`),
                    // or the ground (`action` 0). Every arm's `add_to_end`
                    // is ctrl or shift (item 4293, §33.1). Refused: an
                    // active University of one's own for a city, and a
                    // building of the selection under the profile's
                    // `prefs & 0x202` clear.
                    if !view.takes_gather_point(&self.selection) {
                        return None;
                    }
                    let add_to_end = i32::from(self.mods.shift || self.mods.ctrl);
                    let cmd = match view.gather_target(self.player, x, y) {
                        Some(GatherHit::Building {
                            id,
                            pos,
                            enemy,
                            university,
                        }) => {
                            if university
                                && id.who == self.player
                                && view.selects_city(&self.selection)
                            {
                                return None;
                            }
                            if self.selection.contains(&id) && self.prefs.prefs & 0x202 == 0 {
                                return None;
                            }
                            Command::GatherPoint {
                                x: pos.x,
                                y: pos.y,
                                action: 1 + i32::from(enemy),
                                add_to_end,
                            }
                        }
                        Some(GatherHit::Unit { captain, who, .. }) => Command::GatherPoint {
                            x: i32::from(captain),
                            y: i32::from(who),
                            action: 3,
                            add_to_end,
                        },
                        None => {
                            let at = ground_at(view, x, y)?;
                            Command::GatherPoint {
                                x: at.x,
                                y: at.y,
                                action: 0,
                                add_to_end,
                            }
                        }
                    };
                    return Some((frame, play, vec![self.group(view.scene), cmd]));
                }
                if self.mods.ctrl {
                    // Ctrl is the dispatch's attack-move, asked before any
                    // object (`execute_at_cursor`'s first arm, item 4297,
                    // §35.1): `ATTACK_TO` to the release's ground point with
                    // −1/−1. With alt read too (under the profile's `0x400`,
                    // as the queue's), it is `MOVE_TO` with the press's
                    // formation, `drag_form`/`drag_form_mod`.
                    let at = ground_at(view, x, y)?;
                    let queued = self.dispatch_queue();
                    let cmd = if self.mods.alt && self.prefs.prefs & 0x400 == 0 {
                        move_to(at, form, width, queued)
                    } else {
                        attack_to(at, queued)
                    };
                    return Some((frame, play, vec![self.group(view.scene), cmd]));
                }
                let hit = view.target(self.player, x, y);
                if let Some(cmds) = hit.and_then(|h| self.spy_arms(view.scene, h)) {
                    // The spy arms took the object: the dispatch stops,
                    // whether or not a craft was issued (item 4303, §37).
                    return (!cmds.is_empty()).then_some((frame, play, cmds));
                }
                if let Some(cmd) =
                    hit.and_then(|h| self.on_object(h, view.attacks(&self.selection)))
                {
                    return Some((frame, play, vec![self.group(view.scene), cmd]));
                }
                if matches!(hit, Some(Hit::Own { .. })) {
                    // One's own finished, undamaged building with no room:
                    // nothing (§6.1).
                    return None;
                }
                let at = ground_at(view, x, y)?;
                // The main view's formation, for one unit as for many
                // (`Console::down@007cd8f0`; item 4194), `form`/`width`
                // above: `right_click` reads `drag_form`, cycled or not.
                Some((
                    frame,
                    play,
                    vec![
                        self.group(view.scene),
                        move_to(at, form, width, self.dispatch_queue()),
                    ],
                ))
            }
            Event::RightDrag { x0, y0, x1, y1 } => {
                if std::mem::take(&mut self.right_spoiled) {
                    self.form_presses = 0;
                    return None;
                }
                self.casting = None;
                self.garrisoning = false;
                self.picking = None;
                let (form, width) = self.press_form(view);
                // `Console::on_right_up@007cd3c0` with `dragging` 2 (item
                // 4295, §34.1): a selection that can act; a building's
                // leader moves nothing. Ctrl is not read.
                if self.selection.is_empty() || self.building {
                    return None;
                }
                // A Caravan or a Merchant Fleet in the selection looks for
                // a market at the press first (`find_first_target(
                // SEARCH_NON_ENEMY)`), then a second at the release, not
                // the first (`FILTER_NOT_ME`). With a first found, it is
                // the trade route or nothing: `verify_trade` refuses or
                // `issue_trade` issues (item 5373, §74). Found nothing, it
                // falls through to the facing move.
                if view.trades_drag(&self.selection)
                    && let Some(first) = self.trade_pick(view, self.player, x0, y0, None)
                {
                    let second = self.trade_pick(view, self.player, x1, y1, Some(first));
                    if view.trade_refused(self.player, first, second) {
                        return None;
                    }
                    let cmd = Command::Trade {
                        ox: i32::from(first.o),
                        whom: i32::from(first.who),
                        oxx: second.map_or(-1, |b| i32::from(b.o)),
                        whose: second.map_or(-1, |b| i32::from(b.who)),
                        queued: self.map_queue(),
                    };
                    return Some((frame, play, vec![self.group(view.scene), cmd]));
                }
                // `drag_x`/`drag_y` are the press's ground point
                // (`Console::down@007cd8f0`), `drag_x2`/`drag_y2` the
                // release's, each `convert_mouse_to_terrain`'s.
                let at = ground_at(view, x0, y0)?;
                // A selection with a plane (`count(COUNT_DOMAIN, 4)`)
                // patrols to the press's point; the angle is not read
                // (`issue_patrol(drag_x, drag_y, queue)`; item 5373).
                if view.has_plane(&self.selection) {
                    let cmd = Command::Patrol {
                        to_x: at.x,
                        to_y: at.y,
                        queued: self.map_queue() as i8,
                    };
                    return Some((frame, play, vec![self.group(view.scene), cmd]));
                }
                let to = ground_at(view, x1, y1)?;
                let angle = sim::movement::find_angle(to.x - at.x, to.y - at.y).0;
                let Command::MoveTo {
                    to_x,
                    to_y,
                    orders,
                    queued,
                    disembark,
                    ..
                } = move_to(at, form, width, self.map_queue())
                else {
                    unreachable!("move_to mints a MoveTo")
                };
                Some((
                    frame,
                    play,
                    vec![
                        self.group(view.scene),
                        Command::MoveTo {
                            to_x,
                            to_y,
                            set_angle: 1,
                            angle,
                            orders,
                            queued,
                            form,
                            width,
                            disembark,
                        },
                    ],
                ))
            }
            Event::FormPress { dragged, cursor } => {
                // `Console::down@007cd8f0`, `param_3` 0, `dragging` 2: a
                // press that cycles returns before `dragging |= 1`; any
                // other leaves `dragging` 3 (item 5418, §82). With 3 it
                // asks nothing more: `this_02 == 2` fails.
                if !self.right_spoiled {
                    if self.cycles_form(dragged, cursor) {
                        self.form_presses += 1;
                    } else {
                        self.right_spoiled = true;
                    }
                }
                None
            }
            Event::MapRightPress { x0, y0, x, y } => {
                // The minimap's arm: the point on the map, the selection
                // able to act, `MOVE_TO` with −1/−1. With ctrl it is
                // `ATTACK_TO` in its place, alt or not (item 4297, §35.1).
                let (w, h) = view.map_extent();
                if self.selection.is_empty() || !(0..w).contains(&x) || !(0..h).contains(&y) {
                    return None;
                }
                if self.building {
                    // A building's arm (item 4302, §36.2): the gather
                    // point at the map point, `action` 0, `add_to_end`
                    // with shift or ctrl. A selection holding a patrol's
                    // launcher issues `launch_patrol`, which is not ours.
                    let launches = view.scene.buildings.iter().any(|b| {
                        self.selection.contains(&b.id)
                            && b.ty.is_some_and(|t| PATROL_LAUNCHERS.contains(&t))
                    });
                    if launches {
                        return None;
                    }
                    let cmd = Command::GatherPoint {
                        x,
                        y,
                        action: 0,
                        add_to_end: i32::from(self.mods.shift || self.mods.ctrl),
                    };
                    return Some((frame, play, vec![self.group(view.scene), cmd]));
                }
                // The trader arm (item 5410, §77.10), ahead of the plane's:
                // a leader that is a caravan searches for a city at the
                // press's point and at the release's. A first found is the
                // trade, or nothing when `verify_trade` refuses; none falls
                // through to the move. Both ends one city: the second is
                // −1 and keeps its slot (`8c77e0`–`8c77f9`).
                if view.leads_caravan(self.player, &self.selection)
                    && let Some(first) = view.city_near(Pos { x: x0, y: y0 })
                {
                    let found = view.city_near(Pos { x, y });
                    let second = found.filter(|&b| b != first);
                    if view.trade_refused(self.player, first, second) {
                        return None;
                    }
                    let cmd = Command::Trade {
                        ox: i32::from(first.o),
                        whom: i32::from(first.who),
                        oxx: second.map_or(-1, |b| i32::from(b.o)),
                        whose: found.map_or(-1, |b| i32::from(b.who)),
                        queued: self.map_queue(),
                    };
                    return Some((frame, play, vec![self.group(view.scene), cmd]));
                }
                let at = Pos { x, y };
                // A selection with a plane (`count(COUNT_DOMAIN, 4)`)
                // patrols to the point whatever the keys; ctrl is read
                // only without one (item 5399, §77.7, measured on a
                // packet).
                let cmd = if view.has_plane(&self.selection) {
                    Command::Patrol {
                        to_x: x,
                        to_y: y,
                        queued: self.map_queue() as i8,
                    }
                } else if self.mods.ctrl {
                    attack_to(at, self.map_queue())
                } else {
                    move_to(at, -1, -1, self.map_queue())
                };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Train(unit) => {
                if self.selection.is_empty() || !self.building {
                    return None;
                }
                let cmd = Command::QueueUp { unit, num: 1 };
                Some((frame, play, vec![self.group(view.scene), cmd]))
            }
            Event::Page(option) => {
                if self.selection.is_empty() || self.building {
                    return None;
                }
                self.page = turn(option, self.page, view.sim.map_or(3, pages_of));
                None
            }
            Event::Place(ty) => {
                if !self.selection.is_empty() && !self.building && self.may_place(ty, view.sim) {
                    self.garrisoning = false;
                    self.picking = None;
                    self.placing = Some(ty);
                }
                None
            }
            Event::Key(k) => {
                if self.selection.is_empty() {
                    return None;
                }
                // The keymap's defaults first (item 4868): `KeyMap::lookup`
                // walks the enum, whose seven entries come before any key
                // of ours they share.
                if let Some(ev) = self.keymapped(k, view.scene) {
                    return self.event(frame, ev, view);
                }
                // The form keys (item 5354, §65): entries 170 to 175, the
                // first on their keys.
                if let Some(form) = self.form_key(k, view.scene) {
                    return self.event(frame, Event::Form(form), view);
                }
                // The stance keys (item 5354, §65): entries 177 to 182,
                // after the defaults' shift T (176) and before every other
                // entry on their keys.
                if let Some(stance) = self.stance_key(k) {
                    return self.event(frame, Event::StanceTo(stance), view);
                }
                if self.building {
                    // `KeyMap::lookup`'s walk: the first entry on the whole
                    // key, ctrl and all, whose type the selection holds, in
                    // enum order (item 5347). Alt is on no typed entry.
                    let Mods { ctrl, alt, .. } = self.mods;
                    let typed = typed_rows()
                        .into_iter()
                        .filter(|r| r.1 == k && r.2 == ctrl && !alt)
                        .find(|r| holds_type(view.scene, &self.selection, r.3));
                    // The Airport's Y and E (item 5442, §90.4): 324 and 325,
                    // in the same walk, ahead of the Market's rows.
                    if let Some(entry) = self.air_key(k, view)
                        && typed.is_none_or(|r| entry < r.0)
                    {
                        return self.arm_air_key(entry, frame, view);
                    }
                    // The Market's keys (item 5376, §75), in the same walk.
                    if let Some((entry, good, buy)) = self.market_key(k, view.scene)
                        && typed.is_none_or(|r| entry < r.0)
                    {
                        return self.market_press(frame, good, buy, view);
                    }
                    // The Missile Silo's B (entry 330, item 5417, §80.8),
                    // after the typed entries on B before it.
                    if self.attack_ground_reach(k, view, typed.map(|r| r.0)) {
                        self.arm_attack_ground();
                        return None;
                    }
                    let (.., option, param) = typed?;
                    // `get_key_type`'s object; `issue_queue_up` issues
                    // nothing on `TYPE_NONE`.
                    let panel: Vec<Button> = self
                        .panel(view.scene, view.sim)
                        .into_iter()
                        .map(|(_, b)| b)
                        .collect();
                    let unit = key_type(view.sim, play as usize, option, param, &panel);
                    if unit < 0 {
                        return None;
                    }
                    let cmd = Command::QueueUp { unit, num: 1 };
                    Some((frame, play, vec![self.group(view.scene), cmd]))
                } else {
                    // The build page's keys and the page openers (item
                    // 5351, §63): `lookup` walks mode 1 first while a page
                    // is open, then mode 0.
                    if let Some((option, param)) = self.page_key(k) {
                        if option == OPTION_NEXT || option == OPTION_BACK {
                            self.page = turn(option, self.page, view.sim.map_or(3, pages_of));
                            return None;
                        }
                        // `get_key_type`'s object, then `Options::exec`'s
                        // arm of 0 to 2 with a type: the placement.
                        let panel: Vec<Button> = Vec::new();
                        let ty = key_type(view.sim, play as usize, option, param, &panel);
                        if self.may_place(ty, view.sim) {
                            self.garrisoning = false;
                            self.picking = None;
                            self.placing = Some(ty);
                        }
                        return None;
                    }
                    // `OPTION_ATTACK_GROUND` (item 5417, §80.8): entry 159,
                    // the first mode-0 entry on plain B, where the leader
                    // attacks the ground; ahead of the spell rows and ours'
                    // Barracks key.
                    if self.attack_ground_reach(k, view, None) {
                        self.arm_attack_ground();
                        return None;
                    }
                    // `OPTION_AIRSTRIKE` (item 5421, §80.9): entry 160,
                    // plain A on a group of planes alone, once 155 (not
                    // built) has failed.
                    if self.airstrike_reach(k, view) {
                        self.arm_airstrike();
                        return None;
                    }
                    // `OPTION_FORWARD` (item 5411, §80.6): entry 156, kind
                    // −3, the first mode-0 entry on plain F for every
                    // selection of units with members; ours' Farm key
                    // stood here.
                    if k == FORWARD_KEY && self.mods == Mods::default() {
                        return self.event(frame, Event::Advance { back: false }, view);
                    }
                    // Y and E on the air (item 5442, §90.4): 162, 165 and
                    // 166, after the page's mode 1 and ahead of the spell
                    // rows on Y and the opener 388.
                    if let Some(entry) = self.air_key(k, view) {
                        return self.arm_air_key(entry, frame, view);
                    }
                    // The spell keys (item 5372, §73): entries 377 to 386
                    // and 394 to 396, after the page's mode 1 and before
                    // the openers (388 to 391) but for To Arms and the
                    // Militia's, whose Q no opener holds.
                    if let Some(t) = self.spell_key(k, view.scene, view.sim) {
                        return self.event(frame, Event::Spell(t), view);
                    }
                    // `OPTION_REPAIR` (item 5433, §88.2): entry 392, plain V
                    // on a selection holding a citizen, after the spell
                    // rows on V (381, 386) and no opener's key.
                    if self.repair_reach(k, view.scene) {
                        self.arm_repair(view.scene);
                        return None;
                    }
                    if let Some(option) = self.page_opener(k, view.sim) {
                        let n = view.sim.map_or(3, pages_of);
                        self.page = turn(option, self.page, n);
                        return None;
                    }
                    let Mods { ctrl, alt, .. } = self.mods;
                    if ctrl || alt {
                        return None;
                    }
                    let &(_, ty) = BUILD_KEYS.iter().find(|(c, _)| *c == k)?;
                    if !self.may_place(ty, view.sim) {
                        return None;
                    }
                    self.garrisoning = false;
                    self.picking = None;
                    self.placing = Some(ty);
                    None
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rondata::free::FreeRunner;
    use rondata::script;

    /// The script's lobby, built from its choices, or why not.
    pub(crate) fn lobby() -> Result<FreeRunner, String> {
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let install = rondata::Install::new(&root);
        if !install.looks_valid() {
            return Err(format!("no install at {}", root.display()));
        }
        let path = crate::world::gamelog_dir().join(script::LOBBY_DUMP);
        if !path.is_file() {
            return Err(format!("no lobby at {}", path.display()));
        }
        let loaded = rondata::load::load(&install).map_err(|e| e.to_string())?;
        FreeRunner::from_lobby(&loaded, &path, sim::Tuning::RON).map_err(|e| e.to_string())
    }

    /// The camera the client opens with ([`crate::pinned_camera`]), or —
    /// `Some((target, z))` — the closer one: the same camera looked at the
    /// target at its ground height (`loc`, `loc_z_adjust`) and zoomed by
    /// [`CLOSER`] (`--zoom`).
    pub(crate) fn camera(at: Option<(Pos, i32)>) -> render::Camera {
        let mut c = crate::pinned_camera();
        if let Some((t, z)) = at {
            (c.loc_x, c.loc_y, c.loc_z_adjust) = (t.x as f32, t.y as f32, z as f32);
            c.parallel_distance /= CLOSER;
        }
        c
    }

    /// The closer camera's zoom: where one pixel's footprint on the ground
    /// at both targets is one integer point (stage 0's table).
    const CLOSER: f32 = 8.0;

    pub(crate) fn view<'a>(
        c: &render::Camera,
        scene: &'a Scene,
        terrain: &'a TerrainScene,
    ) -> View<'a> {
        View {
            matrix: c.to_screen_matrix(),
            screen: crate::pinned_screen(),
            size: None,
            scene,
            terrain,
            sim: None,
            cells: &[],
            bar: false,
        }
    }

    /// **Stage 0's table** (`docs/CLIENT_INPUT.md` §2), on each order's frame of
    /// the built start walked under the script: `(frame, object, its point
    /// and height, its pixel under the opening camera)`.
    type Object = (i32, i16, (i32, i32, i32), (i32, i32));
    const OBJECTS: [Object; 3] = [
        (30, script::SCOUT_OBJECT, (3480, 31896, 545), (1006, 629)),
        (60, script::CAPITAL, (3168, 30816, 536), (1127, 521)),
        (90, script::BUILDER, (4008, 28296, 511), (1655, 394)),
    ];
    /// Each target: `(frame, the script's point, its ground height, its
    /// pixel under the opening camera, the ground the inverse returns
    /// there, the footprint's points and extent; its pixel under the
    /// closer camera, and the footprint's points there)`.
    type Target = (
        i32,
        (i32, i32),
        i32,
        (i32, i32),
        (i32, i32),
        usize,
        (i32, i32),
        (i32, i32),
        usize,
    );
    const TARGETS: [Target; 2] = [
        (
            30,
            (5880, 31896),
            313,
            (1384, 862),
            (5883, 31896),
            39,
            (9, 9),
            (960, 540),
            1,
        ),
        (
            90,
            (3552, 29856),
            526,
            (1338, 478),
            (3554, 29860),
            46,
            (10, 10),
            (960, 541),
            1,
        ),
    ];

    pub(crate) fn object(scene: &Scene, o: i16) -> (Pos, i32) {
        let u = scene.units.iter().find(|u| u.id.who == 0 && u.id.o == o);
        let b = scene
            .buildings
            .iter()
            .find(|b| b.id.who == 0 && b.id.o == o);
        u.map(|u| (u.pos, u.z))
            .or(b.map(|b| (b.pos, b.z)))
            .expect("the script's object is on the map")
    }

    /// **Stage 0, pinned**: each object's pixel and each target's round
    /// trip, on the order's frame, under the opening camera and the closer
    /// one; and the height rule the inverse stands on, every unit of the
    /// scene at its tile's height. Seen red: the Scout's pixel pinned at
    /// (1006, 628).
    #[test]
    fn minted_stage_zero_pixels_and_round_trips() {
        let mut r = match lobby() {
            Ok(r) => r,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let orders = script::script();
        for (k, order) in orders.iter().enumerate() {
            while r.frame() < i64::from(order.0) {
                r.step();
            }
            let (scene, terrain) = (r.scene(None), r.terrain());
            let open = camera(None);
            let v = view(&open, &scene, &terrain);
            let stand = scene
                .units
                .iter()
                .filter(|u| v.ground_z(u.pos.x, u.pos.y) == u.z)
                .count();
            assert_eq!(stand, scene.units.len(), "frame {}", order.0);
            let (f, o, at, px) = OBJECTS[k];
            assert_eq!(f, order.0);
            let (pos, z) = object(&scene, o);
            assert_eq!((pos.x, pos.y, z), at, "frame {f}: object {o}");
            assert_eq!(
                v.pixel(pos.x, pos.y, z),
                px,
                "frame {f}: object {o}'s pixel"
            );
            for t in TARGETS.iter().filter(|t| t.0 == f) {
                let &(_, (x, y), tz, tp, back, n, ext, cp, cn) = t;
                assert_eq!(v.ground_z(x, y), tz);
                assert_eq!(v.pixel(x, y, tz), tp, "frame {f}: target's pixel");
                let b = ground_at(&v, tp.0, tp.1).unwrap();
                assert_eq!((b.x, b.y), back, "frame {f}: the inverse");
                let fp = footprint(&v, Pos { x, y }, 24);
                let span = |g: fn(&Pos) -> i32| {
                    fp.iter().map(g).max().unwrap() - fp.iter().map(g).min().unwrap() + 1
                };
                assert_eq!(fp.len(), n, "frame {f}: footprint");
                assert_eq!((span(|p| p.x), span(|p| p.y)), ext);
                assert!(fp.contains(&b), "the inverse is in the pixel's footprint");
                let close = camera(Some((Pos { x, y }, tz)));
                let cv = view(&close, &scene, &terrain);
                assert_eq!(cv.pixel(x, y, tz), cp, "frame {f}: target, closer");
                for p in [px, tp, cp] {
                    assert!(
                        (0..1920).contains(&p.0) && (0..1080).contains(&p.1),
                        "{p:?} off screen"
                    );
                }
                let cb = ground_at(&cv, cp.0, cp.1).unwrap();
                assert_eq!((cb.x, cb.y), (x, y), "frame {f}: the inverse, closer");
                assert_eq!(footprint(&cv, Pos { x, y }, 24).len(), cn);
            }
            r.issue(order);
        }
    }

    /// The events a person makes for the script, each at stage 0's pixel
    /// on the order's frame, the targets under `cam`'s camera.
    /// An event on a frame, under the opening camera or the closer one.
    pub(crate) type Scripted = (i32, Option<(Pos, i32)>, Event);

    ///
    /// The Scout's move is the minimap's (item 4194): a right press on it
    /// at the ground stage 0's inverse names under the event's camera — the
    /// script's point under the closer one, the clicked point under the
    /// opening one — whose `form`/`width` are the −1/−1 every file played
    /// before [`script::clicked_main_view`] carries. [`main_view_events`]
    /// is the same list with the move pressed on the main view.
    pub(crate) fn events(closer: bool) -> Vec<Scripted> {
        let o = |k: usize| OBJECTS[k].3;
        let (t0, t1) = (TARGETS[0], TARGETS[1]);
        let tp = |t: Target| {
            if closer { t.7 } else { t.3 }
        };
        let cam = |t: Target| closer.then_some((Pos { x: t.1.0, y: t.1.1 }, t.2));
        let named = if closer { t0.1 } else { t0.4 };
        vec![
            (
                30,
                None,
                Event::Press {
                    x: o(0).0,
                    y: o(0).1,
                },
            ),
            (30, cam(t0), Event::map_right_click(named.0, named.1)),
            (
                60,
                None,
                Event::Press {
                    x: o(1).0,
                    y: o(1).1,
                },
            ),
            (60, None, Event::Key('v')),
            (
                90,
                None,
                Event::Press {
                    x: o(2).0,
                    y: o(2).1,
                },
            ),
            // The Farm's button (item 5411: F is `OPTION_FORWARD` now).
            (90, None, Event::Place(417)),
            (
                90,
                cam(t1),
                Event::Press {
                    x: tp(t1).0,
                    y: tp(t1).1,
                },
            ),
        ]
    }

    /// **The clicked events on the main view** (item 4194): [`events`] at
    /// the opening camera with the Scout's move a right press at its
    /// target's pixel, (1384, 862), as the main view takes it.
    pub(crate) fn main_view_events() -> Vec<Scripted> {
        let mut e = events(false);
        let t0 = TARGETS[0];
        e[1] = (
            30,
            None,
            Event::RightPress {
                x: t0.3.0,
                y: t0.3.1,
            },
        );
        e
    }

    /// The events through the layer on the walk, each minted order issued
    /// to the walk as it is made; the orders, and the walk at frame 299.
    fn mint(closer: bool) -> Option<(Vec<Order>, FreeRunner)> {
        mint_events(events(closer))
    }

    /// [`mint`] on any list of events.
    fn mint_events(events: Vec<Scripted>) -> Option<(Vec<Order>, FreeRunner)> {
        mint_with(events, |input, frame, ev, view| {
            input.event(frame, ev, view)
        })
    }

    /// [`mint_events`] with each event handed to `through` (the layer
    /// alone, or the HUD and then the layer: item 4197).
    pub(crate) fn mint_with(
        events: Vec<Scripted>,
        through: impl FnMut(&mut Input, i32, Event, &View) -> Option<Order>,
    ) -> Option<(Vec<Order>, FreeRunner)> {
        mint_on(events, false, through)
    }

    /// [`mint_with`] with the walk's sim in every view, as the window hands
    /// the HUD its view (`main.rs`): the panels drawn are the original's,
    /// a citizen's standard panel among them (item 4352).
    pub(crate) fn mint_with_sim(
        events: Vec<Scripted>,
        through: impl FnMut(&mut Input, i32, Event, &View) -> Option<Order>,
    ) -> Option<(Vec<Order>, FreeRunner)> {
        mint_on(events, true, through)
    }

    fn mint_on(
        events: Vec<Scripted>,
        with_sim: bool,
        through: impl FnMut(&mut Input, i32, Event, &View) -> Option<Order>,
    ) -> Option<(Vec<Order>, FreeRunner)> {
        mint_beside(events, &[], with_sim, through)
    }

    /// [`mint_with_sim`] with `foreign`'s packages issued on their frames
    /// beside the events, each before the events of its frame: another
    /// slot's orders, which no event of slot 0's client mints (item 4383,
    /// the computer's attack). They are the script's, not minted, and the
    /// count says so.
    pub(crate) fn mint_with_sim_beside(
        events: Vec<Scripted>,
        foreign: &[Order],
        through: impl FnMut(&mut Input, i32, Event, &View) -> Option<Order>,
    ) -> Option<(Vec<Order>, FreeRunner)> {
        mint_beside(events, foreign, true, through)
    }

    fn mint_beside(
        events: Vec<Scripted>,
        foreign: &[Order],
        with_sim: bool,
        mut through: impl FnMut(&mut Input, i32, Event, &View) -> Option<Order>,
    ) -> Option<(Vec<Order>, FreeRunner)> {
        let mut foreign = foreign.iter().peekable();
        let mut r = match lobby() {
            Ok(r) => r,
            Err(e) => {
                println!("skipping: {e}");
                return None;
            }
        };
        let mut input = Input::new(0);
        let mut out = Vec::new();
        for (frame, at, ev) in events {
            while let Some(o) = foreign.next_if(|o| o.0 <= frame) {
                while r.frame() < i64::from(o.0) {
                    r.step();
                }
                r.issue(o);
                out.push(o.clone());
            }
            while r.frame() < i64::from(frame) {
                r.step();
            }
            // The issuing slot's own sight: what the fog hides is no
            // target (item 4202).
            let (scene, terrain) = (r.scene(Some(input.player)), r.terrain());
            let c = camera(at);
            let v = View {
                sim: with_sim.then(|| r.sim()),
                cells: &[],
                ..view(&c, &scene, &terrain)
            };
            if let Some(order) = through(&mut input, frame, ev, &v) {
                r.issue(&order);
                out.push(order);
            }
        }
        while r.frame() < 299 {
            r.step();
        }
        Some((out, r))
    }

    /// Orders whose every field is the script's, and where one parts, each
    /// coordinate's distance from the script's.
    fn count(ours: &[Order]) -> (usize, Vec<(i32, i32, i32)>) {
        let script = script::script();
        assert_eq!(ours.len(), script.len(), "one order per scripted order");
        let mut parts = Vec::new();
        let whole = ours
            .iter()
            .zip(&script)
            .filter(|(a, b)| {
                let at = |o: &Order| match o.2[1] {
                    Command::MoveTo { to_x, to_y, .. } => Some((to_x, to_y)),
                    Command::Build { x, y, .. } => Some((x, y)),
                    _ => None,
                };
                if let (Some(p), Some(q)) = (at(a), at(b))
                    && p != q
                {
                    parts.push((a.0, p.0 - q.0, p.1 - q.1));
                }
                a == b
            })
            .count();
        (whole, parts)
    }

    /// **`INPUT_MINTED`** (`docs/CLIENT_INPUT.md` §3): the script's three orders
    /// minted from events at stage 0's pixels, the targets clicked under
    /// the closer camera, of 3. Was 0 (no input layer), now 3.
    const INPUT_MINTED: usize = 3;
    /// The same events with every target clicked under the camera the
    /// client opens with: the `queue_up` whole, the move and the build each
    /// one pixel's rounding off the script — `(frame, dx, dy)`.
    const INPUT_MINTED_OPENING: (usize, [(i32, i32, i32); 2]) = (1, [(30, 3, 0), (90, 2, 4)]);
    /// The minted file the original played (`docs/RECGAME.md` §9.1).
    pub(crate) const MINTED_RCX: &str =
        "ron-golden/recordings/item4059-minted-greatlakes-24000.rcx";
    const MINTED_RCX_BYTES: usize = 59_280;

    /// **The count**: synthetic events through the layer mint the script's
    /// orders field for field, the file written from them is the file the
    /// original played byte for byte, and the walk that took them stands
    /// where the script's effects put it on frame 299 (`docs/RECGAME.md`
    /// §9.3: the Scout on its point, the Farm's site `0/2007` at
    /// (3456, 29760)). Seen red: `INPUT_MINTED_OPENING`'s orders written in
    /// the file's place part from its bytes.
    #[test]
    fn minted_from_events_the_script_s_orders() {
        let Some((ours, r)) = mint(true) else { return };
        let (whole, parts) = count(&ours);
        assert_eq!((whole, parts), (INPUT_MINTED, vec![]), "{ours:?}");
        assert_eq!(ours, script::script());
        let scene = r.scene(None);
        let scout = object(&scene, script::SCOUT_OBJECT).0;
        assert_eq!((scout.x, scout.y), (script::SCOUT_TO.x, script::SCOUT_TO.y));
        let site = object(&scene, 2007).0;
        assert_eq!((site.x, site.y), (3456, 29760));

        let home = std::env::var_os("HOME").unwrap_or_default();
        let path = std::path::Path::new(&home).join(MINTED_RCX);
        let Ok(file) = std::fs::read(&path) else {
            println!("skipping the bytes: no {}", path.display());
            return;
        };
        assert_eq!(file.len(), MINTED_RCX_BYTES);
        let rec = rondata::recgame::read(&path.to_string_lossy()).unwrap();
        let written = |orders: &[Order]| {
            let last = rec.packages.last().unwrap().frame;
            let mut ours = rec.clone();
            ours.packages =
                rondata::recgame::minted_packages(Input::default().leader_options(0), orders, last)
                    .unwrap();
            rondata::recgame::write_gz(&ours)
        };
        assert!(written(&ours) == file, "the file from the minted orders");
        let (opening, _) = mint(false).unwrap();
        assert!(
            written(&opening) != file,
            "the opening camera's orders are not the file's"
        );
    }

    /// The same events with the targets clicked under the opening camera:
    /// one order whole, the two with a coordinate each off by the pixel's
    /// rounding, the Farm's site still snapped to the script's.
    #[test]
    fn minted_from_events_under_the_opening_camera() {
        let Some((ours, r)) = mint(false) else { return };
        let (whole, parts) = count(&ours);
        assert_eq!(
            (whole, parts),
            (INPUT_MINTED_OPENING.0, INPUT_MINTED_OPENING.1.to_vec())
        );
        let scene = r.scene(None);
        let site = object(&scene, 2007).0;
        assert_eq!((site.x, site.y), (3456, 29760));
    }

    /// **`INPUT_CLICKED`** (`docs/CLIENT_INPUT.md` §5, item 4149; §9, item
    /// 4194): the same seven events, every target clicked under the
    /// opening camera at the pixel the script's own target projects to and
    /// the Scout's move pressed on the main view, mint
    /// [`script::clicked_main_view`] field for field, of 3. Was 0 (no
    /// clicked script); 3 of 3 on [`script::clicked`] while one unit's move
    /// kept the minimap's −1/−1; 3 of 3 on the main view's file since item
    /// 4194, where [`script::clicked`] counts 2 (the move's `form`/`width`).
    const INPUT_CLICKED: usize = 3;
    /// [`script::clicked`] against the main view's events: the move parts
    /// on `form`/`width` alone (item 4194; "fails today" was the layer
    /// minting −1/−1).
    const INPUT_CLICKED_MINIMAP_ON_MAIN: usize = 2;
    /// The clicked file (`docs/CLIENT_INPUT.md` §5): the minted file's
    /// lobby, `leader_options` and closing frame with the clicked orders,
    /// written by rondata's `the_clicked_minted_packages_round_trip` under
    /// `RON_RCX_OUT`; the file the original's playback takes open (run
    /// 1563).
    pub(crate) const CLICKED_RCX: &str =
        "ron-golden/recordings/item4149-clicked-greatlakes-24000.rcx";
    pub(crate) const CLICKED_RCX_BYTES: usize = 59_280;
    /// The main view's clicked file (item 4194, `docs/CLIENT_INPUT.md` §9):
    /// [`CLICKED_RCX`] with the move's `form`/`width` (0, 50), written by
    /// rondata's `the_clicked_main_view_minted_packages_round_trip` under
    /// `RON_RCX_OUT`; the file run1572 takes open.
    pub(crate) const CLICKED_MAIN_RCX: &str =
        "ron-golden/recordings/item4194-clicked-main-view-greatlakes-24000.rcx";
    pub(crate) const CLICKED_MAIN_RCX_BYTES: usize = 59_278;

    /// The file the lobby's recording makes with `orders`' packages.
    fn written(orders: &[Order]) -> Option<Vec<u8>> {
        let home = std::env::var_os("HOME").unwrap_or_default();
        let path = std::path::Path::new(&home).join(MINTED_RCX);
        let rec = rondata::recgame::read(&path.to_string_lossy()).ok()?;
        let last = rec.packages.last().unwrap().frame;
        let mut w = rec.clone();
        w.packages =
            rondata::recgame::minted_packages(Input::default().leader_options(0), orders, last)
                .unwrap();
        Some(rondata::recgame::write_gz(&w))
    }

    /// **The clicked count**: the main view's events at the opening camera
    /// mint the main view's clicked script, every field; the walk that took
    /// them stands on frame 299 with the Scout on its clicked point and the
    /// Farm's site `0/2007` where the first script's stands; and the file
    /// written from them is the main view's clicked file byte for byte, not
    /// the played clicked file. The minimap's list mints [`script::clicked`]
    /// whole and writes the played file (item 4194).
    #[test]
    fn minted_clicked_at_the_opening_camera() {
        let Some((ours, r)) = mint_events(main_view_events()) else {
            return;
        };
        let main = script::clicked_main_view();
        let whole = |a: &[Order], b: &[Order]| a.iter().zip(b).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole(&ours, &main)),
            (main.len(), INPUT_CLICKED),
            "{ours:?}"
        );
        assert_eq!(ours, main);
        assert_eq!(
            whole(&ours, &script::clicked()),
            INPUT_CLICKED_MINIMAP_ON_MAIN,
            "the played clicked script against the main view's events"
        );
        let scene = r.scene(None);
        let scout = object(&scene, script::SCOUT_OBJECT).0;
        assert_eq!(
            (scout.x, scout.y),
            (script::CLICKED_SCOUT_TO.x, script::CLICKED_SCOUT_TO.y)
        );
        let site = object(&scene, 2007).0;
        assert_eq!((site.x, site.y), (3456, 29760));
        let (minimap, _) = mint(false).unwrap();
        assert_eq!(minimap, script::clicked(), "the minimap's list");

        let home = std::env::var_os("HOME").unwrap_or_default();
        let read = |p: &str| std::fs::read(std::path::Path::new(&home).join(p));
        let (Ok(played), Ok(file)) = (read(CLICKED_RCX), read(CLICKED_MAIN_RCX)) else {
            println!("skipping the bytes: no {CLICKED_RCX} or {CLICKED_MAIN_RCX}");
            return;
        };
        assert_eq!(
            (played.len(), file.len()),
            (CLICKED_RCX_BYTES, CLICKED_MAIN_RCX_BYTES)
        );
        let w = written(&ours).unwrap();
        assert!(w == file, "the file from the main view's clicked orders");
        assert!(w != played, "the main view's file is not the played one");
        assert!(
            written(&minimap).unwrap() == played,
            "the minimap's list writes the played clicked file"
        );
    }

    /// **Stage 0 of the right presses** (`docs/CLIENT_INPUT.md` §6), on each
    /// press's frame of the walk under the clicked script, under the opening
    /// camera: `(frame, the unit pressed, its anchor's pixel, the building
    /// right-pressed, its anchor's pixel, what the layer reads there)`.
    pub(crate) type Right = (i32, i16, (i32, i32), i16, (i32, i32), Hit);
    pub(crate) const RIGHT: [Right; 2] = [
        (
            script::RIGHT_BUILD_FRAME,
            script::HELPER,
            (1678, 468),
            script::FARM_SITE,
            (1338, 463),
            Hit::Own {
                id: ObjId {
                    who: 0,
                    o: script::FARM_SITE,
                },
                active: false,
                damaged: true,
                room: Some(true),
            },
        ),
        (
            script::RIGHT_GATHER_FRAME,
            script::TRAINED,
            (976, 602),
            script::WOODCUTTER,
            (1640, 438),
            Hit::Own {
                id: ObjId {
                    who: 0,
                    o: script::WOODCUTTER,
                },
                active: true,
                damaged: false,
                room: Some(true),
            },
        ),
    ];

    /// The clicked script's seven events, then each right press: a press on
    /// its unit and a right press on its building, at [`RIGHT`]'s pixels.
    pub(crate) fn right_events() -> Vec<Scripted> {
        let mut e = events(false);
        for (frame, _, unit, _, building, _) in RIGHT {
            e.push((
                frame,
                None,
                Event::Press {
                    x: unit.0,
                    y: unit.1,
                },
            ));
            e.push((
                frame,
                None,
                Event::RightPress {
                    x: building.0,
                    y: building.1,
                },
            ));
        }
        e
    }

    /// **`INPUT_RIGHT_PRESSED`** (`docs/CLIENT_INPUT.md` §6, item 4179): the
    /// clicked script's events and two right presses on objects, under the
    /// opening camera, mint [`script::right_pressed`] field for field, of 5.
    /// Was 0 (no right press on an object).
    const INPUT_RIGHT_PRESSED: usize = 5;

    /// **The right-pressed count**: stage 0's pixels pinned on each press's
    /// frame (each anchor's, and what the layer reads under the building's),
    /// the events mint the right-pressed script, and on 299 the walk that
    /// took them holds the helper's and the trained Citizen's orders as
    /// the orders put them.
    #[test]
    fn minted_right_pressed_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let clicked = script::clicked();
        let mut next = 0;
        let mut stage = Vec::new();
        for (frame, unit, _, building, _, _) in RIGHT {
            while r.frame() < i64::from(frame) {
                while next < clicked.len() && i64::from(clicked[next].0) == r.frame() {
                    r.issue(&clicked[next]);
                    next += 1;
                }
                r.step();
            }
            let (scene, terrain) = (r.scene(None), r.terrain());
            let c = camera(None);
            let v = view(&c, &scene, &terrain);
            let (u, uz) = object(&scene, unit);
            let (b, bz) = object(&scene, building);
            let up = v.pixel(u.x, u.y, uz);
            let bp = v.pixel(b.x, b.y, bz);
            stage.push((
                frame,
                unit,
                up,
                building,
                bp,
                v.target(0, bp.0, bp.1).unwrap(),
            ));
        }
        assert_eq!(stage, RIGHT.to_vec(), "stage 0 of the right presses");

        let Some((ours, r)) = mint_events(right_events()) else {
            return;
        };
        let right = script::right_pressed();
        let whole = ours.iter().zip(&right).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (right.len(), INPUT_RIGHT_PRESSED),
            "{ours:?}"
        );
        assert_eq!(ours, right);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(clicked_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(CLICKED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(RIGHT_PRESSED_RCX)),
        ) else {
            println!("skipping the bytes: no {CLICKED_RCX} or {RIGHT_PRESSED_RCX}");
            return;
        };
        assert_eq!(file.len(), RIGHT_PRESSED_RCX_BYTES);
        let path = std::path::Path::new(&home).join(MINTED_RCX);
        let rec = rondata::recgame::read(&path.to_string_lossy()).unwrap();
        let last = rec.packages.last().unwrap().frame;
        let mut written = rec.clone();
        written.packages =
            rondata::recgame::minted_packages(Input::default().leader_options(0), &ours, last)
                .unwrap();
        let written = rondata::recgame::write_gz(&written);
        assert!(written == file, "the file from the right-pressed orders");
        assert!(written != clicked_file, "not the clicked file");
    }

    /// The right-pressed file (`docs/CLIENT_INPUT.md` §6): the clicked file's
    /// lobby, `leader_options` and closing frame with the right-pressed
    /// orders, written by rondata's `the_right_pressed_minted_packages_round_trip`
    /// under `RON_RCX_OUT`; the file the original's playback takes open
    /// (run 1568).
    const RIGHT_PRESSED_RCX: &str =
        "ron-golden/recordings/item4179-right-pressed-greatlakes-24000.rcx";
    const RIGHT_PRESSED_RCX_BYTES: usize = 59_312;

    /// **Stage 0 of the box** (item 4180, `docs/CLIENT_INPUT.md` §7.2), on
    /// frame 240 of the walk under the right-pressed script, at the
    /// opening camera: the drag's corners, each boxed unit's anchor, the
    /// nearest anchor of slot 0's other units to the grown rectangle, the
    /// right press's pixel and the ground the layer reads there.
    const BOX_DRAG: ((i32, i32), (i32, i32)) = ((740, 450), (910, 610));
    const BOX_ANCHORS: [(i16, (i32, i32)); 3] = [(3, (886, 587)), (4, (765, 522)), (5, (795, 473))];
    /// The nearest other unit of slot 0 on 240, and its anchor: `0/6`,
    /// walking to the Woodcutter's camp, 245 px right of the grown box.
    const BOX_NEAREST_OUT: (i16, (i32, i32)) = (6, (1185, 616));
    const BOX_RIGHT: (i32, i32) = (700, 600);

    /// The right-pressed events, then the box: a drag round [`BOX_ANCHORS`]
    /// and a right press on the ground at [`BOX_RIGHT`].
    fn box_events() -> Vec<Scripted> {
        let mut e = right_events();
        let ((x0, y0), (x1, y1)) = BOX_DRAG;
        e.push((script::BOX_FRAME, None, Event::Drag { x0, y0, x1, y1 }));
        e.push((
            script::BOX_FRAME,
            None,
            Event::RightPress {
                x: BOX_RIGHT.0,
                y: BOX_RIGHT.1,
            },
        ));
        e
    }

    /// **`INPUT_BOXED`** (item 4180): the right-pressed events and a box
    /// moved, under the opening camera, mint [`script::boxed`] field for
    /// field, of 6. Was 0 (no box, no group of more than one unit).
    const INPUT_BOXED: usize = 6;

    /// **The boxed count**: stage 0's pixels pinned on 240, the box takes
    /// the three Citizens in object order and nothing else, the right press
    /// reads the ground and their formation, and the events mint the boxed
    /// script; the file written from the orders is the boxed file. Seen
    /// red: the script's `BOX_WIDTH` set to −1 gave 5 of 6.
    #[test]
    fn minted_boxed_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let right = script::right_pressed();
        let mut next = 0;
        while r.frame() < i64::from(script::BOX_FRAME) {
            while next < right.len() && i64::from(right[next].0) == r.frame() {
                r.issue(&right[next]);
                next += 1;
            }
            r.step();
        }
        let (scene, terrain) = (r.scene(None), r.terrain());
        let c = camera(None);
        let v = view(&c, &scene, &terrain);
        let anchors: Vec<_> = script::BOXED
            .iter()
            .map(|&o| {
                let (p, z) = object(&scene, o);
                (o, v.pixel(p.x, p.y, z))
            })
            .collect();
        assert_eq!(anchors, BOX_ANCHORS.to_vec(), "the boxed anchors");
        let ((x0, y0), (x1, y1)) = BOX_DRAG;
        let grown = |(x, y): (i32, i32)| {
            (x - (x0.min(x1) - BOX_MARGIN))
                .min(x0.max(x1) + BOX_MARGIN - x)
                .min((y - (y0.min(y1) - BOX_MARGIN)).min(y0.max(y1) + BOX_MARGIN - y))
        };
        let nearest = scene
            .units
            .iter()
            .filter(|u| u.id.who == 0 && !script::BOXED.contains(&u.id.o))
            .map(|u| (u.id.o, v.pixel(u.pos.x, u.pos.y, u.z)))
            .max_by_key(|&(_, p)| grown(p))
            .unwrap();
        assert_eq!(nearest, BOX_NEAREST_OUT, "the nearest unit left out");
        assert!(grown(nearest.1) < 0, "outside the grown box");
        let ids: Vec<i16> = v
            .boxed_seen(0, true, BOX_DRAG.0, BOX_DRAG.1, no_volumes())
            .iter()
            .map(|id| id.o)
            .collect();
        assert_eq!(ids, script::BOXED.to_vec(), "the box takes the three");
        let members: Vec<_> = script::BOXED
            .iter()
            .map(|&o| {
                scene
                    .units
                    .iter()
                    .find(|u| u.id.who == 0 && u.id.o == o)
                    .unwrap()
            })
            .map(|u| (u.type_index, u.form, u.form_width))
            .collect();
        assert_eq!(members, vec![(50, 9, -1); 3], "TI, form, form_width");
        assert_eq!(v.target(0, BOX_RIGHT.0, BOX_RIGHT.1), None, "the ground");
        let at = ground_at(&v, BOX_RIGHT.0, BOX_RIGHT.1).unwrap();
        assert_eq!(at, script::BOX_TO, "the ground under the right press");
        drop(r);

        let Some((ours, r)) = mint_events(box_events()) else {
            return;
        };
        let boxed = script::boxed();
        let whole = ours.iter().zip(&boxed).filter(|(a, b)| a == b).count();
        assert_eq!((ours.len(), whole), (boxed.len(), INPUT_BOXED), "{ours:?}");
        assert_eq!(ours, boxed);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(right_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(RIGHT_PRESSED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(BOXED_RCX)),
        ) else {
            println!("skipping the bytes: no {RIGHT_PRESSED_RCX} or {BOXED_RCX}");
            return;
        };
        assert_eq!(file.len(), BOXED_RCX_BYTES);
        let path = std::path::Path::new(&home).join(MINTED_RCX);
        let rec = rondata::recgame::read(&path.to_string_lossy()).unwrap();
        let last = rec.packages.last().unwrap().frame;
        let mut written = rec.clone();
        written.packages =
            rondata::recgame::minted_packages(Input::default().leader_options(0), &ours, last)
                .unwrap();
        let written = rondata::recgame::write_gz(&written);
        assert!(written == file, "the file from the boxed orders");
        assert!(written != right_file, "not the right-pressed file");
    }

    /// The boxed file (`docs/CLIENT_INPUT.md` §7.3), written by rondata's
    /// `the_boxed_minted_packages_round_trip` under `RON_RCX_OUT`; the file
    /// the original's playback takes open (run 1569).
    const BOXED_RCX: &str = "ron-golden/recordings/item4180-boxed-greatlakes-24000.rcx";
    const BOXED_RCX_BYTES: usize = 59_338;

    /// **Stage 0 of the attacked script** (item 4195, `docs/CLIENT_INPUT.md`
    /// §8.2): on each package's frame of the walk under
    /// [`script::attacked`], the anchor each press and the right press land
    /// on at the opening camera, `(frame, (who, o), pixel)`. Every one is on
    /// the 1920×1080 screen, so the script's camera is the client's own.
    /// An anchor of the attacked script: `(frame, (who, o), pixel)`.
    type AttackAnchor = (i32, (u8, i16), (i32, i32));
    const ATTACK_ANCHORS: [AttackAnchor; 5] = [
        (
            script::ATTACK_RESEARCH_FRAME,
            (0, script::LIBRARY_OBJECT),
            (1006, 397),
        ),
        (
            script::BARRACKS_FRAME,
            (0, script::BARRACKS_BUILDER),
            (735, 523),
        ),
        (
            script::TRAIN_FRAME,
            (0, script::BARRACKS_OBJECT),
            (614, 458),
        ),
        (script::ATTACK_FRAME, (0, script::SLINGER), (509, 513)),
        (script::ATTACK_FRAME, script::ATTACKED, (1645, 884)),
    ];
    /// The Barracks' drop pixel: the pixel of (1248, 32160) at the opening
    /// camera, whose ground under the layer's inverse is
    /// [`script::BARRACKS_AT`].
    const BARRACKS_DROP: (i32, i32) = (614, 475);

    /// The boxed events, then the fifth script's: a press on the Library
    /// and `a`; a press on the idle Citizen, `b` and a press at the drop
    /// pixel; a press on the Barracks and `s`; a press on the Slinger and a
    /// right press on slot 1's Scout.
    fn attack_events() -> Vec<Scripted> {
        let mut e = box_events();
        let press = |k: usize| {
            let (f, _, (x, y)) = ATTACK_ANCHORS[k];
            (f, None, Event::Press { x, y })
        };
        let (fa, _, (ax, ay)) = ATTACK_ANCHORS[4];
        e.extend([
            press(0),
            (script::ATTACK_RESEARCH_FRAME, None, Event::Key('w')),
            press(1),
            (script::BARRACKS_FRAME, None, Event::Key('b')),
            (
                script::BARRACKS_FRAME,
                None,
                Event::Press {
                    x: BARRACKS_DROP.0,
                    y: BARRACKS_DROP.1,
                },
            ),
            press(2),
            (script::TRAIN_FRAME, None, Event::Key('g')),
            press(3),
            (fa, None, Event::RightPress { x: ax, y: ay }),
        ]);
        e
    }

    /// **`INPUT_ATTACKED`** (item 4195): the boxed events and the fifth
    /// script's, under the opening camera, mint [`script::attacked`] field
    /// for field, of 10. Was 0 (no file carried an attack).
    const INPUT_ATTACKED: usize = 10;

    /// **The attacked count**: stage 0's anchors pinned on each package's
    /// frame, the drop pixel's ground, and what the right press finds under
    /// it — slot 1's Scout, an enemy unit, and nothing else within the pick;
    /// then the events mint the attacked script, and the file written from
    /// the orders is the attacked file. Seen red: the script's attack
    /// `ignore` set to 1 gave 9 of 10.
    #[test]
    fn minted_attacked_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let attacked = script::attacked();
        let c = camera(None);
        let mut next = 0;
        let mut anchors = Vec::new();
        for f in 0..=script::ATTACK_FRAME {
            if ATTACK_ANCHORS.iter().any(|a| a.0 == f) {
                let (scene, terrain) = (r.scene(Some(0)), r.terrain());
                let v = view(&c, &scene, &terrain);
                for &(af, (who, o), _) in ATTACK_ANCHORS.iter().filter(|a| a.0 == f) {
                    let u = scene.units.iter().find(|u| u.id == ObjId { who, o });
                    let b = scene.buildings.iter().find(|b| b.id == ObjId { who, o });
                    let (p, z) = u.map(|u| (u.pos, u.z)).or(b.map(|b| (b.pos, b.z))).unwrap();
                    anchors.push((af, (who, o), v.pixel(p.x, p.y, z)));
                }
                if f == script::BARRACKS_FRAME {
                    let p = Pos { x: 1248, y: 32160 };
                    assert_eq!(v.pixel(p.x, p.y, v.ground_z(p.x, p.y)), BARRACKS_DROP);
                    let at = ground_at(&v, BARRACKS_DROP.0, BARRACKS_DROP.1);
                    assert_eq!(at, Some(script::BARRACKS_AT), "the drop pixel's ground");
                }
                if f == script::ATTACK_FRAME {
                    let (_, (who, o), (x, y)) = ATTACK_ANCHORS[4];
                    assert_eq!(
                        v.target(0, x, y),
                        Some(Hit::Enemy {
                            id: ObjId { who, o },
                            unit: true
                        }),
                        "the right press finds slot 1's Scout"
                    );
                    let slinger = scene
                        .units
                        .iter()
                        .find(|u| u.id.who == 0 && u.id.o == script::SLINGER);
                    assert_eq!(slinger.map(|u| u.type_index), Some(script::SLINGERS_TYPE));
                    let scout = scene
                        .units
                        .iter()
                        .find(|u| u.id == ObjId { who, o })
                        .unwrap();
                    assert_eq!((scout.type_index, scout.health), (69, 50), "TI, hp");
                }
            }
            while next < attacked.len() && attacked[next].0 == f {
                r.issue(&attacked[next]);
                next += 1;
            }
            r.step();
        }
        assert_eq!(anchors, ATTACK_ANCHORS.to_vec(), "stage 0's anchors");
        drop(r);

        let Some((ours, r)) = mint_events(attack_events()) else {
            return;
        };
        let whole = ours.iter().zip(&attacked).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (attacked.len(), INPUT_ATTACKED),
            "{ours:?}"
        );
        assert_eq!(ours, attacked);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(boxed_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(BOXED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(ATTACKED_RCX)),
        ) else {
            println!("skipping the bytes: no {BOXED_RCX} or {ATTACKED_RCX}");
            return;
        };
        assert_eq!(file.len(), ATTACKED_RCX_BYTES);
        let path = std::path::Path::new(&home).join(MINTED_RCX);
        let rec = rondata::recgame::read(&path.to_string_lossy()).unwrap();
        let last = rec.packages.last().unwrap().frame;
        let mut written = rec.clone();
        written.packages =
            rondata::recgame::minted_packages(Input::default().leader_options(0), &ours, last)
                .unwrap();
        let written = rondata::recgame::write_gz(&written);
        assert!(written == file, "the file from the attacked orders");
        assert!(written != boxed_file, "not the boxed file");
    }

    /// The attacked file (`docs/CLIENT_INPUT.md` §8), written by rondata's
    /// `the_attacked_minted_packages_round_trip` under `RON_RCX_OUT`; the
    /// file the original's playback takes open (run 1571).
    const ATTACKED_RCX: &str = "ron-golden/recordings/item4195-attacked-greatlakes-24000.rcx";
    const ATTACKED_RCX_BYTES: usize = 59_404;

    /// **Stage 0 of the followed script** (item 4202, `docs/CLIENT_INPUT.md`
    /// §10): on the fog press's frame and the follow's, under
    /// [`script::followed`], the anchor each press and right press lands on
    /// at the opening camera, `(frame, (who, o), pixel)`.
    const FOLLOW_ANCHORS: [AttackAnchor; 4] = [
        (script::FOG_FRAME, (0, script::SCOUT_OBJECT), (1384, 862)),
        (script::FOG_FRAME, script::ATTACKED, (1652, 882)),
        (script::FOLLOW_FRAME, (0, script::SCOUT_OBJECT), (1399, 860)),
        (script::FOLLOW_FRAME, script::ATTACKED, (1637, 883)),
    ];

    /// The attacked events with the Scout's two presses: on
    /// [`script::FOG_FRAME`] a press on it and a right press on `1/0`, which
    /// the fog hides; on [`script::FOLLOW_FRAME`] the same on the seen
    /// `1/0`.
    fn follow_events() -> Vec<Scripted> {
        let mut e = attack_events();
        let ev = |k: usize, right: bool| {
            let (f, _, (x, y)) = FOLLOW_ANCHORS[k];
            let ev = if right {
                Event::RightPress { x, y }
            } else {
                Event::Press { x, y }
            };
            (f, None, ev)
        };
        let at = e
            .iter()
            .position(|s| s.0 == script::ATTACK_FRAME)
            .expect("the attack's press");
        e.splice(at..at, [ev(0, false), ev(1, true)]);
        e.extend([ev(2, false), ev(3, true)]);
        e
    }

    /// **`INPUT_FOLLOWED`** (item 4202): the attacked events and the
    /// Scout's four, under the opening camera, mint [`script::followed`]
    /// field for field, of 12. Was 10: the layer minted the fog press as an
    /// attack, wanting `is_seen`, and the follow as an attack, wanting
    /// `COUNT_ATTACK`.
    const INPUT_FOLLOWED: usize = 12;

    /// **The followed count**: stage 0's anchors on the two frames; on the
    /// fog press's frame `1/0` is under the pixel and unseen, so the right
    /// press finds nothing and names the ground; on the follow's it is
    /// seen, and the Scout has no attack; then the events mint the followed
    /// script, and the file written from them is the followed file.
    #[test]
    fn minted_followed_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let followed = script::followed();
        let c = camera(None);
        let mut next = 0;
        let mut anchors = Vec::new();
        for f in 0..=script::FOLLOW_FRAME {
            if FOLLOW_ANCHORS.iter().any(|a| a.0 == f) {
                let (scene, terrain) = (r.scene(Some(0)), r.terrain());
                let v = view(&c, &scene, &terrain);
                for &(af, (who, o), _) in FOLLOW_ANCHORS.iter().filter(|a| a.0 == f) {
                    let u = scene
                        .units
                        .iter()
                        .find(|u| u.id == ObjId { who, o })
                        .unwrap();
                    anchors.push((af, (who, o), v.pixel(u.pos.x, u.pos.y, u.z)));
                }
                let (who, o) = script::ATTACKED;
                let enemy = scene
                    .units
                    .iter()
                    .find(|u| u.id == ObjId { who, o })
                    .unwrap();
                let scout = scene
                    .units
                    .iter()
                    .find(|u| {
                        u.id == ObjId {
                            who: 0,
                            o: script::SCOUT_OBJECT,
                        }
                    })
                    .unwrap();
                let (ex, ey) = v.pixel(enemy.pos.x, enemy.pos.y, enemy.z);
                println!(
                    "FOLLOW STAGE0 f{f} enemy {:?} seen {} scout {:?} attacks {} target {:?} ground {:?} form {:?}",
                    enemy.pos,
                    enemy.seen,
                    scout.pos,
                    scout.attacks,
                    v.target(0, ex, ey),
                    ground_at(&v, ex, ey),
                    v.formation(&[scout.id])
                );
                assert_eq!(scout.type_index, 69, "the Scout");
                assert!(!scout.attacks, "a Scout has no attack");
                if f == script::FOG_FRAME {
                    assert!(!enemy.seen, "the fog hides 1/0");
                    assert_eq!(v.target(0, ex, ey), None, "the press finds nothing");
                    assert_eq!(ground_at(&v, ex, ey), Some(script::FOG_TO));
                    // Seen, the same pixel would draw the follow: the fog
                    // test is what turns it into a move.
                    let mut lit = scene.clone();
                    lit.units.iter_mut().for_each(|u| u.seen = true);
                    let lv = view(&c, &lit, &terrain);
                    assert_eq!(
                        lv.target(0, ex, ey),
                        Some(Hit::Enemy {
                            id: enemy.id,
                            unit: true
                        })
                    );
                } else {
                    assert!(enemy.seen, "1/0 is seen");
                    assert_eq!(
                        v.target(0, ex, ey),
                        Some(Hit::Enemy {
                            id: enemy.id,
                            unit: true
                        })
                    );
                }
            }
            while next < followed.len() && followed[next].0 == f {
                r.issue(&followed[next]);
                next += 1;
            }
            r.step();
        }
        assert_eq!(anchors, FOLLOW_ANCHORS.to_vec(), "stage 0's anchors");
        drop(r);

        let Some((ours, r)) = mint_events(follow_events()) else {
            return;
        };
        let whole = ours.iter().zip(&followed).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (followed.len(), INPUT_FOLLOWED),
            "{ours:?}"
        );
        assert_eq!(ours, followed);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(attacked_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(ATTACKED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(FOLLOWED_RCX)),
        ) else {
            println!("skipping the bytes: no {ATTACKED_RCX} or {FOLLOWED_RCX}");
            return;
        };
        assert_eq!(file.len(), FOLLOWED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the followed orders");
        assert!(written != attacked_file, "not the attacked file");
    }

    /// **Stage 0 of the gathered script** (item 4249): on
    /// [`script::GATHER_FRAME`] the capital's anchor, and the bare ground
    /// pixel the right press names, at the opening camera.
    const GATHER_ANCHORS: [AttackAnchor; 2] = [
        (script::GATHER_FRAME, (0, script::CAPITAL), (1127, 521)),
        (script::GATHER_FRAME, (0, -1), (1277, 611)),
    ];

    /// The followed events and the capital's three: on
    /// [`script::GATHER_FRAME`] a press on it and a right press on the
    /// ground; on [`script::GATHER_TRAIN_FRAME`] the key `v`.
    fn gather_events() -> Vec<Scripted> {
        let mut e = follow_events();
        let (f, _, (cx, cy)) = GATHER_ANCHORS[0];
        let (_, _, (gx, gy)) = GATHER_ANCHORS[1];
        e.extend([
            (f, None, Event::Press { x: cx, y: cy }),
            (f, None, Event::RightPress { x: gx, y: gy }),
            (script::GATHER_TRAIN_FRAME, None, Event::Key('v')),
        ]);
        e
    }

    /// **`INPUT_GATHERED`** (item 4249): the followed events and the
    /// capital's three, under the opening camera, mint [`script::gathered`]
    /// field for field, of 14. Seen red with the building arm minting
    /// nothing, as the layer did before: 13 orders, 12 whole in place.
    const INPUT_GATHERED: usize = 14;

    /// **The gathered count**: stage 0's anchors on the rally point's
    /// frame — the capital trains, and no object is under the ground's
    /// pixel, whose inverse is [`script::GATHER_AT`]; then the events mint
    /// the gathered script, and the file written from them is the gathered
    /// file.
    #[test]
    fn minted_gathered_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let gathered = script::gathered();
        let c = camera(None);
        let mut next = 0;
        for f in 0..=script::GATHER_FRAME {
            if f == script::GATHER_FRAME {
                let (scene, terrain) = (r.scene(Some(0)), r.terrain());
                let v = view(&c, &scene, &terrain);
                let id = ObjId {
                    who: 0,
                    o: script::CAPITAL,
                };
                let cap = scene.buildings.iter().find(|b| b.id == id).unwrap();
                let (gx, gy) = GATHER_ANCHORS[1].2;
                println!(
                    "GATHER STAGE0 f{f} capital {:?} z {} pixel {:?} trains {} ground {:?} names {}",
                    cap.pos,
                    cap.z,
                    v.pixel(cap.pos.x, cap.pos.y, cap.z),
                    cap.trains,
                    ground_at(&v, gx, gy),
                    v.names_object(gx, gy)
                );
                assert_eq!(v.pixel(cap.pos.x, cap.pos.y, cap.z), GATHER_ANCHORS[0].2);
                assert!(v.takes_gather_point(&[id]), "the capital trains");
                assert!(!v.names_object(gx, gy), "bare ground");
                assert_eq!(ground_at(&v, gx, gy), Some(script::GATHER_AT));
            }
            while next < gathered.len() && gathered[next].0 == f {
                r.issue(&gathered[next]);
                next += 1;
            }
            r.step();
        }
        drop(r);

        let Some((ours, r)) = mint_events(gather_events()) else {
            return;
        };
        let whole = ours.iter().zip(&gathered).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (gathered.len(), INPUT_GATHERED),
            "{ours:?}"
        );
        assert_eq!(ours, gathered);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(followed_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(FOLLOWED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(GATHERED_RCX)),
        ) else {
            println!("skipping the bytes: no {FOLLOWED_RCX} or {GATHERED_RCX}");
            return;
        };
        assert_eq!(file.len(), GATHERED_RCX_BYTES);
        let written = written(&script::full_groups(&ours)).unwrap();
        assert!(written == file, "the file from the gathered orders");
        assert!(written != followed_file, "not the followed file");
    }

    /// The gathered file (`docs/CLIENT_INPUT.md` §11), written by rondata's
    /// `the_gathered_minted_packages_round_trip` under `RON_RCX_OUT`; the
    /// file the original's playback takes open (run 1598).
    const GATHERED_RCX: &str = "ron-golden/recordings/item4249-gathered-greatlakes-24000.rcx";
    const GATHERED_RCX_BYTES: usize = 59_459;

    /// The followed file (`docs/CLIENT_INPUT.md` §10), written by rondata's
    /// `the_followed_minted_packages_round_trip` under `RON_RCX_OUT`; the
    /// file the original's playback takes open (run 1573).
    const FOLLOWED_RCX: &str = "ron-golden/recordings/item4202-followed-greatlakes-24000.rcx";
    const FOLLOWED_RCX_BYTES: usize = 59_435;

    /// A line typed into the entry line and sent: Return, each character,
    /// Return.
    fn typed(frame: i32, line: &str) -> Vec<Scripted> {
        let mut e = vec![(frame, None, Event::Enter)];
        e.extend(line.chars().map(|c| (frame, None, Event::Key(c))));
        e.push((frame, None, Event::Enter));
        e
    }

    /// The gathered events and the line [`script::CHAT_TEXT`] typed on
    /// [`script::CHAT_FRAME`] (item 4250).
    fn chat_events() -> Vec<Scripted> {
        let mut e = gather_events();
        e.extend(typed(script::CHAT_FRAME, script::CHAT_TEXT));
        e
    }

    /// **`INPUT_CHATTED`** (item 4250, `docs/CLIENT_INPUT.md` §12): the
    /// gathered events and the typed line, under the opening camera, mint
    /// [`script::chatted`] field for field, of 15. Seen red with the
    /// line's Return minting nothing: 14 orders, 14 whole in place.
    const INPUT_CHATTED: usize = 15;

    /// **The chatted count**: on the chat's frame the scene seats two
    /// leaders, so the plain box names both; then the events mint the
    /// chatted script, and the file written from them is the chatted file.
    #[test]
    fn minted_chatted_at_the_opening_camera() {
        let Some((ours, r)) = mint_events(chat_events()) else {
            return;
        };
        let leaders: Vec<u8> = r.scene(Some(0)).leaders.iter().map(|l| l.who).collect();
        println!("CHAT STAGE0 f{} leaders {leaders:?}", r.frame());
        assert_eq!(leaders, vec![0, 1], "two nations, both seated");
        let chatted = script::chatted();
        let whole = ours.iter().zip(&chatted).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (chatted.len(), INPUT_CHATTED),
            "{ours:?}"
        );
        assert_eq!(ours, chatted);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(gathered_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(GATHERED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(CHATTED_RCX)),
        ) else {
            println!("skipping the bytes: no {GATHERED_RCX} or {CHATTED_RCX}");
            return;
        };
        assert_eq!(file.len(), CHATTED_RCX_BYTES);
        let written = written(&script::full_groups(&ours)).unwrap();
        assert!(written == file, "the file from the chatted orders");
        assert!(written != gathered_file, "not the gathered file");
    }

    /// The chatted file (`docs/CLIENT_INPUT.md` §12), written by rondata's
    /// `the_chatted_minted_packages_round_trip` under `RON_RCX_OUT`; the
    /// file the original's playback takes open (run 1599).
    const CHATTED_RCX: &str = "ron-golden/recordings/item4250-chatted-greatlakes-24000.rcx";
    const CHATTED_RCX_BYTES: usize = 59_491;

    /// **Stage 0 of the paused script** (item 4252): on
    /// [`script::PAUSE_FRAME`] the bare ground pixel the right press names
    /// while the game stands paused, at the opening camera; the capital is
    /// still the selection the gathered events made.
    const PAUSE_ANCHOR: AttackAnchor = (script::PAUSE_FRAME, (0, -1), (1320, 650));

    /// The chatted events and the pause's three, all on
    /// [`script::PAUSE_FRAME`]: the pause key, a right press on the ground,
    /// the pause key again.
    fn pause_events() -> Vec<Scripted> {
        let mut e = chat_events();
        let (f, _, (x, y)) = PAUSE_ANCHOR;
        e.extend([
            (f, None, Event::Pause),
            (f, None, Event::RightPress { x, y }),
            (f, None, Event::Pause),
        ]);
        e
    }

    /// **`INPUT_PAUSED`** (item 4252, `docs/CLIENT_INPUT.md` §13): the
    /// chatted events and the pause's three, under the opening camera, mint
    /// [`script::paused`] field for field, of 18.
    const INPUT_PAUSED: usize = 18;

    /// **The paused count**: stage 0 on the pause's frame — the capital
    /// still takes a rally point, and no object is under the ground's
    /// pixel, whose inverse is [`script::PAUSE_GATHER_AT`]; then the events
    /// mint the paused script, three packages on one frame, and the file
    /// written from them is the paused file.
    #[test]
    fn minted_paused_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let chatted = script::chatted();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::PAUSE_FRAME) {
            let f = r.frame() as i32;
            while next < chatted.len() && chatted[next].0 == f {
                r.issue(&chatted[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let id = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let (gx, gy) = PAUSE_ANCHOR.2;
            println!(
                "PAUSE STAGE0 f{} ground {:?} names {}",
                r.frame(),
                ground_at(&v, gx, gy),
                v.names_object(gx, gy)
            );
            assert!(v.takes_gather_point(&[id]), "the capital trains");
            assert!(!v.names_object(gx, gy), "bare ground");
            assert_eq!(ground_at(&v, gx, gy), Some(script::PAUSE_GATHER_AT));
        }
        drop(r);

        let Some((ours, r)) = mint_events(pause_events()) else {
            return;
        };
        let paused = script::paused();
        let whole = ours.iter().zip(&paused).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (paused.len(), INPUT_PAUSED),
            "{ours:?}"
        );
        assert_eq!(ours, paused);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(chatted_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(CHATTED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(PAUSED_RCX)),
        ) else {
            println!("skipping the bytes: no {CHATTED_RCX} or {PAUSED_RCX}");
            return;
        };
        assert_eq!(file.len(), PAUSED_RCX_BYTES);
        let written = written(&script::full_groups(&ours)).unwrap();
        assert!(written == file, "the file from the paused orders");
        assert!(written != chatted_file, "not the chatted file");
    }

    /// The paused file (`docs/CLIENT_INPUT.md` §13), written by rondata's
    /// `the_paused_minted_packages_round_trip` under `RON_RCX_OUT`; the
    /// file the original's playback takes open (run 1601).
    const PAUSED_RCX: &str = "ron-golden/recordings/item4252-paused-greatlakes-24000.rcx";
    const PAUSED_RCX_BYTES: usize = 59_515;

    /// The window the market's buttons are pinned at (`crate::hud`'s
    /// tests' size).
    const HUD_SIZE: (i32, i32) = (1920, 1080);

    /// **Stage 0 of the marketed script** (item 4259): on
    /// [`script::SELL_FRAME`] slot 0's Market [`script::MARKET_OBJECT`]'s
    /// anchor pixel at the opening camera.
    const MARKET_PIXEL: (i32, i32) = (1248, 389);
    /// The market's sell-food and buy-timber buttons at [`HUD_SIZE`], with
    /// two goods offered (food and timber, the Ancient age's).
    const SELL_FOOD_AT: (i32, i32) = (1258, 1054);
    const BUY_TIMBER_AT: (i32, i32) = (1822, 1054);

    /// The paused events and the market's three: a press on the Market,
    /// then its sell button for food; two frames on, its buy button for
    /// timber.
    fn market_events() -> Vec<Scripted> {
        let mut e = pause_events();
        let press = |(x, y): (i32, i32)| Event::Press { x, y };
        e.extend([
            (script::SELL_FRAME, None, press(MARKET_PIXEL)),
            (script::SELL_FRAME, None, press(SELL_FOOD_AT)),
            (script::BUY_FRAME, None, press(BUY_TIMBER_AT)),
        ]);
        e
    }

    /// **`INPUT_MARKETED`** (item 4259, `docs/CLIENT_INPUT.md` §16): the
    /// paused events and the market's three, through the HUD and the layer
    /// under the opening camera, mint [`script::marketed`] field for
    /// field, of 20.
    const INPUT_MARKETED: usize = 20;

    /// **The marketed count**: stage 0 on the sale's frame — the Market is
    /// slot 0's, finished, and its row offers food and timber with both
    /// buttons live where the events press them; then the events mint the
    /// marketed script, and the file written from them is the marketed
    /// file.
    #[test]
    fn minted_marketed_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let paused = script::paused();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::SELL_FRAME) {
            let f = r.frame() as i32;
            while next < paused.len() && paused[next].0 == f {
                r.issue(&paused[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let id = ObjId {
                who: 0,
                o: script::MARKET_OBJECT,
            };
            let anchor = v.anchors(0).find(|(a, ..)| *a == id).map(|(_, _, p)| p);
            let mut input = Input::new(0);
            input.selection = vec![id];
            input.building = true;
            let row: Vec<(String, bool, (i32, i32))> =
                crate::hud::market_menu(&input, &scene, HUD_SIZE)
                    .iter()
                    .map(|b| (b.label(), b.live, b.rect.centre()))
                    .collect();
            println!("MARKET STAGE0 f{} anchor {anchor:?} row {row:?}", r.frame());
            assert_eq!(anchor, Some(MARKET_PIXEL), "the Market's pixel");
            let at = |p: (i32, i32)| {
                row.iter()
                    .find(|(_, _, c)| *c == p)
                    .map(|(l, live, _)| (l.clone(), *live))
            };
            assert_eq!(at(SELL_FOOD_AT), Some(("SELL FOOD 81".into(), true)));
            assert_eq!(at(BUY_TIMBER_AT), Some(("BUY TIMBER 107".into(), true)));
        }
        drop(r);

        let Some((ours, r)) = mint_with(market_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let marketed = script::marketed();
        let whole = ours.iter().zip(&marketed).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (marketed.len(), INPUT_MARKETED),
            "{ours:?}"
        );
        assert_eq!(ours, marketed);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(paused_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(PAUSED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(MARKETED_RCX)),
        ) else {
            println!("skipping the bytes: no {PAUSED_RCX} or {MARKETED_RCX}");
            return;
        };
        assert_eq!(file.len(), MARKETED_RCX_BYTES);
        let written = written(&script::full_groups(&ours)).unwrap();
        assert!(written == file, "the file from the marketed orders");
        assert!(written != paused_file, "not the paused file");
    }

    /// The marketed file (`docs/CLIENT_INPUT.md` §16), written by rondata's
    /// `the_marketed_minted_packages_round_trip` under `RON_RCX_OUT`; the
    /// file the original's playback takes open (run 1604).
    const MARKETED_RCX: &str = "ron-golden/recordings/item4259-marketed-greatlakes-24000.rcx";
    const MARKETED_RCX_BYTES: usize = 59_535;

    /// **Stage 0 of the city-gathered script** (item 4261): on
    /// [`script::CITY_GATHER_FRAME`] the capital's anchor pixel at the
    /// opening camera, and the city row's FARM button at [`HUD_SIZE`].
    const CAPITAL_PIXEL: (i32, i32) = (1127, 521);
    const CITY_FARM_AT: (i32, i32) = (1258, 1054);

    /// The marketed events and the city's two: a press on the capital, then
    /// its FARM gather button.
    fn city_gather_events() -> Vec<Scripted> {
        let mut e = market_events();
        let press = |(x, y): (i32, i32)| Event::Press { x, y };
        e.extend([
            (script::CITY_GATHER_FRAME, None, press(CAPITAL_PIXEL)),
            (script::CITY_GATHER_FRAME, None, press(CITY_FARM_AT)),
        ]);
        e
    }

    /// **`INPUT_CITY_GATHERED`** (item 4261, `docs/CLIENT_INPUT.md` §17):
    /// the marketed events and the city's two, through the HUD and the
    /// layer under the opening camera, mint [`script::city_gathered`] field
    /// for field, of 21. Seen red with the layer's `queued` 0: 21 orders,
    /// 20 whole.
    const INPUT_CITY_GATHERED: usize = 21;

    /// **The city-gathered count**: stage 0 on the gather's frame — the
    /// capital is slot 0's city centre, it trains and is a `VILLAGE`, and
    /// its row holds the four buttons, FARM where the event presses it;
    /// then the events mint the city-gathered script, and the file written
    /// from them is the city-gathered file.
    #[test]
    fn minted_city_gathered_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let marketed = script::marketed();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::CITY_GATHER_FRAME) {
            let f = r.frame() as i32;
            while next < marketed.len() && marketed[next].0 == f {
                r.issue(&marketed[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let id = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let anchor = v.anchors(0).find(|(a, ..)| *a == id).map(|(_, _, p)| p);
            let b = scene.buildings.iter().find(|b| b.id == id).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![id];
            input.building = true;
            let row: Vec<(&str, (i32, i32))> = crate::hud::city_menu(&input, &scene, HUD_SIZE)
                .iter()
                .map(|b| (b.label(), b.rect.centre()))
                .collect();
            println!(
                "CITY STAGE0 f{} anchor {anchor:?} pos {:?} z {} city {} trains {} village {} active {} row {row:?}",
                r.frame(),
                b.pos,
                b.z,
                b.city,
                b.trains,
                b.village,
                b.active
            );
            assert_eq!(anchor, Some(CAPITAL_PIXEL), "the capital's pixel");
            assert!(b.city && b.trains && b.village);
            assert_eq!(
                row.iter()
                    .find(|(_, c)| *c == CITY_FARM_AT)
                    .map(|(l, _)| *l),
                Some("GATHER FARM")
            );
            assert_eq!(row.len(), 4);
        }
        drop(r);

        let Some((ours, r)) = mint_with(city_gather_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let gathered = script::city_gathered();
        let whole = ours.iter().zip(&gathered).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (gathered.len(), INPUT_CITY_GATHERED),
            "{ours:?}"
        );
        assert_eq!(ours, gathered);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(marketed_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(MARKETED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(CITY_GATHERED_RCX)),
        ) else {
            println!("skipping the bytes: no {MARKETED_RCX} or {CITY_GATHERED_RCX}");
            return;
        };
        assert_eq!(file.len(), CITY_GATHERED_RCX_BYTES);
        let written = written(&script::full_groups(&ours)).unwrap();
        assert!(written == file, "the file from the city-gathered orders");
        assert!(written != marketed_file, "not the marketed file");
    }

    /// The city-gathered file (`docs/CLIENT_INPUT.md` §17), written by
    /// rondata's `the_city_gathered_minted_packages_round_trip` under
    /// `RON_RCX_OUT`; the file the original's playback takes open.
    const CITY_GATHERED_RCX: &str =
        "ron-golden/recordings/item4261-city-gathered-greatlakes-24000.rcx";
    const CITY_GATHERED_RCX_BYTES: usize = 59_546;

    /// **The cancel's button** (item 4265, `docs/CLIENT_INPUT.md` §19): on
    /// [`script::UNQUEUE_FRAME`] the capital's queue row at [`HUD_SIZE`]
    /// holds one button, CANCEL 1, here.
    const UNQUEUE_AT: (i32, i32) = (1822, 1010);

    /// The city-gathered events and the cancel's one: the capital is still
    /// selected from the gather, so a press on its first queue button.
    fn unqueue_events() -> Vec<Scripted> {
        let mut e = city_gather_events();
        let (x, y) = UNQUEUE_AT;
        e.push((script::UNQUEUE_FRAME, None, Event::Press { x, y }));
        e
    }

    /// **`INPUT_UNQUEUED`** (item 4265, `docs/CLIENT_INPUT.md` §19): the
    /// city-gathered events and the cancel's press, through the HUD and the
    /// layer under the opening camera, mint [`script::unqueued`] field for
    /// field, of 22.
    const INPUT_UNQUEUED: usize = 22;

    /// **The unqueued count**: stage 0 on the cancel's frame — the capital
    /// is slot 0's, finished, with one entry in its queue (the gathered
    /// script's Citizen) and `uid` 0, and its queue row holds one button
    /// where the event presses it; then the events mint the unqueued
    /// script, and the file written from them is the unqueued file.
    #[test]
    fn minted_unqueued_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let gathered = script::city_gathered();
        let mut next = 0;
        while r.frame() < i64::from(script::UNQUEUE_FRAME) {
            let f = r.frame() as i32;
            while next < gathered.len() && gathered[next].0 == f {
                r.issue(&gathered[next]);
                next += 1;
            }
            r.step();
        }
        {
            let scene = r.scene(Some(0));
            let id = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let b = scene.buildings.iter().find(|b| b.id == id).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![id];
            input.building = true;
            let row: Vec<(String, (i32, i32))> = crate::hud::queue_menu(&input, &scene, HUD_SIZE)
                .iter()
                .map(|b| (b.label(), b.rect.centre()))
                .collect();
            println!(
                "UNQUEUE STAGE0 f{} active {} queued {} uid {} row {row:?}",
                r.frame(),
                b.active,
                b.queued,
                b.uid
            );
            assert!(b.active);
            assert_eq!((b.queued, b.uid), (1, 0));
            assert_eq!(row, vec![("CANCEL 1".to_string(), UNQUEUE_AT)]);
        }
        drop(r);

        let Some((ours, r)) = mint_with(unqueue_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let unqueued = script::unqueued();
        let whole = ours.iter().zip(&unqueued).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (unqueued.len(), INPUT_UNQUEUED),
            "{ours:?}"
        );
        assert_eq!(ours, unqueued);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(gathered_file), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(CITY_GATHERED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(UNQUEUED_RCX)),
        ) else {
            println!("skipping the bytes: no {CITY_GATHERED_RCX} or {UNQUEUED_RCX}");
            return;
        };
        assert_eq!(file.len(), UNQUEUED_RCX_BYTES);
        let as_layer = written(&ours).unwrap();
        let written = written(&script::full_groups(&ours)).unwrap();
        assert!(written == file, "the file from the unqueued orders");
        assert!(written != gathered_file, "not the city-gathered file");

        // As `add_group` writes it (item 4267): the repeated file.
        let Ok(repeated) = std::fs::read(std::path::Path::new(&home).join(REPEATED_RCX)) else {
            println!("skipping the bytes: no {REPEATED_RCX}");
            return;
        };
        assert_eq!(repeated.len(), REPEATED_RCX_BYTES);
        assert!(
            as_layer == repeated,
            "the file from the unqueued orders as the layer writes them"
        );
    }

    /// **The repeated file** (item 4267, `docs/CLIENT_INPUT.md` §20): the
    /// unqueued orders as the layer mints them, each `group` that repeats
    /// the last one sent as no objects; written by rondata's
    /// `the_repeated_minted_packages_round_trip` under `RON_RCX_OUT`, and
    /// the file run1607 takes open.
    const REPEATED_RCX: &str = "ron-golden/recordings/item4267-repeated-greatlakes-24000.rcx";
    const REPEATED_RCX_BYTES: usize = 59_564;

    /// The unqueued file (`docs/CLIENT_INPUT.md` §19), written by rondata's
    /// `the_unqueued_minted_packages_round_trip` under `RON_RCX_OUT`.
    const UNQUEUED_RCX: &str = "ron-golden/recordings/item4265-unqueued-greatlakes-24000.rcx";
    const UNQUEUED_RCX_BYTES: usize = 59_559;

    /// A finished building of `who`'s with `queued` entries and `uid`,
    /// every other field the lobby's own building's.
    fn queue_building(who: u8, o: i16, queued: usize, uid: u16) -> sim::observe::BuildingScene {
        let Ok(r) = lobby() else {
            panic!("the queue's edges need the lobby for a building record");
        };
        let mut b = r.scene(None).buildings[0];
        b.id = ObjId { who, o };
        b.owner = who;
        (b.active, b.queued, b.uid) = (true, queued, uid);
        b
    }

    /// **`INPUT_UNQUEUES`** (item 4265): of the cancels the recordings on
    /// disk carry, those a press on the building's queue button for the
    /// recorded slot mints field for field, the package's orders whole,
    /// with the building it names selected, of all of them. Every one is
    /// the 2017 sample's, slot 3's, with no `group`, as the arm writes it.
    /// Seen red pinned (0, 13).
    const INPUT_UNQUEUES: (usize, usize) = (13, 13);

    /// **Every recorded cancel a queue button issues** (item 4265): each
    /// recorded `unqueue`'s building selected, with the recorded `uid` and
    /// a queue long enough for its slot, then its queue button pressed.
    #[test]
    fn minted_unqueues_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let Some(&Command::Unqueue { who, o, unit, uid }) =
                    kept.iter().find(|c| matches!(c, Command::Unqueue { .. }))
                else {
                    continue;
                };
                all += 1;
                let (who, o) = (who as u8, o as i16);
                let scene = Scene {
                    buildings: vec![queue_building(who, o, unit as usize + 1, uid as u16)],
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = vec![ObjId { who, o }];
                input.building = true;
                let got = input.event(p.frame, Event::Unqueue(unit), &v);
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("UNQUEUE PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("UNQUEUES {whole} of {all}");
        assert_eq!((whole, all), INPUT_UNQUEUES);
    }

    /// **The queue's buttons without a walk** (item 4265): a row only for
    /// one finished building of the slot's own, a button per live entry;
    /// one `unqueue` per finished building of a selection; nothing for
    /// another slot's building, a unit selection or an unfinished building.
    #[test]
    fn minted_unqueue_button_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let mint = |scene: &Scene, ids: &[i16], building: bool, slot: i32| {
            let v = view(&c, scene, &terrain);
            let mut input = Input::new(0);
            input.selection = ids.iter().map(|&o| ObjId { who: 0, o }).collect();
            input.building = building;
            input.event(7, Event::Unqueue(slot), &v).map(|o| o.2)
        };
        let scene = |bs: Vec<sim::observe::BuildingScene>| Scene {
            buildings: bs,
            ..Scene::default()
        };
        let row = |s: &Scene, ids: &[i16]| {
            let mut input = Input::new(0);
            input.selection = ids.iter().map(|&o| ObjId { who: 0, o }).collect();
            input.building = true;
            crate::hud::queue_menu(&input, s, HUD_SIZE)
                .iter()
                .map(|b| b.slot)
                .collect::<Vec<_>>()
        };
        let three = scene(vec![queue_building(0, 2000, 3, 0)]);
        assert_eq!(row(&three, &[2000]), vec![0, 1, 2]);
        assert_eq!(
            row(&scene(vec![queue_building(0, 2000, 0, 0)]), &[2000]),
            Vec::<i32>::new()
        );
        let cancel = |o: i32, slot: i32, uid: i16| Command::Unqueue {
            who: 0,
            o,
            unit: slot,
            uid,
        };
        assert_eq!(
            mint(&three, &[2000], true, 2),
            Some(vec![cancel(2000, 2, 0)])
        );
        // Through the HUD: a press on the second button is slot 1.
        {
            let v = view(&c, &three, &terrain);
            let mut input = Input::new(0);
            input.selection = vec![ObjId { who: 0, o: 2000 }];
            input.building = true;
            let (x, y) = crate::hud::queue_menu(&input, &three, HUD_SIZE)[1]
                .rect
                .centre();
            let got = crate::hud::event(&mut input, HUD_SIZE, 7, Event::Press { x, y }, &v);
            assert_eq!(got.map(|o| o.2), Some(vec![cancel(2000, 1, 0)]));
        }
        // Two buildings: one cancel each, in the selection's order; an
        // unfinished one issues nothing, and alone nothing at all.
        let mut site = queue_building(0, 2008, 1, 15);
        site.active = false;
        let two = scene(vec![
            queue_building(0, 2000, 1, 0),
            queue_building(0, 2006, 1, 6),
            site,
        ]);
        assert_eq!(
            mint(&two, &[2006, 2000, 2008], true, 0),
            Some(vec![cancel(2006, 0, 6), cancel(2000, 0, 0)])
        );
        assert_eq!(mint(&two, &[2008], true, 0), None);
        assert_eq!(row(&two, &[2008]), Vec::<i32>::new());
        assert_eq!(row(&two, &[2000, 2006]), Vec::<i32>::new());
        // Another slot's building, a unit selection, an empty scene.
        let theirs = scene(vec![queue_building(1, 2000, 1, 0)]);
        assert_eq!(mint(&theirs, &[2000], true, 0), None);
        assert_eq!(mint(&three, &[2000], false, 0), None);
        assert_eq!(mint(&Scene::default(), &[2000], true, 0), None);
    }

    /// A city centre of `who`'s that trains and is a `VILLAGE`, every other
    /// field the lobby's own building's.
    pub(crate) fn city_building(who: u8, o: i16) -> sim::observe::BuildingScene {
        let Ok(r) = lobby() else {
            panic!("the city's edges need the lobby for a building record");
        };
        let mut b = r.scene(None).buildings[0];
        b.id = ObjId { who, o };
        b.owner = who;
        (b.city, b.trains, b.village, b.active) = (true, true, true, true);
        b
    }

    /// **`INPUT_CITY_GATHERS`** (item 4261): of the city gathers the
    /// recordings on disk carry, those the city's button mints field for
    /// field, the package's `group` and its `city_gather` whole, when its
    /// group's building is pressed and then the button of its type, of all
    /// of them. The two whose `group` carries no objects are
    /// `add_group`'s repeat (item 4267, `docs/CLIENT_INPUT.md` §20): the
    /// layer, its last group sent the recording's last full one from that
    /// slot, mints them whole. Seen red with the layer's `queued` 0: 0 of
    /// 20; at item 4261's pin, 18 of 20, before the repeat.
    const INPUT_CITY_GATHERS: (usize, usize) = (20, 20);

    /// **The last group a recording's sender sent** (item 4267): for each
    /// package's slot, the last `group` it carried in full, `(who,
    /// objects)`. A recorded group of no objects is `add_group`'s repeat of
    /// it, so the selection behind it is that list.
    type LastSent = std::collections::BTreeMap<i32, Group>;

    /// A recorded `group` in full: `(who, objects)`.
    type Group = (i8, Vec<i16>);

    /// The selection behind a recorded package's `group` and the layer's
    /// [`Sent`] before it, its uids the scene's: `(who, objects, sent)`.
    fn behind(last: &LastSent, play: i32, kept: &[Command]) -> (u8, Vec<i16>, Option<Group>) {
        let before = last.get(&play).cloned();
        match kept.first() {
            Some(Command::Group { who, objects }) if !objects.is_empty() => {
                (*who as u8, objects.clone(), before)
            }
            Some(Command::Group { who, .. }) => (
                *who as u8,
                before.as_ref().map(|b| b.1.clone()).unwrap_or_default(),
                before,
            ),
            _ => (play as u8, Vec::new(), before),
        }
    }

    /// The layer's [`Sent`] for `before`, each object's uid the scene's.
    fn sent_for(before: &Option<Group>, scene: &Scene) -> Sent {
        match before {
            Some((who, objects)) => Sent {
                who: *who,
                objects: objects
                    .iter()
                    .map(|&o| {
                        let id = ObjId { who: *who as u8, o };
                        (o, uid_of(scene, id))
                    })
                    .collect(),
            },
            None => Sent::default(),
        }
    }

    /// The tracker after a recorded package: a `group` in full is the
    /// sender's last.
    fn note_sent(last: &mut LastSent, play: i32, kept: &[Command]) {
        if let Some(Command::Group { who, objects }) = kept.first()
            && !objects.is_empty()
        {
            last.insert(play, (*who, objects.clone()));
        }
    }

    /// A unit for the craft tests (item 4264): slot `who`'s `o` at `(x,
    /// 0)`, offering `crafts`.
    fn caster(who: u8, o: i16, x: i32, crafts: &[sim::observe::Craft]) -> sim::observe::UnitScene {
        sim::observe::UnitScene {
            crafts: crafts.to_vec(),
            ..unit(who, o, 0x36, x, 0, 0)
        }
    }

    /// **Every recorded spell a craft button issues** (item 4264,
    /// `docs/CLIENT_INPUT.md` §18): `(whole, of)` — the recorded spells with
    /// no target (`ox`, `whom` −1 and the point (0, 0), `do_spell`'s
    /// `target_spell(t, −1, −1, 0, 0)`), each minted from its group's units
    /// offering the craft and a press on its button. The five whose
    /// `group` is empty are `CommandPackage::add_group`'s repeat, which the
    /// layer writes since item 4267 (`docs/CLIENT_INPUT.md` §20), its last
    /// group sent the recording's last full one from that slot. Seen red
    /// with the arm's point (1, 1): 0 of 6; at item 4264's pin, 1 of 6,
    /// before the repeat.
    const INPUT_SPELLS: (usize, usize) = (6, 6);

    #[test]
    fn minted_spells_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                let Some(&Command::Spell {
                    ox: -1, spell: t, ..
                }) = kept.iter().find(|c| matches!(c, Command::Spell { .. }))
                else {
                    continue;
                };
                all += 1;
                let craft = sim::observe::Craft {
                    t,
                    targeted: false,
                    ground: false,
                };
                let scene = Scene {
                    units: objects
                        .iter()
                        .map(|&o| caster(who, o, 0, &[craft]))
                        .collect(),
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&o| ObjId { who, o }).collect();
                input.sent = sent_for(&before, &scene);
                let got = input.event(p.frame, Event::Spell(t), &v);
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("SPELL PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("SPELLS {whole} of {all}");
        assert_eq!((whole, all), INPUT_SPELLS);
    }

    /// The crafts the right press's spy arms issue (item 4303,
    /// `docs/CLIENT_INPUT.md` §37), each at the point (0, 0).
    const SPY_CRAFTS: [i32; 5] = [
        sim::ids::spell::BRIBE,
        sim::ids::spell::COUNTERINTEL,
        sim::ids::spell::INFORMER,
        sim::ids::spell::SABOTAGE,
        sim::ids::spell::SNIPER,
    ];

    /// **Every recorded spell the right press's spy arms issue** (item
    /// 4303, `docs/CLIENT_INPUT.md` §37): `(whole, of)` — the recorded
    /// spells on an object at the point (0, 0), each minted from its
    /// group's units and a right press on the target. The 2017 sample's
    /// game is not walked, so the scene is built from the craft: Bribe's
    /// and the Informer's group are Spies, the Sniper's and Sabotage's the
    /// Scout line with a Commando; the target is a unit below object 2000
    /// and a building at or past it, and carries the marks its craft's arm
    /// asks (Bribe valid, the Sniper valid, a vehicle for Sabotage on a
    /// unit, ground not the issuer's for the Informer on a building). An
    /// empty `group` is the repeat (§20). Seen red with the arm's point
    /// (1, 1): (0, 11).
    const INPUT_SPY_SPELLS: (usize, usize) = (11, 11);

    #[test]
    fn minted_spy_spells_equal_the_recordings() {
        use sim::ids::spell::{BRIBE, INFORMER, SABOTAGE, SNIPER};
        let files = recordings_on_disk();
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let terrain = TerrainScene::default();
        let base = r.scene(None).buildings[0];
        drop(r);
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                let Some(&Command::Spell {
                    ox,
                    whom,
                    spell: t,
                    x: 0,
                    y: 0,
                }) = kept.iter().find(|c| matches!(c, Command::Spell { .. }))
                else {
                    continue;
                };
                if ox < 0 || !SPY_CRAFTS.contains(&t) {
                    continue;
                }
                all += 1;
                let caster = sim::observe::SpyMarks {
                    spy: matches!(t, BRIBE | INFORMER),
                    scout_line: matches!(t, SNIPER | SABOTAGE),
                    commando: matches!(t, SNIPER | SABOTAGE),
                    ..Default::default()
                };
                let mark = sim::observe::SpyMarks {
                    bribe: t == BRIBE,
                    sniper: t == SNIPER,
                    vehicle: t == SABOTAGE,
                    ..Default::default()
                };
                let id = ObjId {
                    who: whom as u8,
                    o: ox as i16,
                };
                let at = Pos {
                    x: 768 * 20,
                    y: 768 * 20,
                };
                let mut units: Vec<_> = objects
                    .iter()
                    .map(|&o| sim::observe::UnitScene {
                        spy: caster,
                        ..unit(who, o, 0x3a, 0, 0, 0)
                    })
                    .collect();
                let mut buildings = Vec::new();
                if ox < 2000 {
                    units.push(sim::observe::UnitScene {
                        spy: mark,
                        pos: at,
                        ..unit(id.who, id.o, 0x36, 0, 0, 0)
                    });
                } else {
                    let mut b = base;
                    (b.id, b.owner, b.pos, b.z, b.seen) = (id, id.who, at, 0, true);
                    b.spy = mark;
                    buildings.push(b);
                }
                let scene = Scene {
                    units,
                    buildings,
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let (px, py) = v.pixel(at.x, at.y, 0);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&o| ObjId { who, o }).collect();
                input.sent = sent_for(&before, &scene);
                let got = input.event(p.frame, Event::RightPress { x: px, y: py }, &v);
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("SPY SPELL PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("SPY SPELLS {whole} of {all}");
        assert_eq!((whole, all), INPUT_SPY_SPELLS);
    }

    /// **The spy arms without a walk** (item 4303, §37): each arm's craft
    /// on its object; the Scout line's issue falling through to the Spy
    /// arm, the second `group` the repeat; an arm that took the object and
    /// refused mints nothing and stops the dispatch; a selection neither
    /// arm counts, or a Scout line without a Commando on a unit that is
    /// not a Spy, goes on to §6's attack.
    #[test]
    fn minted_spy_arms_as_the_original() {
        use sim::ids::spell::{BRIBE, COUNTERINTEL, INFORMER, SABOTAGE, SNIPER};
        use sim::observe::SpyMarks;
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let base = r.scene(None).buildings[0];
        drop(r);
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let at = Pos {
            x: 768 * 20,
            y: 768 * 20,
        };
        let spy = SpyMarks {
            spy: true,
            ..Default::default()
        };
        let commando = SpyMarks {
            scout_line: true,
            commando: true,
            ..Default::default()
        };
        let scout = SpyMarks {
            scout_line: true,
            ..Default::default()
        };
        let target = ObjId { who: 1, o: 9 };
        let shop = ObjId { who: 1, o: 2003 };
        // `casters` are slot 0's 5 and 6; the target, a unit or a building.
        let press = |casters: [SpyMarks; 2], mark: SpyMarks, building: bool| {
            let mut units = vec![
                sim::observe::UnitScene {
                    spy: casters[0],
                    ..unit(0, 5, 0x3a, 0, 0, 0)
                },
                sim::observe::UnitScene {
                    spy: casters[1],
                    ..unit(0, 6, 0x3a, 0, 0, 0)
                },
            ];
            let mut buildings = Vec::new();
            if building {
                let mut b = base;
                (b.id, b.owner, b.pos, b.z, b.seen, b.spy) = (shop, 1, at, 0, true, mark);
                buildings.push(b);
            } else {
                units.push(sim::observe::UnitScene {
                    spy: mark,
                    pos: at,
                    ..unit(1, 9, 0x36, 0, 0, 0)
                });
            }
            let scene = Scene {
                units,
                buildings,
                ..Scene::default()
            };
            let v = view(&c, &scene, &terrain);
            let (px, py) = v.pixel(at.x, at.y, 0);
            let mut input = Input::new(0);
            input.selection = vec![ObjId { who: 0, o: 5 }, ObjId { who: 0, o: 6 }];
            input
                .event(1, Event::RightPress { x: px, y: py }, &v)
                .map(|o| o.2)
        };
        let group = Command::Group {
            who: 0,
            objects: vec![5, 6],
        };
        let repeat = Command::Group {
            who: 0,
            objects: vec![],
        };
        let none = SpyMarks::default();
        let cast = |t, id: ObjId| spell(t, i32::from(id.o), i32::from(id.who), Pos { x: 0, y: 0 });
        let one = |t, id| Some(vec![group.clone(), cast(t, id)]);
        // The Spy arm.
        assert_eq!(press([spy, none], spy, false), one(COUNTERINTEL, target));
        let citizen = SpyMarks {
            peasant: true,
            bribe: true,
            ..Default::default()
        };
        assert_eq!(press([spy, none], citizen, false), one(INFORMER, target));
        let bribable = SpyMarks {
            bribe: true,
            ..Default::default()
        };
        assert_eq!(press([spy, none], bribable, false), one(BRIBE, target));
        assert_eq!(press([spy, none], none, false), None, "taken, refused");
        let ours = SpyMarks {
            viewer_ground: true,
            ..Default::default()
        };
        assert_eq!(press([spy, none], ours, true), one(BRIBE, shop));
        assert_eq!(press([spy, none], none, true), one(INFORMER, shop));
        // The Scout line.
        assert_eq!(press([scout, none], spy, false), one(COUNTERINTEL, target));
        assert_eq!(press([commando, none], none, true), one(SABOTAGE, shop));
        let vehicle = SpyMarks {
            vehicle: true,
            sniper: true,
            ..Default::default()
        };
        assert_eq!(
            press([commando, none], vehicle, false),
            one(SABOTAGE, target)
        );
        let snipable = SpyMarks {
            sniper: true,
            ..Default::default()
        };
        assert_eq!(
            press([commando, none], snipable, false),
            one(SNIPER, target)
        );
        assert_eq!(press([commando, none], none, false), None, "taken, refused");
        // Both arms: the Scout line's issue, then the Spy's, one package.
        let both = SpyMarks {
            sniper: true,
            bribe: true,
            ..Default::default()
        };
        assert_eq!(
            press([commando, spy], both, false),
            Some(vec![
                group.clone(),
                cast(SNIPER, target),
                repeat,
                cast(BRIBE, target)
            ])
        );
        // Neither arm: §6's attack on the unit.
        let attack = Command::Attack {
            ox: 9,
            whom: 1,
            ignore: 0,
            queued: QUEUE_NEW,
        };
        assert_eq!(
            press([none, none], snipable, false),
            Some(vec![group.clone(), attack.clone()])
        );
        assert_eq!(
            press([scout, none], snipable, false),
            Some(vec![group, attack])
        );
    }

    /// **The craft buttons without a walk** (item 4264): the row a unit
    /// selection's crafts make, each once; an untargeted craft issued at
    /// once; a targeted one waiting for the pick, then naming the object
    /// under it at the ground point; a ground craft naming the point alone;
    /// nothing for a craft no member offers, a building selection, or a
    /// pick on no object; a right press drops the pick.
    #[test]
    fn minted_spell_button_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        use sim::observe::Craft;
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let march = Craft {
            t: 0x27c,
            targeted: false,
            ground: false,
        };
        let bribe = Craft {
            t: 0x275,
            targeted: true,
            ground: false,
        };
        let drop = Craft {
            t: 0x284,
            targeted: true,
            ground: true,
        };
        // The caster at x 0, another slot's unit at x 768 × 8.
        let scene = Scene {
            units: vec![
                caster(0, 5, 0, &[march, bribe, drop]),
                caster(0, 6, 768, &[march]),
                unit(1, 9, 0x32, 768 * 8, 0, 0),
            ],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let selected = |o: &[i16]| {
            let mut input = Input::new(0);
            input.selection = o.iter().map(|&o| ObjId { who: 0, o }).collect();
            input
        };
        let row: Vec<i32> = crate::hud::spell_menu(&selected(&[5, 6]), &scene, HUD_SIZE)
            .iter()
            .map(|b| b.t)
            .collect();
        assert_eq!(row, vec![0x275, 0x27c, 0x284]);
        // Untargeted: the group and spell(t, −1, −1, 0, 0) at once.
        let mut input = selected(&[5, 6]);
        let got = input.event(7, Event::Spell(0x27c), &v).map(|o| o.2);
        let group = Command::Group {
            who: 0,
            objects: vec![5, 6],
        };
        let no_point = Pos { x: 0, y: 0 };
        assert_eq!(
            got,
            Some(vec![group.clone(), spell(0x27c, -1, -1, no_point)])
        );
        // Through the HUD: a press on the button is the same event, and
        // its group repeats the one just sent, so it goes as no objects
        // (`add_group`, item 4267).
        let b = crate::hud::spell_menu(&input, &scene, HUD_SIZE)[1];
        let (bx, by) = (b.rect.x + 1, b.rect.y + 1);
        let got = crate::hud::event(&mut input, HUD_SIZE, 7, Event::Press { x: bx, y: by }, &v)
            .map(|o| o.2);
        let repeat = Command::Group {
            who: 0,
            objects: vec![],
        };
        assert_eq!(got, Some(vec![repeat, spell(0x27c, -1, -1, no_point)]));
        // Targeted: nothing on the button, then the pick on slot 1's unit.
        let mut input = selected(&[5, 6]);
        assert_eq!(input.event(7, Event::Spell(0x275), &v), None);
        assert_eq!(input.casting, Some(0x275));
        let target = scene.units[2].pos;
        let (px, py) = v.pixel(target.x, target.y, 0);
        let at = ground_at(&v, px, py).expect("the target stands on the map");
        let got = input
            .event(8, Event::Press { x: px, y: py }, &v)
            .map(|o| o.2);
        assert_eq!(got, Some(vec![group.clone(), spell(0x275, 9, 1, at)]));
        assert_eq!(input.casting, None);
        // A pick on no object: nothing, and the pick is spent.
        let mut input = selected(&[5, 6]);
        input.event(7, Event::Spell(0x275), &v);
        let (ex, ey) = v.pixel(768 * 30, 768 * 30, 0);
        assert_eq!(input.event(8, Event::Press { x: ex, y: ey }, &v), None);
        assert_eq!(input.casting, None);
        // A ground craft: the point alone.
        let mut input = selected(&[5]);
        input.event(7, Event::Spell(0x284), &v);
        let at = ground_at(&v, ex, ey).expect("on the map");
        let got = input
            .event(8, Event::Press { x: ex, y: ey }, &v)
            .map(|o| o.2);
        let one = Command::Group {
            who: 0,
            objects: vec![5],
        };
        assert_eq!(got, Some(vec![one, spell(0x284, -1, -1, at)]));
        // A right press drops the pick.
        let mut input = selected(&[5]);
        input.event(7, Event::Spell(0x275), &v);
        input.event(8, Event::RightPress { x: ex, y: ey }, &v);
        assert_eq!(input.casting, None);
        // No member offers it; a building selection; another slot's unit.
        assert_eq!(selected(&[6]).event(7, Event::Spell(0x275), &v), None);
        let mut b = selected(&[5]);
        b.building = true;
        assert_eq!(b.event(7, Event::Spell(0x27c), &v), None);
        let mut theirs = Input::new(0);
        theirs.selection = vec![ObjId { who: 1, o: 9 }];
        assert_eq!(theirs.event(7, Event::Spell(0x27c), &v), None);
    }

    #[test]
    fn minted_city_gathers_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                let Some(Command::CityGather { t, .. }) = kept
                    .iter()
                    .find(|c| matches!(c, Command::CityGather { .. }))
                else {
                    continue;
                };
                all += 1;
                let scene = Scene {
                    buildings: objects.iter().map(|&o| city_building(who, o)).collect(),
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&o| ObjId { who, o }).collect();
                input.building = true;
                input.sent = sent_for(&before, &scene);
                let got = input.event(p.frame, Event::CityGather(*t), &v);
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("CITY GATHER PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("CITY GATHERS {whole} of {all}");
        assert_eq!((whole, all), INPUT_CITY_GATHERS);
    }

    /// **The city's buttons without a walk** (item 4261): a row only for
    /// the slot's own city centre; a press that issues only with a building
    /// selection holding a trainer and a `VILLAGE`; each button's type; no
    /// key sends it.
    #[test]
    fn minted_city_gather_button_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let id = ObjId { who: 0, o: 2000 };
        let mint = |scene: &Scene, ev: Event| {
            let v = view(&c, scene, &terrain);
            let mut input = Input::new(0);
            input.selection = vec![id];
            input.building = true;
            input.event(6718, ev, &v)
        };
        let city = city_building(0, 2000);
        let one = |b| Scene {
            buildings: vec![b],
            ..Scene::default()
        };
        let row = |scene: &Scene, player: u8| {
            let mut input = Input::new(player);
            input.selection = vec![id];
            input.building = true;
            crate::hud::city_menu(&input, scene, HUD_SIZE)
                .iter()
                .map(|b| b.t)
                .collect::<Vec<_>>()
        };
        assert_eq!(row(&one(city), 0), vec![417, 418, 419, -1]);
        assert_eq!(row(&one(city), 1), Vec::<i32>::new(), "another slot's");
        assert_eq!(
            row(
                &one(sim::observe::BuildingScene {
                    city: false,
                    ..city
                }),
                0
            ),
            Vec::<i32>::new(),
            "not a centre"
        );
        for t in CITY_GATHER_TYPES {
            assert_eq!(
                mint(&one(city), Event::CityGather(t)),
                Some((
                    6718,
                    0,
                    vec![
                        Command::Group {
                            who: 0,
                            objects: vec![2000]
                        },
                        Command::CityGather { t, queued: 2 }
                    ]
                ))
            );
        }
        let no_trainer = sim::observe::BuildingScene {
            trains: false,
            ..city
        };
        let no_village = sim::observe::BuildingScene {
            village: false,
            ..city
        };
        assert_eq!(mint(&one(no_trainer), Event::CityGather(417)), None);
        assert_eq!(mint(&one(no_village), Event::CityGather(417)), None);
        assert_eq!(mint(&Scene::default(), Event::CityGather(417)), None);
        let scene = one(city);
        let v = view(&c, &scene, &terrain);
        let mut units = Input::new(0);
        units.selection = vec![id];
        assert_eq!(
            units.event(6718, Event::CityGather(417), &v),
            None,
            "a unit selection"
        );
    }

    /// A scene holding one market of `who`'s at `active`, and its leader
    /// with `market` offered and `bucket` in store.
    fn market_scene(
        who: u8,
        active: bool,
        market: [Option<(i32, i32)>; 6],
        bucket: [i32; 6],
    ) -> Scene {
        let mut b = market_building();
        b.id = ObjId { who, o: 2006 };
        b.owner = who;
        b.active = active;
        Scene {
            leaders: vec![sim::observe::LeaderScene {
                who,
                tribe: 4,
                nation: String::new(),
                ages: 0,
                bucket,
                income: [0; 6],
                over_cap: [false; 6],
                control: 0,
                pop_cap: 0,
                market,
                enemies: vec![],
                available: [false; 6],
            }],
            buildings: vec![b],
            ..Scene::default()
        }
    }

    /// A finished market, every other field the lobby's own building's.
    fn market_building() -> sim::observe::BuildingScene {
        let Ok(r) = lobby() else {
            panic!("the market's edges need the lobby for a building record");
        };
        let mut b = r.scene(None).buildings[0];
        b.market = true;
        b.active = true;
        b
    }

    /// **`INPUT_TRADED`** (item 4259): every sale and purchase the
    /// recordings on disk carry, pressed from its leader's market panel,
    /// mints the recorded order field for field, of 46.
    const INPUT_TRADED: (usize, usize) = (46, 46);

    #[test]
    fn minted_trades_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for it in rondata::input::input(&rec) {
                let (who, good, buy) = match it.cmd {
                    Command::Sell { who, good, .. } => (who, good, false),
                    Command::Buy { who, good, .. } => (who, good, true),
                    _ => continue,
                };
                all += 1;
                let mut offer = [None; 6];
                offer[good as usize] = Some((100, 80));
                let scene = market_scene(who as u8, true, offer, [1000; 6]);
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who as u8);
                input.selection = vec![ObjId {
                    who: who as u8,
                    o: 2006,
                }];
                input.building = true;
                let ev = if buy {
                    Event::Buy(good as usize)
                } else {
                    Event::Sell(good as usize)
                };
                let got = input.event(it.frame, ev, &v);
                if got.as_ref().map(|o| &o.2) == Some(&vec![it.cmd.clone()]) {
                    whole += 1;
                } else if all - whole <= 3 {
                    println!("TRADE PARTS {it:?}: {got:?}");
                }
            }
        }
        println!("TRADED {whole} of {all}");
        assert_eq!((whole, all), INPUT_TRADED);
    }

    /// **The market's buttons without a walk** (item 4259): a row only for
    /// the slot's own finished market, a button only for a good offered, a
    /// sale only with a hundred in store and a purchase only with the
    /// price; a dead button mints nothing; nothing a key sends.
    #[test]
    fn minted_market_button_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let offer = [Some((106, 81)), Some((107, 82)), None, None, None, None];
        let mint = |scene: &Scene, ev: Event| {
            let v = view(&c, scene, &terrain);
            let mut input = Input::new(0);
            input.selection = vec![ObjId { who: 0, o: 2006 }];
            input.building = true;
            input.event(6714, ev, &v)
        };
        let rich = market_scene(0, true, offer, [721, 425, 249, 0, 0, 0]);
        assert_eq!(
            mint(&rich, Event::Sell(0)),
            Some((
                6714,
                0,
                vec![Command::Sell {
                    who: 0,
                    good: 0,
                    flags: 0
                }]
            ))
        );
        assert_eq!(
            mint(&rich, Event::Buy(1)),
            Some((
                6714,
                0,
                vec![Command::Buy {
                    who: 0,
                    good: 1,
                    flags: 0
                }]
            ))
        );
        assert_eq!(mint(&rich, Event::Sell(4)), None, "metal is not offered");
        assert_eq!(mint(&rich, Event::Buy(2)), None, "wealth has no button");
        let poor = market_scene(0, true, offer, [99, 425, 106, 0, 0, 0]);
        assert_eq!(mint(&poor, Event::Sell(0)), None, "under a hundred");
        assert_eq!(mint(&poor, Event::Buy(1)), None, "under the price");
        assert!(mint(&poor, Event::Buy(0)).is_some(), "at the price");
        let unfinished = market_scene(0, false, offer, [721; 6]);
        assert_eq!(mint(&unfinished, Event::Sell(0)), None, "unfinished");
        let theirs = market_scene(1, true, offer, [721; 6]);
        assert_eq!(mint(&theirs, Event::Sell(0)), None, "another slot's market");
        let mut input = Input::new(0);
        input.selection = vec![ObjId { who: 0, o: 2006 }];
        input.building = true;
        let row = crate::hud::market_menu(&input, &poor, HUD_SIZE);
        let shown: Vec<(String, bool)> = row.iter().map(|b| (b.label(), b.live)).collect();
        assert_eq!(
            shown,
            [
                ("SELL FOOD 81".to_string(), false),
                ("BUY FOOD 106".to_string(), true),
                ("SELL TIMBER 82".to_string(), true),
                ("BUY TIMBER 107".to_string(), false),
            ]
        );
        assert_eq!(row.last().unwrap().rect.centre(), BUY_TIMBER_AT);
        assert_eq!(row[0].rect.centre(), SELL_FOOD_AT);
        assert!(crate::hud::market_menu(&Input::new(0), &poor, HUD_SIZE).is_empty());
    }

    /// **The Market's keys** (item 5376, `docs/CLIENT_INPUT.md` §75):
    /// entries 353 to 360 on a Market selection. With the panel's button
    /// for the good, the key is the button: F sells food, shift F buys it,
    /// and a disabled button mints nothing. With no button for the good
    /// (`Options::exec@0072c4b0`'s `disable` 0), the key issues the order
    /// the button would: M sells metal, which the panel does not offer.
    /// Ctrl and alt take no row; a building that is no Market takes none.
    #[test]
    fn minted_the_market_keys_as_the_original() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let offer = [Some((106, 81)), Some((107, 82)), None, None, None, None];
        let key = |scene: &Scene, k: char, mods: Mods, who: u8| {
            let v = view(&c, scene, &terrain);
            let mut input = Input::new(0);
            input.selection = vec![ObjId { who, o: 2006 }];
            input.building = true;
            input.mods = mods;
            input.event(6714, Event::Key(k), &v).map(|o| o.2)
        };
        let plain = Mods::default();
        let shift = Mods {
            shift: true,
            ..Mods::default()
        };
        // The test's Market is the lobby's capital made a market; a city
        // takes F, M and the rest first (entries 277 to 280), so it is no
        // city here.
        let market_scene = |who, active, offer, bucket| {
            let mut s = market_scene(who, active, offer, bucket);
            s.buildings[0].village = false;
            s
        };
        let sell = |good| {
            Some(vec![Command::Sell {
                who: 0,
                good,
                flags: 0,
            }])
        };
        let buy = |good| {
            Some(vec![Command::Buy {
                who: 0,
                good,
                flags: 0,
            }])
        };
        let rich = market_scene(0, true, offer, [721, 425, 249, 0, 0, 0]);
        assert_eq!(key(&rich, 'f', plain, 0), sell(0), "F sells food");
        assert_eq!(key(&rich, 'f', shift, 0), buy(0), "shift F buys food");
        assert_eq!(key(&rich, 'F', plain, 0), buy(0), "a capital F buys food");
        assert_eq!(key(&rich, 't', plain, 0), sell(1), "T sells timber");
        assert_eq!(key(&rich, 't', shift, 0), buy(1), "shift T buys timber");
        assert_eq!(
            key(&rich, 'm', plain, 0),
            sell(4),
            "M: no button, the order"
        );
        assert_eq!(
            key(&rich, 'g', shift, 0),
            buy(5),
            "shift G: no button, the order"
        );
        let poor = market_scene(0, true, offer, [99, 425, 106, 0, 0, 0]);
        assert_eq!(key(&poor, 'f', plain, 0), None, "a disabled sale");
        assert_eq!(key(&poor, 't', shift, 0), None, "a disabled purchase");
        let ctrl = Mods {
            ctrl: true,
            ..Mods::default()
        };
        let alt = Mods {
            alt: true,
            ..Mods::default()
        };
        assert_eq!(key(&rich, 'f', ctrl, 0), None, "ctrl F");
        assert_eq!(key(&rich, 'f', alt, 0), None, "alt F");
        let mut other = market_scene(0, true, offer, [721, 425, 249, 0, 0, 0]);
        other.buildings[0].market = false;
        assert_eq!(key(&other, 'f', plain, 0), None, "no Market");
        // Another slot's Market: `lookup` asks no owner and the panel holds
        // no button for it, so the key issues for the console's leader.
        let theirs = market_scene(1, true, offer, [721; 6]);
        assert_eq!(
            key(&theirs, 'f', plain, 1),
            sell(0),
            "another slot's Market"
        );
    }

    /// **The pause key without a walk** (item 4252): a first press mints
    /// `pause(1)` alone and the pause stands; a press while it stands mints
    /// `pause(0)` on the same frame and lifts it. With nothing selected and
    /// the entry line closed, the key still mints: a pause names no object.
    #[test]
    fn minted_pause_key_toggles() {
        let (scene, terrain) = (Scene::default(), TerrainScene::default());
        let c = crate::pinned_camera();
        let v = view(&c, &scene, &terrain);
        let mut input = Input::new(0);
        assert_eq!(
            input.event(7, Event::Pause, &v),
            Some((7, 0, vec![Command::Pause { state: 1 }]))
        );
        assert!(input.paused);
        assert_eq!(
            input.event(7, Event::Pause, &v),
            Some((7, 0, vec![Command::Pause { state: 0 }]))
        );
        assert!(!input.paused);
    }

    /// The recordings on disk, as `rondata::recgame`'s census reads them:
    /// the bottle's `Logs\` and the install's `external-recgames/`.
    fn recordings_on_disk() -> Vec<std::path::PathBuf> {
        let home = std::env::var("HOME").unwrap_or_default();
        let logs = std::env::var("RON_RECGAME_DIR")
            .or_else(|_| std::env::var("RON_GAMELOG_DIR"))
            .unwrap_or_else(|_| {
                format!("{home}/ron-data/AppData/Roaming/Microsoft Games/Rise of Nations/Logs")
            });
        let install = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let mut out: Vec<std::path::PathBuf> = [logs.into(), install.join("external-recgames")]
            .iter()
            .filter_map(|d: &std::path::PathBuf| std::fs::read_dir(d).ok())
            .flatten()
            .filter_map(|e| {
                let p = e.ok()?.path();
                (p.extension()? == "rcx").then_some(p)
            })
            .collect();
        out.sort();
        out
    }

    /// **`INPUT_CHEATED`** (item 4250): of the chats the recordings on disk
    /// carry, those the entry line mints field for field when their text
    /// is typed into it by their own slot on their own frame, of all of
    /// them. Every one is a cheat line, the original's own mint
    /// (`ChatBox::on_modal_end`'s cheat arm). Seen red with the cheat arm
    /// taken out: 0 of 160, each parting at the plain box's `taunt` −1.
    const INPUT_CHEATED: (usize, usize) = (160, 160);

    /// The cheat arm against the original's own chats.
    #[test]
    fn minted_cheat_lines_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() {
            println!("skipping: no .rcx on disk (RON_RECGAME_DIR, RON_INSTALL)");
            return;
        }
        let (scene, terrain) = (Scene::default(), TerrainScene::default());
        let c = crate::pinned_camera();
        let v = view(&c, &scene, &terrain);
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for it in rondata::input::input(&rec) {
                let Command::Chat { text, .. } = &it.cmd else {
                    continue;
                };
                all += 1;
                let mut input = Input::new(it.play as u8);
                let mut got = None;
                for (_, _, ev) in typed(it.frame, text) {
                    got = got.or(input.event(it.frame, ev, &v));
                }
                if got == Some((it.frame, it.play, vec![it.cmd.clone()])) {
                    whole += 1;
                } else if all - whole <= 3 {
                    println!("CHEAT PARTS {it:?}: {got:?}");
                }
            }
        }
        println!("CHEATED {whole} of {all}");
        assert_eq!((whole, all), INPUT_CHEATED);
    }

    /// **The entry line's edges** (item 4250): it opens on Return and takes
    /// keys from the layer while open, Backspace takes a character, Escape
    /// sends nothing, the spaces at both ends are trimmed and a blank line
    /// sends nothing, the limit holds, and the arms the layer does not read
    /// mint nothing — a targeting first character, a taunt's digit, a game
    /// of three nations.
    #[test]
    fn minted_chat_line_edges() {
        let leader = |who| sim::observe::LeaderScene {
            who,
            tribe: 0,
            nation: String::new(),
            ages: 0,
            bucket: [0; 6],
            income: [0; 6],
            over_cap: [false; 6],
            control: 0,
            pop_cap: 0,
            market: [None; 6],
            enemies: vec![],
            available: [false; 6],
        };
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let two = Scene {
            leaders: vec![leader(0), leader(1)],
            ..Scene::default()
        };
        let three = Scene {
            leaders: vec![leader(0), leader(1), leader(2)],
            ..Scene::default()
        };
        let send = |scene: &Scene, evs: &[Event]| {
            let v = view(&c, scene, &terrain);
            let mut input = Input::new(1);
            input.selection = vec![ObjId { who: 1, o: 2000 }];
            input.building = true;
            let mut got = None;
            for ev in evs {
                got = got.or(input.event(7, *ev, &v));
            }
            (got, input)
        };
        let keys = |s: &str| -> Vec<Event> {
            let mut e = vec![Event::Enter];
            e.extend(s.chars().map(Event::Key));
            e.push(Event::Enter);
            e
        };
        let chat = |bits, text: &str| {
            Some((
                7,
                1,
                vec![Command::Chat {
                    bits,
                    taunt: -1,
                    taunt_num: 0,
                    text: text.to_string(),
                }],
            ))
        };
        // `c` would train at the selected building; the open line takes it.
        assert_eq!(send(&two, &keys("  cc hi ")).0, chat(3, "cc hi"));
        let mut bs = keys("hix");
        bs.insert(4, Event::Backspace);
        assert_eq!(send(&two, &bs).0, chat(3, "hi"));
        let (got, input) = send(&two, &[Event::Enter, Event::Key('h'), Event::Escape]);
        assert_eq!((got, input.line), (None, None));
        assert_eq!(send(&two, &keys("   ")).0, None);
        assert_eq!(send(&two, &keys("")).0, None);
        for s in ["*hi", "!hi", ";hi", ":hi", "@hi", "4", "12 food", "-3"] {
            assert_eq!(send(&two, &keys(s)).0, None, "{s}");
        }
        assert_eq!(send(&three, &keys("hi")).0, None);
        let long: String = std::iter::repeat_n('a', CHAT_LIMIT + 5).collect();
        let want: String = std::iter::repeat_n('a', CHAT_LIMIT).collect();
        assert_eq!(send(&two, &keys(&long)).0, chat(3, &want));
        // The cheat arm: the slot's own bit, `taunt` 0, any case.
        assert_eq!(
            send(&three, &keys("Cheat select 6 ")).0,
            Some((
                7,
                1,
                vec![Command::Chat {
                    bits: 2,
                    taunt: 0,
                    taunt_num: 0,
                    text: "Cheat select 6".to_string(),
                }],
            ))
        );
        // Closed, Return opens the line and nothing else changes.
        let (got, input) = send(&two, &[Event::Enter]);
        assert_eq!((got, input.line.as_deref()), (None, Some("")));
    }

    /// A unit for the walk-free box tests: slot `who`'s `o` of type `ti`,
    /// standing at `(x, 0)` with its formation bytes.
    pub(crate) fn unit(
        who: u8,
        o: i16,
        ti: i32,
        x: i32,
        form: i8,
        width: i8,
    ) -> sim::observe::UnitScene {
        sim::observe::UnitScene {
            id: ObjId { who, o },
            owner: who,
            uid: 0,
            ty: None,
            type_index: ti,
            form,
            form_width: width,
            pos: Pos { x, y: 0 },
            z: 0,
            facing: sim::movement::Angle(0),
            health: 1,
            max_health: 1,
            seen: true,
            attacks: true,
            plane: false,
            captain: o,
            crafts: vec![],
            spy: sim::observe::SpyMarks::default(),
            garrison_cost: 1,
            enters: vec![],
            figures: vec![],
        }
    }

    /// **The right drag** (item 4295, `docs/CLIENT_INPUT.md` §34.3): a
    /// `move_to` to the press's ground point, `set_angle` 1, the angle
    /// `find_angle` takes from it to the release's, the minimap's queue,
    /// and ctrl not read; nothing for a building, an empty selection, or a
    /// trader whose press names an object. The angles are pinned in the
    /// order's own units, a turn being `2^32`.
    /// **The original's left presses during a right drag, run1164's
    /// packet** (item 5418, `docs/CLIENT_INPUT.md` §82.2):
    /// `tools/recomp/drag_form.py` ran `Console::down@007cd8f0` (`param_3`
    /// 0) the row's number of times and then `Console::on_right_up
    /// @007cd3c0` from slot 1's seat at frame 4528. Each row is `(case,
    /// presses, (drag_form, drag_form_mod) at the right press, the drag
    /// past the slop, cursors.cursor, prefs & 0x400, the release's
    /// (set_angle, form, width) or nothing)`.
    #[allow(clippy::type_complexity)]
    pub(crate) const DRAG_FORM_ROWS: [(
        &str,
        u32,
        (i8, i8),
        bool,
        i32,
        bool,
        Option<(i32, i8, i8)>,
    ); 13] = [
        ("none", 0, (0, 50), true, -1, false, Some((1, 0, 50))),
        ("one", 1, (0, 50), true, -1, false, Some((1, 1, 50))),
        ("two", 2, (0, 50), true, -1, false, Some((1, 2, 50))),
        ("four", 4, (0, 50), true, -1, false, Some((1, 4, 50))),
        ("five", 5, (0, 50), true, -1, false, Some((1, 0, 50))),
        ("six", 6, (0, 50), true, -1, false, Some((1, 1, 50))),
        ("from_three", 2, (3, 50), true, -1, false, Some((1, 0, 50))),
        ("from_nine", 1, (9, 50), true, -1, false, Some((1, 0, 50))),
        ("width_kept", 1, (2, 70), true, -1, false, Some((1, 3, 70))),
        (
            "clicking_cursor_none",
            1,
            (0, 50),
            false,
            -1,
            false,
            Some((0, 1, 50)),
        ),
        ("clicking_cursor_14", 1, (0, 50), false, 14, false, None),
        (
            "cursor_14_dragged",
            1,
            (0, 50),
            true,
            14,
            false,
            Some((1, 1, 50)),
        ),
        ("prefs_400", 1, (0, 50), true, -1, true, None),
    ];

    /// **F09: a left press during a right drag cycles the formation the
    /// release mints** (item 5418, §82.3): each of [`DRAG_FORM_ROWS`]
    /// through the layer, the presses as [`Event::FormPress`] and the
    /// release as the window sends it, a [`Event::RightDrag`] past the
    /// slop and a [`Event::RightPress`] before it.
    #[test]
    fn a_left_press_in_a_right_drag_cycles_the_formation_as_the_original() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (press, release) = ((900, 500), (1000, 500));
        let mut got = vec![];
        for (case, presses, (form0, width0), dragged, cursor, pref, _) in DRAG_FORM_ROWS {
            let scene = Scene {
                units: vec![unit(0, 5, 2, 0, form0, width0)],
                ..Scene::default()
            };
            let v = view(&c, &scene, &terrain);
            let mut input = Input {
                selection: vec![ObjId { who: 0, o: 5 }],
                ..Input::new(0)
            };
            if pref {
                input.prefs.prefs |= 0x400;
            }
            for _ in 0..presses {
                assert_eq!(
                    input.event(3, Event::FormPress { dragged, cursor }, &v),
                    None,
                    "{case}"
                );
            }
            let ev = if dragged {
                Event::RightDrag {
                    x0: press.0,
                    y0: press.1,
                    x1: release.0,
                    y1: release.1,
                }
            } else {
                Event::RightPress {
                    x: release.0,
                    y: release.1,
                }
            };
            let minted = input.event(3, ev, &v).map(|o| match o.2[1] {
                Command::MoveTo {
                    set_angle,
                    form,
                    width,
                    ..
                } => (set_angle, form, width),
                ref other => panic!("{case}: {other:?}"),
            });
            got.push(minted);
            // Spent: the next right release mints the press's formation.
            assert_eq!(
                (input.form_presses, input.right_spoiled),
                (0, false),
                "{case}"
            );
        }
        let want: Vec<_> = DRAG_FORM_ROWS.iter().map(|r| r.6).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn minted_a_right_drag_faces_as_the_original() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let caravan = sim::ids::ty::CARAVAN as i32;
        let scene = Scene {
            units: vec![unit(0, 5, 2, 0, 9, 50), unit(0, 6, caravan, 4000, 0, 50)],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let mods = |shift, ctrl, alt| Mods { shift, ctrl, alt };
        let drag = |sel: i16, m: Mods, (x0, y0): (i32, i32), (x1, y1): (i32, i32)| {
            let mut input = Input {
                selection: vec![ObjId { who: 0, o: sel }],
                mods: m,
                ..Input::new(0)
            };
            input.event(3, Event::RightDrag { x0, y0, x1, y1 }, &v)
        };
        let none = mods(false, false, false);
        let (press, at) = ((900, 500), ground_at(&v, 900, 500).unwrap());
        // The four screen directions from one press, and no move at all.
        let mut angles = vec![];
        for release in [(1000, 500), (900, 600), (800, 500), (900, 400), (900, 500)] {
            let got = drag(5, none, press, release).unwrap();
            assert_eq!(got.0, 3);
            let Command::MoveTo {
                to_x,
                to_y,
                set_angle,
                angle,
                orders,
                queued,
                form,
                width,
                disembark,
            } = got.2[1]
            else {
                panic!("{got:?}");
            };
            assert_eq!(
                (
                    to_x, to_y, set_angle, orders, queued, form, width, disembark
                ),
                (at.x, at.y, 1, 1, QUEUE_NEW as i8, 9, 50, 0),
                "the press's point and the click's fields"
            );
            let to = ground_at(&v, release.0, release.1).unwrap();
            assert_eq!(angle, sim::movement::find_angle(to.x - at.x, to.y - at.y).0);
            angles.push(angle as u32);
        }
        println!("RIGHT DRAG ANGLES {angles:#x?}");
        assert_eq!(angles, RIGHT_DRAG_MINTED);
        // The queue is the minimap's; ctrl is not read.
        let queue = |m| match drag(5, m, press, (1000, 500)).unwrap().2[1] {
            Command::MoveTo { queued, .. } => i32::from(queued),
            _ => unreachable!(),
        };
        assert_eq!(
            [
                queue(mods(true, false, false)),
                queue(mods(false, false, true)),
                queue(mods(true, false, true)),
                queue(mods(false, true, false)),
            ],
            [QUEUE_LAST, QUEUE_FIRST, QUEUE_LAST, QUEUE_NEW]
        );
        // A trader's press on a unit finds no market and falls through to
        // the facing move (item 5373, §74).
        let (cx, cy) = v.pixel(4000, 0, 0);
        assert!(drag(6, none, (cx, cy), (cx + 100, cy)).is_some());
        assert!(drag(6, none, press, (1000, 500)).is_some());
        assert!(drag(5, none, (cx, cy), (cx + 100, cy)).is_some());
        let mut building = Input {
            selection: vec![ObjId { who: 0, o: 2000 }],
            building: true,
            ..Input::new(0)
        };
        let d = Event::RightDrag {
            x0: 900,
            y0: 500,
            x1: 1000,
            y1: 500,
        };
        assert_eq!(building.event(3, d, &v), None);
        assert_eq!(Input::new(0).event(3, d, &v), None);
    }

    /// **A plane's and a trader's right drag** (item 5373,
    /// `docs/CLIENT_INPUT.md` §74), against the original's bytes on
    /// run1164's packet (§72.2): a selection with a plane issues
    /// `patrol(drag_x, drag_y, queue)`; a trader whose search finds no
    /// building of a slot not at war with it (an enemy's building, a unit,
    /// the ground) issues the facing `move_to`; a trader whose search finds
    /// one issues `trade` when `verify_trade` passes and nothing when it
    /// refuses. Red on the base: `move_to`, nothing, nothing.
    #[test]
    fn minted_a_plane_and_a_trader_drag_as_the_original() {
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let template = r.scene(None).buildings[0];
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let bare = Scene::default();
        let probe = view(&c, &bare, &terrain);
        let (press, release) = ((900, 500), (940, 525));
        let at = ground_at(&probe, press.0, press.1).unwrap();
        let caravan = sim::ids::ty::CARAVAN as i32;
        let mut plane = unit(0, 45, 0x130, 9000, 0, 50);
        plane.plane = true;
        let building = |who: u8, o: i16, p: Pos| sim::observe::BuildingScene {
            id: ObjId { who, o },
            owner: who,
            pos: p,
            z: 0,
            seen: true,
            ..template
        };
        let mut me = leader_scene(0);
        me.enemies = vec![1];
        let scene = Scene {
            units: vec![
                plane,
                unit(0, 26, caravan, 4000, 0, 50),
                unit(1, 7, 2, -4000, 0, 50),
            ],
            buildings: vec![building(1, 2018, at)],
            leaders: vec![me, leader_scene(1)],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let drag = |v: &View, sel: i16, m: Mods, (x0, y0): (i32, i32), (x1, y1): (i32, i32)| {
            let mut input = Input {
                selection: vec![ObjId { who: 0, o: sel }],
                mods: m,
                ..Input::new(0)
            };
            input.event(3, Event::RightDrag { x0, y0, x1, y1 }, v)
        };
        let none = Mods::default();
        // A plane's drag: `patrol` at the press's point, the minimap's
        // queue; no facing.
        let got = drag(&v, 45, none, press, release).unwrap();
        assert_eq!(
            got.2[1],
            Command::Patrol {
                to_x: at.x,
                to_y: at.y,
                queued: QUEUE_NEW as i8
            },
            "a plane's drag is `patrol(drag_x, drag_y, 2)`"
        );
        let shifted = Mods {
            shift: true,
            ..none
        };
        assert!(matches!(
            drag(&v, 45, shifted, press, release).unwrap().2[1],
            Command::Patrol { queued, .. } if i32::from(queued) == QUEUE_LAST
        ));
        // A trader on the enemy's Market: the search admits no enemy's
        // slot, so the facing move, as on the ground.
        let facing = |got: Option<Order>| match got.map(|o| o.2[1].clone()) {
            Some(Command::MoveTo {
                to_x,
                to_y,
                set_angle: 1,
                queued,
                ..
            }) => Some((to_x, to_y, i32::from(queued))),
            other => panic!("the facing move: {other:?}"),
        };
        assert_eq!(
            facing(drag(&v, 26, none, press, release)),
            Some((at.x, at.y, QUEUE_NEW)),
            "a trader on an enemy's building"
        );
        let (ux, uy) = v.pixel(-4000, 0, 0);
        assert!(
            facing(drag(&v, 26, none, (ux, uy), (ux + 40, uy))).is_some(),
            "a trader on a unit"
        );
        // Its own building with no walk to ask: ours refuses.
        let own = Scene {
            buildings: vec![building(0, 2018, at)],
            ..scene.clone()
        };
        assert_eq!(
            drag(&view(&c, &own, &terrain), 26, none, press, release),
            None
        );

        // The walk's own answers: slot 0's capital at the lobby pairs with
        // nothing, so `verify_trade` refuses it. A release on another of
        // its own buildings, no city, is not found (the search's `is_trade`
        // flag, item 5429, §86): refused the same. Marked a city in the
        // scene, the search finds it, `verify_trade` passes, and the drag
        // issues `trade(first, 0, second, 0, queue)`.
        let capital = *r
            .scene(None)
            .buildings
            .iter()
            .find(|b| b.owner == 0 && b.village)
            .expect("slot 0's capital at the lobby");
        let second = r
            .sim()
            .buildings
            .iter()
            .find(|b| b.alive && b.owner == 0 && b.index != capital.id.o)
            .map(|b| ObjId { who: 0, o: b.index });
        let Some(second) = second else {
            panic!("slot 0 holds one building at the lobby; the second end needs another");
        };
        let mut walked = r.scene(Some(0));
        walked.units = scene.units.clone();
        let far = Pos {
            x: at.x + 30_000,
            y: at.y,
        };
        for b in &mut walked.buildings {
            if b.id == capital.id {
                (b.pos, b.z) = (at, 0);
            } else if b.id == second {
                let to = ground_at(&probe, release.0, release.1).unwrap();
                (b.pos, b.z) = (to, 0);
            } else {
                b.pos = far;
            }
        }
        let v = View {
            sim: Some(r.sim()),
            ..view(&c, &walked, &terrain)
        };
        let away = (press.0 + 200, press.1 + 200);
        assert_eq!(
            drag(&v, 26, none, press, away),
            None,
            "its one city pairs with nothing: refused"
        );
        assert_eq!(
            drag(&v, 26, none, press, release),
            None,
            "a release on a building that is no city finds no second end"
        );
        for b in &mut walked.buildings {
            if b.id == second {
                b.village = true;
            }
        }
        let v = View {
            sim: Some(r.sim()),
            ..view(&c, &walked, &terrain)
        };
        let got = drag(&v, 26, none, press, release).unwrap();
        assert_eq!(
            got.2[1],
            Command::Trade {
                ox: i32::from(capital.id.o),
                whom: 0,
                oxx: i32::from(second.o),
                whose: 0,
                queued: QUEUE_NEW
            }
        );
    }

    /// **The attack-move** (item 4297, `docs/CLIENT_INPUT.md` §35.3): ctrl on
    /// a unit selection's right press mints `ATTACK_TO` to the ground
    /// point, no facing, −1/−1, the dispatch's queue, before any object
    /// under the press; with alt too, `MOVE_TO` with the formation, unless
    /// the profile's `0x400` hides alt. On the minimap ctrl mints
    /// `ATTACK_TO` at the map point with the minimap's queue, alt or not.
    /// A building's selection keeps its gather point.
    #[test]
    fn minted_an_attack_move_as_the_original() {
        let terrain = TerrainScene {
            width: 64,
            height: 64,
            ..TerrainScene::default()
        };
        let c = crate::pinned_camera();
        let bare = Scene::default();
        let probe = view(&c, &bare, &terrain);
        let at = ground_at(&probe, 900, 500).unwrap();
        // An enemy unit and one's own, both under the press.
        let mut enemy = unit(1, 7, 2, at.x, 0, 50);
        enemy.pos = at;
        let mut friend = unit(0, 6, 2, at.x, 0, 50);
        friend.pos = Pos {
            x: at.x,
            y: at.y + 1,
        };
        let scene = Scene {
            units: vec![unit(0, 5, 2, 0, 9, 50), enemy, friend],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        assert!(v.names_object(900, 500), "the press names an object");
        let mods = |shift, ctrl, alt| Mods { shift, ctrl, alt };
        let press = |m: Mods, prefs: u32, e: Event| {
            let mut input = Input {
                selection: vec![ObjId { who: 0, o: 5 }],
                mods: m,
                ..Input::new(0)
            };
            input.prefs.prefs |= prefs;
            input.event(3, e, &v).map(|o| o.2)
        };
        let ground = Event::RightPress { x: 900, y: 500 };
        let atk = |at: Pos, q: i32| Command::MoveTo {
            to_x: at.x,
            to_y: at.y,
            set_angle: 0,
            angle: 0,
            orders: 2,
            queued: q as i8,
            form: -1,
            width: -1,
            disembark: 0,
        };
        // Without ctrl the press on the enemy is the attack.
        let got = press(mods(false, false, false), 0, ground).unwrap();
        assert!(matches!(got[1], Command::Attack { .. }), "{got:?}");
        for (m, prefs, want) in [
            (mods(false, true, false), 0, atk(at, QUEUE_NEW)),
            (mods(true, true, false), 0, atk(at, QUEUE_LAST)),
            (mods(false, true, true), 0, move_to(at, 9, 50, QUEUE_NEW)),
            (mods(true, true, true), 0, move_to(at, 9, 50, QUEUE_FIRST)),
            (mods(false, true, true), 0x400, atk(at, QUEUE_NEW)),
            (mods(true, true, true), 0x400, atk(at, QUEUE_LAST)),
        ] {
            let got = press(m, prefs, ground).unwrap();
            assert_eq!(got.len(), 2, "{m:?}");
            assert!(matches!(got[0], Command::Group { .. }));
            assert_eq!(got[1], want, "{m:?} prefs {prefs:#x}");
            assert_eq!(
                rondata::commands::encode(&got[1..]),
                rondata::commands::encode(std::slice::from_ref(&want))
            );
        }
        // The minimap: `ATTACK_TO` in place of `MOVE_TO`, alt or not.
        let to = Pos { x: 9574, y: 25876 };
        let map = Event::map_right_click(to.x, to.y);
        for (m, want) in [
            (mods(false, true, false), atk(to, QUEUE_NEW)),
            (mods(true, true, false), atk(to, QUEUE_LAST)),
            (mods(false, true, true), atk(to, QUEUE_FIRST)),
            (mods(false, false, false), move_to(to, -1, -1, QUEUE_NEW)),
        ] {
            assert_eq!(press(m, 0, map).unwrap()[1], want, "{m:?} the minimap");
        }
        // Nothing for an empty selection; a building's selection takes the
        // minimap's gather point, `add_to_end` 1 under ctrl (item 4302).
        let ctrl = mods(false, true, false);
        let mut empty = Input {
            mods: ctrl,
            ..Input::new(0)
        };
        assert_eq!(empty.event(3, ground, &v), None);
        assert_eq!(empty.event(3, map, &v), None);
        let mut building = Input {
            selection: vec![ObjId { who: 0, o: 2000 }],
            building: true,
            mods: ctrl,
            ..Input::new(0)
        };
        assert_eq!(
            building.event(3, map, &v).map(|o| o.2[1].clone()),
            Some(Command::GatherPoint {
                x: to.x,
                y: to.y,
                action: 0,
                add_to_end: 1
            })
        );
    }

    /// **`INPUT_PICKED`** (item 4349, `docs/CLIENT_INPUT.md` §32.10): the
    /// standard panel's three pick buttons, each pressed and then a left
    /// press on the map, against the order `Options::picked_spot`'s arm
    /// issues: (equal, cases).
    const INPUT_PICKED: (usize, usize) = (24, 24);

    /// **The pick buttons** (item 4349, §32.10): `OPTION_MOVE_TO`,
    /// `OPTION_ATTACK_TO` and `OPTION_REPAIR` pressed, then a press on an
    /// enemy unit, one's own unit, the ground and one's own buildings, at
    /// the pinned camera; each order held byte for byte.
    #[test]
    fn minted_the_pick_buttons_as_the_original() {
        if lobby().is_err() {
            println!("skipping: no lobby for a building record");
            return;
        }
        let terrain = TerrainScene {
            width: 64,
            height: 64,
            ..TerrainScene::default()
        };
        let c = crate::pinned_camera();
        let bare = Scene::default();
        let probe = view(&c, &bare, &terrain);
        let px = [
            (900, 500),
            (600, 400),
            (1200, 600),
            (700, 700),
            (1100, 300),
            (1300, 800),
            (500, 800),
            (1500, 450),
        ];
        let at: Vec<Pos> = px
            .iter()
            .map(|&(x, y)| ground_at(&probe, x, y).unwrap())
            .collect();
        let placed = |mut u: sim::observe::UnitScene, k: usize| {
            u.pos = at[k];
            u
        };
        let mut citizen = unit(0, 5, script::CITIZEN, 0, 9, 50);
        citizen.pos = Pos { x: 0, y: 9000 };
        citizen.spy.peasant = true;
        let mut slinger = unit(0, 8, 2, 0, 9, 50);
        slinger.pos = Pos { x: 0, y: 9100 };
        let mut pacifist = unit(0, 9, 2, 0, 9, 50);
        (pacifist.pos, pacifist.attacks) = (Pos { x: 0, y: 9200 }, false);
        let building = |o: i16, k: usize, f: &dyn Fn(&mut sim::observe::BuildingScene)| {
            let mut b = city_building(if o >= 3000 { 1 } else { 0 }, o);
            (b.city, b.trains, b.village, b.gather) = (false, false, false, None);
            (b.pos, b.z, b.health, b.hits) = (at[k], 0, 100, 100);
            f(&mut b);
            b
        };
        let scene = Scene {
            units: vec![
                citizen,
                slinger,
                pacifist,
                placed(unit(1, 7, 2, 0, 0, 50), 0),
                placed(unit(0, 6, 2, 0, 0, 50), 1),
            ],
            buildings: vec![
                building(2001, 3, &|b| b.active = false),
                building(2002, 4, &|b| b.health = 60),
                building(2003, 5, &|b| {
                    (b.health, b.gather) = (60, Some((1, Some(3))))
                }),
                building(2004, 6, &|b| b.gather = Some((1, Some(3)))),
                building(3005, 7, &|_| ()),
                building(3006, 6, &|b| b.pos.y += 1),
            ],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let id = |who, o| ObjId { who, o };
        // One case: the selection, the pick, the modifiers, a right press
        // first or not, the pixel; the order, and whether the pick stands.
        let pick = |sel: ObjId, option, m: Mods, right: bool, (x, y): (i32, i32)| {
            let mut input = Input {
                selection: vec![sel],
                mods: m,
                ..Input::new(0)
            };
            if right {
                input.event(3, Event::RightPress { x: 100, y: 100 }, &v);
            }
            input.event(3, Event::Pick(option), &v);
            let armed = input.picking;
            let got = input.event(3, Event::Press { x, y }, &v).map(|o| o.2);
            (armed, got, input.picking)
        };
        let none = Mods::default();
        let shift = Mods {
            shift: true,
            ..Mods::default()
        };
        let cz = id(0, 5);
        let follow = |who: u8, o: i16, q| Command::Follow {
            ox: i32::from(o),
            whom: i32::from(who),
            queued: q,
        };
        let swarm = |o: i16, orders| Command::SwarmAround {
            ox: i32::from(o),
            whom: 0,
            queued: QUEUE_NEW,
            orders,
        };
        let attack = |who: u8, o: i16| Command::Attack {
            ox: i32::from(o),
            whom: i32::from(who),
            ignore: 0,
            queued: QUEUE_NEW,
        };
        let guard = Command::Guard {
            ox: 6,
            whom: 0,
            queued: QUEUE_NEW,
        };
        let gp = Pos {
            x: at[2].x,
            y: at[2].y,
        };
        #[allow(clippy::type_complexity)]
        let cases: Vec<(
            &str,
            ObjId,
            i32,
            Mods,
            bool,
            (i32, i32),
            Option<Command>,
            Option<i32>,
        )> = vec![
            (
                "move: an enemy unit",
                cz,
                OPTION_MOVE_TO,
                none,
                false,
                px[0],
                Some(follow(1, 7, QUEUE_NEW)),
                None,
            ),
            (
                "move: one's own unit",
                cz,
                OPTION_MOVE_TO,
                none,
                false,
                px[1],
                Some(follow(0, 6, QUEUE_NEW)),
                None,
            ),
            (
                "move: the ground, Console::clear's form",
                cz,
                OPTION_MOVE_TO,
                none,
                false,
                px[2],
                Some(move_to(gp, 0, -1, QUEUE_NEW)),
                None,
            ),
            (
                "move: the ground, the right press's form",
                cz,
                OPTION_MOVE_TO,
                none,
                true,
                px[2],
                Some(move_to(gp, 9, 50, QUEUE_NEW)),
                None,
            ),
            (
                "move: one's own site is the ground",
                cz,
                OPTION_MOVE_TO,
                none,
                false,
                px[3],
                Some(move_to(at[3], 0, -1, QUEUE_NEW)),
                None,
            ),
            (
                "move: shift keeps the pick",
                cz,
                OPTION_MOVE_TO,
                shift,
                false,
                px[0],
                Some(follow(1, 7, QUEUE_LAST)),
                Some(OPTION_MOVE_TO),
            ),
            (
                "move: a slinger",
                id(0, 8),
                OPTION_MOVE_TO,
                none,
                false,
                px[0],
                Some(follow(1, 7, QUEUE_NEW)),
                None,
            ),
            (
                "attack: an enemy unit",
                cz,
                OPTION_ATTACK_TO,
                none,
                false,
                px[0],
                Some(attack(1, 7)),
                None,
            ),
            (
                "attack: one's own unit",
                cz,
                OPTION_ATTACK_TO,
                none,
                false,
                px[1],
                Some(guard.clone()),
                None,
            ),
            (
                "attack: the ground",
                cz,
                OPTION_ATTACK_TO,
                none,
                false,
                px[2],
                Some(attack_to(gp, QUEUE_NEW)),
                None,
            ),
            (
                "attack: one's own building is the ground",
                cz,
                OPTION_ATTACK_TO,
                none,
                false,
                px[4],
                Some(attack_to(at[4], QUEUE_NEW)),
                None,
            ),
            (
                "attack: an enemy building",
                cz,
                OPTION_ATTACK_TO,
                none,
                false,
                px[7],
                Some(attack(1, 3005)),
                None,
            ),
            (
                "attack: an enemy building beside one's own",
                cz,
                OPTION_ATTACK_TO,
                none,
                false,
                px[6],
                Some(attack(1, 3006)),
                None,
            ),
            (
                "attack: shift keeps the pick",
                cz,
                OPTION_ATTACK_TO,
                shift,
                false,
                px[2],
                Some(attack_to(gp, QUEUE_LAST)),
                Some(OPTION_ATTACK_TO),
            ),
            (
                "repair: one's own site",
                cz,
                OPTION_REPAIR,
                none,
                false,
                px[3],
                Some(swarm(2001, BUILD_AT)),
                None,
            ),
            (
                "repair: a damaged building",
                cz,
                OPTION_REPAIR,
                none,
                false,
                px[4],
                Some(swarm(2002, REPAIR)),
                None,
            ),
            (
                "repair: a damaged camp with room repairs",
                cz,
                OPTION_REPAIR,
                none,
                false,
                px[5],
                Some(swarm(2003, REPAIR)),
                None,
            ),
            (
                "repair: a whole camp with room gathers",
                cz,
                OPTION_REPAIR,
                none,
                false,
                px[6],
                Some(Command::Gather {
                    ox: 2004,
                    queued: QUEUE_NEW,
                }),
                None,
            ),
            (
                "repair: the ground spends the pick",
                cz,
                OPTION_REPAIR,
                none,
                false,
                px[2],
                None,
                None,
            ),
            (
                "repair: an enemy building",
                cz,
                OPTION_REPAIR,
                none,
                false,
                px[7],
                None,
                None,
            ),
            (
                "repair: shift keeps the pick, QUEUE_NEW",
                cz,
                OPTION_REPAIR,
                shift,
                false,
                px[4],
                Some(swarm(2002, REPAIR)),
                Some(OPTION_REPAIR),
            ),
        ];
        let mut row = (0, 0);
        for (name, sel, option, m, right, p, want, stands) in cases {
            row.1 += 1;
            let (armed, got, after) = pick(sel, option, m, right, p);
            let cmd = got.as_ref().map(|g| {
                assert_eq!(g.len(), 2, "{name}: {g:?}");
                assert!(matches!(g[0], Command::Group { .. }), "{name}");
                g[1].clone()
            });
            let bytes = |c: &Option<Command>| {
                c.as_ref()
                    .map(|c| rondata::commands::encode(std::slice::from_ref(c)))
            };
            let ok = armed == Some(option)
                && cmd == want
                && bytes(&cmd) == bytes(&want)
                && after == stands;
            if ok {
                row.0 += 1;
            } else {
                println!(
                    "PICKED {name}: armed {armed:?}, got {cmd:?}, want {want:?}, stands {after:?}"
                );
            }
        }
        // The arming: a selection that cannot attack arms no Attack pick,
        // one with no citizen no Repair pick, and a building's none.
        for (name, sel, option, building) in [
            ("no attacker", id(0, 9), OPTION_ATTACK_TO, false),
            ("no citizen", id(0, 8), OPTION_REPAIR, false),
            ("a building", id(0, 2001), OPTION_MOVE_TO, true),
        ] {
            row.1 += 1;
            let mut input = Input {
                selection: vec![sel],
                building,
                ..Input::new(0)
            };
            input.event(3, Event::Pick(option), &v);
            if input.picking.is_none() {
                row.0 += 1;
            } else {
                println!("PICKED {name}: armed {:?}", input.picking);
            }
        }
        // The right press's arms differ from the Repair pick's on the
        // damaged camp with room: the dispatch gathers.
        let mut right = Input {
            selection: vec![cz],
            ..Input::new(0)
        };
        let (x5, y5) = px[5];
        assert_eq!(
            right
                .event(3, Event::RightPress { x: x5, y: y5 }, &v)
                .map(|o| o.2[1].clone()),
            Some(Command::Gather {
                ox: 2003,
                queued: QUEUE_NEW
            })
        );
        println!("INPUT_PICKED {row:?}");
        assert_eq!(row, INPUT_PICKED);
    }

    /// The angles [`minted_a_right_drag_faces_as_the_original`] mints at
    /// the pinned camera, for a drag right, down, left and up the screen
    /// from `(900, 500)`, and none: no move is `find_angle(0, 0)`, south.
    /// The camera's turn puts a drag right on the screen near north-east.
    const RIGHT_DRAG_MINTED: [u32; 5] = [
        0x204d_0000,
        0x5fbc_0000,
        0x9fc5_0000,
        0xe044_0000,
        0x8000_0000,
    ];

    /// `tools/recomp/click_drag.py`'s strings, in its order (item 5420,
    /// §83.2), and what `String::convert_int@00a15fc0` answered for each
    /// on run1164's packet (frame 4528), the host's `_wtoi` and ctype
    /// stubbed as the tool documents.
    const CONVERT_STRINGS: [&str; 31] = [
        "20",
        "0",
        "-1",
        "+7",
        "  12",
        "12abc",
        "abc",
        "",
        "0x1f",
        "0X40",
        "0b101",
        "0B11",
        "0d42",
        "0D9",
        "007",
        "2147483647",
        "99999999999",
        "-2147483648",
        "1e3",
        "0x",
        "0b",
        "0d",
        "0xg",
        "\t9",
        "-0x10",
        "0xffffffff",
        "0x100000005",
        "0b1012",
        "0x1F2G",
        "0d-5",
        "0d0x10",
    ];
    const ORIGINAL_INT_ANSWERS: [i32; 31] = [
        20,
        0,
        -1,
        7,
        12,
        12,
        0,
        0,
        31,
        64,
        5,
        3,
        42,
        9,
        7,
        2147483647,
        2147483647,
        -2147483648,
        1,
        0,
        0,
        0,
        0,
        9,
        0,
        -1,
        5,
        5,
        498,
        -5,
        0,
    ];

    /// The tool's move sweep (§83.2): the fallbacks, then each field alone
    /// at each of five values; per profile the left button over every
    /// elapsed tick, then the right at elapsed 0; each over every
    /// distance, along x and then the diagonal (−d, d).
    const VARIED: [[i32; 5]; 4] = [
        [-1, 0, 2, 9, 100],
        [-1, 0, 10, 35, 200],
        [-1, 0, 30, 100, 300],
        [-1, 0, 2, 15, 40],
    ];
    const ELAPSED: [i64; 10] = [0, 1, 2, 3, 5, 6, 9, 10, 100, 101];
    const DISTANCES: [i32; 26] = [
        0, 1, 2, 3, 6, 7, 10, 11, 15, 16, 20, 21, 30, 31, 35, 36, 40, 41, 64, 65, 100, 101, 200,
        201, 300, 301,
    ];
    /// What the slice of `Console::on_mouse_move@007cef20` from `7cf111`
    /// to `7cf1a1` left in `clicking` on each row of the sweep, run on
    /// run1164's packet's own console with the row's four fields poked:
    /// one bit a row, four rows a hex digit, the first the digit's bit 3;
    /// 1 still a click, 0 crossed.
    const ORIGINAL_CLICK_DRAG: &str = concat!(
        "fffffffff8000fffffffff8000fffffffff8000fffffffff8000fffffffff8000ffffa80000000ffffa80000000ffffa",
        "80000000ffffa80000000ffffa80000000ff80000000000ffffa80000000ffffa80000000ffffa80000000ffffa80000",
        "000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ff80000000000ff",
        "fffffff8000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80",
        "000000ffffa80000000ffffa80000000ff80000000000fffffffff8000fffffffff8000fffffffff8000ffffa8000000",
        "0ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ff80000000000ffff",
        "fffff8000fffffffff8000fffffffff8000fffffffff8000fffffffff8000fffffffff8000fffffffff8000ffffa8000",
        "0000ffffa80000000ffffa80000000ff80000000000fffffffff8000fffffffff8000fffffffff8000fffffffff8000f",
        "ffffffff8000fffffffff8000fffffffff8000fffffffff8000fffffffff8000ffffa80000000ff80000000000ffffff",
        "fff8000fffffffff8000fffffffff8000fffffffff8000fffffffff80000000000000000000000000000000000000000",
        "0000000000000000000000000000ff80000000000fffffffff8000fffffffff8000fffffffff8000fffffffff8000fff",
        "ffffff8000c000000000000c000000000000c000000000000c000000000000c000000000000ff80000000000ffffffff",
        "f8000fffffffff8000fffffffff8000fffffffff8000fffffffff8000fff8000000000fff8000000000fff8000000000",
        "fff8000000000fff8000000000ff80000000000fffffffff8000fffffffff8000fffffffff8000fffffffff8000fffff",
        "ffff8000ffffffa800000ffffffa800000ffffffa800000ffffffa800000ffffffa800000ff80000000000fffffffff8",
        "000fffffffff8000fffffffff8000fffffffff8000fffffffff8000fffffffffff80fffffffffff80fffffffffff80ff",
        "fffffffff80fffffffffff80ff8000000000000000000000000000000000000000000000000000000000000000000000",
        "000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ff80000000000c00000000000",
        "0c000000000000c000000000000c000000000000c000000000000ffffa80000000ffffa80000000ffffa80000000ffff",
        "a80000000ffffa80000000ff80000000000fffffe8000000fffffe8000000fffffe8000000fffffe8000000fffffe800",
        "0000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ff80000000000ffffffffff800f",
        "fffffffff800ffffffffff800ffffffffff800ffffffffff800ffffa80000000ffffa80000000ffffa80000000ffffa8",
        "0000000ffffa80000000ff80000000000fffffffffffe8fffffffffffe8fffffffffffe8fffffffffffe8fffffffffff",
        "e8ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000ff80000000000fffffffff8000fff",
        "ffffff8000fffffffff8000fffffffff8000fffffffff8000ffffa80000000ffffa80000000ffffa80000000ffffa800",
        "00000ffffa800000000000000000000fffffffff8000fffffffff8000fffffffff8000fffffffff8000fffffffff8000",
        "ffffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000c000000000000fffffffff8000fffff",
        "ffff8000fffffffff8000fffffffff8000fffffffff8000ffffa80000000ffffa80000000ffffa80000000ffffa80000",
        "000ffffa80000000f800000000000fffffffff8000fffffffff8000fffffffff8000fffffffff8000fffffffff8000ff",
        "ffa80000000ffffa80000000ffffa80000000ffffa80000000ffffa80000000fffe800000000fffffffff8000fffffff",
        "ff8000fffffffff8000fffffffff8000fffffffff8000ffffa80000000ffffa80000000ffffa80000000ffffa8000000",
        "0ffffa80000000ffffffaa80000",
    );

    fn click_drag_rows() -> Vec<(ClickDrag, u8, i64, i32, i32)> {
        let mut profiles = vec![ClickDrag::FALLBACKS];
        for (field, values) in VARIED.iter().enumerate() {
            for &v in values {
                let mut p = ClickDrag::FALLBACKS;
                *[&mut p.timing, &mut p.low, &mut p.high, &mut p.right][field] = v;
                profiles.push(p);
            }
        }
        let mut rows = Vec::new();
        for p in profiles {
            let presses = ELAPSED.iter().map(|&e| (1, e)).chain([(2, 0)]);
            for (button, elapsed) in presses {
                for d in DISTANCES {
                    for (dx, dy) in [(d, 0), (-d, d)] {
                        rows.push((p, button, elapsed, dx, dy));
                    }
                }
            }
        }
        rows
    }

    /// **F04: a profile's thresholds decide a stroke as the original's
    /// move decision does** (item 5420, `docs/CLIENT_INPUT.md` §83): each
    /// of the four fields varied alone, 12,012 rows, through
    /// [`Stroke::under`] as the window builds it.
    #[test]
    fn a_profile_s_thresholds_decide_a_stroke_as_the_original_s() {
        let rows = click_drag_rows();
        let bits: Vec<bool> = ORIGINAL_CLICK_DRAG
            .chars()
            .flat_map(|c| {
                let d = c.to_digit(16).expect("a hex digit");
                [8, 4, 2, 1].map(|b| d & b != 0)
            })
            .collect();
        assert_eq!(rows.len(), bits.len(), "the sweep's rows");
        let parted: Vec<String> = rows
            .iter()
            .zip(&bits)
            .filter_map(|(&(p, button, elapsed, dx, dy), &click)| {
                let mut stroke = Stroke::under((500, 500), 1000, p);
                if button == 1 {
                    stroke.move_left((500 + dx, 500 + dy), 1000 + elapsed);
                } else {
                    stroke.move_right((500 + dx, 500 + dy));
                }
                (stroke.dragged == click).then(|| {
                    format!("{p:?} button {button} elapsed {elapsed} ({dx}, {dy}): the original's click {click}")
                })
            })
            .collect();
        println!(
            "INPUT_CLICK_DRAG {} of {}",
            rows.len() - parted.len(),
            rows.len()
        );
        assert!(
            parted.is_empty(),
            "{} of {} rows part, the first: {:#?}",
            parted.len(),
            rows.len(),
            &parted[..parted.len().min(6)]
        );
    }

    /// **F04: a value's integer is `String::convert_int`'s** (§83.2), on
    /// every string the tool ran, and the oracle prefix's own
    /// `rise2.ini` lines load the fallbacks.
    #[test]
    fn a_profile_value_converts_as_the_original_s() {
        let ours = CONVERT_STRINGS.map(convert_int);
        assert_eq!(ours, ORIGINAL_INT_ANSWERS, "{CONVERT_STRINGS:?}");
        let prefix = "[RISE OF NATIONS]\r\nLanguage=EN\r\nESCKeyGoesToMenu=1\r\nClickDragTiming=5\r\n\
                      ClickDragLowSensitive=20\r\nClickDragHighSensitive=64\r\nClickDragRightSensitive=6\r\n";
        assert_eq!(ClickDrag::from_prefs(prefix), ClickDrag::FALLBACKS);
        assert_eq!(ClickDrag::from_prefs(""), ClickDrag::FALLBACKS);
        // One field at a time, the rest at their fallbacks; another
        // section's key is not the profile's.
        let one = |line: &str| {
            ClickDrag::from_prefs(&format!(
                "[Other]\nClickDragLowSensitive=1\n[rise of nations]\n{line}\n"
            ))
        };
        let f = ClickDrag::FALLBACKS;
        assert_eq!(one("ClickDragTiming = 0x10"), ClickDrag { timing: 16, ..f });
        assert_eq!(one("clickdraglowsensitive=35"), ClickDrag { low: 35, ..f });
        assert_eq!(
            one("ClickDragHighSensitive=\"100\""),
            ClickDrag { high: 100, ..f }
        );
        assert_eq!(
            one("ClickDragRightSensitive=-1"),
            ClickDrag { right: -1, ..f }
        );
        assert_eq!(
            one("ClickDragRightSensitive=abc"),
            ClickDrag { right: 0, ..f }
        );
    }

    /// **Run2817's `rise2.ini` lines** (item 5422, §83.5): each key in a form
    /// the host's lexing and ours could part on, as `--rise2-lines` wrote
    /// them into the lane's file in place of the fallbacks' lines.
    const RUN2817_LINES: &str = include_str!("../../../tools/explore/rise2-clickdrag-5422.txt");
    /// What the original's console held at `+0x1cf4` on run2817's packet
    /// (logger frame 2, `click_drag.py --held`), timing, low, high, right.
    const RUN2817_HELD: [i32; 4] = [-12, 30, 0, 9];
    /// The strings the host wrote back for the four keys
    /// (`rise2-after.ini`): `GetPrivateProfileStringW`'s answer, as
    /// `Prefs::get` passed it to `WritePrivateProfileStringW`.
    const RUN2817_WRITTEN_BACK: [&str; 4] = ["-12", "0x1E", "", "+9"];

    /// F04 on the oracle host (§83.5): ours' loader, on the take's own
    /// lines, gives the four the original's console held, and its lexing
    /// gives each string the host wrote back.
    #[test]
    fn a_varied_rise2_loads_as_the_original_s_console_held() {
        let text = format!("[RISE OF NATIONS]\r\nStartReveal=1\r\n{RUN2817_LINES}");
        let ours = ClickDrag::from_prefs(&text);
        assert_eq!(
            [ours.timing, ours.low, ours.high, ours.right],
            RUN2817_HELD,
            "{RUN2817_LINES:?}"
        );
        let lexed = ClickDrag::KEYS.map(|k| profile_string(&text, ClickDrag::SECTION, k));
        assert_eq!(lexed, RUN2817_WRITTEN_BACK.map(Some));
    }

    /// **Run2820's `rise2.ini` lines** (item 5430, §87): the forms run2817
    /// did not write, a value past 32 bits, a key twice, an inline `;`, and
    /// a key with no `=` ahead of the same key with one.
    const RUN2820_LINES: &str = include_str!("../../../tools/explore/rise2-clickdrag-5430.txt");
    /// What the original's console held at `+0x1cf4` on run2820's packet
    /// (logger frame 2, `click_drag.py --held`), timing, low, high, right.
    const RUN2820_HELD: [i32; 4] = [2_147_483_647, 11, 40, 6];
    /// The strings the host wrote back (`rise2-after.ini`), each onto the
    /// first line of its key: `None` is the key with no `=`, where
    /// `GetPrivateProfileStringW` gave `Prefs::get`'s default and the host
    /// wrote the fallback `6` onto that line.
    const RUN2820_WRITTEN_BACK: [Option<&str>; 4] =
        [Some("99999999999"), Some("11"), Some("40;7"), None];

    /// F04's forms on the oracle host (§87): ours' loader, on run2820's own
    /// lines, gives the four the original's console held, and its lexing
    /// gives each string the host wrote back.
    #[test]
    fn the_forms_run2817_left_load_as_the_original_s_console_held() {
        let text = format!("[RISE OF NATIONS]\r\nStartReveal=1\r\n{RUN2820_LINES}");
        let ours = ClickDrag::from_prefs(&text);
        assert_eq!(
            [ours.timing, ours.low, ours.high, ours.right],
            RUN2820_HELD,
            "{RUN2820_LINES:?}"
        );
        let lexed = ClickDrag::KEYS.map(|k| profile_string(&text, ClickDrag::SECTION, k));
        assert_eq!(lexed, RUN2820_WRITTEN_BACK);
    }

    /// **D12, run** (item 5430, §87.3): `click_drag.py --both` on run1164's
    /// packet, the move slice with `dragging` 3, `select_x` (500, 500) and
    /// the move along x, per profile of `BOTH_PROFILES` and elapsed tick of
    /// `BOTH_ELAPSED`, over `BOTH_DISTANCES`; `clicking` after the slice,
    /// four rows a hex digit, the first the digit's bit 3.
    const ORIGINAL_BOTH_DOWN: &str = "f800003e00000ffff803fffe00e000003800000";
    const BOTH_PROFILES: [ClickDrag; 3] = [
        ClickDrag::FALLBACKS,
        ClickDrag {
            timing: 5,
            low: 10,
            high: 30,
            right: 40,
        },
        ClickDrag {
            timing: 5,
            low: 100,
            high: 200,
            right: 2,
        },
    ];
    const BOTH_ELAPSED: [i64; 2] = [0, 100];
    const BOTH_DISTANCES: [i32; 26] = [
        0, 1, 2, 3, 6, 7, 10, 11, 15, 16, 20, 21, 30, 31, 35, 36, 40, 41, 64, 65, 100, 101, 200,
        201, 300, 301,
    ];

    /// Under both buttons the original's `clicking` is the right
    /// threshold's from the right press, whatever the elapsed tick and the
    /// left thresholds: ours' left stroke under a held right drag answers
    /// every row of the run.
    #[test]
    fn a_left_stroke_under_a_held_right_drag_crosses_as_the_original_s() {
        let want: Vec<bool> = ORIGINAL_BOTH_DOWN
            .chars()
            .flat_map(|c| {
                let n = c.to_digit(16).unwrap();
                (0..4).rev().map(move |b| n >> b & 1 == 1)
            })
            .collect();
        let mut got = Vec::new();
        for p in BOTH_PROFILES {
            for elapsed in BOTH_ELAPSED {
                for d in BOTH_DISTANCES {
                    let right = Stroke::under((500, 500), 1000, p);
                    // The left press at a pixel of its own, which the
                    // original does not measure from.
                    let mut left = Stroke::left_press((520, 480), 1000, p, Some(&right));
                    left.move_left((500 + d, 500), 1000 + elapsed);
                    got.push(!left.dragged);
                }
            }
        }
        assert_eq!(got.len(), 156);
        let parted: Vec<usize> = (0..156).filter(|&i| got[i] != want[i]).collect();
        assert!(
            parted.is_empty(),
            "{} of 156 rows part: {parted:?}",
            parted.len()
        );
    }

    /// The window's slop (§34.1): `vector_dist` of the screen legs past 6.
    #[test]
    fn a_right_press_drags_past_the_slop() {
        assert!(!right_dragged((10, 10), (10, 10)));
        assert!(!right_dragged((10, 10), (16, 10)));
        assert!(right_dragged((10, 10), (17, 10)));
        assert!(!right_dragged((10, 10), (14, 14)));
        assert!(right_dragged((10, 10), (15, 15)));
    }

    /// **The box's rule without a walk** (`docs/CLIENT_INPUT.md` §7.1): the
    /// list sorted by `TypeIndex` and in object order within one type, the
    /// default profile's civilian rule both ways, another slot's units left
    /// out, and the formation read off the members. Seen red: the type
    /// sort dropped gave `[2, 5, 7]` for `[5, 7, 2]`.
    #[test]
    fn minted_a_box_lists_filters_and_forms_as_the_original() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = |units| Scene {
            units,
            ..Scene::default()
        };
        let take = |s: &Scene| {
            let v = view(&c, s, &terrain);
            let px: Vec<_> = s
                .units
                .iter()
                .map(|u| v.pixel(u.pos.x, u.pos.y, 0))
                .collect();
            let (l, r) = (
                px.iter().map(|p| p.0).min().unwrap(),
                px.iter().map(|p| p.0).max().unwrap(),
            );
            let (t, b) = (
                px.iter().map(|p| p.1).min().unwrap(),
                px.iter().map(|p| p.1).max().unwrap(),
            );
            let ids: Vec<i16> = v
                .boxed_seen(0, true, (l, t), (r, b), no_volumes())
                .iter()
                .map(|id| id.o)
                .collect();
            ids
        };
        // A Scholar (52) first in object order, then two Citizens (50), of
        // slot 0, and slot 1's Citizen among them: workers only, by type.
        let workers = scene(vec![
            unit(0, 7, 50, 3000, 9, -1),
            unit(0, 2, 52, 3100, 9, -1),
            unit(1, 3, 50, 3150, 9, -1),
            unit(0, 5, 50, 3200, 9, -1),
        ]);
        assert_eq!(take(&workers), vec![5, 7, 2], "by type, then by object");
        // A Merchant (61) with the workers: the workers stay.
        let merchant = scene(vec![
            unit(0, 2, 50, 3000, 9, -1),
            unit(0, 4, 61, 3100, 0, -1),
        ]);
        assert_eq!(take(&merchant), vec![2], "the Merchant goes");
        // A Scout (69) with the workers: the civilians go.
        let scout = scene(vec![
            unit(0, 2, 50, 3000, 9, -1),
            unit(0, 0, 69, 3100, 0, 50),
        ]);
        assert_eq!(take(&scout), vec![0], "the Citizen goes");
        // Merchants alone: no worker, so nothing is filtered.
        let merchants = scene(vec![
            unit(0, 4, 61, 3000, 0, -1),
            unit(0, 6, 61, 3100, 0, -1),
        ]);
        assert_eq!(take(&merchants), vec![4, 6], "no worker, no filter");

        let v = view(&c, &workers, &terrain);
        let id = |o| ObjId { who: 0, o };
        assert_eq!(
            v.formation(&[id(2), id(5), id(7)]),
            (9, 50),
            "shared, no width"
        );
        let mixed = scene(vec![
            unit(0, 2, 50, 0, 9, 40),
            unit(0, 3, 69, 0, 0, -1),
            unit(0, 4, 69, 0, 0, 61),
        ]);
        let v = view(&c, &mixed, &terrain);
        assert_eq!(
            v.formation(&[id(2), id(3), id(4)]),
            (0, 50),
            "differing: 0; the mean of 40 and 61"
        );
        let soldiers = scene(vec![unit(0, 3, 69, 0, -1, -1), unit(0, 4, 69, 0, -1, -1)]);
        let v = view(&c, &soldiers, &terrain);
        assert_eq!(v.formation(&[id(3), id(4)]), (0, 50), "−1 clamped to 0");
    }

    /// **The keymap's arm** (item 4868, [`KEYMAP_DEFAULTS`]) on a unit
    /// selection, no scene needed: Delete disbands and shift T cycles the
    /// stance; T unshifted, ctrl or alt, and a selection of none of the
    /// slot's own give none; the buildings' Q and the city's four do not
    /// reach units. Made to fail: the table's stance row unshifted would
    /// give `t` the stance.
    #[test]
    fn the_keymap_s_defaults_on_units() {
        let scene = Scene::default();
        let mut i = Input::new(0);
        i.selection = vec![ObjId { who: 0, o: 7 }];
        let got = |i: &Input, k| i.keymapped(k, &scene);
        assert_eq!(got(&i, DELETE), Some(Event::Disband));
        assert_eq!(got(&i, 't'), None, "T unshifted");
        for k in ['q', 'f', 'w', 'm', 'a'] {
            assert_eq!(got(&i, k), None, "{k:?} is the buildings'");
        }
        i.mods.shift = true;
        assert_eq!(got(&i, 'T'), Some(Event::Stance));
        assert_eq!(got(&i, DELETE), None, "shift Delete is no entry");
        i.mods = Mods {
            ctrl: true,
            ..Mods::default()
        };
        assert_eq!(got(&i, DELETE), None, "ctrl Delete is disband-all, unbound");
        i.mods = Mods::default();
        i.selection = vec![ObjId { who: 1, o: 7 }];
        assert_eq!(got(&i, DELETE), None, "not the slot's own");
        i.building = true;
        i.selection = vec![ObjId { who: 0, o: 9 }];
        assert_eq!(got(&i, DELETE), Some(Event::Disband), "any selection");
        assert_eq!(got(&i, 'q'), Some(Event::Infinite), "buildings, no Library");
        assert_eq!(got(&i, 'f'), None, "no city in the scene");
        i.mods.shift = false;
        assert_eq!(got(&i, 'Q'), None, "upper case is shift Q, no entry");
        i.mods.shift = true;
        assert_eq!(got(&i, 'T'), None, "the stance is the units'");
    }

    /// At the closer camera a pixel is finer than the integer grid: a
    /// neighbour of a target's pixel with no integer point of its own still
    /// names the ground, one unit or less from the target.
    #[test]
    fn minted_a_fine_pixel_still_names_the_ground() {
        let scene = Scene::default();
        let terrain = TerrainScene::default();
        let (x, y) = TARGETS[0].1;
        let c = camera(Some((Pos { x, y }, 0)));
        let v = view(&c, &scene, &terrain);
        let (px, py) = v.pixel(x, y, 0);
        let mut empty = 0;
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1)] {
            let at = ground_at(&v, px + dx, py + dy).unwrap();
            assert!((at.x - x).abs() <= 1 && (at.y - y).abs() <= 1, "{at:?}");
            empty += usize::from(v.pixel(at.x, at.y, 0) != (px + dx, py + dy));
        }
        assert!(
            empty > 0,
            "every neighbour held a point: the arm is untested"
        );
    }

    /// The layer's arms without a walk: a press on nothing clears, a right
    /// press with nothing selected or a building selected mints nothing,
    /// a key with nothing selected mints nothing.
    #[test]
    fn minted_nothing_without_a_selection() {
        let scene = Scene::default();
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let v = view(&c, &scene, &terrain);
        let mut input = Input::new(0);
        assert_eq!(
            input.event(1, Event::RightPress { x: 900, y: 500 }, &v),
            None
        );
        assert_eq!(input.event(1, Event::Key('c'), &v), None);
        assert_eq!(input.event(1, Event::Press { x: 900, y: 500 }, &v), None);
        assert!(input.selection.is_empty());
        input.selection = vec![ObjId { who: 0, o: 2000 }];
        input.building = true;
        assert_eq!(
            input.event(1, Event::RightPress { x: 900, y: 500 }, &v),
            None
        );
        assert_eq!(input.event(1, Event::Key('x'), &v), None);
        // A train key on a building the scene does not hold is no city's.
        assert_eq!(input.event(1, Event::Key('v'), &v), None);
    }

    /// **The original's train keys, typed** (item 5307,
    /// `docs/CLIENT_INPUT.md` §41): V trains a Citizen at a city, W
    /// researches The Art of War at a Library, G trains the Slingers at a
    /// Barracks; each on its own type alone (`KeyMap::lookup@007d4780`'s
    /// typed arm), and C, A and S, ours until now, train nothing. W on a
    /// city is the city's gather (entry 278), A its gather-all (280).
    #[test]
    fn the_original_s_train_keys_are_typed() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let id = ObjId { who: 0, o: 2000 };
        let city = city_building(0, 2000);
        let of = |ty: i32| sim::observe::BuildingScene {
            village: false,
            city: false,
            trains: false,
            ty: Some((ty - rondata::load::BASE_BUILDTYPES) as usize),
            ..city
        };
        let key = |b: sim::observe::BuildingScene, k: char| {
            let scene = Scene {
                buildings: vec![b],
                ..Scene::default()
            };
            let v = view(&c, &scene, &terrain);
            let mut input = Input::new(0);
            input.selection = vec![id];
            input.building = true;
            input.event(6718, Event::Key(k), &v).map(|o| o.2[1].clone())
        };
        let q = |unit| Some(Command::QueueUp { unit, num: 1 });
        let (library, barracks) = (of(0x1b3), of(0x1ab));
        assert_eq!(key(city, 'v'), q(50));
        assert_eq!(key(library, 'w'), q(572));
        assert_eq!(key(barracks, 'g'), q(82));
        for (b, k) in [
            (library, 'v'),
            (barracks, 'v'),
            (city, 'g'),
            (library, 'g'),
            (barracks, 'w'),
        ] {
            assert_eq!(key(b, k), None, "{k} on a building not its type");
        }
        assert!(matches!(key(city, 'w'), Some(Command::CityGather { .. })));
        assert!(matches!(key(city, 'a'), Some(Command::CityGather { .. })));
        for b in [city, library, barracks] {
            for k in ['c', 's'] {
                assert_eq!(key(b, k), None, "{k} is the original's cycle, no train");
            }
        }
        assert_eq!(key(library, 'a'), None, "A at a Library is no entry");
        // The rest of the original's train keys (item 5341, §58), each at
        // its building and nowhere else; with no sim the param itself.
        for (k, ty, unit) in TYPED_TRAINS {
            assert_eq!(key(of(ty), k), q(unit), "{k} at {ty}");
            // The Library's own keys: W trains, and Q, E, R and T research
            // (item 5347, §61).
            assert_eq!(
                key(library, k).filter(|_| !"wqert".contains(k)),
                None,
                "{k} at a Library"
            );
        }
        // A key two buildings bind: the selection's type picks the entry.
        assert_eq!(key(barracks, 'h'), q(132));
        assert_eq!(key(of(428), 'h'), q(227));
        assert_eq!(key(of(0x1a4), 'v'), q(52), "V at a University");
        assert_eq!(key(city, 'v'), q(50), "V at a city");
    }

    /// **The original's research keys, typed** (item 5347,
    /// `docs/CLIENT_INPUT.md` §61): Q at a Library is
    /// `KEYMAP_OPTION_LIBRARY_AGE` (183), option 48 on the Classical age.
    #[test]
    fn the_original_s_research_keys_are_typed() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let base = city_building(0, 2000);
        let of = |ty: i32| sim::observe::BuildingScene {
            village: false,
            city: false,
            trains: false,
            ty: Some((ty - rondata::load::BASE_BUILDTYPES) as usize),
            ..base
        };
        // A press on a selection of buildings, each its own object, with
        // ctrl or not.
        let press = |bs: &[i32], k: char, ctrl: bool| {
            let buildings: Vec<_> = bs
                .iter()
                .enumerate()
                .map(|(i, &ty)| sim::observe::BuildingScene {
                    id: ObjId {
                        who: 0,
                        o: 2000 + i as i16,
                    },
                    ..of(ty)
                })
                .collect();
            let selection = buildings.iter().map(|b| b.id).collect();
            let scene = Scene {
                buildings,
                ..Scene::default()
            };
            let v = view(&c, &scene, &terrain);
            let mut input = Input::new(0);
            input.selection = selection;
            input.building = true;
            input.mods.ctrl = ctrl;
            input.event(6718, Event::Key(k), &v).map(|o| o.2[1].clone())
        };
        let q = |unit| Some(Command::QueueUp { unit, num: 1 });
        assert_eq!(press(&[435], 'q', false), q(544));
        // Each technology row at its building queues its param with no
        // sim; a unit row is resolved through the panel, whose static
        // roster offers no research: nothing.
        for (k, ctrl, ty, param) in TYPED_RESEARCHES {
            let want = if (0x220..=0x274).contains(&param) {
                q(param)
            } else {
                None
            };
            assert_eq!(press(&[ty], k, ctrl), want, "{k} ctrl {ctrl} at {ty}");
        }
        // The whole key: ctrl G at a Barracks is the upgrade's entry (284),
        // never the Slingers' (283), and plain Q at a Granary nothing.
        assert_eq!(press(&[427], 'g', false), q(82));
        assert_eq!(press(&[427], 'g', true), None);
        assert_eq!(press(&[435], 'q', true), None);
        assert!(
            matches!(press(&[423], 'q', false), Some(Command::Buildmask { .. })),
            "Q at a Granary is entry 193's infinite"
        );
        // Enum order across the tables: at a University and a Barracks, A
        // is the University's research (281) before the Barracks' train
        // (287); at a Granary and a Barracks, the train (287) before the
        // Granary's research (335).
        assert_eq!(press(&[420, 427], 'a', false), q(615));
        assert_eq!(press(&[427, 420], 'a', false), q(615));
        assert_eq!(press(&[423, 427], 'a', false), q(170));
    }

    /// **The build page's keys arm the placement** (item 5351,
    /// `docs/CLIENT_INPUT.md` §63), with no sim: on a unit selection with
    /// a page open (`BUILD_OPTIONS`, mode 1), each [`PAGE_KEYS`] building
    /// row arms its param; B turns the page forward and shift B back. With
    /// the page shut, Y and shift B open the military page and W and ctrl
    /// B the wonders'; F and B stay ours ([`BUILD_KEYS`]).
    #[test]
    fn the_original_s_build_keys_arm_the_page_s_placement() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        // A press on one of slot 0's units, with the panel on `page`;
        // what it arms and the page it leaves.
        let press = |page: Option<i32>, k: char, shift: bool, ctrl: bool| {
            let mut input = Input::new(0);
            input.selection = vec![ObjId { who: 0, o: 7 }];
            input.page = page;
            input.mods.shift = shift;
            input.mods.ctrl = ctrl;
            let k = if shift { k.to_ascii_uppercase() } else { k };
            assert_eq!(input.event(6718, Event::Key(k), &v), None, "{k} mints");
            (input.placing, input.page)
        };
        // Red first: Z on the economic page is the Oil Well's entry (202).
        assert_eq!(
            press(Some(0), 'z', false, false),
            (Some(421), Some(0)),
            "Z, the Oil Well"
        );
        for (k, shift, option, param) in PAGE_KEYS {
            if option == OPTION_NEXT || option == OPTION_BACK {
                continue;
            }
            for page in 0..3 {
                assert_eq!(
                    press(Some(page), k, shift, false),
                    (Some(param), Some(page)),
                    "{k} on page {page}"
                );
            }
        }
        // The page's own two: forward and back, with the wrap.
        assert_eq!(
            press(Some(0), 'b', false, false),
            (None, Some(1)),
            "B, _NEXT"
        );
        assert_eq!(
            press(Some(2), 'b', false, false),
            (None, Some(0)),
            "B wraps"
        );
        assert_eq!(
            press(Some(0), 'b', true, false),
            (None, Some(2)),
            "shift B, _BACK"
        );
        // Mode 0: the openers; B and F ours.
        assert_eq!(
            press(None, 'y', false, false),
            (None, Some(1)),
            "Y, military"
        );
        assert_eq!(
            press(None, 'b', true, false),
            (None, Some(1)),
            "shift B, military"
        );
        assert_eq!(
            press(None, 'w', false, false),
            (None, Some(2)),
            "W, wonders"
        );
        assert_eq!(
            press(None, 'b', false, true),
            (None, Some(2)),
            "ctrl B, wonders"
        );
        assert_eq!(
            press(None, 'b', false, false),
            (Some(427), None),
            "B is ours"
        );
        // F with the page shut is `OPTION_FORWARD` (156, item 5411): no
        // placement, no page.
        assert_eq!(
            press(None, 'f', false, false),
            (None, None),
            "F is the original's step"
        );
        // A page key with the page shut is mode 0's: K is no Barracks.
        assert_eq!(press(None, 'k', false, false), (None, None), "K shut");
        // Ctrl or alt reach no page key: the whole key is matched.
        assert_eq!(press(Some(0), 'k', false, true), (None, Some(0)), "ctrl K");
    }

    /// **The stance keys set the stance** (item 5354,
    /// `docs/CLIENT_INPUT.md` §65), with no sim: on a selection of slot
    /// 0's units, each [`STANCE_KEYS`] row on shift mints the selection's
    /// `group` and `stance(option)`, the page open or shut (no mode-1 entry
    /// is on the key). A building selection, ctrl, alt or the key without
    /// shift mints nothing.
    #[test]
    fn the_original_s_stance_keys_set_the_stance() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let press = |building: bool, page: Option<i32>, k: char, mods: Mods| {
            let mut input = Input::new(0);
            input.selection = vec![ObjId { who: 0, o: 7 }];
            input.building = building;
            input.page = page;
            input.mods = mods;
            input
                .event(6718, Event::Key(k), &v)
                .map(|(_, _, cmds)| cmds.last().cloned())
        };
        let shift = Mods {
            shift: true,
            ..Mods::default()
        };
        let stance = |s: i32| Some(Some(Command::Stance { stance: s }));
        // Red first: shift A on a unit, the aggressive stance.
        assert_eq!(
            press(false, None, 'A', shift),
            stance(0),
            "shift A, aggressive"
        );
        for (k, option) in STANCE_KEYS {
            let up = k.to_ascii_uppercase();
            assert_eq!(press(false, None, up, shift), stance(option), "{up}");
            assert_eq!(
                press(false, None, up, Mods::default()),
                stance(option),
                "{up} typed as a capital"
            );
            assert_eq!(
                press(false, Some(1), up, shift),
                stance(option),
                "{up}, the page open"
            );
            assert_eq!(press(true, None, up, shift), None, "{up} on a building");
            for m in [
                Mods {
                    ctrl: true,
                    ..shift
                },
                Mods { alt: true, ..shift },
            ] {
                assert_ne!(press(false, None, up, m), stance(option), "{up} with {m:?}");
            }
        }
        // Without shift the letter is another entry's, never a stance.
        assert_ne!(press(false, None, 'r', Mods::default()), stance(3));
    }

    /// **The form keys set the formation** (item 5354,
    /// `docs/CLIENT_INPUT.md` §65), with no sim: on a selection of slot
    /// 0's units, each [`FORM_KEYS`] row on alt mints the selection's
    /// `group` and `form(form, 0, queue)`, the queue `do_formation`'s off
    /// the keys held: alt alone `QUEUE_FIRST`, with shift `QUEUE_LAST`. A
    /// building selection, ctrl, or the key without alt mints no form.
    #[test]
    fn the_original_s_form_keys_set_the_formation() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let press = |building: bool, k: char, mods: Mods| {
            let mut input = Input::new(0);
            input.selection = vec![ObjId { who: 0, o: 7 }];
            input.building = building;
            input.mods = mods;
            input
                .event(6718, Event::Key(k), &v)
                .map(|(_, _, cmds)| cmds.last().cloned())
        };
        let form = |form: i32, queued: i32| {
            Some(Some(Command::Form {
                form,
                rotate: 0,
                queued,
            }))
        };
        let alt = Mods {
            alt: true,
            ..Mods::default()
        };
        // Alt F, the formation's cycle, first on its key.
        assert_eq!(press(false, 'f', alt), form(-1, QUEUE_FIRST), "alt F");
        for (k, shift, f) in FORM_KEYS {
            let mods = Mods { shift, ..alt };
            let queued = if shift { QUEUE_LAST } else { QUEUE_FIRST };
            assert_eq!(press(false, k, mods), form(f, queued), "alt {k} {shift}");
            assert_eq!(press(true, k, mods), None, "{k} on a building");
            let forms = |m: Mods| matches!(press(false, k, m), Some(Some(Command::Form { .. })));
            assert!(!forms(Mods { ctrl: true, ..mods }), "ctrl {k}");
            assert!(!forms(Mods { alt: false, ..mods }), "{k} without alt");
            assert!(
                !forms(Mods {
                    shift: !shift,
                    ..mods
                }),
                "{k} with shift {}",
                !shift
            );
        }
        // A selection holding the Aircraft Carrier: alt F is entry 164's
        // (option 42, not built), and answers nothing; alt N still forms.
        let fleet = Scene {
            units: vec![unit(0, 7, CARRIER, 0, 0, 0)],
            ..Scene::default()
        };
        let v = view(&c, &fleet, &terrain);
        let mut input = Input::new(0);
        input.selection = vec![ObjId { who: 0, o: 7 }];
        input.mods = alt;
        assert_eq!(
            input.event(6718, Event::Key('f'), &v),
            None,
            "alt F, a carrier"
        );
        assert_eq!(
            input
                .event(6718, Event::Key('n'), &v)
                .map(|(_, _, cmds)| cmds.last().cloned()),
            form(0, QUEUE_FIRST),
            "alt N, a carrier"
        );
    }

    /// **A stance key asks `do_stance`'s combat test** (item 5354,
    /// `docs/CLIENT_INPUT.md` §65), on the script's lobby with the game's
    /// sim: `Options::do_stance@00721480` issues a non-negative option only
    /// where `GroupData::get_stance_type@0070d370` answers
    /// `STANCE_COMBAT`. Slot 0's soldier takes shift R; its citizen, a
    /// worker, takes nothing; the stance button's cycle (−1) passes both.
    #[test]
    fn a_stance_key_asks_do_stance_s_combat_test() {
        let Ok(mut runner) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let of_type = |sim: &sim::Sim, ty: sim::groups::group::StanceType| {
            let u = (0..sim.units.len()).find(|&u| {
                let mut g = sim::groups::group::Group::stack(0);
                g.list = vec![u];
                sim.units[u].alive() && sim.units[u].owner == 0 && sim.group_stance_type(&g) == ty
            })?;
            Some(ObjId {
                who: 0,
                o: sim.units[u].index,
            })
        };
        let press = |sim: &sim::Sim, sel: ObjId, ev: Event| {
            let mut v = view(&c, &scene, &terrain);
            v.sim = Some(sim);
            let mut input = Input::new(0);
            input.selection = vec![sel];
            input.mods.shift = matches!(ev, Event::Key(_));
            input
                .event(6718, ev, &v)
                .map(|(_, _, cmds)| cmds.last().cloned())
        };
        use sim::groups::group::StanceType;
        let sim = runner.sim();
        let citizen = of_type(sim, StanceType::Worker).expect("slot 0 has a citizen");
        let soldier = of_type(sim, StanceType::Combat);
        let soldier = match soldier {
            Some(s) => s,
            None => {
                // The lobby starts with no soldier: make the citizen's
                // neighbour one, a type whose stance is the combat one.
                let sim = runner.sim_mut_for_a_test();
                let ty = (0..sim.tables.unit_types.len())
                    .find(|&t| {
                        sim.tables.unit_types[t]
                            .cols
                            .is(sim::ai::ai_load::role::ROLE_MILITARY)
                            && !sim.tables.unit_types[t].combat.packs
                    })
                    .expect("a military type");
                let u = sim
                    .units
                    .iter()
                    .position(|u| u.alive() && u.owner == 0 && u.index != citizen.o)
                    .expect("slot 0 has a second unit");
                sim.units[u].ty = Some(ty);
                ObjId {
                    who: 0,
                    o: sim.units[u].index,
                }
            }
        };
        let sim = runner.sim();
        assert_eq!(
            press(sim, soldier, Event::Key('R')),
            Some(Some(Command::Stance { stance: 3 })),
            "the soldier raids"
        );
        assert_eq!(press(sim, citizen, Event::Key('R')), None, "a worker");
        assert_eq!(
            press(sim, citizen, Event::Stance),
            Some(Some(Command::Stance {
                stance: STANCE_CYCLE
            })),
            "the cycle passes a worker"
        );
    }

    /// **A build key places `get_key_type`'s answer** (item 5351,
    /// `docs/CLIENT_INPUT.md` §63), on the script's lobby with the game's
    /// sim and the install's roster, through the window's key path: slot
    /// 0's citizen selected, the page open, each [`PAGE_KEYS`] building
    /// row arms `current_upgrade(param)` where the page offers it clear,
    /// and nothing where it does not; the openers need a citizen.
    #[test]
    fn a_build_key_places_get_key_type_s_answer() {
        let Ok(mut runner) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let Some(roster) = install_roster() else {
            println!("skipping: no roster");
            return;
        };
        let roster = std::sync::Arc::new(roster);
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let citizen = {
            let sim = runner.sim();
            let u = sim
                .units
                .iter()
                .find(|u| {
                    u.alive()
                        && u.owner == 0
                        && u.ty.is_some_and(|t| CITIZENS.contains(&(t as i32 + 50)))
                })
                .expect("slot 0 has a citizen");
            ObjId { who: 0, o: u.index }
        };
        let soldier = ObjId { who: 0, o: 0x7fff };
        let press = |sim: &sim::Sim, sel: ObjId, page: Option<i32>, k: char| {
            let mut v = view(&c, &scene, &terrain);
            v.sim = Some(sim);
            let mut input = Input::new(0);
            input.roster = roster.clone();
            input.selection = vec![sel];
            input.page = page;
            assert_eq!(input.event(6718, Event::Key(k), &v), None);
            (input.placing, input.page)
        };
        let builds: Vec<(char, i32)> = PAGE_KEYS
            .iter()
            .filter(|r| r.3 >= 0)
            .map(|r| (r.0, r.3))
            .collect();
        let arms = |sim: &sim::Sim| -> Vec<(char, i32, Option<i32>)> {
            builds
                .iter()
                .map(|&(k, p)| (k, p, press(sim, citizen, Some(0), k).0))
                .collect()
        };
        let sim = runner.sim();
        // At the start: the five the page offers clear arm their param;
        // the rest, greyed or not offered, arm nothing.
        let clear = [521, 417, 418, 436, 435];
        let want: Vec<_> = builds
            .iter()
            .map(|&(k, p)| (k, p, clear.contains(&p).then_some(p)))
            .collect();
        assert_eq!(arms(sim), want, "the start");
        // The openers: a citizen's selection opens, another's does not.
        assert_eq!(press(sim, citizen, None, 'y'), (None, Some(1)));
        assert_eq!(press(sim, soldier, None, 'y'), (None, None));
        assert_eq!(press(sim, citizen, Some(1), 'b'), (None, Some(2)));
        // Every technology had, in the last age: each line at its newest
        // (`current_upgrade`), the City greyed by the city limit.
        let sim = runner.sim_mut_for_a_test();
        sim.tech[0].ages = 9;
        for t in 0..sim.tech[0].tech.len() {
            sim.tech[0].tech[t] = true;
        }
        let newest = [
            (521, 525),
            (428, 429),
            (430, 431),
            (443, 446),
            (439, 442),
            (432, 434),
        ];
        let want: Vec<_> = builds
            .iter()
            .map(|&(k, p)| {
                let up = newest.iter().find(|n| n.0 == p).map_or(p, |n| n.1);
                (k, p, (p != 414).then_some(up))
            })
            .collect();
        assert!(sim.at_city_limit(0), "the limit greys the City");
        assert_eq!(arms(sim), want, "every technology");
    }

    /// **A research key queues `get_key_type`'s answer** (item 5347,
    /// `docs/CLIENT_INPUT.md` §61), on the script's lobby with the game's
    /// sim, through the window's key path: the age arm, the epoch arm, the
    /// plain walk, the government arm, and a ctrl `_UPGRADE` through the
    /// panel.
    #[test]
    fn a_research_key_queues_get_key_type_s_answer() {
        let Ok(mut runner) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let Some(roster) = install_roster() else {
            println!("skipping: no roster");
            return;
        };
        let roster = std::sync::Arc::new(roster);
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let key = |sim: &sim::Sim, ty: i32, k: char, ctrl: bool| {
            let b = sim::observe::BuildingScene {
                village: false,
                city: false,
                trains: false,
                active: true,
                ty: Some((ty - rondata::load::BASE_BUILDTYPES) as usize),
                ..city_building(0, 2000)
            };
            let scene = Scene {
                buildings: vec![b],
                ..Scene::default()
            };
            let mut v = view(&c, &scene, &terrain);
            v.sim = Some(sim);
            let mut input = Input::new(0);
            input.roster = roster.clone();
            input.selection = vec![b.id];
            input.building = true;
            input.mods.ctrl = ctrl;
            match input.event(6718, Event::Key(k), &v).map(|o| o.2[1].clone()) {
                Some(Command::QueueUp { unit, num: 1 }) => Some(unit),
                None => None,
                other => panic!("{k} at {ty}: {other:?}"),
            }
        };
        let (library, granary, senate, barracks) = (435, 423, 438, 427);
        let id = |sim: &sim::Sim, ti: i32| {
            let tree = &sim.tables.tech_tree;
            let first = (0..tree.types.len()).find(|&t| tree.kind(t).is_tech());
            first.map(|f| f + (ti - 0x220) as usize).unwrap()
        };
        // At the start: the next age, each line's level 0, the walk's own
        // param, and each line's greyed next on the Barracks' panel.
        let sim = runner.sim();
        assert_eq!((sim.tech[0].ages, sim.tech[0].epoch), (0, [0; 4]));
        assert_eq!(key(sim, library, 'q', false), Some(0x220), "Classical");
        assert_eq!(key(sim, library, 'e', false), Some(0x235), "City-State");
        assert_eq!(key(sim, library, 't', false), Some(0x227), "Written Word");
        assert_eq!(key(sim, granary, 'a', false), Some(612), "Agriculture");
        assert_eq!(
            key(sim, barracks, 'g', true),
            Some(83),
            "the Slingers' next"
        );
        assert_eq!(
            key(sim, barracks, 'h', true),
            Some(133),
            "the Hoplites' next"
        );
        // Nothing of the governments available: `t + 4`.
        assert_eq!(key(sim, senate, 'a', false), Some(627));
        assert_eq!(key(sim, senate, 'b', false), Some(628));
        // The arms move with the leader.
        let sim = runner.sim_mut_for_a_test();
        sim.tech[0].ages = 3;
        sim.tech[0].epoch[1] = 2;
        let agriculture = id(sim, 612);
        sim.tech[0].tech[agriculture] = true;
        assert_eq!(key(sim, library, 'q', false), Some(0x223), "the fourth age");
        assert_eq!(key(sim, library, 'e', false), Some(0x237), "civic level 2");
        assert_eq!(
            key(sim, library, 't', false),
            Some(0x227),
            "science untouched"
        );
        // The walk: Agriculture had, its successor in the eight.
        assert_eq!(key(sim, granary, 'a', false), Some(613), "Crop Rotation");
        sim.tech[0].ages = 9;
        sim.tech[0].epoch[1] = 7;
        assert_eq!(
            key(sim, library, 'q', false),
            Some(0x226),
            "at most Information"
        );
        assert_eq!(key(sim, library, 'e', false), Some(0x244), "civic's final");
        // Every technology but the governments had: the first column's
        // tier 1 is available.
        for x in 0x220..0x26f {
            let t = id(sim, x);
            sim.tech[0].tech[t] = true;
        }
        assert_eq!(key(sim, senate, 'a', false), Some(623), "Empire");
        assert_eq!(key(sim, senate, 'b', false), Some(624), "Republic");
        // The walk with all eight had: the param.
        assert_eq!(key(sim, granary, 'a', false), Some(612));
        // Empire had: A is tier 2's (`t + 2`); Republic is no longer
        // available beside it, so B is tier 2's too.
        let empire = id(sim, 623);
        sim.tech[0].tech[empire] = true;
        assert_eq!(key(sim, senate, 'a', false), Some(625), "Monarchy");
        assert_eq!(key(sim, senate, 'b', false), Some(626), "Democracy");
    }

    /// **Every train key queues the nation's unit at its newest** (item
    /// 5341, `docs/CLIENT_INPUT.md` §58): on the script's lobby, through
    /// the window's key path with the game's sim, a key at a building of its
    /// type queues `get_key_type`'s answer. Slot 0's Stable A is its
    /// nation's variant of the param (187 → 191), slot 1's Airbase B its own
    /// (304 → 307), slot 0's Barracks G the param (82) until the line's next
    /// is owned, and that one after.
    #[test]
    fn a_train_key_queues_the_nation_s_unit_at_its_newest() {
        let Ok(mut runner) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let key = |sim: &sim::Sim, who: u8, ty: i32, k: char| {
            let id = ObjId { who, o: 2000 };
            let b = sim::observe::BuildingScene {
                village: false,
                city: false,
                trains: false,
                ty: Some((ty - rondata::load::BASE_BUILDTYPES) as usize),
                ..city_building(who, 2000)
            };
            let scene = Scene {
                buildings: vec![b],
                ..Scene::default()
            };
            let mut v = view(&c, &scene, &terrain);
            v.sim = Some(sim);
            let mut input = Input::new(who);
            input.selection = vec![id];
            input.building = true;
            match input.event(6718, Event::Key(k), &v).map(|o| o.2[1].clone()) {
                Some(Command::QueueUp { unit, num: 1 }) => Some(unit),
                other => panic!("{k} at {ty}: {other:?}"),
            }
        };
        let (stable, airbase, barracks) = (428, 447, 427);
        assert_eq!(
            key(runner.sim(), 0, stable, 'a'),
            Some(191),
            "the nation's variant"
        );
        assert_eq!(
            key(runner.sim(), 1, airbase, 'b'),
            Some(307),
            "the nation's variant"
        );
        assert_eq!(key(runner.sim(), 0, barracks, 'g'), Some(82));
        // Every type owned: the key queues a later one of 82's line, as
        // the tree's own `JUMP` and `upgrade` links walk it, each the
        // nation's own.
        let sim = runner.sim_mut_for_a_test();
        sim.tech[0].tech.iter_mut().for_each(|t| *t = true);
        let ti_of = |sim: &sim::Sim, x| {
            sim.tables
                .unit_types
                .iter()
                .position(|u| u.tree == Some(x))
                .map(|i| i as i32 + 50)
        };
        let tree = &sim.tables.tech_tree;
        let mut line: Vec<usize> = sim.tables.unit_types[82 - 50].tree.into_iter().collect();
        let mut k = 0;
        while let Some(&x) = line.get(k) {
            for y in [tree.types[x].jump, tree.types[x].upgrade]
                .into_iter()
                .flatten()
            {
                if !line.contains(&y) {
                    line.push(y);
                }
            }
            k += 1;
        }
        // Each a member of this nation's line: its variant of the type.
        let (setup, p) = (&sim.tables.setup, &sim.tech[0]);
        let line: Vec<i32> = line
            .iter()
            .filter_map(|&x| ti_of(sim, tree.get_graft(setup, p, Some(x))?))
            .collect();
        let newest = key(runner.sim(), 0, barracks, 'g').expect("G queues");
        println!("82's line {line:?}, G queues {newest}");
        assert!(
            line.len() > 1 && line[1..].contains(&newest),
            "the newest: {newest} of {line:?}"
        );
    }

    /// **The rename's button** (item 4268, `docs/CLIENT_INPUT.md` §21):
    /// stage 0's pixel, the centre of [`crate::hud::rename_button`] under
    /// [`HUD_SIZE`] with the capital selected.
    const RENAME_AT: (i32, i32) = (1822, 966);

    /// The unqueued events and the rename's: the capital is still selected
    /// from the gather, so a press on its RENAME button, the name typed,
    /// and Return, all on [`script::RENAME_FRAME`].
    fn rename_events() -> Vec<Scripted> {
        let mut e = unqueue_events();
        let (x, y) = RENAME_AT;
        let f = script::RENAME_FRAME;
        e.push((f, None, Event::Press { x, y }));
        e.extend(
            script::RENAME_NAME
                .chars()
                .map(|k| (f, None, Event::Key(k))),
        );
        e.push((f, None, Event::Enter));
        e
    }

    /// **`INPUT_RENAMED`** (item 4268, `docs/CLIENT_INPUT.md` §21): the
    /// unqueued events and the rename's, through the HUD and the layer
    /// under the opening camera, mint [`script::renamed`] field for field,
    /// of 23.
    const INPUT_RENAMED: usize = 23;

    /// **The renamed count**: stage 0 on the rename's frame — the capital
    /// is slot 0's, finished and in a city, and its RENAME button stands
    /// where the event presses it; then the events mint the renamed
    /// script, and the file written from them is the renamed file.
    #[test]
    fn minted_renamed_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let unqueued = script::unqueued();
        let mut next = 0;
        while r.frame() < i64::from(script::RENAME_FRAME) {
            let f = r.frame() as i32;
            while next < unqueued.len() && unqueued[next].0 == f {
                r.issue(&unqueued[next]);
                next += 1;
            }
            r.step();
        }
        {
            let scene = r.scene(Some(0));
            let id = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let b = scene.buildings.iter().find(|b| b.id == id).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![id];
            input.building = true;
            let at = crate::hud::rename_button(&input, &scene, HUD_SIZE).map(|r| r.centre());
            println!(
                "RENAME STAGE0 f{} active {} in_city {} button {at:?}",
                r.frame(),
                b.active,
                b.in_city
            );
            assert!(b.active && b.in_city);
            assert_eq!(at, Some(RENAME_AT));
        }
        drop(r);

        let Some((ours, r)) = mint_with(rename_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let renamed = script::renamed();
        let whole = ours.iter().zip(&renamed).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (renamed.len(), INPUT_RENAMED),
            "{ours:?}"
        );
        assert_eq!(ours, renamed);
        drop(r);

        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(repeated), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(REPEATED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(RENAMED_RCX)),
        ) else {
            println!("skipping the bytes: no {REPEATED_RCX} or {RENAMED_RCX}");
            return;
        };
        assert_eq!(file.len(), RENAMED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the renamed orders");
        assert!(written != repeated, "not the repeated file");
    }

    /// The renamed events and the hot key's: the capital is still selected
    /// from the gather, so ctrl and [`script::HOTKEY_KEY`] on
    /// [`script::HOTKEY_FRAME`] (item 4270).
    fn hotkey_events() -> Vec<Scripted> {
        let mut e = rename_events();
        e.push((
            script::HOTKEY_FRAME,
            None,
            Event::Hotkey(script::HOTKEY_KEY as u8),
        ));
        e
    }

    /// **`INPUT_HOTKEYED`** (item 4270, `docs/CLIENT_INPUT.md` §22): the
    /// renamed events and the hot key, through the HUD and the layer under
    /// the opening camera, mint [`script::hotkeyed`] field for field, of 24.
    const INPUT_HOTKEYED: usize = 24;

    /// **The hot-keyed count**: stage 0 on the key's frame — the capital,
    /// the selection the key copies, is slot 0's and standing; then the
    /// events mint the hot-keyed script, and the file written from them is
    /// the hot-keyed file.
    #[test]
    fn minted_hotkeyed_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let renamed = script::renamed();
        let mut next = 0;
        while r.frame() < i64::from(script::HOTKEY_FRAME) {
            let f = r.frame() as i32;
            while next < renamed.len() && renamed[next].0 == f {
                r.issue(&renamed[next]);
                next += 1;
            }
            r.step();
        }
        {
            let scene = r.scene(Some(0));
            let id = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let b = scene.buildings.iter().find(|b| b.id == id);
            println!(
                "HOTKEY STAGE0 f{} capital {:?}",
                r.frame(),
                b.map(|b| (b.active, b.uid))
            );
            assert!(b.is_some_and(|b| b.active));
        }
        drop(r);

        let Some((ours, r)) = mint_with(hotkey_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let hotkeyed = script::hotkeyed();
        let whole = ours.iter().zip(&hotkeyed).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (hotkeyed.len(), INPUT_HOTKEYED),
            "{ours:?}"
        );
        assert_eq!(ours, hotkeyed);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(renamed), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(RENAMED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(HOTKEYED_RCX)),
        ) else {
            println!("skipping the bytes: no {RENAMED_RCX} or {HOTKEYED_RCX}");
            return;
        };
        assert_eq!(file.len(), HOTKEYED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the hot-keyed orders");
        assert!(written != renamed, "not the renamed file");
    }

    /// The hot-keyed file (`docs/CLIENT_INPUT.md` §22), written by
    /// rondata's `the_hotkeyed_minted_packages_round_trip` under
    /// `RON_RCX_OUT`; the file run1610 takes open.
    const HOTKEYED_RCX: &str = "ron-golden/recordings/item4270-hotkeyed-greatlakes-24000.rcx";
    const HOTKEYED_RCX_BYTES: usize = 59_605;

    /// **`INPUT_HOTKEYS`** (item 4270): of the hot keys the recordings on
    /// disk carry, those the package's selection and ctrl with the key the
    /// group names (`group − who × 18`) mint field for field, the `group`
    /// before it included, of all of them. Seen red pinned (0, 0).
    const INPUT_HOTKEYS: (usize, usize) = (8, 8);

    /// **Stage 0 of the garrisoned script** (item 4273,
    /// `docs/CLIENT_INPUT.md` §23): on [`script::GARRISON_FRAME`] the
    /// Citizen [`script::GARRISON_CITIZEN`]'s anchor and the capital's, at
    /// the opening camera.
    const GARRISON_ANCHORS: [AttackAnchor; 2] = [
        (
            script::GARRISON_FRAME,
            (0, script::GARRISON_CITIZEN),
            (1369, 468),
        ),
        (script::GARRISON_FRAME, (0, script::CAPITAL), (1127, 521)),
    ];

    /// **The garrison button** (item 4273): the centre of
    /// [`crate::hud::garrison_button`] under [`HUD_SIZE`] with the Citizen
    /// selected.
    const GARRISON_AT: (i32, i32) = (1822, 1010);

    /// The hot-keyed events and the garrison's three, on
    /// [`script::GARRISON_FRAME`]: a press on the Citizen, a press on the
    /// garrison button, and the pick on the capital.
    fn garrison_events() -> Vec<Scripted> {
        let mut e = hotkey_events();
        let (f, _, (ux, uy)) = GARRISON_ANCHORS[0];
        let (_, _, (cx, cy)) = GARRISON_ANCHORS[1];
        let (gx, gy) = GARRISON_AT;
        e.extend([
            (f, None, Event::Press { x: ux, y: uy }),
            (f, None, Event::Press { x: gx, y: gy }),
            (f, None, Event::Press { x: cx, y: cy }),
        ]);
        e
    }

    /// **`INPUT_GARRISONED`** (item 4273, `docs/CLIENT_INPUT.md` §23): the
    /// hot-keyed events and the garrison's, through the HUD and the layer
    /// under the opening camera, mint [`script::garrisoned`] field for
    /// field, of 25.
    const INPUT_GARRISONED: usize = 25;

    /// **The garrisoned count**: stage 0 on the garrison's frame — the
    /// Citizen is slot 0's, on the map, and admitted into the capital,
    /// which is finished with room; both anchors and the button stand where
    /// the events press; then the events mint the garrisoned script, and
    /// the file written from them is the garrisoned file.
    #[test]
    fn minted_garrisoned_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let hotkeyed = script::hotkeyed();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::GARRISON_FRAME) {
            let f = r.frame() as i32;
            while next < hotkeyed.len() && hotkeyed[next].0 == f {
                r.issue(&hotkeyed[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let uid = ObjId {
                who: 0,
                o: script::GARRISON_CITIZEN,
            };
            let cid = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let u = scene.units.iter().find(|u| u.id == uid).unwrap();
            let b = scene.buildings.iter().find(|b| b.id == cid).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![uid];
            let at = crate::hud::garrison_button(&input, &scene, HUD_SIZE).map(|r| r.centre());
            println!(
                "GARRISON STAGE0 f{} citizen ti {} pixel {:?} cost {} enters {:?} capital pixel {:?} active {} limit {} inside {} button {at:?}",
                r.frame(),
                u.type_index,
                v.pixel(u.pos.x, u.pos.y, u.z),
                u.garrison_cost,
                u.enters,
                v.pixel(b.pos.x, b.pos.y, b.z),
                b.active,
                b.garrison_limit,
                b.inside
            );
            assert_eq!(u.type_index, script::CITIZEN);
            assert_eq!(v.pixel(u.pos.x, u.pos.y, u.z), GARRISON_ANCHORS[0].2);
            assert_eq!(v.pixel(b.pos.x, b.pos.y, b.z), GARRISON_ANCHORS[1].2);
            assert!(u.enters.contains(&script::CAPITAL));
            assert!(b.active && b.inside + u.garrison_cost <= b.garrison_limit);
            assert_eq!(at, Some(GARRISON_AT));
        }
        drop(r);

        let Some((ours, r)) = mint_with(garrison_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let garrisoned = script::garrisoned();
        let whole = ours.iter().zip(&garrisoned).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (garrisoned.len(), INPUT_GARRISONED),
            "{ours:?}"
        );
        assert_eq!(ours, garrisoned);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(hotkeyed), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(HOTKEYED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(GARRISONED_RCX)),
        ) else {
            println!("skipping the bytes: no {HOTKEYED_RCX} or {GARRISONED_RCX}");
            return;
        };
        assert_eq!(file.len(), GARRISONED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the garrisoned orders");
        assert!(written != hotkeyed, "not the hot-keyed file");
    }

    /// The garrisoned file (`docs/CLIENT_INPUT.md` §23), written by
    /// rondata's `the_garrisoned_minted_packages_round_trip` under
    /// `RON_RCX_OUT`; the file run1613 takes open.
    const GARRISONED_RCX: &str = "ron-golden/recordings/item4273-garrisoned-greatlakes-24000.rcx";
    const GARRISONED_RCX_BYTES: usize = 59_620;

    /// **`INPUT_GARRISONS`** (item 4273): of the garrisons the recordings
    /// on disk carry, those the garrison button and a pick on the building
    /// the order names mint field for field, the package's orders whole,
    /// from the package's selection (an empty `group` the slot's last full
    /// one, `add_group`'s repeat), each unit admitted and the building
    /// finished with room. Seen red pinned (0, 0).
    const INPUT_GARRISONS: (usize, usize) = (6, 6);

    /// A building for the garrison tests: the lobby's capital record as
    /// `who`'s `o`, finished, with `limit` and `inside`.
    fn garrison_building(who: u8, o: i16, limit: i32, inside: i32) -> sim::observe::BuildingScene {
        let mut b = city_building(who, o);
        (b.active, b.garrison_limit, b.inside) = (true, limit, inside);
        b
    }

    /// The machine gunner's `<BOUNDINGVOLUMES>` (`unit_graphics.xml`,
    /// `MACHINEGUN-DEFAULT-AGE0` among others): one `<SPHERE x="5" y="0"
    /// z="30" rad="55"/>`, a centre 90 world units over the figure and a
    /// radius of 165 (item 5345, §60).
    const GUNNER: rondata::artdata::Volume = rondata::artdata::Volume::Sphere {
        at: [5, 0, 30],
        rad: 55,
    };
    /// The piece the pick tests' figures stand on.
    const GUNNER_PIECE: i32 = 7;
    /// Where the pick tests' first figure stands, and the camera looks.
    const PICK_AT: Pos = Pos {
        x: 9_984,
        y: 30_816,
    };

    /// A unit of `who`'s at `at` with one figure on [`GUNNER_PIECE`].
    fn gunner(who: u8, o: i16, at: Pos) -> sim::observe::UnitScene {
        let mut u = unit(who, o, HAND_TYPE, at.x, 0, 0);
        u.pos = at;
        u.figures = vec![sim::observe::FigureScene {
            pos: at,
            z: 0,
            facing: sim::movement::Angle(0),
            gpiece: GUNNER_PIECE,
            anim: 0,
            cur_time: 0,
            end_time: 0,
        }];
        u
    }

    /// Slot 0's session with the gunner's volumes, or with none: the
    /// anchor pick alone, which every press took before item 5345.
    fn picking(volumes: bool) -> Input {
        let mut input = Input::new(0);
        if volumes {
            input.volumes = std::sync::Arc::new([(GUNNER_PIECE, vec![GUNNER])].into());
        }
        input
    }

    /// No volumes and no building keys: the anchor box every drag took
    /// before item 5352.
    fn no_volumes() -> Volumes<'static> {
        static EMPTY: std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>> =
            std::collections::BTreeMap::new();
        static KEYS: std::collections::BTreeMap<ObjId, BuildKey> =
            std::collections::BTreeMap::new();
        Volumes {
            units: &EMPTY,
            builds: &EMPTY,
            keys: &KEYS,
        }
    }

    /// A drag from `p0` to `p1` through the layer, after the stroke has
    /// crossed the left threshold ([`Stroke`], [`ClickDrag::high`] within
    /// the first ticks): the selection it leaves.
    fn dragged(input: &mut Input, v: &View, p0: (i32, i32), p1: (i32, i32)) -> Vec<ObjId> {
        let mut stroke = Stroke::new(p0, 0);
        stroke.move_left(p1, 1);
        assert!(
            stroke.dragged,
            "the drag {p0:?} to {p1:?} crosses the threshold"
        );
        let (x0, y0, x1, y1) = (p0.0, p0.1, p1.0, p1.1);
        assert_eq!(input.event(0, Event::Drag { x0, y0, x1, y1 }, v), None);
        input.selection.clone()
    }

    /// **A box takes a tall unit by its volume's centre, not its anchor**
    /// (item 5352, `docs/CLIENT_INPUT.md` §64.2). One unit, its figure on a
    /// piece with the gunner's sphere (centre 90 up) or the tower's box
    /// (centre 180 up), at zooms 1 and 2, so the centre's pixel stands
    /// `gap` px over the anchor's. Box A's lower side lies between them
    /// (its grown edge 2 px over the anchor): the original's centre is
    /// inside and takes the unit; the anchor box, ours before this item,
    /// took nothing. Box B's upper side lies between them the other way:
    /// the anchor box took the unit, and the centre, 2 px over the grown
    /// edge, leaves it out. Both drags cross the 64 px threshold.
    #[test]
    fn a_box_takes_a_tall_unit_by_its_volume_centre() {
        let terrain = TerrainScene::default();
        let id = ObjId { who: 0, o: 2 };
        let scene = Scene {
            units: vec![gunner(0, 2, PICK_AT)],
            ..Scene::default()
        };
        for (volume, at) in [(GUNNER, [5, 0, 30]), (TOWER, [0, 0, 60])] {
            for k in [1.0, 2.0] {
                let c = pick_camera(k);
                let v = view(&c, &scene, &terrain);
                let (ax, ay) = v.pixel(PICK_AT.x, PICK_AT.y, 0);
                let (sx, sy) = v.pixel(PICK_AT.x + 3 * at[0], PICK_AT.y, 3 * at[2]);
                let gap = ay - sy;
                assert!(
                    gap > 8 && sx.abs_diff(ax) < 8,
                    "{volume:?} zoom {k}: gap {gap}"
                );
                let mut on = Input::new(0);
                on.volumes = std::sync::Arc::new([(GUNNER_PIECE, vec![volume])].into());
                let mut off = Input::new(0);
                let from_above = (
                    (ax - 100, ay - BOX_MARGIN - 2 - 100),
                    (ax + 100, ay - BOX_MARGIN - 2),
                );
                let from_below = (
                    (ax + 100, sy + BOX_MARGIN + 2 + 100),
                    (ax - 100, sy + BOX_MARGIN + 2),
                );
                let (a0, a1) = from_above;
                assert_eq!(
                    dragged(&mut on, &v, a0, a1),
                    vec![id],
                    "{volume:?} zoom {k}: A"
                );
                assert!(
                    dragged(&mut off, &v, a0, a1).is_empty(),
                    "{volume:?} zoom {k}: A, ours"
                );
                let (b0, b1) = from_below;
                assert!(
                    dragged(&mut on, &v, b0, b1).is_empty(),
                    "{volume:?} zoom {k}: B"
                );
                assert_eq!(
                    dragged(&mut off, &v, b0, b1),
                    vec![id],
                    "{volume:?} zoom {k}: B, ours"
                );
            }
        }
    }

    /// **A box takes a building by its volume's centre** (item 5352, §64.2):
    /// the tower's box centre stands 180 units over the point, and an
    /// unfinished one's construction box 25. A box whose grown lower side
    /// lies midway between the two centres takes the finished building,
    /// which the anchor box missed; unfinished, its centre lies under that
    /// side and the box misses it.
    #[test]
    fn a_box_takes_a_building_by_its_volume_centre() {
        let Ok(r) = lobby() else {
            eprintln!("skipping: no lobby");
            return;
        };
        let mut b = r.scene(None).buildings[0];
        (b.id, b.owner, b.pos, b.z, b.active) = (ObjId { who: 0, o: 5 }, 0, PICK_AT, 0, true);
        let terrain = TerrainScene::default();
        let scene = Scene {
            buildings: vec![b],
            ..Scene::default()
        };
        for k in [1.0, 2.0] {
            let c = pick_camera(k);
            let v = view(&c, &scene, &terrain);
            let (ax, ay) = v.pixel(PICK_AT.x, PICK_AT.y, 0);
            let (_, ty) = v.pixel(PICK_AT.x, PICK_AT.y, 180);
            let (_, uy) = v.pixel(PICK_AT.x, PICK_AT.y, 25);
            assert!(
                uy - ty > 8 && ay >= uy,
                "zoom {k}: the centres {ty} {uy} {ay}"
            );
            // The grown lower side midway between the two centres.
            let edge = (ty + uy) / 2;
            let (p0, p1) = (
                (ax - 100, edge - BOX_MARGIN - 100),
                (ax + 100, edge - BOX_MARGIN),
            );
            let keyed = |key| {
                let mut input = Input::new(0);
                input.build_volumes = std::sync::Arc::new([(TOWER_PIECE, vec![TOWER])].into());
                input.buildings = [(b.id, key)].into();
                input
            };
            let mut finished = keyed(BuildKey::Piece(TOWER_PIECE));
            assert_eq!(dragged(&mut finished, &v, p0, p1), vec![b.id], "zoom {k}");
            assert!(finished.building, "zoom {k}: a building selection");
            let mut anchor = Input::new(0);
            assert!(
                dragged(&mut anchor, &v, p0, p1).is_empty(),
                "zoom {k}: ours"
            );
            let mut unfinished = keyed(BuildKey::Construction(0));
            assert!(
                dragged(&mut unfinished, &v, p0, p1).is_empty(),
                "zoom {k}: unfinished"
            );
        }
    }

    /// **A press on another slot's seen unit selects it** (item 5365,
    /// `docs/CLIENT_INPUT.md` §69): `Console::left_click@007c3bc0` walks
    /// every slot's drawn objects and keeps any that `is_seen` (vslot
    /// `+0x48`, `UnitData::is_seen@00607a60`) by the console's slot. The
    /// gunner of slot 1 under the pixel is taken; the same gunner the fog
    /// hides is not, and the press clears the selection.
    #[test]
    fn a_press_selects_another_slots_seen_unit() {
        let terrain = TerrainScene::default();
        let c = pick_camera(1.0);
        let enemy = ObjId { who: 1, o: 7 };
        let mut u = gunner(1, 7, PICK_AT);
        let empty = Scene::default();
        let probe = view(&c, &empty, &terrain);
        let [cx, cy, cz] = gunner_centre(PICK_AT);
        let (px, py) = probe.pixel(cx, cy, cz);
        let scene = Scene {
            units: vec![u.clone()],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let mut input = picking(true);
        assert_eq!(pressed(&mut input, &v, px, py), vec![enemy], "the seen one");
        assert!(!input.building);
        u.seen = false;
        let hidden = Scene {
            units: vec![u],
            ..Scene::default()
        };
        let v = view(&c, &hidden, &terrain);
        assert!(
            pressed(&mut input, &v, px, py).is_empty(),
            "the one the fog hides"
        );
    }

    /// **A selection of another slot's objects orders nothing** (item
    /// 5365, §69): `SelectGroup::make_options@00716320` lays no button
    /// for another slot's group that the console has neither infiltrated
    /// nor garrisoned, and `CommandPackage::process_group@0094a0c0` drops
    /// a group whose owner is not the sender's slot. A right press on the
    /// ground mints no order, and the panel is empty; with the slot's own
    /// unit the same press moves it.
    #[test]
    fn another_slots_selection_mints_no_order() {
        let terrain = TerrainScene::default();
        let c = pick_camera(1.0);
        let scene = Scene {
            units: vec![gunner(1, 7, PICK_AT), gunner(0, 3, PICK_AT)],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let (ax, ay) = v.pixel(PICK_AT.x, PICK_AT.y, 0);
        let (gx, gy) = (ax + 300, ay + 200);
        let mut input = Input::new(0);
        input.roster = std::sync::Arc::new(Roster {
            builds: vec![0x1a],
            ..Roster::default()
        });
        input.selection = vec![ObjId { who: 1, o: 7 }];
        let sent = input.sent.clone();
        assert_eq!(
            input.event(0, Event::RightPress { x: gx, y: gy }, &v),
            None,
            "another slot's unit"
        );
        assert_eq!(input.sent, sent, "no group is kept as sent");
        assert!(input.panel(&scene, None).is_empty(), "its panel");
        input.selection = vec![ObjId { who: 0, o: 3 }];
        assert!(
            !input.panel(&scene, None).is_empty(),
            "the own unit's panel"
        );
        assert!(
            input
                .event(0, Event::RightPress { x: gx, y: gy }, &v)
                .is_some(),
            "the slot's own"
        );
    }

    /// **A box takes another slot's seen units when it holds none of the
    /// console's own** (item 5365, §69, §64.1's walk): the kinds from
    /// units on, the slots from the console's own (`who + i & 7`), and a
    /// slot walked only while the group is empty or is that slot's. Slot
    /// 2's gunner and slot 1's both stand in the box: slot 1, the nearer
    /// in that order, is taken alone. With slot 0's own gunner there too,
    /// only it is; with slot 1's hidden, slot 2's.
    #[test]
    fn a_box_takes_another_slots_seen_units() {
        let terrain = TerrainScene::default();
        let c = pick_camera(1.0);
        let at = |dx| Pos {
            x: PICK_AT.x + dx,
            ..PICK_AT
        };
        let empty = Scene::default();
        let probe = view(&c, &empty, &terrain);
        let (ax, ay) = probe.pixel(PICK_AT.x, PICK_AT.y, 0);
        let (p0, p1) = ((ax - 150, ay - 150), (ax + 150, ay + 100));
        let run = |units: Vec<sim::observe::UnitScene>| {
            let scene = Scene {
                units,
                ..Scene::default()
            };
            let v = view(&c, &scene, &terrain);
            dragged(&mut picking(true), &v, p0, p1)
        };
        let (two, one, own) = (
            gunner(2, 4, at(0)),
            gunner(1, 9, at(60)),
            gunner(0, 5, at(-60)),
        );
        assert_eq!(
            run(vec![two.clone(), one.clone()]),
            vec![ObjId { who: 1, o: 9 }],
            "slot 1 first"
        );
        assert_eq!(
            run(vec![two.clone(), one.clone(), own]),
            vec![ObjId { who: 0, o: 5 }],
            "the console's own"
        );
        let mut hidden = one;
        hidden.seen = false;
        assert_eq!(
            run(vec![two, hidden]),
            vec![ObjId { who: 2, o: 4 }],
            "slot 1's hidden"
        );
    }

    /// [`camera_at`] [`PICK_AT`], zoomed by `k` (`parallel_distance / k`).
    fn pick_camera(k: f32) -> render::Camera {
        let mut c = camera_at(PICK_AT);
        c.parallel_distance /= k;
        c
    }

    /// The gunner's sphere centre over a figure at `at`.
    fn gunner_centre(at: Pos) -> [i32; 3] {
        [at.x + 15, at.y, 90]
    }

    /// The selection a press at `(x, y)` leaves.
    fn pressed(input: &mut Input, v: &View, x: i32, y: i32) -> Vec<ObjId> {
        assert_eq!(input.event(0, Event::Press { x, y }, v), None);
        input.selection.clone()
    }

    /// **Two overlapping figures, at two zooms** (item 5345,
    /// `docs/CLIENT_INPUT.md` §60.2): the pointer on B's sphere centre, and A
    /// standing on the ground under that same pixel, so A's anchor is the
    /// pixel itself and B's lies below it. The original scores each figure
    /// by its sight line's distance from the sphere's centre (B: about
    /// none; A: the centre's 90-unit rise, seen across the line) and picks
    /// B; the anchor pick took A, at both zooms.
    #[test]
    fn a_press_picks_the_sphere_the_sight_passes_nearest() {
        let terrain = TerrainScene::default();
        let b_at = PICK_AT;
        for k in [1.0, 2.0] {
            let c = pick_camera(k);
            let empty = Scene::default();
            let probe = view(&c, &empty, &terrain);
            let [cx, cy, cz] = gunner_centre(b_at);
            let (px, py) = probe.pixel(cx, cy, cz);
            let a_at = ground_at(&probe, px, py).unwrap();
            let scene = Scene {
                units: vec![gunner(0, 1, a_at), gunner(0, 2, b_at)],
                ..Scene::default()
            };
            let v = view(&c, &scene, &terrain);
            let (a, b) = (ObjId { who: 0, o: 1 }, ObjId { who: 0, o: 2 });
            assert_eq!(v.pixel(a_at.x, a_at.y, 0), (px, py), "zoom {k}: A's anchor");
            let (bx, by) = v.pixel(b_at.x, b_at.y, 0);
            assert!(
                by > py && bx.abs_diff(px) <= 8,
                "zoom {k}: B's anchor below the pixel"
            );
            assert_eq!(
                pressed(&mut picking(false), &v, px, py),
                vec![a],
                "zoom {k}: ours took A"
            );
            assert_eq!(
                pressed(&mut picking(true), &v, px, py),
                vec![b],
                "zoom {k}: the sphere's B"
            );
        }
    }

    /// **The reach is the sphere's, in world units, not 24 px** (item 5345,
    /// §60.2): a press beside the centre, along the screen's own
    /// horizontal, `t` world units off. Zoomed out, 180 units (past the
    /// 165 radius) lie inside 24 px of the anchor, which the anchor pick
    /// took and the sphere misses; zoomed in, 150 units (inside it) lie
    /// past 24 px, which the anchor pick missed and the sphere takes.
    /// The pick test's building piece, and its one box: 90 × 90 world
    /// units across and 360 high, its centre 180 over the point.
    const TOWER_PIECE: i32 = 11;
    const TOWER: rondata::artdata::Volume = rondata::artdata::Volume::Box {
        at: [0, 0, 60],
        width: [30, 30, 120],
    };

    /// **A building is scored by its box** (item 5349, `docs/CLIENT_INPUT.md`
    /// §62.2), at three zooms. A press on the box's upper half, over 24 px
    /// above the anchor, takes the building, which the anchor pick missed;
    /// zoomed out, a press 20 px beside the anchor, outside the narrow box,
    /// takes nothing, which the anchor pick took. Unfinished, the same building is scored
    /// by its construction slot's box, 192 wide and 50 high, which the upper
    /// press misses. And the turn a box takes is the original's, one short
    /// of the circle for a negative angle.
    #[test]
    fn a_press_picks_a_building_by_its_box() {
        assert_eq!(
            [0.0, 90.0, 180.0, 270.0, -90.0].map(box_turn),
            [0, 269, 179, 89, 90]
        );
        let Ok(r) = lobby() else {
            eprintln!("skipping: no lobby");
            return;
        };
        let mut b = r.scene(None).buildings[0];
        (b.id, b.owner, b.pos, b.z, b.active) = (ObjId { who: 0, o: 5 }, 0, PICK_AT, 0, true);
        let terrain = TerrainScene::default();
        let scene = Scene {
            buildings: vec![b],
            ..Scene::default()
        };
        for k in [0.5, 1.0, 2.0] {
            let c = pick_camera(k);
            let v = view(&c, &scene, &terrain);
            let (ax, ay) = v.pixel(PICK_AT.x, PICK_AT.y, 0);
            let (ux, uy) = v.pixel(PICK_AT.x, PICK_AT.y, 300);
            assert!(ay - uy > PICK_RADIUS, "the upper press lies past 24 px");
            let piece = |input: &mut Input, key| {
                input.build_volumes = std::sync::Arc::new([(TOWER_PIECE, vec![TOWER])].into());
                input.buildings = [(b.id, key)].into();
            };
            let mut boxed = Input::new(0);
            piece(&mut boxed, BuildKey::Piece(TOWER_PIECE));
            assert_eq!(pressed(&mut boxed, &v, ux, uy), vec![b.id], "zoom {k}");
            let mut anchor = Input::new(0);
            assert!(pressed(&mut anchor, &v, ux, uy).is_empty(), "zoom {k}");
            // Zoomed in, the box is wider on the screen than 24 px.
            if k <= 1.0 {
                assert!(pressed(&mut boxed, &v, ax + 20, ay).is_empty(), "zoom {k}");
                assert_eq!(
                    pressed(&mut anchor, &v, ax + 20, ay),
                    vec![b.id],
                    "zoom {k}"
                );
            }
            let mut unfinished = Input::new(0);
            piece(&mut unfinished, BuildKey::Construction(0));
            assert!(pressed(&mut unfinished, &v, ux, uy).is_empty(), "zoom {k}");
            assert_eq!(pressed(&mut unfinished, &v, ax, ay), vec![b.id], "zoom {k}");
        }
    }

    #[test]
    fn the_pick_reaches_the_sphere_at_every_zoom() {
        let terrain = TerrainScene::default();
        let scene = Scene {
            units: vec![gunner(0, 2, PICK_AT)],
            ..Scene::default()
        };
        let b = ObjId { who: 0, o: 2 };
        let [cx, cy, cz] = gunner_centre(PICK_AT);
        for (k, t, sphere) in [(0.5, 180, false), (2.0, 150, true)] {
            let c = pick_camera(k);
            let v = view(&c, &scene, &terrain);
            let centre = v.pixel(cx, cy, cz);
            // The screen's horizontal on the ground: of the two diagonals,
            // the one that leaves the pixel's row (nearly) where it was.
            let side = [(1, -1), (1, 1)]
                .into_iter()
                .map(|(dx, dy)| {
                    let q = (cx + t * dx * 1000 / 1414, cy + t * dy * 1000 / 1414);
                    (v.pixel(q.0, q.1, cz), q)
                })
                .min_by_key(|((_, y), _)| (y - centre.1).abs())
                .unwrap();
            let ((px, py), _) = side;
            assert!((py - centre.1).abs() <= 1, "zoom {k}: along the row");
            let (ax, ay) = v.pixel(PICK_AT.x, PICK_AT.y, 0);
            let inside = (ax - px).pow(2) + (ay - py).pow(2) <= PICK_RADIUS.pow(2);
            assert_eq!(inside, !sphere, "zoom {k}: the anchor pick parts");
            let ours = pressed(&mut picking(false), &v, px, py);
            assert_eq!(ours.is_empty(), sphere, "zoom {k}: ours");
            let picked = pressed(&mut picking(true), &v, px, py);
            assert_eq!(picked == vec![b], sphere, "zoom {k}: the sphere");
        }
    }

    /// A unit of `who`'s admitted into `enters`.
    fn garrison_unit(who: u8, o: i16, enters: &[i16]) -> sim::observe::UnitScene {
        sim::observe::UnitScene {
            enters: enters.to_vec(),
            ..unit(who, o, script::CITIZEN, 0, 0, 0)
        }
    }

    /// **Every recorded garrison** (item 4273): each package carrying a
    /// `garrison` is minted from its selection, the button and a pick on
    /// the building's anchor.
    #[test]
    fn minted_garrisons_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                let Some(&Command::Garrison { ox, whom, .. }) =
                    kept.iter().find(|c| matches!(c, Command::Garrison { .. }))
                else {
                    continue;
                };
                all += 1;
                let o = ox as i16;
                let b = garrison_building(whom as u8, o, 10, 0);
                let scene = Scene {
                    units: objects
                        .iter()
                        .map(|&u| garrison_unit(who, u, &[o]))
                        .collect(),
                    buildings: vec![b],
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&u| ObjId { who, o: u }).collect();
                input.sent = sent_for(&before, &scene);
                let (bx, by) = v.pixel(b.pos.x, b.pos.y, b.z);
                assert_eq!(input.event(p.frame, Event::Garrison, &v), None);
                let got = input.event(p.frame, Event::Press { x: bx, y: by }, &v);
                // The other orders the package carries (a camera) are not
                // the layer's: what is compared is its kept orders.
                let mine: Vec<Command> = kept
                    .iter()
                    .filter(|c| !matches!(c, Command::Camera { .. }))
                    .cloned()
                    .collect();
                if got.as_ref().map(|o| &o.2) == Some(&mine) {
                    whole += 1;
                } else {
                    println!("GARRISON PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("GARRISONS {whole} of {all}");
        assert_eq!((whole, all), INPUT_GARRISONS);
    }

    /// **The garrison's edges** (item 4273): the button only for a unit
    /// selection with a member admitted somewhere; no pick without a unit
    /// selection; a pick on no building keeps the pick; a building with no
    /// limit, an unfinished one, a full one or one that admits no member
    /// spends it and mints nothing; the first admitted member's slots
    /// decide; a right press drops the pick.
    #[test]
    fn minted_garrison_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let mint = |scene: &Scene, ids: &[i16], at_building: bool| {
            let v = view(&c, scene, &terrain);
            let mut input = Input::new(0);
            input.selection = ids.iter().map(|&o| ObjId { who: 0, o }).collect();
            input.event(9, Event::Garrison, &v);
            let armed = input.garrisoning;
            let (x, y) = if at_building {
                let b = &scene.buildings[0];
                v.pixel(b.pos.x, b.pos.y, b.z)
            } else {
                (-500, -500)
            };
            let got = input.event(9, Event::Press { x, y }, &v).map(|o| o.2);
            (armed, got, input.garrisoning)
        };
        let scene = |units: Vec<sim::observe::UnitScene>, b: sim::observe::BuildingScene| Scene {
            units,
            buildings: vec![b],
            ..Scene::default()
        };
        let garrison = Command::Garrison {
            ox: 2000,
            whom: 0,
            queued: QUEUE_NEW,
        };
        let group = |objects: Vec<i16>| Command::Group { who: 0, objects };
        let ok = scene(
            vec![garrison_unit(0, 5, &[2000])],
            garrison_building(0, 2000, 10, 0),
        );
        assert_eq!(
            mint(&ok, &[5], true),
            (true, Some(vec![group(vec![5]), garrison.clone()]), false)
        );
        // The button.
        let mut input = Input::new(0);
        input.selection = vec![ObjId { who: 0, o: 5 }];
        assert_eq!(
            crate::hud::garrison_button(&input, &ok, HUD_SIZE).map(|r| r.centre()),
            Some(GARRISON_AT)
        );
        let none = scene(
            vec![garrison_unit(0, 5, &[])],
            garrison_building(0, 2000, 10, 0),
        );
        assert_eq!(crate::hud::garrison_button(&input, &none, HUD_SIZE), None);
        input.selection = vec![ObjId { who: 0, o: 2000 }];
        input.building = true;
        assert_eq!(crate::hud::garrison_button(&input, &ok, HUD_SIZE), None);
        let v = view(&c, &ok, &terrain);
        assert_eq!(input.event(9, Event::Garrison, &v), None);
        assert!(!input.garrisoning, "a building selection takes no pick");
        assert_eq!(Input::new(0).event(9, Event::Garrison, &v), None);
        // A pick on no building keeps the pick.
        assert_eq!(mint(&ok, &[5], false), (true, None, true));
        // No limit, unfinished, full, not admitted: spent, nothing.
        let mut unfinished = garrison_building(0, 2000, 10, 0);
        unfinished.active = false;
        for s in [
            scene(
                vec![garrison_unit(0, 5, &[2000])],
                garrison_building(0, 2000, 0, 0),
            ),
            scene(vec![garrison_unit(0, 5, &[2000])], unfinished),
            scene(
                vec![garrison_unit(0, 5, &[2000])],
                garrison_building(0, 2000, 10, 10),
            ),
            none.clone(),
        ] {
            assert_eq!(mint(&s, &[5], true), (true, None, false));
        }
        // The first admitted member decides: 4 is not admitted, 5 costs 3
        // into a building with two slots left.
        let mut costly = garrison_unit(0, 5, &[2000]);
        costly.garrison_cost = 3;
        let two_left = scene(
            vec![
                garrison_unit(0, 4, &[]),
                costly,
                garrison_unit(0, 6, &[2000]),
            ],
            garrison_building(0, 2000, 10, 8),
        );
        assert_eq!(mint(&two_left, &[4, 5, 6], true), (true, None, false));
        assert_eq!(
            mint(&two_left, &[4, 6, 5], true),
            (true, Some(vec![group(vec![4, 6, 5]), garrison]), false)
        );
        // A right press drops the pick.
        let v = view(&c, &ok, &terrain);
        let mut input = Input::new(0);
        input.selection = vec![ObjId { who: 0, o: 5 }];
        input.event(9, Event::Garrison, &v);
        assert!(input.garrisoning);
        input.event(9, Event::RightPress { x: -500, y: -500 }, &v);
        assert!(!input.garrisoning);
    }

    /// **Every recorded hot key** (item 4270): each package carrying a
    /// `hotkey` is minted from a fresh layer whose selection is the
    /// package's group, and ctrl with the key.
    #[test]
    fn minted_hotkeys_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let Some(Command::Hotkey { group, .. }) = kept
                    .iter()
                    .find(|c| matches!(c, Command::Hotkey { .. }))
                    .cloned()
                else {
                    continue;
                };
                all += 1;
                let Some(Command::Group { who, objects }) = kept.first().cloned() else {
                    println!("HOTKEY WITHOUT A GROUP f{} {kept:?}", p.frame);
                    continue;
                };
                let (sent_who, who) = (who, who as u8);
                let scene = Scene::default();
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&o| ObjId { who, o }).collect();
                let key = group - i32::from(sent_who) * i32::from(HOTKEY_SLOTS);
                let got = u8::try_from(key)
                    .ok()
                    .and_then(|k| input.event(p.frame, Event::Hotkey(k), &v));
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("HOTKEY PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("HOTKEYS {whole} of {all}");
        assert_eq!((whole, all), INPUT_HOTKEYS);
    }

    /// **The hot key's edges** (item 4270): no selection sends nothing (the
    /// original's screen group is not sent); a key past F8 sends nothing;
    /// slot 1's keys are numbered from 18; and a key while the entry line
    /// is open sends nothing.
    #[test]
    fn minted_hotkey_edges() {
        let scene = Scene::default();
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let v = view(&c, &scene, &terrain);
        let mut input = Input::new(1);
        assert_eq!(input.event(5, Event::Hotkey(3), &v), None);
        input.selection = vec![ObjId { who: 1, o: 2001 }];
        assert_eq!(input.event(5, Event::Hotkey(HOTKEY_SLOTS), &v), None);
        let got = input.event(5, Event::Hotkey(17), &v).unwrap();
        assert_eq!(
            got.2,
            vec![
                Command::Group {
                    who: 1,
                    objects: vec![2001]
                },
                Command::Hotkey {
                    group: 35,
                    clear: 0,
                    valid: 0,
                    x: HOTKEY_NO_CAMERA,
                    y: HOTKEY_NO_CAMERA,
                    zoom: 0
                }
            ]
        );
        input.line = Some(String::new());
        assert_eq!(input.event(5, Event::Hotkey(1), &v), None);
    }

    /// The renamed file (`docs/CLIENT_INPUT.md` §21), written by rondata's
    /// `the_renamed_minted_packages_round_trip` under `RON_RCX_OUT`; the
    /// file run1609 takes open.
    const RENAMED_RCX: &str = "ron-golden/recordings/item4268-renamed-greatlakes-24000.rcx";
    const RENAMED_RCX_BYTES: usize = 59_591;

    /// **`INPUT_RENAMES`** (item 4268): of the renames the recordings on
    /// disk carry, those the RENAME button, the recorded name typed and
    /// Return mint field for field, of all of them, the units past the
    /// terminator aside: all ten carry `issue_rename_city`'s stack there
    /// (`Command::RenameCity::after_nul`), which `process_rename_city`
    /// never reads and a command built here pads with zeros. Seen red
    /// pinned (0, 0).
    const INPUT_RENAMES: (usize, usize) = (10, 10);

    /// **Every recorded rename the city's name popup issues** (item 4268):
    /// each recorded `rename_city`'s building selected, finished and in a
    /// city, then its RENAME button, its name typed, and Return.
    #[test]
    fn minted_renames_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let Some(Command::RenameCity { who, o, name, .. }) = kept
                    .iter()
                    .find(|c| matches!(c, Command::RenameCity { .. }))
                    .cloned()
                else {
                    continue;
                };
                all += 1;
                let (who, o) = (who as u8, o as i16);
                let mut b = city_building(who, o);
                b.in_city = true;
                let scene = Scene {
                    buildings: vec![b],
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = vec![ObjId { who, o }];
                input.building = true;
                let mut got = input.event(p.frame, Event::Rename, &v);
                for k in name.chars() {
                    got = got.or(input.event(p.frame, Event::Key(k), &v));
                }
                got = got.or(input.event(p.frame, Event::Enter, &v));
                let read: Vec<Command> = kept
                    .iter()
                    .map(|c| match c {
                        Command::RenameCity { who, o, name, .. } => Command::RenameCity {
                            who: *who,
                            o: *o,
                            name: name.clone(),
                            after_nul: Vec::new(),
                        },
                        c => c.clone(),
                    })
                    .collect();
                if got.as_ref().map(|o| &o.2) == Some(&read) {
                    whole += 1;
                } else {
                    println!("RENAME PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("RENAMES {whole} of {all}");
        assert_eq!((whole, all), INPUT_RENAMES);
    }

    /// **The rename's edges** (item 4268): the button only for a finished
    /// building of the slot's own in a city; the box takes twenty-one
    /// units and the command carries twenty; the spaces at both ends go,
    /// a line left empty sends nothing, and Escape closes the box with
    /// nothing sent and the next Return opening chat's line.
    #[test]
    fn minted_rename_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let mut b = city_building(0, 2000);
        b.in_city = true;
        let send = |b: sim::observe::BuildingScene, evs: &[Event]| {
            let scene = Scene {
                buildings: vec![b],
                ..Scene::default()
            };
            let v = view(&c, &scene, &terrain);
            let mut input = Input::new(0);
            input.selection = vec![b.id];
            input.building = true;
            let got: Vec<Order> = evs.iter().filter_map(|e| input.event(9, *e, &v)).collect();
            (got, input)
        };
        let typed = |text: &str| -> Vec<Event> {
            let mut e = vec![Event::Rename];
            e.extend(text.chars().map(Event::Key));
            e.push(Event::Enter);
            e
        };
        let named = |name: &str| {
            vec![(
                9,
                0,
                vec![Command::RenameCity {
                    who: 0,
                    o: 2000,
                    name: name.to_string(),
                    after_nul: Vec::new(),
                }],
            )]
        };
        assert_eq!(send(b, &typed("  Attrition ")).0, named("Attrition"));
        // Twenty-two typed: the box keeps twenty-one, the command twenty.
        let (got, _) = send(b, &typed("abcdefghijklmnopqrstuv"));
        assert_eq!(got, named("abcdefghijklmnopqrst"));
        assert_eq!(send(b, &typed("   ")).0, vec![]);
        let (got, input) = send(b, &[Event::Rename, Event::Key('x'), Event::Escape]);
        assert_eq!((got, input.line, input.renaming), (vec![], None, None));
        // Not the slot's, unfinished, in no city: no box opens.
        for edit in [
            |b: &mut sim::observe::BuildingScene| b.owner = 1,
            |b: &mut sim::observe::BuildingScene| b.active = false,
            |b: &mut sim::observe::BuildingScene| b.in_city = false,
        ] {
            let mut other = b;
            edit(&mut other);
            let (got, input) = send(other, &typed("Attrition"));
            assert!(input.renaming.is_none());
            // The Return that would have sent the name opens chat's line.
            assert!(got.is_empty(), "{got:?}");
            assert_eq!(input.line, Some(String::new()));
        }
    }

    /// **Stage 0 of the buildmasked script** (item 4276,
    /// `docs/CLIENT_INPUT.md` §24): the capital's anchor on
    /// [`script::BUILDMASK_TRAIN_FRAME`] at the opening camera.
    const BUILDMASK_CAPITAL_AT: (i32, i32) = (1127, 521);
    /// The Citizen's button, the menu's first with the capital selected,
    /// and the infinite-queue button
    /// ([`crate::hud::infinite_button`]), their centres under
    /// [`HUD_SIZE`].
    const BUILDMASK_TRAIN_AT: (i32, i32) = (128, 1054);
    const INFINITE_AT: (i32, i32) = (1634, 966);

    /// The garrisoned events and the buildmask's three: on
    /// [`script::BUILDMASK_TRAIN_FRAME`] a press on the capital and one on
    /// its Citizen button; on [`script::BUILDMASK_FRAME`] a press on the
    /// infinite-queue button.
    fn buildmask_events() -> Vec<Scripted> {
        let mut e = garrison_events();
        let ((cx, cy), (tx, ty), (ix, iy)) =
            (BUILDMASK_CAPITAL_AT, BUILDMASK_TRAIN_AT, INFINITE_AT);
        let (f, g) = (script::BUILDMASK_TRAIN_FRAME, script::BUILDMASK_FRAME);
        e.extend([
            (f, None, Event::Press { x: cx, y: cy }),
            (f, None, Event::Press { x: tx, y: ty }),
            (g, None, Event::Press { x: ix, y: iy }),
        ]);
        e
    }

    /// **`INPUT_BUILDMASKED`** (item 4276, `docs/CLIENT_INPUT.md` §24):
    /// the garrisoned events and the buildmask's, through the HUD and the
    /// layer under the opening camera, mint [`script::buildmasked`] field
    /// for field, of 27.
    const INPUT_BUILDMASKED: usize = 27;

    /// **The buildmasked count**: stage 0 on the Citizen's frame — the
    /// capital is slot 0's, finished, a training building with an empty
    /// queue, and stands where the press lands; both buttons stand where
    /// the events press; then the events mint the buildmasked script, and
    /// the file written from them is the buildmasked file.
    #[test]
    fn minted_buildmasked_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let garrisoned = script::garrisoned();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::BUILDMASK_TRAIN_FRAME) {
            let f = r.frame() as i32;
            while next < garrisoned.len() && garrisoned[next].0 == f {
                r.issue(&garrisoned[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let cid = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let b = scene.buildings.iter().find(|b| b.id == cid).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![cid];
            input.building = true;
            let train = crate::hud::menu(&input, HUD_SIZE)
                .into_iter()
                .find(|m| m.ty == script::CITIZEN)
                .map(|m| m.rect.centre());
            let infinite =
                crate::hud::infinite_button(&input, &scene, HUD_SIZE).map(|r| r.centre());
            println!(
                "BUILDMASK STAGE0 f{} capital pixel {:?} active {} trains {} queued {} train {train:?} infinite {infinite:?}",
                r.frame(),
                v.pixel(b.pos.x, b.pos.y, b.z),
                b.active,
                b.trains,
                b.queued,
            );
            assert_eq!(v.pixel(b.pos.x, b.pos.y, b.z), BUILDMASK_CAPITAL_AT);
            assert!(b.active && b.trains && b.queued == 0);
            assert_eq!(train, Some(BUILDMASK_TRAIN_AT));
            assert_eq!(infinite, Some(INFINITE_AT));
        }
        drop(r);

        let Some((ours, r)) = mint_with(buildmask_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let buildmasked = script::buildmasked();
        let whole = ours
            .iter()
            .zip(&buildmasked)
            .filter(|(a, b)| a == b)
            .count();
        assert_eq!(
            (ours.len(), whole),
            (buildmasked.len(), INPUT_BUILDMASKED),
            "{ours:?}"
        );
        assert_eq!(ours, buildmasked);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(garrisoned), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(GARRISONED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(BUILDMASKED_RCX)),
        ) else {
            println!("skipping the bytes: no {GARRISONED_RCX} or {BUILDMASKED_RCX}");
            return;
        };
        assert_eq!(file.len(), BUILDMASKED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the buildmasked orders");
        assert!(written != garrisoned, "not the garrisoned file");
    }

    /// The buildmasked file (`docs/CLIENT_INPUT.md` §24), written by
    /// rondata's `the_buildmasked_minted_packages_round_trip` under
    /// `RON_RCX_OUT`; the file run1614 takes open.
    const BUILDMASKED_RCX: &str = "ron-golden/recordings/item4276-buildmasked-greatlakes-24000.rcx";
    const BUILDMASKED_RCX_BYTES: usize = 59_637;

    /// **`INPUT_BUILDMASKS`** (item 4276): of the buildmasks the recordings
    /// on disk carry, those the infinite-queue button over the package's
    /// selection mints field for field, the package's orders whole, from
    /// the package's selection (an empty `group` the slot's last full one,
    /// `add_group`'s repeat). Seen red pinned (0, 0).
    const INPUT_BUILDMASKS: (usize, usize) = (5, 5);

    /// **Every recorded buildmask** (item 4276): each package carrying a
    /// `buildmask` is minted from its selection of buildings and a press
    /// on the infinite-queue button.
    #[test]
    fn minted_buildmasks_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                if !kept.iter().any(|c| matches!(c, Command::Buildmask { .. })) {
                    continue;
                }
                all += 1;
                let scene = Scene {
                    buildings: objects
                        .iter()
                        .map(|&o| {
                            let mut b = city_building(who, o);
                            b.trains = true;
                            b
                        })
                        .collect(),
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&o| ObjId { who, o }).collect();
                input.building = true;
                input.sent = sent_for(&before, &scene);
                let got = input.event(p.frame, Event::Infinite, &v);
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("BUILDMASK PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("BUILDMASKS {whole} of {all}");
        assert_eq!((whole, all), INPUT_BUILDMASKS);
    }

    /// **`INPUT_COME_OUTS`** (item 4280, `docs/CLIENT_INPUT.md` §26): of
    /// the come-outs the recordings on disk carry, those a press on the
    /// unit's icon mints field for field, the package's orders whole. The
    /// command names no building, so each is minted from a selection of
    /// one building of the slot's own holding the unit (ours). Seen red
    /// pinned (0, 0).
    const INPUT_COME_OUTS: (usize, usize) = (4, 4);

    /// **Every recorded come-out** (item 4280): each package carrying a
    /// `come_out` is minted from a building holding its unit and a press
    /// on that unit's icon.
    #[test]
    fn minted_come_outs_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let Some(&Command::ComeOut { who, o, uid }) =
                    kept.iter().find(|c| matches!(c, Command::ComeOut { .. }))
                else {
                    continue;
                };
                all += 1;
                let who = who as u8;
                let scene = Scene {
                    buildings: vec![city_building(who, 2000)],
                    garrisons: vec![sim::observe::GarrisonScene {
                        building: 2000,
                        owner: who,
                        o: o as i16,
                        uid: uid as u16,
                        type_index: 50,
                    }],
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = vec![ObjId { who, o: 2000 }];
                input.building = true;
                let got = input.event(p.frame, Event::ComeOut(0), &v);
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("COME_OUT PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("COME_OUTS {whole} of {all}");
        assert_eq!((whole, all), INPUT_COME_OUTS);
    }

    /// **The come-out's edges** (item 4280): the icons only for a
    /// selection of buildings of the slot's own, one per unit of its own
    /// inside; nothing minted for a unit selection, an icon past the last,
    /// another slot's building, or with the entry line open; the order
    /// carries no group.
    #[test]
    fn minted_come_out_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let inside = |building: i16, owner: u8, o: i16| sim::observe::GarrisonScene {
            building,
            owner,
            o,
            uid: 7,
            type_index: 50,
        };
        let scene = Scene {
            buildings: vec![city_building(0, 2000), city_building(1, 2001)],
            garrisons: vec![inside(2000, 0, 3), inside(2000, 0, 4), inside(2001, 1, 5)],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let sel = |who: u8, o: i16, building: bool| {
            let mut input = Input::new(0);
            input.selection = vec![ObjId { who, o }];
            input.building = building;
            input
        };
        let menu = |input: &Input| crate::hud::come_out_menu(input, &scene, HUD_SIZE).len();
        assert_eq!(menu(&sel(0, 2000, true)), 2, "two of its own inside");
        assert_eq!(menu(&sel(1, 2001, true)), 0, "another slot's building");
        assert_eq!(menu(&sel(0, 3, false)), 0, "a unit selection");
        let got = sel(0, 2000, true).event(9, Event::ComeOut(1), &v).unwrap();
        assert_eq!(
            got.2,
            vec![Command::ComeOut {
                who: 0,
                o: 4,
                uid: 7
            }],
            "the second icon, no group"
        );
        assert_eq!(sel(0, 2000, true).event(9, Event::ComeOut(2), &v), None);
        assert_eq!(sel(1, 2001, true).event(9, Event::ComeOut(0), &v), None);
        assert_eq!(sel(0, 3, false).event(9, Event::ComeOut(0), &v), None);
        let mut typing = sel(0, 2000, true);
        typing.line = Some(String::new());
        assert_eq!(typing.event(9, Event::ComeOut(0), &v), None);
    }

    /// **The buildmask's edges** (item 4276): the button only for a
    /// selection of buildings with a training building of the slot's own;
    /// the event mints nothing for a unit selection, for no selection or
    /// with the entry line open; any selection of buildings mints, whether
    /// or not a member takes the bit, which is `process_buildmask`'s; the
    /// same selection again sends its `group` as no objects.
    #[test]
    fn minted_buildmask_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let trains = |o: i16, t: bool| {
            let mut b = city_building(0, o);
            b.trains = t;
            b
        };
        let scene = Scene {
            buildings: vec![trains(2000, true), trains(2001, false), trains(2002, true)],
            units: vec![unit(0, 3, script::CITIZEN, 0, 0, 0)],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let sel = |ids: &[i16], building: bool| {
            let mut input = Input::new(0);
            input.selection = ids.iter().map(|&o| ObjId { who: 0, o }).collect();
            input.building = building;
            input
        };
        let button = |input: &Input| crate::hud::infinite_button(input, &scene, HUD_SIZE);
        assert!(button(&sel(&[2000], true)).is_some());
        assert!(
            button(&sel(&[2001], true)).is_none(),
            "no training building"
        );
        assert!(
            button(&sel(&[2001, 2002], true)).is_some(),
            "one of them trains"
        );
        assert!(button(&sel(&[3], false)).is_none(), "a unit selection");
        let mut other = sel(&[2000], true);
        other.player = 1;
        assert!(button(&other).is_none(), "another slot's");
        assert_eq!(sel(&[3], false).event(9, Event::Infinite, &v), None);
        assert_eq!(Input::new(0).event(9, Event::Infinite, &v), None);
        let mut typing = sel(&[2000], true);
        typing.line = Some(String::new());
        assert_eq!(typing.event(9, Event::Infinite, &v), None);
        let buildmask = Command::Buildmask {
            mask: INFINITE_MASK,
            set: 1,
        };
        let mut input = sel(&[2001], true);
        let got = input.event(9, Event::Infinite, &v).unwrap();
        assert_eq!(
            got.2,
            vec![
                Command::Group {
                    who: 0,
                    objects: vec![2001]
                },
                buildmask.clone()
            ],
            "a building that takes no bit still sends"
        );
        let again = input.event(10, Event::Infinite, &v).unwrap();
        assert_eq!(
            again.2,
            vec![
                Command::Group {
                    who: 0,
                    objects: Vec::new()
                },
                buildmask
            ],
            "the repeat"
        );
    }

    /// **The come-out's pixels** (item 4280, `docs/CLIENT_INPUT.md` §26),
    /// stage 0 on [`script::COME_OUT_FRAME`] at the opening camera: the
    /// capital, and the icon of [`script::GARRISON_CITIZEN`] inside it
    /// ([`crate::hud::come_out_menu`]).
    const COME_OUT_CAPITAL_AT: (i32, i32) = (1127, 521);
    const COME_OUT_ICON_AT: (i32, i32) = (1822, 922);

    /// The buildmasked events, then a press on the capital and on the
    /// Citizen's icon on [`script::COME_OUT_FRAME`].
    fn come_out_events() -> Vec<Scripted> {
        let mut e = buildmask_events();
        let ((cx, cy), (ix, iy)) = (COME_OUT_CAPITAL_AT, COME_OUT_ICON_AT);
        let f = script::COME_OUT_FRAME;
        e.extend([
            (f, None, Event::Press { x: cx, y: cy }),
            (f, None, Event::Press { x: ix, y: iy }),
        ]);
        e
    }

    /// **`INPUT_CAME_OUT`** (item 4280): the come-out's events, through the
    /// HUD and the layer under the opening camera, mint
    /// [`script::came_out`] field for field, of 28.
    const INPUT_CAME_OUT: usize = 28;

    /// **The came-out count**: stage 0 on the come-out's frame — the
    /// capital is slot 0's and holds the Citizen, whose `o` and `uid` are
    /// the script's, and the press and the icon stand where the events
    /// press; then the events mint the came-out script, and the file
    /// written from them is the came-out file.
    #[test]
    fn minted_came_out_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let buildmasked = script::buildmasked();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::COME_OUT_FRAME) {
            let f = r.frame() as i32;
            while next < buildmasked.len() && buildmasked[next].0 == f {
                r.issue(&buildmasked[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let cid = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let b = scene.buildings.iter().find(|b| b.id == cid).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![cid];
            input.building = true;
            let inside = garrisoned(&scene, 0, &input.selection);
            let icons = crate::hud::come_out_menu(&input, &scene, HUD_SIZE);
            println!(
                "COME_OUT STAGE0 f{} capital pixel {:?} inside {inside:?} icons {:?}",
                r.frame(),
                v.pixel(b.pos.x, b.pos.y, b.z),
                icons
                    .iter()
                    .map(|(k, r)| (*k, r.centre()))
                    .collect::<Vec<_>>(),
            );
            assert_eq!(v.pixel(b.pos.x, b.pos.y, b.z), COME_OUT_CAPITAL_AT);
            let k = inside
                .iter()
                .position(|g| g.o == script::GARRISON_CITIZEN)
                .unwrap();
            assert_eq!(inside[k].uid as i16, script::COME_OUT_UID);
            assert_eq!(icons[k].1.centre(), COME_OUT_ICON_AT);
        }
        drop(r);

        let Some((ours, r)) = mint_with(come_out_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let came_out = script::came_out();
        let whole = ours.iter().zip(&came_out).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (came_out.len(), INPUT_CAME_OUT),
            "{ours:?}"
        );
        assert_eq!(ours, came_out);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(buildmasked), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(BUILDMASKED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(CAME_OUT_RCX)),
        ) else {
            println!("skipping the bytes: no {BUILDMASKED_RCX} or {CAME_OUT_RCX}");
            return;
        };
        assert_eq!(file.len(), CAME_OUT_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the came-out orders");
        assert!(written != buildmasked, "not the buildmasked file");
    }

    /// The came-out file (`docs/CLIENT_INPUT.md` §26), written by
    /// rondata's `the_came_out_minted_packages_round_trip` under
    /// `RON_RCX_OUT`.
    const CAME_OUT_RCX: &str = "ron-golden/recordings/item4280-came-out-greatlakes-24000.rcx";
    const CAME_OUT_RCX_BYTES: usize = 59_649;

    /// **`INPUT_STANCES`** (item 4282, `docs/CLIENT_INPUT.md` §27): of the
    /// stances the recordings on disk carry, those a press on the stance
    /// button mints field for field, the package's orders whole, from the
    /// package's selection (an empty `group` the slot's last full one).
    /// Seen red pinned (0, 0).
    const INPUT_STANCES: (usize, usize) = (4, 4);

    /// **Every recorded stance** (item 4282): each package carrying a
    /// `stance` is minted from its selection and a press on the stance
    /// button.
    #[test]
    fn minted_stances_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                if !kept.iter().any(|c| matches!(c, Command::Stance { .. })) {
                    continue;
                }
                all += 1;
                let scene = Scene {
                    buildings: objects
                        .iter()
                        .map(|&o| {
                            let mut b = city_building(who, o);
                            b.trains = true;
                            b
                        })
                        .collect(),
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&o| ObjId { who, o }).collect();
                input.building = objects.iter().all(|&o| o >= 2000);
                input.sent = sent_for(&before, &scene);
                let got = crate::hud::stance_button(&input, &scene, HUD_SIZE).and_then(|r| {
                    let (x, y) = r.centre();
                    crate::hud::event(&mut input, HUD_SIZE, p.frame, Event::Press { x, y }, &v)
                });
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("STANCE PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("STANCES {whole} of {all}");
        assert_eq!((whole, all), INPUT_STANCES);
    }

    /// **The stance button's edges** (item 4282): the button for a
    /// selection of the slot's own units, or of buildings one of which is
    /// a training building of its own; none for another slot's, a building
    /// that trains nothing, no selection, or an open entry line; the order
    /// is the selection's `group` and `stance(-1)`, and the same selection
    /// again sends its `group` as no objects.
    #[test]
    fn minted_stance_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let mut farm = city_building(0, 2001);
        farm.trains = false;
        let mut theirs = city_building(1, 2000);
        theirs.trains = true;
        let mut capital = city_building(0, 2000);
        capital.trains = true;
        let scene = Scene {
            buildings: vec![capital, farm, theirs],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let sel = |ids: &[(u8, i16)], building: bool| {
            let mut input = Input::new(0);
            input.selection = ids.iter().map(|&(who, o)| ObjId { who, o }).collect();
            input.building = building;
            input
        };
        let button = |input: &Input| crate::hud::stance_button(input, &scene, HUD_SIZE);
        assert!(button(&sel(&[(0, 2000)], true)).is_some(), "the capital");
        assert!(
            button(&sel(&[(0, 2001), (0, 2000)], true)).is_some(),
            "a mixed pick"
        );
        assert!(button(&sel(&[(0, 2001)], true)).is_none(), "a farm");
        assert!(button(&sel(&[(1, 2000)], true)).is_none(), "another slot's");
        assert!(
            button(&sel(&[(0, 7)], false)).is_some(),
            "a unit of its own"
        );
        assert!(
            button(&sel(&[(1, 7)], false)).is_none(),
            "another slot's unit"
        );
        assert!(button(&Input::new(0)).is_none(), "no selection");
        let mut typing = sel(&[(0, 2000)], true);
        typing.line = Some(String::new());
        assert!(button(&typing).is_none(), "the entry line open");
        assert_eq!(typing.event(9, Event::Stance, &v), None);
        assert_eq!(Input::new(0).event(9, Event::Stance, &v), None);
        let stance = Command::Stance {
            stance: STANCE_CYCLE,
        };
        let mut input = sel(&[(0, 2000)], true);
        let got = input.event(9, Event::Stance, &v).unwrap();
        assert_eq!(
            got.2,
            vec![
                Command::Group {
                    who: 0,
                    objects: vec![2000]
                },
                stance.clone()
            ]
        );
        let again = input.event(10, Event::Stance, &v).unwrap();
        assert_eq!(
            again.2,
            vec![
                Command::Group {
                    who: 0,
                    objects: vec![]
                },
                stance
            ]
        );
    }

    /// Where the stance button stands with the capital selected, under
    /// the opening camera (`minted_stanced_at_the_opening_camera`).
    const STANCE_AT: (i32, i32) = (1446, 966);

    /// The stanced script's events: the come-out's, then a press on the
    /// stance button on [`script::STANCE_FRAME`], the capital still
    /// selected.
    fn stance_events() -> Vec<Scripted> {
        let mut e = come_out_events();
        let (x, y) = STANCE_AT;
        e.push((script::STANCE_FRAME, None, Event::Press { x, y }));
        e
    }

    /// **`INPUT_STANCED`** (item 4282): the stanced script's events,
    /// through the HUD and the layer under the opening camera, mint
    /// [`script::stanced`] field for field, of 29.
    const INPUT_STANCED: usize = 29;

    /// **The stanced count**: stage 0 on the press's frame — the capital is
    /// slot 0's, a finished training building, and the stance button
    /// stands where the event presses; then the events mint the stanced
    /// script, and the file written from them is the stanced file.
    #[test]
    fn minted_stanced_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let came_out = script::came_out();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::STANCE_FRAME) {
            let f = r.frame() as i32;
            while next < came_out.len() && came_out[next].0 == f {
                r.issue(&came_out[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let cid = ObjId {
                who: 0,
                o: script::CAPITAL,
            };
            let b = scene.buildings.iter().find(|b| b.id == cid).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![cid];
            input.building = true;
            let at = crate::hud::stance_button(&input, &scene, HUD_SIZE).map(|r| r.centre());
            println!(
                "STANCE STAGE0 f{} capital pixel {:?} trains {} active {} button {at:?}",
                r.frame(),
                v.pixel(b.pos.x, b.pos.y, b.z),
                b.trains,
                b.active,
            );
            assert_eq!(v.pixel(b.pos.x, b.pos.y, b.z), COME_OUT_CAPITAL_AT);
            assert!(b.trains && b.active);
            assert_eq!(at, Some(STANCE_AT));
        }
        drop(r);

        let Some((ours, r)) = mint_with(stance_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let stanced = script::stanced();
        let whole = ours.iter().zip(&stanced).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (stanced.len(), INPUT_STANCED),
            "{ours:?}"
        );
        assert_eq!(ours, stanced);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(came_out), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(CAME_OUT_RCX)),
            std::fs::read(std::path::Path::new(&home).join(STANCED_RCX)),
        ) else {
            println!("skipping the bytes: no {CAME_OUT_RCX} or {STANCED_RCX}");
            return;
        };
        assert_eq!(file.len(), STANCED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the stanced orders");
        assert!(written != came_out, "not the came-out file");
    }

    /// The stanced file (`docs/CLIENT_INPUT.md` §27), written by rondata's
    /// `the_stanced_minted_packages_round_trip` under `RON_RCX_OUT`.
    const STANCED_RCX: &str = "ron-golden/recordings/item4282-stanced-greatlakes-24000.rcx";
    const STANCED_RCX_BYTES: usize = 59_661;

    /// The console's line typed on `frame`: the key, each character, and
    /// Return (item 4283).
    fn consoled(frame: i32, line: &str) -> Vec<Scripted> {
        let mut e = vec![(frame, None, Event::Console)];
        e.extend(line.chars().map(|c| (frame, None, Event::Key(c))));
        e.push((frame, None, Event::Enter));
        e
    }

    /// **`INPUT_TOGGLES`** (item 4283, `docs/CLIENT_INPUT.md` §28): of the
    /// AI toggles the recordings on disk carry, those the console's
    /// `ai off`, typed by the package's slot with the AI on, mints field
    /// for field, the package's orders whole. Seen red with the scene's
    /// `ai_off` set: (0, 4).
    const INPUT_TOGGLES: (usize, usize) = (4, 4);

    /// **Every recorded AI toggle** (item 4283): each package carrying a
    /// `cheat_ai_toggle` is minted from the console's line. Every one is a
    /// capture driver's `ai off` early in a game whose AI was on.
    #[test]
    fn minted_toggles_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                if !kept.iter().any(|c| matches!(c, Command::CheatAiToggle)) {
                    continue;
                }
                all += 1;
                let mut input = Input::new(p.play as u8);
                let mut got = None;
                for (_, _, ev) in consoled(p.frame, script::TOGGLE_TEXT) {
                    got = got.or(input.event(p.frame, ev, &v));
                }
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("TOGGLE PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("TOGGLES {whole} of {all}");
        assert_eq!((whole, all), INPUT_TOGGLES);
    }

    /// **Escape cancels** (item 4696, §40), as `on_key_down` and
    /// `Options::exec`'s `OPTION_CANCEL` do, and never mints an order: a
    /// placement, a craft's, the garrison's or a pick's arm goes and the
    /// selection stays; a build page closes; with neither the selection
    /// goes; with nothing selected the menu opens, and Escape closes it.
    /// Made to fail: the arm's Escape clearing the selection as well.
    #[test]
    fn input_escape_cancels() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let picked = Input {
            selection: vec![ObjId { who: 0, o: 3 }],
            ..Input::new(0)
        };
        let arms = [
            Input {
                placing: Some(417),
                page: Some(0),
                ..picked.clone()
            },
            Input {
                placing: Some(417),
                ..picked.clone()
            },
            Input {
                casting: Some(1),
                ..picked.clone()
            },
            Input {
                garrisoning: true,
                ..picked.clone()
            },
            Input {
                picking: Some(OPTION_CANCEL),
                ..picked.clone()
            },
        ];
        for mut input in arms {
            assert_eq!(input.event(9, Event::Escape, &v), None);
            assert_eq!(
                (
                    input.placing,
                    input.casting,
                    input.garrisoning,
                    input.picking
                ),
                (None, None, false, None),
                "the arm goes"
            );
            assert_eq!(input.page, None);
            assert_eq!(input.selection, picked.selection, "the selection stays");
            assert!(!input.menu);
        }
        let mut paged = Input {
            page: Some(1),
            ..picked.clone()
        };
        assert_eq!(paged.event(9, Event::Escape, &v), None);
        assert_eq!(
            (paged.page, paged.selection.len()),
            (None, 1),
            "the page closes"
        );
        // Then the selection, then the menu, and the menu closes.
        assert_eq!(paged.event(9, Event::Escape, &v), None);
        assert!(paged.selection.is_empty() && !paged.menu);
        assert_eq!(paged.event(9, Event::Escape, &v), None);
        assert!(paged.menu, "nothing selected: the menu");
        assert_eq!(paged.event(9, Event::Escape, &v), None);
        assert!(!paged.menu, "Escape closes it");
        // An open line closes first, and the selection stays.
        let mut chat = Input {
            line: Some("hi".into()),
            ..picked.clone()
        };
        assert_eq!(chat.event(9, Event::Escape, &v), None);
        assert!(chat.line.is_none() && chat.selection.len() == 1);
    }

    /// **The console's edges** (item 4283): `ai` alone toggles either way;
    /// `ai off` only with the AI on and `ai on` only with it off, without
    /// case; `ai debug`, an unknown argument and every other word mint
    /// nothing; Escape closes the line and sends nothing; the key inside
    /// an open line opens nothing; and a line opened by Return is still
    /// chat's.
    #[test]
    fn minted_console_edges() {
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let on = Scene::default();
        let off = Scene {
            ai_off: true,
            ..Scene::default()
        };
        let send = |scene: &Scene, line: &str| {
            let v = view(&c, scene, &terrain);
            let mut input = Input::new(0);
            let mut got = None;
            for (_, _, ev) in consoled(9, line) {
                got = got.or(input.event(9, ev, &v));
            }
            assert!(input.line.is_none() && !input.console, "{line}: closed");
            got.map(|o| o.2)
        };
        let toggle = Some(vec![Command::CheatAiToggle]);
        assert_eq!(send(&on, "ai"), toggle);
        assert_eq!(send(&off, "ai"), toggle);
        assert_eq!(send(&on, "ai off"), toggle);
        assert_eq!(send(&off, "ai off"), None);
        assert_eq!(send(&off, "ai on"), toggle);
        assert_eq!(send(&on, "ai on"), None);
        assert_eq!(send(&on, "AI  OFF"), toggle);
        assert_eq!(send(&on, "ai debug"), None);
        assert_eq!(send(&on, "ai maybe"), None);
        assert_eq!(send(&on, "human 1"), None);
        assert_eq!(send(&on, ""), None);
        let v = view(&c, &on, &terrain);
        let mut input = Input::new(0);
        for ev in [Event::Console, Event::Key('a'), Event::Key('i')] {
            assert_eq!(input.event(9, ev, &v), None);
        }
        assert_eq!(input.event(9, Event::Console, &v), None, "no second line");
        assert_eq!(input.line.as_deref(), Some("ai"));
        assert_eq!(input.event(9, Event::Escape, &v), None);
        assert!(input.line.is_none() && !input.console, "Escape closes it");
        let mut chat = Input::new(0);
        for ev in [Event::Enter, Event::Key('a'), Event::Key('i')] {
            assert_eq!(chat.event(9, ev, &v), None);
        }
        let said = chat.event(9, Event::Enter, &v).unwrap();
        assert!(
            matches!(said.2[0], Command::Chat { .. }),
            "Return's line is chat's"
        );
    }

    /// The toggled script's events: the stance's, then the console's
    /// `ai off` on [`script::TOGGLE_FRAME`].
    fn toggle_events() -> Vec<Scripted> {
        let mut e = stance_events();
        e.extend(consoled(script::TOGGLE_FRAME, script::TOGGLE_TEXT));
        e
    }

    /// **`INPUT_TOGGLED`** (item 4283): the toggled script's events,
    /// through the HUD and the layer under the opening camera, mint
    /// [`script::toggled`] field for field, of 30.
    const INPUT_TOGGLED: usize = 30;

    /// **The toggled count**: stage 0 on the toggle's frame — the scene
    /// reads the AI on, which is what lets `ai off` issue — then the events
    /// mint the toggled script, and the file written from them is the
    /// toggled file.
    #[test]
    fn minted_toggled_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let stanced = script::stanced();
        let mut next = 0;
        while r.frame() < i64::from(script::TOGGLE_FRAME) {
            let f = r.frame() as i32;
            while next < stanced.len() && stanced[next].0 == f {
                r.issue(&stanced[next]);
                next += 1;
            }
            r.step();
        }
        let scene = r.scene(Some(0));
        println!(
            "TOGGLE STAGE0 f{} ai_off {} leaders {}",
            r.frame(),
            scene.ai_off,
            scene.leaders.len()
        );
        assert!(!scene.ai_off, "the AI is on when the line is typed");
        drop(r);

        let Some((ours, mut r)) = mint_with(toggle_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        r.step();
        assert!(
            r.scene(Some(0)).ai_off,
            "and off after the tick that takes it"
        );
        let toggled = script::toggled();
        let whole = ours.iter().zip(&toggled).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (toggled.len(), INPUT_TOGGLED),
            "{ours:?}"
        );
        assert_eq!(ours, toggled);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(stanced), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(STANCED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(TOGGLED_RCX)),
        ) else {
            println!("skipping the bytes: no {STANCED_RCX} or {TOGGLED_RCX}");
            return;
        };
        assert_eq!(file.len(), TOGGLED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the toggled orders");
        assert!(written != stanced, "not the stanced file");
    }

    /// The toggled file (`docs/CLIENT_INPUT.md` §28), written by rondata's
    /// `the_toggled_minted_packages_round_trip` under `RON_RCX_OUT`.
    const TOGGLED_RCX: &str = "ron-golden/recordings/item4283-toggled-greatlakes-24000.rcx";
    const TOGGLED_RCX_BYTES: usize = 59_670;

    /// **`INPUT_DISBANDS`** (item 4287, `docs/CLIENT_INPUT.md` §29): of the
    /// disbands the recordings on disk carry, those a press on the DISBAND
    /// button mints field for field, the package's orders whole. Seen red
    /// pinned (0, 0).
    const INPUT_DISBANDS: (usize, usize) = (1, 1);

    /// **Every recorded disband** (item 4287): each package carrying a
    /// `disband` is minted from a fresh layer whose selection is the
    /// package's group (or for an empty group the slot's last full one),
    /// by a press on the DISBAND button.
    #[test]
    fn minted_disbands_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                if !kept.iter().any(|c| matches!(c, Command::Disband { .. })) {
                    continue;
                }
                all += 1;
                let building = objects.iter().all(|&o| o >= 2000);
                let scene = Scene {
                    buildings: objects
                        .iter()
                        .filter(|&&o| o >= 2000)
                        .map(|&o| city_building(who, o))
                        .collect(),
                    units: objects
                        .iter()
                        .filter(|&&o| o < 2000)
                        .map(|&o| garrison_unit(who, o, &[]))
                        .collect(),
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&o| ObjId { who, o }).collect();
                input.building = building;
                input.sent = sent_for(&before, &scene);
                let got = crate::hud::disband_button(&input, &scene, HUD_SIZE).and_then(|r| {
                    let (x, y) = r.centre();
                    crate::hud::event(&mut input, HUD_SIZE, p.frame, Event::Press { x, y }, &v)
                });
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    println!("DISBAND PARTS f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("DISBANDS {whole} of {all}");
        assert_eq!((whole, all), INPUT_DISBANDS);
    }

    /// **The disband button's edges** (item 4287): it shows for a unit or a
    /// building of the slot's own, and for a mixed pick holding one; not
    /// for another slot's, no selection, or the entry line open; the order
    /// is the selection's `group` and `disband(0)`, and the same selection
    /// again sends its `group` as no objects.
    #[test]
    fn minted_disband_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene {
            buildings: vec![city_building(0, 2001), city_building(1, 2000)],
            units: vec![garrison_unit(0, 2, &[]), garrison_unit(1, 7, &[])],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let sel = |ids: &[(u8, i16)], building: bool| {
            let mut input = Input::new(0);
            input.selection = ids.iter().map(|&(who, o)| ObjId { who, o }).collect();
            input.building = building;
            input
        };
        let button = |input: &Input| crate::hud::disband_button(input, &scene, HUD_SIZE);
        assert!(
            button(&sel(&[(0, 2)], false)).is_some(),
            "a unit of its own"
        );
        assert!(button(&sel(&[(0, 2001)], true)).is_some(), "a building");
        assert!(
            button(&sel(&[(1, 7), (0, 2)], false)).is_some(),
            "a mixed pick"
        );
        assert!(
            button(&sel(&[(1, 7)], false)).is_none(),
            "another slot's unit"
        );
        assert!(
            button(&sel(&[(1, 2000)], true)).is_none(),
            "another slot's building"
        );
        assert!(button(&Input::new(0)).is_none(), "no selection");
        let mut typing = sel(&[(0, 2)], false);
        typing.line = Some(String::new());
        assert!(button(&typing).is_none(), "the entry line open");
        assert_eq!(typing.event(9, Event::Disband, &v), None);
        assert_eq!(Input::new(0).event(9, Event::Disband, &v), None);
        let disband = Command::Disband { all: DISBAND_ONE };
        let mut input = sel(&[(0, 2)], false);
        let got = input.event(9, Event::Disband, &v).unwrap();
        assert_eq!(
            got.2,
            vec![
                Command::Group {
                    who: 0,
                    objects: vec![2]
                },
                disband.clone()
            ]
        );
        let again = input.event(10, Event::Disband, &v).unwrap();
        assert_eq!(
            again.2,
            vec![
                Command::Group {
                    who: 0,
                    objects: vec![]
                },
                disband
            ]
        );
    }

    /// Where the came-out Citizen stands on [`script::DISBAND_FRAME`], and
    /// the DISBAND button with it selected, under the opening camera
    /// (`minted_disbanded_at_the_opening_camera`).
    const DISBAND_CITIZEN_AT: (i32, i32) = (1316, 471);
    const DISBAND_AT: (i32, i32) = (1258, 966);

    /// The disbanded script's events: the toggle's, then on
    /// [`script::DISBAND_FRAME`] a press on the Citizen and one on the
    /// DISBAND button.
    fn disband_events() -> Vec<Scripted> {
        let mut e = toggle_events();
        let (ux, uy) = DISBAND_CITIZEN_AT;
        let (bx, by) = DISBAND_AT;
        e.extend([
            (script::DISBAND_FRAME, None, Event::Press { x: ux, y: uy }),
            (script::DISBAND_FRAME, None, Event::Press { x: bx, y: by }),
        ]);
        e
    }

    /// **`INPUT_DISBANDED`** (item 4287): the disbanded script's events,
    /// through the HUD and the layer under the opening camera, mint
    /// [`script::disbanded`] field for field, of 31.
    const INPUT_DISBANDED: usize = 31;

    /// **The disbanded count**: stage 0 on the disband's frame — the
    /// Citizen is slot 0's and alive, where the press lands, and the
    /// DISBAND button stands where the second press lands — then the
    /// events mint the disbanded script, and the file written from them is
    /// the disbanded file.
    #[test]
    fn minted_disbanded_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let toggled = script::toggled();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::DISBAND_FRAME) {
            let f = r.frame() as i32;
            while next < toggled.len() && toggled[next].0 == f {
                r.issue(&toggled[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let uid = ObjId {
                who: 0,
                o: script::DISBAND_UNIT,
            };
            let u = scene.units.iter().find(|u| u.id == uid).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![uid];
            let at = crate::hud::disband_button(&input, &scene, HUD_SIZE).map(|r| r.centre());
            println!(
                "DISBAND STAGE0 f{} citizen pixel {:?} button {at:?}",
                r.frame(),
                v.pixel(u.pos.x, u.pos.y, u.z),
            );
            assert_eq!(v.pixel(u.pos.x, u.pos.y, u.z), DISBAND_CITIZEN_AT);
            assert_eq!(at, Some(DISBAND_AT));
        }
        drop(r);

        let Some((ours, mut r)) = mint_with(disband_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        r.step();
        let gone = !r.scene(Some(0)).units.iter().any(|u| {
            u.id == ObjId {
                who: 0,
                o: script::DISBAND_UNIT,
            }
        });
        println!("DISBAND after the tick: the Citizen gone {gone}");
        let disbanded = script::disbanded();
        let whole = ours.iter().zip(&disbanded).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (disbanded.len(), INPUT_DISBANDED),
            "{ours:?}"
        );
        assert_eq!(ours, disbanded);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(toggled), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(TOGGLED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(DISBANDED_RCX)),
        ) else {
            println!("skipping the bytes: no {TOGGLED_RCX} or {DISBANDED_RCX}");
            return;
        };
        assert_eq!(file.len(), DISBANDED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the disbanded orders");
        assert!(written != toggled, "not the toggled file");
    }

    /// The disbanded file (`docs/CLIENT_INPUT.md` §29), written by
    /// rondata's `the_disbanded_minted_packages_round_trip` under
    /// `RON_RCX_OUT`.
    const DISBANDED_RCX: &str = "ron-golden/recordings/item4287-disbanded-greatlakes-24000.rcx";
    const DISBANDED_RCX_BYTES: usize = 59_681;

    /// The queues the layer's issuers write (item 4293, §33.1): `QUEUE_FIRST`,
    /// `QUEUE_LAST` and `QUEUE_NEW`.
    const QUEUES: [i32; 3] = [QUEUE_FIRST, QUEUE_LAST, QUEUE_NEW];

    /// **Who reaches a missed arm** (item 4285, `docs/CLIENT_INPUT.md` §30).
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Reach {
        /// A button, a key or a modifier of the original's issues it; the
        /// layer has not taken that arm.
        Button,
        /// Our file writer: the original's one package a turn holds every
        /// issue of the turn, and `recgame::minted_packages` writes one
        /// order a package on strictly increasing frames.
        Writer,
        /// No button: `leader_options` is issued from the player's profile
        /// by `Game::run` (§26.1).
        Profile,
    }

    /// **What the census says of one recorded package** (item 4285): every
    /// order of it takes the package's verdict, since the layer mints a
    /// package whole or not at all.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Verdict {
        /// A pinned test mints every recorded package of this form field
        /// for field, the package whole; the pin is named.
        Shown(&'static str),
        /// Of a kind and a form the layer mints (its fixed fields equal the
        /// layer's, its type in the layer's keys), but no test mints the
        /// recorded one from a scene: its point, its object and its group
        /// are not checked.
        Form,
        /// Not minted: the arm, and who reaches it.
        Miss(&'static str, Reach),
    }

    /// The census's verdict on one package's kept orders. `paused` is the
    /// layer's pause bit, minted here: a `pause` is the one kind whose
    /// order needs no scene, so it is minted in place, byte for byte.
    fn census_verdict(
        kept: &[Command],
        frame: i32,
        play: u8,
        who: u8,
        pauser: &mut Input,
        v: &View,
        roster: &Roster,
    ) -> Verdict {
        use Reach::*;
        let heads: Vec<&Command> = kept
            .iter()
            .filter(|c| !matches!(c, Command::Group { .. }))
            .collect();
        if heads.is_empty() {
            return Verdict::Miss("a group with no order", Writer);
        }
        if heads.len() > 1 {
            // Since item 4302 the layer writes a turn's issues as one
            // package (§36): each issue takes its own verdict, and the turn
            // is shown when none is missed, since `INPUT_TURNS` mints every
            // recorded turn of two issues or more byte for byte.
            for issue in issues(kept) {
                if let Verdict::Miss(arm, reach) =
                    census_verdict(&issue, frame, play, who, pauser, v, roster)
                {
                    return Verdict::Miss(arm, reach);
                }
            }
            return Verdict::Shown("INPUT_TURNS");
        }
        let minted = |c: &Command| MINTS.contains(&c.name());
        match heads[0] {
            Command::LeaderOptions { .. } => {
                if leader_prefs(&kept[0], frame, play, who).is_some() {
                    Verdict::Shown("INPUT_LEADER_OPTIONS")
                } else {
                    Verdict::Miss("leader_options: a profile of neither", Profile)
                }
            }
            Command::Pause { .. } => {
                pauser.player = play;
                let got = pauser.event(frame, Event::Pause, v);
                if got.as_ref().map(|o| o.2.as_slice()) == Some(kept) {
                    Verdict::Shown("the census's own pause")
                } else {
                    Verdict::Miss("pause: the bit parts", Button)
                }
            }
            Command::Unqueue { .. } => Verdict::Shown("INPUT_UNQUEUES"),
            Command::CityGather { .. } => Verdict::Shown("INPUT_CITY_GATHERS"),
            Command::Sell { .. } | Command::Buy { .. } => Verdict::Shown("INPUT_TRADED"),
            Command::Chat { .. } => Verdict::Shown("INPUT_CHEATED"),
            Command::Hotkey { .. } => Verdict::Shown("INPUT_HOTKEYS"),
            Command::Garrison { .. } => Verdict::Shown("INPUT_GARRISONS"),
            Command::RenameCity { .. } => Verdict::Shown("INPUT_RENAMES"),
            Command::Buildmask { .. } => Verdict::Shown("INPUT_BUILDMASKS"),
            Command::ComeOut { .. } => Verdict::Shown("INPUT_COME_OUTS"),
            Command::Stance { .. } => Verdict::Shown("INPUT_STANCES"),
            Command::CheatAiToggle => Verdict::Shown("INPUT_TOGGLES"),
            Command::Spell { ox: -1, .. } => Verdict::Shown("INPUT_SPELLS"),
            Command::Spell {
                spell, x: 0, y: 0, ..
            } if SPY_CRAFTS.contains(spell) => Verdict::Shown("INPUT_SPY_SPELLS"),
            Command::Spell { .. } => Verdict::Miss("spell on an object: the right press's", Button),
            &Command::MoveTo {
                set_angle,
                angle,
                orders,
                queued,
                form,
                width,
                disembark,
                ..
            } => {
                if is_hand_move(heads[0]) {
                    // Since item 4318 the minimap's move, the attack-move
                    // and the right drag are minted from a hand-made
                    // selection (§30.3).
                    Verdict::Shown("INPUT_HAND_MOVES")
                } else if set_angle != 0 && (set_angle != 1 || !of_find_angle(angle)) {
                    // Since item 4295 the right drag's facing is the
                    // layer's (§34): `set_angle` 1 with an angle
                    // `find_angle` gives is of its form.
                    Verdict::Miss(
                        "move_to set_angle: an angle find_angle does not give",
                        Button,
                    )
                } else if !QUEUES.contains(&i32::from(queued)) {
                    Verdict::Miss("queued: a value no issuer writes", Button)
                } else if orders == ATTACK_TO {
                    // Since item 4297 the attack-move is the layer's
                    // (§35): no facing, −1/−1.
                    if (set_angle, angle, form, width, disembark) == (0, 0, -1, -1, 0) {
                        Verdict::Form
                    } else {
                        Verdict::Miss(
                            "move_to orders 2: a field ctrl's issuers do not write",
                            Button,
                        )
                    }
                } else if orders != 1 {
                    Verdict::Miss("move_to orders: an order no arm of ours issues", Button)
                } else if is_main_move(heads[0]) {
                    // Since item 4318 the main view's move is minted from
                    // a hand-made selection and a camera that reaches its
                    // point (§30.3).
                    Verdict::Shown("INPUT_MAIN_MOVES")
                } else if disembark == 0 && matches!((form, width), (0, 50) | (9, 50) | (-1, -1)) {
                    Verdict::Form
                } else {
                    Verdict::Miss("move_to: a formation the layer does not write", Button)
                }
            }
            // Since item 4318 each is minted from a hand-made selection
            // and a right press on its object (§30.3).
            c if is_hand_object_order(c) => Verdict::Shown("INPUT_HAND_OBJECT_ORDERS"),
            Command::Attack { .. }
            | Command::Guard { .. }
            | Command::Gather { .. }
            | Command::SwarmAround { .. } => {
                Verdict::Miss("queued: a value no issuer writes", Button)
            }
            // Since item 4304 the press's point beside the release's is
            // the layer's too (§38): `(x2, y2)` is the drag's press.
            &Command::Build { build, queued, .. } => {
                if !QUEUES.contains(&queued) {
                    Verdict::Miss("queued: a value no issuer writes", Button)
                } else if !BUILD_KEYS.iter().any(|k| k.1 == build)
                    && !roster.builds.contains(&build)
                {
                    Verdict::Miss("build: a type no key of ours binds", Button)
                } else {
                    // Since item 4318 each is minted from a hand-made
                    // selection and a click or a drag at a camera that
                    // reaches its points (§30.3).
                    Verdict::Shown("INPUT_HAND_PLACEMENTS")
                }
            }
            &Command::QueueUp { unit, num } => {
                if num != 1 {
                    Verdict::Miss("queue_up: a count past one", Button)
                } else if !TRAIN_KEYS.iter().any(|k| k.1 == unit)
                    && roster.trained_at(unit).is_empty()
                {
                    Verdict::Miss("queue_up: a type no key of ours binds", Button)
                } else {
                    Verdict::Shown("INPUT_ROSTER_QUEUES")
                }
            }
            // Since item 4301 a building's or one's own unit's gather point
            // is the layer's too (§11.4): actions 1 and 2 at a point, and
            // 3 naming `(captain, who)` of the issuer's slot.
            // Since item 4318 each is minted from a hand-made selection,
            // a press on the object or the ground (§30.3).
            c if is_hand_gather_point(c, who) => Verdict::Shown("INPUT_HAND_GATHER_POINTS"),
            Command::GatherPoint { add_to_end: 0, .. } => Verdict::Miss(
                "gather_point: a field the gather arm does not write",
                Button,
            ),
            Command::Disband { .. } => Verdict::Shown("INPUT_DISBANDS"),
            Command::Unitmask { .. } => Verdict::Shown("INPUT_UNITMASKS"),
            c if minted(c) => Verdict::Form,
            _ => Verdict::Miss("a kind the census does not read", Button),
        }
    }

    /// A package's issues (item 4302): each `group` with the orders behind
    /// it, and an order with no `group` before it on its own.
    fn issues(kept: &[Command]) -> Vec<Vec<Command>> {
        let mut out: Vec<Vec<Command>> = Vec::new();
        let mut open = false;
        for c in kept {
            match c {
                Command::Group { .. } => {
                    out.push(vec![c.clone()]);
                    open = true;
                }
                _ if open => out.last_mut().unwrap().push(c.clone()),
                _ => out.push(vec![c.clone()]),
            }
        }
        out
    }

    /// **The two profiles the recordings carry** (item 4289,
    /// `docs/CLIENT_INPUT.md` §26.1): the fresh one, every bottle capture's,
    /// and the 2017 sample's, whose `prefs` has `0x800000` set too. Of the
    /// sample's word only [`rondata::prefs::PREFS_BITS`] are known, since
    /// the order reads no other; the rest are the fresh profile's.
    const LEADER_PREFS: [(&str, rondata::prefs::Prefs); 2] = [
        ("fresh", rondata::prefs::Prefs::FRESH),
        (
            "sample",
            rondata::prefs::Prefs {
                prefs: rondata::prefs::DEFAULT_PREFS | 0x80_0000,
                ..rondata::prefs::Prefs::FRESH
            },
        ),
    ];

    /// Which of [`LEADER_PREFS`] the layer mints `c` from, byte for byte,
    /// on play `play` for the human `who`: only on frame 0, where
    /// `Game::run` issues it.
    fn leader_prefs(c: &Command, frame: i32, play: u8, who: u8) -> Option<&'static str> {
        LEADER_PREFS.iter().find_map(|(name, prefs)| {
            let layer = Input {
                prefs: *prefs,
                ..Input::new(play)
            };
            let ours = layer.leader_options(who);
            (frame == 0
                && ours == *c
                && rondata::commands::encode(&[ours])
                    == rondata::commands::encode(std::slice::from_ref(c)))
            .then_some(*name)
        })
    }

    /// The recording's human `who`, `console->who`: the active slot whose
    /// `play` the frame-0 package carries (`Slot::play`, the value packages
    /// carry). The bottle's 49 are `who` 0 on play 0; the 2017 sample's is
    /// `who` 3 on play 0 (its AIs `who` 0, 1, 2, 4 on plays 1 to 4).
    fn console_who(rec: &rondata::recgame::RecGame) -> u8 {
        let play = rec.packages[0].play as u8;
        let human: Vec<&rondata::recgame::Slot> = rec
            .slots
            .iter()
            .filter(|s| s.flags & 1 != 0 && s.play == play)
            .collect();
        assert_eq!(human.len(), 1, "one active slot on play {play}");
        human[0].who
    }

    /// **`INPUT_LEADER_OPTIONS`** (item 4289): of the `leader_options`
    /// orders the recordings on disk carry, those the layer mints byte for
    /// byte from one of [`LEADER_PREFS`]; and how many each profile mints.
    /// Seen red pinned (0, 0).
    const INPUT_LEADER_OPTIONS: (usize, usize) = (50, 50);
    const INPUT_LEADER_OPTIONS_BY_PREFS: &[(&str, usize)] = &[("fresh", 49), ("sample", 1)];

    /// Every recording's frame-0 `leader_options`, minted from the layer's
    /// prefs: the package whole, the seat its `play`.
    #[test]
    fn minted_leader_options_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let (mut minted, mut of) = (0, 0);
        let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let who = console_who(&rec);
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                for c in cmds
                    .iter()
                    .filter(|c| matches!(c, Command::LeaderOptions { .. }))
                {
                    of += 1;
                    let got = leader_prefs(c, p.frame, p.play as u8, who);
                    println!(
                        "LEADER {}: frame {} play {} {c:?} -> {got:?}",
                        f.file_name().unwrap().to_string_lossy(),
                        p.frame,
                        p.play
                    );
                    if let Some(name) = got {
                        assert_eq!(cmds.len(), 1, "the package is the order alone");
                        minted += 1;
                        *by.entry(name).or_default() += 1;
                    }
                }
            }
        }
        let by: Vec<(&str, usize)> = by.into_iter().collect();
        assert_eq!((minted, of), INPUT_LEADER_OPTIONS);
        assert_eq!(by, INPUT_LEADER_OPTIONS_BY_PREFS);
    }

    /// **`INPUT_WHOLE`** (item 4285, `docs/CLIENT_INPUT.md` §30): of the
    /// recordings on disk, those whose every order is [`Verdict::Shown`],
    /// of all of them. Every recording carries `leader_options`; since item
    /// 4289 the layer mints it from its prefs ([`INPUT_LEADER_OPTIONS`]),
    /// so the count was the old carried one, 42: the 38 files that carry
    /// nothing else, and the four whose other orders are all shown (a
    /// pause pair, two of chat lines, a toggle). Since item 4318 every
    /// form order is minted from a hand-made selection (§30.3): 50 of 50.
    /// Seen red pinned (0, 50).
    const INPUT_WHOLE: (usize, usize) = (50, 50);
    /// Every order on disk by verdict: (shown, of the layer's form but not
    /// minted from a scene, missed, all). A package's `group` takes its
    /// order's verdict.
    const INPUT_WHOLE_ORDERS: (usize, usize, usize, usize) = (2429, 0, 0, 2429);
    /// The missed orders by arm, most first, and who reaches each, the
    /// package's `group` counted with its order. Empty since item 4304
    /// (§38), the dragged placement's ten the last.
    const INPUT_WHOLE_MISSES: &[(&str, Reach, usize)] = &[];

    /// **A person's whole game, by recording** (item 4285): each recording
    /// on disk, its every order given its package's [`Verdict`]; the
    /// recordings whose orders are all shown, and the misses by arm. Each
    /// shown pin is held to the disk: its recorded packages are the census's
    /// count of packages it names, and it mints all of them.
    #[test]
    fn input_whole_recordings_on_disk() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let roster = install_roster().unwrap_or_default();
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let mut whole = 0;
        let (mut shown, mut form, mut missed, mut all) = (0, 0, 0, 0);
        let mut by_pin: std::collections::BTreeMap<&str, usize> = Default::default();
        let mut arms: std::collections::BTreeMap<(&str, Reach), usize> = Default::default();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let who = console_who(&rec);
            let mut pauser = Input::new(0);
            let (mut s, mut fo, mut m) = (0, 0, 0);
            let mut its: std::collections::BTreeMap<&str, usize> = Default::default();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                if kept.is_empty() {
                    continue;
                }
                let n = kept.len();
                match census_verdict(&kept, p.frame, p.play as u8, who, &mut pauser, &v, &roster) {
                    Verdict::Shown(pin) => {
                        s += n;
                        *by_pin.entry(pin).or_default() += 1;
                    }
                    Verdict::Form => fo += n,
                    Verdict::Miss(arm, reach) => {
                        m += n;
                        *arms.entry((arm, reach)).or_default() += n;
                        *its.entry(arm).or_default() += n;
                    }
                }
            }
            let name = f.file_name().unwrap().to_string_lossy();
            println!(
                "WHOLE {name}: {s} shown, {fo} form, {m} missed of {}; {its:?}",
                s + fo + m
            );
            whole += usize::from(fo == 0 && m == 0);
            (shown, form, missed) = (shown + s, form + fo, missed + m);
            all += s + fo + m;
        }
        let mut misses: Vec<(&str, Reach, usize)> =
            arms.into_iter().map(|((a, r), n)| (a, r, n)).collect();
        misses.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(b.0)));
        println!(
            "WHOLE {whole} of {}; orders {shown} shown, {form} form, {missed} missed of {all}",
            files.len()
        );
        println!("WHOLE PINS {by_pin:?}");
        println!("WHOLE MISSES {misses:?}");
        for (pin, (minted, of)) in [
            ("INPUT_UNQUEUES", INPUT_UNQUEUES),
            ("INPUT_CITY_GATHERS", INPUT_CITY_GATHERS),
            ("INPUT_TRADED", INPUT_TRADED),
            ("INPUT_CHEATED", INPUT_CHEATED),
            ("INPUT_HOTKEYS", INPUT_HOTKEYS),
            ("INPUT_GARRISONS", INPUT_GARRISONS),
            ("INPUT_RENAMES", INPUT_RENAMES),
            ("INPUT_BUILDMASKS", INPUT_BUILDMASKS),
            ("INPUT_COME_OUTS", INPUT_COME_OUTS),
            ("INPUT_STANCES", INPUT_STANCES),
            ("INPUT_TOGGLES", INPUT_TOGGLES),
            ("INPUT_SPELLS", INPUT_SPELLS),
            ("INPUT_SPY_SPELLS", INPUT_SPY_SPELLS),
            ("INPUT_DISBANDS", INPUT_DISBANDS),
            ("INPUT_UNITMASKS", INPUT_UNITMASKS),
            ("INPUT_LEADER_OPTIONS", INPUT_LEADER_OPTIONS),
            ("INPUT_ROSTER_QUEUES", INPUT_ROSTER_QUEUES),
            ("INPUT_TURNS", INPUT_TURNS),
            ("INPUT_MAIN_MOVES", INPUT_MAIN_MOVES),
            ("INPUT_HAND_GATHER_POINTS", INPUT_HAND_GATHER_POINTS),
            ("INPUT_HAND_MOVES", INPUT_HAND_MOVES),
            ("INPUT_HAND_OBJECT_ORDERS", INPUT_HAND_OBJECT_ORDERS),
            ("INPUT_HAND_PLACEMENTS", INPUT_HAND_PLACEMENTS),
        ] {
            assert_eq!(minted, of, "{pin} mints every package it reads");
            assert_eq!(
                by_pin.get(pin).copied().unwrap_or(0),
                of,
                "{pin} against the census"
            );
        }
        assert_eq!((whole, files.len()), INPUT_WHOLE);
        assert_eq!((shown, form, missed, all), INPUT_WHOLE_ORDERS);
        assert_eq!(misses, INPUT_WHOLE_MISSES);
    }

    /// The kind of one form package's head, as §30.3's census of the form
    /// orders splits it (item 4318).
    fn form_kind(head: &Command) -> &'static str {
        match *head {
            Command::MoveTo {
                orders: 1,
                form: -1,
                ..
            } => "move_to minimap",
            Command::MoveTo { orders, .. } if orders == ATTACK_TO => "attack_to",
            Command::MoveTo { set_angle: 1, .. } => "move_to faced",
            Command::MoveTo { .. } => "move_to main",
            Command::Build { x, y, x2, y2, .. } if (x, y) == (x2, y2) => "build click",
            Command::Build { .. } => "build drag",
            Command::GatherPoint { action: 0, .. } => "gather_point 0",
            Command::GatherPoint { action: 1, .. } => "gather_point 1",
            Command::GatherPoint { action: 2, .. } => "gather_point 2",
            Command::GatherPoint { .. } => "gather_point 3",
            Command::Attack { .. } => "attack",
            Command::Guard { .. } => "guard",
            Command::Gather { .. } => "gather",
            Command::SwarmAround { orders, .. } if orders == BUILD_AT => "swarm build_at",
            Command::SwarmAround { .. } => "swarm repair",
            _ => "other",
        }
    }

    /// A camera at which a main-view press reaches `p`: the pinned camera
    /// moved onto `p` and nudged by eighths of a unit, the pixel `p`
    /// projects to and [`ground_at`] there `p` (item 4318).
    fn camera_reaching(
        scene: &Scene,
        terrain: &TerrainScene,
        p: Pos,
    ) -> Option<(render::Camera, (i32, i32))> {
        let c0 = crate::pinned_camera();
        let at = |lx: f32, ly: f32| {
            let mut c = c0;
            (c.loc_x, c.loc_y) = (lx, ly);
            let v = view(&c, scene, terrain);
            let px = v.pixel(p.x, p.y, v.ground_z(p.x, p.y));
            (c, px, ground_at(&v, px.0, px.1))
        };
        for k in 0..64 {
            let (mut lx, mut ly) = (
                p.x as f32 + (k % 8) as f32 / 8.0,
                p.y as f32 + (k / 8) as f32 / 8.0,
            );
            // The press's point sits a few units off the projected one:
            // move the camera by that offset, twice at most.
            for _ in 0..3 {
                let (c, px, got) = at(lx, ly);
                match got {
                    Some(g) if g == p => return Some((c, px)),
                    Some(g) => (lx, ly) = (lx - (g.x - p.x) as f32, ly - (g.y - p.y) as f32),
                    None => break,
                }
            }
        }
        None
    }

    /// **A selection made by hand** (item 4318, §30.3): the recorded
    /// group's units, `who`'s `objects`, laid out on a grid from `at`,
    /// each run of ascending objects one type, so that the box's sort by
    /// type and then object (§7.1) gives the recorded order back. Every
    /// type is a soldier's, past the civilian rule. `form` and `width` are
    /// each member's, so [`View::formation`] gives them back.
    fn hand_units(
        who: u8,
        objects: &[i16],
        form: i8,
        width: i8,
        at: Pos,
    ) -> Vec<sim::observe::UnitScene> {
        let mut run = 0;
        objects
            .iter()
            .enumerate()
            .map(|(k, &o)| {
                if k > 0 && o < objects[k - 1] {
                    run += 1;
                }
                let mut u = unit(who, o, HAND_TYPE + run, 0, form, width);
                u.pos = Pos {
                    x: at.x + (k % 12) as i32 * HAND_SPACING,
                    y: at.y + (k / 12) as i32 * HAND_SPACING,
                };
                u
            })
            .collect()
    }

    /// The first type [`hand_units`] gives (`0x60`): no worker, merchant
    /// or fleet type lies at or past it below `0x13d`, the fishermen.
    const HAND_TYPE: i32 = 0x60;
    /// The grid's step, in world units: at the pinned zoom about 45 px,
    /// past [`PICK_RADIUS`].
    const HAND_SPACING: i32 = 300;
    /// Where the hand's units stand from the order's point: off the
    /// screen of the camera that presses it.
    const HAND_AWAY: i32 = 50_000;

    /// The camera the hand selects at: the pinned one, looking at `at`.
    fn camera_at(at: Pos) -> render::Camera {
        let mut c = crate::pinned_camera();
        (c.loc_x, c.loc_y) = (at.x as f32, at.y as f32);
        c
    }

    /// **The hand's events** (item 4318): `who`'s `objects` selected by
    /// a press on the one, or by a box over them all, at a camera on the
    /// grid, each member found in `scene`; true when the layer's selection
    /// is the recorded group, in its order.
    fn select_by_hand(
        input: &mut Input,
        frame: i32,
        scene: &Scene,
        terrain: &TerrainScene,
        who: u8,
        objects: &[i16],
    ) -> bool {
        let members: Vec<&sim::observe::UnitScene> = objects
            .iter()
            .filter_map(|&o| scene.units.iter().find(|u| u.id == ObjId { who, o }))
            .collect();
        let buildings: Vec<&sim::observe::BuildingScene> = objects
            .iter()
            .filter_map(|&o| scene.buildings.iter().find(|b| b.id == ObjId { who, o }))
            .collect();
        let first = members
            .first()
            .map(|u| (u.pos, u.z))
            .or_else(|| buildings.first().map(|b| (b.pos, b.z)));
        let Some((at, _)) = first else {
            return objects.is_empty();
        };
        let c = camera_at(at);
        let v = view(&c, scene, terrain);
        let pixels: Vec<(i32, i32)> = members
            .iter()
            .map(|u| v.pixel(u.pos.x, u.pos.y, u.z))
            .chain(buildings.iter().map(|b| v.pixel(b.pos.x, b.pos.y, b.z)))
            .collect();
        if pixels.len() == 1 {
            let (x, y) = pixels[0];
            assert_eq!(input.event(frame, Event::Press { x, y }, &v), None);
        } else {
            let x0 = pixels.iter().map(|p| p.0).min().unwrap();
            let x1 = pixels.iter().map(|p| p.0).max().unwrap();
            let y0 = pixels.iter().map(|p| p.1).min().unwrap();
            let y1 = pixels.iter().map(|p| p.1).max().unwrap();
            assert_eq!(input.event(frame, Event::Drag { x0, y0, x1, y1 }, &v), None);
        }
        input.selection
            == objects
                .iter()
                .map(|&o| ObjId { who, o })
                .collect::<Vec<_>>()
    }

    /// The modifiers a dispatch's queue is held with (§33.1): shift for
    /// `QUEUE_LAST`, shift and alt for `QUEUE_FIRST`.
    fn dispatch_mods(queued: i32) -> Mods {
        Mods {
            shift: queued != QUEUE_NEW,
            alt: queued == QUEUE_FIRST,
            ctrl: false,
        }
    }

    /// One recorded package of [`recorded_issues`]: `(frame, kept,
    /// who, objects, before)`.
    type Issue = (i32, Vec<Command>, u8, Vec<i16>, Option<Group>);

    /// The recorded packages the census reads, by recording: each one's
    /// frame, its kept orders, and the selection behind its `group` with
    /// the slot's last group before it ([`behind`]).
    fn recorded_issues(rec: &rondata::recgame::RecGame) -> Vec<Issue> {
        let mut last = LastSent::new();
        let mut out = Vec::new();
        for p in &rec.packages {
            let Ok(cmds) = rondata::commands::decode(&p.data) else {
                continue;
            };
            let kept: Vec<Command> = cmds.into_iter().filter(rondata::input::is_input).collect();
            let (who, objects, before) = behind(&last, p.play, &kept);
            note_sent(&mut last, p.play, &kept);
            if !kept.is_empty() {
                out.push((p.frame, kept, who, objects, before));
            }
        }
        out
    }

    /// The one head of a package of one issue: its order behind the
    /// `group`, or `None` for two issues or none.
    fn one_head(kept: &[Command]) -> Option<&Command> {
        let heads: Vec<&Command> = kept
            .iter()
            .filter(|c| !matches!(c, Command::Group { .. }))
            .collect();
        (heads.len() == 1).then(|| heads[0])
    }

    /// Whether `c` is a main-view right press's `move_to` the layer
    /// writes (§7.1, §33.1): `orders` 1, no facing, a formation of the
    /// layer's, an issuer's queue.
    fn is_main_move(c: &Command) -> bool {
        matches!(*c, Command::MoveTo {
            orders: 1,
            set_angle: 0,
            angle: 0,
            disembark: 0,
            form,
            width,
            queued,
            ..
        } if matches!((form, width), (0, 50) | (9, 50)) && QUEUES.contains(&i32::from(queued)))
    }

    /// **`INPUT_MAIN_MOVES`** (item 4318, §30.3): of the recorded packages
    /// of one issue whose order is a main view's `move_to`, those the
    /// layer mints byte for byte from a person's events: the group
    /// selected by a press or a box ([`select_by_hand`]), the camera
    /// moved to one at which a press reaches the point
    /// ([`camera_reaching`]), and a right press there with the queue's
    /// modifiers.
    const INPUT_MAIN_MOVES: (usize, usize) = (168, 168);

    #[test]
    fn minted_main_moves_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let terrain = TerrainScene::default();
        let (mut minted, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for (frame, kept, who, objects, before) in recorded_issues(&rec) {
                let Some(&Command::MoveTo {
                    to_x,
                    to_y,
                    form,
                    width,
                    queued,
                    ..
                }) = one_head(&kept).filter(|c| is_main_move(c))
                else {
                    continue;
                };
                all += 1;
                let to = Pos { x: to_x, y: to_y };
                let away = Pos {
                    x: to.x + HAND_AWAY,
                    y: to.y + HAND_AWAY,
                };
                let scene = Scene {
                    units: hand_units(who, &objects, form, width, away),
                    ..Scene::default()
                };
                let mut input = Input::new(who);
                input.sent = sent_for(&before, &scene);
                let selected = select_by_hand(&mut input, frame, &scene, &terrain, who, &objects);
                let got = camera_reaching(&scene, &terrain, to).and_then(|(c, (x, y))| {
                    let v = view(&c, &scene, &terrain);
                    input.mods = dispatch_mods(i32::from(queued));
                    input.event(frame, Event::RightPress { x, y }, &v)
                });
                if selected && got.as_ref().map(|o| &o.2) == Some(&kept) {
                    minted += 1;
                } else {
                    println!("MAIN MOVE PARTS f{frame} selected {selected} {kept:?}: {got:?}");
                }
            }
        }
        println!("MAIN MOVES {minted} of {all}");
        assert_eq!((minted, all), INPUT_MAIN_MOVES);
    }

    /// Whether `c` is a building's gather point the layer writes (§11.2,
    /// §11.4): `add_to_end` 0, at a point for actions 0 to 2, and action
    /// 3 naming `(captain, who)` of the issuer's slot.
    fn is_hand_gather_point(c: &Command, who: u8) -> bool {
        match *c {
            Command::GatherPoint {
                action: 0..=2,
                add_to_end: 0,
                ..
            } => true,
            Command::GatherPoint {
                action: 3,
                y,
                add_to_end: 0,
                ..
            } => y == i32::from(who),
            _ => false,
        }
    }

    /// **`INPUT_HAND_GATHER_POINTS`** (item 4318, §30.3): of the recorded
    /// packages of one issue whose order is a building's gather point,
    /// those the layer mints byte for byte from a person's events: the
    /// group's buildings selected by a press ([`select_by_hand`]), then a
    /// right press on the ground at a camera that reaches the point
    /// (action 0), on a building standing at the point, the issuer's or
    /// an enemy's (1, 2), or on one of the issuer's units whose captain is
    /// the recorded `x` (3).
    const INPUT_HAND_GATHER_POINTS: (usize, usize) = (171, 171);

    #[test]
    fn minted_gather_points_by_hand() {
        let files = recordings_on_disk();
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let template = r.scene(None).buildings[0];
        drop(r);
        let terrain = TerrainScene::default();
        let (mut minted, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let me = console_who(&rec);
            for (frame, kept, who, objects, before) in recorded_issues(&rec) {
                let Some(&Command::GatherPoint { x, y, action, .. }) =
                    one_head(&kept).filter(|c| is_hand_gather_point(c, me))
                else {
                    continue;
                };
                all += 1;
                let point = Pos { x, y };
                let away = Pos {
                    x: x.rem_euclid(30_000) + HAND_AWAY,
                    y: y.rem_euclid(30_000) + HAND_AWAY,
                };
                let enemy_slot = (who + 1) % 5;
                let mut scene = Scene {
                    buildings: objects
                        .iter()
                        .enumerate()
                        .map(|(k, &o)| {
                            let mut b = template;
                            (b.id, b.owner, b.trains, b.seen) = (ObjId { who, o }, who, true, true);
                            // Each run of ascending objects one type, as
                            // [`hand_units`] does for units.
                            let run = objects[..=k].windows(2).filter(|w| w[1] < w[0]).count();
                            b.ty = Some(run);
                            b.pos = Pos {
                                x: away.x + k as i32 * HAND_SPACING,
                                y: away.y,
                            };
                            b
                        })
                        .collect(),
                    leaders: vec![sim::observe::LeaderScene {
                        who,
                        enemies: vec![enemy_slot],
                        ..leader_scene(who)
                    }],
                    ..Scene::default()
                };
                let target = match action {
                    0 => None,
                    3 => {
                        let mut u = unit(who, HAND_TARGET, 0x36, 0, 0, 0);
                        (u.captain, u.pos) = (x as i16, Pos { x: 0, y: 0 });
                        let at = (u.pos, u.z);
                        scene.units.push(u);
                        Some(at)
                    }
                    _ => {
                        let mut b = template;
                        let owner = if action == 2 { enemy_slot } else { who };
                        b.id = ObjId {
                            who: owner,
                            o: HAND_TARGET,
                        };
                        (b.owner, b.seen, b.trains, b.pos) = (owner, true, false, point);
                        scene.buildings.push(b);
                        Some((b.pos, b.z))
                    }
                };
                let mut input = Input::new(who);
                input.sent = sent_for(&before, &scene);
                let selected = select_by_hand(&mut input, frame, &scene, &terrain, who, &objects);
                let press = match target {
                    None => camera_reaching(&scene, &terrain, point),
                    Some((at, z)) => {
                        let c = camera_at(at);
                        let v = view(&c, &scene, &terrain);
                        Some((c, v.pixel(at.x, at.y, z)))
                    }
                };
                let got = press.and_then(|(c, (px, py))| {
                    let v = view(&c, &scene, &terrain);
                    input.event(frame, Event::RightPress { x: px, y: py }, &v)
                });
                if selected && got.as_ref().map(|o| &o.2) == Some(&kept) {
                    minted += 1;
                } else {
                    println!("HAND GP PARTS f{frame} selected {selected} {kept:?}: {got:?}");
                }
            }
        }
        println!("HAND GATHER POINTS {minted} of {all}");
        assert_eq!((minted, all), INPUT_HAND_GATHER_POINTS);
    }

    /// The object a hand-made scene's target is: past every recorded
    /// object of the census.
    const HAND_TARGET: i16 = 30_000;

    /// Whether `c` is a `move_to` the layer writes off the main view's
    /// plain press (item 4318): the minimap's, −1/−1 (§8); the
    /// attack-move, `ATTACK_TO` with no facing and −1/−1 (§35); or the
    /// right drag's, `set_angle` 1 with an angle of `find_angle`'s image and
    /// the press's formation (§34). Each with an issuer's queue.
    fn is_hand_move(c: &Command) -> bool {
        let &Command::MoveTo {
            set_angle,
            angle,
            orders,
            queued,
            form,
            width,
            disembark,
            ..
        } = c
        else {
            return false;
        };
        QUEUES.contains(&i32::from(queued))
            && disembark == 0
            && match (orders, set_angle) {
                (1, 0) => (angle, form, width) == (0, -1, -1),
                (1, 1) => of_find_angle(angle) && matches!((form, width), (0, 50) | (9, 50)),
                (o, 0) if o == ATTACK_TO => (angle, form, width) == (0, -1, -1),
                _ => false,
            }
    }

    /// The modifiers the minimap's queue is held with (§33.1): shift for
    /// `QUEUE_LAST`, alt for `QUEUE_FIRST`.
    fn map_mods(queued: i32) -> Mods {
        Mods {
            shift: queued == QUEUE_LAST,
            alt: queued == QUEUE_FIRST,
            ctrl: false,
        }
    }

    /// **A right drag's release** (item 4318): a pixel past
    /// [`right_dragged`] from the press at `(px, py)`, whose ground point
    /// `find_angle` takes from `at`'s to `angle`. Walked along the angle's
    /// own direction on the ground, each step's pixel and its eight
    /// neighbours, out to the screen's edge.
    fn release_for(v: &View, at: Pos, (px, py): (i32, i32), angle: i32) -> Option<(i32, i32)> {
        let th = f64::from(angle as u32) * std::f64::consts::TAU / 4_294_967_296.0;
        // `Angle(0)` is north, y decreasing; a quarter turn is east.
        let (dx, dy) = (th.sin(), -th.cos());
        let (w, h) = (v.screen.scaled_xs, 1080);
        for k in 1..4000 {
            let r = f64::from(k) * 3.0;
            let (wx, wy) = (
                (f64::from(at.x) + r * dx).round() as i32,
                (f64::from(at.y) + r * dy).round() as i32,
            );
            let (cx, cy) = v.pixel(wx, wy, v.ground_z(wx, wy));
            if !(0..w).contains(&cx) || !(0..h).contains(&cy) {
                return None;
            }
            for (ox, oy) in [
                (0, 0),
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let (x, y) = (cx + ox, cy + oy);
                if !right_dragged((px, py), (x, y)) {
                    continue;
                }
                if let Some(to) = ground_at(v, x, y)
                    && sim::movement::find_angle(to.x - at.x, to.y - at.y).0 == angle
                {
                    return Some((x, y));
                }
            }
        }
        None
    }

    /// **`INPUT_HAND_MOVES`** (item 4318, §30.3): of the recorded
    /// packages of one issue whose order is a minimap's `move_to`, an
    /// attack-move or a right drag's ([`is_hand_move`]), those the layer
    /// mints byte for byte from a person's events on a hand-made
    /// selection ([`select_by_hand`]): a minimap press at the point with
    /// its queue's modifiers; ctrl on a main-view press at a camera that
    /// reaches the point, or on the minimap for `QUEUE_FIRST`, which the
    /// main view's alt turns into a move; a right drag from a press that
    /// reaches the point to a release [`release_for`] finds.
    const INPUT_HAND_MOVES: (usize, usize) = (222, 222);

    #[test]
    fn minted_hand_moves_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let terrain = TerrainScene {
            width: 256,
            height: 256,
            ..TerrainScene::default()
        };
        let (mut minted, mut all) = (0, 0);
        let mut by: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for (frame, kept, who, objects, before) in recorded_issues(&rec) {
                let Some(
                    head @ &Command::MoveTo {
                        to_x,
                        to_y,
                        angle,
                        form,
                        width,
                        queued,
                        ..
                    },
                ) = one_head(&kept).filter(|c| is_hand_move(c))
                else {
                    continue;
                };
                all += 1;
                let kind = form_kind(head);
                let to = Pos { x: to_x, y: to_y };
                let away = Pos {
                    x: to.x + HAND_AWAY,
                    y: to.y + HAND_AWAY,
                };
                let (uf, uw) = if form == -1 { (0, 50) } else { (form, width) };
                let scene = Scene {
                    units: hand_units(who, &objects, uf, uw, away),
                    ..Scene::default()
                };
                let mut input = Input::new(who);
                input.sent = sent_for(&before, &scene);
                let selected = select_by_hand(&mut input, frame, &scene, &terrain, who, &objects);
                let queued = i32::from(queued);
                let v0 = view(&crate::pinned_camera(), &scene, &terrain);
                let got = match kind {
                    "move_to minimap" => {
                        input.mods = map_mods(queued);
                        input.event(frame, Event::map_right_click(to.x, to.y), &v0)
                    }
                    "attack_to" if queued == QUEUE_FIRST => {
                        input.mods = Mods {
                            ctrl: true,
                            ..map_mods(queued)
                        };
                        input.event(frame, Event::map_right_click(to.x, to.y), &v0)
                    }
                    "attack_to" => camera_reaching(&scene, &terrain, to).and_then(|(c, (x, y))| {
                        let v = view(&c, &scene, &terrain);
                        input.mods = Mods {
                            ctrl: true,
                            ..dispatch_mods(queued)
                        };
                        input.event(frame, Event::RightPress { x, y }, &v)
                    }),
                    _ => camera_reaching(&scene, &terrain, to).and_then(|(c, (x0, y0))| {
                        let v = view(&c, &scene, &terrain);
                        let (x1, y1) = release_for(&v, to, (x0, y0), angle)?;
                        input.mods = map_mods(queued);
                        input.event(frame, Event::RightDrag { x0, y0, x1, y1 }, &v)
                    }),
                };
                let e = by.entry(kind).or_default();
                e.1 += 1;
                if selected && got.as_ref().map(|o| &o.2) == Some(&kept) {
                    minted += 1;
                    e.0 += 1;
                } else {
                    println!(
                        "HAND MOVE PARTS {kind} f{frame} selected {selected} {kept:?}: {got:?}"
                    );
                }
            }
        }
        println!("HAND MOVES {minted} of {all}; {by:?}");
        assert_eq!((minted, all), INPUT_HAND_MOVES);
    }

    /// Whether `c` is an order on an object the right press's dispatch
    /// writes (§6, §10): `attack` with `ignore` 0, `guard`, `gather`, and
    /// `swarm_around` to build or repair, each with an issuer's queue.
    fn is_hand_object_order(c: &Command) -> bool {
        match *c {
            Command::Attack {
                ignore: 0, queued, ..
            }
            | Command::Guard { queued, .. }
            | Command::Gather { queued, .. } => QUEUES.contains(&queued),
            Command::SwarmAround { queued, orders, .. } => {
                QUEUES.contains(&queued) && (orders == BUILD_AT || orders == REPAIR)
            }
            _ => false,
        }
    }

    /// **`INPUT_HAND_OBJECT_ORDERS`** (item 4318, §30.3): of the recorded
    /// packages of one issue whose order is on an object
    /// ([`is_hand_object_order`]), those the layer mints byte for byte from
    /// a person's events: a hand-made selection ([`select_by_hand`]), then
    /// a right press on the object the order names, with the queue's
    /// modifiers. The object stands where the press names it: another
    /// slot's unit to attack, one of the issuer's units to guard, one of
    /// its buildings with room to gather at, unfinished to build, damaged
    /// to repair.
    const INPUT_HAND_OBJECT_ORDERS: (usize, usize) = (129, 129);

    #[test]
    fn minted_object_orders_by_hand() {
        let files = recordings_on_disk();
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let template = r.scene(None).buildings[0];
        drop(r);
        let terrain = TerrainScene::default();
        let (mut minted, mut all) = (0, 0);
        let mut by: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for (frame, kept, who, objects, before) in recorded_issues(&rec) {
                let Some(head) = one_head(&kept).filter(|c| is_hand_object_order(c)) else {
                    continue;
                };
                all += 1;
                let kind = form_kind(head);
                let at = Pos {
                    x: 10_000,
                    y: 10_000,
                };
                let away = Pos {
                    x: at.x + HAND_AWAY,
                    y: at.y + HAND_AWAY,
                };
                let mut scene = Scene {
                    units: hand_units(who, &objects, 0, 50, away),
                    ..Scene::default()
                };
                let building = |o: i32, active: bool| {
                    let mut b = template;
                    (b.id, b.owner, b.pos, b.seen) = (ObjId { who, o: o as i16 }, who, at, true);
                    (b.active, b.gather) = (active, None);
                    b.health = b.hits;
                    b
                };
                let (queued, z) = match *head {
                    Command::Attack {
                        ox, whom, queued, ..
                    }
                    | Command::Guard { ox, whom, queued } => {
                        let mut u = unit(whom as u8, ox as i16, HAND_TYPE, 0, 0, 50);
                        u.pos = at;
                        let z = u.z;
                        scene.units.push(u);
                        (queued, z)
                    }
                    Command::Gather { ox, queued } => {
                        let mut b = building(ox, true);
                        b.gather = Some((0, Some(5)));
                        scene.buildings.push(b);
                        (queued, b.z)
                    }
                    Command::SwarmAround {
                        ox, queued, orders, ..
                    } => {
                        let mut b = building(ox, orders != BUILD_AT);
                        if orders == REPAIR {
                            b.health = b.hits - 1;
                        }
                        scene.buildings.push(b);
                        (queued, b.z)
                    }
                    _ => unreachable!("an order on an object"),
                };
                let mut input = Input::new(who);
                input.sent = sent_for(&before, &scene);
                let selected = select_by_hand(&mut input, frame, &scene, &terrain, who, &objects);
                let c = camera_at(at);
                let v = view(&c, &scene, &terrain);
                let (x, y) = v.pixel(at.x, at.y, z);
                input.mods = dispatch_mods(queued);
                let got = input.event(frame, Event::RightPress { x, y }, &v);
                let e = by.entry(kind).or_default();
                e.1 += 1;
                if selected && got.as_ref().map(|o| &o.2) == Some(&kept) {
                    minted += 1;
                    e.0 += 1;
                } else {
                    println!(
                        "HAND OBJECT PARTS {kind} f{frame} selected {selected} {kept:?}: {got:?}"
                    );
                }
            }
        }
        println!("HAND OBJECT ORDERS {minted} of {all}; {by:?}");
        assert_eq!((minted, all), INPUT_HAND_OBJECT_ORDERS);
    }

    /// A camera at which main-view presses reach every one of `points`:
    /// [`camera_reaching`]'s search on the first, from 32 by 32 starting
    /// fractions, until the others' pixels give them back too.
    fn camera_reaching_all(
        scene: &Scene,
        terrain: &TerrainScene,
        points: &[Pos],
    ) -> Option<(render::Camera, Vec<(i32, i32)>)> {
        for k in HAND_ZOOMS {
            let zoom = k as f32 / 20.0;
            let mut c0 = crate::pinned_camera();
            c0.zoom_distance *= zoom;
            c0.parallel_distance *= zoom;
            if let Some(found) = reaching_all_at(c0, scene, terrain, points) {
                return Some(found);
            }
        }
        None
    }

    /// The zooms [`camera_reaching_all`] tries, in twentieths of the
    /// pinned camera's distance: the pinned one, then from a fifth to
    /// twice it.
    const HAND_ZOOMS: [i32; 38] = {
        let mut z = [20; 38];
        let mut k = 1;
        while k < 38 {
            z[k] = 3 + k as i32;
            k += 1;
        }
        z
    };

    /// [`camera_reaching_all`] at one zoom.
    fn reaching_all_at(
        c0: render::Camera,
        scene: &Scene,
        terrain: &TerrainScene,
        points: &[Pos],
    ) -> Option<(render::Camera, Vec<(i32, i32)>)> {
        let p = points[0];
        for k in 0..1024 {
            let (mut lx, mut ly) = (
                p.x as f32 + (k % 32) as f32 / 32.0,
                p.y as f32 + (k / 32) as f32 / 32.0,
            );
            for _ in 0..3 {
                let mut c = c0;
                (c.loc_x, c.loc_y) = (lx, ly);
                let v = view(&c, scene, terrain);
                let px = v.pixel(p.x, p.y, v.ground_z(p.x, p.y));
                match ground_at(&v, px.0, px.1) {
                    Some(g) if g == p => {
                        let pixels: Vec<(i32, i32)> = points
                            .iter()
                            .map(|q| v.pixel(q.x, q.y, v.ground_z(q.x, q.y)))
                            .collect();
                        if points
                            .iter()
                            .zip(&pixels)
                            .all(|(q, px)| ground_at(&v, px.0, px.1) == Some(*q))
                        {
                            return Some((c, pixels));
                        }
                        break;
                    }
                    Some(g) => (lx, ly) = (lx - (g.x - p.x) as f32, ly - (g.y - p.y) as f32),
                    None => break,
                }
            }
        }
        None
    }

    /// The modifiers a placement's queue is held with (§33.1): shift for
    /// `QUEUE_LAST`, alt for `QUEUE_FIRST`, as `placed_queue` reads them.
    fn placement_mods(queued: i32) -> Mods {
        map_mods(queued)
    }

    /// **`INPUT_HAND_PLACEMENTS`** (item 4318, §30.3): of the recorded
    /// packages of one issue whose order is a `build` the census calls the
    /// layer's form, those the layer mints byte for byte from a person's
    /// events: a hand-made selection ([`select_by_hand`]), the type armed
    /// (`Event::Place`, the roster's build page or a key), then at a camera
    /// that reaches both points ([`camera_reaching_all`]) a click where
    /// `(x2, y2)` is `(x, y)`, and otherwise a release away from the press,
    /// which the pick takes whether or not it passes the slop (§38.2),
    /// with the queue's modifiers.
    const INPUT_HAND_PLACEMENTS: (usize, usize) = (31, 31);

    #[test]
    fn minted_placements_by_hand() {
        let files = recordings_on_disk();
        let Some(roster) = install_roster() else {
            println!("skipping: no install");
            return;
        };
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let terrain = TerrainScene::default();
        let (mut minted, mut all) = (0, 0);
        let mut by: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for (frame, kept, who, objects, before) in recorded_issues(&rec) {
                let Some(
                    head @ &Command::Build {
                        x,
                        y,
                        x2,
                        y2,
                        build,
                        queued,
                    },
                ) = one_head(&kept)
                else {
                    continue;
                };
                if !QUEUES.contains(&queued)
                    || !(BUILD_KEYS.iter().any(|k| k.1 == build) || roster.builds.contains(&build))
                {
                    continue;
                }
                all += 1;
                let kind = form_kind(head);
                let (at, from) = (Pos { x, y }, Pos { x: x2, y: y2 });
                let away = Pos {
                    x: at.x + HAND_AWAY,
                    y: at.y + HAND_AWAY,
                };
                let scene = Scene {
                    units: hand_units(who, &objects, 0, 50, away),
                    ..Scene::default()
                };
                let mut input = Input::new(who);
                input.sent = sent_for(&before, &scene);
                let selected = select_by_hand(&mut input, frame, &scene, &terrain, who, &objects);
                input.mods = placement_mods(queued);
                let v0 = view(&crate::pinned_camera(), &scene, &terrain);
                assert_eq!(input.event(frame, Event::Place(build), &v0), None);
                let got = camera_reaching_all(&scene, &terrain, &[at, from]).and_then(|(c, px)| {
                    let v = view(&c, &scene, &terrain);
                    let ((x1, y1), (x0, y0)) = (px[0], px[1]);
                    if at == from {
                        input.event(frame, Event::Press { x: x1, y: y1 }, &v)
                    } else {
                        input.event(frame, Event::Drag { x0, y0, x1, y1 }, &v)
                    }
                });
                let e = by.entry(kind).or_default();
                e.1 += 1;
                if selected && got.as_ref().map(|o| &o.2) == Some(&kept) {
                    minted += 1;
                    e.0 += 1;
                } else {
                    println!(
                        "HAND PLACEMENT PARTS {kind} f{frame} selected {selected} {kept:?}: {got:?}"
                    );
                }
            }
        }
        println!("HAND PLACEMENTS {minted} of {all}; {by:?}");
        assert_eq!((minted, all), INPUT_HAND_PLACEMENTS);
    }

    /// **The minimap's gather point** (item 4302, §36.2): with buildings
    /// selected, a minimap press is the gather point at the map point,
    /// `action` 0, `add_to_end` with shift or ctrl and not alt; a
    /// selection holding a patrol's launcher mints nothing; off the map,
    /// nothing. Two presses in one turn are one package, the second
    /// `group` empty (§20).
    #[test]
    fn minted_a_minimap_gather_point_as_the_original() {
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let terrain = r.terrain();
        let mut b = r.scene(None).buildings[0];
        drop(r);
        let c = crate::pinned_camera();
        (b.id, b.owner, b.ty) = (ObjId { who: 0, o: 2000 }, 0, Some(0));
        let scene = Scene {
            buildings: vec![b],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let press = |mods: Mods, x: i32, y: i32, scene: &Scene| {
            let v = view(&c, scene, &terrain);
            let mut input = Input {
                selection: vec![b.id],
                building: true,
                mods,
                ..Input::new(0)
            };
            input
                .event(1, Event::map_right_click(x, y), &v)
                .map(|o| o.2)
        };
        let gp = |add_to_end: i32| Command::GatherPoint {
            x: 9574,
            y: 25876,
            action: 0,
            add_to_end,
        };
        let none = Mods::default();
        for (m, want) in [
            (none, gp(0)),
            (
                Mods {
                    shift: true,
                    ..none
                },
                gp(1),
            ),
            (Mods { ctrl: true, ..none }, gp(1)),
            (Mods { alt: true, ..none }, gp(0)),
        ] {
            let got = press(m, 9574, 25876, &scene).unwrap();
            assert_eq!(
                got[0],
                Command::Group {
                    who: 0,
                    objects: vec![2000]
                },
                "{m:?}"
            );
            assert_eq!(got[1], want, "{m:?}");
        }
        let (w, _) = v.map_extent();
        assert_eq!(press(none, w, 25876, &scene), None, "off the map");
        for t in PATROL_LAUNCHERS {
            let mut s = scene.clone();
            s.buildings[0].ty = Some(t);
            assert_eq!(press(none, 9574, 25876, &s), None, "a launcher {t}");
        }
        // Two presses in one turn: one package, the second group empty.
        let mut input = Input {
            selection: vec![b.id],
            building: true,
            ..Input::new(0)
        };
        let ev = Event::map_right_click(9574, 25876);
        let got = crate::hud::turn(&mut input, HUD_SIZE, 5, &[ev, ev], &v).unwrap();
        assert_eq!(
            got,
            (
                5,
                0,
                vec![
                    Command::Group {
                        who: 0,
                        objects: vec![2000]
                    },
                    gp(0),
                    Command::Group {
                        who: 0,
                        objects: vec![]
                    },
                    gp(0),
                ]
            )
        );
        assert_eq!(crate::hud::turn(&mut input, HUD_SIZE, 6, &[], &v), None);
    }

    /// **The minimap's press, the original's bytes** (item 5399,
    /// `docs/CLIENT_INPUT.md` §77.7, `docs/CLIENT_FIDELITY.md` F10): the
    /// 18 rows `tools/recomp/minimap_right.py` ran `WorldMap::on_right_up
    /// @008c7050` for on run1164's packet (frame 4528, slot 1's seat), each
    /// row's package after its size, hex. A plane (a Bomber, object 45,
    /// `0x130`) alone or ahead of a land unit (object 0, `0x4b`) is
    /// `patrol` whatever ctrl says; the land unit alone is the move, or
    /// the attack-move under ctrl. The queue is the minimap's on every row.
    const MINIMAP_RIGHT: [(&str, &str, &str); 18] = [
        ("plane", "none", "0001012d000aea8f00008b40000002"),
        ("plane", "shift", "0001012d000aea8f00008b40000001"),
        ("plane", "ctrl", "0001012d000aea8f00008b40000002"),
        ("plane", "alt", "0001012d000aea8f00008b40000000"),
        ("plane", "ctrl+alt", "0001012d000aea8f00008b40000000"),
        ("plane", "shift+ctrl", "0001012d000aea8f00008b40000001"),
        (
            "land",
            "none",
            "000101000007ea8f00008b40000000000000000000000102ffff00",
        ),
        (
            "land",
            "shift",
            "000101000007ea8f00008b40000000000000000000000101ffff00",
        ),
        (
            "land",
            "ctrl",
            "000101000007ea8f00008b40000000000000000000000202ffff00",
        ),
        (
            "land",
            "alt",
            "000101000007ea8f00008b40000000000000000000000100ffff00",
        ),
        (
            "land",
            "ctrl+alt",
            "000101000007ea8f00008b40000000000000000000000200ffff00",
        ),
        (
            "land",
            "shift+ctrl",
            "000101000007ea8f00008b40000000000000000000000201ffff00",
        ),
        ("mixed", "none", "0002012d0000000aea8f00008b40000002"),
        ("mixed", "shift", "0002012d0000000aea8f00008b40000001"),
        ("mixed", "ctrl", "0002012d0000000aea8f00008b40000002"),
        ("mixed", "alt", "0002012d0000000aea8f00008b40000000"),
        ("mixed", "ctrl+alt", "0002012d0000000aea8f00008b40000000"),
        ("mixed", "shift+ctrl", "0002012d0000000aea8f00008b40000001"),
    ];

    /// **The minimap's plane patrol** (item 5399, §77.7): ours mints each
    /// of [`MINIMAP_RIGHT`]'s rows byte for byte, from slot 1's seat at
    /// the packet's point (36842, 16523).
    #[test]
    fn minted_a_minimap_press_as_the_original_on_every_row() {
        let terrain = TerrainScene {
            width: 64,
            height: 64,
            ..TerrainScene::default()
        };
        let c = crate::pinned_camera();
        let mut plane = unit(1, 45, 0x130, 9000, 0, 50);
        plane.plane = true;
        let land = unit(1, 0, 0x4b, 4000, 0, 50);
        let scene = Scene {
            units: vec![plane, land],
            leaders: vec![leader_scene(0), leader_scene(1)],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let mut parted = Vec::new();
        for (case, keys, want) in MINIMAP_RIGHT {
            let selection = match case {
                "plane" => vec![ObjId { who: 1, o: 45 }],
                "land" => vec![ObjId { who: 1, o: 0 }],
                _ => vec![ObjId { who: 1, o: 45 }, ObjId { who: 1, o: 0 }],
            };
            let mods = Mods {
                shift: keys.contains("shift"),
                ctrl: keys.contains("ctrl"),
                alt: keys.contains("alt"),
            };
            let mut input = Input {
                selection,
                mods,
                ..Input::new(1)
            };
            let got = input
                .event(1, Event::map_right_click(36842, 16523), &v)
                .map(|o| rondata::commands::encode(&o.2))
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_default();
            if got != want {
                parted.push(format!("{case} {keys}: the original {want}, ours {got}"));
            }
        }
        assert!(
            parted.is_empty(),
            "{} of 18 rows part: {parted:#?}",
            parted.len()
        );
    }

    /// **The minimap's trader arm, the original's bytes** (item 5407,
    /// `docs/CLIENT_INPUT.md` §77.10, `docs/CLIENT_FIDELITY.md` F10): the
    /// 40 rows `tools/recomp/minimap_right.py --traders` ran
    /// `WorldMap::on_right_up@008c7050` for on run1164's packet (frame
    /// 4528, slot 1's seat, its Caravan 26 alone), `(case, keys, the
    /// release's point, the package after its size)`. A case is
    /// `<press>_<release>` (the tool's docstring); the original's own
    /// `find_building(VILLAGE)` ran at both points. An empty package is
    /// none issued: `verify_trade` refused.
    const MINIMAP_TRADER: [(&str, &str, (i32, i32), &str); 40] = [
        (
            "own_own",
            "none",
            (40800, 16992),
            "0001011a0011d007000001000000ffffffff0100000002000000",
        ),
        (
            "own_own",
            "shift",
            (40800, 16992),
            "0001011a0011d007000001000000ffffffff0100000001000000",
        ),
        (
            "own_own",
            "alt",
            (40800, 16992),
            "0001011a0011d007000001000000ffffffff0100000000000000",
        ),
        (
            "own_own",
            "ctrl",
            (40800, 16992),
            "0001011a0011d007000001000000ffffffff0100000002000000",
        ),
        (
            "near_near",
            "none",
            (41400, 16992),
            "0001011a0011d007000001000000ffffffff0100000002000000",
        ),
        (
            "near_near",
            "shift",
            (41400, 16992),
            "0001011a0011d007000001000000ffffffff0100000001000000",
        ),
        (
            "near_near",
            "alt",
            (41400, 16992),
            "0001011a0011d007000001000000ffffffff0100000000000000",
        ),
        (
            "near_near",
            "ctrl",
            (41400, 16992),
            "0001011a0011d007000001000000ffffffff0100000002000000",
        ),
        ("own_own2", "none", (35424, 11616), ""),
        ("own_own2", "shift", (35424, 11616), ""),
        ("own_own2", "alt", (35424, 11616), ""),
        ("own_own2", "ctrl", (35424, 11616), ""),
        ("own_enemy", "none", (6240, 30048), ""),
        ("own_enemy", "shift", (6240, 30048), ""),
        ("own_enemy", "alt", (6240, 30048), ""),
        ("own_enemy", "ctrl", (6240, 30048), ""),
        ("enemy_enemy", "none", (6240, 30048), ""),
        ("enemy_enemy", "shift", (6240, 30048), ""),
        ("enemy_enemy", "alt", (6240, 30048), ""),
        ("enemy_enemy", "ctrl", (6240, 30048), ""),
        (
            "own_ground",
            "none",
            (40800, 10080),
            "0001011a0011d007000001000000ffffffffffffffff02000000",
        ),
        (
            "own_ground",
            "shift",
            (40800, 10080),
            "0001011a0011d007000001000000ffffffffffffffff01000000",
        ),
        (
            "own_ground",
            "alt",
            (40800, 10080),
            "0001011a0011d007000001000000ffffffffffffffff00000000",
        ),
        (
            "own_ground",
            "ctrl",
            (40800, 10080),
            "0001011a0011d007000001000000ffffffffffffffff02000000",
        ),
        (
            "ground_own",
            "none",
            (40800, 16992),
            "0001011a0007609f00006042000000000000000000000102ffff00",
        ),
        (
            "ground_own",
            "shift",
            (40800, 16992),
            "0001011a0007609f00006042000000000000000000000101ffff00",
        ),
        (
            "ground_own",
            "alt",
            (40800, 16992),
            "0001011a0007609f00006042000000000000000000000100ffff00",
        ),
        (
            "ground_own",
            "ctrl",
            (40800, 16992),
            "0001011a0007609f00006042000000000000000000000202ffff00",
        ),
        (
            "ground_ground",
            "none",
            (40800, 10080),
            "0001011a0007609f00006027000000000000000000000102ffff00",
        ),
        (
            "ground_ground",
            "shift",
            (40800, 10080),
            "0001011a0007609f00006027000000000000000000000101ffff00",
        ),
        (
            "ground_ground",
            "alt",
            (40800, 10080),
            "0001011a0007609f00006027000000000000000000000100ffff00",
        ),
        (
            "ground_ground",
            "ctrl",
            (40800, 10080),
            "0001011a0007609f00006027000000000000000000000202ffff00",
        ),
        (
            "market_market",
            "none",
            (38784, 16512),
            "0001011a0011d007000001000000ffffffff0100000002000000",
        ),
        (
            "market_market",
            "shift",
            (38784, 16512),
            "0001011a0011d007000001000000ffffffff0100000001000000",
        ),
        (
            "market_market",
            "alt",
            (38784, 16512),
            "0001011a0011d007000001000000ffffffff0100000000000000",
        ),
        (
            "market_market",
            "ctrl",
            (38784, 16512),
            "0001011a0011d007000001000000ffffffff0100000002000000",
        ),
        ("enemy_own", "none", (40800, 16992), ""),
        ("enemy_own", "shift", (40800, 16992), ""),
        ("enemy_own", "alt", (40800, 16992), ""),
        ("enemy_own", "ctrl", (40800, 16992), ""),
    ];

    /// **The points [`MINIMAP_TRADER`]'s case names** (item 5407, the
    /// tool's docstring), on run1164's packet: slot 1's METROPOLIS 2000,
    /// that point plus 600 on x, its second city 2011, slot 0's VILLAGE
    /// 2000, slot 1's Market 2018, and the ground five cells and more from
    /// every building. A case is `<press>_<release>`.
    const TRADER_POINTS: [(&str, (i32, i32)); 6] = [
        ("own", (40800, 16992)),
        ("near", (41400, 16992)),
        ("own2", (35424, 11616)),
        ("enemy", (6240, 30048)),
        ("market", (38784, 16512)),
        ("ground", (40800, 10080)),
    ];

    /// **The frame run1164's packet was taken on** (`RON_STATE_FRAME`,
    /// `docs/RUNS.md` run1164), of run1151's game.
    const RUN1164_PACKET_FRAME: i64 = 4528;

    /// **Ours' walk of run1164's game** (item 5410): run1164 is run1151's
    /// game on every frame (rngcmp 4533 frames, 0 differing), and ours
    /// walks run1150's start through run1151 with every draw whole to its
    /// end (`rondata::diff::american_modern_pair`). So the walk at the
    /// packet's frame holds the packet's cities, its Market and slot 1's
    /// Caravan 26 where the original's do, and answers `verify_trade` from
    /// its own routes. `None` when the captures are not on this machine.
    pub(crate) fn run1164_walk() -> Option<FreeRunner> {
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let install = rondata::Install::new(&root);
        let logs = crate::world::gamelog_dir();
        let start = logs.join("gamelog-run1150-greatsahara-american-modern-start.txt");
        let long = logs.join("gamelog-run1151-greatsahara-american-modern-trace.txt");
        let trace = logs.join("rontrace-run1151.log");
        if !install.looks_valid() || !start.is_file() || !long.is_file() || !trace.is_file() {
            println!(
                "skipping: no install or no run1150/run1151 at {}",
                logs.display()
            );
            return None;
        }
        let loaded = rondata::load::load(&install).ok()?;
        let trace = rondata::trace::Trace::read(&trace).ok()?;
        let mut r = FreeRunner::from_captures(
            &loaded,
            &long,
            &[start.as_path()],
            trace.as_ref(),
            sim::Tuning::RON,
        )
        .ok()?;
        r.run_to(RUN1164_PACKET_FRAME, None, |_| {});
        Some(r)
    }

    /// **`MINIMAP_TRADER_AGREED`**: of [`MINIMAP_TRADER`]'s 40 rows, those
    /// ours mints byte for byte from [`Event::MapRightPress`] at the
    /// case's press and release, on ours' walk of run1164's game at the
    /// packet's frame ([`run1164_walk`]). Item 5407's red, with no trader
    /// arm and the release's point alone: 8, the ground presses, and the
    /// walk with the arm off gives the same 8. Item 5410 built the arm:
    /// 40. Its mutations, red: `whose` read off the second end after the
    /// one-city reduction, 28 (the 12 one-city trades part); the arm past
    /// `verify_trade`'s refusal, 24 (the 16 refused rows mint a trade).
    const MINIMAP_TRADER_AGREED: (usize, usize) = (40, 40);

    /// **The minimap's trader arm, counted** (items 5407, 5410, §77.10):
    /// ours against the original's 40 rows, the count pinned as
    /// [`MINIMAP_TRADER_AGREED`].
    #[test]
    fn a_minimap_press_with_a_caravan_against_the_original() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let scene = r.scene(None);
        let c = crate::pinned_camera();
        let v = View {
            sim: Some(r.sim()),
            ..view(&c, &scene, &terrain)
        };
        let point = |name: &str| {
            TRADER_POINTS
                .iter()
                .find(|(n, _)| *n == name)
                .map(|&(_, p)| p)
                .unwrap_or_else(|| panic!("no point named {name}"))
        };
        // The walk stands where the packet does: the four buildings the
        // points name, and the Caravan.
        let stands: Vec<String> = [(1, 2000), (1, 2011), (0, 2000), (1, 2018)]
            .iter()
            .map(|&(who, o)| {
                scene
                    .buildings
                    .iter()
                    .find(|b| b.id == ObjId { who, o })
                    .map_or(format!("{who}/{o} none"), |b| {
                        format!("{who}/{o} at ({}, {}) city {}", b.pos.x, b.pos.y, b.village)
                    })
            })
            .collect();
        let caravan = scene
            .units
            .iter()
            .find(|u| u.id == ObjId { who: 1, o: 26 })
            .map(|u| (u.type_index, u.pos));
        println!(
            "RUN1164 WALK at {}: {stands:?}, 1/26 {caravan:?}",
            r.frame()
        );
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for (case, keys, release, want) in MINIMAP_TRADER {
            let (from, to) = case.split_once('_').expect("a case is <press>_<release>");
            let ((x0, y0), (x, y)) = (point(from), point(to));
            assert_eq!((x, y), release, "{case}: the release's point");
            let mods = Mods {
                shift: keys.contains("shift"),
                ctrl: keys.contains("ctrl"),
                alt: keys.contains("alt"),
            };
            let mut input = Input {
                selection: vec![ObjId { who: 1, o: 26 }],
                mods,
                ..Input::new(1)
            };
            let got = input
                .event(1, Event::MapRightPress { x0, y0, x, y }, &v)
                .map(|o| rondata::commands::encode(&o.2))
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_default();
            if got == want {
                agreed.push(format!("{case} {keys}"));
            } else {
                parted.push(format!(
                    "{case} {keys}: the original {want:?}, ours {got:?}"
                ));
            }
        }
        assert_eq!(
            (agreed.len(), MINIMAP_TRADER.len()),
            MINIMAP_TRADER_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **run1164's packet's camera** (item 5429): `MiscAccess::camera` at
    /// frame 4528, every field [`crate::pinned_camera`]'s but the point it
    /// looks at, `loc_x`/`loc_y` `0x45b22456`/`0x46eef6eb`, and
    /// `far_plane` `0x470da61a`, one unit in the last place under the
    /// pinned one's; `graphsys` the pinned 1920 × 1080 and its ratio.
    fn run1164_camera() -> render::Camera {
        render::Camera {
            loc_x: f32::from_bits(0x45b2_2456),
            loc_y: f32::from_bits(0x46ee_f6eb),
            far_plane: f32::from_bits(0x470d_a61a),
            ..crate::pinned_camera()
        }
    }

    /// **One map of the original's trader search on run1164's packet**
    /// (item 5429, §86): `tools/recomp/right_drag.py --search`, the
    /// executable's `find_first_target` (or, with `second`,
    /// `find_second_target` with `FILTER_NOT_ME` of that end) from
    /// `seat`'s seat, its bounding volumes run on the packet, at every
    /// pixel of the grid `x0..=x1`, `y0..=y1` by `step`. A row's character
    /// is `.` where the search answers −1, else the legend's object.
    struct SearchMap {
        seat: u8,
        second: Option<ObjId>,
        grid: (i32, i32, i32, i32, i32),
        legend: &'static [(char, ObjId)],
        rows: &'static [&'static str],
    }

    const CITY_0: ObjId = ObjId { who: 0, o: 2000 };

    /// [`SearchMap`]s: slot 0's seat (its capital and its buildings are
    /// on this camera), slot 1's (slot 0 is its enemy), and slot 0's
    /// second search with its capital the first end.
    const TRADE_SEARCH: [SearchMap; 3] = [
        SearchMap {
            seat: 0,
            second: None,
            grid: (780, 120, 1620, 720, 30),
            legend: &[('a', CITY_0)],
            rows: &[
                ".............................",
                ".............................",
                ".............................",
                ".............................",
                "............a................",
                "...........aaa...............",
                ".......aaaaaaa...............",
                ".......aaaaaaaaa.............",
                "......aaaaaaaaaaa............",
                "......aaaaaaaaaaa............",
                ".......aaaaaaaaa.............",
                ".........aaaaa...............",
                "...........a.................",
                ".............................",
                ".............................",
                ".............................",
                ".............................",
                ".............................",
                ".............................",
                ".............................",
                ".............................",
            ],
        },
        SearchMap {
            seat: 1,
            second: None,
            grid: (780, 120, 1620, 720, 60),
            legend: &[],
            rows: &[
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
            ],
        },
        SearchMap {
            seat: 0,
            second: Some(CITY_0),
            grid: (780, 120, 1620, 720, 60),
            legend: &[],
            rows: &[
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
                "...............",
            ],
        },
    ];

    /// **`TRADE_SEARCH_AGREED`**: of [`TRADE_SEARCH`]'s pixels, those
    /// where [`Input::trade_pick`] names the original's object on ours'
    /// walk of run1164's game at the packet's frame and camera, then
    /// those where item 5373's [`View::trade_target`] (the anchor's
    /// radius, kept as the red) does, and the pixels in all.
    const TRADE_SEARCH_AGREED: (usize, usize, usize) = (939, 881, 939);

    /// **Ours' building keys and volumes on a scene** (item 5429): the
    /// install's `<BUILD>` volumes and each building's piece as the window
    /// gives them ([`Input::set_buildings`] of `placed_buildings`).
    fn keyed_input(scene: &Scene, player: u8) -> Option<Input> {
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let install = rondata::Install::new(&root);
        let loaded = rondata::load::load(&install).ok()?;
        let rules = install.rules().ok()?;
        let tribes = install.tribe_defs(&rules).ok()?;
        let look = rondata::artdata::BuildLook::new(&install).with_types(&loaded.build_types);
        let mut input = Input::new(player);
        input.build_volumes = std::sync::Arc::new(rondata::artdata::build_volumes(&install));
        input.set_buildings(&rondata::free::placed_buildings(scene, &look, &tribes));
        Some(input)
    }

    /// **Ours' unit volumes from the install** (item 5437), as
    /// `crate::world::World`'s loader lays them: each entry's volumes on
    /// each of its pieces, the first entry to name a piece keeping it.
    fn unit_volumes() -> Option<std::collections::BTreeMap<i32, Vec<rondata::artdata::Volume>>> {
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let install = rondata::Install::new(&root);
        let graphs: Vec<String> = install
            .units()
            .ok()?
            .records
            .iter()
            .map(|r| r.text("GRAPH").unwrap_or_default().trim().to_string())
            .collect();
        let mut volumes = std::collections::BTreeMap::new();
        for e in rondata::artdata::unit_art(&install, &graphs) {
            for p in &e.pieces {
                if !e.volumes.is_empty() {
                    volumes.entry(*p).or_insert_with(|| e.volumes.clone());
                }
            }
        }
        Some(volumes)
    }

    /// **The trader's search against the original's** (item 5429, §86):
    /// at every pixel of [`TRADE_SEARCH`], the object ours' search names
    /// against the one the executable's names, counted as
    /// [`TRADE_SEARCH_AGREED`].
    #[test]
    fn a_trader_s_search_against_the_original_s_volumes() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let c = run1164_camera();
        let (mut ours, mut anchor, mut all) = (0, 0, 0);
        let mut parted = Vec::new();
        for map in &TRADE_SEARCH {
            let scene = r.scene(Some(map.seat));
            let v = View {
                sim: Some(r.sim()),
                ..view(&c, &scene, &terrain)
            };
            let input = keyed_input(&scene, map.seat).expect("the install's volumes");
            let (x0, y0, x1, y1, step) = map.grid;
            let ys: Vec<i32> = (y0..=y1).step_by(step as usize).collect();
            assert_eq!(
                map.rows.len(),
                ys.len(),
                "seat {}: the map's rows",
                map.seat
            );
            for (row, &y) in map.rows.iter().zip(&ys) {
                for (ch, x) in row.chars().zip((x0..=x1).step_by(step as usize)) {
                    let want = (ch != '.').then(|| {
                        map.legend
                            .iter()
                            .find(|(c, _)| *c == ch)
                            .map(|&(_, id)| id)
                            .unwrap_or_else(|| panic!("no legend for {ch}"))
                    });
                    let base = v.trade_target(map.seat, x, y, map.second);
                    let got = input.trade_pick(&v, map.seat, x, y, map.second);
                    all += 1;
                    ours += usize::from(got == want);
                    anchor += usize::from(base == want);
                    if got != want {
                        parted.push(format!(
                            "seat {} second {:?} ({x}, {y}): the original {want:?}, ours {got:?}",
                            map.seat, map.second
                        ));
                    }
                }
            }
        }
        assert_eq!(
            (ours, anchor, all),
            TRADE_SEARCH_AGREED,
            "the pixels ours parts on: {parted:#?}"
        );
    }

    /// **One map of the original's left click on run1164's packet** (item
    /// 5441, `docs/CLIENT_INPUT.md` §91): `tools/recomp/left_click.py`,
    /// the executable's `Console::left_click@007c3bc0(0, 0)` run unstubbed
    /// from `seat`'s seat, the press and the release at the pixel, the
    /// select group empty with its `who` byte (`+0x4a`) `group_who`, read
    /// where the render tree's and the drawn list's walks have met
    /// (`0x7c4159`): units and buildings, before the goods. A row's
    /// character is `.` where the walks keep nothing, else the legend's
    /// object. The herd and item walks change no pixel of seat 0's map
    /// (`--mode herds`, the goods' count poked 0; §91.2).
    struct ClickMap {
        seat: u8,
        group_who: u8,
        grid: (i32, i32, i32, i32, i32),
        legend: &'static [(char, ObjId)],
        rows: &'static [&'static str],
    }

    /// [`ClickMap`]s: seat 0 with nothing selected (`Group::clear` leaves
    /// `who` 0), seat 1 likewise, and seat 1 with its own `who`, as a
    /// selection of its own leaves it.
    const LEFT_CLICK_MAPS: [ClickMap; 3] = [
        ClickMap {
            seat: 0,
            group_who: 0,
            grid: (1000, 100, 1800, 900, 20),
            legend: &[
                ('a', ObjId { who: 0, o: 1 }),
                ('b', ObjId { who: 0, o: 2001 }),
                ('c', ObjId { who: 0, o: 7 }),
                ('d', ObjId { who: 0, o: 2000 }),
                ('e', ObjId { who: 1, o: 110 }),
                ('f', ObjId { who: 0, o: 5 }),
                ('g', ObjId { who: 1, o: 107 }),
                ('h', ObjId { who: 0, o: 10 }),
                ('i', ObjId { who: 1, o: 54 }),
                ('j', ObjId { who: 1, o: 23 }),
                ('k', ObjId { who: 1, o: 34 }),
                ('l', ObjId { who: 1, o: 31 }),
                ('m', ObjId { who: 1, o: 114 }),
                ('n', ObjId { who: 1, o: 49 }),
                ('o', ObjId { who: 1, o: 73 }),
                ('p', ObjId { who: 1, o: 88 }),
                ('q', ObjId { who: 1, o: 108 }),
                ('r', ObjId { who: 1, o: 22 }),
                ('s', ObjId { who: 1, o: 80 }),
                ('t', ObjId { who: 1, o: 99 }),
                ('u', ObjId { who: 1, o: 21 }),
                ('v', ObjId { who: 1, o: 71 }),
                ('w', ObjId { who: 1, o: 104 }),
            ],
            rows: &[
                "....abbbbb...............................",
                "...aaabbbb...............................",
                "....aabb.................................",
                "...ccc...................................",
                "....cc...................................",
                ".........................................",
                ".........................................",
                "......ddd................................",
                "......ddd................................",
                ".....dddd................................",
                "dddddddddd...............................",
                "dddddddddddd.............................",
                "dddddddddddddd...........................",
                "ddddddddddddddd..........................",
                "ddddddddddddddd..........................",
                "ddddddddddddddd..........................",
                "ddddddddddddd............................",
                "..ddddddddd..............................",
                "....ddddd................................",
                "....e.d..................................",
                "...eee...................................",
                "...eee....................f..............",
                ".........................fff.............",
                "..........................ff....ggg......",
                "................................gggg.....",
                "h.............i.................ggggg....",
                "hh..........iiii.................gggg....",
                "hh..........iiiiijj.kk............g......",
                ".............iiiijjkkkkkk.ll.............",
                "..............iiijjkkkkkklll.......mmmm..",
                "...........nn..i....kkkkkkll.......mmmmm.",
                ".....oo....nn.........kkk...pppp..mmmmmm.",
                ".....oo....................ppppp...mmmmm.",
                "................qq.....rr..pppppp..mmmm..",
                "................ss.....rr.tpppppp........",
                "...............ssss.......ttpppp.........",
                ".......uvv.....ssss.......tttppt.........",
                ".......uvvv....ssss.......ttttt..........",
                ".......uvv.....wss.........ttt...........",
                ".........................................",
                ".........................................",
            ],
        },
        ClickMap {
            seat: 1,
            group_who: 0,
            grid: (1000, 100, 1800, 900, 20),
            legend: &[
                ('a', ObjId { who: 0, o: 1 }),
                ('b', ObjId { who: 0, o: 2001 }),
                ('c', ObjId { who: 0, o: 7 }),
                ('d', ObjId { who: 0, o: 2000 }),
                ('e', ObjId { who: 1, o: 110 }),
                ('f', ObjId { who: 0, o: 5 }),
                ('g', ObjId { who: 1, o: 107 }),
                ('h', ObjId { who: 0, o: 10 }),
                ('i', ObjId { who: 1, o: 54 }),
                ('j', ObjId { who: 1, o: 42 }),
                ('k', ObjId { who: 1, o: 23 }),
                ('l', ObjId { who: 1, o: 34 }),
                ('m', ObjId { who: 1, o: 33 }),
                ('n', ObjId { who: 1, o: 40 }),
                ('o', ObjId { who: 1, o: 103 }),
                ('p', ObjId { who: 1, o: 66 }),
                ('q', ObjId { who: 1, o: 52 }),
                ('r', ObjId { who: 1, o: 31 }),
                ('s', ObjId { who: 1, o: 69 }),
                ('t', ObjId { who: 1, o: 51 }),
                ('u', ObjId { who: 1, o: 53 }),
                ('v', ObjId { who: 1, o: 114 }),
                ('w', ObjId { who: 1, o: 49 }),
                ('x', ObjId { who: 1, o: 30 }),
                ('y', ObjId { who: 1, o: 29 }),
                ('z', ObjId { who: 1, o: 65 }),
                ('A', ObjId { who: 1, o: 92 }),
                ('B', ObjId { who: 1, o: 44 }),
                ('C', ObjId { who: 1, o: 67 }),
                ('D', ObjId { who: 1, o: 59 }),
                ('E', ObjId { who: 1, o: 76 }),
                ('F', ObjId { who: 1, o: 73 }),
                ('G', ObjId { who: 1, o: 47 }),
                ('H', ObjId { who: 1, o: 41 }),
                ('I', ObjId { who: 1, o: 88 }),
                ('J', ObjId { who: 1, o: 90 }),
                ('K', ObjId { who: 1, o: 108 }),
                ('L', ObjId { who: 1, o: 87 }),
                ('M', ObjId { who: 1, o: 48 }),
                ('N', ObjId { who: 1, o: 37 }),
                ('O', ObjId { who: 1, o: 20 }),
                ('P', ObjId { who: 1, o: 77 }),
                ('Q', ObjId { who: 1, o: 91 }),
                ('R', ObjId { who: 1, o: 80 }),
                ('S', ObjId { who: 1, o: 109 }),
                ('T', ObjId { who: 1, o: 99 }),
                ('U', ObjId { who: 1, o: 39 }),
                ('V', ObjId { who: 1, o: 97 }),
                ('W', ObjId { who: 1, o: 56 }),
                ('X', ObjId { who: 1, o: 16 }),
                ('Y', ObjId { who: 1, o: 55 }),
                ('Z', ObjId { who: 1, o: 24 }),
                ('0', ObjId { who: 1, o: 21 }),
                ('1', ObjId { who: 1, o: 71 }),
                ('2', ObjId { who: 1, o: 96 }),
                ('3', ObjId { who: 1, o: 38 }),
                ('4', ObjId { who: 1, o: 111 }),
                ('5', ObjId { who: 1, o: 104 }),
                ('6', ObjId { who: 1, o: 118 }),
                ('7', ObjId { who: 1, o: 98 }),
                ('8', ObjId { who: 1, o: 86 }),
            ],
            rows: &[
                "....abbbbb...............................",
                "...aaabbbb...............................",
                "....aabb.................................",
                "...ccc...................................",
                "....cc...................................",
                ".........................................",
                ".........................................",
                "......ddd................................",
                "......ddd................................",
                ".....dddd................................",
                "dddddddddd...............................",
                "dddddddddddd.............................",
                "dddddddddddddd...........................",
                "ddddddddddddddd..........................",
                "ddddddddddddddd..........................",
                "ddddddddddddddd..........................",
                "ddddddddddddd............................",
                "..ddddddddd..............................",
                "....ddddd................................",
                "....e.d..................................",
                "...eee...................................",
                "...eee....................f..............",
                ".........................fff.............",
                "..........................ff....ggg......",
                "................................gggg.....",
                "h.............i...............jjggggg....",
                "hh..........iiii..............jj.gggg....",
                "hh..........iiiiikk.ll....mm..jjn.g......",
                ".............iiiikkllllll.mm.ooppnq......",
                "..............iiikkllllllrmmsooppnqqtuv..",
                "...........ww..i....lllxxyrrszApBBBBCCDDE",
                ".....FF....ww.........lxxyyssAAABBBBBDDDE",
                ".....FF...............GHHyysIIAJBBBBBvvvE",
                "................KK..LGGMMsssNNOPPBQQBvvEE",
                "................RR.SLGGMMMTINNOPP.QQBUVVV",
                "...............RRRRSLLLLLLTTIIIP..WWXYVVZ",
                ".......011.....RRRR.LLLLLLTT2IIT...XXYY33",
                ".......0111....RRRR.......TTT224444XXXX33",
                ".......011.....5RR.........TTT444444XXX66",
                "...........................777444444..866",
                "..........................7777444444..866",
            ],
        },
        ClickMap {
            seat: 1,
            group_who: 1,
            grid: (1000, 100, 1800, 900, 20),
            legend: &[
                ('a', ObjId { who: 0, o: 2001 }),
                ('b', ObjId { who: 0, o: 1 }),
                ('c', ObjId { who: 0, o: 7 }),
                ('d', ObjId { who: 0, o: 2000 }),
                ('e', ObjId { who: 1, o: 110 }),
                ('f', ObjId { who: 0, o: 5 }),
                ('g', ObjId { who: 1, o: 107 }),
                ('h', ObjId { who: 0, o: 10 }),
                ('i', ObjId { who: 1, o: 54 }),
                ('j', ObjId { who: 1, o: 42 }),
                ('k', ObjId { who: 1, o: 23 }),
                ('l', ObjId { who: 1, o: 34 }),
                ('m', ObjId { who: 1, o: 33 }),
                ('n', ObjId { who: 1, o: 40 }),
                ('o', ObjId { who: 1, o: 28 }),
                ('p', ObjId { who: 1, o: 103 }),
                ('q', ObjId { who: 1, o: 66 }),
                ('r', ObjId { who: 1, o: 52 }),
                ('s', ObjId { who: 1, o: 31 }),
                ('t', ObjId { who: 1, o: 69 }),
                ('u', ObjId { who: 1, o: 102 }),
                ('v', ObjId { who: 1, o: 51 }),
                ('w', ObjId { who: 1, o: 53 }),
                ('x', ObjId { who: 1, o: 114 }),
                ('y', ObjId { who: 1, o: 49 }),
                ('z', ObjId { who: 1, o: 30 }),
                ('A', ObjId { who: 1, o: 65 }),
                ('B', ObjId { who: 1, o: 44 }),
                ('C', ObjId { who: 1, o: 59 }),
                ('D', ObjId { who: 1, o: 76 }),
                ('E', ObjId { who: 1, o: 73 }),
                ('F', ObjId { who: 1, o: 29 }),
                ('G', ObjId { who: 1, o: 92 }),
                ('H', ObjId { who: 1, o: 90 }),
                ('I', ObjId { who: 1, o: 67 }),
                ('J', ObjId { who: 1, o: 41 }),
                ('K', ObjId { who: 1, o: 88 }),
                ('L', ObjId { who: 1, o: 32 }),
                ('M', ObjId { who: 1, o: 108 }),
                ('N', ObjId { who: 1, o: 87 }),
                ('O', ObjId { who: 1, o: 47 }),
                ('P', ObjId { who: 1, o: 48 }),
                ('Q', ObjId { who: 1, o: 78 }),
                ('R', ObjId { who: 1, o: 37 }),
                ('S', ObjId { who: 1, o: 20 }),
                ('T', ObjId { who: 1, o: 77 }),
                ('U', ObjId { who: 1, o: 91 }),
                ('V', ObjId { who: 1, o: 39 }),
                ('W', ObjId { who: 1, o: 109 }),
                ('X', ObjId { who: 1, o: 22 }),
                ('Y', ObjId { who: 1, o: 99 }),
                ('Z', ObjId { who: 1, o: 56 }),
                ('0', ObjId { who: 1, o: 16 }),
                ('1', ObjId { who: 1, o: 97 }),
                ('2', ObjId { who: 1, o: 80 }),
                ('3', ObjId { who: 1, o: 55 }),
                ('4', ObjId { who: 1, o: 24 }),
                ('5', ObjId { who: 1, o: 21 }),
                ('6', ObjId { who: 1, o: 71 }),
                ('7', ObjId { who: 1, o: 96 }),
                ('8', ObjId { who: 1, o: 38 }),
                ('9', ObjId { who: 1, o: 104 }),
                ('!', ObjId { who: 1, o: 72 }),
                ('#', ObjId { who: 1, o: 111 }),
                ('$', ObjId { who: 1, o: 98 }),
                ('%', ObjId { who: 1, o: 86 }),
                ('&', ObjId { who: 1, o: 118 }),
            ],
            rows: &[
                "....aaaaaa...............................",
                "...baaaaaa...............................",
                "....bbaa.................................",
                "...ccc...................................",
                "....cc...................................",
                ".........................................",
                ".........................................",
                "......ddd................................",
                "......ddd................................",
                ".....dddd................................",
                "dddddddddd...............................",
                "dddddddddddd.............................",
                "dddddddddddddd...........................",
                "ddddddddddddddd..........................",
                "ddddddddddddddd..........................",
                "ddddddddddddddd..........................",
                "ddddddddddddd............................",
                "..ddddddddd..............................",
                "....ddddd................................",
                "....e.d..................................",
                "...eee...................................",
                "...eee....................f..............",
                ".........................fff.............",
                "..........................ff....ggg......",
                "................................gggg.....",
                "h.............i...............jjggggg....",
                "hh..........iiii..............jj.gggg....",
                "hh..........iiiiikk.ll....mm..jjn.g......",
                ".............iiiikkloolll.mm.ppqnnr......",
                "..............iiikkloolllssstppqurrrvwx..",
                "...........yy..i....lllzzzsstAAquBrvvwCCD",
                ".....EE....yy.........lzzFFttGGGHBBBIxCCD",
                ".....EE...............JJJFttKKLLHHBBxxxDD",
                "................MM..NOOJPPtQQRKSTBUUBVVDD",
                "................MM.WWONXPPYQQRKST.ZZ0VV1D",
                "...............2222WWNNNNNYYYYKT..ZZ00314",
                ".......556.....2222.NNNNNNYYY77Y...000388",
                ".......5566....9!22.......YYY77####000088",
                ".......566.....99!.........YYY$#####000%&",
                "...........................$$$$#####..%%%",
                "..........................$$$$$#####..%%%",
            ],
        },
    ];

    /// **`LEFT_CLICK_AGREED`**: of [`LEFT_CLICK_MAPS`]'s pixels, those where
    /// ours' [`Input::press_select`] selects the original's object (or
    /// nothing where it keeps nothing), on ours' walk of run1164's game at
    /// the packet's frame and camera; then the pixels in all. Item 5441
    /// found 4,919 (§91.3). Item 5446 (§93.3) built the owner condition
    /// with the units walked by row: 4,940. The reveal, also built and
    /// measured, lost 167, and the press does not take it.
    const LEFT_CLICK_AGREED: (usize, usize) = (4940, 5043);

    /// **The left click's pick against the original's** (item 5441, §91):
    /// at every pixel of [`LEFT_CLICK_MAPS`], the object ours' press selects
    /// beside the one the executable's walk keeps, counted as
    /// [`LEFT_CLICK_AGREED`]; the partings print by kind.
    #[test]
    fn a_left_click_s_pick_against_the_original_s_walk() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let c = run1164_camera();
        let unit_volumes = std::sync::Arc::new(unit_volumes().expect("the install's volumes"));
        let (mut agreed, mut all) = (0, 0);
        // Each term switched on alone, then both, on the scored walk
        // alone (no anchor fallback): (reveal, owner condition).
        const TERMS: [(bool, bool); 4] =
            [(false, false), (true, false), (false, true), (true, true)];
        let mut terms = [0usize; 4];
        let mut kinds = std::collections::BTreeMap::<String, usize>::new();
        let mut parted = Vec::new();
        for map in &LEFT_CLICK_MAPS {
            let scene = r.scene(Some(map.seat));
            let v = View {
                sim: Some(r.sim()),
                ..view(&c, &scene, &terrain)
            };
            let mut input = Input {
                volumes: unit_volumes.clone(),
                ..keyed_input(&scene, map.seat).expect("the install's volumes")
            };
            let (x0, y0, x1, y1, step) = map.grid;
            let (agreed0, all0, terms0) = (agreed, all, terms);
            let ys: Vec<i32> = (y0..=y1).step_by(step as usize).collect();
            assert_eq!(
                map.rows.len(),
                ys.len(),
                "seat {}: the map's rows",
                map.seat
            );
            for (row, &y) in map.rows.iter().zip(&ys) {
                for (ch, x) in row.chars().zip((x0..=x1).step_by(step as usize)) {
                    let want = (ch != '.').then(|| {
                        map.legend
                            .iter()
                            .find(|(c, _)| *c == ch)
                            .map(|&(_, id)| id)
                            .unwrap_or_else(|| panic!("no legend for {ch}"))
                    });
                    // The select group as the map's run poked it.
                    input.group_who = map.group_who;
                    for (t, &(reveal, owner)) in TERMS.iter().enumerate() {
                        let alone = input.walk_pick(&v, x, y, reveal, owner);
                        terms[t] += usize::from(alone.map(|(id, _)| id) == want);
                    }
                    input.press_select(&v, x, y);
                    let got = input.selection.first().copied();
                    all += 1;
                    if got == want {
                        agreed += 1;
                        continue;
                    }
                    let side = |id: Option<ObjId>| match id {
                        None => "none".to_string(),
                        Some(id) if id.who == map.seat => "own".to_string(),
                        Some(_) => "other's".to_string(),
                    };
                    let kind = format!(
                        "seat {} who {}: the original {}, ours {}",
                        map.seat,
                        map.group_who,
                        side(want),
                        side(got)
                    );
                    *kinds.entry(kind).or_default() += 1;
                    parted.push(format!(
                        "seat {} who {} ({x}, {y}): the original {want:?}, ours {got:?}",
                        map.seat, map.group_who
                    ));
                }
            }
            // Each map is its own history (§93.3): scored apart.
            let by_term: Vec<usize> = terms.iter().zip(&terms0).map(|(t, t0)| t - t0).collect();
            println!(
                "LEFT CLICK seat {} who {}: {} of {}; by term {by_term:?}",
                map.seat,
                map.group_who,
                agreed - agreed0,
                all - all0
            );
        }
        println!("LEFT CLICK by term (neither, reveal, owner, both): {terms:?} of {all}");
        println!("LEFT CLICK parted by kind: {kinds:#?}");
        println!("LEFT CLICK parted: {parted:#?}");
        assert_eq!(
            (agreed, all),
            LEFT_CLICK_AGREED,
            "the pixels ours parts on, by kind: {kinds:#?}"
        );
    }

    /// **The original's F, ctrl Up and ctrl Down on run1164's packet**
    /// (item 5415, `docs/CLIENT_INPUT.md` §80.7): `Options::exec@0072c4b0`
    /// with option 24 (`back` false) or 23 (`back` true), object −1, run
    /// under `step4.py` by `tools/recomp/advance_keys.py` from the case's
    /// slot's seat with the case's selection, the keys held as named (the
    /// queue). Each row's last field is the package after its size; empty
    /// where the arm issues nothing. Slot 0's Scout is dead on the packet;
    /// slot 0's citizen and slot 1's citizen in `pair` gather.
    /// An [`ADVANCE_PACKET`] row: the case, the slot, `back` (option 23),
    /// the keys, the selection, the package after its size.
    type AdvanceRow = (
        &'static str,
        u8,
        bool,
        &'static str,
        &'static [i16],
        &'static str,
    );
    const ADVANCE_PACKET: [AdvanceRow; 42] = [
        ("scout", 0, false, "none", &[0], ""),
        ("scout", 0, false, "shift", &[0], ""),
        ("scout", 0, false, "alt", &[0], ""),
        ("scout", 0, true, "none", &[0], ""),
        ("scout", 0, true, "shift", &[0], ""),
        ("scout", 0, true, "alt", &[0], ""),
        ("citizen", 0, false, "none", &[1], ""),
        ("citizen", 0, false, "shift", &[1], ""),
        ("citizen", 0, false, "alt", &[1], ""),
        ("citizen", 0, true, "none", &[1], ""),
        ("citizen", 0, true, "shift", &[1], ""),
        ("citizen", 0, true, "alt", &[1], ""),
        (
            "army",
            1,
            false,
            "none",
            &[
                16, 28, 29, 30, 31, 32, 33, 34, 37, 38, 39, 40, 41, 42, 44, 47, 48, 49, 51, 52, 53,
                54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 65, 66, 67, 69, 71, 72, 73, 76, 77, 78, 79,
                86, 87, 88, 90, 91, 92, 95, 96, 97, 98, 99, 102, 103, 104, 107, 108, 109, 110, 111,
                113, 80, 114, 118, 120, 121, 122, 123, 124, 125, 128, 19, 20, 22, 23,
            ],
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160007701e000096780000010000000000fcbc0202ffff00",
        ),
        (
            "army",
            1,
            false,
            "shift",
            &[
                16, 28, 29, 30, 31, 32, 33, 34, 37, 38, 39, 40, 41, 42, 44, 47, 48, 49, 51, 52, 53,
                54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 65, 66, 67, 69, 71, 72, 73, 76, 77, 78, 79,
                86, 87, 88, 90, 91, 92, 95, 96, 97, 98, 99, 102, 103, 104, 107, 108, 109, 110, 111,
                113, 80, 114, 118, 120, 121, 122, 123, 124, 125, 128, 19, 20, 22, 23,
            ],
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160007701e000096780000010000000000fcbc0201ffff00",
        ),
        (
            "army",
            1,
            false,
            "alt",
            &[
                16, 28, 29, 30, 31, 32, 33, 34, 37, 38, 39, 40, 41, 42, 44, 47, 48, 49, 51, 52, 53,
                54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 65, 66, 67, 69, 71, 72, 73, 76, 77, 78, 79,
                86, 87, 88, 90, 91, 92, 95, 96, 97, 98, 99, 102, 103, 104, 107, 108, 109, 110, 111,
                113, 80, 114, 118, 120, 121, 122, 123, 124, 125, 128, 19, 20, 22, 23,
            ],
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160007701e000096780000010000000000fcbc0200ffff00",
        ),
        (
            "army",
            1,
            true,
            "none",
            &[
                16, 28, 29, 30, 31, 32, 33, 34, 37, 38, 39, 40, 41, 42, 44, 47, 48, 49, 51, 52, 53,
                54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 65, 66, 67, 69, 71, 72, 73, 76, 77, 78, 79,
                86, 87, 88, 90, 91, 92, 95, 96, 97, 98, 99, 102, 103, 104, 107, 108, 109, 110, 111,
                113, 80, 114, 118, 120, 121, 122, 123, 124, 125, 128, 19, 20, 22, 23,
            ],
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160007ad23000032780000010000000000fcbc0202ffff00",
        ),
        (
            "army",
            1,
            true,
            "shift",
            &[
                16, 28, 29, 30, 31, 32, 33, 34, 37, 38, 39, 40, 41, 42, 44, 47, 48, 49, 51, 52, 53,
                54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 65, 66, 67, 69, 71, 72, 73, 76, 77, 78, 79,
                86, 87, 88, 90, 91, 92, 95, 96, 97, 98, 99, 102, 103, 104, 107, 108, 109, 110, 111,
                113, 80, 114, 118, 120, 121, 122, 123, 124, 125, 128, 19, 20, 22, 23,
            ],
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160007ad23000032780000010000000000fcbc0201ffff00",
        ),
        (
            "army",
            1,
            true,
            "alt",
            &[
                16, 28, 29, 30, 31, 32, 33, 34, 37, 38, 39, 40, 41, 42, 44, 47, 48, 49, 51, 52, 53,
                54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 65, 66, 67, 69, 71, 72, 73, 76, 77, 78, 79,
                86, 87, 88, 90, 91, 92, 95, 96, 97, 98, 99, 102, 103, 104, 107, 108, 109, 110, 111,
                113, 80, 114, 118, 120, 121, 122, 123, 124, 125, 128, 19, 20, 22, 23,
            ],
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160007ad23000032780000010000000000fcbc0200ffff00",
        ),
        (
            "member",
            1,
            false,
            "none",
            &[16],
            "000101100007ae250000de770000010000000000b8c00202ffff00",
        ),
        (
            "member",
            1,
            false,
            "shift",
            &[16],
            "000101100007ae250000de770000010000000000b8c00201ffff00",
        ),
        (
            "member",
            1,
            false,
            "alt",
            &[16],
            "000101100007ae250000de770000010000000000b8c00200ffff00",
        ),
        (
            "member",
            1,
            true,
            "none",
            &[16],
            "000101100007ed2a0000f6770000010000000000b8c00202ffff00",
        ),
        (
            "member",
            1,
            true,
            "shift",
            &[16],
            "000101100007ed2a0000f6770000010000000000b8c00201ffff00",
        ),
        (
            "member",
            1,
            true,
            "alt",
            &[16],
            "000101100007ed2a0000f6770000010000000000b8c00200ffff00",
        ),
        (
            "scout1",
            1,
            false,
            "none",
            &[0],
            "000101000007a63f000027b4000001000000000059a00202ffff00",
        ),
        (
            "scout1",
            1,
            false,
            "shift",
            &[0],
            "000101000007a63f000027b4000001000000000059a00201ffff00",
        ),
        (
            "scout1",
            1,
            false,
            "alt",
            &[0],
            "000101000007a63f000027b4000001000000000059a00200ffff00",
        ),
        (
            "scout1",
            1,
            true,
            "none",
            &[0],
            "0001010000076743000075b0000001000000000059a00202ffff00",
        ),
        (
            "scout1",
            1,
            true,
            "shift",
            &[0],
            "0001010000076743000075b0000001000000000059a00201ffff00",
        ),
        (
            "scout1",
            1,
            true,
            "alt",
            &[0],
            "0001010000076743000075b0000001000000000059a00200ffff00",
        ),
        (
            "plane",
            1,
            false,
            "none",
            &[45],
            "0001012d0007728800002638000001000000000022030202ffff00",
        ),
        (
            "plane",
            1,
            false,
            "shift",
            &[45],
            "0001012d0007728800002638000001000000000022030201ffff00",
        ),
        (
            "plane",
            1,
            false,
            "alt",
            &[45],
            "0001012d0007728800002638000001000000000022030200ffff00",
        ),
        (
            "plane",
            1,
            true,
            "none",
            &[45],
            "0001012d00070b880000633d000001000000000022030202ffff00",
        ),
        (
            "plane",
            1,
            true,
            "shift",
            &[45],
            "0001012d00070b880000633d000001000000000022030201ffff00",
        ),
        (
            "plane",
            1,
            true,
            "alt",
            &[45],
            "0001012d00070b880000633d000001000000000022030200ffff00",
        ),
        (
            "pair",
            1,
            false,
            "none",
            &[16, 1],
            "0002011000010007ae250000de770000010000000000b8c00202ffff00",
        ),
        (
            "pair",
            1,
            false,
            "shift",
            &[16, 1],
            "0002011000010007ae250000de770000010000000000b8c00201ffff00",
        ),
        (
            "pair",
            1,
            false,
            "alt",
            &[16, 1],
            "0002011000010007ae250000de770000010000000000b8c00200ffff00",
        ),
        (
            "pair",
            1,
            true,
            "none",
            &[16, 1],
            "0002011000010007ed2a0000f6770000010000000000b8c00202ffff00",
        ),
        (
            "pair",
            1,
            true,
            "shift",
            &[16, 1],
            "0002011000010007ed2a0000f6770000010000000000b8c00201ffff00",
        ),
        (
            "pair",
            1,
            true,
            "alt",
            &[16, 1],
            "0002011000010007ed2a0000f6770000010000000000b8c00200ffff00",
        ),
    ];

    /// **`ADVANCE_AGREED`**: of [`ADVANCE_PACKET`]'s rows, those ours mints
    /// byte for byte from [`Event::Advance`] on ours' walk of run1164's
    /// game at the packet's frame ([`run1164_walk`]).
    const ADVANCE_AGREED: (usize, usize) = (42, 42);

    /// **The advance keys against the original's packet** (item 5415,
    /// §80.7): each of [`ADVANCE_PACKET`]'s rows pressed on ours' walk, the
    /// count pinned as [`ADVANCE_AGREED`].
    #[test]
    fn the_advance_keys_against_the_original_s_packet() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let scene = r.scene(None);
        let c = crate::pinned_camera();
        let v = View {
            sim: Some(r.sim()),
            ..view(&c, &scene, &terrain)
        };
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for (case, who, back, keys, members, want) in ADVANCE_PACKET {
            let mods = Mods {
                shift: keys.contains("shift"),
                ctrl: false,
                alt: keys.contains("alt"),
            };
            let mut input = Input {
                selection: members.iter().map(|&o| ObjId { who, o }).collect(),
                mods,
                ..Input::new(who)
            };
            let got = input
                .event(1, Event::Advance { back }, &v)
                .map(|o| rondata::commands::encode(&o.2))
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_default();
            let row = format!("{case} {} {keys}", if back { "23" } else { "24" });
            if got == want {
                agreed.push(row);
            } else {
                parted.push(format!("{row}: the original {want:?}, ours {got:?}"));
            }
        }
        println!("ADVANCE PACKET agreed: {agreed:?}");
        assert_eq!(
            (agreed.len(), ADVANCE_PACKET.len()),
            ADVANCE_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **The points B's pick is pressed at** (item 5417, §80.8): `(name,
    /// the camera's centre or the pinned camera's, the pixel, its ground
    /// point)`, each point ours' [`ground_at`] for the pixel on ours' walk
    /// of run1164's game, and the point `tools/recomp/attack_ground_keys.py`
    /// pokes into the original's `mouse_stroke_x`/`_y`: slot 0's land, slot
    /// 1's, no one's, and off the map.
    type PickPoint = (&'static str, Option<(f32, f32)>, (i32, i32), (i32, i32));
    const ATTACK_GROUND_POINTS: [PickPoint; 4] = [
        ("enemy", None, (1140, 520), (3176, 30742)),
        ("own", Some((38208.0, 16000.0)), (960, 540), (38484, 16276)),
        (
            "neutral",
            Some((20000.0, 30000.0)),
            (960, 540),
            (20735, 30738),
        ),
        ("offmap", None, (100, 100), (-3436, 30749)),
    ];

    /// An [`ATTACK_GROUND_REACH`] row: the case, the slot, the selection,
    /// whether it is of buildings, and `KeyMap::lookup@007d4780(0, B, 0)`'s
    /// entry on run1164's packet (−1, none).
    type ReachRow = (&'static str, u8, &'static [i16], bool, i32);
    /// An [`ATTACK_GROUND_PICK`] row: the case, the slot, the selection,
    /// whether it is of buildings, the point, the keys, and the package
    /// after its size from `Options::exec@0072c4b0(34, −1, 1)` (the pick at
    /// the point); empty where it issues nothing.
    type PickRow = (
        &'static str,
        u8,
        &'static [i16],
        bool,
        &'static str,
        &'static str,
        &'static str,
    );
    /// Group 64 on run1164's packet, in its list's order: the moved army,
    /// its squads' figures among its captains.
    const ARMY_64: &[i16] = &[
        16, 28, 29, 30, 31, 32, 33, 34, 37, 38, 39, 40, 41, 42, 44, 47, 48, 49, 51, 52, 53, 54, 55,
        56, 57, 58, 59, 60, 61, 62, 63, 65, 66, 67, 69, 71, 72, 73, 76, 77, 78, 79, 86, 87, 88, 90,
        91, 92, 95, 96, 97, 98, 99, 102, 103, 104, 107, 108, 109, 110, 111, 113, 80, 114, 118, 120,
        121, 122, 123, 124, 125, 128, 19, 20, 22, 23,
    ];
    const ATTACK_GROUND_REACH: [ReachRow; 22] = [
        ("u88", 1, &[88], false, 159),
        ("u113", 1, &[113], false, 159),
        ("u120", 1, &[120], false, 159),
        ("u19", 1, &[19], false, 159),
        ("u86", 1, &[86], false, -1),
        ("u34", 1, &[34], false, -1),
        ("u80", 1, &[80], false, -1),
        ("u76", 1, &[76], false, -1),
        ("u47", 1, &[47], false, -1),
        ("u16", 1, &[16], false, 383),
        ("plane", 1, &[45], false, 159),
        ("heli", 1, &[156], false, -1),
        ("spy", 1, &[165], false, 377),
        ("general", 1, &[167], false, 383),
        ("citizen", 1, &[1], false, 387),
        ("silo", 1, &[2020], true, 330),
        ("silos", 1, &[2020, 2032], true, 330),
        ("pair86_88", 1, &[86, 88], false, -1),
        ("pair88_86", 1, &[88, 86], false, 159),
        ("pair88_citizen", 1, &[88, 1], false, 159),
        ("citizen0", 0, &[1], false, 387),
        ("army", 1, ARMY_64, false, 383),
    ];
    const ATTACK_GROUND_PICK: [PickRow; 30] = [
        (
            "u88",
            1,
            &[88],
            false,
            "enemy",
            "none",
            "000101580009680c00001678000002",
        ),
        (
            "u88",
            1,
            &[88],
            false,
            "enemy",
            "shift",
            "000101580009680c00001678000001",
        ),
        (
            "u88",
            1,
            &[88],
            false,
            "enemy",
            "alt",
            "000101580009680c00001678000000",
        ),
        (
            "u88",
            1,
            &[88],
            false,
            "own",
            "none",
            "00010158000954960000943f000002",
        ),
        (
            "u88",
            1,
            &[88],
            false,
            "neutral",
            "none",
            "000101580009ff5000001278000002",
        ),
        ("u88", 1, &[88], false, "offmap", "none", ""),
        (
            "plane",
            1,
            &[45],
            false,
            "enemy",
            "none",
            "0001012d0009680c00001678000002",
        ),
        (
            "plane",
            1,
            &[45],
            false,
            "enemy",
            "shift",
            "0001012d0009680c00001678000001",
        ),
        (
            "plane",
            1,
            &[45],
            false,
            "enemy",
            "alt",
            "0001012d0009680c00001678000000",
        ),
        (
            "plane",
            1,
            &[45],
            false,
            "own",
            "none",
            "0001012d000954960000943f000002",
        ),
        (
            "plane",
            1,
            &[45],
            false,
            "neutral",
            "none",
            "0001012d0009ff5000001278000002",
        ),
        ("plane", 1, &[45], false, "offmap", "none", ""),
        (
            "silo",
            1,
            &[2020],
            true,
            "enemy",
            "none",
            "000101e40709680c00001678000002",
        ),
        (
            "silo",
            1,
            &[2020],
            true,
            "enemy",
            "shift",
            "000101e40709680c00001678000001",
        ),
        (
            "silo",
            1,
            &[2020],
            true,
            "enemy",
            "alt",
            "000101e40709680c00001678000000",
        ),
        (
            "silo",
            1,
            &[2020],
            true,
            "own",
            "none",
            "000101e4070954960000943f000002",
        ),
        (
            "silo",
            1,
            &[2020],
            true,
            "neutral",
            "none",
            "000101e40709ff5000001278000002",
        ),
        ("silo", 1, &[2020], true, "offmap", "none", ""),
        (
            "army",
            1,
            ARMY_64,
            false,
            "enemy",
            "none",
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160009680c00001678000002",
        ),
        (
            "army",
            1,
            ARMY_64,
            false,
            "enemy",
            "shift",
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160009680c00001678000001",
        ),
        (
            "army",
            1,
            ARMY_64,
            false,
            "enemy",
            "alt",
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160009680c00001678000000",
        ),
        (
            "army",
            1,
            ARMY_64,
            false,
            "own",
            "none",
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d008000130016000954960000943f000002",
        ),
        (
            "army",
            1,
            ARMY_64,
            false,
            "neutral",
            "none",
            "00280110001c001f002200250028002c002f003300360037003a003d004100450047004c004d005600570058005a005f006200630066006b006c006f007100500072007600780079007c007d0080001300160009ff5000001278000002",
        ),
        ("army", 1, ARMY_64, false, "offmap", "none", ""),
        (
            "pair88_citizen",
            1,
            &[88, 1],
            false,
            "enemy",
            "none",
            "0002015800010009680c00001678000002",
        ),
        (
            "pair88_citizen",
            1,
            &[88, 1],
            false,
            "enemy",
            "shift",
            "0002015800010009680c00001678000001",
        ),
        (
            "pair88_citizen",
            1,
            &[88, 1],
            false,
            "enemy",
            "alt",
            "0002015800010009680c00001678000000",
        ),
        (
            "pair88_citizen",
            1,
            &[88, 1],
            false,
            "own",
            "none",
            "000201580001000954960000943f000002",
        ),
        (
            "pair88_citizen",
            1,
            &[88, 1],
            false,
            "neutral",
            "none",
            "0002015800010009ff5000001278000002",
        ),
        ("pair88_citizen", 1, &[88, 1], false, "offmap", "none", ""),
    ];

    /// **`ATTACK_GROUND_REACH_AGREED`**: of [`ATTACK_GROUND_REACH`]'s rows,
    /// those where plain B arms ours' attack-ground pick exactly where the
    /// original's `lookup` answers 159 or 330.
    const ATTACK_GROUND_REACH_AGREED: (usize, usize) = (22, 22);

    /// **`ATTACK_GROUND_AGREED`**: of [`ATTACK_GROUND_PICK`]'s rows, those
    /// ours mints byte for byte from the armed pick and a press at the
    /// point's pixel.
    const ATTACK_GROUND_AGREED: (usize, usize) = (30, 30);

    /// **B's reach against the original's packet** (item 5417, §80.8):
    /// each of [`ATTACK_GROUND_REACH`]'s selections, B pressed through
    /// [`Event::Key`] on ours' walk of run1164's game.
    #[test]
    fn b_reaches_the_attack_ground_pick_where_the_original_s_lookup_does() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let scene = r.scene(None);
        let c = crate::pinned_camera();
        let v = View {
            sim: Some(r.sim()),
            ..view(&c, &scene, &terrain)
        };
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for (case, who, members, building, answer) in ATTACK_GROUND_REACH {
            let mut input = Input {
                selection: members.iter().map(|&o| ObjId { who, o }).collect(),
                building,
                ..Input::new(who)
            };
            let minted = input.event(1, Event::Key('b'), &v);
            let armed = input.picking == Some(OPTION_ATTACK_GROUND);
            let want = answer >= 0 && ATTACK_GROUND_ENTRIES.contains(&(answer as usize));
            let row = format!(
                "{case}: lookup {answer}, ours armed {armed} (casting {:?}, placing {:?}, minted {})",
                input.casting,
                input.placing,
                minted.is_some()
            );
            // 383 (Entrench) is an untargeted craft: it mints at once.
            if armed == want && !(want && minted.is_some()) {
                agreed.push(row);
            } else {
                parted.push(row);
            }
        }
        println!("ATTACK GROUND REACH agreed: {agreed:#?}");
        assert_eq!(
            (agreed.len(), ATTACK_GROUND_REACH.len()),
            ATTACK_GROUND_REACH_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **B's pick against the original's packet** (item 5417, §80.8): each
    /// of [`ATTACK_GROUND_PICK`]'s rows, the pick armed as
    /// `Options::do_attack_ground` arms it and pressed at the point's pixel
    /// ([`ATTACK_GROUND_POINTS`]) through [`Event::Press`], the keys held.
    #[test]
    fn the_attack_ground_pick_against_the_original_s_packet() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let scene = r.scene(None);
        let cam = |at: Option<(f32, f32)>| match at {
            None => crate::pinned_camera(),
            Some((loc_x, loc_y)) => render::Camera {
                loc_x,
                loc_y,
                ..crate::pinned_camera()
            },
        };
        // Stage 0: each pixel's ground point is the one the original was
        // handed.
        for (name, at, (px, py), point) in ATTACK_GROUND_POINTS {
            let c = cam(at);
            let v = View {
                sim: Some(r.sim()),
                ..view(&c, &scene, &terrain)
            };
            let g = ground_at(&v, px, py).map(|g| (g.x, g.y));
            assert_eq!(g, Some(point), "{name}: the pixel's ground point");
        }
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for (case, who, members, building, point, keys, want) in ATTACK_GROUND_PICK {
            let &(_, at, (x, y), _) = ATTACK_GROUND_POINTS
                .iter()
                .find(|p| p.0 == point)
                .expect("a named point");
            let c = cam(at);
            let v = View {
                sim: Some(r.sim()),
                ..view(&c, &scene, &terrain)
            };
            let mut input = Input {
                selection: members.iter().map(|&o| ObjId { who, o }).collect(),
                building,
                ..Input::new(who)
            };
            input.arm_attack_ground();
            input.mods = Mods {
                shift: keys.contains("shift"),
                ctrl: false,
                alt: keys.contains("alt"),
            };
            let got = input
                .event(1, Event::Press { x, y }, &v)
                .map(|o| rondata::commands::encode(&o.2))
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_default();
            let row = format!("{case} {point} {keys}");
            if got == want {
                agreed.push(row);
            } else {
                parted.push(format!("{row}: the original {want:?}, ours {got:?}"));
            }
        }
        println!("ATTACK GROUND PICK agreed: {agreed:?}");
        assert_eq!(
            (agreed.len(), ATTACK_GROUND_PICK.len()),
            ATTACK_GROUND_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// An [`AIRSTRIKE_REACH`] row: the case, the slot, the selection, ctrl
    /// held, and `KeyMap::lookup@007d4780(0, A, 0)`'s entry on run1164's
    /// packet (−1, none); the Airport `2022` is the one building selection.
    type AirReachRow = (&'static str, u8, &'static [i16], bool, i32);
    /// An [`AIRSTRIKE_PICK`] row: the case, the slot, the selection, the
    /// point ([`ATTACK_GROUND_POINTS`]), the keys, and the package after its
    /// size from `Options::exec@0072c4b0(36, −1, 1)` with the console's
    /// search box off the view (`tools/recomp/airstrike_keys.py`).
    type AirPickRow = (
        &'static str,
        u8,
        &'static [i16],
        &'static str,
        &'static str,
        &'static str,
    );
    /// **A's reach on run1164's packet** (item 5419, §80.9): A and ctrl A
    /// on twelve selections. The planes `45`, `105` (`0x130`) and the bomber
    /// `68` (`0x126`) sit in an Airport; `156` is the helicopter, `88` the
    /// Artillery, `1` a citizen, `2022` the Airport.
    const AIRSTRIKE_REACH: [AirReachRow; 24] = [
        ("plane", 1, &[45], false, 160),
        ("plane", 1, &[45], true, -1),
        ("plane105", 1, &[105], false, 160),
        ("plane105", 1, &[105], true, -1),
        ("bomber", 1, &[68], false, 160),
        ("bomber", 1, &[68], true, -1),
        ("planes", 1, &[45, 68, 105], false, 160),
        ("planes", 1, &[45, 68, 105], true, -1),
        ("heli", 1, &[156], false, 155),
        ("heli", 1, &[156], true, -1),
        ("plane_heli", 1, &[45, 156], false, 155),
        ("plane_heli", 1, &[45, 156], true, -1),
        ("heli_plane", 1, &[156, 45], false, 155),
        ("heli_plane", 1, &[156, 45], true, -1),
        ("plane_u88", 1, &[45, 88], false, 155),
        ("plane_u88", 1, &[45, 88], true, -1),
        ("u88", 1, &[88], false, 155),
        ("u88", 1, &[88], true, -1),
        ("citizen", 1, &[1], false, 155),
        ("citizen", 1, &[1], true, -1),
        ("airport", 1, &[2022], false, -1),
        ("airport", 1, &[2022], true, -1),
        ("citizen0", 0, &[1], false, 155),
        ("citizen0", 0, &[1], true, -1),
    ];
    /// **A's pick on run1164's packet** (item 5419, §80.9): six selections
    /// at the four points, and the enemy point under shift and alt.
    const AIRSTRIKE_PICK: [AirPickRow; 36] = [
        (
            "plane",
            1,
            &[45],
            "enemy",
            "none",
            "0001012d000a680c00001678000002",
        ),
        (
            "plane",
            1,
            &[45],
            "enemy",
            "shift",
            "0001012d000a680c00001678000001",
        ),
        (
            "plane",
            1,
            &[45],
            "enemy",
            "alt",
            "0001012d000a680c00001678000002",
        ),
        (
            "plane",
            1,
            &[45],
            "own",
            "none",
            "0001012d000a54960000943f000002",
        ),
        (
            "plane",
            1,
            &[45],
            "neutral",
            "none",
            "0001012d000aff5000001278000002",
        ),
        (
            "plane",
            1,
            &[45],
            "offmap",
            "none",
            "0001012d000a94f2ffff1d78000002",
        ),
        (
            "bomber",
            1,
            &[68],
            "enemy",
            "none",
            "00010144000a680c00001678000002",
        ),
        (
            "bomber",
            1,
            &[68],
            "enemy",
            "shift",
            "00010144000a680c00001678000001",
        ),
        (
            "bomber",
            1,
            &[68],
            "enemy",
            "alt",
            "00010144000a680c00001678000002",
        ),
        (
            "bomber",
            1,
            &[68],
            "own",
            "none",
            "00010144000a54960000943f000002",
        ),
        (
            "bomber",
            1,
            &[68],
            "neutral",
            "none",
            "00010144000aff5000001278000002",
        ),
        (
            "bomber",
            1,
            &[68],
            "offmap",
            "none",
            "00010144000a94f2ffff1d78000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "enemy",
            "none",
            "0003012d00440069000a680c00001678000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "enemy",
            "shift",
            "0003012d00440069000a680c00001678000001",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "enemy",
            "alt",
            "0003012d00440069000a680c00001678000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "own",
            "none",
            "0003012d00440069000a54960000943f000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "neutral",
            "none",
            "0003012d00440069000aff5000001278000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "offmap",
            "none",
            "0003012d00440069000a94f2ffff1d78000002",
        ),
        (
            "heli",
            1,
            &[156],
            "enemy",
            "none",
            "0001019c000b680c00001678000002000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "enemy",
            "shift",
            "0001019c000b680c00001678000001000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "enemy",
            "alt",
            "0001019c000b680c00001678000002000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "own",
            "none",
            "0001019c000b54960000943f000002000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "neutral",
            "none",
            "0001019c000bff5000001278000002000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "offmap",
            "none",
            "0001019c000b94f2ffff1d78000002000000000000000000000000000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "enemy",
            "none",
            "0002012d0058000a680c00001678000002",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "enemy",
            "shift",
            "0002012d0058000a680c00001678000001",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "enemy",
            "alt",
            "0002012d0058000a680c00001678000002",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "own",
            "none",
            "0002012d0058000a54960000943f000002",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "neutral",
            "none",
            "0002012d0058000aff5000001278000002",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "offmap",
            "none",
            "0002012d0058000a94f2ffff1d78000002",
        ),
        (
            "u88",
            1,
            &[88],
            "enemy",
            "none",
            "00010158000b680c00001678000002000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "enemy",
            "shift",
            "00010158000b680c00001678000001000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "enemy",
            "alt",
            "00010158000b680c00001678000002000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "own",
            "none",
            "00010158000b54960000943f000002000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "neutral",
            "none",
            "00010158000bff5000001278000002000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "offmap",
            "none",
            "00010158000b94f2ffff1d78000002000000000000000000000000000000",
        ),
    ];

    /// **`AIRSTRIKE_REACH_AGREED`**: of [`AIRSTRIKE_REACH`]'s rows, those
    /// where A arms ours' airstrike pick exactly where the original's
    /// `lookup` answers [`crate::play::keys::AIRSTRIKE_ENTRY`].
    const AIRSTRIKE_REACH_AGREED: (usize, usize) = (24, 24);

    /// **`AIRSTRIKE_AGREED`**: of [`AIRSTRIKE_PICK`]'s rows, those ours
    /// mints byte for byte from the armed pick and a press at the point's
    /// pixel.
    const AIRSTRIKE_AGREED: (usize, usize) = (36, 36);

    /// **A's reach against the original's packet** (item 5421, §80.9):
    /// each of [`AIRSTRIKE_REACH`]'s rows, A pressed through [`Event::Key`]
    /// with ctrl held or not, on ours' walk of run1164's game.
    #[test]
    fn a_reaches_the_airstrike_pick_where_the_original_s_lookup_does() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let scene = r.scene(None);
        let c = crate::pinned_camera();
        let v = View {
            sim: Some(r.sim()),
            ..view(&c, &scene, &terrain)
        };
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for (case, who, members, ctrl, answer) in AIRSTRIKE_REACH {
            let mut input = Input {
                selection: members.iter().map(|&o| ObjId { who, o }).collect(),
                building: members == [2022],
                mods: Mods {
                    ctrl,
                    ..Mods::default()
                },
                ..Input::new(who)
            };
            let minted = input.event(1, Event::Key('a'), &v);
            let armed = input.picking == Some(OPTION_AIRSTRIKE);
            let want = answer == crate::play::keys::AIRSTRIKE_ENTRY as i32;
            let row = format!(
                "{case} ctrl {ctrl}: lookup {answer}, ours armed {armed} (placing {:?}, minted {})",
                input.placing,
                minted.is_some()
            );
            if armed == want && minted.is_none() {
                agreed.push(row);
            } else {
                parted.push(row);
            }
        }
        println!("AIRSTRIKE REACH agreed: {agreed:#?}");
        assert_eq!(
            (agreed.len(), AIRSTRIKE_REACH.len()),
            AIRSTRIKE_REACH_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **Y's and E's reach, the original's** (item 5439, §90.3):
    /// `KeyMap::lookup@007d4780(0, key, 0)` on run1164's packet (frame
    /// 4528) and run1484's (frame 676, the Carrier), `airstrike_keys.py`'s
    /// `recall` mode: `(case, who, members, the answers on Y, shift Y, E
    /// and shift E)`, −1 for none.
    type RecallReach = (&'static str, u8, &'static [i16], [i32; 4]);
    const RECALL_REACH: [RecallReach; 11] = [
        ("plane", 1, &[45], [162, 135, -1, 180]),
        ("planes", 1, &[45, 68, 105], [162, 135, -1, 180]),
        ("heli", 1, &[156], [-1, 135, -1, 180]),
        ("plane_heli", 1, &[45, 156], [162, 135, -1, 180]),
        ("u88", 1, &[88], [-1, 135, -1, 180]),
        ("citizen", 1, &[1], [388, 135, -1, 180]),
        ("airport", 1, &[2022], [324, 135, 325, -1]),
        ("citizen0", 0, &[1], [388, 135, -1, 180]),
        ("plane_u88", 1, &[45, 88], [162, 135, -1, 180]),
        ("u88_plane", 1, &[88, 45], [162, 135, -1, 180]),
        ("carrier", 1, &[18], [165, 135, 166, 180]),
    ];

    /// **Options 44, 45 and 46's packages, the original's** (item 5439,
    /// §90.3): `Options::exec@0072c4b0(option, −1, 0)` on each of
    /// [`RECALL_REACH`]'s selections, the package after its size.
    const RECALL_EXEC: [(&str, [&str; 3]); 11] = [
        (
            "plane",
            [
                "0001012d00200000200001000000",
                "0001012d0023",
                "0001012d0023",
            ],
        ),
        (
            "planes",
            [
                "0003012d0044006900200000200001000000",
                "0003012d004400690023",
                "0003012d004400690023",
            ],
        ),
        (
            "heli",
            [
                "0001019c00200000200001000000",
                "0001019c0023",
                "0001019c0023",
            ],
        ),
        (
            "plane_heli",
            [
                "0002012d009c00200000200001000000",
                "0002012d009c0023",
                "0002012d009c0023",
            ],
        ),
        (
            "u88",
            [
                "0001015800200000200001000000",
                "000101580023",
                "000101580023",
            ],
        ),
        (
            "citizen",
            [
                "0001010100200000200001000000",
                "000101010023",
                "000101010023",
            ],
        ),
        (
            "airport",
            [
                "000101e607218000000001000000",
                "000101e60723",
                "000101e60723",
            ],
        ),
        (
            "citizen0",
            [
                "0001000100200000200001000000",
                "000100010023",
                "000100010023",
            ],
        ),
        (
            "plane_u88",
            [
                "0002012d005800200000200001000000",
                "0002012d00580023",
                "0002012d00580023",
            ],
        ),
        (
            "u88_plane",
            [
                "00020158002d00200000200001000000",
                "00020158002d0023",
                "00020158002d0023",
            ],
        ),
        (
            "carrier",
            [
                "0001011200200000200001000000",
                "000101120023",
                "000101120023",
            ],
        ),
    ];

    /// **`RECALL_AGREED`**: of [`RECALL_REACH`]'s 44 rows and
    /// [`RECALL_EXEC`]'s 33, those ours answers as the original does.
    const RECALL_AGREED: (usize, usize) = (77, 77);

    /// **Y and E on the air against the original's packets** (item 5442,
    /// `docs/CLIENT_INPUT.md` §90.4): each of [`RECALL_REACH`]'s keys
    /// pressed through [`Event::Key`] on ours' walk of run1164's game (the
    /// Carrier on a scene of its own, with no walk, as run1484's has it),
    /// ours' package against the original's arm's where `lookup` answers
    /// one of [`crate::play::keys::AIR_KEY_ENTRIES`] and none of either
    /// arm's where it answers another; and each of [`RECALL_EXEC`]'s arms
    /// run on the selection, byte for byte.
    #[test]
    fn y_and_e_on_the_air_against_the_original_s_packets() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let scene = r.scene(None);
        let fleet = Scene {
            units: vec![unit(1, 18, CARRIER, 0, 0, 0)],
            ..Scene::default()
        };
        let c = crate::pinned_camera();
        let hex = |o: Option<Order>| {
            o.map(|o| rondata::commands::encode(&o.2))
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_default()
        };
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for (case, who, members, answers) in RECALL_REACH {
            let carrier = case == "carrier";
            let v = if carrier {
                view(&c, &fleet, &terrain)
            } else {
                View {
                    sim: Some(r.sim()),
                    ..view(&c, &scene, &terrain)
                }
            };
            let fresh = |shift: bool| Input {
                selection: members.iter().map(|&o| ObjId { who, o }).collect(),
                building: members == [2022],
                mods: Mods {
                    shift,
                    ..Mods::default()
                },
                ..Input::new(who)
            };
            let &(_, exec) = RECALL_EXEC.iter().find(|e| e.0 == case).expect("a case");
            let keys = [('y', false), ('y', true), ('e', false), ('e', true)];
            for ((k, shift), answer) in keys.into_iter().zip(answers) {
                let got = hex(fresh(shift).event(1, Event::Key(k), &v));
                let ours_arm = got == exec[0] || got == exec[2];
                let entry = AIR_KEY_ENTRIES.iter().find(|e| e.0 as i32 == answer);
                let ok = match entry {
                    Some(&(e, _)) if e == CARRIER_REPEAT_ENTRY || e == AIRBASE_REPEAT_ENTRY => {
                        got == exec[0]
                    }
                    Some(_) => got == exec[2],
                    None => !ours_arm,
                };
                let row = format!("{case} {k} shift {shift}: lookup {answer}, ours {got:?}");
                if ok {
                    agreed.push(row);
                } else {
                    parted.push(row);
                }
            }
            for (i, want) in exec.into_iter().enumerate() {
                let mut input = fresh(false);
                let got = if i == 0 {
                    hex(input.arm_air_repeat(1, &v))
                } else {
                    hex(input.arm_recall(1, &v))
                };
                let row = format!("{case} exec {}: the original {want}, ours {got}", 44 + i);
                if got == want {
                    agreed.push(row);
                } else {
                    parted.push(row);
                }
            }
        }
        println!("RECALL agreed: {agreed:#?}");
        assert_eq!(
            (agreed.len(), RECALL_REACH.len() * 4 + RECALL_EXEC.len() * 3),
            RECALL_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **A's pick against the original's packet** (item 5421, §80.9): each
    /// of [`AIRSTRIKE_PICK`]'s rows, the pick armed as
    /// `Options::do_airstrike` arms it and pressed at the point's pixel
    /// through [`Event::Press`], the keys held.
    #[test]
    fn the_airstrike_pick_against_the_original_s_packet() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let scene = r.scene(None);
        let cam = |at: Option<(f32, f32)>| match at {
            None => crate::pinned_camera(),
            Some((loc_x, loc_y)) => render::Camera {
                loc_x,
                loc_y,
                ..crate::pinned_camera()
            },
        };
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for (case, who, members, point, keys, want) in AIRSTRIKE_PICK {
            let &(_, at, (x, y), _) = ATTACK_GROUND_POINTS
                .iter()
                .find(|p| p.0 == point)
                .expect("a named point");
            let c = cam(at);
            let v = View {
                sim: Some(r.sim()),
                ..view(&c, &scene, &terrain)
            };
            let mut input = Input {
                selection: members.iter().map(|&o| ObjId { who, o }).collect(),
                ..Input::new(who)
            };
            input.arm_airstrike();
            input.mods = Mods {
                shift: keys.contains("shift"),
                ctrl: false,
                alt: keys.contains("alt"),
            };
            let got = input
                .event(1, Event::Press { x, y }, &v)
                .map(|o| rondata::commands::encode(&o.2))
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_default();
            // `reset` unless shift: the pick stands under shift alone.
            let kept = input.picking == Some(OPTION_AIRSTRIKE);
            let row = format!("{case} {point} {keys}");
            if got == want && kept == keys.contains("shift") {
                agreed.push(row);
            } else {
                parted.push(format!(
                    "{row}: the original {want:?}, ours {got:?} (pick kept {kept})"
                ));
            }
        }
        println!("AIRSTRIKE PICK agreed: {agreed:?}");
        assert_eq!(
            (agreed.len(), AIRSTRIKE_PICK.len()),
            AIRSTRIKE_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// An [`AIRSTRIKE_TARGET`] row: the case, the slot, the selection, the
    /// target `<who>/<id>`, its pixel (`world_to_screen` of its position at
    /// height 0 on the packet's camera), the keys, and the package after its
    /// size; empty where nothing is issued.
    type AirTargetRow = (
        &'static str,
        u8,
        &'static [i16],
        &'static str,
        (i32, i32),
        &'static str,
        &'static str,
    );
    /// **A's pick with the select box on an object, run1164's packet**
    /// (item 5433, §88.1; `tools/recomp/airstrike_keys.py … target`):
    /// `Options::exec@0072c4b0(36, −1, 1)` with the console's select box
    /// at the object's pixel and `mouse_stroke` at its position, five
    /// selections under none and shift, on slot 0's units 5 and 0 and
    /// buildings 2005 and 2000, and slot 1's own 88 and 110.
    const AIRSTRIKE_TARGET: [AirTargetRow; 60] = [
        (
            "plane",
            1,
            &[45],
            "0/5",
            (1522, 680),
            "none",
            "0001012d001c1f000000010000000000000000000000000000000a000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/5",
            (1522, 680),
            "shift",
            "0001012d001c1f000000010000000000000000000000000000000a000000",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "0/5",
            (1522, 680),
            "none",
            "0003012d00440069001c1f000000010000000000000000000000000000000a000000",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "0/5",
            (1522, 680),
            "shift",
            "0003012d00440069001c1f000000010000000000000000000000000000000a000000",
        ),
        (
            "heli",
            1,
            &[156],
            "0/5",
            (1522, 680),
            "none",
            "0001019c001f1f0000000100000002000000",
        ),
        (
            "heli",
            1,
            &[156],
            "0/5",
            (1522, 680),
            "shift",
            "0001019c001f1f0000000100000001000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/5",
            (1522, 680),
            "none",
            "00010158001f1f0000000100000002000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/5",
            (1522, 680),
            "shift",
            "00010158001f1f0000000100000001000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "0/5",
            (1522, 680),
            "none",
            "0002012d0058001c1f000000010000000000000000000000000000000a000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "0/5",
            (1522, 680),
            "shift",
            "0002012d0058001c1f000000010000000000000000000000000000000a000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/0",
            (888, 590),
            "none",
            "0001012d000a981600009879000002",
        ),
        (
            "plane",
            1,
            &[45],
            "0/0",
            (888, 590),
            "shift",
            "0001012d000a981600009879000001",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "0/0",
            (888, 590),
            "none",
            "0003012d00440069000a981600009879000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "0/0",
            (888, 590),
            "shift",
            "0003012d00440069000a981600009879000001",
        ),
        (
            "heli",
            1,
            &[156],
            "0/0",
            (888, 590),
            "none",
            "0001019c000b981600009879000002000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "0/0",
            (888, 590),
            "shift",
            "0001019c000b981600009879000001000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/0",
            (888, 590),
            "none",
            "00010158000b981600009879000002000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/0",
            (888, 590),
            "shift",
            "00010158000b981600009879000001000000000000000000000000000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "0/0",
            (888, 590),
            "none",
            "0002012d0058000a981600009879000002",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "0/0",
            (888, 590),
            "shift",
            "0002012d0058000a981600009879000001",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2005",
            (888, 480),
            "none",
            "0001012d000ae0130000e076000002",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2005",
            (888, 480),
            "shift",
            "0001012d000ae0130000e076000001",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "0/2005",
            (888, 480),
            "none",
            "0003012d00440069000ae0130000e076000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "0/2005",
            (888, 480),
            "shift",
            "0003012d00440069000ae0130000e076000001",
        ),
        (
            "heli",
            1,
            &[156],
            "0/2005",
            (888, 480),
            "none",
            "0001019c000be0130000e076000002000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "0/2005",
            (888, 480),
            "shift",
            "0001019c000be0130000e076000001000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2005",
            (888, 480),
            "none",
            "00010158000be0130000e076000002000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2005",
            (888, 480),
            "shift",
            "00010158000be0130000e076000001000000000000000000000000000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "0/2005",
            (888, 480),
            "none",
            "0002012d0058000ae0130000e076000002",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "0/2005",
            (888, 480),
            "shift",
            "0002012d0058000ae0130000e076000001",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2000",
            (1130, 541),
            "none",
            "0001012d000a601800006075000002",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2000",
            (1130, 541),
            "shift",
            "0001012d000a601800006075000001",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "0/2000",
            (1130, 541),
            "none",
            "0003012d00440069000a601800006075000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "0/2000",
            (1130, 541),
            "shift",
            "0003012d00440069000a601800006075000001",
        ),
        (
            "heli",
            1,
            &[156],
            "0/2000",
            (1130, 541),
            "none",
            "0001019c000b601800006075000002000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "0/2000",
            (1130, 541),
            "shift",
            "0001019c000b601800006075000001000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2000",
            (1130, 541),
            "none",
            "00010158000b601800006075000002000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2000",
            (1130, 541),
            "shift",
            "00010158000b601800006075000001000000000000000000000000000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "0/2000",
            (1130, 541),
            "none",
            "0002012d0058000a601800006075000002",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "0/2000",
            (1130, 541),
            "shift",
            "0002012d0058000a601800006075000001",
        ),
        (
            "plane",
            1,
            &[45],
            "1/88",
            (1588, 890),
            "none",
            "0001012d001c62000000010000000000000000000000000000000a000000",
        ),
        (
            "plane",
            1,
            &[45],
            "1/88",
            (1588, 890),
            "shift",
            "0001012d001c62000000010000000000000000000000000000000a000000",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "1/88",
            (1588, 890),
            "none",
            "0003012d00440069001c62000000010000000000000000000000000000000a000000",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "1/88",
            (1588, 890),
            "shift",
            "0003012d00440069001c62000000010000000000000000000000000000000a000000",
        ),
        (
            "heli",
            1,
            &[156],
            "1/88",
            (1588, 890),
            "none",
            "0001019c001f620000000100000002000000",
        ),
        (
            "heli",
            1,
            &[156],
            "1/88",
            (1588, 890),
            "shift",
            "0001019c001f620000000100000001000000",
        ),
        (
            "u88",
            1,
            &[88],
            "1/88",
            (1588, 890),
            "none",
            "00010158001f620000000100000002000000",
        ),
        (
            "u88",
            1,
            &[88],
            "1/88",
            (1588, 890),
            "shift",
            "00010158001f620000000100000001000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "1/88",
            (1588, 890),
            "none",
            "0002012d0058001c62000000010000000000000000000000000000000a000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "1/88",
            (1588, 890),
            "shift",
            "0002012d0058001c62000000010000000000000000000000000000000a000000",
        ),
        (
            "plane",
            1,
            &[45],
            "1/110",
            (1081, 652),
            "none",
            "0001012d000a8e1a0000c078000002",
        ),
        (
            "plane",
            1,
            &[45],
            "1/110",
            (1081, 652),
            "shift",
            "0001012d000a8e1a0000c078000001",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "1/110",
            (1081, 652),
            "none",
            "0003012d00440069000a8e1a0000c078000002",
        ),
        (
            "planes",
            1,
            &[45, 68, 105],
            "1/110",
            (1081, 652),
            "shift",
            "0003012d00440069000a8e1a0000c078000001",
        ),
        (
            "heli",
            1,
            &[156],
            "1/110",
            (1081, 652),
            "none",
            "0001019c000b8e1a0000c078000002000000000000000000000000000000",
        ),
        (
            "heli",
            1,
            &[156],
            "1/110",
            (1081, 652),
            "shift",
            "0001019c000b8e1a0000c078000001000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "1/110",
            (1081, 652),
            "none",
            "00010158000b8e1a0000c078000002000000000000000000000000000000",
        ),
        (
            "u88",
            1,
            &[88],
            "1/110",
            (1081, 652),
            "shift",
            "00010158000b8e1a0000c078000001000000000000000000000000000000",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "1/110",
            (1081, 652),
            "none",
            "0002012d0058000a8e1a0000c078000002",
        ),
        (
            "plane_u88",
            1,
            &[45, 88],
            "1/110",
            (1081, 652),
            "shift",
            "0002012d0058000a8e1a0000c078000001",
        ),
    ];

    /// **`AIRSTRIKE_TARGET_AGREED`**: of [`AIRSTRIKE_TARGET`]'s rows, those
    /// ours mints byte for byte from the armed pick and a press at the
    /// row's pixel. As found (item 5433): ours has no target arm, 0. Item
    /// 5437 (§88.4): the daemon's pick and the arms, on the packet's own
    /// camera, 20 (the ten rows on `0/5` and the ten on `1/88`); the 40
    /// left part only in the point, the tool's stroke at the object's
    /// position where ours reads the ground under its height-0 pixel.
    const AIRSTRIKE_TARGET_AGREED: (usize, usize) = (20, 60);

    /// **A's pick on an object against the original's packet** (item
    /// 5433, §88.1): each of [`AIRSTRIKE_TARGET`]'s rows, the pick armed
    /// and pressed at the row's pixel through [`Event::Press`] under the
    /// pinned camera (run1164's own).
    #[test]
    fn the_airstrike_pick_on_an_object_against_the_original_s_packet() {
        let Some((agreed, parted)) = air_target_rows(&AIRSTRIKE_TARGET) else {
            return;
        };
        println!("AIRSTRIKE TARGET agreed: {agreed:?}");
        println!("AIRSTRIKE TARGET parted: {parted:#?}");
        assert_eq!(
            (agreed.len(), AIRSTRIKE_TARGET.len()),
            AIRSTRIKE_TARGET_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **A's pick at war, run1164's packet** (item 5435, §88.3;
    /// `tools/recomp/airstrike_keys.py … war`): slot 0 is at war with slot 1
    /// (`LeaderData::diplos` 0 both ways), and the console's select box is at
    /// each of slot 0's 21 objects on the view, under no modifier, for the
    /// plane `45` and the Artillery `88`. The box names what the original's
    /// bounding volumes name: an enemy on four pixels (6 → 7, 12 → 10,
    /// 13 → 2000, 2006 → 2000), slot 1's own on three (3 → 54, 5 → 31,
    /// 2002 → 54), nothing on the rest.
    const AIRSTRIKE_WAR: [AirTargetRow; 42] = [
        (
            "plane",
            1,
            &[45],
            "0/0",
            (888, 590),
            "none",
            "0001012d000a981600009879000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/0",
            (888, 590),
            "none",
            "00010158000b981600009879000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/1",
            (1084, 243),
            "none",
            "0001012d000a68100000886e000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/1",
            (1084, 243),
            "none",
            "00010158000b68100000886e000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2",
            (1039, 190),
            "none",
            "0001012d000a880e0000c86d000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2",
            (1039, 190),
            "none",
            "00010158000b880e0000c86d000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/3",
            (1250, 665),
            "none",
            "0001012d001c36000000010000000000000000000000000000000a000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/3",
            (1250, 665),
            "none",
            "00010158001f360000000100000002000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/4",
            (1280, 590),
            "none",
            "0001012d000a781b0000b874000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/4",
            (1280, 590),
            "none",
            "00010158000b781b0000b874000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/5",
            (1522, 680),
            "none",
            "0001012d001c1f000000010000000000000000000000000000000a000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/5",
            (1522, 680),
            "none",
            "00010158001f1f0000000100000002000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/6",
            (1062, 178),
            "none",
            "0001012d001c07000000000000000000000000000000000000000a000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/6",
            (1062, 178),
            "none",
            "000101580007880e0000386d00000000000000000000010200ff00",
        ),
        (
            "plane",
            1,
            &[45],
            "0/7",
            (1084, 280),
            "none",
            "0001012d000a58110000786f000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/7",
            (1084, 280),
            "none",
            "00010158000b58110000786f000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/8",
            (956, 684),
            "none",
            "0001012d000ac8190000187b000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/8",
            (956, 684),
            "none",
            "00010158000bc8190000187b000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/9",
            (1371, 469),
            "none",
            "0001012d000a981900009870000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/9",
            (1371, 469),
            "none",
            "00010158000b981900009870000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/10",
            (1009, 771),
            "none",
            "0001012d000a981c0000987c000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/10",
            (1009, 771),
            "none",
            "00010158000b981c0000987c000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/11",
            (767, 529),
            "none",
            "0001012d000a981300009879000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/11",
            (767, 529),
            "none",
            "00010158000b981300009879000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/12",
            (1009, 650),
            "none",
            "0001012d001c0a000000000000000000000000000000000000000a000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/12",
            (1009, 650),
            "none",
            "0001015800040a000000000000000000000002000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/13",
            (1250, 409),
            "none",
            "0001012d001cd0070000000000000000000000000000000000000a000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/13",
            (1250, 409),
            "none",
            "000101580004d0070000000000000000000002000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2000",
            (1130, 541),
            "none",
            "0001012d000a601800006075000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2000",
            (1130, 541),
            "none",
            "00010158000b601800006075000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2001",
            (1130, 224),
            "none",
            "0001012d000a80100000806d000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2001",
            (1130, 224),
            "none",
            "00010158000b80100000806d000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2002",
            (1280, 661),
            "none",
            "0001012d001c36000000010000000000000000000000000000000a000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2002",
            (1280, 661),
            "none",
            "00010158001f360000000100000002000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2003",
            (1371, 586),
            "none",
            "0001012d000a801c00008073000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2003",
            (1371, 586),
            "none",
            "00010158000b801c00008073000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2004",
            (1492, 646),
            "none",
            "0001012d000a801f00008073000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2004",
            (1492, 646),
            "none",
            "00010158000b801f00008073000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2005",
            (888, 480),
            "none",
            "0001012d000ae0130000e076000002",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2005",
            (888, 480),
            "none",
            "00010158000be0130000e076000002000000000000000000000000000000",
        ),
        (
            "plane",
            1,
            &[45],
            "0/2006",
            (1009, 405),
            "none",
            "0001012d001cd0070000000000000000000000000000000000000a000000",
        ),
        (
            "u88",
            1,
            &[88],
            "0/2006",
            (1009, 405),
            "none",
            "000101580004d0070000000000000000000002000000",
        ),
    ];

    /// **`AIRSTRIKE_WAR_AGREED`**: of [`AIRSTRIKE_WAR`]'s rows, those ours
    /// mints byte for byte. As found (item 5435): ours patrols on every
    /// row, 0. Item 5437 (§88.4): 13, every row on the seven pixels the box
    /// names an object on but `u88 0/6`, whose `move_to` (the unseen 7)
    /// parts in its point alone, as do the 28 rows on nothing.
    const AIRSTRIKE_WAR_AGREED: (usize, usize) = (13, 42);

    /// **A's pick at war against the original's packet** (item 5435,
    /// §88.3): [`AIRSTRIKE_WAR`]'s rows through [`air_target_rows`].
    #[test]
    fn the_airstrike_pick_at_war_against_the_original_s_packet() {
        let Some((agreed, parted)) = air_target_rows(&AIRSTRIKE_WAR) else {
            return;
        };
        println!("AIRSTRIKE WAR agreed: {agreed:?}");
        println!("AIRSTRIKE WAR parted: {parted:#?}");
        assert_eq!(
            (agreed.len(), AIRSTRIKE_WAR.len()),
            AIRSTRIKE_WAR_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// Each of `rows`, the pick armed and pressed at the row's pixel
    /// through [`Event::Press`] under the pinned camera (run1164's own):
    /// the rows ours mints byte for byte, and those it parts on with both
    /// sides' bytes. `None` where run1164 is not on disk.
    fn air_target_rows(rows: &[AirTargetRow]) -> Option<(Vec<String>, Vec<String>)> {
        let r = run1164_walk()?;
        let terrain = r.terrain();
        // The packet's own camera, which `right_drag.pixel` projected the
        // rows' pixels on (item 5437: the pinned camera stood ~3,600 world
        // units off in `loc_x`, and every point parted by it).
        let c = run1164_camera();
        let unit_volumes = std::sync::Arc::new(unit_volumes()?);
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for &(case, who, members, target, (x, y), keys, want) in rows {
            // The window's own: the seat's sight, the install's volumes,
            // and the packet's display reveal (`semaphore` 0x02, §88.4).
            let scene = r.scene(Some(who));
            let v = View {
                sim: Some(r.sim()),
                ..view(&c, &scene, &terrain)
            };
            let mut input = Input {
                selection: members.iter().map(|&o| ObjId { who, o }).collect(),
                volumes: unit_volumes.clone(),
                reveal: true,
                ..keyed_input(&scene, who)?
            };
            input.arm_airstrike();
            input.mods = Mods {
                shift: keys.contains("shift"),
                ..Mods::default()
            };
            let got = input
                .event(1, Event::Press { x, y }, &v)
                .map(|o| rondata::commands::encode(&o.2))
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_default();
            let row = format!("{case} {target} {keys}");
            if got == want {
                agreed.push(row);
            } else {
                parted.push(format!("{row}: the original {want:?}, ours {got:?}"));
            }
        }
        Some((agreed, parted))
    }

    /// **V's reach on run1164's packet** (item 5433, §88.2):
    /// `KeyMap::lookup@007d4780(0, V, 0)` with shift held or not, on
    /// eight selections (`tools/recomp/airstrike_keys.py … repair`): the
    /// citizen `1` of slot 1 and of slot 0 (each its own seat), the plane
    /// `45`, the Artillery `88`, the Airport `2022`, the helicopter `156`,
    /// and the citizen with the Artillery in both orders. 392 is
    /// `KEYMAP_OPTION_REPAIR`; −1 none.
    const REPAIR_REACH: [AirReachRow; 16] = [
        ("citizen", 1, &[1], false, 392),
        ("citizen", 1, &[1], true, -1),
        ("citizen0", 0, &[1], false, 392),
        ("citizen0", 0, &[1], true, -1),
        ("plane", 1, &[45], false, -1),
        ("plane", 1, &[45], true, -1),
        ("u88", 1, &[88], false, -1),
        ("u88", 1, &[88], true, -1),
        ("airport", 1, &[2022], false, -1),
        ("airport", 1, &[2022], true, -1),
        ("heli", 1, &[156], false, -1),
        ("heli", 1, &[156], true, -1),
        ("citizen_u88", 1, &[1, 88], false, 392),
        ("citizen_u88", 1, &[1, 88], true, -1),
        ("u88_citizen", 1, &[88, 1], false, 392),
        ("u88_citizen", 1, &[88, 1], true, -1),
    ];

    /// **`REPAIR_REACH_AGREED`**: of [`REPAIR_REACH`]'s rows (the bool is
    /// shift), those where V arms ours' Repair pick exactly where the
    /// original's `lookup` answers [`crate::play::keys::REPAIR_ENTRY`]
    /// (`do_repair(0)` arms on each such row: the slot's own selection,
    /// of units, counting a citizen).
    const REPAIR_REACH_AGREED: (usize, usize) = (16, 16);

    /// **V against the original's packet** (item 5433, §88.2): each of
    /// [`REPAIR_REACH`]'s rows, V pressed through [`Event::Key`] (shift
    /// typed as a capital) on ours' walk of run1164's game, from a seat
    /// with the Attack pick armed, which the key's `Options::exec` clears.
    #[test]
    fn v_reaches_the_repair_pick_where_the_original_s_lookup_does() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let terrain = r.terrain();
        let scene = r.scene(None);
        let c = crate::pinned_camera();
        let v = View {
            sim: Some(r.sim()),
            ..view(&c, &scene, &terrain)
        };
        let (mut agreed, mut parted) = (Vec::new(), Vec::new());
        for (case, who, members, shift, answer) in REPAIR_REACH {
            let mut input = Input {
                selection: members.iter().map(|&o| ObjId { who, o }).collect(),
                building: members == [2022],
                mods: Mods {
                    shift,
                    ..Mods::default()
                },
                ..Input::new(who)
            };
            let minted = input.event(1, Event::Key(if shift { 'V' } else { 'v' }), &v);
            let armed = input.picking == Some(OPTION_REPAIR);
            let want = answer == crate::play::keys::REPAIR_ENTRY as i32;
            let row = format!(
                "{case} shift {shift}: lookup {answer}, ours armed {armed} (picking {:?}, placing {:?}, minted {})",
                input.picking,
                input.placing,
                minted.is_some()
            );
            if armed == want && minted.is_none() && (want || input.picking.is_none()) {
                agreed.push(row);
            } else {
                parted.push(row);
            }
        }
        println!("REPAIR REACH agreed: {agreed:#?}");
        assert_eq!(
            (agreed.len(), REPAIR_REACH.len()),
            REPAIR_REACH_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **A plane off the map still patrols** (item 5413, §77.10, F10):
    /// [`MINIMAP_RIGHT`]'s 18 rows on ours' walk of run1164's game at the
    /// packet's frame, where the Bomber `1/45` has left the map and its
    /// slot is open. `GroupData::count(COUNT_DOMAIN, 4)` asks every open
    /// member, so the original patrolled it; ours read the scene's members,
    /// those on the map, and minted the move on the 12 plane and mixed
    /// rows (`A_PLANE_OFF_THE_MAP_AGREED` was 6 of 18).
    const A_PLANE_OFF_THE_MAP_AGREED: (usize, usize) = (18, 18);

    #[test]
    fn a_plane_off_the_map_still_patrols_from_the_minimap() {
        let Some(r) = run1164_walk() else {
            return;
        };
        let (plane, land) = (ObjId { who: 1, o: 45 }, ObjId { who: 1, o: 0 });
        let terrain = r.terrain();
        let scene = r.scene(None);
        let sim = r.sim();
        let stands = |id: ObjId| {
            let u = sim
                .units
                .iter()
                .rposition(|u| u.owner == id.who && u.index == id.o)
                .unwrap_or_else(|| panic!("{id:?} stands in the walk"));
            let unit = &sim.units[u];
            (
                unit.ty.map(|t| t as i32 + rondata::load::BASE_UNITTYPES),
                unit.open(),
                unit.on_map,
            )
        };
        println!(
            "RUN1164 WALK at {}: 1/45 {:?}, 1/0 {:?}",
            r.frame(),
            stands(plane),
            stands(land)
        );
        let (_, open, on_map) = stands(plane);
        assert_eq!((open, on_map), (true, false), "1/45 open and off the map");
        assert!(!scene.units.iter().any(|u| u.id == plane));
        let c = crate::pinned_camera();
        let v = View {
            sim: Some(sim),
            ..view(&c, &scene, &terrain)
        };
        let (mut agreed, mut parted) = (0, Vec::new());
        for (case, keys, want) in MINIMAP_RIGHT {
            let selection = match case {
                "plane" => vec![plane],
                "land" => vec![land],
                _ => vec![plane, land],
            };
            let mods = Mods {
                shift: keys.contains("shift"),
                ctrl: keys.contains("ctrl"),
                alt: keys.contains("alt"),
            };
            let mut input = Input {
                selection,
                mods,
                ..Input::new(1)
            };
            let got = input
                .event(1, Event::map_right_click(36842, 16523), &v)
                .map(|o| rondata::commands::encode(&o.2))
                .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
                .unwrap_or_default();
            if got == want {
                agreed += 1;
            } else {
                parted.push(format!("{case} {keys}: the original {want}, ours {got}"));
            }
        }
        assert_eq!(
            (agreed, MINIMAP_RIGHT.len()),
            A_PLANE_OFF_THE_MAP_AGREED,
            "the rows ours parts on: {parted:#?}"
        );
    }

    /// **`INPUT_TURNS`** (item 4302, `docs/CLIENT_INPUT.md` §36): of the
    /// recorded packages holding two issues or more, those the layer mints
    /// byte for byte from one turn's events through the HUD
    /// ([`crate::hud::turn`]). Seen red pinned (0, 9).
    const INPUT_TURNS: (usize, usize) = (9, 9);
    /// The turns by `(kind, issues)`: all nine are the 2017 sample's, play
    /// 0, slot 3, one issue repeated behind §20's empty `group`.
    const TURN_KINDS: &[((&str, usize), usize)] = &[
        (("gather_point", 2), 3),
        (("move_to", 2), 3),
        (("queue_up", 2), 2),
        (("queue_up", 3), 1),
    ];
    /// The minted turns written as a file (`recgame::minted_packages` over
    /// the sample's header, the paused pair inside its recorded pause) and
    /// read back: each turn's package, its frame and its bytes, the
    /// recording's. Seen red pinned 0.
    const TURNS_WRITTEN: usize = 9;

    /// **Two issues in one turn, from the layer** (item 4302): each
    /// recorded package of two issues or more, its selection the package's
    /// group (or for an empty group the slot's last full one) and the
    /// layer's [`Sent`] the slot's last before it; then one turn of events,
    /// one per issue: a roster button's press for a `queue_up`, a minimap
    /// press for a `move_to` (the shift for `QUEUE_LAST`) and for a
    /// building's `gather_point`. The turn's one package equals the
    /// recording's byte for byte, the camera aside.
    #[test]
    fn minted_turns_equal_the_recordings() {
        let files = recordings_on_disk();
        let (Ok(r), Some(roster)) = (lobby(), install_roster()) else {
            println!("skipping: no lobby or no install");
            return;
        };
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let template = r.scene(None).buildings[0];
        drop(r);
        let roster = std::sync::Arc::new(roster);
        let terrain = TerrainScene {
            width: 256,
            height: 256,
            ..TerrainScene::default()
        };
        let c = crate::pinned_camera();
        let (mut minted, mut all) = (0, 0);
        let mut kinds: std::collections::BTreeMap<(&str, usize), usize> = Default::default();
        let mut written = 0;
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            // The minted turns, and the recorded package each stands for.
            let mut ours: Vec<(Order, Vec<u8>)> = Vec::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> = cmds
                    .iter()
                    .filter(|c| rondata::input::is_input(c))
                    .cloned()
                    .collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                let heads: Vec<&Command> = kept
                    .iter()
                    .filter(|c| !matches!(c, Command::Group { .. }))
                    .collect();
                if heads.len() < 2 {
                    continue;
                }
                all += 1;
                *kinds.entry((heads[0].name(), heads.len())).or_default() += 1;
                assert!(
                    heads.iter().all(|h| h.name() == heads[0].name()),
                    "one kind a turn"
                );
                let ids: Vec<ObjId> = objects.iter().map(|&o| ObjId { who, o }).collect();
                let (scene, building, mods) = match *heads[0] {
                    Command::QueueUp { unit, .. } => {
                        let at = roster.trained_at(unit).first().copied();
                        let buildings = ids
                            .iter()
                            .map(|&id| {
                                let mut b = template;
                                (b.id, b.owner, b.ty, b.active) = (id, who, at, true);
                                b
                            })
                            .collect();
                        let s = Scene {
                            buildings,
                            ..Scene::default()
                        };
                        (s, true, Mods::default())
                    }
                    Command::GatherPoint { add_to_end, .. } => {
                        let buildings = ids
                            .iter()
                            .map(|&id| {
                                let mut b = template;
                                (b.id, b.owner, b.ty, b.active) = (id, who, None, true);
                                b
                            })
                            .collect();
                        let s = Scene {
                            buildings,
                            ..Scene::default()
                        };
                        let shift = add_to_end != 0;
                        (
                            s,
                            true,
                            Mods {
                                shift,
                                ..Mods::default()
                            },
                        )
                    }
                    Command::MoveTo { queued, .. } => {
                        let units = objects
                            .iter()
                            .map(|&o| unit(who, o, SCOUT_TYPE, 0, 0, 0))
                            .collect();
                        let s = Scene {
                            units,
                            ..Scene::default()
                        };
                        let shift = i32::from(queued) == QUEUE_LAST;
                        let alt = i32::from(queued) == QUEUE_FIRST;
                        (
                            s,
                            false,
                            Mods {
                                shift,
                                alt,
                                ..Mods::default()
                            },
                        )
                    }
                    _ => panic!("a turn of a kind this test does not press: {kept:?}"),
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input {
                    roster: roster.clone(),
                    building,
                    selection: ids.clone(),
                    mods,
                    ..Input::new(who)
                };
                input.sent = sent_for(&before, &scene);
                let events: Vec<Event> = heads
                    .iter()
                    .map(|h| match **h {
                        Command::QueueUp { unit, .. } => {
                            let b = crate::hud::roster_menu(&input, &scene, None, HUD_SIZE)
                                .into_iter()
                                .find(|b| b.ev == Event::Train(unit))
                                .expect("the roster offers the type");
                            let (x, y) = b.rect.centre();
                            Event::Press { x, y }
                        }
                        Command::GatherPoint { x, y, .. } => Event::map_right_click(x, y),
                        Command::MoveTo { to_x, to_y, .. } => Event::map_right_click(to_x, to_y),
                        _ => unreachable!(),
                    })
                    .collect();
                let got = crate::hud::turn(&mut input, HUD_SIZE, p.frame, &events, &v);
                let bytes = rondata::commands::encode(&kept);
                let whole = got.as_ref().is_some_and(|o| {
                    o.2 == kept
                        && rondata::commands::encode(&o.2) == bytes
                        && (kept.len() < cmds.len() || bytes == p.data)
                });
                println!(
                    "TURN {} f{} play {} {} issues of {}: minted {whole}",
                    f.file_name().unwrap().to_string_lossy(),
                    p.frame,
                    p.play,
                    heads.len(),
                    heads[0].name()
                );
                if whole {
                    minted += 1;
                    ours.push((got.unwrap(), bytes));
                }
            }
            if ours.is_empty() {
                continue;
            }
            // The file: the turns on their frames, the paused ones inside
            // the recorded pause, over the recording's own header.
            let mut script: Vec<Order> = Vec::new();
            for (o, _) in &ours {
                let held = script.last().is_some_and(|l| l.0 == o.0);
                if held {
                    let first = script.iter().rposition(|l| l.0 != o.0).map_or(0, |k| k + 1);
                    if !matches!(script[first].2[..], [Command::Pause { state: 1 }]) {
                        script.insert(first, (o.0, o.1, vec![Command::Pause { state: 1 }]));
                    }
                }
                if let Some(l) = script.last()
                    && l.0 != o.0
                    && script
                        .iter()
                        .any(|q| q.0 == l.0 && matches!(q.2[..], [Command::Pause { state: 1 }]))
                {
                    let f0 = l.0;
                    script.push((f0, o.1, vec![Command::Pause { state: 0 }]));
                }
                script.push(o.clone());
            }
            let lastf = rec.packages.last().unwrap().frame;
            let mut w = rec.clone();
            w.packages = rondata::recgame::minted_packages(
                Input::default().leader_options(0),
                &script,
                lastf,
            )
            .unwrap();
            let back = rondata::recgame::parse(&rondata::recgame::write(&w), "turns").unwrap();
            for (o, bytes) in &ours {
                let found = back
                    .packages
                    .iter()
                    .any(|q| q.frame == o.0 && q.play == o.1 && q.data == *bytes);
                written += usize::from(found);
            }
        }
        let kinds: Vec<((&str, usize), usize)> = kinds.into_iter().collect();
        println!("TURNS {minted} of {all}; {kinds:?}; written {written}");
        assert_eq!(kinds, TURN_KINDS);
        assert_eq!((minted, all), INPUT_TURNS);
        assert_eq!(written, TURNS_WRITTEN);
    }

    /// **The census of `gather_point` on an object** (item 4301,
    /// `docs/CLIENT_INPUT.md` §11.4): every recorded `gather_point` with
    /// `action` 1 to 3, by `(action, orders in its package)`. All 24 are
    /// the 2017 sample's, slot 3's on play 0, each with its `group` alone,
    /// so none is a two-issue turn's. Seen red pinned with action 3's 12
    /// as 11.
    const GATHER_POINTS_ON_AN_OBJECT: &[((i32, usize), usize)] =
        &[((1, 2), 9), ((2, 2), 3), ((3, 2), 12)];
    /// Of them, the heads the layer mints byte for byte from a scene that
    /// holds the object the head names: for actions 1 and 2 a building at
    /// the recorded point, the issuer's own or an enemy's; for action 3 one
    /// of the issuer's units whose captain is the recorded `x`, `y` being
    /// the issuer's slot. Seen red with the action-3 arm minting
    /// `(o, who)` of the unit pressed in place of its captain: 12 of 24,
    /// every action 3 parted (the unit is `o` 900, its captain the
    /// recorded `x`).
    const GATHER_POINTS_MINTED: (usize, usize) = (24, 24);

    #[test]
    fn gather_points_on_an_object_on_disk() {
        let files = recordings_on_disk();
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let terrain = r.terrain();
        let template = r.scene(None).buildings[0];
        drop(r);
        let c = crate::pinned_camera();
        let mut by: std::collections::BTreeMap<(i32, usize), usize> = Default::default();
        let (mut minted, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let who = console_who(&rec);
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                for c0 in &kept {
                    let &Command::GatherPoint {
                        x,
                        y,
                        action,
                        add_to_end,
                    } = c0
                    else {
                        continue;
                    };
                    if action == 0 {
                        continue;
                    }
                    *by.entry((action, kept.len())).or_default() += 1;
                    all += 1;
                    // The selection: a building of the issuer's that trains,
                    // hidden from the looks so the press names only the
                    // object below.
                    let mut sel = template;
                    (sel.id, sel.owner) = (ObjId { who, o: 2000 }, who);
                    (sel.trains, sel.seen) = (true, false);
                    let enemy_slot = (who + 1) % 5;
                    let mut scene = Scene {
                        buildings: vec![sel],
                        leaders: vec![sim::observe::LeaderScene {
                            who,
                            enemies: vec![enemy_slot],
                            ..leader_scene(who)
                        }],
                        ..Scene::default()
                    };
                    let at = if action == 3 {
                        let mut u = unit(who, 900, 0x36, 0, 0, 0);
                        u.captain = x as i16;
                        u.pos = template.pos;
                        let at = (u.pos, u.z);
                        scene.units.push(u);
                        at
                    } else {
                        let mut b = template;
                        let owner = if action == 2 { enemy_slot } else { who };
                        (b.id, b.owner, b.seen, b.trains) = (
                            ObjId {
                                who: owner,
                                o: 2001,
                            },
                            owner,
                            true,
                            false,
                        );
                        b.pos = Pos { x, y };
                        scene.buildings.push(b);
                        (b.pos, b.z)
                    };
                    let v = view(&c, &scene, &terrain);
                    let (px, py) = v.pixel(at.0.x, at.0.y, at.1);
                    let input = Input {
                        selection: vec![sel.id],
                        building: true,
                        mods: Mods {
                            shift: add_to_end != 0,
                            ..Mods::default()
                        },
                        // Seated on the slot, as the other census mints
                        // are: the layer's `player` is the slot its looks
                        // read, and the head carries no play.
                        ..Input::new(who)
                    };
                    let got = input
                        .clone()
                        .event(p.frame, Event::RightPress { x: px, y: py }, &v)
                        .map(|o| o.2);
                    let whole = got.as_ref().is_some_and(|g| {
                        g.len() == 2
                            && g[1] == *c0
                            && rondata::commands::encode(&g[1..])
                                == rondata::commands::encode(std::slice::from_ref(c0))
                    });
                    println!(
                        "GP {} f{} play {} who {who} ({x}, {y}) action {action}; {} in the package; minted {whole}",
                        f.file_name().unwrap().to_string_lossy(),
                        p.frame,
                        p.play,
                        kept.len()
                    );
                    if action == 3 {
                        assert_eq!(y, i32::from(who), "action 3 names the issuer's slot");
                    }
                    minted += usize::from(whole);
                }
            }
        }
        let by: Vec<((i32, usize), usize)> = by.into_iter().collect();
        println!("GP BY {by:?}; minted {minted} of {all}");
        assert_eq!(by, GATHER_POINTS_ON_AN_OBJECT);
        assert_eq!((minted, all), GATHER_POINTS_MINTED);
    }

    /// A leader record with nothing in it but its slot.
    fn leader_scene(who: u8) -> sim::observe::LeaderScene {
        sim::observe::LeaderScene {
            who,
            tribe: 0,
            nation: String::new(),
            ages: 0,
            bucket: [0; 6],
            income: [0; 6],
            over_cap: [false; 6],
            control: 0,
            pop_cap: 0,
            market: [None; 6],
            enemies: vec![],
            available: [false; 6],
        }
    }

    /// **The gather arm on an object** (item 4301, `docs/CLIENT_INPUT.md`
    /// §11.4): with a building selected that trains, a right press on
    /// one's own building is `action` 1 at its position, on an enemy's 2,
    /// on another slot's at peace 1; on one's own unit 3 with its captain
    /// and the slot; on an enemy unit the ground, `action` 0, since the
    /// second look is the slot's own. Refused: the selected building
    /// itself (unless the profile's `prefs & 0x202`), and an active
    /// University of one's own for a city (an unfinished one is named).
    #[test]
    fn minted_a_gather_point_on_an_object_as_the_original() {
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let terrain = r.terrain();
        let template = r.scene(None).buildings[0];
        drop(r);
        let c = crate::pinned_camera();
        let mut sel = template;
        (sel.id, sel.owner, sel.trains, sel.village) = (ObjId { who: 0, o: 2000 }, 0, true, true);
        let far = Pos {
            x: template.pos.x + 6 * 768,
            y: template.pos.y,
        };
        let mut other = template;
        (other.trains, other.village, other.pos) = (false, false, far);
        let building = |who: u8, o: i16| {
            let mut b = other;
            (b.id, b.owner) = (ObjId { who, o }, who);
            b
        };
        let leaders = vec![sim::observe::LeaderScene {
            enemies: vec![1],
            ..leader_scene(0)
        }];
        let press = |scene: &Scene, prefs: u32, mods: Mods, at: (Pos, i32)| {
            let v = view(&c, scene, &terrain);
            let (px, py) = v.pixel(at.0.x, at.0.y, at.1);
            let input = Input {
                selection: vec![sel.id],
                building: true,
                mods,
                prefs: rondata::prefs::Prefs {
                    prefs,
                    ..rondata::prefs::Prefs::FRESH
                },
                ..Input::new(0)
            };
            input
                .clone()
                .event(1, Event::RightPress { x: px, y: py }, &v)
                .map(|o| o.2[1].clone())
        };
        let fresh = rondata::prefs::DEFAULT_PREFS;
        let none = Mods::default();
        let gp = |x: i32, y: i32, action: i32, add_to_end: i32| Command::GatherPoint {
            x,
            y,
            action,
            add_to_end,
        };
        let with = |extra: Vec<sim::observe::BuildingScene>,
                    units: Vec<sim::observe::UnitScene>| {
            let mut buildings = vec![sel];
            buildings.extend(extra);
            Scene {
                buildings,
                units,
                leaders: leaders.clone(),
                ..Scene::default()
            }
        };
        let on = |b: &sim::observe::BuildingScene| (b.pos, b.z);
        // A building of one's own, an enemy's, and one at peace.
        for (who, action) in [(0, 1), (1, 2), (2, 1)] {
            let b = building(who, 2001);
            let s = with(vec![b], vec![]);
            assert_eq!(
                press(&s, fresh, none, on(&b)),
                Some(gp(far.x, far.y, action, 0)),
                "slot {who}"
            );
        }
        // Shift or ctrl: `add_to_end` 1 on every arm.
        let b = building(1, 2001);
        let s = with(vec![b], vec![]);
        for mods in [
            Mods {
                shift: true,
                ..none
            },
            Mods { ctrl: true, ..none },
        ] {
            assert_eq!(press(&s, fresh, mods, on(&b)), Some(gp(far.x, far.y, 2, 1)));
        }
        // One's own unit: its captain and the slot. An enemy's: the ground.
        let mut u = unit(0, 31, 0x36, far.x, 0, 0);
        (u.pos, u.captain) = (far, 27);
        let s = with(vec![], vec![u.clone()]);
        assert_eq!(press(&s, fresh, none, (u.pos, u.z)), Some(gp(27, 0, 3, 0)));
        let mut e = u.clone();
        (e.id, e.owner) = (ObjId { who: 1, o: 31 }, 1);
        let at = (e.pos, e.z);
        let s = with(vec![], vec![e]);
        let got = press(&s, fresh, none, at);
        assert!(
            matches!(got, Some(Command::GatherPoint { action: 0, .. })),
            "{got:?}"
        );
        // A building beats a unit under the same press.
        let b = building(0, 2001);
        let s = with(vec![b], vec![u]);
        assert_eq!(press(&s, fresh, none, on(&b)), Some(gp(far.x, far.y, 1, 0)));
        // The selected building itself: refused, unless `prefs & 0x202`.
        let s = with(vec![], vec![]);
        assert_eq!(press(&s, fresh, none, on(&sel)), None);
        for bit in [0x2, 0x200] {
            assert_eq!(
                press(&s, fresh | bit, none, on(&sel)),
                Some(gp(sel.pos.x, sel.pos.y, 1, 0)),
                "prefs {bit:#x}"
            );
        }
        // One's own active University, for a city: refused; unfinished, or
        // with no city selected, named.
        let mut uni = building(0, 2001);
        uni.university = true;
        let s = with(vec![uni], vec![]);
        assert_eq!(press(&s, fresh, none, on(&uni)), None);
        uni.active = false;
        let s = with(vec![uni], vec![]);
        assert_eq!(
            press(&s, fresh, none, on(&uni)),
            Some(gp(far.x, far.y, 1, 0))
        );
        uni.active = true;
        let mut s = with(vec![uni], vec![]);
        s.buildings[0].village = false;
        assert_eq!(
            press(&s, fresh, none, on(&uni)),
            Some(gp(far.x, far.y, 1, 0))
        );
    }

    /// A command's queue position, `QueuePos`, for the kinds that carry
    /// one: `QUEUE_FIRST` 0, `QUEUE_LAST` 1, `QUEUE_NEW` 2.
    fn queue_of(c: &Command) -> Option<i32> {
        Some(match *c {
            Command::Form { queued, .. }
            | Command::Attack { queued, .. }
            | Command::SiegeAttack { queued, .. }
            | Command::SwarmAround { queued, .. }
            | Command::LaunchPatrol { queued, .. }
            | Command::BoardShip { queued, .. }
            | Command::Repair { queued, .. }
            | Command::Trade { queued, .. }
            | Command::CityGather { queued, .. }
            | Command::Gather { queued, .. }
            | Command::Garrison { queued, .. }
            | Command::Build { queued, .. }
            | Command::Follow { queued, .. }
            | Command::Guard { queued, .. } => queued,
            Command::MoveTo { queued, .. }
            | Command::MoveNear { queued, .. }
            | Command::AttackGround { queued, .. }
            | Command::Patrol { queued, .. } => i32::from(queued),
            _ => return None,
        })
    }

    /// **The modifiers' queue** (item 4293, `docs/CLIENT_INPUT.md` §33):
    /// every arm that takes a queue, under each modifier the issuers read.
    /// The dispatch's arms (the five objects and the ground): `QUEUE_NEW`,
    /// `QUEUE_LAST` with shift, `QUEUE_FIRST` with shift and alt, and alt
    /// ignored under `prefs & 0x400`; the minimap's: `QUEUE_FIRST` with alt
    /// alone; ctrl on a unit's right press mints nothing. The placement:
    /// shift or ctrl keeps it armed except for a wonder. The ground's
    /// gather point: `add_to_end` with shift or ctrl.
    #[test]
    fn minted_shift_edges() {
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        // The lobby's ground, and no object on it but the gather point's
        // building below.
        let scene = Scene::default();
        let terrain = r.terrain();
        let c = crate::pinned_camera();
        let v = view(&c, &scene, &terrain);
        let none = Mods::default();
        let shift = Mods {
            shift: true,
            ..none
        };
        let alt = Mods { alt: true, ..none };
        let ctrl = Mods { ctrl: true, ..none };
        let shift_alt = Mods { alt: true, ..shift };
        let shift_ctrl = Mods {
            ctrl: true,
            ..shift
        };
        let ctrl_alt = Mods { alt: true, ..ctrl };
        let unit = |mods: Mods| Input {
            selection: vec![ObjId { who: 0, o: 5 }],
            mods,
            ..Input::new(0)
        };
        let (enemy, own) = (ObjId { who: 1, o: 7 }, ObjId { who: 0, o: 2000 });
        let hits = [
            (
                Hit::Enemy {
                    id: enemy,
                    unit: true,
                },
                true,
            ),
            (
                Hit::Enemy {
                    id: enemy,
                    unit: true,
                },
                false,
            ),
            (Hit::Friend(ObjId { who: 0, o: 6 }), true),
            (
                Hit::Own {
                    id: own,
                    active: false,
                    damaged: false,
                    room: None,
                },
                true,
            ),
            (
                Hit::Own {
                    id: own,
                    active: true,
                    damaged: false,
                    room: Some(true),
                },
                true,
            ),
            (
                Hit::Own {
                    id: own,
                    active: true,
                    damaged: true,
                    room: Some(false),
                },
                true,
            ),
        ];
        let ground = Event::RightPress { x: 900, y: 500 };
        let map = Event::map_right_click(100, 100);
        for (mods, q, mapq) in [
            (none, QUEUE_NEW, QUEUE_NEW),
            (shift, QUEUE_LAST, QUEUE_LAST),
            (shift_alt, QUEUE_FIRST, QUEUE_LAST),
            (alt, QUEUE_NEW, QUEUE_FIRST),
        ] {
            let input = unit(mods);
            for (h, attacks) in hits {
                let cmd = input.on_object(h, attacks).unwrap();
                assert_eq!(queue_of(&cmd), Some(q), "{mods:?} {cmd:?}");
            }
            let got = unit(mods).event(1, ground, &v).unwrap().2;
            assert_eq!(queue_of(&got[1]), Some(q), "{mods:?} the ground");
            let got = unit(mods).event(1, map, &v).unwrap().2;
            assert_eq!(queue_of(&got[1]), Some(mapq), "{mods:?} the minimap");
        }
        // Alt is not read under the profile's `0x400`.
        let mut input = unit(shift_alt);
        input.prefs.prefs |= 0x400;
        let got = input.event(1, ground, &v).unwrap().2;
        assert_eq!(queue_of(&got[1]), Some(QUEUE_LAST));
        // Ctrl is the attack-move (item 4297, §35): the dispatch's queue
        // on the ground, the minimap's on the map; with alt on the ground
        // it is `MOVE_TO` with the formation.
        for (mods, q, mapq, orders) in [
            (ctrl, QUEUE_NEW, QUEUE_NEW, ATTACK_TO),
            (shift_ctrl, QUEUE_LAST, QUEUE_LAST, ATTACK_TO),
            (ctrl_alt, QUEUE_NEW, QUEUE_FIRST, 1),
        ] {
            let got = unit(mods).event(1, ground, &v).unwrap().2;
            assert_eq!(queue_of(&got[1]), Some(q), "{mods:?} the ground");
            assert!(
                matches!(got[1], Command::MoveTo { orders: o, .. } if o == orders),
                "{mods:?} {:?}",
                got[1]
            );
            let got = unit(mods).event(1, map, &v).unwrap().2;
            assert_eq!(queue_of(&got[1]), Some(mapq), "{mods:?} the minimap");
            assert!(
                matches!(
                    got[1],
                    Command::MoveTo {
                        orders: ATTACK_TO,
                        ..
                    }
                ),
                "{mods:?} {:?}",
                got[1]
            );
        }
        // The placement: the queue, and whether the type stays armed.
        let farm = BUILD_KEYS[0].1;
        let wonder = 0x20e;
        assert!(!sim::core::type_index::is_wonder_type(farm));
        for (ty, mods, q, armed) in [
            (farm, none, QUEUE_NEW, false),
            (farm, alt, QUEUE_FIRST, false),
            (farm, shift, QUEUE_LAST, true),
            (farm, shift_alt, QUEUE_LAST, true),
            (farm, ctrl, QUEUE_FIRST, true),
            (farm, shift_ctrl, QUEUE_LAST, true),
            (wonder, none, QUEUE_NEW, false),
            (wonder, ctrl, QUEUE_NEW, false),
            (wonder, ctrl_alt, QUEUE_FIRST, false),
            (wonder, shift, QUEUE_LAST, false),
        ] {
            let mut input = unit(mods);
            input.event(1, Event::Place(ty), &v);
            assert_eq!(input.placing, Some(ty));
            let got = input
                .event(1, Event::Press { x: 900, y: 500 }, &v)
                .unwrap()
                .2;
            assert!(matches!(got[1], Command::Build { build, .. } if build == ty));
            assert_eq!(queue_of(&got[1]), Some(q), "{ty} {mods:?}");
            assert_eq!(input.placing.is_some(), armed, "{ty} {mods:?}");
        }
        // The ground's gather point: `add_to_end` with shift or ctrl. The
        // building is the lobby's, trained at, its anchor far from the
        // press.
        drop(r);
        let mut b = queue_building(0, 2000, 0, 0);
        b.trains = true;
        let trains = Scene {
            buildings: vec![b],
            ..Scene::default()
        };
        let (bx, by) = view(&c, &trains, &terrain).pixel(b.pos.x, b.pos.y, b.z);
        assert!((bx - 900).abs() + (by - 500).abs() > 4 * PICK_RADIUS);
        for (mods, add) in [(none, 0), (alt, 0), (shift, 1), (ctrl, 1)] {
            let input = Input {
                selection: vec![own],
                building: true,
                mods,
                ..Input::new(0)
            };
            let add_to_end = |s: &Scene| {
                let v = view(&c, s, &terrain);
                input.clone().event(1, ground, &v).map(|o| o.2)
            };
            let Some(got) = add_to_end(&trains) else {
                panic!("no gather point minted under {mods:?}");
            };
            assert!(
                matches!(got[1], Command::GatherPoint { add_to_end, .. } if add_to_end == add),
                "{mods:?} {got:?}"
            );
        }
    }

    /// **`QUEUED_ORDERS`** (item 4293, `docs/CLIENT_INPUT.md` §33): every
    /// package on disk whose head carries a queue other than `QUEUE_NEW`,
    /// its orders (the `group` with them) by the head's kind, its queue and
    /// the census's verdict. Before the item every one but the two-issue
    /// turns was the miss "queued 1: the shift held", 200 orders; the
    /// shift's queue is now the layer's, and four `build` orders fall to
    /// the dragged line, the layer's form since item 4304 (§38). No
    /// recording carries `QUEUE_FIRST`. Seen red pinned with the miss: the
    /// build parted it.
    const QUEUED_ORDERS: &[(&str, i32, &str, usize)] = &[
        ("build", 1, "INPUT_HAND_PLACEMENTS", 6),
        ("gather", 1, "INPUT_HAND_OBJECT_ORDERS", 4),
        ("move_to", 1, "INPUT_HAND_MOVES", 170),
        ("move_to", 1, "INPUT_MAIN_MOVES", 16),
        ("move_to", 1, "INPUT_TURNS", 12),
        ("swarm_around", 1, "INPUT_HAND_OBJECT_ORDERS", 4),
    ];

    /// The census of the shifted orders (item 4293's first act).
    #[test]
    fn the_queued_orders_of_the_recordings_on_disk() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let roster = install_roster().unwrap_or_default();
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let mut by: std::collections::BTreeMap<(&str, i32, &str), usize> = Default::default();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let who = console_who(&rec);
            let mut pauser = Input::new(0);
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let Some((head, q)) = kept
                    .iter()
                    .find_map(|c| queue_of(c).filter(|&q| q != QUEUE_NEW).map(|q| (c, q)))
                else {
                    continue;
                };
                let arm = match census_verdict(
                    &kept,
                    p.frame,
                    p.play as u8,
                    who,
                    &mut pauser,
                    &v,
                    &roster,
                ) {
                    Verdict::Shown(pin) => pin,
                    Verdict::Form => "form",
                    Verdict::Miss(arm, _) => arm,
                };
                *by.entry((head.name(), q, arm)).or_default() += kept.len();
            }
        }
        let by: Vec<(&str, i32, &str, usize)> =
            by.into_iter().map(|((k, q, a), n)| (k, q, a, n)).collect();
        println!("QUEUED {by:?}");
        assert_eq!(by, QUEUED_ORDERS);
    }

    /// Whether `angle` is one `find_angle@0092d130` gives for some leg
    /// pair (item 4295, `docs/CLIENT_INPUT.md` §34.2): every value of the
    /// ratio `t` (0 to `0x4000`) in every octant, which a long leg of
    /// `0x4000` and a short one of 0 to `0x4000` reach exactly.
    fn of_find_angle(angle: i32) -> bool {
        static IMAGE: std::sync::OnceLock<std::collections::HashSet<i32>> =
            std::sync::OnceLock::new();
        IMAGE
            .get_or_init(|| {
                const L: i32 = 0x4000;
                (-L..=L)
                    .flat_map(|d| [(L, d), (-L, d), (d, L), (d, -L)])
                    .chain([(0, 0)])
                    .map(|(dx, dy)| sim::movement::find_angle(dx, dy).0)
                    .collect()
            })
            .contains(&angle)
    }

    /// A right drag's fields past its point and angle: `(form, width,
    /// queued, orders, disembark)`.
    type DragFields = (i8, i8, i8, i8, i8);
    /// **`RIGHT_DRAG_FIELDS`** (item 4295, `docs/CLIENT_INPUT.md` §34.2): every
    /// recorded `move_to` that carries `set_angle` 1, by its other fields
    /// `(form, width, queued, orders, disembark)`. All 70 packages are the
    /// 2017 sample's; the 140 orders the census of §30 missed are these
    /// with their `group`s. Seen red pinned with `queued` 1.
    const RIGHT_DRAG_FIELDS: &[(DragFields, usize)] =
        &[((0, 50, 2, 1, 0), 58), ((9, 50, 2, 1, 0), 12)];
    /// The angles: (of `find_angle`'s image, exactly south `0x80000000`,
    /// all). The low sixteen bits of every one are 0, as `find_angle`'s
    /// `& 0xffffc000` and `<< 2` leave them.
    const RIGHT_DRAG_ANGLES: (usize, usize, usize) = (70, 13, 70);
    /// The angles by octant, `angle as u32 >> 29`: 0 is north to
    /// north-east, 4 south to south-west.
    const RIGHT_DRAG_OCTANTS: &[(u32, usize)] =
        &[(0, 6), (2, 2), (3, 7), (4, 35), (5, 12), (6, 7), (7, 1)];
    /// The selections, by the objects the package's `group` lists; 0 is
    /// the wire's `num = 0`, the last selection sent again (§20).
    const RIGHT_DRAG_GROUPS: &[(usize, usize)] = &[
        (0, 28),
        (1, 19),
        (2, 8),
        (3, 4),
        (7, 2),
        (11, 3),
        (21, 1),
        (28, 1),
        (33, 1),
        (35, 1),
        (36, 1),
        (38, 1),
    ];

    /// The census of the right drags (item 4295's first act).
    #[test]
    fn the_right_drags_of_the_recordings_on_disk() {
        let files = recordings_on_disk();
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let mut fields: std::collections::BTreeMap<DragFields, usize> = Default::default();
        let mut octants: std::collections::BTreeMap<u32, usize> = Default::default();
        let mut groups: std::collections::BTreeMap<usize, usize> = Default::default();
        let (mut image, mut south, mut all) = (0, 0, 0);
        let mut files_with = std::collections::BTreeSet::new();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let mut listed = 0;
                for c in &kept {
                    match *c {
                        Command::Group { ref objects, .. } => listed = objects.len(),
                        Command::MoveTo {
                            set_angle,
                            angle,
                            orders,
                            queued,
                            form,
                            width,
                            disembark,
                            ..
                        } if set_angle != 0 => {
                            assert_eq!(set_angle, 1, "a set_angle other than 1");
                            *fields
                                .entry((form, width, queued, orders, disembark))
                                .or_default() += 1;
                            *octants.entry(angle as u32 >> 29).or_default() += 1;
                            *groups.entry(listed).or_default() += 1;
                            image += usize::from(of_find_angle(angle));
                            south += usize::from(angle == i32::MIN);
                            all += 1;
                            files_with.insert(f.file_name().unwrap().to_string_lossy().to_string());
                        }
                        _ => {}
                    }
                }
            }
        }
        println!("RIGHT DRAGS in {files_with:?}: {fields:?} {octants:?} {groups:?}");
        assert_eq!(files_with.len(), 1, "one recording carries the drags");
        let fields: Vec<_> = fields.into_iter().collect();
        assert_eq!(fields, RIGHT_DRAG_FIELDS);
        assert_eq!((image, south, all), RIGHT_DRAG_ANGLES);
        let octants: Vec<_> = octants.into_iter().collect();
        assert_eq!(octants, RIGHT_DRAG_OCTANTS);
        let groups: Vec<_> = groups.into_iter().collect();
        assert_eq!(groups, RIGHT_DRAG_GROUPS);
    }

    /// An attack-move's fields past its point: `(set_angle, angle, form,
    /// width, queued, disembark)`.
    type AttackMoveFields = (i32, i32, i8, i8, i8, i8);
    /// **`ATTACK_MOVE_FIELDS`** (item 4297, `docs/CLIENT_INPUT.md` §35.2):
    /// every recorded `move_to` whose `orders` is not `MOVE_TO`, by its
    /// `orders` and its other fields. Every issuer of `ATTACK_TO` writes
    /// `(0, 0, −1, −1, queue, 0)`: `Console::execute_at_cursor@007c6630`
    /// under ctrl, `WorldMap::on_right_up@008c7050` under ctrl, and the
    /// ATTACK_TO option's spot through the dispatch.
    /// All 27 packages are the 2017 sample's; with their `group`s they
    /// are the 54 orders §30.2 missed. Seen red pinned with `queued` 1.
    const ATTACK_MOVE_FIELDS: &[((i8, AttackMoveFields), usize)] =
        &[((2, (0, 0, -1, -1, 2, 0)), 27)];
    /// Of the 27 recorded heads, those the minimap mints under ctrl at the
    /// recorded point, byte for byte. Seen red with the layer's ctrl
    /// minting nothing (item 4293's arm): 0.
    const ATTACK_MOVE_MINTED: usize = 27;
    /// The selections, by the objects the package's `group` lists; 0 is
    /// the wire's `num = 0`, the last selection sent again (§20).
    const ATTACK_MOVE_GROUPS: &[(usize, usize)] = &[
        (0, 4),
        (1, 3),
        (2, 1),
        (5, 1),
        (7, 1),
        (8, 3),
        (10, 1),
        (11, 1),
        (17, 1),
        (20, 2),
        (21, 3),
        (23, 1),
        (32, 3),
        (37, 2),
    ];

    /// The census of the attack-moves (item 4297's first act).
    #[test]
    fn the_attack_moves_of_the_recordings_on_disk() {
        let files = recordings_on_disk();
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        // The minimap reaches any world point, so each recorded head is
        // minted there under ctrl, byte for byte; the map is sized past the
        // sample's points (its own size is not on disk).
        let terrain = TerrainScene {
            width: 256,
            height: 256,
            ..TerrainScene::default()
        };
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let mut minted = 0;
        let mut fields: std::collections::BTreeMap<(i8, AttackMoveFields), usize> =
            Default::default();
        let mut groups: std::collections::BTreeMap<usize, usize> = Default::default();
        let mut files_with = std::collections::BTreeSet::new();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let mut listed = 0;
                for c in &kept {
                    match *c {
                        Command::Group { ref objects, .. } => listed = objects.len(),
                        Command::MoveTo {
                            to_x,
                            to_y,
                            set_angle,
                            angle,
                            orders,
                            queued,
                            form,
                            width,
                            disembark,
                        } if orders != 1 => {
                            println!(
                                "ATTACK MOVE {}: frame {} play {} heads {} to ({to_x}, {to_y}) \
                                 listed {listed} {c:?}",
                                f.file_name().unwrap().to_string_lossy(),
                                p.frame,
                                p.play,
                                kept.len()
                            );
                            *fields
                                .entry((orders, (set_angle, angle, form, width, queued, disembark)))
                                .or_default() += 1;
                            *groups.entry(listed).or_default() += 1;
                            let mut input = Input {
                                selection: vec![ObjId { who: 0, o: 5 }],
                                mods: Mods {
                                    ctrl: true,
                                    ..Mods::default()
                                },
                                ..Input::new(0)
                            };
                            let ours = input
                                .event(p.frame, Event::map_right_click(to_x, to_y), &v)
                                .map(|o| o.2[1].clone());
                            minted += usize::from(
                                ours.as_ref() == Some(c)
                                    && rondata::commands::encode(&[ours.unwrap()])
                                        == rondata::commands::encode(std::slice::from_ref(c)),
                            );
                            files_with.insert(f.file_name().unwrap().to_string_lossy().to_string());
                        }
                        _ => {}
                    }
                }
            }
        }
        println!("ATTACK MOVES in {files_with:?}: {fields:?} {groups:?}; minted {minted}");
        assert_eq!(
            files_with.len(),
            1,
            "one recording carries the attack-moves"
        );
        assert_eq!(
            minted, ATTACK_MOVE_MINTED,
            "each head, minted on the minimap"
        );
        let fields: Vec<_> = fields.into_iter().collect();
        assert_eq!(fields, ATTACK_MOVE_FIELDS);
        let groups: Vec<_> = groups.into_iter().collect();
        assert_eq!(groups, ATTACK_MOVE_GROUPS);
    }

    /// `find_angle`'s image, read by [`of_find_angle`]: every multiple of
    /// `0x10000` in the turn, and nothing else. One step of the ratio `t`
    /// moves the scaled value by at most about `0x2b4d`, under the mask's
    /// `0x4000`, so no multiple is skipped; the image is what the low
    /// sixteen bits being 0 says. Seen red pinned with a gap in the first
    /// octant: none.
    #[test]
    fn of_find_angle_reads_the_image() {
        for a in [0, 0x4000_0000, i32::MIN, -0x4000_0000] {
            assert!(of_find_angle(a), "{a:#x}");
        }
        assert!(!of_find_angle(1), "a low bit");
        assert!(!of_find_angle(0x8000), "a low bit");
        let reached = (0..0x10000_i64)
            .map(|k| (k << 16) as u32 as i32)
            .filter(|&a| of_find_angle(a))
            .count();
        assert_eq!(reached, 0x10000, "every multiple of 0x10000");
    }

    /// The install's [`Roster`], or `None` with no install.
    pub(crate) fn install_roster() -> Option<Roster> {
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let install = rondata::Install::new(&root);
        if !install.looks_valid() {
            return None;
        }
        Some(Roster::new(&rondata::load::load(&install).ok()?))
    }

    /// **`PANEL_ROSTER`** (item 4290): of the types the census misses as
    /// "a type no key of ours binds", (`queue_up` types on a panel, of
    /// them; `build` types on the citizen's pages, of them). Seen red
    /// pinned (0, 0, 0, 0).
    const PANEL_ROSTER: (usize, usize, usize, usize) = (82, 82, 16, 16);
    /// And their orders, the package's `group` counted with its order:
    /// (`queue_up` orders on a panel, of them; `build`, of them). Item 4293
    /// adds the one shifted `build` package of a type no key binds, which
    /// the queue's miss hid until then: 42 → 44, its type already counted.
    /// Item 4302 adds the two turns of two `queue_up`s of type 69 (19159,
    /// 19175), which the writer's miss hid: 390 → 398, the type counted.
    /// Item 4304 adds the five dragged placements (§38), all of types no
    /// key binds, which the dragged line's miss hid: builds 44 → 54, and
    /// the Temple (437), placed only by a drag, a sixteenth type, 15 → 16.
    const PANEL_ROSTER_ORDERS: (usize, usize, usize, usize) = (398, 398, 54, 54);
    /// The types on no panel, by `TypeIndex`.
    const PANEL_ROSTER_OFF: &[i32] = &[];

    /// **The census of the panel's roster** (item 4290): every package the
    /// whole census misses for an unbound type, its type set against the
    /// panels the original offers it on.
    #[test]
    fn the_panel_roster_of_the_recordings_on_disk() {
        let files = recordings_on_disk();
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let install = rondata::Install::new(&root);
        if files.is_empty() || lobby().is_err() || !install.looks_valid() {
            println!("skipping: no .rcx on disk, no lobby or no install");
            return;
        }
        let loaded = rondata::load::load(&install).unwrap();
        let names = crate::hud::Names::new(&loaded);
        let roster = Roster::new(&loaded);
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let mut by: std::collections::BTreeMap<(&str, i32), usize> = Default::default();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let who = console_who(&rec);
            let mut pauser = Input::new(0);
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                if kept.is_empty() {
                    continue;
                }
                let keys = Roster::default();
                let verdict =
                    census_verdict(&kept, p.frame, p.play as u8, who, &mut pauser, &v, &keys);
                let ty = kept.iter().find_map(|c| match c {
                    Command::QueueUp { unit, .. } => Some(("queue_up", *unit)),
                    Command::Build { build, .. } => Some(("build", *build)),
                    _ => None,
                });
                if let (Verdict::Miss(arm, _), Some(k)) = (verdict, ty)
                    && arm.ends_with("a type no key of ours binds")
                {
                    *by.entry(k).or_default() += kept.len();
                }
            }
        }
        let (mut types, mut orders) = ((0, 0, 0, 0), (0, 0, 0, 0));
        let mut off = Vec::new();
        for (&(kind, ti), &n) in &by {
            let (on, panel) = if kind == "queue_up" {
                let at: Vec<String> = roster
                    .trained_at(ti)
                    .iter()
                    .map(|&b| names.builds[b].clone())
                    .collect();
                (!at.is_empty(), format!("{at:?}"))
            } else {
                let on = roster.builds.contains(&ti);
                (on, format!("the citizen's: {on}"))
            };
            println!(
                "ROSTER {kind} {ti} {:?}: {n} orders, on {panel}",
                names.of_type_index(ti)
            );
            let (t, o) = if kind == "queue_up" {
                ((&mut types.0, &mut types.1), (&mut orders.0, &mut orders.1))
            } else {
                ((&mut types.2, &mut types.3), (&mut orders.2, &mut orders.3))
            };
            *t.1 += 1;
            *o.1 += n;
            if on {
                *t.0 += 1;
                *o.0 += n;
            } else {
                off.push(ti);
            }
        }
        println!("ROSTER types {types:?}, orders {orders:?}, off {off:?}");
        assert_eq!(types, PANEL_ROSTER);
        assert_eq!(orders, PANEL_ROSTER_ORDERS);
        assert_eq!(off, PANEL_ROSTER_OFF);
    }

    /// `OPTION_TRAIN` and `OPTION_RESEARCH`, the two kinds of button the
    /// roster stands for (`OptionIndex` 47 and 48: the train arm's adds at
    /// `0x62a742`, and the Library's 35 research buttons on run1591).
    const PANEL_KINDS: [i32; 2] = [OPTION_TRAIN, OPTION_RESEARCH];

    /// **`PANEL_LEADER`** (item 4305): the panel the original offers a
    /// selected building against ours, over every building of every packet
    /// `tools/recomp/panels.py` has run `BuildOut::make_options@00629ed0`
    /// on. (buildings whose train and research types equal ours, buildings
    /// either side offers one on; types both offer, the original's, ours),
    /// each building's types counted once a building. Minted at its first
    /// count on the static roster of §32, which offers every type its
    /// building may ever queue: no building's panel equal, every type the
    /// original offers on ours, and ours seven times as many. Seen red
    /// pinned (0, 0, 0, 0, 0). The packets: run1591 at 6537 (the minted
    /// GreatLakes lobby our walk holds, 9 buildings) and run1640 at 6079
    /// (run1575's lobby at `DIFFICULTY 4`, tribes 10 and 13, 68). Item 4315
    /// re-minted it over the minted game's sixteen packets (frames 1 to
    /// 7195, 110 buildings), run1640 counted apart as
    /// [`PANEL_LEADER_UNHELD`].
    const PANEL_LEADER: (usize, usize, usize, usize, usize) = (0, 110, 1238, 1238, 1945);

    /// The packets of a lobby our walk does not hold, counted apart from
    /// [`PANEL_LEADER`] (item 4315): run1640, run1575's lobby at
    /// `DIFFICULTY 4`, whose panels can be set against ours only through
    /// state read off its packet.
    const PANEL_UNHELD: [&str; 1] = ["run1640"];
    /// **`PANEL_LEADER_UNHELD`** (item 4315): [`PANEL_LEADER`]'s count over
    /// the [`PANEL_UNHELD`] packets alone.
    const PANEL_LEADER_UNHELD: (usize, usize, usize, usize, usize) = (0, 68, 218, 218, 1938);

    /// The packets' panels, `~/ron-data/panels/*.tsv` (or
    /// `RON_PANELS_DIR`): per (file, slot, object), the building's type and
    /// the train and research types the original offered it, sorted.
    fn panels_on_disk() -> Vec<(String, i32, i32, i32, Vec<i32>)> {
        buttons_on_disk()
            .into_iter()
            .map(|(f, who, object, b, bs)| {
                let mut ts: Vec<i32> = bs.iter().map(|x| x.ty).collect();
                ts.dedup();
                (f, who, object, b, ts)
            })
            .collect()
    }

    /// **The `*.tsv` files of a shared oracle directory this tree counts**
    /// (item 4343; `rondata::corpus`, DECISIONS 132 §3): `~/ron-data/panels`,
    /// `pages`, `pages-standard` and `pages-turns` are shared by every
    /// worktree on the machine, so a file whose run (`run1652.tsv`) this
    /// tree's `docs/RUNS.md` heads no section for is skipped and printed,
    /// never counted: another lane's capture cannot move this tree's pins
    /// before its ledger and re-pins land. Sorted; `None` with no directory.
    fn tsvs_in_tree(dir: &std::path::Path) -> Option<Vec<std::path::PathBuf>> {
        let listed = rondata::corpus::listed(dir, rondata::corpus::Ledger::of_tree(), |p| {
            p.extension().is_some_and(|x| x == "tsv")
        })
        .ok()?;
        if !listed.unfiled.is_empty() {
            println!(
                "{}: skipping unfiled {}",
                dir.display(),
                listed.unfiled.join(", ")
            );
        }
        Some(listed.kept.iter().map(|n| dir.join(n)).collect())
    }

    /// [`panels_on_disk`] with each button whole (item 4326): its type,
    /// option and `disable`, the TSV's columns 8, 5 and 9, sorted.
    fn buttons_on_disk() -> Vec<(String, i32, i32, i32, Vec<Button>)> {
        let dir = std::env::var_os("RON_PANELS_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default())
                    .join("ron-data/panels")
            });
        let Some(files) = tsvs_in_tree(&dir) else {
            return Vec::new();
        };
        let mut out: std::collections::BTreeMap<(String, i32, i32), (i32, Vec<Button>)> =
            std::collections::BTreeMap::new();
        for f in files {
            let name = f.file_stem().unwrap().to_string_lossy().into_owned();
            for line in std::fs::read_to_string(&f).unwrap().lines() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let c: Vec<i32> = line
                    .split('\t')
                    .take(10)
                    .map(|v| v.parse().expect("a panels.py row"))
                    .collect();
                let (who, object, building, option, ty, disable) =
                    (c[1], c[2], c[3], c[4], c[7], c[8]);
                assert!(option != -1, "{name}: a run that did not return: {line}");
                let e = out
                    .entry((name.clone(), who, object))
                    .or_insert((building, Vec::new()));
                if PANEL_KINDS.contains(&option) {
                    e.1.push(Button {
                        ty,
                        option,
                        disable,
                    });
                }
            }
        }
        out.into_iter()
            .map(|((f, who, object), (b, mut bs))| {
                bs.sort_unstable();
                bs.dedup();
                (f, who, object, b, bs)
            })
            .collect()
    }

    /// **The panel the original offers** (item 4305): every building the
    /// packets' runs of `make_options` cover, its train and research types
    /// against the ones our panel offers it.
    #[test]
    fn the_panels_of_the_packets_on_disk() {
        let panels = panels_on_disk();
        let Some(roster) = install_roster() else {
            println!("skipping: no install");
            return;
        };
        if panels.is_empty() {
            println!("skipping: no panels on disk (RON_PANELS_DIR, ~/ron-data/panels)");
            return;
        }
        let mut count = (0, 0, 0, 0, 0);
        let mut unheld = (0, 0, 0, 0, 0);
        for (file, who, object, building, theirs) in &panels {
            let count = if PANEL_UNHELD.iter().any(|r| file.starts_with(r)) {
                &mut unheld
            } else {
                &mut count
            };
            let ours = roster
                .trains
                .get((building - rondata::load::BASE_BUILDTYPES) as usize)
                .cloned()
                .unwrap_or_default();
            if theirs.is_empty() && ours.is_empty() {
                continue;
            }
            count.1 += 1;
            if *theirs == ours {
                count.0 += 1;
            }
            count.2 += theirs.iter().filter(|t| ours.contains(t)).count();
            count.3 += theirs.len();
            count.4 += ours.len();
            println!(
                "PANEL {file} who {who} object {object} building {building}: theirs {} {theirs:?}, ours {}, \
                 theirs not ours {:?}, ours not theirs {:?}",
                theirs.len(),
                ours.len(),
                theirs
                    .iter()
                    .filter(|t| !ours.contains(t))
                    .collect::<Vec<_>>(),
                ours.iter()
                    .filter(|t| !theirs.contains(t))
                    .collect::<Vec<_>>()
            );
        }
        println!("PANEL_LEADER {count:?}, unheld {unheld:?}");
        assert_eq!(count, PANEL_LEADER);
        assert_eq!(unheld, PANEL_LEADER_UNHELD);
    }

    /// **`PANEL_LEADER_WALKED`** (item 4315): [`PANEL_LEADER`]'s count over
    /// the held packets (every packet but [`PANEL_UNHELD`]'s, all of the
    /// minted GreatLakes game), ours [`Roster::offered`] on our own walk of
    /// the minted script at the packet's frame, where [`PANEL_LEADER`]'s
    /// ours is the static roster.
    ///
    /// First count, `check_predecessor` alone: (0, 110, 1238, 1238, 1717),
    /// ours 1,945 → 1,717 against the static roster on the same packets,
    /// every type the original offers still on ours. Seen red pinned
    /// (0, 0, 0, 0, 0).
    ///
    /// Item 4321, `can_make`'s arms and the age gate: (69, 110, 1238, 1238,
    /// 1401), the City's 51, the Markets' 60 and 62 and the Barracks' 55
    /// gone; then the `is_active` block: **(69, 103, 1238, 1238, 1373)**,
    /// seven unfinished buildings offering nothing on either side. Every
    /// unit agrees; the 34 parted buildings part on technologies alone (the
    /// research loop, not read). Seen red at the old pin.
    ///
    /// Item 4323, the research loop over `BASE_AGETYPES..0x275` and the
    /// Library's tail: **(103, 103, 1238, 1238, 1238)**, every building's
    /// panel equal, the Libraries' 579 to 582, the 439's 597 to 599 and the
    /// 420's 616 to 619 gone. Seen red at the old pin.
    const PANEL_LEADER_WALKED: (usize, usize, usize, usize, usize) = (103, 103, 1238, 1238, 1238);

    /// **`PANEL_DISABLE_WALKED`** (item 4326, `docs/CLIENT_INPUT.md`
    /// §32.4): [`PANEL_LEADER_WALKED`]'s buildings with each button whole,
    /// its type, option and `disable` (the TSV's columns 8, 5 and 9) against
    /// [`Roster::offered`]'s: (buildings whose buttons equal, buildings
    /// either side offers one on, buttons both offer whole, the
    /// original's, ours). Seen red pinned (0, 0, 0, 0, 0).
    const PANEL_DISABLE_WALKED: (usize, usize, usize, usize, usize) = (103, 103, 1238, 1238, 1238);

    /// **`HUD_PANEL_WALKED`** (item 4334, `docs/CLIENT_INPUT.md` §32.5):
    /// [`PANEL_DISABLE_WALKED`]'s buildings, each the selection alone, and
    /// the buttons [`crate::hud::roster_menu`] draws for it on the walk's
    /// own scene, each whole (type, option, `disable`) against the
    /// original's: (buildings whose buttons equal, buildings either side
    /// offers one on, buttons both offer whole, the original's, the HUD's).
    /// Seen red pinned (0, 0, 0, 0, 0), where the static HUD counted
    /// (0, 110, 103, 1238, 1945): every type its building may queue, a
    /// clear `OPTION_TRAIN`, on the seven unfinished buildings too.
    const HUD_PANEL_WALKED: (usize, usize, usize, usize, usize) = (103, 103, 1238, 1238, 1238);
    /// **`HUD_PANEL_PRESSED`** (item 4334): of the drawn buttons, each
    /// pressed at its centre through [`crate::hud::event`], (those that
    /// order as their `disable` says, pressed): a greyed one nothing, a
    /// clear one its type's `queue_up` of one. Ours: `Options::exec`'s
    /// arms are not read (`docs/CLIENT_INPUT.md` §32.5).
    const HUD_PANEL_PRESSED: (usize, usize) = (1238, 1238);

    /// **The panel through the leader's predicates, on our walk** (item
    /// 4315): every held packet's buildings, the original's train and
    /// research types against [`Roster::offered`] on our walk of the minted
    /// script at that frame, the building found by slot and object id.
    #[test]
    fn the_panels_of_the_packets_on_our_walk() {
        let panels: Vec<_> = buttons_on_disk()
            .into_iter()
            .filter(|(f, ..)| !PANEL_UNHELD.iter().any(|r| f.starts_with(r)))
            .collect();
        let Some(roster) = install_roster() else {
            println!("skipping: no install");
            return;
        };
        if panels.is_empty() {
            println!("skipping: no panels on disk (RON_PANELS_DIR, ~/ron-data/panels)");
            return;
        }
        let mut r = match lobby() {
            Ok(r) => r,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let frame_of = |f: &str| -> i64 { f.rsplit('-').next().unwrap().parse().unwrap() };
        let mut panels = panels;
        panels.sort_by_key(|(f, ..)| frame_of(f));
        let orders = script::script();
        let mut next = 0;
        let mut count = (0, 0, 0, 0, 0);
        let mut disabled = (0, 0, 0, 0, 0);
        let mut hud = (0, 0, 0, 0, 0);
        let mut presses = (0, 0);
        for (file, who, object, building, buttons) in &panels {
            let frame = frame_of(file);
            while r.frame() < frame {
                while next < orders.len() && i64::from(orders[next].0) == r.frame() {
                    r.issue(&orders[next]);
                    next += 1;
                }
                r.step();
            }
            let sim = r.sim();
            let b = sim
                .buildings
                .iter()
                .find(|b| b.alive && b.owner as i32 == *who && i32::from(b.index) == *object)
                .unwrap_or_else(|| panic!("{file}: no building {who}/{object} on our walk"));
            assert_eq!(
                b.ty.map(|t| t as i32 + rondata::load::BASE_BUILDTYPES),
                Some(*building),
                "{file}: {who}/{object}'s type"
            );
            let ours_buttons = roster.offered(sim, *who as usize, *building, b.active);
            // The HUD's row (item 4334): the buttons the HUD draws with
            // this building alone selected, on the walk's own scene.
            let scene = sim.observe(Some(*who as sim::Player));
            let mut input = Input::new(*who as u8);
            input.roster = std::sync::Arc::new(roster.clone());
            input.selection = vec![ObjId {
                who: *who as sim::Player,
                o: *object as i16,
            }];
            input.building = true;
            let row = crate::hud::roster_menu(&input, &scene, Some(sim), HUD_SIZE);
            let mut drawn: Vec<Button> = row.iter().map(|x| x.button).collect();
            drawn.sort_unstable();
            // A press through the HUD: a greyed button orders nothing, a
            // clear one its `queue_up` behind the selection's group.
            let terrain = TerrainScene::default();
            let c = crate::pinned_camera();
            let v = View {
                sim: Some(sim),
                cells: &[],
                ..view(&c, &scene, &terrain)
            };
            for b in &row {
                let (x, y) = b.rect.centre();
                let got =
                    crate::hud::event(&mut input.clone(), HUD_SIZE, 1, Event::Press { x, y }, &v);
                let queued = got.as_ref().is_some_and(|o| {
                    o.2.iter().any(|k| {
                        *k == Command::QueueUp {
                            unit: b.ty(),
                            num: 1,
                        }
                    })
                });
                presses.1 += 1;
                if (got.is_none() && b.greyed()) || (queued && !b.greyed()) {
                    presses.0 += 1;
                }
            }
            if !(buttons.is_empty() && drawn.is_empty()) {
                hud.1 += 1;
                if *buttons == drawn {
                    hud.0 += 1;
                }
                hud.2 += buttons.iter().filter(|x| drawn.contains(x)).count();
                hud.3 += buttons.len();
                hud.4 += drawn.len();
                if *buttons != drawn {
                    println!(
                        "HUD {file} who {who} object {object} building {building}: \
                         theirs not drawn {:?}, drawn not theirs {:?}",
                        buttons
                            .iter()
                            .filter(|x| !drawn.contains(x))
                            .collect::<Vec<_>>(),
                        drawn
                            .iter()
                            .filter(|x| !buttons.contains(x))
                            .collect::<Vec<_>>()
                    );
                }
            }
            if !(buttons.is_empty() && ours_buttons.is_empty()) {
                disabled.1 += 1;
                if *buttons == ours_buttons {
                    disabled.0 += 1;
                }
                disabled.2 += buttons.iter().filter(|x| ours_buttons.contains(x)).count();
                disabled.3 += buttons.len();
                disabled.4 += ours_buttons.len();
                let parted: Vec<_> = buttons
                    .iter()
                    .filter_map(|x| {
                        let o = ours_buttons.iter().find(|o| o.ty == x.ty)?;
                        (o != x).then_some((x.ty, (x.option, x.disable), (o.option, o.disable)))
                    })
                    .collect();
                if !parted.is_empty() {
                    println!(
                        "DISABLE {file} who {who} object {object} building {building}: \
                         (type, theirs (option, disable), ours) {parted:?}"
                    );
                }
            }
            let theirs: Vec<i32> = buttons.iter().map(|x| x.ty).collect();
            let theirs = &theirs;
            let ours: Vec<i32> = ours_buttons.iter().map(|x| x.ty).collect();
            if theirs.is_empty() && ours.is_empty() {
                continue;
            }
            count.1 += 1;
            if *theirs == ours {
                count.0 += 1;
            }
            count.2 += theirs.iter().filter(|t| ours.contains(t)).count();
            count.3 += theirs.len();
            count.4 += ours.len();
            println!(
                "WALKED {file} who {who} object {object} building {building}: theirs {theirs:?}, \
                 theirs not ours {:?}, ours not theirs {:?}",
                theirs
                    .iter()
                    .filter(|t| !ours.contains(t))
                    .collect::<Vec<_>>(),
                ours.iter()
                    .filter(|t| !theirs.contains(t))
                    .collect::<Vec<_>>()
            );
        }
        println!("PANEL_LEADER_WALKED {count:?}");
        println!("PANEL_DISABLE_WALKED {disabled:?}");
        println!("HUD_PANEL_WALKED {hud:?}");
        println!("HUD_PANEL_PRESSED {presses:?}");
        assert_eq!(count, PANEL_LEADER_WALKED);
        assert_eq!(disabled, PANEL_DISABLE_WALKED);
        assert_eq!(hud, HUD_PANEL_WALKED);
        assert_eq!(presses, HUD_PANEL_PRESSED);
    }

    /// The options [`HUD_BUILDING_BOXES`] counts (item 4910): RENAME
    /// (`0x117`), DISBAND (`0xf`), STANCE (`0x11`), INFINITE (`0x40`) and the
    /// four village gathers (`0x35`..`0x38`).
    const BOXED_OPTIONS: [i32; 8] = [0x117, 0xf, 0x11, 0x40, 0x35, 0x36, 0x37, 0x38];

    /// **`HUD_BUILDING_BOXES`** (item 4910, `docs/RENDERER.md` §6.28):
    /// every building of every slot on our walk at each held packet's frame
    /// (`~/ron-data/panels`, [`PANEL_UNHELD`] out), selected alone by its
    /// owner with the bar's art laid, and the [`BOXED_OPTIONS`] ours offers
    /// it, a box ([`crate::hud::rename_beside`],
    /// [`crate::hud::keyed_offers`]) or a cell
    /// ([`crate::frame::slots::selected`]), against the original's
    /// `Options::add`s of them (`panels.py`'s bare mode; a building it adds
    /// nothing to has no row, as `0 options` in its log): (buildings whose
    /// offers equal, buildings, offers both, the original's, ours).
    ///
    /// As found, keyed on a cell laid rather than the art: (42, 314, 42,
    /// 42, 638). Every building but a finished city centre lays no cell, so
    /// its RENAME (in a city), DISBAND, and a trainer's STANCE and INFINITE
    /// boxes stood: the Woodcutter's Camp (418, 42 selections) offered
    /// RENAME and DISBAND, where the original adds it nothing. Theirs are
    /// the 42 centres' RENAMEs, at (3, 0) on both sides. Made to fail:
    /// RENAME's box kept beside the art, (58, 314, 42, 42, 298).
    const HUD_BUILDING_BOXES: (usize, usize, usize, usize, usize) = (314, 314, 42, 42, 42);

    #[test]
    fn the_building_boxes_of_the_packets_on_our_walk() {
        let dir = std::env::var_os("RON_PANELS_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default())
                    .join("ron-data/panels")
            });
        let files = tsvs_in_tree(&dir).unwrap_or_default();
        let Some(roster) = install_roster() else {
            println!("skipping: no install");
            return;
        };
        if files.is_empty() {
            println!("skipping: no panels on disk (RON_PANELS_DIR, ~/ron-data/panels)");
            return;
        }
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let art = crate::frame::slots::SlotArt::load(&root).expect("the slots' art");
        let frame_of = |f: &str| -> i64 { f.rsplit('-').next().unwrap().parse().unwrap() };
        // Per held file, its frame and the original's boxed adds by
        // (who, object).
        type Adds = std::collections::BTreeMap<(i32, i32), Vec<i32>>;
        let mut held: Vec<(i64, String, Adds)> = Vec::new();
        for f in files {
            let name = f.file_stem().unwrap().to_string_lossy().into_owned();
            if PANEL_UNHELD.iter().any(|r| name.starts_with(r)) {
                continue;
            }
            let mut adds = Adds::new();
            for line in std::fs::read_to_string(&f).unwrap().lines() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let c: Vec<i32> = line
                    .split('\t')
                    .take(10)
                    .map(|v| v.parse().expect("a panels.py row"))
                    .collect();
                assert!(c[4] != -1, "{name}: a run that did not return: {line}");
                let e = adds.entry((c[1], c[2])).or_default();
                if BOXED_OPTIONS.contains(&c[4]) {
                    e.push(c[4]);
                }
            }
            held.push((frame_of(&name), name, adds));
        }
        held.sort();
        let mut r = match lobby() {
            Ok(r) => r,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let orders = script::script();
        let mut next = 0;
        let (mut count, mut found) = ((0, 0, 0, 0, 0), (0, 0, 0, 0, 0));
        let tally = |c: &mut (usize, usize, usize, usize, usize), theirs: &[i32], ours: &[i32]| {
            c.1 += 1;
            if theirs == ours {
                c.0 += 1;
            }
            c.2 += theirs.iter().filter(|o| ours.contains(o)).count();
            c.3 += theirs.len();
            c.4 += ours.len();
        };
        for (frame, file, adds) in &held {
            while r.frame() < *frame {
                while next < orders.len() && i64::from(orders[next].0) == r.frame() {
                    r.issue(&orders[next]);
                    next += 1;
                }
                r.step();
            }
            let sim = r.sim();
            let mut ran = 0;
            for b in sim.buildings.iter().filter(|b| b.alive && b.health > 0) {
                let (who, object) = (i32::from(b.owner), i32::from(b.index));
                // `panels.py` runs every building of every slot; one it adds
                // nothing to has no row (`0 options` in its log).
                ran += 1;
                let mut theirs = adds.get(&(who, object)).cloned().unwrap_or_default();
                theirs.sort_unstable();
                let id = ObjId {
                    who: b.owner,
                    o: b.index,
                };
                let scene = sim.observe(Some(b.owner));
                let mut input = Input::new(b.owner);
                input.roster = std::sync::Arc::new(roster.clone());
                input.selection = vec![id];
                input.building = true;
                let laid: Vec<i32> =
                    crate::frame::slots::selected(sim, &roster, &art, b.owner, &[id])
                        .iter()
                        .filter(|s| s.ty < 0 && BOXED_OPTIONS.contains(&s.option))
                        .map(|s| s.option)
                        .collect();
                let offers = |keyed: bool, rename: bool| {
                    let mut v = laid.clone();
                    v.extend(crate::hud::keyed_offers(&input, &scene, HUD_SIZE, keyed));
                    if rename {
                        v.push(0x117);
                    }
                    v.sort_unstable();
                    v.dedup();
                    v
                };
                let ours = offers(
                    crate::hud::keyed_for(true),
                    crate::hud::rename_beside(&input, &scene, HUD_SIZE, true).is_some(),
                );
                // As found (item 4868's predicate): the keyed boxes and
                // RENAME stood wherever no cell laid them.
                let any =
                    !crate::frame::slots::selected(sim, &roster, &art, b.owner, &[id]).is_empty();
                let before = offers(
                    !any,
                    crate::hud::rename_button(&input, &scene, HUD_SIZE).is_some()
                        && !laid.contains(&0x117),
                );
                tally(&mut count, &theirs, &ours);
                tally(&mut found, &theirs, &before);
                if theirs != ours || theirs != before {
                    println!(
                        "BOXES {file} who {who} object {object} type {:?}: theirs {theirs:?}, ours {ours:?}, \
                         as found {before:?}",
                        b.ty.map(|t| t as i32 + rondata::load::BASE_BUILDTYPES)
                    );
                }
            }
            println!("BOXES {file}: {ran} buildings");
        }
        println!("HUD_BUILDING_BOXES {count:?}, as found {found:?}");
        assert_eq!(count, HUD_BUILDING_BOXES);
    }

    /// **`HUD_BUILDING_CELLS`** (item 4926, `docs/RENDERER.md` §6.28):
    /// every building of every slot on our walk at each held packet's
    /// frame (`~/ron-data/panels`, [`PANEL_UNHELD`] out), selected alone by
    /// its owner, and the cells [`crate::frame::slots::selected`] lays
    /// against the original's: its `Options::add`s in the order
    /// `panels.py` caught them, merged on (option, type) as
    /// `Options::add@0072c290` merges (the first cell, greyed where all
    /// are), then placed as `setup_selected@008165b0`'s first loop places
    /// them ([`crate::frame::slots::place`]). Each cell whole: option,
    /// type, `disable` and grid. (buildings whose cells equal, buildings,
    /// cells both, theirs, ours), and the Libraries' (equal, of).
    ///
    /// As found (the city arm alone): (246, 314, 210, 482, 210), the
    /// Libraries (0, 32): each Library places five of its 35 adds, at
    /// (0, 2), (1, 2), (2, 2), (4, 2) and the age's (1, 1), and ours laid
    /// none. What stands apart: the Markets (26), the unfinished and the
    /// trainers' arms (4901c). Made to fail: the research by type alone,
    /// not by pass, (254, 314, 370, 482, 370), the Libraries (8, 32).
    ///
    /// Item 4928: (278, 314, 370, 482, 370) -> (305, 314, 445, 482, 445),
    /// the Markets (0, 26) -> (26, 26). A Market trains its `CARAVAN` and
    /// `MERCHANT` at their cells and takes its rally point at (4, 0) (the
    /// gather block's `is(0x1b4)` arm); an unfinished building its rally
    /// point alone (the block stands outside `is_active`), which makes
    /// two unfinished Markets and an unfinished centre (414 at 987)
    /// whole. What stands apart: the trainers' arms (4901c), 9. Made to
    /// fail: the Market's rally at (3, 3), (279, 314, 419, 482, 445), the
    /// Markets (0, 26).
    ///
    /// Item 4934: (305, 314, 445, 482, 445) -> (305, 314, 1405, 1442,
    /// 1405), a named re-scope, not a gain. A Library selected alone draws
    /// `IFACELIBRARY` (run1935), so its row counts the window's 35 buttons,
    /// not the grid's five cells: each add at its button's (row, id)
    /// ([`crate::frame::library::cell`]), its `disable` against the
    /// button's not lit (`update_visibility`'s no-draw or not enabled).
    /// 482 − 32 × 5 + 32 × 35 = 1442. The Libraries stand at 32 of 32. The
    /// count checks each type's button and its lit state; the (row, id)
    /// map keys both sides, so it is run1935's pixels that check the map.
    /// Made to fail: a tech with its prerequisites held left undrawn,
    /// (273, 314, 1290, 1442, 1405), the Libraries (0, 32).
    ///
    /// Item 4960: (305, 314, 1405, 1442, 1405) -> (305, 314, 1469, 1506,
    /// 1469), a named re-scope, not a gain. `SELL` and `BUY`, off the grid
    /// at (−1, 2) and (−1, 3), are laid by the Market's window
    /// (`IFaceMarket::setup_selected@008134d0`, [`crate::frame::slots::market_lay`])
    /// at the good's column on both sides: 64 cells more, the Markets 26 of
    /// 26 with them. Made to fail: `SELL` greyed under 10,000, not 100,
    /// (289, 314, 1437, 1506, 1469), the Markets (10, 26). `BUY` greyed at
    /// the sell price moves nothing: no packet's wealth falls between.
    const HUD_BUILDING_CELLS: (usize, usize, usize, usize, usize) = (305, 314, 1469, 1506, 1469);
    const HUD_LIBRARY_CELLS: (usize, usize) = (32, 32);
    const HUD_MARKET_CELLS: (usize, usize) = (26, 26);

    #[test]
    fn the_building_cells_of_the_packets_on_our_walk() {
        use crate::frame::library;
        use crate::frame::slots::{Slot, place, selected};
        let dir = std::env::var_os("RON_PANELS_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default())
                    .join("ron-data/panels")
            });
        let files = tsvs_in_tree(&dir).unwrap_or_default();
        let Some(roster) = install_roster() else {
            println!("skipping: no install");
            return;
        };
        if files.is_empty() {
            println!("skipping: no panels on disk (RON_PANELS_DIR, ~/ron-data/panels)");
            return;
        }
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let art = crate::frame::slots::SlotArt::load(&root).expect("the slots' art");
        let frame_of = |f: &str| -> i64 { f.rsplit('-').next().unwrap().parse().unwrap() };
        type Adds = std::collections::BTreeMap<(i32, i32), (i32, Vec<Slot>)>;
        let mut held: Vec<(i64, String, Adds)> = Vec::new();
        for f in files {
            let name = f.file_stem().unwrap().to_string_lossy().into_owned();
            if PANEL_UNHELD.iter().any(|r| name.starts_with(r)) {
                continue;
            }
            let mut adds = Adds::new();
            for line in std::fs::read_to_string(&f).unwrap().lines() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let c: Vec<i32> = line
                    .split('\t')
                    .take(10)
                    .map(|v| v.parse().expect("a panels.py row"))
                    .collect();
                assert!(c[4] != -1, "{name}: a run that did not return: {line}");
                let e = adds.entry((c[1], c[2])).or_insert((c[3], Vec::new()));
                let add = Slot {
                    option: c[4],
                    ty: c[7],
                    disable: c[8],
                    grid: (c[5], c[6]),
                };
                match e
                    .1
                    .iter_mut()
                    .find(|s| (s.option, s.ty) == (add.option, add.ty))
                {
                    Some(s) => s.disable = s.disable.min(add.disable),
                    None => e.1.push(add),
                }
            }
            held.push((frame_of(&name), name, adds));
        }
        held.sort_by_key(|h| h.0);
        let mut r = match lobby() {
            Ok(r) => r,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let orders = script::script();
        let mut next = 0;
        let mut count = (0, 0, 0, 0, 0);
        let mut library = (0, 0);
        let mut market = (0, 0);
        for (frame, file, adds) in &held {
            while r.frame() < *frame {
                while next < orders.len() && i64::from(orders[next].0) == r.frame() {
                    r.issue(&orders[next]);
                    next += 1;
                }
                r.step();
            }
            let sim = r.sim();
            for b in sim.buildings.iter().filter(|b| b.alive && b.health > 0) {
                let (who, object) = (i32::from(b.owner), i32::from(b.index));
                let ty =
                    b.ty.map_or(-1, |t| t as i32 + rondata::load::BASE_BUILDTYPES);
                let theirs = adds
                    .get(&(who, object))
                    .map(|(_, a)| crate::frame::slots::market_lay(place(a, art.cells), a))
                    .unwrap_or_default();
                let id = ObjId {
                    who: b.owner,
                    o: b.index,
                };
                let ours = selected(sim, &roster, &art, b.owner, &[id]);
                // Item 4934: a Library's adds by the window's button, (row,
                // id) of `setup_buttons`' map, the add's `disable` against
                // the button's not lit (not drawn or not enabled); both by
                // cell.
                let (theirs, ours) = if ty == 0x1b3 || ours.iter().any(library::is_window) {
                    let mut t: Vec<Slot> = adds
                        .get(&(who, object))
                        .map(|(_, a)| {
                            a.iter()
                                .filter_map(|s| {
                                    let (row, id) = library::cell(sim, &roster, s.ty)?;
                                    Some(Slot {
                                        grid: (library::LIBRARY + 1 + id, row),
                                        ..*s
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let mut o: Vec<Slot> = ours
                        .iter()
                        .map(|s| Slot {
                            disable: i32::from(s.disable != 0),
                            ..*s
                        })
                        .collect();
                    t.sort_by_key(|s| (s.grid.1, s.grid.0));
                    o.sort_by_key(|s| (s.grid.1, s.grid.0));
                    (t, o)
                } else {
                    (theirs, ours)
                };
                count.1 += 1;
                let whole = theirs == ours;
                if whole {
                    count.0 += 1;
                }
                count.2 += theirs.iter().filter(|s| ours.contains(s)).count();
                count.3 += theirs.len();
                count.4 += ours.len();
                if ty == 0x1b3 {
                    library.1 += 1;
                    library.0 += usize::from(whole);
                }
                if ty == 0x1b4 {
                    market.1 += 1;
                    market.0 += usize::from(whole);
                }
                if !whole {
                    println!(
                        "CELLS {file} who {who} object {object} type {ty}: theirs {theirs:?}, ours {ours:?}"
                    );
                }
            }
        }
        println!("HUD_BUILDING_CELLS {count:?}, the Libraries {library:?}, the Markets {market:?}");
        assert_eq!(count, HUD_BUILDING_CELLS);
        assert_eq!(library, HUD_LIBRARY_CELLS);
        assert_eq!(market, HUD_MARKET_CELLS);
    }

    /// **The build pages' cells on disk** (item 5392): rows of `K` whose
    /// cell is ours, of `M`, over the 18 files (36 citizens, 108 pages).
    /// Seen red on (0, 0) before the count was read.
    const HUD_BUILD_PAGE_CELLS: (usize, usize) = (1797, 1797);

    /// **A build page's cells are the original's, K of M** (item 5392,
    /// `docs/RENDERER.md` §6.28). Every add of every citizen's three
    /// pages on disk (`~/ron-data/pages/*.tsv`, `panels.py --citizens`:
    /// the cell `Options::add` was passed, columns 7 and 8): a building's
    /// against its rules' cell ([`SlotArt::build_grid`]), and a turn's
    /// (`BACK`, `NEXT`, `CANCEL`) against [`TURN_CELLS`]. A row with a cell
    /// of ours other than theirs is printed.
    ///
    /// [`SlotArt::build_grid`]: crate::frame::slots::SlotArt::build_grid
    /// [`TURN_CELLS`]: crate::frame::slots::TURN_CELLS
    #[test]
    fn a_build_page_s_cells_are_the_original_s_k_of_m() {
        let dir = std::env::var_os("RON_PAGES_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default())
                    .join("ron-data/pages")
            });
        let files = tsvs_in_tree(&dir).unwrap_or_default();
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        if files.is_empty() || !root.join("data").is_dir() {
            println!("skipping: no pages on disk (RON_PAGES_DIR, ~/ron-data/pages) or no install");
            return;
        }
        let art = crate::frame::slots::SlotArt::load(&root).expect("the slots' art");
        let (mut k, mut m) = (0, 0);
        for f in &files {
            for line in std::fs::read_to_string(f).unwrap().lines() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let c: Vec<i32> = line
                    .split('\t')
                    .take(11)
                    .map(|v| v.parse().expect("a panels.py --citizens row"))
                    .collect();
                let (page, option, theirs, ty) = (c[4], c[5], (c[6], c[7]), c[8]);
                if !(0..=2).contains(&page) {
                    continue;
                }
                let ours = if ty >= 0 && (0..=2).contains(&option) {
                    art.build_grid(ty)
                } else {
                    crate::frame::slots::TURN_CELLS
                        .iter()
                        .find(|(o, _)| *o == option)
                        .map(|(_, g)| *g)
                };
                m += 1;
                if ours == Some(theirs) {
                    k += 1;
                } else {
                    println!(
                        "CELL {}: page {page} option {option} type {ty}: theirs {theirs:?}, ours {ours:?}",
                        f.display()
                    );
                }
            }
        }
        println!("HUD_BUILD_PAGE_CELLS ({k}, {m}) over {} files", files.len());
        assert_eq!((k, m), HUD_BUILD_PAGE_CELLS);
    }

    /// The citizens' pages (item 4337), `~/ron-data/pages/*.tsv` (or
    /// `RON_PAGES_DIR`), `panels.py --citizens`' rows: per (file, frame,
    /// slot, citizen), the buttons of its three pages whole (type, option,
    /// `disable`: columns 9, 6 and 10), sorted, the page's `OPTION_BACK`,
    /// `OPTION_NEXT` and `OPTION_CANCEL` aside.
    fn pages_on_disk() -> Vec<(String, i64, i32, i32, Vec<Button>)> {
        page_rows("RON_PAGES_DIR", "ron-data/pages")
            .into_iter()
            .map(|(f, frame, who, object, rows)| {
                let mut bs: Vec<Button> = rows
                    .into_iter()
                    .filter(|(_, b)| (0..=2).contains(&b.option))
                    .map(|(_, b)| b)
                    .collect();
                bs.sort_unstable();
                (f, frame, who, object, bs)
            })
            .collect()
    }

    /// One citizen's adds, each with the page its run poked (item 4339).
    type PageAdds = Vec<(i32, Button)>;
    /// One standard add with its cell: (option, type, `disable`, grid).
    type CellAdd = (i32, i32, i32, (i32, i32));

    /// **The standard adds with their cells** (item 4887): the rows of
    /// `RON_PAGES_STANDARD_DIR` (default `~/ron-data/pages-standard`) on
    /// the standard panel (page −1), each `(option, type, disable, grid)`
    /// sorted, its spells aside, keyed by (frame, slot, object).
    fn standard_cells_on_disk() -> std::collections::BTreeMap<(i64, i32, i32), Vec<CellAdd>> {
        cells_on_disk("RON_PAGES_STANDARD_DIR", "ron-data/pages-standard")
    }

    /// **Every other unit's standard adds with their cells** (item 4901):
    /// `panels.py --units`' rows under `RON_PAGES_UNITS_DIR` (default
    /// `~/ron-data/pages-units`), as [`standard_cells_on_disk`].
    fn unit_cells_on_disk() -> std::collections::BTreeMap<(i64, i32, i32), Vec<CellAdd>> {
        cells_on_disk("RON_PAGES_UNITS_DIR", "ron-data/pages-units")
    }

    /// **The spell adds with their cells** (item 4911): the `OPTION_SPELL`
    /// rows on the standard panel (page −1) of both `panels.py --citizens
    /// --standard`'s and `--units`' TSVs, as [`cells_on_disk`] keys the
    /// rest.
    fn spell_cells_on_disk() -> std::collections::BTreeMap<(i64, i32, i32), Vec<CellAdd>> {
        let mut out = std::collections::BTreeMap::new();
        for (var, default) in [
            ("RON_PAGES_STANDARD_DIR", "ron-data/pages-standard"),
            ("RON_PAGES_UNITS_DIR", "ron-data/pages-units"),
        ] {
            out.extend(adds_on_disk(var, default, true));
        }
        out
    }

    /// One group's merged options, as the original leaves them: its
    /// members' object ids and each entry `(option, type, disable, grid)`
    /// in the list's order, the spells aside.
    type GroupAdds = (Vec<i16>, Vec<CellAdd>);

    /// **A group's merged options** (item 4908): `panels.py --group`'s rows
    /// under `RON_PAGES_GROUP_DIR` (default `~/ron-data/pages-group`), keyed
    /// by (frame, slot). A run that did not return fails the test.
    fn group_cells_on_disk() -> std::collections::BTreeMap<(i64, i32), GroupAdds> {
        let dir = std::env::var_os("RON_PAGES_GROUP_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default())
                    .join("ron-data/pages-group")
            });
        let mut out: std::collections::BTreeMap<(i64, i32), GroupAdds> =
            std::collections::BTreeMap::new();
        for f in tsvs_in_tree(&dir).unwrap_or_default() {
            for line in std::fs::read_to_string(&f).unwrap().lines() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let c: Vec<&str> = line.split('\t').collect();
                let n = |i: usize| -> i64 { c[i].parse().expect("a panels.py --group row") };
                assert!(
                    n(3) >= 0,
                    "{}: a run that did not return: {line}",
                    f.display()
                );
                let e = out.entry((n(0), n(1) as i32)).or_insert_with(|| {
                    (
                        c[2].split(',')
                            .map(|o| o.parse().expect("an object id"))
                            .collect(),
                        Vec::new(),
                    )
                });
                let option = n(4) as i32;
                if option != OPTION_SPELL {
                    e.1.push((option, n(7) as i32, n(8) as i32, (n(5) as i32, n(6) as i32)));
                }
            }
        }
        out
    }

    fn cells_on_disk(
        var: &str,
        default: &str,
    ) -> std::collections::BTreeMap<(i64, i32, i32), Vec<CellAdd>> {
        adds_on_disk(var, default, false)
    }

    /// The standard panel's adds under `var` with their cells: the spells
    /// alone when `spells`, else every add but the spells.
    fn adds_on_disk(
        var: &str,
        default: &str,
        spells: bool,
    ) -> std::collections::BTreeMap<(i64, i32, i32), Vec<CellAdd>> {
        let dir = std::env::var_os(var)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(default)
            });
        let mut out: std::collections::BTreeMap<_, Vec<_>> = std::collections::BTreeMap::new();
        for f in tsvs_in_tree(&dir).unwrap_or_default() {
            for line in std::fs::read_to_string(&f).unwrap().lines() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let c: Vec<i64> = line
                    .split('\t')
                    .take(11)
                    .map(|v| v.parse().expect("a panels.py --citizens row"))
                    .collect();
                let (page, option) = (c[4] as i32, c[5] as i32);
                if page != -1 || (option == OPTION_SPELL) != spells {
                    continue;
                }
                out.entry((c[0], c[1] as i32, c[2] as i32))
                    .or_default()
                    .push((option, c[8] as i32, c[9] as i32, (c[6] as i32, c[7] as i32)));
            }
        }
        for v in out.values_mut() {
            v.sort_unstable();
        }
        out
    }

    /// Every row of `panels.py --citizens` TSVs under `var` (or
    /// `~/<default>`), per (file, frame, slot, citizen): each add whole
    /// (type, option, `disable`) with the page its run poked (−1 for
    /// `--standard`'s run), in the file's order.
    fn page_rows(var: &str, default: &str) -> Vec<(String, i64, i32, i32, PageAdds)> {
        let dir = std::env::var_os(var)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(default)
            });
        let Some(files) = tsvs_in_tree(&dir) else {
            return Vec::new();
        };
        let mut out: std::collections::BTreeMap<(String, i64, i32, i32), PageAdds> =
            std::collections::BTreeMap::new();
        for f in files {
            let name = f.file_stem().unwrap().to_string_lossy().into_owned();
            for line in std::fs::read_to_string(&f).unwrap().lines() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let c: Vec<i64> = line
                    .split('\t')
                    .take(11)
                    .map(|v| v.parse().expect("a panels.py --citizens row"))
                    .collect();
                let (frame, who, object, page, option, ty, disable) = (
                    c[0],
                    c[1] as i32,
                    c[2] as i32,
                    c[4] as i32,
                    c[5] as i32,
                    c[8] as i32,
                    c[9] as i32,
                );
                assert!(option != -1, "{name}: a run that did not return: {line}");
                out.entry((name.clone(), frame, who, object))
                    .or_default()
                    .push((
                        page,
                        Button {
                            ty,
                            option,
                            disable,
                        },
                    ));
            }
        }
        out.into_iter()
            .map(|((f, frame, who, object), rows)| (f, frame, who, object, rows))
            .collect()
    }

    /// **`HUD_PAGES_WALKED`** (item 4337, `docs/CLIENT_INPUT.md` §32.6):
    /// each held packet's citizens (one a slot; every citizen of a slot
    /// shares its pages, run1600's nineteen of slot 1 measured), the
    /// selection alone on the walk's own scene, and the buttons
    /// [`crate::hud::roster_menu`] draws for it, each whole (type, option,
    /// `disable`), against the original's three pages: (citizens whose
    /// buttons equal, citizens, buttons both draw whole, the original's,
    /// the HUD's). Seen red pinned (0, 0, 0, 0, 0). Widened by item 4343
    /// over run1652 and run1653, which reach the limit, site and
    /// `already_built` arms: each arm perturbed turns it red (§32.8).
    const HUD_PAGES_WALKED: (usize, usize, usize, usize, usize) = (36, 36, 1473, 1473, 1473);
    /// **`HUD_PAGES_STATIC`** (item 4337): the same citizens against the
    /// HUD without the walk, the static [`Roster::builds`], each a clear
    /// `OPTION_BUILD`: the gap [`HUD_PAGES_WALKED`] closed.
    const HUD_PAGES_STATIC: (usize, usize, usize, usize, usize) = (0, 36, 175, 1473, 1908);
    /// **`HUD_PAGES_PRESSED`** (item 4337): of the drawn page buttons,
    /// each pressed at its centre through [`crate::hud::event`], (those
    /// that arm as their `disable` says, pressed): a greyed one arms
    /// nothing, a clear one the placement of its type. Ours:
    /// `Options::exec`'s build arm is not read here. Seen red pinned (0, 0).
    const HUD_PAGES_PRESSED: (usize, usize) = (1473, 1473);
    /// **`HUD_PAGES_PAGED`** (item 4339, `docs/CLIENT_INPUT.md` §32.7):
    /// each held packet's citizen paged through the HUD as the original
    /// pages, one page at a time: the standard panel's page buttons
    /// (`panels.py --citizens --standard`), each pressed, and from each
    /// page so reached `OPTION_NEXT`, `OPTION_BACK` and `OPTION_CANCEL`
    /// pressed: thirteen states a citizen, each the page `Options::exec`'s
    /// arm sets and the buttons drawn on it whole (type, option, `disable`)
    /// against the original's adds in that mode: (citizens every state
    /// equal, citizens, states equal, states). Seen red pinned (0, 0, 0, 0).
    const HUD_PAGES_PAGED: (usize, usize, usize, usize) = (36, 36, 468, 468);
    /// **`HUD_STANDARD_WALKED`** (item 4346, `docs/CLIENT_INPUT.md` §32.9):
    /// each held citizen's standard panel as [`crate::hud::roster_menu`]
    /// draws it with the walk and no page, against the original's
    /// `STANDARD_OPTIONS` adds whole (`panels.py --citizens --standard`;
    /// type, option, `disable`): (citizens equal, citizens, buttons both
    /// whole, the original's, the HUD's). Minted at the base's
    /// (0, 36, 108, 398, 108), the page buttons alone.
    const HUD_STANDARD_WALKED: (usize, usize, usize, usize, usize) = (36, 36, 398, 398, 398);
    /// **`HUD_STANDARD_PRESSED`** (item 4346): of the standard panel's
    /// buttons other than the page buttons, each pressed at its centre
    /// through [`crate::hud::event`], (those that order as the original's
    /// press does, pressed): `OPTION_HALT` the selection's `group` and
    /// `halt`, `OPTION_ALARM_PEASANT` its `group` and `alarm`,
    /// `OPTION_AUTO_EXPLORE` and `OPTION_SPELL` their events' orders,
    /// `OPTION_GARRISON` the armed pick and no order; a greyed one (the
    /// transport button on all 36), nothing.
    const HUD_STANDARD_PRESSED: (usize, usize) = (290, 290);
    /// **`HUD_STANDARD_CELLS`** (item 4887, `docs/RENDERER.md` §6.28): each
    /// held citizen's bar cells ([`crate::frame::slots::unit_arm`], placed
    /// on the 5 × 4 grid) against the original's standard adds with their
    /// grid (`panels.py --citizens --standard`'s `grid_x`, `grid_y`; option,
    /// type, `disable`, cell), its spells aside: (citizens whole, citizens,
    /// cells both, theirs, ours). Seen red pinned as found, no arm:
    /// (0, 36, 0, 0, 0) → whole; the two spell adds on disk stay rows.
    const HUD_STANDARD_CELLS: (usize, usize, usize, usize, usize) = (36, 36, 396, 396, 396);
    /// **`HUD_STANDARD_CELLS_ROUTED`** (item 4887): of those cells, each
    /// one's [`crate::hud::Cell::event`] against the event the roster's
    /// button for the same option sends (a greyed one, none): (equal,
    /// cells). (0, 0) → (396, 396). Item 4911: (396, 396) → (398, 398),
    /// the two citizens' To Arms cells (660 at (4, 1)), each its craft
    /// button's `Event::Spell`, the button found by option and type.
    const HUD_STANDARD_CELLS_ROUTED: (usize, usize) = (398, 398);
    /// **`HUD_UNIT_CELLS`** (item 4901, `docs/RENDERER.md` §6.28): each
    /// held unit that is no citizen, the first of its type a slot
    /// (`panels.py --units`), its bar cells ([`crate::frame::slots::unit_arm`],
    /// placed on the 5 × 4 grid) against the original's standard adds with
    /// their grid, its spells aside: (units whole, units, cells both,
    /// theirs, ours). Seen red pinned as found, the citizen's arm alone:
    /// (0, 67, 0, 334, 0).
    const HUD_UNIT_CELLS: (usize, usize, usize, usize, usize) = (67, 67, 334, 334, 334);
    /// **`HUD_GROUP_CELLS`** (item 4908, `docs/RENDERER.md` §6.28): each
    /// held packet's slots, the group of each slot's first unit of every
    /// type (`panels.py --group`), its merged options
    /// ([`crate::frame::slots::group_arm`]) against the list
    /// `SelectGroup::make_options@00716320` leaves, entry by entry in order
    /// (option, type, `disable`, cell), its spells aside: (groups whole,
    /// groups, entries in place, theirs, ours). As found the client laid no
    /// cell for a group: (0, 36, 0, 396, 0). Made to fail: without the
    /// four passes' order, (31, 36, 363, 396, 396). No held group greys
    /// one member's add and not another's, so `Options::add`'s `disable`
    /// merge is not reached by it.
    const HUD_GROUP_CELLS: (usize, usize, usize, usize, usize) = (36, 36, 396, 396, 396);
    /// **`HUD_SPELL_CELLS`** (item 4911, `docs/RENDERER.md` §6.28): each
    /// held citizen and each other held unit of the two counts above, the
    /// spells its bar lays ([`crate::frame::slots::spell_adds`] through
    /// [`crate::frame::slots::unit_arm`], placed on the 5 × 4 grid)
    /// against the original's `OPTION_SPELL` adds with their grid (type,
    /// `disable`, cell): (objects whole, objects, cells both, theirs,
    /// ours). As found no spell was a cell (a row of buttons):
    /// (56, 103, 0, 53, 0). Made to fail: the column one past the row's
    /// `GRID_X`, (56, 103, 0, 53, 51); without the pack test, a packed
    /// Merchant's Pack on run1590's 3596, (102, 103, 53, 53, 54).
    const HUD_SPELL_CELLS: (usize, usize, usize, usize, usize) = (103, 103, 53, 53, 53);

    /// **The citizen's build pages, on our walk** (item 4337): every held
    /// packet's citizens, the original's pages (`UnitOut::make_options@00615fc0`
    /// in `BUILD_OPTIONS` mode, run by `tools/recomp/panels.py --citizens`)
    /// against the HUD's on our walk of the minted script at that frame,
    /// the citizen found by slot and object id.
    #[test]
    fn the_pages_of_the_packets_on_our_walk() {
        let pages = pages_on_disk();
        let Some(roster) = install_roster() else {
            println!("skipping: no install");
            return;
        };
        if pages.is_empty() {
            println!("skipping: no pages on disk (RON_PAGES_DIR, ~/ron-data/pages)");
            return;
        }
        let mut r = match lobby() {
            Ok(r) => r,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let mut pages = pages;
        pages.sort_by_key(|(_, frame, ..)| *frame);
        let orders = script::script();
        let mut next = 0;
        let mut hud = (0, 0, 0, 0, 0);
        let mut statics = (0, 0, 0, 0, 0);
        let mut presses = (0, 0);
        let mut paged = (0, 0, 0, 0);
        let mut standard_row = (0, 0, 0, 0, 0);
        let mut standard_pressed = (0, 0);
        let keyed =
            |var, default| -> std::collections::BTreeMap<(i64, i32, i32), Vec<(i32, Button)>> {
                page_rows(var, default)
                    .into_iter()
                    .map(|(_, frame, who, object, rows)| ((frame, who, object), rows))
                    .collect()
            };
        let all = keyed("RON_PAGES_DIR", "ron-data/pages");
        let standard = keyed("RON_PAGES_STANDARD_DIR", "ron-data/pages-standard");
        let standard_cells = standard_cells_on_disk();
        let unit_cells = unit_cells_on_disk();
        let group_cells = group_cells_on_disk();
        let spell_cells = spell_cells_on_disk();
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "../../game".into());
        let art = crate::frame::slots::SlotArt::load(&root).expect("the slots' art");
        let mut spell_row = (0, 0, 0, 0, 0);
        // Item 4911: one object's spells, as laid, against the original's.
        let spell_tally = |row: &mut (usize, usize, usize, usize, usize),
                           key: (i64, i32, i32),
                           laid: &[crate::frame::slots::Slot]| {
            let mut ours: Vec<CellAdd> = laid
                .iter()
                .filter(|c| c.option == OPTION_SPELL)
                .map(|c| (c.option, c.ty, c.disable, c.grid))
                .collect();
            ours.sort_unstable();
            let theirs = spell_cells.get(&key).cloned().unwrap_or_default();
            row.1 += 1;
            row.0 += usize::from(theirs == ours);
            row.2 += theirs.iter().filter(|x| ours.contains(x)).count();
            row.3 += theirs.len();
            row.4 += ours.len();
            if theirs != ours {
                println!("SPELL CELLS {key:?}: theirs {theirs:?}, ours {ours:?}");
            }
        };
        let mut group_row = (0, 0, 0, 0, 0);
        let mut units_row = (0, 0, 0, 0, 0);
        let mut units_frame = None;
        let mut cells_row = (0, 0, 0, 0, 0);
        let mut cells_routed = (0, 0);
        let tally =
            |row: &mut (usize, usize, usize, usize, usize), theirs: &[Button], ours: &[Button]| {
                row.1 += 1;
                if theirs == ours {
                    row.0 += 1;
                }
                row.2 += theirs.iter().filter(|x| ours.contains(x)).count();
                row.3 += theirs.len();
                row.4 += ours.len();
            };
        for (file, frame, who, object, buttons) in &pages {
            while r.frame() < *frame {
                while next < orders.len() && i64::from(orders[next].0) == r.frame() {
                    r.issue(&orders[next]);
                    next += 1;
                }
                r.step();
            }
            let sim = r.sim();
            // Item 4901: every other unit the packet's frame holds, once a
            // frame, its bar cells against the original's adds.
            if units_frame != Some(*frame) {
                units_frame = Some(*frame);
                // Item 4908: each slot's group, its merged list in order.
                for ((_, gw), (members, theirs)) in
                    group_cells.range((*frame, i32::MIN)..=(*frame, i32::MAX))
                {
                    let ids: Vec<ObjId> = members
                        .iter()
                        .map(|&o| ObjId {
                            who: *gw as sim::Player,
                            o,
                        })
                        .collect();
                    let ours: Vec<CellAdd> =
                        crate::frame::slots::group_arm(sim, &art, *gw as sim::Player, &ids)
                            .iter()
                            .filter(|c| c.option != OPTION_SPELL)
                            .map(|c| (c.option, c.ty, c.disable, c.grid))
                            .collect();
                    group_row.1 += 1;
                    group_row.0 += usize::from(*theirs == ours);
                    group_row.2 += theirs.iter().zip(&ours).filter(|(a, b)| a == b).count();
                    group_row.3 += theirs.len();
                    group_row.4 += ours.len();
                    if *theirs != ours {
                        println!(
                            "GROUP CELLS {file} frame {frame} who {gw} {members:?}: theirs {theirs:?}, ours {ours:?}"
                        );
                    }
                }
                for ((_, uw, uo), theirs) in
                    unit_cells.range((*frame, i32::MIN, i32::MIN)..=(*frame, i32::MAX, i32::MAX))
                {
                    let id = ObjId {
                        who: *uw as sim::Player,
                        o: *uo as i16,
                    };
                    let laid = crate::frame::slots::place(
                        &crate::frame::slots::unit_arm(sim, &art, *uw as sim::Player, &[id]),
                        (5, 4),
                    );
                    spell_tally(&mut spell_row, (*frame, *uw, *uo), &laid);
                    let mut ours: Vec<_> = laid
                        .iter()
                        .filter(|c| c.option != OPTION_SPELL)
                        .map(|c| (c.option, c.ty, c.disable, c.grid))
                        .collect();
                    ours.sort_unstable();
                    units_row.1 += 1;
                    units_row.0 += usize::from(*theirs == ours);
                    units_row.2 += theirs.iter().filter(|x| ours.contains(x)).count();
                    units_row.3 += theirs.len();
                    units_row.4 += ours.len();
                    if *theirs != ours {
                        println!(
                            "UNIT CELLS {file} frame {frame} who {uw} unit {uo}: theirs not laid {:?}, laid not theirs {:?}",
                            theirs
                                .iter()
                                .filter(|x| !ours.contains(x))
                                .collect::<Vec<_>>(),
                            ours.iter()
                                .filter(|x| !theirs.contains(x))
                                .collect::<Vec<_>>()
                        );
                    }
                }
            }
            let u = sim
                .units
                .iter()
                .find(|u| u.alive() && u.owner as i32 == *who && i32::from(u.index) == *object)
                .unwrap_or_else(|| panic!("{file}: no unit {who}/{object} on our walk"));
            assert!(
                u.ty.is_some_and(|t| CITIZENS.contains(&(t as i32 + rondata::load::BASE_UNITTYPES))),
                "{file}: {who}/{object} is not a citizen on our walk"
            );
            let scene = sim.observe(Some(*who as sim::Player));
            let mut input = Input::new(*who as u8);
            input.roster = std::sync::Arc::new(roster.clone());
            input.selection = vec![ObjId {
                who: *who as sim::Player,
                o: *object as i16,
            }];
            let drawn = |input: &Input, sim| {
                let mut d: Vec<Button> = crate::hud::roster_menu(input, &scene, sim, HUD_SIZE)
                    .iter()
                    .map(|x| x.button)
                    .collect();
                d.sort_unstable();
                d
            };
            // The three pages, one at a time (item 4339): their buildings,
            // each page's own three buttons aside.
            let mut walked = Vec::new();
            for k in 0..3 {
                let paged = Input {
                    page: Some(k),
                    ..input.clone()
                };
                walked.extend(drawn(&paged, Some(sim)).into_iter().filter(|b| b.ty >= 0));
            }
            walked.sort_unstable();
            let statik = drawn(&input, None);
            let terrain = TerrainScene::default();
            let c = crate::pinned_camera();
            let v = View {
                sim: Some(sim),
                cells: &[],
                ..view(&c, &scene, &terrain)
            };
            for k in 0..3 {
                let paged = Input {
                    page: Some(k),
                    ..input.clone()
                };
                for b in crate::hud::roster_menu(&paged, &scene, Some(sim), HUD_SIZE) {
                    if b.ty() < 0 {
                        continue;
                    }
                    let (x, y) = b.rect.centre();
                    let mut pressed = paged.clone();
                    let got =
                        crate::hud::event(&mut pressed, HUD_SIZE, 1, Event::Press { x, y }, &v);
                    presses.1 += 1;
                    let armed = pressed.placing == Some(b.ty());
                    if got.is_none() && armed != b.greyed() && (armed || pressed.placing.is_none())
                    {
                        presses.0 += 1;
                    }
                }
            }
            // The paging (item 4339): theirs in each mode, the standard
            // panel's page buttons and each page's adds whole.
            let rows = |page: i32| -> Vec<Button> {
                let src = if page < 0 { &standard } else { &all };
                let mut t: Vec<Button> = src
                    .get(&(*frame, *who, *object))
                    .into_iter()
                    .flatten()
                    .filter(|(p, b)| {
                        *p == page
                            && if page < 0 {
                                // The standard panel whole (item 4346).
                                true
                            } else {
                                b.option == page
                                    || [OPTION_NEXT, OPTION_BACK, OPTION_CANCEL].contains(&b.option)
                            }
                    })
                    .map(|(_, b)| *b)
                    .collect();
                t.sort_unstable();
                t
            };
            let state = |inp: &Input, want: Option<i32>| {
                inp.page == want && drawn(inp, Some(sim)) == rows(want.unwrap_or(-1))
            };
            let press = |inp: &Input, option: i32| -> Option<Input> {
                let b = crate::hud::roster_menu(inp, &scene, Some(sim), HUD_SIZE)
                    .into_iter()
                    .find(|b| b.ty() < 0 && b.button.option == option)?;
                let (x, y) = b.rect.centre();
                let mut next = inp.clone();
                let got = crate::hud::event(&mut next, HUD_SIZE, 1, Event::Press { x, y }, &v);
                got.is_none().then_some(next)
            };
            // The standard panel (item 4346): drawn whole, and each of
            // its other buttons pressed.
            let ours = drawn(&input, Some(sim));
            let theirs = rows(-1);
            tally(&mut standard_row, &theirs, &ours);
            // The bar's cells (item 4887): the unit arm placed, against
            // the original's adds with their grid.
            let id = ObjId {
                who: *who as sim::Player,
                o: *object as i16,
            };
            let laid = crate::frame::slots::place(
                &crate::frame::slots::unit_arm(sim, &art, *who as sim::Player, &[id]),
                (5, 4),
            );
            spell_tally(&mut spell_row, (*frame, *who, *object), &laid);
            let mut ours_cells: Vec<_> = laid
                .iter()
                .filter(|c| c.option != OPTION_SPELL)
                .map(|c| (c.option, c.ty, c.disable, c.grid))
                .collect();
            ours_cells.sort_unstable();
            let theirs_cells = standard_cells
                .get(&(*frame, *who, *object))
                .cloned()
                .unwrap_or_default();
            cells_row.1 += 1;
            cells_row.0 += usize::from(theirs_cells == ours_cells);
            cells_row.2 += theirs_cells
                .iter()
                .filter(|x| ours_cells.contains(x))
                .count();
            cells_row.3 += theirs_cells.len();
            cells_row.4 += ours_cells.len();
            if theirs_cells != ours_cells {
                println!(
                    "CELLS {file} frame {frame} who {who} citizen {object}: \
                     theirs not laid {:?}, laid not theirs {:?}",
                    theirs_cells
                        .iter()
                        .filter(|x| !ours_cells.contains(x))
                        .collect::<Vec<_>>(),
                    ours_cells
                        .iter()
                        .filter(|x| !theirs_cells.contains(x))
                        .collect::<Vec<_>>()
                );
            }
            let u = citizen_of(sim, *who as sim::Player, id).expect("a citizen");
            for slot in &laid {
                cells_routed.1 += 1;
                let cell = crate::hud::Cell {
                    slot: *slot,
                    rect: crate::hud::Rect {
                        x: 0,
                        y: 0,
                        w: 1,
                        h: 1,
                    },
                };
                let want = standard_panel(sim, &scene, u)
                    .into_iter()
                    .find(|(_, b)| b.option == slot.option && b.ty == slot.ty)
                    .and_then(|(ev, b)| (b.disable == 0).then_some(ev));
                if cell.event() == want {
                    cells_routed.0 += 1;
                } else {
                    println!(
                        "CELL EVENT {file} frame {frame}: {slot:?} {:?} {want:?}",
                        cell.event()
                    );
                }
            }
            if theirs != ours {
                println!(
                    "STANDARD {file} frame {frame} who {who} citizen {object}: \
                     theirs not drawn {:?}, drawn not theirs {:?}",
                    theirs
                        .iter()
                        .filter(|x| !ours.contains(x))
                        .collect::<Vec<_>>(),
                    ours.iter()
                        .filter(|x| !theirs.contains(x))
                        .collect::<Vec<_>>()
                );
            }
            for b in crate::hud::roster_menu(&input, &scene, Some(sim), HUD_SIZE) {
                if b.ty() < 0 && (OPTION_BUILD..=OPTION_BUILD_WONDER).contains(&b.button.option) {
                    continue;
                }
                let (x, y) = b.rect.centre();
                let mut pressed = input.clone();
                let got = crate::hud::event(&mut pressed, HUD_SIZE, 1, Event::Press { x, y }, &v);
                standard_pressed.1 += 1;
                let last = got.as_ref().and_then(|o| o.2.last());
                let ok = match (b.greyed(), b.button.option) {
                    (true, _) => {
                        got.is_none()
                            && pressed.page.is_none()
                            && pressed.placing.is_none()
                            && !pressed.garrisoning
                            && pressed.picking.is_none()
                    }
                    (_, OPTION_HALT) => last == Some(&Command::Halt),
                    (_, OPTION_ALARM_PEASANT) => last == Some(&Command::Alarm),
                    (_, OPTION_GARRISON) => got.is_none() && pressed.garrisoning,
                    (_, o @ (OPTION_MOVE_TO | OPTION_ATTACK_TO | OPTION_REPAIR)) => {
                        got.is_none() && pressed.picking == Some(o)
                    }
                    (_, OPTION_AUTO_EXPLORE | OPTION_SPELL) => {
                        got.is_some() && got == input.clone().event(1, b.ev, &v)
                    }
                    _ => {
                        got.is_none()
                            && pressed.page.is_none()
                            && pressed.placing.is_none()
                            && !pressed.garrisoning
                            && pressed.picking.is_none()
                    }
                };
                if ok {
                    standard_pressed.0 += 1;
                } else {
                    println!(
                        "STANDARD PRESS {file} frame {frame} who {who}: {:?} gave {got:?}",
                        b.button
                    );
                }
            }
            let mut good = (usize::from(state(&input, None)), 1);
            for k in [OPTION_BUILD, OPTION_BUILD_MILITARY, OPTION_BUILD_WONDER] {
                good.1 += 4;
                let Some(on) = press(&input, k) else {
                    continue;
                };
                good.0 += usize::from(state(&on, Some(k)));
                for (turn, want) in [
                    (OPTION_NEXT, Some((k + 1) % 3)),
                    (OPTION_BACK, Some((k + 2) % 3)),
                    (OPTION_CANCEL, None),
                ] {
                    good.0 += usize::from(press(&on, turn).is_some_and(|i| state(&i, want)));
                }
            }
            paged.1 += 1;
            paged.2 += good.0;
            paged.3 += good.1;
            if good.0 == good.1 {
                paged.0 += 1;
            } else {
                println!(
                    "PAGED {file} frame {frame} who {who} citizen {object}: {} of {} states",
                    good.0, good.1
                );
            }
            tally(&mut hud, buttons, &walked);
            tally(&mut statics, buttons, &statik);
            if *buttons != walked {
                println!(
                    "PAGES {file} frame {frame} who {who} citizen {object}: \
                     theirs not drawn {:?}, drawn not theirs {:?}",
                    buttons
                        .iter()
                        .filter(|x| !walked.contains(x))
                        .collect::<Vec<_>>(),
                    walked
                        .iter()
                        .filter(|x| !buttons.contains(x))
                        .collect::<Vec<_>>()
                );
            }
        }
        println!("HUD_PAGES_WALKED {hud:?}");
        println!("HUD_PAGES_STATIC {statics:?}");
        println!("HUD_PAGES_PRESSED {presses:?}");
        println!("HUD_PAGES_PAGED {paged:?}");
        println!("HUD_STANDARD_WALKED {standard_row:?}");
        println!("HUD_STANDARD_PRESSED {standard_pressed:?}");
        assert_eq!(hud, HUD_PAGES_WALKED);
        assert_eq!(statics, HUD_PAGES_STATIC);
        assert_eq!(presses, HUD_PAGES_PRESSED);
        assert_eq!(paged, HUD_PAGES_PAGED);
        assert_eq!(standard_row, HUD_STANDARD_WALKED);
        assert_eq!(standard_pressed, HUD_STANDARD_PRESSED);
        println!("HUD_STANDARD_CELLS {cells_row:?}");
        println!("HUD_UNIT_CELLS {units_row:?}");
        assert_eq!(units_row, HUD_UNIT_CELLS);
        println!("HUD_GROUP_CELLS {group_row:?}");
        assert_eq!(group_row, HUD_GROUP_CELLS);
        println!("HUD_SPELL_CELLS {spell_row:?}");
        assert_eq!(spell_row, HUD_SPELL_CELLS);
        println!("HUD_STANDARD_CELLS_ROUTED {cells_routed:?}");
        assert_eq!(cells_row, HUD_STANDARD_CELLS);
        assert_eq!(cells_routed, HUD_STANDARD_CELLS_ROUTED);
    }

    /// **`PAGE_TURNS_RUN`** (item 4343, `docs/CLIENT_INPUT.md` §32.8):
    /// `Options::exec`'s page turns run on packets (`panels.py --turns`,
    /// `~/ron-data/pages-turns/*.tsv` or `RON_PAGE_TURNS_DIR`): each row a
    /// start (the standard panel or a page), a press (a page button,
    /// `OPTION_NEXT`, `OPTION_BACK`, `OPTION_CANCEL`) under three or two
    /// pages, and the mode the original's run leaves; against [`turn`]:
    /// (rows equal, rows). Seen red pinned (0, 0).
    const PAGE_TURNS_RUN: (usize, usize) = (63, 63);

    /// **The page turns, against the original's own runs** (item 4343):
    /// each row's start and press through [`turn`], the page it leaves
    /// against the mode and `mode_data` `exec` left on the packet.
    #[test]
    fn the_page_turns_of_the_packets() {
        let dir = std::env::var_os("RON_PAGE_TURNS_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default())
                    .join("ron-data/pages-turns")
            });
        let Some(files) = tsvs_in_tree(&dir) else {
            println!("skipping: no turns on disk (RON_PAGE_TURNS_DIR, ~/ron-data/pages-turns)");
            return;
        };
        // `OptionMode`: `STANDARD_OPTIONS` 0 is no page, `BUILD_OPTIONS` 1
        // is page `mode_data`; any other mode is no state of ours.
        let page = |mode: i64, data: i64| match mode {
            0 => Ok(None),
            1 => Ok(Some(data as i32)),
            m => Err(m),
        };
        let mut run = (0, 0);
        for f in &files {
            for line in std::fs::read_to_string(f).unwrap().lines() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let c: Vec<i64> = line
                    .split('\t')
                    .take(9)
                    .map(|v| v.parse().expect("a panels.py --turns row"))
                    .collect();
                assert!(c[7] != -1, "{f:?}: a run that did not return: {line}");
                let (n, option) = (c[3] as i32, c[6] as i32);
                let from = page(c[4], c[5]).expect("a start the harness poked");
                let theirs = page(c[7], c[8]);
                let ours = turn(option, from, n);
                run.1 += 1;
                if theirs == Ok(ours) {
                    run.0 += 1;
                } else {
                    println!(
                        "TURN {f:?}: pages {n} from {from:?} option {option:#x}: theirs {theirs:?}, ours {ours:?}"
                    );
                }
            }
        }
        println!("PAGE_TURNS_RUN {run:?}");
        assert_eq!(run, PAGE_TURNS_RUN);
    }

    /// **`PAGE_ARMS_WALKED`** (item 4339, `docs/CLIENT_INPUT.md` §32.7): on
    /// our walk of the minted script, each frame where a slot's state for
    /// the page loop's four idle arms changes, as (frame, slot,
    /// `at_city_limit`, `wonders_built`, the wonder types it has sited),
    /// over the whole 24,000 frames. Slot 1 is under its limit on 383..577
    /// and from 7431; it sites the Pyramids (526) on 12783 and finishes it
    /// on 14312. No `obs` arm fires on any frame ([`PAGE_ARMS_OBS`]).
    const PAGE_ARMS_WALKED: [(i64, usize, bool, u32, &[i32]); 8] = [
        (1, 0, true, 0, &[]),
        (1, 1, true, 0, &[]),
        (383, 1, false, 0, &[]),
        (577, 1, true, 0, &[]),
        (7431, 1, false, 0, &[]),
        (12783, 1, false, 0, &[526]),
        (14312, 0, true, 1, &[]),
        (14312, 1, false, 1, &[]),
    ];
    /// The frames of our walk on which a page type is obsolete for a
    /// slot (`obs_flags` or `has_tech(obs)`): none.
    const PAGE_ARMS_OBS: usize = 0;
    /// **`PAGE_ARMS_HELD`** (item 4339): of the held packets' citizens
    /// ([`pages_on_disk`]), those whose slot stands, at the packet's frame
    /// on our walk, under its city limit, or with a wonder built or sited:
    /// three since item 4343 (`docs/CLIENT_INPUT.md` §32.8), run1652's
    /// slot 1 at 13000 (the Pyramids sited, under its limit) and run1653's
    /// two slots at 14400 (`already_built`; slot 1 under its limit). Item
    /// 4339's held packets reach none. Seen red at 0, the pin before them.
    const PAGE_ARMS_HELD: usize = 3;

    /// **The page loop's idle arms on our walk** (item 4339): where on the
    /// minted game a packet would reach them, and that no held packet does.
    #[test]
    fn the_page_arms_on_our_walk() {
        let Some(roster) = install_roster() else {
            println!("skipping: no install");
            return;
        };
        let mut r = match lobby() {
            Ok(r) => r,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let held: std::collections::BTreeSet<(i64, i32)> = pages_on_disk()
            .into_iter()
            .map(|(_, frame, who, ..)| (frame, who))
            .collect();
        let orders = script::script();
        let mut next = 0;
        let mut last: Vec<Option<(bool, u32, Vec<i32>)>> = vec![None; 8];
        let (mut changes, mut obs, mut armed) = (Vec::new(), 0, 0);
        while r.frame() < 24_000 {
            while next < orders.len() && i64::from(orders[next].0) == r.frame() {
                r.issue(&orders[next]);
                next += 1;
            }
            r.step();
            let (sim, frame) = (r.sim(), r.frame());
            let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
            for (who, p) in sim.tech.iter().enumerate().take(8) {
                let mut sites = Vec::new();
                for &(ti, ..) in &roster.pages {
                    let Some(rec) = usize::try_from(ti - rondata::load::BASE_BUILDTYPES).ok()
                    else {
                        continue;
                    };
                    let Some(t) = sim.tables.build_types.get(rec).and_then(|b| b.tree) else {
                        continue;
                    };
                    if p.obs[t] || tree.has_tech_p(setup, p, tree.types[t].obs) {
                        obs += 1;
                    }
                    if WONDERS.contains(&ti) && sim.num_sites_of(who as sim::Player, rec) > 0 {
                        sites.push(ti);
                    }
                }
                let limit = sim.at_city_limit(who as sim::Player);
                let now = (limit, sim.cities.wonders_built, sites);
                if held.contains(&(frame, who as i32))
                    && (!now.0 || now.1 != 0 || !now.2.is_empty())
                {
                    armed += 1;
                }
                if last[who].as_ref() != Some(&now) {
                    println!("PAGE_ARMS frame {frame} who {who}: {now:?}");
                    changes.push((frame, who, now.0, now.1, now.2.clone()));
                    last[who] = Some(now);
                }
            }
        }
        let pinned: Vec<_> = PAGE_ARMS_WALKED
            .iter()
            .map(|&(f, w, l, b, s)| (f, w, l, b, s.to_vec()))
            .collect();
        println!("PAGE_ARMS_OBS {obs} PAGE_ARMS_HELD {armed}");
        assert_eq!(changes, pinned);
        assert_eq!(obs, PAGE_ARMS_OBS);
        assert_eq!(armed, PAGE_ARMS_HELD);
    }

    /// **`INPUT_ROSTER_QUEUES`** (item 4290, `docs/CLIENT_INPUT.md` §32):
    /// of the packages the recordings on disk carry whose order is a
    /// `queue_up` of one, those a press on the roster's button for its type
    /// mints field for field, the package's orders whole, with the
    /// package's group selected as buildings of the first type whose panel
    /// queues it. Seen red pinned (0, 0), and at (256, 257) while the
    /// roster's rows ran under the disband button.
    const INPUT_ROSTER_QUEUES: (usize, usize) = (257, 257);

    /// **Every recorded `queue_up`, from the roster** (item 4290): each
    /// package's group (or for an empty group the slot's last full one)
    /// made buildings of a type whose panel offers the order's type, then
    /// that type's button pressed.
    #[test]
    fn minted_roster_queue_ups_equal_the_recordings() {
        let files = recordings_on_disk();
        let (Ok(r), Some(roster)) = (lobby(), install_roster()) else {
            println!("skipping: no lobby or no install");
            return;
        };
        if files.is_empty() {
            println!("skipping: no .rcx on disk");
            return;
        }
        let template = r.scene(None).buildings[0];
        drop(r);
        let roster = std::sync::Arc::new(roster);
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        let mut parted: std::collections::BTreeMap<i32, usize> = Default::default();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                let heads: Vec<&Command> = kept
                    .iter()
                    .filter(|c| !matches!(c, Command::Group { .. }))
                    .collect();
                let [&Command::QueueUp { unit, num: 1 }] = heads[..] else {
                    continue;
                };
                all += 1;
                let at = roster.trained_at(unit).first().copied();
                let scene = Scene {
                    buildings: objects
                        .iter()
                        .map(|&o| {
                            let mut b = template;
                            (b.id, b.owner, b.ty, b.active) = (ObjId { who, o }, who, at, true);
                            b
                        })
                        .collect(),
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input {
                    roster: roster.clone(),
                    building: true,
                    selection: objects.iter().map(|&o| ObjId { who, o }).collect(),
                    ..Input::new(who)
                };
                input.sent = sent_for(&before, &scene);
                let got = crate::hud::roster_menu(&input, &scene, None, HUD_SIZE)
                    .into_iter()
                    .find(|b| b.ev == Event::Train(unit))
                    .and_then(|b| {
                        let (x, y) = b.rect.centre();
                        crate::hud::event(&mut input, HUD_SIZE, p.frame, Event::Press { x, y }, &v)
                    });
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                } else {
                    *parted.entry(unit).or_default() += 1;
                    println!("ROSTER QUEUE parted f{} {kept:?}: {got:?}", p.frame);
                }
            }
        }
        println!("ROSTER QUEUES {whole} of {all}; parted by type {parted:?}");
        assert_eq!((whole, all), INPUT_ROSTER_QUEUES);
    }

    /// **`INPUT_UNITMASKS`** (item 4288, `docs/CLIENT_INPUT.md` §31): of the
    /// unitmasks the recordings on disk carry, those a press on the
    /// auto-explore button mints field for field, the package's orders
    /// whole. Seen red pinned (0, 0).
    const INPUT_UNITMASKS: (usize, usize) = (1, 1);

    /// **Every recorded unitmask** (item 4288): each package carrying a
    /// `unitmask` is minted from a fresh layer whose selection is the
    /// package's group (or for an empty group the slot's last full one),
    /// by a press on the auto-explore button.
    #[test]
    fn minted_unitmasks_equal_the_recordings() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let (mut whole, mut all) = (0, 0);
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let mut last = LastSent::new();
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let (who, objects, before) = behind(&last, p.play, &kept);
                note_sent(&mut last, p.play, &kept);
                if !kept.iter().any(|c| matches!(c, Command::Unitmask { .. })) {
                    continue;
                }
                all += 1;
                let scene = Scene {
                    units: objects
                        .iter()
                        .map(|&o| unit(who, o, SCOUT_TYPE, 0, 0, 0))
                        .collect(),
                    ..Scene::default()
                };
                let v = view(&c, &scene, &terrain);
                let mut input = Input::new(who);
                input.selection = objects.iter().map(|&o| ObjId { who, o }).collect();
                input.sent = sent_for(&before, &scene);
                let got = crate::hud::auto_explore_button(&input, &scene, HUD_SIZE).and_then(|r| {
                    let (x, y) = r.centre();
                    crate::hud::event(&mut input, HUD_SIZE, p.frame, Event::Press { x, y }, &v)
                });
                println!("UNITMASK f{} {kept:?}: {got:?}", p.frame);
                if got.as_ref().map(|o| &o.2) == Some(&kept) {
                    whole += 1;
                }
            }
        }
        println!("UNITMASKS {whole} of {all}");
        assert_eq!((whole, all), INPUT_UNITMASKS);
    }

    /// **The auto-explore button's edges** (item 4288): it shows for a unit
    /// of the slot's own and a mixed pick holding one; not for another
    /// slot's unit, a building, no selection, or the entry line open; the
    /// order is the selection's `group` and `unitmask(0x100, −1)`, and the
    /// same selection again sends its `group` as no objects.
    #[test]
    fn minted_auto_explore_edges() {
        if lobby().is_err() {
            println!("skipping: no lobby");
            return;
        }
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene {
            buildings: vec![city_building(0, 2001)],
            units: vec![garrison_unit(0, 0, &[]), garrison_unit(1, 7, &[])],
            ..Scene::default()
        };
        let v = view(&c, &scene, &terrain);
        let sel = |ids: &[(u8, i16)], building: bool| {
            let mut input = Input::new(0);
            input.selection = ids.iter().map(|&(who, o)| ObjId { who, o }).collect();
            input.building = building;
            input
        };
        let button = |input: &Input| crate::hud::auto_explore_button(input, &scene, HUD_SIZE);
        assert!(
            button(&sel(&[(0, 0)], false)).is_some(),
            "a unit of its own"
        );
        assert!(
            button(&sel(&[(1, 7), (0, 0)], false)).is_some(),
            "a mixed pick"
        );
        assert!(
            button(&sel(&[(1, 7)], false)).is_none(),
            "another slot's unit"
        );
        assert!(button(&sel(&[(0, 2001)], true)).is_none(), "a building");
        assert!(button(&Input::new(0)).is_none(), "no selection");
        let mut typing = sel(&[(0, 0)], false);
        typing.line = Some(String::new());
        assert!(button(&typing).is_none(), "the entry line open");
        assert_eq!(typing.event(9, Event::AutoExplore, &v), None);
        assert_eq!(Input::new(0).event(9, Event::AutoExplore, &v), None);
        assert_eq!(
            sel(&[(0, 2001)], true).event(9, Event::AutoExplore, &v),
            None
        );
        let mask = Command::Unitmask {
            mask: AUTO_EXPLORE_MASK,
            set: AUTO_EXPLORE_SET,
        };
        let mut input = sel(&[(0, 0)], false);
        let got = input.event(9, Event::AutoExplore, &v).unwrap();
        assert_eq!(
            got.2,
            vec![
                Command::Group {
                    who: 0,
                    objects: vec![0]
                },
                mask.clone()
            ]
        );
        let again = input.event(10, Event::AutoExplore, &v).unwrap();
        assert_eq!(
            again.2,
            vec![
                Command::Group {
                    who: 0,
                    objects: vec![]
                },
                mask
            ]
        );
    }

    /// Where the Scout stands on [`script::AUTO_EXPLORE_FRAME`], and the
    /// auto-explore button with it selected, under the opening camera
    /// (`minted_auto_explored_at_the_opening_camera`).
    /// The Scout's `TypeIndex`, 69 (`sim::ids::ty::SCOUT`), the type of
    /// [`script::AUTO_EXPLORE_UNIT`] on stage 0.
    const SCOUT_TYPE: i32 = sim::ids::ty::SCOUT as i32;
    const AUTO_EXPLORE_SCOUT_AT: (i32, i32) = (1134, 699);
    const AUTO_EXPLORE_AT: (i32, i32) = (1070, 966);

    /// The auto-explored script's events: the disband's, then on
    /// [`script::AUTO_EXPLORE_FRAME`] a press on the Scout and one on the
    /// auto-explore button.
    fn auto_explore_events() -> Vec<Scripted> {
        let mut e = disband_events();
        let (ux, uy) = AUTO_EXPLORE_SCOUT_AT;
        let (bx, by) = AUTO_EXPLORE_AT;
        e.extend([
            (
                script::AUTO_EXPLORE_FRAME,
                None,
                Event::Press { x: ux, y: uy },
            ),
            (
                script::AUTO_EXPLORE_FRAME,
                None,
                Event::Press { x: bx, y: by },
            ),
        ]);
        e
    }

    /// **`INPUT_AUTO_EXPLORED`** (item 4288): the auto-explored script's
    /// events, through the HUD and the layer under the opening camera, mint
    /// [`script::auto_explored`] field for field, of 32.
    const INPUT_AUTO_EXPLORED: usize = 32;

    /// **The auto-explored count**: stage 0 on the order's frame — the
    /// Scout is slot 0's and alive, where the press lands, and the button
    /// stands where the second press lands — then the events mint the
    /// auto-explored script, and the file written from them is the
    /// auto-explored file.
    #[test]
    fn minted_auto_explored_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let disbanded = script::disbanded();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::AUTO_EXPLORE_FRAME) {
            let f = r.frame() as i32;
            while next < disbanded.len() && disbanded[next].0 == f {
                r.issue(&disbanded[next]);
                next += 1;
            }
            r.step();
        }
        {
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let uid = ObjId {
                who: 0,
                o: script::AUTO_EXPLORE_UNIT,
            };
            let u = scene.units.iter().find(|u| u.id == uid).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![uid];
            let at = crate::hud::auto_explore_button(&input, &scene, HUD_SIZE).map(|r| r.centre());
            println!(
                "AUTO_EXPLORE STAGE0 f{} scout type {} at {:?} pixel {:?} button {at:?}",
                r.frame(),
                u.type_index,
                u.pos,
                v.pixel(u.pos.x, u.pos.y, u.z),
            );
            assert_eq!(u.type_index, SCOUT_TYPE, "the Scout");
            assert_eq!(v.pixel(u.pos.x, u.pos.y, u.z), AUTO_EXPLORE_SCOUT_AT);
            assert_eq!(at, Some(AUTO_EXPLORE_AT));
        }
        drop(r);

        let Some((ours, r)) = mint_with(auto_explore_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let auto_explored = script::auto_explored();
        let whole = ours
            .iter()
            .zip(&auto_explored)
            .filter(|(a, b)| a == b)
            .count();
        assert_eq!(
            (ours.len(), whole),
            (auto_explored.len(), INPUT_AUTO_EXPLORED),
            "{ours:?}"
        );
        assert_eq!(ours, auto_explored);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(disbanded), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(DISBANDED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(AUTO_EXPLORED_RCX)),
        ) else {
            println!("skipping the bytes: no {DISBANDED_RCX} or {AUTO_EXPLORED_RCX}");
            return;
        };
        assert_eq!(file.len(), AUTO_EXPLORED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the auto-explored orders");
        assert!(written != disbanded, "not the disbanded file");
    }

    /// The auto-explored file (`docs/CLIENT_INPUT.md` §31), written by
    /// rondata's `the_auto_explored_minted_packages_round_trip` under
    /// `RON_RCX_OUT`.
    const AUTO_EXPLORED_RCX: &str =
        "ron-golden/recordings/item4288-auto-explored-greatlakes-24000.rcx";
    const AUTO_EXPLORED_RCX_BYTES: usize = 59_692;

    /// **The picked script's stage 0** (item 4352, `docs/CLIENT_INPUT.md`
    /// §32.11): on each pick's frame of the walk under the picked script,
    /// `(frame, the option, the selected citizen and its pixel, the pick
    /// button's centre with it selected, the object pressed and its
    /// pixel)`, every pixel through the opening camera.
    type PickStage = (i32, i32, i16, (i32, i32), (i32, i32), ObjId, (i32, i32));
    const PICK_STAGE: [PickStage; 3] = [
        (
            script::PICK_MOVE_FRAME,
            OPTION_MOVE_TO,
            script::PICK_MOVE_UNIT,
            (886, 554),
            (391, 984),
            ObjId {
                who: 0,
                o: script::PICK_FOLLOWED,
            },
            (1082, 631),
        ),
        (
            script::PICK_REPAIR_FRAME,
            OPTION_REPAIR,
            script::PICK_REPAIR_UNIT,
            (795, 474),
            (545, 1012),
            ObjId {
                who: 0,
                o: script::PICK_FARM,
            },
            (1338, 463),
        ),
        (
            script::PICK_ATTACK_FRAME,
            OPTION_ATTACK_TO,
            script::PICK_ATTACK_UNIT,
            (680, 530),
            (545, 984),
            ObjId {
                who: script::PICK_ENEMY.0 as sim::Player,
                o: script::PICK_ENEMY.1,
            },
            (873, 692),
        ),
    ];

    /// The picked script's events: the auto-explore's, then on each pick's
    /// frame a press on the citizen, one on the pick button and one on the
    /// object ([`PICK_STAGE`]).
    fn pick_events() -> Vec<Scripted> {
        let mut e = auto_explore_events();
        for (f, _, _, unit, button, _, target) in PICK_STAGE {
            for (x, y) in [unit, button, target] {
                e.push((f, None, Event::Press { x, y }));
            }
        }
        e
    }

    /// **`INPUT_TRANSPORT`** (item 4357, `docs/CLIENT_INPUT.md` §32.12):
    /// the transport press's order, `group` and `set_transport`, byte for
    /// byte the original's (`panels.py --transport` on run1236's packet at
    /// 4179), of its four selections. Minted at 0 before the press was
    /// built (`Event::Unbuilt` wrote nothing).
    const INPUT_TRANSPORT: (usize, usize) = (4, 4);

    /// **The transport press against the original's.** Each row of
    /// `panels.py --transport` (`RON_TRANSPORT_PRESS`, default
    /// `~/ron-data/transport-press/run1236.tsv`) is a selection of slot 0's
    /// citizens with each member's `0x800000` poked, and the bytes
    /// `Options::exec(OPTION_TRANSPORT)` wrote. Ours: the same ids on our
    /// walk's frame 1, each member's `auto_transport` set as the row pokes
    /// it, through [`Event::Transport`]. The button is greyed on both sides
    /// (slot 0's level is 0 on run1236's 4179 and on our frame 1); each side
    /// is run past the HUD's greying, theirs at `exec`, ours at the layer.
    #[test]
    fn the_transport_press_as_the_original() {
        let home = std::env::var("HOME").unwrap_or_default();
        let path = std::env::var("RON_TRANSPORT_PRESS")
            .unwrap_or_else(|_| format!("{home}/ron-data/transport-press/run1236.tsv"));
        let Ok(text) = std::fs::read_to_string(&path) else {
            println!("skipping: no {path}");
            return;
        };
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        r.step();
        let (scene, terrain) = (r.scene(Some(0)), r.terrain());
        let c = camera(None);
        let (mut rows, mut equal) = (0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f[1], "0", "the press is issued from slot 0's seat: {line}");
            let ids: Vec<i16> = f[2].split(',').map(|x| x.parse().unwrap()).collect();
            let bits: Vec<bool> = f[3].split(',').map(|x| x == "1").collect();
            let theirs = f[5];
            let mut sim = r.sim().clone();
            for (&o, &bit) in ids.iter().zip(&bits) {
                let u = sim
                    .units
                    .iter()
                    .position(|u| u.alive() && u.owner == 0 && u.index == o)
                    .unwrap_or_else(|| panic!("no unit 0/{o} on our frame 1"));
                assert!(
                    sim.transport_level(0) < sim.unit_transport_type(u),
                    "greyed on ours"
                );
                sim.units[u].auto_transport = bit;
            }
            let v = View {
                sim: Some(&sim),
                cells: &[],
                ..view(&c, &scene, &terrain)
            };
            let mut input = Input::new(0);
            input.selection = ids.iter().map(|&o| ObjId { who: 0, o }).collect();
            let ours = input
                .event(1, Event::Transport, &v)
                .map(|o| {
                    rondata::commands::encode(&o.2)
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                })
                .unwrap_or_default();
            println!("TRANSPORT ids {ids:?} bits {bits:?}: ours {ours} theirs {theirs}");
            rows += 1;
            if ours == theirs {
                equal += 1;
            }
        }
        assert_eq!((equal, rows), INPUT_TRANSPORT);
    }

    /// **`INPUT_PICKED_FILE`** (item 4352): the picked script's events,
    /// through the HUD (its views carrying the walk, as the window's do)
    /// and the layer under the opening camera, mint [`script::picked`]
    /// field for field, of 35.
    const INPUT_PICKED_FILE: usize = 35;

    /// **The picked count**: stage 0 on each pick's frame — the citizen is
    /// slot 0's, alive and where its press lands, the pick button stands
    /// where the second press lands in the standard panel the HUD draws for
    /// it, and the object is where the third lands — then the events mint
    /// the picked script, and the file written from them is the picked
    /// file.
    #[test]
    fn minted_picked_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let picked = script::picked();
        let c = camera(None);
        let mut next = 0;
        for (f, option, o, unit_at, button_at, target, target_at) in PICK_STAGE {
            while r.frame() < i64::from(f) {
                let g = r.frame() as i32;
                while next < picked.len() && picked[next].0 == g {
                    r.issue(&picked[next]);
                    next += 1;
                }
                r.step();
            }
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let uid = ObjId { who: 0, o };
            let u = scene.units.iter().find(|u| u.id == uid).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![uid];
            let row = crate::hud::roster_menu(&input, &scene, Some(r.sim()), HUD_SIZE);
            let at = row
                .iter()
                .find(|b| b.button.option == option && b.ev == Event::Pick(option))
                .map(|b| b.rect.centre());
            let t = scene
                .units
                .iter()
                .find(|x| x.id == target)
                .map(|x| v.pixel(x.pos.x, x.pos.y, x.z))
                .or_else(|| {
                    scene
                        .buildings
                        .iter()
                        .find(|x| x.id == target)
                        .map(|x| v.pixel(x.pos.x, x.pos.y, x.z))
                });
            println!(
                "PICK STAGE0 f{} option {option} unit {o} type {} peasant {} at {:?} button {at:?} target {target:?} at {t:?}",
                r.frame(),
                u.type_index,
                u.spy.peasant,
                v.pixel(u.pos.x, u.pos.y, u.z),
            );
            assert!(u.spy.peasant, "a citizen");
            assert_eq!(v.pixel(u.pos.x, u.pos.y, u.z), unit_at);
            assert_eq!(at, Some(button_at));
            assert_eq!(t, Some(target_at));
        }
        drop(r);

        let Some((ours, r)) = mint_with_sim(pick_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let whole = ours.iter().zip(&picked).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (picked.len(), INPUT_PICKED_FILE),
            "{ours:?}"
        );
        assert_eq!(ours, picked);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(auto_explored), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(AUTO_EXPLORED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(PICKED_RCX)),
        ) else {
            println!("skipping the bytes: no {AUTO_EXPLORED_RCX} or {PICKED_RCX}");
            return;
        };
        assert_eq!(file.len(), PICKED_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the picked orders");
        assert!(written != auto_explored, "not the auto-explored file");
    }

    /// The picked file (`docs/CLIENT_INPUT.md` §32.11), written by rondata's
    /// `the_picked_minted_packages_round_trip` under `RON_RCX_OUT`.
    const PICKED_RCX: &str = "ron-golden/recordings/item4352-picked-greatlakes-24000.rcx";
    const PICKED_RCX_BYTES: usize = 59_729;

    /// **The arms' stage 0** (item 4361, `docs/CLIENT_INPUT.md` §32.13): on
    /// each arm's frame of the walk under the arms' script, `(frame, the
    /// option or 0 for the Farm's key, the selected citizen and its pixel,
    /// the pick button's centre with it selected, the object pressed if
    /// any, the second press's pixel)`, every pixel through the opening
    /// camera.
    type ArmStage = (
        i32,
        i32,
        i16,
        (i32, i32),
        Option<(i32, i32)>,
        Option<ObjId>,
        (i32, i32),
    );
    const ARM_STAGE: [ArmStage; 5] = [
        (
            script::ARM_MOVE_FRAME,
            OPTION_MOVE_TO,
            script::ARM_MOVE_UNIT,
            (1685, 521),
            Some((391, 984)),
            None,
            (1500, 640),
        ),
        (
            script::ARM_GUARD_FRAME,
            OPTION_ATTACK_TO,
            script::ARM_GUARD_UNIT,
            (1655, 513),
            Some((545, 984)),
            Some(ObjId {
                who: 0,
                o: script::ARM_GUARDED,
            }),
            (961, 638),
        ),
        (
            script::ARM_ATTACK_FRAME,
            OPTION_ATTACK_TO,
            script::ARM_ATTACK_UNIT,
            (881, 559),
            Some((545, 984)),
            None,
            (800, 700),
        ),
        (
            script::ARM_BUILD_FRAME,
            0,
            script::ARM_BUILD_UNIT,
            (999, 598),
            None,
            None,
            (1010, 700),
        ),
        (
            script::ARM_SITE_FRAME,
            OPTION_REPAIR,
            script::ARM_SITE_UNIT,
            (938, 623),
            Some((545, 1012)),
            Some(ObjId {
                who: 0,
                o: script::ARM_SITE,
            }),
            (1006, 678),
        ),
    ];

    /// The arms' events: the picked script's, then on each arm's frame a
    /// press on the citizen, one on the pick button (the Farm's button,
    /// [`Event::Place`], for the placement) and one on the object or the ground ([`ARM_STAGE`]).
    fn arm_events() -> Vec<Scripted> {
        let mut e = pick_events();
        for (f, option, _, (ux, uy), button, _, (x, y)) in ARM_STAGE {
            e.push((f, None, Event::Press { x: ux, y: uy }));
            match button {
                Some((bx, by)) => e.push((f, None, Event::Press { x: bx, y: by })),
                None => {
                    assert_eq!(option, 0, "only the placement has no button");
                    e.push((f, None, Event::Place(417)));
                }
            }
            e.push((f, None, Event::Press { x, y }));
        }
        e
    }

    /// **`INPUT_ARMS_FILE`** (item 4361): the arms' events, through the HUD
    /// (its views carrying the walk) and the layer under the opening
    /// camera, mint [`script::picked_arms`] field for field, of 40.
    const INPUT_ARMS_FILE: usize = 40;

    /// **The arms' count**: stage 0 on each arm's frame — the citizen is
    /// slot 0's and where its press lands, the pick button stands where the
    /// second press lands in the standard panel the HUD draws for it, the
    /// object pressed is where the third lands, and the ground press names
    /// the script's point — then the events mint the arms' script, and the
    /// file written from them is the arms' file.
    #[test]
    fn minted_arms_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let arms = script::picked_arms();
        let c = camera(None);
        let mut next = 0;
        for (f, option, o, unit_at, button_at, target, press_at) in ARM_STAGE {
            while r.frame() < i64::from(f) {
                let g = r.frame() as i32;
                while next < arms.len() && arms[next].0 == g {
                    r.issue(&arms[next]);
                    next += 1;
                }
                r.step();
            }
            let (scene, terrain) = (r.scene(Some(0)), r.terrain());
            let v = view(&c, &scene, &terrain);
            let uid = ObjId { who: 0, o };
            let u = scene.units.iter().find(|u| u.id == uid).unwrap();
            let mut input = Input::new(0);
            input.selection = vec![uid];
            let row = crate::hud::roster_menu(&input, &scene, Some(r.sim()), HUD_SIZE);
            let at = row
                .iter()
                .find(|b| option != 0 && b.button.option == option && b.ev == Event::Pick(option))
                .map(|b| b.rect.centre());
            let t = target.map(|target| {
                scene
                    .units
                    .iter()
                    .find(|x| x.id == target)
                    .map(|x| v.pixel(x.pos.x, x.pos.y, x.z))
                    .or_else(|| {
                        scene
                            .buildings
                            .iter()
                            .find(|x| x.id == target && x.owner == 0 && !x.active)
                            .map(|x| v.pixel(x.pos.x, x.pos.y, x.z))
                    })
            });
            let ground = ground_at(&v, press_at.0, press_at.1);
            println!(
                "ARM STAGE0 f{} option {option} unit {o} peasant {} at {:?} button {at:?} target {target:?} at {t:?} ground {ground:?}",
                r.frame(),
                u.spy.peasant,
                v.pixel(u.pos.x, u.pos.y, u.z),
            );
            assert!(u.spy.peasant, "a citizen");
            assert_eq!(v.pixel(u.pos.x, u.pos.y, u.z), unit_at);
            assert_eq!(at, button_at);
            match t {
                Some(t) => assert_eq!(t, Some(press_at), "the object pressed"),
                None => {
                    assert_eq!(view_any_target(&v, press_at), None, "bare ground");
                    let want = match f {
                        script::ARM_MOVE_FRAME => script::ARM_MOVE_TO,
                        script::ARM_ATTACK_FRAME => script::ARM_ATTACK_TO,
                        _ => script::ARM_FARM_AT,
                    };
                    assert_eq!(ground, Some(want));
                }
            }
        }
        drop(r);

        let Some((ours, r)) = mint_with_sim(arm_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let whole = ours.iter().zip(&arms).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (arms.len(), INPUT_ARMS_FILE),
            "{:?}",
            &ours[ours.len().saturating_sub(5)..]
        );
        assert_eq!(ours, arms);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(picked), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(PICKED_RCX)),
            std::fs::read(std::path::Path::new(&home).join(ARMS_RCX)),
        ) else {
            println!("skipping the bytes: no {PICKED_RCX} or {ARMS_RCX}");
            return;
        };
        assert_eq!(file.len(), ARMS_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the arms' orders");
        assert!(written != picked, "not the picked file");
    }

    /// No unit and none of one's own buildings under a pixel: what the
    /// ground arms ask before they take the ground.
    fn view_any_target(v: &View, (x, y): (i32, i32)) -> Option<ObjId> {
        v.any_unit(0, x, y)
            .or_else(|| v.own_building(0, x, y).map(|b| b.id))
    }

    /// The arms' file (`docs/CLIENT_INPUT.md` §32.13), written by rondata's
    /// `the_arms_minted_packages_round_trip` under `RON_RCX_OUT`.
    const ARMS_RCX: &str = "ron-golden/recordings/item4361-arms-greatlakes-24000.rcx";
    const ARMS_RCX_BYTES: usize = 59_813;

    /// **The transport press's stage 0** (item 4375, `docs/CLIENT_INPUT.md`
    /// §32.14): on [`script::TRANSPORT_FRAME`] of the walk under the arms'
    /// script, the Citizen [`script::TRANSPORT_UNIT`]'s pixel at the opening
    /// camera, where the press selects it.
    const TRANSPORT_AT: (i32, i32) = (833, 638);

    /// The transport file's events: the arms', then a press on the citizen
    /// and `OPTION_TRANSPORT`'s press at the layer past the HUD's greying.
    fn transport_events() -> Vec<Scripted> {
        let mut e = arm_events();
        let (x, y) = TRANSPORT_AT;
        e.push((script::TRANSPORT_FRAME, None, Event::Press { x, y }));
        e.push((script::TRANSPORT_FRAME, None, Event::Transport));
        e
    }

    /// **`INPUT_TRANSPORT_FILE`** (item 4375): the transport file's events,
    /// through the HUD and the layer (`mint_with_sim`), mint
    /// [`script::picked_transport`] field for field, of 41.
    const INPUT_TRANSPORT_FILE: usize = 41;

    /// **The transport file's count**: stage 0 on [`script::TRANSPORT_FRAME`]
    /// — the citizen is slot 0's and where the press lands, the standard
    /// panel the HUD draws for it holds `OPTION_TRANSPORT` greyed (slot 0's
    /// level 0 under the citizen's `transport_type`), and a press on that
    /// button mints nothing — then the events mint the transport script, and
    /// the file written from them is the transport file.
    #[test]
    fn minted_transport_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let orders = script::picked_transport();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::TRANSPORT_FRAME) {
            let g = r.frame() as i32;
            while next < orders.len() && orders[next].0 == g {
                r.issue(&orders[next]);
                next += 1;
            }
            r.step();
        }
        let (scene, terrain) = (r.scene(Some(0)), r.terrain());
        let v = View {
            sim: Some(r.sim()),
            cells: &[],
            ..view(&c, &scene, &terrain)
        };
        let uid = ObjId {
            who: 0,
            o: script::TRANSPORT_UNIT,
        };
        let u = scene.units.iter().find(|u| u.id == uid).unwrap();
        let mut input = Input::new(0);
        input.selection = vec![uid];
        let row = crate::hud::roster_menu(&input, &scene, Some(r.sim()), HUD_SIZE);
        let button = row
            .iter()
            .find(|b| b.button.option == OPTION_TRANSPORT && b.ev == Event::Transport)
            .expect("the standard panel's transport button");
        let at = v.pixel(u.pos.x, u.pos.y, u.z);
        let (bx, by) = button.rect.centre();
        let greyed = crate::hud::event(&mut input, HUD_SIZE, 1, Event::Press { x: bx, y: by }, &v);
        println!(
            "TRANSPORT STAGE0 f{} unit 0/{} peasant {} at {at:?} button ({bx}, {by}) disable {} press {greyed:?} level {:?} type {:?}",
            r.frame(),
            uid.o,
            u.spy.peasant,
            button.button.disable,
            r.sim().transport_level(0),
            r.sim()
                .unit_transport_type(r.sim().unit_by_o(0, uid.o).unwrap()),
        );
        assert!(u.spy.peasant, "a citizen");
        assert_eq!(at, TRANSPORT_AT);
        assert_eq!(button.button.disable, 1, "greyed on a person's seat");
        assert_eq!(greyed, None, "the greyed button mints nothing");
        drop(r);

        let Some((ours, r)) = mint_with_sim(transport_events(), |input, frame, ev, view| {
            crate::hud::event(input, HUD_SIZE, frame, ev, view)
        }) else {
            return;
        };
        let whole = ours.iter().zip(&orders).filter(|(a, b)| a == b).count();
        assert_eq!(
            (ours.len(), whole),
            (orders.len(), INPUT_TRANSPORT_FILE),
            "{:?}",
            &ours[ours.len().saturating_sub(3)..]
        );
        assert_eq!(ours, orders);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(arms), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(ARMS_RCX)),
            std::fs::read(std::path::Path::new(&home).join(TRANSPORT_RCX)),
        ) else {
            println!("skipping the bytes: no {ARMS_RCX} or {TRANSPORT_RCX}");
            return;
        };
        assert_eq!(file.len(), TRANSPORT_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the transport orders");
        assert!(written != arms, "not the arms' file");
    }

    /// The transport file (`docs/CLIENT_INPUT.md` §32.14), written by
    /// rondata's `the_transport_minted_packages_round_trip` under
    /// `RON_RCX_OUT`.
    const TRANSPORT_RCX: &str = "ron-golden/recordings/item4363-transport-greatlakes-24000.rcx";
    const TRANSPORT_RCX_BYTES: usize = 59_825;

    /// **The Repair pick's `REPAIR` stage 0** (item 4383,
    /// `docs/CLIENT_INPUT.md` §32.15): on [`script::REPAIR_FRAME`] of the
    /// walk under the repair script, the Citizen [`script::REPAIR_UNIT`]'s
    /// pixel at the opening camera, the REPAIR button's centre in the
    /// standard panel the HUD draws for it, and the wounded Capital's pixel.
    /// Item 4391 moved the Citizen: `REPAIR_AT` (916, 476) -> (795, 474), its
    /// position on 8200 (2232, 31224) -> (1848, 31608), where theirs (run1679's
    /// record) stands at (2040, 31032), neither before nor after. It is our
    /// walk's, downstream of the first parting on 7419. Item 4395 moved it
    /// (795, 474) -> (916, 445): the walk is whole to 8500, and the Citizen
    /// stands on theirs' (2040, 31032) on 8200.
    const REPAIR_AT: (i32, i32) = (916, 445);
    const REPAIR_BUTTON: (i32, i32) = (545, 1012);
    const REPAIR_PRESS: (i32, i32) = (1127, 521);

    /// The repair file's events: the transport file's, then a press on the
    /// citizen, one on REPAIR and one on the Capital.
    fn repair_events() -> Vec<Scripted> {
        let mut e = transport_events();
        for (x, y) in [REPAIR_AT, REPAIR_BUTTON, REPAIR_PRESS] {
            e.push((script::REPAIR_FRAME, None, Event::Press { x, y }));
        }
        e
    }

    /// **`INPUT_REPAIR_FILE`** (item 4383): the repair file's events,
    /// through the HUD and the layer (`mint_with_sim_beside`), mint
    /// [`script::picked_repair`]'s slot-0 orders field for field, of 42;
    /// the computer's attack is the script's, injected on its frame.
    const INPUT_REPAIR_FILE: usize = 42;

    /// **The repair file's count**: stage 0 on [`script::REPAIR_FRAME`] —
    /// the citizen is slot 0's and where the press lands, REPAIR stands
    /// where the second lands, the Capital is damaged and where the third
    /// lands — then the events, with the computer's attack beside them,
    /// mint the repair script, and the file written from them is the
    /// repair file.
    #[test]
    fn minted_repair_at_the_opening_camera() {
        let Ok(mut r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let orders = script::picked_repair();
        let c = camera(None);
        let mut next = 0;
        while r.frame() < i64::from(script::REPAIR_FRAME) {
            let g = r.frame() as i32;
            while next < orders.len() && orders[next].0 == g {
                r.issue(&orders[next]);
                next += 1;
            }
            r.step();
        }
        let (scene, terrain) = (r.scene(Some(0)), r.terrain());
        let v = view(&c, &scene, &terrain);
        let uid = ObjId {
            who: 0,
            o: script::REPAIR_UNIT,
        };
        let u = scene.units.iter().find(|u| u.id == uid).unwrap();
        let mut input = Input::new(0);
        input.selection = vec![uid];
        let row = crate::hud::roster_menu(&input, &scene, Some(r.sim()), HUD_SIZE);
        let button = row
            .iter()
            .find(|b| b.button.option == OPTION_REPAIR && b.ev == Event::Pick(OPTION_REPAIR))
            .map(|b| b.rect.centre());
        let capital = ObjId {
            who: 0,
            o: script::WOUNDED,
        };
        let b = r.sim().building_by_o(0, script::WOUNDED).unwrap();
        let (hits, health) = (r.sim().buildings[b].hits, r.sim().buildings[b].health);
        let t = scene
            .buildings
            .iter()
            .find(|x| x.id == capital)
            .map(|x| v.pixel(x.pos.x, x.pos.y, x.z));
        println!(
            "REPAIR STAGE0 f{} unit 0/{} peasant {} at {:?} button {button:?} capital {t:?} hits {hits} health {health}",
            r.frame(),
            uid.o,
            u.spy.peasant,
            v.pixel(u.pos.x, u.pos.y, u.z),
        );
        assert!(u.spy.peasant, "a citizen");
        assert_eq!(v.pixel(u.pos.x, u.pos.y, u.z), REPAIR_AT);
        assert_eq!(button, Some(REPAIR_BUTTON));
        assert!(health < hits, "the Capital is damaged");
        assert_eq!(t, Some(REPAIR_PRESS));
        drop(r);

        let foreign: Vec<Order> = orders.iter().filter(|o| o.1 != 0).cloned().collect();
        assert_eq!(foreign.len(), 1, "the computer's attack");
        let Some((ours, r)) =
            mint_with_sim_beside(repair_events(), &foreign, |input, frame, ev, view| {
                crate::hud::event(input, HUD_SIZE, frame, ev, view)
            })
        else {
            return;
        };
        let minted = ours
            .iter()
            .zip(&orders)
            .filter(|(a, b)| a.1 == 0 && a == b)
            .count();
        assert_eq!(
            (ours.len(), minted),
            (orders.len(), INPUT_REPAIR_FILE),
            "{:?}",
            &ours[ours.len().saturating_sub(3)..]
        );
        assert_eq!(ours, orders);
        drop(r);
        let home = std::env::var_os("HOME").unwrap_or_default();
        let (Ok(transport), Ok(file)) = (
            std::fs::read(std::path::Path::new(&home).join(TRANSPORT_RCX)),
            std::fs::read(std::path::Path::new(&home).join(REPAIR_RCX)),
        ) else {
            println!("skipping the bytes: no {TRANSPORT_RCX} or {REPAIR_RCX}");
            return;
        };
        assert_eq!(file.len(), REPAIR_RCX_BYTES);
        let written = written(&ours).unwrap();
        assert!(written == file, "the file from the repair orders");
        assert!(written != transport, "not the transport file");
    }

    /// The repair file (`docs/CLIENT_INPUT.md` §32.15), written by
    /// rondata's `the_repair_minted_packages_round_trip` under `RON_RCX_OUT`.
    const REPAIR_RCX: &str = "ron-golden/recordings/item4383-repair-greatlakes-24000.rcx";
    const REPAIR_RCX_BYTES: usize = 59_862;

    /// **`INPUT_KINDS`** (item 4249, `docs/CLIENT_INPUT.md` §11): of the
    /// order kinds the recordings on disk carry
    /// (`rondata::input::KINDS_ON_DISK`), those the layer mints, and the
    /// share of the recordings' orders they make.
    const INPUT_KINDS: (usize, usize) = (26, 26);
    /// The orders those kinds make, of every order the recordings carry.
    const INPUT_KINDS_ORDERS: (usize, usize) = (2429, 2429);
    /// The kinds on disk the layer does not mint, most first: the next
    /// kind by share is the first.
    const NOT_MINTED: &[&str] = &[];

    /// The census, counted against the disk's pinned kinds.
    #[test]
    fn input_kinds_of_the_recordings_on_disk() {
        let disk = rondata::input::KINDS_ON_DISK;
        let minted: Vec<&(&str, usize)> = disk.iter().filter(|k| MINTS.contains(&k.0)).collect();
        let orders: usize = disk.iter().map(|k| k.1).sum();
        let ours: usize = minted.iter().map(|k| k.1).sum();
        for (k, n) in disk {
            let mark = if MINTS.contains(k) { "minted" } else { "" };
            eprintln!(
                "KIND {k:>16} {n:>5} {:>3}.{} % {mark}",
                n * 100 / orders,
                n * 1000 / orders % 10
            );
        }
        assert_eq!((minted.len(), disk.len()), INPUT_KINDS);
        assert_eq!((ours, orders), INPUT_KINDS_ORDERS);
        let not: Vec<&str> = disk
            .iter()
            .map(|k| k.0)
            .filter(|k| !MINTS.contains(k))
            .collect();
        assert_eq!(not, NOT_MINTED);
    }

    /// **The layer mints what [`MINTS`] says** (item 4249): every
    /// `Command::` value built in this file's non-test source, by its
    /// variant's name in `Command::name`'s spelling, is [`MINTS`], no more
    /// and no fewer.
    #[test]
    fn the_layer_mints_what_it_says() {
        let src = include_str!("input.rs");
        let body: String = src[..src.find("#[cfg(test)]\npub(crate) mod tests").unwrap()]
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut built: Vec<String> = Vec::new();
        for (i, _) in body.match_indices("Command::") {
            let rest = &body[i + "Command::".len()..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            let after = rest[name.len()..].trim_start();
            // A value is built with its fields (`{`) or bare; a pattern
            // (`{ .. }`) and the `use` line are not.
            if after.starts_with("{ ..") || after.starts_with(';') || name.is_empty() {
                continue;
            }
            let mut snake = String::new();
            for (j, c) in name.chars().enumerate() {
                if c.is_ascii_uppercase() && j > 0 {
                    snake.push('_');
                }
                snake.push(c.to_ascii_lowercase());
            }
            if !built.contains(&snake) {
                built.push(snake);
            }
        }
        // A kind the layer builds through rondata's issuer, named by the
        // call (item 4289: the order is the profile's, and one builder
        // serves the layer and rondata's own minted files).
        let (name, call) = ("leader_options", ".issue_leader_option(");
        if body.contains(call) && !built.iter().any(|b| b == name) {
            built.push(name.to_string());
        }
        let mut want: Vec<String> = MINTS.iter().map(|s| s.to_string()).collect();
        built.sort();
        want.sort();
        assert_eq!(built, want);
    }

    /// **`DRAGGED_PLACEMENTS`** (item 4304, `docs/CLIENT_INPUT.md` §38):
    /// every recorded package whose `build` carries a press's point apart
    /// from its release's, `(frame, type, queue, the census's verdict)`.
    /// All five are the 2017 sample's slot 3, ten orders with their
    /// groups, the census's last misses before the item. Seen red with
    /// 6300's row pinned at the old miss: it parted at "form".
    const DRAGGED_PLACEMENTS: &[(i32, i32, i32, &str)] = &[
        (6300, 428, 1, "INPUT_HAND_PLACEMENTS"),
        (7259, 419, 2, "INPUT_HAND_PLACEMENTS"),
        (7950, 437, 2, "INPUT_HAND_PLACEMENTS"),
        (10057, 419, 2, "INPUT_HAND_PLACEMENTS"),
        (12022, 424, 1, "INPUT_HAND_PLACEMENTS"),
    ];

    /// The census of the dragged placements (item 4304's first act).
    #[test]
    fn the_dragged_placements_of_the_recordings_on_disk() {
        let files = recordings_on_disk();
        if files.is_empty() || lobby().is_err() {
            println!("skipping: no .rcx on disk or no lobby");
            return;
        }
        let roster = install_roster().unwrap_or_default();
        let terrain = TerrainScene::default();
        let c = crate::pinned_camera();
        let scene = Scene::default();
        let v = view(&c, &scene, &terrain);
        let mut got = Vec::new();
        for f in &files {
            let rec = rondata::recgame::read(&f.display().to_string()).unwrap();
            let who = console_who(&rec);
            let mut pauser = Input::new(0);
            for p in &rec.packages {
                let Ok(cmds) = rondata::commands::decode(&p.data) else {
                    continue;
                };
                let kept: Vec<Command> =
                    cmds.into_iter().filter(rondata::input::is_input).collect();
                let Some(&Command::Build {
                    x,
                    y,
                    x2,
                    y2,
                    build,
                    queued,
                }) = kept.iter().find(|c| matches!(c, Command::Build { .. }))
                else {
                    continue;
                };
                if (x, y) == (x2, y2) {
                    continue;
                }
                let verdict = match census_verdict(
                    &kept,
                    p.frame,
                    p.play as u8,
                    who,
                    &mut pauser,
                    &v,
                    &roster,
                ) {
                    Verdict::Shown(pin) => pin,
                    Verdict::Form => "form",
                    Verdict::Miss(arm, _) => arm,
                };
                println!(
                    "DRAGGED {} f{} {kept:?} {verdict}",
                    f.file_name().unwrap().to_string_lossy(),
                    p.frame
                );
                got.push((p.frame, build, queued, verdict));
            }
        }
        assert_eq!(got, DRAGGED_PLACEMENTS);
    }

    /// **The placement on a drag, as the original's** (item 4304, §38):
    /// with a type armed, a left drag is `picked_spot` at the release with
    /// the press beside it, `build(x, y, x2, y2)` the release's ground
    /// point and the press's. It does not box: the selection stands. The
    /// queue and the armed state are the press's (§33). With no pick armed
    /// the drag boxes; a garrison pick with no building under the release
    /// stands. Seen red with the two points swapped.
    #[test]
    fn minted_dragged_placements_as_the_original() {
        let Ok(r) = lobby() else {
            println!("skipping: no lobby");
            return;
        };
        let scene = Scene::default();
        let terrain = r.terrain();
        let c = crate::pinned_camera();
        let v = view(&c, &scene, &terrain);
        let unit = |mods: Mods| Input {
            selection: vec![ObjId { who: 0, o: 5 }],
            mods,
            ..Input::new(0)
        };
        let shift = Mods {
            shift: true,
            ..Mods::default()
        };
        let farm = BUILD_KEYS[0].1;
        let (press, release) = ((900, 500), (960, 530));
        let drag = Event::Drag {
            x0: press.0,
            y0: press.1,
            x1: release.0,
            y1: release.1,
        };
        let from = ground_at(&v, press.0, press.1).unwrap();
        let at = ground_at(&v, release.0, release.1).unwrap();
        assert_ne!(from, at);
        for (mods, queued, armed) in [
            (Mods::default(), QUEUE_NEW, false),
            (shift, QUEUE_LAST, true),
        ] {
            let mut input = unit(mods);
            input.event(1, Event::Place(farm), &v);
            let got = input.event(1, drag, &v).unwrap();
            assert_eq!((got.0, got.1, got.2.len()), (1, 0, 2), "{mods:?}");
            assert_eq!(
                got.2[0],
                Command::Group {
                    who: 0,
                    objects: vec![5]
                },
                "{mods:?}"
            );
            assert_eq!(
                got.2[1],
                Command::Build {
                    x: at.x,
                    y: at.y,
                    x2: from.x,
                    y2: from.y,
                    build: farm,
                    queued,
                },
                "{mods:?}"
            );
            assert_eq!(input.selection, vec![ObjId { who: 0, o: 5 }]);
            assert_eq!(input.placing.is_some(), armed, "{mods:?}");
        }
        // A click places at its one point, both pairs equal.
        let mut input = unit(Mods::default());
        input.event(1, Event::Place(farm), &v);
        let got = input
            .event(
                1,
                Event::Press {
                    x: press.0,
                    y: press.1,
                },
                &v,
            )
            .unwrap();
        assert!(matches!(
            got.2[1],
            Command::Build { x, y, x2, y2, .. } if (x, y) == (from.x, from.y) && (x2, y2) == (x, y)
        ));
        // No pick: the drag boxes, and the empty scene's box takes nothing.
        let mut input = unit(Mods::default());
        assert_eq!(input.event(1, drag, &v), None);
        assert!(input.selection.is_empty());
        // A garrison pick with no building under the release stands.
        let mut input = unit(Mods::default());
        input.event(1, Event::Garrison, &v);
        assert_eq!(input.event(1, drag, &v), None);
        assert!(input.garrisoning);
        assert_eq!(input.selection, vec![ObjId { who: 0, o: 5 }]);
    }

    /// **`INPUT_HELP`** (`docs/PLAY.md` P23, item 5305): `(K, M, none)`
    /// over the `Hud:` line's buttons, the building panels' (the
    /// `RON_PANELS_DIR` files but [`PANEL_UNHELD`], [`PANEL_LEADER`]'s
    /// 1,238) and the citizens'
    /// pages' (`RON_PAGES_DIR`, [`HUD_PAGES_PRESSED`]'s 1,473). `M` counts
    /// the buttons whose key names an entry of the install's `help.xml`,
    /// `K` those whose hover carries that text word for word, and `none`
    /// the buttons whose key names none (each a technology but an age,
    /// `rondata::help`), whose hover must carry no help.
    const INPUT_HELP: (usize, usize, usize) = (1813, 1813, 898);

    /// `internal_strings.xml` by slot, by a scan of its text and not the
    /// reader's parse: an empty `<STRING/>` takes a slot
    /// (`tools/gamelog/console.py`'s rule).
    fn slots_by_scan(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = text;
        while let Some(at) = rest.find("<STRING") {
            rest = &rest[at + 7..];
            let close = rest.find('>').expect("a closed tag");
            if rest[..close].ends_with('/') {
                out.push(String::new());
                rest = &rest[close + 1..];
            } else {
                let end = rest.find("</STRING>").expect("a closed string");
                out.push(rest[close + 1..end].to_string());
                rest = &rest[end + 9..];
            }
        }
        out
    }

    /// The words of `help.xml`'s entry at `key`, by a scan of the text:
    /// each section by its open and close tags, the entry by its `name`,
    /// its first `STRING` with every tag dropped.
    fn help_words_by_scan(xml: &str, key: &str) -> Option<Vec<String>> {
        let parts: Vec<&str> = key.split('/').collect();
        let (name, sections) = parts.split_last()?;
        let mut body = xml;
        for sec in sections {
            let open = format!("<{sec}>");
            let close = format!("</{sec}>");
            let a = body.find(&open)? + open.len();
            let b = a + body[a..].find(&close)?;
            body = &body[a..b];
        }
        let a = body.find(&format!("<ENTRY name=\"{name}\""))?;
        let entry = &body[a..a + body[a..].find("</ENTRY>")?];
        let s = entry.find("<STRING")?;
        let tail = &entry[s..];
        let close = tail.find('>')?;
        if tail[..close].ends_with('/') {
            return Some(Vec::new());
        }
        let text = &tail[close + 1..tail.find("</STRING>")?];
        let mut words = String::new();
        let mut in_tag = false;
        for c in text.chars() {
            match c {
                '<' => {
                    in_tag = true;
                    words.push(' ');
                }
                '>' => in_tag = false,
                c if !in_tag => words.push(c),
                _ => {}
            }
        }
        Some(words.split_whitespace().map(str::to_string).collect())
    }

    /// **A button's help is the original's text, K of M** (P23): each of
    /// the `Hud:` line's buttons hovered on the harness's lobby, its help
    /// set word for word against the entries the original reads for it,
    /// found by a second route: the key from the slots `Scene::
    /// set_help_type@008be140` names (1117 a unit, 1072 a building, 5656 an
    /// age, 5657 any other technology) and the type's `GRAPH`, the three
    /// reads of `Scene::load_help_key@008bd7f0` at verbosity 2 (the key, it
    /// plus slot 5649, it plus slot 5652), each file scanned as text.
    #[test]
    fn a_button_s_help_is_the_original_s_text_k_of_m() {
        use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("../../game"));
        let (Ok(strings), Ok(xml)) = (
            std::fs::read_to_string(root.join("Data/internal_strings.xml")),
            std::fs::read_to_string(root.join("Data/help.xml")),
        ) else {
            println!("skipping: no install at {}", root.display());
            return;
        };
        let world = match crate::world::World::open(&root, &crate::world::gamelog_dir()) {
            Ok(w) => w,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let slots = slots_by_scan(&strings);
        let tables = rondata::Install::new(&root);
        let graphs = |t: Result<rondata::Table, rondata::Error>| -> Vec<String> {
            t.map(|t| {
                t.iter()
                    .map(|(_, r)| r.text("GRAPH").unwrap_or("").trim().to_uppercase())
                    .collect()
            })
            .unwrap_or_default()
        };
        let (units, builds) = (graphs(tables.units()), graphs(tables.buildings()));
        let key = |ty: i32| -> String {
            if (0x220..0x227).contains(&ty) {
                format!("{}{}", slots[5656], ty - 0x21f)
            } else if ty >= BASE_TECHTYPES {
                slots[5657].clone()
            } else if ty >= BASE_BUILDTYPES {
                format!("{}{}", slots[1072], builds[(ty - BASE_BUILDTYPES) as usize])
            } else {
                format!("{}{}", slots[1117], units[(ty - BASE_UNITTYPES) as usize])
            }
        };
        let want = |ty: i32| -> Vec<String> {
            let k = key(ty);
            [
                k.clone(),
                format!("{k}{}", slots[5649]),
                format!("{k}{}", slots[5652]),
            ]
            .iter()
            .filter_map(|k| help_words_by_scan(&xml, k))
            .flatten()
            .collect()
        };
        let sim = world.runner.sim();
        let scene = world.runner.scene(Some(0));
        let hovered = |ty: i32| -> Vec<String> {
            let cell = crate::hud::Cell {
                slot: crate::frame::slots::Slot {
                    option: 0,
                    ty,
                    disable: 0,
                    grid: (0, 0),
                },
                rect: crate::hud::Rect {
                    x: 0,
                    y: 0,
                    w: 8,
                    h: 8,
                },
            };
            let tip = crate::playfeel::tooltip_for_hover(
                Some((1, 1)),
                &[cell],
                &world.names,
                &scene,
                sim,
                0,
                rondata::help::DEFAULT_VERBOSITY,
            )
            .expect("a cell under the hover has a tooltip");
            tip.help
                .iter()
                .flat_map(|l| l.split_whitespace())
                .filter(|w| *w != "•")
                .map(str::to_string)
                .collect()
        };
        let panels: Vec<i32> = buttons_on_disk()
            .into_iter()
            .filter(|(f, ..)| !PANEL_UNHELD.iter().any(|r| f.starts_with(r)))
            .flat_map(|(.., bs)| bs.into_iter().map(|b| b.ty))
            .collect();
        let pages: Vec<i32> = pages_on_disk()
            .into_iter()
            .flat_map(|(.., bs)| bs.into_iter().map(|b| b.ty))
            .collect();
        if panels.is_empty() && pages.is_empty() {
            println!("skipping: no panels or pages on disk");
            return;
        }
        let mut seen = std::collections::BTreeMap::new();
        let mut count = (0, 0, 0);
        for &ty in panels.iter().chain(&pages) {
            let (w, h) = seen
                .entry(ty)
                .or_insert_with(|| (want(ty), hovered(ty)))
                .clone();
            if w.is_empty() {
                count.2 += 1;
                assert!(
                    h.is_empty(),
                    "type {ty:#x}: no entry, and the hover has help"
                );
                continue;
            }
            count.1 += 1;
            if w == h {
                count.0 += 1;
            } else if seen.len() < 400 {
                println!(
                    "HELP {ty:#x} {}: {} words theirs, {} ours",
                    key(ty),
                    w.len(),
                    h.len()
                );
            }
        }
        println!(
            "INPUT_HELP {count:?} over {} panel and {} page buttons, {} types",
            panels.len(),
            pages.len(),
            seen.len()
        );
        assert_eq!(panels.len() + pages.len(), 2711, "the Hud: line's buttons");
        assert_eq!(count, INPUT_HELP);
    }
}
