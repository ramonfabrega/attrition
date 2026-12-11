//! `Leader::produce_building` — where the AI puts a building.
//!
//! The specification is `~/ghidra-projects/reports/ai/create-buildings.md`
//! §4 (ratified in `docs/AI.md` §11): the anchor building and the city
//! permission, the spiral of cells around the anchor scored one by one, the
//! builder chosen among the citizens, the 2×2 jitter with its draws, the
//! payment, the site and the swarm order. Every sync-stream draw the
//! original takes on this path is taken here at the same point: one
//! `Random::get(0, 0xffff)` per friendless FARM/MINE candidate that passes
//! every site test, one per unblocked sub-position of the jitter.
//!
//! The spiral's table is `circle_init@006817f0`, rebuilt here in integers
//! exactly as the original builds it: for each ring `r` in `0..=64`, every
//! `(dx, dy)` of the `[−r, r]` square whose octagonal distance is `r`, `dx`
//! outer and `dy` inner ascending, `circle_radius[r]` the running count —
//! absolute cell offsets from the anchor, not deltas.
//!
//! What the flat harness world cannot supply is a named seam, each
//! answering as an empty map would: the cell's `val` byte (0 — every
//! non-gather candidate gets the same `+0xff`), `buildings_allowed` (the
//! cell flags `0x78`, always allowed), the enemy-seen flag, `danger[]`, and
//! the oil patches (an oil well is never placed); the platform's gather
//! amounts are `World::gather_at`'s (item 5012). The census adjustments at the
//! end — `filled += 1`, `space[n − 2]` decremented for `n = 2..best_sp`,
//! and the builder taken off the gatherers or the free peasants, city and
//! region included — are kept, as the original keeps them (`docs/AI.md`
//! §2.20; run8's frame 2 shows `gatherers 5 → 4` on the farm's frame).

use std::sync::OnceLock;

use crate::cities::build::{Ident, flags};
use crate::orders::{Body, QueuePos, index};
use crate::world::{
    Cell, MOVE_49, Owner, TILES_PER_CELL, Terrain, UNITS_PER_TILE, cell, tile, vector_dist,
};
use crate::{Player, Pos, Sim, economy::cost};

/// The two draw sites of `Leader::produce_building@006e1400`, under the
/// original's own offsets. [`Sim::mark`] writes them into
/// [`Sim::phase_marks`], so a frame's draws are compared against
/// `rondata::trace`'s by name rather than by a total (`docs/SYNC.md` §5.1).
///
/// Both offsets are return addresses into `produce_building`, confirmed in
/// the listing: `0x006e2099` is followed by `cltd; mov ecx, 0x1f4; idiv` —
/// the spiral candidate's `% 500` — and `0x006e2c05` by `cltd; mov ecx,
/// 0x64; idiv`, the jitter's `% 100`.
pub const SITE_SPIRAL: &str = "Leader::produce_building+0xc99";
pub const SITE_JITTER: &str = "Leader::produce_building+0x1805";

/// **The spiral's compares, recorded** (item 5008, `docs/RECGAME.md` §22):
/// every candidate that reaches the `score < best` test — the original's
/// `cmp ebx, [ebp-0x3c]` at `006e23e7`, where `step4.py --hook` reads
/// theirs — as `(cell x, cell y, score)`, in the spiral's order. Off
/// unless [`compares::start`] armed this thread; nothing in a walk arms it.
pub mod compares {
    use std::cell::RefCell;

    thread_local! {
        static LIST: RefCell<Option<Vec<(i32, i32, i32)>>> = const { RefCell::new(None) };
    }

    /// Arm the record on this thread, empty.
    pub fn start() {
        LIST.with(|l| *l.borrow_mut() = Some(Vec::new()));
    }

    /// Disarm it and hand back what it held (`None` when it was not armed).
    pub fn take() -> Option<Vec<(i32, i32, i32)>> {
        LIST.with(|l| l.borrow_mut().take())
    }

    pub(crate) fn push(x: i32, y: i32, score: i32) {
        LIST.with(|l| {
            if let Some(v) = l.borrow_mut().as_mut() {
                v.push((x, y, score));
            }
        });
    }

    thread_local! {
        static SITE: RefCell<Option<(i32, i32, i32)>> = const { RefCell::new(None) };
    }

    /// The site the armed call placed at, `(tree id, x, y)` as
    /// `Objects::init_build` takes them (item 5011: the oil arm compares
    /// nothing, so its site is what the instrument reads). Taken, and so
    /// cleared, by each read.
    pub fn take_site() -> Option<(i32, i32, i32)> {
        SITE.with(|l| l.borrow_mut().take())
    }

    pub(crate) fn place(t: i32, x: i32, y: i32) {
        LIST.with(|l| {
            if l.borrow().is_some() {
                SITE.with(|s| *s.borrow_mut() = Some((t, x, y)));
            }
        });
    }
}

/// `circle_x`/`circle_y`/`circle_radius`, as `circle_init` fills them.
pub struct Circle {
    pub x: Vec<i32>,
    pub y: Vec<i32>,
    /// `circle_radius[r]`: how many entries lie within ring `r`.
    pub radius: [usize; 0x41],
}

/// `circle_init@006817f0`'s cap on the point count.
const MAX_POINTS: usize = 0x3249;

pub fn circle() -> &'static Circle {
    static CIRCLE: OnceLock<Circle> = OnceLock::new();
    CIRCLE.get_or_init(|| {
        let mut c = Circle {
            x: Vec::new(),
            y: Vec::new(),
            radius: [0; 0x41],
        };
        'rings: for r in 0..=0x40i32 {
            for x in -r..=r {
                for y in -r..=r {
                    if vector_dist(x, y) == r {
                        c.x.push(x);
                        c.y.push(y);
                        if c.x.len() >= MAX_POINTS {
                            for k in r as usize..=0x40 {
                                c.radius[k] = c.x.len();
                            }
                            break 'rings;
                        }
                    }
                }
            }
            c.radius[r as usize] = c.x.len();
        }
        c
    })
}

/// The compass, `move_x`/`move_y` indices 1–8: NW, N, NE, E, SE, S, SW, W.
pub(crate) const MOVE_X: [i32; 9] = [0, -1, 0, 1, 1, 1, 0, -1, -1];
pub(crate) const MOVE_Y: [i32; 9] = [0, -1, -1, -1, 0, 1, 1, 1, 0];

/// A cell in world units — four tiles, `0x300`.
const UNITS_PER_CELL: i32 = 4 * UNITS_PER_TILE;

/// The good a gather building takes — `BuildTypeData::get_good`, by identity.
pub(crate) fn gather_good(ident: Ident) -> Option<usize> {
    use crate::economy::Resource as R;
    Some(match ident {
        Ident::Farm => R::Food.index(),
        Ident::Woodcutter => R::Timber.index(),
        Ident::Mine => R::Metal.index(),
        Ident::University => R::Knowledge.index(),
        Ident::OilWell | Ident::OilPlatform => R::Oil.index(),
        _ => return None,
    })
}

/// `Leader::get_need@006cdc80` on a good's `econ` word (`LeaderData +0x450`):
/// 0 comfortable (`& 8`), 4 under 30 (`& 1`), 3 under `lo` (`& 2`), 2 under
/// `hi` (`& 4`), else 1 — the bits read in that order.
pub(crate) fn get_need(econ: i32) -> i32 {
    if econ & 8 != 0 {
        0
    } else if econ & 1 != 0 {
        4
    } else if econ & 2 != 0 {
        3
    } else if econ & 4 != 0 {
        2
    } else {
        1
    }
}

/// The good a gather enhancer raises — `BuildTypeData::get_enhancing_good
/// @00639880`, `[this+4] − 0x1a7` into a four-entry jump table (`0x6398b0`:
/// Granary food, Lumber Mill timber, Smelter metal, Refinery oil). An
/// exact-type switch, not a lineage test; none of the four has a successor
/// in `buildingrules.xml`, so the two agree.
pub(crate) fn enhancing_good(ident: Ident) -> Option<usize> {
    use crate::economy::Resource as R;
    Some(match ident {
        Ident::Granary => R::Food.index(),
        Ident::Lumbermill => R::Timber.index(),
        Ident::Smelter => R::Metal.index(),
        Ident::Refinery => R::Oil.index(),
        _ => return None,
    })
} // twin of BuildTypeData::get_enhancing_good

/// `BuildTypeData::is_gather_enhancer@00472b50` on an identity: [`crate::cities::build::is_gather_enhancer_by`] with
/// the lineage test an identity's equality.
pub(crate) fn is_enhancer(ident: Ident) -> bool {
    crate::cities::build::is_gather_enhancer_by(|i| i == ident)
}

/// `grid_index_x`/`grid_index_y` (`.rdata`, VA `0xADECF0`/`0xADED30`): the
/// order `space_at_corner` walks the sixteen tiles under a corner, as
/// `(dx, dy)`. The centre 2×2 comes first, then the top row, the bottom
/// row, then the two side columns — so the early-out on "one of the first
/// four is blocked" is on the centre, and every 3×3 of the 4×4 contains
/// all four of them.
pub(crate) const GRID_ORDER: [(i32, i32); 16] = [
    (1, 1),
    (2, 1),
    (1, 2),
    (2, 2),
    (0, 0),
    (1, 0),
    (2, 0),
    (3, 0),
    (0, 3),
    (1, 3),
    (2, 3),
    (3, 3),
    (0, 1),
    (3, 1),
    (0, 2),
    (3, 2),
];

/// `grid_threes` (`.rdata`, VA `0xADECA0`, four rows of five): for each
/// 3×3 of the 4×4, the five of its tiles outside the centre 2×2, as indices
/// into [`GRID_ORDER`] — the corners `(1,1)`, `(0,1)`, `(0,0)`, `(1,0)` in
/// that order. With the centre known free, these five are the whole test.
pub(crate) const GRID_THREES: [[usize; 5]; 4] = [
    [9, 10, 11, 13, 15],
    [12, 14, 8, 9, 10],
    [14, 12, 4, 5, 6],
    [5, 6, 7, 13, 15],
];

/// `check_building_wcoord`'s three gates on the cell, before any corner:
/// another leader's (`owner` byte `+0xf` non-negative and not `who`), an
/// occupied cell (`flags & 0x70`), or `blocked == 0x10`.
pub(crate) fn wcoord_cell_refused(
    owner: Option<Player>,
    who: Player,
    flags: u16,
    blocked: u8,
) -> bool {
    owner.is_some_and(|o| o != who) || flags & 0x70 != 0 || blocked == 0x10
}

/// `check_building_wcoord`'s corner walk: `dx` over `[−w, w]` outside, `dy`
/// over `[−h, h]` inside, an offset taken on an axis or with `|dx| + |dy| ≤
/// max`, the running best of `space(dx, dy)` from 0, and 4 answered the
/// moment the best reaches it.
pub(crate) fn best_corner(w: i32, h: i32, max: i32, mut space: impl FnMut(i32, i32) -> i32) -> i32 {
    let mut best = 0;
    for dx in -w..=w {
        for dy in -h..=h {
            if !(dx == 0 || dy == 0 || dx.abs() + dy.abs() <= max) {
                continue;
            }
            best = best.max(space(dx, dy));
            if best == 4 {
                return 4;
            }
        }
    }
    best
}

impl Sim {
    /// Whether some live building of anyone has its centre in this cell —
    /// the cell flag `0x4000` the spiral skips.
    ///
    /// **A started one** (item 3860, `docs/GOLDEN.md` §153.5): the flag's
    /// one writer is `BuildType::mask_me@006312a0`, which sets it from
    /// `Wall::start@0063e810` (and re-sets it on an upgrade's `activate`
    /// and `finished`) and clears it from `Wall::close`. A site placed and
    /// not yet begun holds no centre. The French Shipyard `1/2033`, placed
    /// on 1782 and unstarted on 1985, left theirs' cell (19, 48) open to
    /// the next dock at 4255; ours skipped it and sited `1/2036` at
    /// (18, 54).
    pub(crate) fn cell_has_centre(&self, cell: Cell) -> bool {
        self.buildings
            .iter()
            .any(|b| b.alive && b.started && b.pos.cell() == cell)
    }

    /// `WorldData::is_ocean`: the cell's region is water.
    pub(crate) fn cell_is_ocean(&self, cell: Cell) -> bool {
        self.world
            .region_of(cell)
            .is_some_and(|r| self.world.terrain(r) == Terrain::Sea)
    }

    /// `WorldData::space_at_corner@006b27f0(tx, ty, who, _, need_city)`:
    /// the footprint class that fits with its corner at tile `(tx, ty)`.
    /// The sixteen tiles of the 4×4 are walked in [`GRID_ORDER`] — the
    /// centre 2×2 first — and a blocked tile among those **first four**
    /// returns 0 at once. Then: none blocked → 4; fewer than eight blocked
    /// and some 3×3 free ([`GRID_THREES`]) → 3; otherwise **2** — never 0
    /// once the centre is free, however many of the rest are blocked. A
    /// tile is blocked off the map, outside every city radius when a city
    /// is needed, under a footprint, placed on, `BLOCKED`, or in a cell
    /// another leader owns. The fourth argument is not read
    /// (`docs/AI.md` §15.9).
    pub(crate) fn space_at_corner(&self, who: Player, tx: i32, ty: i32, need_city: bool) -> i32 {
        let mut free = [false; 16];
        let mut blocked = 0;
        for (k, &(i, j)) in GRID_ORDER.iter().enumerate() {
            let t = Pos::new(tx + i, ty + j);
            let ok = self.world.tile_in_bounds(t) && {
                let m = self.world.tile_mask(t);
                let owner = self.world.owner(crate::World::cell_of_tile(t)).player();
                !(need_city && m & tile::CITY_RADIUS == 0)
                    && m & tile::OBJECT != tile::OBJECT_BUILDING
                    && m & tile::PLACED == 0
                    && m & tile::BLOCKED == 0
                    && !owner.is_some_and(|o| o != who)
            };
            free[k] = ok;
            if !ok {
                if k < 4 {
                    return 0;
                }
                blocked += 1;
            }
        }
        if blocked == 0 {
            return 4;
        }
        if blocked < 8 && GRID_THREES.iter().any(|sq| sq.iter().all(|&k| free[k])) {
            return 3;
        }
        2
    }

    /// `WorldData::check_building_wcoord@006b26e0`: the best footprint
    /// class over the corner offsets `dx ∈ [−w, w]`, `dy ∈ [−h, h]` (those
    /// on an axis or with `|dx| + |dy| ≤ max`), returning 4 at once when
    /// found; 0 without looking when the cell is another leader's, occupied
    /// (`flags & 0x70`), or has `blocked == 0x10`.
    pub(crate) fn check_building_wcoord(
        &self,
        who: Player,
        cell: Cell,
        w: i32,
        h: i32,
        max: i32,
        need_city: bool,
    ) -> i32 {
        let d = self.world.cell_data(cell);
        if wcoord_cell_refused(self.world.owner(cell).player(), who, d.flags, d.blocked) {
            return 0;
        }
        best_corner(w, h, max, |dx, dy| {
            self.space_at_corner(who, cell.x * 4 + dx, cell.y * 4 + dy, need_city)
        })
    }

    /// `ObjectsData::find_building_placed_at@00658c80(cell·4 + 2, who)`: the
    /// live building of `who` whose **footprint covers** the cell's centre
    /// tile — not one whose own centre is in the cell.
    ///
    /// The original walks the nine cells around `tile >> 2`, follows each
    /// one's object chain, and takes the first whose
    /// `corner ≤ tile < corner + size` on both axes; the filter on the
    /// object is `vtable[0xc]`, which `vtables.txt` names
    /// `SubObjectData::is_active`. It refuses without looking unless the
    /// tile's own mask carries `(mask & 3) == 3` or `PLACED`, so a tile no
    /// building has ever masked answers `None` for free.
    ///
    /// A five-tile Library reaches four cells; the cell it is *centred* in
    /// is one of them. That is the whole of the difference, and it is what
    /// [`Sim::find_friends`] counts (`docs/AI.md` §26).
    pub(crate) fn building_placed_at(&self, who: Player, cell: Cell) -> Option<usize> {
        let t = Pos::new(cell.x * TILES_PER_CELL + 2, cell.y * TILES_PER_CELL + 2);
        if !self.world.tile_in_bounds(t) {
            return None;
        }
        let mask = self.world.tile_mask(t);
        if mask & tile::OBJECT != tile::OBJECT_BUILDING && mask & tile::PLACED == 0 {
            return None;
        }
        self.buildings
            .iter()
            .enumerate()
            .position(|(i, b)| b.alive && b.owner == who && self.build_covers_tile(i, t))
    }

    /// `BuildTypeData::find_friends(x, y, city, who)`: neighbours of the
    /// candidate cell that count for this type, `+1` on a diagonal and `+2`
    /// on a cardinal. The control flow is
    /// [`crate::cities::friends::find_friends_steps`] (swept against the original,
    /// item 3339); this builds its view. A `city` of `None` compares no
    /// neighbour's city, as the original's `-1`.
    pub(crate) fn find_friends(
        &self,
        rec: usize,
        cell: Cell,
        city: Option<usize>,
        who: Player,
    ) -> i32 {
        let city = city.map_or(-1, |c| i32::try_from(c).expect("a city index"));
        let mut view = crate::cities::friends::SimFriends {
            sim: self,
            rec,
            who,
        };
        crate::cities::friends::find_friends_steps(&mut view, cell.x, cell.y, city)
    }

    /// The near-Tower eighth's search, `produce_building@006e1400`'s
    /// `ObjectsData::find_building(cell·0x300 + 0x180, SEARCH 0, −1, 0x600,
    /// 0, FILTER_TYPE, 0x1b7, 0)` at `006e226e` (item 4999, `docs/RECGAME.md`
    /// §19.7). A range of `0x600` takes `find_building@0065d260`'s circle
    /// arm, ring `(0x600 + 0x2ff) / 0x300` = 2: the object chains of the
    /// cells within `vector_dist` 2 of the candidate's, of every player
    /// under 8, each object alive (vslot `0xc`), built (`0x4c`, the `active`
    /// bit) and **a Tower itself**: `valid_filter`'s type arm (`67dbc3`) asks
    /// the object's `is(0x1b7, 1)`, and the strict `is` of a building type
    /// (`ObjectTypeData::is@0065f7d0`'s `is_strict_list`, filled by
    /// `init_is_list@00661dd0` off slot `0xf4`, `0x661ae0`) answers its own
    /// type id alone, never the line a Keep upgrades from (the gate's first
    /// run: the lineage parted the Mongol pair on 2394 at a Keep).
    /// The range is compared with a `vector_dist` of the **tile** deltas
    /// (`0065d46b`–`0065d4c8`), so inside a two-cell circle it never binds.
    /// A building stands in the chain of its own position's cell. Only
    /// whether one is found is read here, so the chain order does not
    /// matter.
    pub(crate) fn tower_near(&self, cell: Cell) -> bool {
        let circle = circle();
        // `(0x600 + 0x2ff) / 0x300`, ring 2.
        let n = circle.radius[0x600_usize.div_ceil(0x300)];
        let types = &self.tables.build_types;
        self.buildings.iter().any(|b| {
            b.alive && b.active && b.ty.is_some_and(|t| types[t].ident == Ident::Tower) && {
                let c = b.pos.cell();
                let (dx, dy) = (c.x - cell.x, c.y - cell.y);
                (0..n).any(|k| circle.x[k] == dx && circle.y[k] == dy)
            }
        })
    }

    /// `produce_building`'s two line tests, `(local_84, is_fort)`.
    /// `local_84` is `is(0x1b7, 0)` — the Tower **line**, so a Keep or a
    /// Stockade answers it — asked only inside the `e` arm (`006e1580`,
    /// `frame != 0 && +0x2c0 & 0x10`); everywhere else it stays 0, a Tower
    /// at frame 0 included. It gates the spiral's start, the friends'
    /// square, the near-Tower eighth and the stride. `is_fort` is `is(0x1bb,
    /// 0)`, the Fort line (a Castle, a Fortress), asked ungated at
    /// `006e2129` (item 1377, `docs/AI.md` §100).
    pub(crate) fn placement_lines(&self, rec: usize, nocity: bool) -> (bool, bool) {
        (
            nocity && crate::cities::build::is_tower(&self.tables.build_types, rec),
            crate::cities::build::is_fort(&self.tables.build_types, rec),
        )
    }

    /// **4.2** (`006e1730`–`006e195f`): the leader's oil patches, last to
    /// first. Answers `(best, best_sp, candidate)`; `best` is the score of
    /// the pick and 0 when no patch qualified.
    ///
    /// Per patch: skip a dead one; a **land** patch the leader does not own
    /// is *removed from the list* and skipped (`SimpleArray<int>::remove`,
    /// by value, shifting the tail down), an **ocean** patch is skipped, and
    /// not removed, unless the leader has a transport level
    /// (`leader_flags & 0x700`). The centre tile `(4x + 2, 4y + 2)` must
    /// hold no building footprint (`mask & 3 != 3`) and bit 7 clear. With
    /// the cell's own flag `2` clear and no enemy object within `0x600` of
    /// the cell's centre, the score is `2 · width − vector_dist(patch −
    /// anchor)` in cells, kept when it is `>= best`; the candidate is the
    /// cell's corner plus the well's half footprint, `x · 0x300 +
    /// x_size · 0x60`. With the flag set, no enemy within `0xf00` clears it.
    fn pick_oil_patch(
        &mut self,
        who: Player,
        anchor: Cell,
        bt: &crate::cities::build::BuildType,
    ) -> (i32, i32, Option<Pos>) {
        let (mut best, mut best_sp, mut best_cand) = (0, 0, None);
        let transport = self.transport_level(who) as i32 != 0;
        let mut i = self.ai.ai[who as usize].oil_patches.len();
        while i > 0 {
            i -= 1;
            let gi = self.ai.ai[who as usize].oil_patches[i];
            let g = self.world.goods()[gi];
            if !g.alive {
                continue;
            }
            let c = g.pos.cell();
            if self.world.is_ocean(c) {
                if !transport {
                    continue;
                }
            } else if self.world.owner(c).player() != Some(who) {
                self.ai.ai[who as usize].remove_oil_patch(i);
                continue;
            }
            let mask = self
                .world
                .tile_mask(Pos::new(c.x * TILES_PER_CELL + 2, c.y * TILES_PER_CELL + 2));
            if mask & 3 == 3 || mask >> 7 & 1 != 0 {
                continue;
            }
            let mut d = self.world.cell_data(c);
            let centre = Pos::new(c.x * UNITS_PER_CELL + 0x180, c.y * UNITS_PER_CELL + 0x180);
            if d.flags & cell::CLOSED == 0 {
                if self.enemy_object_within(who, centre, 0x600) {
                    continue;
                }
                let score = self.world.width() * 2 - vector_dist(c.x - anchor.x, c.y - anchor.y);
                if score >= best {
                    best = score;
                    best_sp = bt.x_size;
                    best_cand = Some(Pos::new(
                        c.x * UNITS_PER_CELL + bt.x_size * (UNITS_PER_TILE / 2),
                        c.y * UNITS_PER_CELL + bt.y_size * (UNITS_PER_TILE / 2),
                    ));
                }
            } else if !self.enemy_object_within(who, centre, 0xf00) {
                d.flags &= !cell::CLOSED;
                self.world.set_cell_data(c, d);
            }
        }
        (best, best_sp, best_cand)
    }

    /// `ObjectsData::find(point, SEARCH_ENEMY, who, range, FILTER_ALL)`
    /// answering "any" — a live unit or building of a leader `who` is at
    /// war with, within `range` of `at` by `vector_dist`. The original walks
    /// the cell chains of the `circle_radius[(range + 0x2ff) / 0x300]`
    /// ring; this walks every object, which differs only for one past that
    /// ring and still inside `range` (a ring corner), and no capture has one.
    pub(crate) fn enemy_object_within(&self, who: Player, at: Pos, range: i32) -> bool {
        let near = |p: Pos| vector_dist(p.x - at.x, p.y - at.y) <= range;
        self.units.iter().any(|u| {
            u.alive() && u.on_map && !u.is_gaia() && self.is_enemy(who, u.owner) && near(u.pos)
        }) || self
            .buildings
            .iter()
            .any(|b| b.alive && b.owner < 8 && self.is_enemy(who, b.owner) && near(b.pos))
    }

    /// `WorldData::get_down` walked to its end, answering "any": a live
    /// object on the map of a seat under 8 that `who` is at war with,
    /// standing in `cell` — the chain a unit joins at its own cell and a
    /// building at its centre's (`produce_building@006e1400`, `006e24f9`–
    /// `006e254e`).
    pub(crate) fn enemy_object_in_cell(&self, who: Player, cell: Cell) -> bool {
        self.units.iter().any(|u| {
            u.alive()
                && u.on_map
                && !u.is_gaia()
                && u.pos.cell() == cell
                && self.is_enemy(who, u.owner)
        }) || self
            .buildings
            .iter()
            .any(|b| b.alive && b.owner < 8 && b.pos.cell() == cell && self.is_enemy(who, b.owner))
    }

    /// `produce_building@006e1400:1060-1086`: the chosen builder is sent
    /// through `Group::action_swarm_around(site, QVar30, BUILD_AT, 1)` on a
    /// one-member group, at **`QUEUE_LAST`** when its action is a
    /// `BUILD_AT` (6) and `QUEUE_NEW` otherwise. Both arms queue the swarm
    /// ring's approach before the build, so every build a citizen holds
    /// has its own approach: at `QUEUE_LAST` the member arm appends an
    /// `EXPLORE_TO` for a computer (`MOVE_TO` for a human) and then the
    /// order ([`Sim::swarm_around_last`]). This crate appended the bare
    /// build at `QUEUE_LAST` until item 1532: run669's `1/9` holds
    /// `[Build 2014, ExploreTo, Build 2022]` on block 186 where ours held
    /// two orders, walked to the Barracks a frame late, and its
    /// activation re-flagged the city's roads on 568 (`docs/AI.md` §144).
    pub(crate) fn order_builder(&mut self, who: Player, u: usize, kind: u8, o: usize) {
        if kind == index::BUILD_AT {
            let approach = if self.cities.nation[who as usize].human {
                crate::orders::MoveKind::MoveTo
            } else {
                crate::orders::MoveKind::ExploreTo
            };
            self.swarm_around_last(u, o, Body::Build(o), true, approach, QueuePos::Last);
        } else {
            // `QUEUE_NEW`: the swarm ring's approach, then the order.
            self.swarm_around_new(u, o, Body::Build(o), true);
        }
    }

    /// `Leader::produce_building(t, near, escrow)`: `true` when a site was
    /// placed (the original's 0). `near` is the reference building — a city
    /// centre for `place_building_with_cost`, any building for the orphan
    /// form — and `city` the hint the host derived from it.
    pub fn produce_building(
        &mut self,
        who: Player,
        rec: usize,
        near: usize,
        city: Option<usize>,
        escrow: bool,
    ) -> bool {
        let bt = self.tables.build_types[rec].clone();
        let ident = bt.ident;
        let frame = self.frame;
        if std::env::var_os("RON_PROBE_5181").is_some() {
            let nb = &self.buildings[near];
            eprintln!(
                "PROBE5181 f{frame} who {who} rec {rec} {:?} near {near} (o {} city {:?} at {:?}) city {city:?} escrow {escrow}\n{}",
                ident,
                nb.index,
                nb.city,
                nb.pos,
                std::backtrace::Backtrace::force_capture()
            );
        }
        // 4.1 The anchor and the permission: an active city building lends
        // its city; anything else only to a type that needs none.
        let city = city.filter(|&c| self.cities.cities[c].alive);
        if city.is_none() && !bt.has(flags::NO_CITY) {
            return false;
        }
        let anchor = self.buildings[near].pos.cell();
        let areg = self.world.region_of(anchor);
        let mut rings = ((self.city_radius(who, self.buildings[near].ty) + 2) / 4).max(0) as usize;
        let nocity = frame != 0 && bt.has(flags::NO_CITY);
        let gather = bt.has(flags::GATHERER);
        // `is(0x1b0)`, the dock **lineage** test, not `ident == Dock`: a
        // Shipyard or a Port answers it too (`docs/TRANSPORT.md`, "The
        // slot"). It gates three things here — the spiral's start, the
        // site block's extent, and the slide below.
        let is_dock = crate::cities::build::is_dock(&self.tables.build_types, rec);
        let (tower, is_fort) = self.placement_lines(rec, nocity);
        let circle = circle();
        let mut start = 0usize;
        let mut fortlike = false;
        if nocity {
            rings += 1;
            if !gather && !is_dock && !tower {
                start = if is_fort { 1 } else { circle.radius[3] };
            }
            fortlike = is_fort;
        }
        let scored_by_gather =
            gather && !matches!(ident, Ident::Farm | Ident::University | Ident::Mine);
        // 4.2 Oil wells walk the leader's oil patches, last to first, and
        // skip 4.3's spiral altogether. The arm's pick joins the spiral's
        // at its common tail (`006e25d9`): a `best` of 0 fails there too.
        let oil = ident == Ident::OilWell;
        let (oil_best, oil_sp, oil_cand) = if oil {
            self.pick_oil_patch(who, anchor, &bt)
        } else {
            (0, 0, None)
        };

        // 4.3 The spiral.
        let (w, h, max) = if !is_dock {
            let w = if bt.x_size < 4 { 5 - bt.x_size } else { 1 };
            let h = if bt.y_size < 4 { 5 - bt.y_size } else { 1 };
            let max = if bt.x_size < 4 || bt.y_size < 4 {
                w + h
            } else {
                2
            };
            (w, h, max)
        } else {
            (4, 4, 8)
        };
        let end = circle.radius[rings.min(0x40)];
        if !oil && start >= end {
            return false;
        }
        let (xs, ys) = (self.world.width(), self.world.height());
        let big = bt.x_size.max(bt.y_size);
        let unlimited = self.ai.lobby.resources_unlimited();
        let mut step = 1;
        let mut best = oil_best;
        let mut best_sp = oil_sp;
        let mut best_cand: Option<Pos> = oil_cand;
        // **The index steps at the *bottom* of the iteration**, by the
        // stride as it stands *then* — `local_2c = local_2c + iVar13` at
        // `006e25bb`, after the body that may have set `iVar13` to 3. An
        // increment at the top spends the old stride once more, so the
        // first strided hop starts one cell late and the whole tail of the
        // spiral is offset by one. That one cell is East Indies' dock
        // (`docs/AI.md` §20). The body is a labelled block so that every
        // arm that used to `continue` still reaches the step.
        let mut idx = start;
        while !oil && idx < end {
            'cand: {
                let cell = Cell::new(anchor.x + circle.x[idx], anchor.y + circle.y[idx]);
                if !(0..xs).contains(&cell.x)
                    || !(0..ys).contains(&cell.y)
                    || self.cell_has_centre(cell)
                {
                    break 'cand;
                }
                let sp = self.check_building_wcoord(who, cell, w, h, max, !nocity);
                if sp <= 1 {
                    break 'cand;
                }
                if big < 5 {
                    if sp < big
                        || cell.x == 0
                        || cell.x == xs - 1
                        || cell.y == 0
                        || cell.y == ys - 1
                    {
                        break 'cand;
                    }
                } else if !(frame < 1
                    || (1 < cell.x && cell.x < xs - 2 && 1 < cell.y && cell.y < ys - 2))
                {
                    break 'cand;
                }
                // `WorldData::buildings_allowed` — rock, mountain, forest and
                // the unnamed `0x40` take no building; an oil platform (0x1a6)
                // is the one type that skips the test.
                if ident != Ident::OilPlatform && !self.world.buildings_allowed(cell) {
                    break 'cand;
                }
                if self.cell_is_ocean(cell) != (bt.has(flags::WATER)) {
                    break 'cand;
                }
                let pad = |size: i32| {
                    if size < 4 {
                        (4 - size) * (UNITS_PER_TILE / 2)
                    } else {
                        0
                    }
                };
                let cand = Pos::new(
                    cell.x * UNITS_PER_CELL + bt.x_size * (UNITS_PER_TILE / 2) + pad(bt.x_size),
                    cell.y * UNITS_PER_CELL + bt.y_size * (UNITS_PER_TILE / 2) + pad(bt.y_size),
                );
                // `local_34`, the out-parameter of this very call: what the site
                // would gather. It is zero for every type but a non-flat gather
                // one, and it is what the woodcutter's branch below scores by.
                let (block, slots) = self.blocked_site_slots(Some(who), rec, cand, None);
                let mut cand = cand;
                if block != crate::cities::place::Blocked::Clear {
                    // **The dock's slide** (`docs/AI.md` §21). Where
                    // `blocked_site` refuses the centred position, the
                    // `is(0x1b0)` arm at `006e2725` walks a block of whole
                    // tiles around it and takes the **first** that clears —
                    // `dx` outer, `dy` inner, both inclusive, under the same
                    // `|dx| + |dy| <= max` the extent carries. Nothing else
                    // may slide.
                    if !is_dock {
                        break 'cand;
                    }
                    // The base is the **unpadded** centre — the arm rebuilds
                    // it from the cell rather than reusing the padded `cand`.
                    // A dock is 4×4, so the two agree; a smaller type in this
                    // lineage would not, and this is what the listing does.
                    let base = Pos::new(
                        cell.x * UNITS_PER_CELL + bt.x_size * (UNITS_PER_TILE / 2),
                        cell.y * UNITS_PER_CELL + bt.y_size * (UNITS_PER_TILE / 2),
                    );
                    // `dy` starts at `-(w / 2)`, not `-(h / 2)`: `local_58`
                    // is loaded from the `dx` initialiser once and never
                    // reloaded. It is invisible while `w == h`.
                    let (hx, hy) = (w / 2, h / 2);
                    let mut slid = None;
                    'slide: for dx in -hx..=hx {
                        for dy in -hx..=hy {
                            if dx.abs() + dy.abs() > max {
                                continue;
                            }
                            let p = Pos::new(
                                base.x + dx * UNITS_PER_TILE,
                                base.y + dy * UNITS_PER_TILE,
                            );
                            // The out-parameter is null here, so `slots`
                            // keeps what the refused call left it — inert,
                            // because no dock is gather-scored.
                            if self.blocked_site(Some(who), rec, p, None)
                                == crate::cities::place::Blocked::Clear
                            {
                                slid = Some(p);
                                break 'slide;
                            }
                        }
                    }
                    match slid {
                        Some(p) => cand = p,
                        None => break 'cand,
                    }
                }
                if self.world.owner(cell).player().is_some_and(|o| o != who) {
                    break 'cand;
                }
                let d = vector_dist(cell.x - anchor.x, cell.y - anchor.y);
                let mut score = 1000;
                if !nocity || unlimited || !fortlike {
                    let f = self.find_friends(rec, cell, city, who);
                    if f == 0 {
                        match ident {
                            Ident::Farm | Ident::Mine => {
                                // **A farm's own distance is not the
                                // spiral's.** The general arm subtracts the
                                // anchor's *cell* (`006e1f9a`, `>> 8`); the
                                // `0x1a1`/`0x1a3` arm at `006e2004` builds
                                // both sides again in **tiles** — the
                                // candidate as `cell * 4 + 2`, the anchor as
                                // `div_3_table[(pos ^ 0x63637) >> 6]`, which
                                // is its exact position and not its cell's
                                // centre. Four times the resolution is what
                                // separates the anchor's near neighbours
                                // from its far ones: in cells all eight are
                                // 1 (`docs/AI.md` §22).
                                let a = self.buildings[near].pos.tile();
                                let d = vector_dist(
                                    cell.x * TILES_PER_CELL + 2 - a.x,
                                    cell.y * TILES_PER_CELL + 2 - a.y,
                                )
                                .max(1);
                                self.mark(SITE_SPIRAL);
                                let r = self.rng.roll();
                                score = 4000 / d + r % 500;
                            }
                            Ident::Woodcutter if frame == 0 => {
                                score = if d > 3 { 500 } else { 1000 };
                                if d > 4 {
                                    score /= 2;
                                }
                            }
                            _ => {
                                if d > 4 {
                                    score = 333;
                                }
                            }
                        }
                    } else {
                        score = (f + 2) * 1000;
                        if tower {
                            score *= f + 2;
                        }
                    }
                    if is_enhancer(ident) {
                        // `get_town(cand) == city_o` (`006e20eb`): an enhancer
                        // stays in the city it is placed for; with no city
                        // there is none. The original compares the covering
                        // city's building `o` (`CityData +0x8`) with `near`,
                        // which is the city's own building here.
                        match city {
                            Some(c) if self.get_town(who, rec, cand) == Some(c) => {}
                            _ => break 'cand,
                        }
                    }
                } else {
                    score = d * 1000;
                    // **The cell's centre tile, not the site's** (item 5010,
                    // `docs/RECGAME.md` §22.1): `006e1ef9`–`006e1f24` reads
                    // the word at `(4y + 2)·W + 4x + 2`, whatever the type's
                    // size. The padded site is that tile up to 5 tiles wide;
                    // the Red Fort's 8×8 puts it on `4x + 4`, the next cell's
                    // corner, and the halving parted either way at a radius
                    // edge.
                    if self.world.tile_mask(cell.centre_tile()) & tile::CITY_RADIUS != 0 {
                        score /= 2;
                    }
                }
                if !is_fort {
                    if tower && self.tower_near(cell) {
                        score /= 8;
                    }
                } else {
                    // The fort arm's first term, `score += danger[who][cell /
                    // 2] / 4` (`006e2131`–`006e216b`), ahead of the owner
                    // test and so inside its `/ 2`, `× 8` or `× 4`
                    // (`docs/AI.md` §187). SEAM: the team-style arm's `×16`
                    // for the leader's own target (`006e2206`–`006e2225`).
                    score += self.world.danger_half(who, cell) / 4;
                    // The owner test reads the runner-up byte `+0x10` as a
                    // `char`: the leader's own or −1 halves, anything else
                    // asks `LeaderData::is_ally` (`006e2177`–`006e21a7`).
                    // **A −2 is foreign** (item 4987, `docs/RECGAME.md`
                    // §17.4): `is_ally@006edb50` reads `diplos[−2]`, which
                    // is `chat_status[6]` (`+0x6c`), and this crate writes
                    // that 0 or 1, never 2 (`checksum/leaders.rs`).
                    let foreign = match self.world.second(cell) {
                        Owner::None => false,
                        Owner::Ambiguous => true,
                        Owner::Player(p) => p != who && !self.is_ally(who, p),
                    };
                    if foreign {
                        score *= if self.ai.lobby.team_style == 2 { 4 } else { 8 };
                    } else {
                        score /= 2;
                    }
                    // **A bordering city's Fort is scored ten times over**
                    // (`006e21b7`–`006e21f4`, `docs/AI.md` §202): after the
                    // owner test, every arm of it, `score *= 10` when the
                    // anchor's city (`local_68`, the near building's
                    // `+0x72`) has `CityData::bordering` (`+0x65`) set and
                    // `local_c` — the ring count, `[ebp-8]` — is under
                    // `circle_radius[3]` (`0xcbe33c`). The ring count is
                    // never that large, so the city's byte decides. It
                    // weighs the distance and danger terms ten to one
                    // against `0xff − val`, which is added after it.
                    let bordering = city.is_some_and(|c| {
                        self.ai.ai[who as usize]
                            .city_ai
                            .get(c)
                            .is_some_and(|r| r.bordering != 0)
                    });
                    if bordering && (rings as i32) < circle.radius[3] as i32 {
                        score *= 10;
                    }
                }
                // `w1` (`[ebp-0x44]`, 1) and `plenty` (`[ebp-0x7c]`, 0) are
                // the gather-amount weights; only the platform's arm below
                // moves them.
                let (mut w1, mut plenty) = (1i32, 0i32);
                if !scored_by_gather {
                    // `0xff − val`, `WData.val` — the map maker's own
                    // city-site value for the cell, so a *better* site
                    // scores **lower** here. It is not zero on the islands
                    // map: run38's own world dump gives the cells East
                    // Indies' second farm parts on 20, 31, 6, 21 and 27.
                    score += 0xff - self.world.cell_data(cell).val as i32;
                } else if ident == Ident::Woodcutter {
                    score *= slots * slots * slots;
                    if !(slots > 2 || frame == 0) {
                        break 'cand;
                    }
                    score = (score + plenty) * w1;
                } else {
                    // **The gather arm** (`006e22d4`–`006e23ac`, item 5012,
                    // `docs/RECGAME.md` §22.3): the Oil Platform, the one
                    // gather-scored type that is neither the woodcutter nor
                    // the well (whose arm skips the spiral). `World::gather_at`
                    // with its fifth argument 0 — the neighbourhood — and then
                    // per good `g` in `0..6`: an amount, not flat (vslot
                    // `+0x94`), `type_avail(g, 1)` and the type's own
                    // `get_good` make it **found**; `econ[g] & 8` adds the
                    // amount to `plenty`, else `get_need(g) · amount` to
                    // `w1`; either way the score is multiplied by the
                    // amount squared. Nothing found refuses the cell before
                    // the compare (`006e2394`).
                    let amounts = self.world.gather_at(cell, false);
                    let econ = self.ai.ai[who as usize].econ;
                    let mut found = false;
                    for (g, &amount) in amounts.iter().enumerate() {
                        if amount == 0
                            || crate::world::good_is_flat(g)
                            || !self.economy.holdings[who as usize].available[g]
                            || gather_good(ident) != Some(g)
                        {
                            continue;
                        }
                        found = true;
                        if econ[g] & 8 != 0 {
                            plenty = plenty.wrapping_add(amount);
                        } else {
                            w1 = w1.wrapping_add(get_need(econ[g]).wrapping_mul(amount));
                        }
                        score = score.wrapping_mul(amount.wrapping_mul(amount));
                    }
                    if !found {
                        break 'cand;
                    }
                    score = score.wrapping_add(plenty).wrapping_mul(w1);
                }
                compares::push(cell.x, cell.y, score);
                if std::env::var_os("RON_PROBE_5181").is_some() && frame == 4957 && ident == Ident::AirDefense && score >= best {
                    let wd = self.world.cell_data(cell);
                    let centre = Pos::new(cell.x * UNITS_PER_CELL + UNITS_PER_CELL / 2, cell.y * UNITS_PER_CELL + UNITS_PER_CELL / 2);
                    eprintln!("  flags {:#x} closed {} enemy_within {} no_heal {:?}", wd.flags, wd.flags & cell::CLOSED != 0, self.enemy_object_within(who, centre, 0xf00), city.map(|c| self.cities.cities[c].no_heal));
                    for u in self.units.iter().filter(|u| u.alive() && u.owner != who && vector_dist(u.pos.x - centre.x, u.pos.y - centre.y) <= 0x1200) {
                        eprintln!("    unit {}/{} at {:?} on_map {} gaia {} enemy {} d {}", u.owner, u.index, u.pos, u.on_map, u.is_gaia(), u.owner < 8 && self.is_enemy(who, u.owner), vector_dist(u.pos.x - centre.x, u.pos.y - centre.y));
                    }
                    for b in self.buildings.iter().filter(|b| b.alive && b.owner != who && vector_dist(b.pos.x - centre.x, b.pos.y - centre.y) <= 0x1200) {
                        eprintln!("    bld {}/{} at {:?} enemy {} d {}", b.owner, b.index, b.pos, b.owner < 8 && self.is_enemy(who, b.owner), vector_dist(b.pos.x - centre.x, b.pos.y - centre.y));
                    }
                }
                if std::env::var_os("RON_PROBE_5181").is_some() && frame == 4957 && ident == Ident::AirDefense {
                    let f = self.find_friends(rec, cell, city, who);
                    eprintln!(
                        "CAND idx {idx} cell ({}, {}) d {d} f {f} val {} sp {sp} score {score} best {best} nocity {nocity} tower {tower} fort {is_fort} rings {rings}",
                        cell.x, cell.y, self.world.cell_data(cell).val
                    );
                }
                if score < best {
                    break 'cand;
                }
                // **A cell a building closed on** (`006e23f0`–`006e2484`,
                // `docs/AI.md` §168): with [`cell::CLOSED`] set, an enemy
                // object within `0xf00` of the cell's centre refuses the
                // cell; with none the bit clears and the cell goes on.
                let mut wd = self.world.cell_data(cell);
                if wd.flags & cell::CLOSED != 0 {
                    let centre = Pos::new(
                        cell.x * UNITS_PER_CELL + UNITS_PER_CELL / 2,
                        cell.y * UNITS_PER_CELL + UNITS_PER_CELL / 2,
                    );
                    if self.enemy_object_within(who, centre, 0xf00) {
                        break 'cand;
                    }
                    wd.flags &= !cell::CLOSED;
                    self.world.set_cell_data(cell, wd);
                }
                // **An attacked city builds away from the enemy**
                // (`006e2484`–`006e2575`, item 4492): when the anchor's city
                // (`local_68`, `[ebp-0x64]`) carries `CITY_UNDER_ATTACK`
                // (`city_flags & 2`, `+0x4`), the candidate's cell and its
                // eight compass neighbours (`move_x/move_y[0..9]`: the index
                // is a byte offset stepped by 4 to `0x24`, so nine entries,
                // not the thirty-six the decompile's `int *` reads) are
                // walked down their object chains (`WorldData::get_down`),
                // and one object of a seat under 8 that `who` is at war with
                // refuses the cell and sets the stride to 3 (`006e2569`), the
                // store skipped.
                if city.is_some_and(|c| self.cities.cities[c].no_heal)
                    && MOVE_49[..9].iter().any(|&(dx, dy)| {
                        let n = Cell::new(cell.x + dx, cell.y + dy);
                        (0..xs).contains(&n.x)
                            && (0..ys).contains(&n.y)
                            && self.enemy_object_in_cell(who, n)
                    })
                {
                    step = 3;
                    break 'cand;
                }
                // `circle_radius[3] < local_2c` — the **current** index, not
                // the loop's start: once a second candidate has improved on a
                // best beyond ring 3, the spiral strides by three. Comparing
                // `start` here (which is 0, 1 or exactly `radius[3]`) meant it
                // never engaged, and the extra cells were extra draws. The
                // stride set here is spent by the step at the **bottom** of
                // this iteration, not the next one's top (`docs/AI.md` §20);
                // that one cell is the fuzzed map's thirtieth candidate.
                if !scored_by_gather && best != 0 && !tower && idx > circle.radius[3] {
                    step = 3;
                }
                best = score;
                best_sp = sp;
                best_cand = Some(cand);
            }
            idx += step;
        }
        let Some(mut cand) = best_cand else {
            return false;
        };
        // **A well whose best patch is on the sea becomes a platform**
        // (`006e18f8`–`006e195f`): `best > 0` and the candidate's cell is
        // `WorldData::is_ocean`. The tail below then reads the platform's
        // own record (`ecx = [ebp+8]` at `006e25d9`).
        let (rec, bt, ident) = if oil && best > 0 && self.world.is_ocean(cand.cell()) {
            let platform = self
                .tables
                .build_types
                .iter()
                .position(|b| b.ident == Ident::OilPlatform)
                .unwrap_or(rec);
            (
                platform,
                self.tables.build_types[platform].clone(),
                Ident::OilPlatform,
            )
        } else {
            (rec, bt, ident)
        };

        // 4.5 The corner tile, the builder, the jitter.
        let corner = self.tile_corner(rec, cand);
        let radius = match city {
            Some(c) => self
                .city_radius(who, self.buildings[self.cities.cities[c].building].ty)
                .min(0x40),
            None => 0x1200,
        };
        let mut builder: Option<(usize, u8)> = None;
        if frame != 0 {
            let citizen = self
                .tables
                .tech_tree
                .types
                .iter()
                .position(|d| d.kind.is_unit());
            let mut best_d = i32::MAX;
            // **In object-number order** (`006e2650`–`006e27b6`): the loop
            // walks `objects->units[who][0..count]`, so a tie keeps the
            // lower `o`, never the earlier birth. A recycled number puts
            // the two apart — run820's Citizens `1/208` (uid 334) and
            // `1/186` (uid 346, born later into a freed slot) tie at 171
            // for the site on 4182, and the original sends `1/186`
            // (`docs/AI.md` §210).
            let mut order: Vec<usize> = (0..self.units.len())
                .filter(|&u| self.units[u].owner == who)
                .collect();
            order.sort_by_key(|&u| self.units[u].index);
            for u in order {
                let unit = &self.units[u];
                if !unit.alive() || !unit.on_map {
                    continue;
                }
                let is_citizen = citizen.is_some_and(|c| {
                    unit.ty
                        .and_then(|r| self.tables.unit_types[r].tree)
                        .is_some_and(|t| self.tables.tech_tree.is(t, c, false))
                });
                if !is_citizen {
                    continue;
                }
                let kind = self
                    .action_of(u)
                    .map_or(index::NONE, |i| unit.orders[i].index());
                if !matches!(kind, index::NONE | index::GATHER | index::BUILD_AT) {
                    continue;
                }
                if self.world.region_of(unit.pos.cell()) != areg {
                    continue;
                }
                // The distance in tiles, with the penalties in tiles of
                // radius (`docs/AI.md` §13 — the listing settles the scale).
                //
                // **From the corner tile, and each coordinate floored on its
                // own.** `006e28b2`–`006e28ec` reads the unit's own `x`/`y`,
                // converts each to a tile through `div_3_table` (a floor),
                // and subtracts it from `local_5c`/`local_70` — the corner
                // tile computed at `006e2656`, not the candidate's centre.
                // Taking the difference in world units and dividing once is
                // a different function wherever the two floors part, and
                // that is what run71's frame 4176 turns on: `1/11` and
                // `1/19` **tie at 27** under the original's arithmetic and
                // the earlier unit keeps the tie, where difference-then-
                // divide gave 28 against 25 and sent the wrong citizen.
                let tile = unit.pos.tile();
                let mut d = vector_dist(corner.x - tile.x, corner.y - tile.y);
                // **Both arms ask the action's `TargetOrder` its vslot
                // `+4` first** (`006e2939`, `je 006e2a4f`; `006e2a03`, `je
                // 006e2a49`), `TargetOrder::target_exists@0072ff10` (the
                // PE's every vtable with `get_target` at slot 0 holds it at
                // `+4`): the slot's live
                // bit and its `uid`, which a building index answers as
                // `alive` (`check_build`'s port, `orders::jobs`). Only a
                // standing target is read: a gatherer whose building is
                // gone takes no penalty, and a builder whose site is gone
                // is never asked the Wonder test. Run2042's 4183 (item
                // 5055, `docs/AI.md` §2.20): who=1's Citizen `1/3` holds a
                // `BUILD_AT` on the fallen Wonder site `1/2040`; the
                // original counts it at 18 + 40 and sends it to `1/2026`,
                // where this crate read the dead site's type, skipped it,
                // and sent `1/63` at 39 + 40.
                let target = self.action_of(u).and_then(|i| match unit.orders[i].body {
                    Body::Gather(g) => Some(g.building),
                    Body::Build(b) => Some(b),
                    _ => None,
                });
                let standing = target.filter(|&b| self.buildings.get(b).is_some_and(|x| x.alive));
                match kind {
                    index::GATHER => {
                        if let Some(b) = standing {
                            d += match gather_good(self.building_ident(b)) {
                                Some(0) => radius * 3 / 2,
                                Some(1) => radius / 2,
                                _ => radius / 3,
                            };
                        }
                    }
                    index::BUILD_AT => {
                        // `BuildData::is_wonder@00472320` (vslot `+0x2c`):
                        // the type range `0x20e..=0x21e`, the
                        // Forbidden City and the Red Fort with it (item 5065).
                        if standing.is_some_and(|b| {
                            self.buildings[b]
                                .ty
                                .is_some_and(|t| self.tables.build_types[t].wonder)
                        }) {
                            continue;
                        }
                        d += radius * 2;
                    }
                    _ => {}
                }
                if d < best_d {
                    best_d = d;
                    builder = Some((u, kind));
                }
            }
            if builder.is_none() {
                return false;
            }
        }
        let (ex, ey) = if ident != Ident::Woodcutter {
            (1, 1)
        } else {
            ((4 - bt.x_size).max(0), (4 - bt.y_size).max(0))
        };
        if !is_dock && (ex > 0 && ey > 0) {
            if ident != Ident::Woodcutter {
                let mut best_r = -1;
                // Both bounds are **inclusive** in the original
                // (`while (uVar11 <= uVar19)`, `while (local_1c <=
                // local_58)` at `006e2a78`), so `ex == ey == 1` is a
                // 2×2 of sub-positions and four draws, not one.
                for dx in 0..=ex {
                    for dy in 0..=ey {
                        let c = Pos::new(
                            ((corner.x + dx) * 2 + bt.x_size) * (UNITS_PER_TILE / 2),
                            ((corner.y + dy) * 2 + bt.y_size) * (UNITS_PER_TILE / 2),
                        );
                        if self.blocked_site(Some(who), rec, c, None)
                            == crate::cities::place::Blocked::Clear
                        {
                            self.mark(SITE_JITTER);
                            let r = self.rng.roll() % 100;
                            if r >= best_r {
                                best_r = r;
                                cand = c;
                            }
                        }
                    }
                }
                if best_r < 0 {
                    return false;
                }
            } else {
                // The compass ring `radius[ex]` around the corner: nine
                // entries for a one-tile margin (`ex == 1`); wider margins
                // need the full `move_x/move_y` table (`docs/AI.md` §13).
                let mut best_f = -1;
                let n = if ex >= 1 { 9 } else { 1 };
                for k in 0..n {
                    let c = Pos::new(
                        (bt.x_size + (MOVE_X[k] + corner.x) * 2) * (UNITS_PER_TILE / 2),
                        (bt.y_size + (MOVE_Y[k] + corner.y) * 2) * (UNITS_PER_TILE / 2),
                    );
                    // The same out-parameter again (`produce_building:988`):
                    // the ring's best sub-position is the one that would
                    // gather most, on a strict improvement.
                    let (block, f) = self.blocked_site_slots(Some(who), rec, c, None);
                    if block == crate::cities::place::Blocked::Clear && f > best_f {
                        best_f = f;
                        cand = c;
                    }
                }
                if best_f < 0 {
                    return false;
                }
            }
        }

        // 4.6 Creation: paid after frame 0, the site, the builder's order.
        if frame != 0 {
            let charges = self.building_price(who, rec);
            let available = self.economy.holdings[who as usize].available;
            // `pay_cost(who, −1, city, escrow, 0)` (`produce_building:1024`).
            cost::pay(
                &charges,
                &mut self.economy.ledgers[who as usize],
                &available,
                escrow,
            );
            self.economy_changed(who);
        }
        compares::place(
            self.tables.build_types[rec].tree.map_or(-1, |t| t as i32),
            cand.x,
            cand.y,
        );
        let o = self.init_build(who, rec, cand, false);
        if frame != 0 {
            if let Some((u, kind)) = builder {
                self.order_builder(who, u, kind, o);
            }
        } else {
            // `Leader::produce_building@006e1400` at frame 0 activates
            // `(0, param_2, 0)`: uncounted, so no `last_building_finished`
            // and no nation's free units (`docs/LEADERS.md` §19, §20.3).
            self.activate(o, false, false);
        }
        // The census, adjusted in place (report §4.6 lines 1114–1151), so
        // a second producer in the same step machine sees the tile and the
        // citizen as spent: the city's `filled` and `space[]`, then the
        // builder taken from the gatherers or the free peasants — run8's
        // frame 2 shows `gatherers 5 → 4` for exactly this farm.
        let w = who as usize;
        if let Some(c) = city {
            let leader = &mut self.ai.ai[w];
            if leader.city_ai.len() <= c {
                leader.city_ai.resize(c + 1, crate::ai::CityAi::default());
            }
            let ca = &mut leader.city_ai[c];
            ca.filled += 1;
            for n in 2..=best_sp.min(4) {
                let i = (n - 2) as usize;
                ca.space[i] = (ca.space[i] - 1).max(0);
            }
        }
        if frame != 0 {
            let leader = &mut self.ai.ai[w];
            let reg = areg.map(|r| r as usize);
            let gatherer = builder.is_some_and(|(_, k)| k == index::GATHER);
            if gatherer {
                leader.census.gatherers -= 1;
                if let Some(c) = city {
                    let g = &mut leader.city_ai[c].gatherers;
                    *g = g.wrapping_sub(1);
                }
                if let Some(r) = reg
                    && let Some(v) = leader.census.reg_gatherers.get_mut(r)
                {
                    *v -= 1;
                }
            } else {
                leader.census.free_peasants -= 1;
                if let Some(c) = city {
                    let f = &mut leader.city_ai[c].free;
                    *f = f.wrapping_sub(1);
                }
                if let Some(r) = reg
                    && let Some(v) = leader.census.reg_free_peasants.get_mut(r)
                {
                    *v -= 1;
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests;
