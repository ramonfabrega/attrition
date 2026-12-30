//! Standing a `sim::Sim` up from a start-of-game dump, and stepping it.

use super::*;

/// What a `(who, o)` unit in the log is in the simulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitLink {
    pub who: i64,
    pub o: i64,
    /// The simulation's unit index.
    pub unit: usize,
    /// The unit record, if the `GUY` type named one.
    pub kind: Option<usize>,
}

/// The simulation plus the maps back into the log's ids.
#[derive(Clone, Debug)]
pub struct Built {
    /// Single-write lab intervention; ordinary replay leaves this unset.
    pub gaia_reseat_skip: Option<ReseatSkip>,
    /// Lab-only overwrite observation; disabled in ordinary replay.
    pub correction_audit: Option<CorrectionAudit>,
    pub sim: Sim,
    pub units: Vec<UnitLink>,
    /// The pre-placed buildings: simulation handle → the log's object number.
    pub builds: Vec<(usize, i64)>,
    /// The dump's region numbers → the sim's region ids, when the dump
    /// carried the map (`WORLD ≥ 5`); empty on the flat world.
    pub region_map: Vec<(i64, u16)>,
    /// Anything that could not be carried over, and why.
    pub notes: Vec<String>,
    /// The sync stream's word at the end of each engine frame the dump (or
    /// a sibling) traced — [`Built::tick`] installs them.
    pub frame_seeds: Vec<(i64, u32)>,
    /// Per traced frame ticked so far: the sim's draw count and the
    /// original's.
    pub rng_frames: Vec<(i64, Option<u32>, Option<u32>)>,
    /// Every unit's guys at the end of each traced frame, from the dump or
    /// a sibling (`Initial::frame_guys`) — [`Built::tick`] installs them
    /// beside the word, so the clocks are the original's where the stream
    /// is.
    pub frame_guys: crate::gamelog::FrameGuys,
    /// Per frame ticked, the simulation's own draws as a sequence of site
    /// labels — [`mark_sites`] over the frame's marks, taken **before** the
    /// word is installed. Filled only while [`sim::Sim::trace_phases`] is
    /// on, which is what makes a whole run comparable against
    /// [`crate::trace::Trace::labels`] frame for frame rather than one
    /// hand-seeded frame at a time.
    pub frame_sites: Vec<(i64, Vec<String>)>,
    /// The `TypeIndex` of every loaded id, in `Loaded::type_index` order —
    /// what the dump writes as a queue entry's `type`. Carried here so the
    /// per-frame comparison can read the production queue without the
    /// whole [`Loaded`] (`docs/PRODUCTION.md`, "The queue record").
    pub type_index: Vec<i32>,
    /// Each unit type's name, by this crate's type index (parked 1846: a
    /// brief that named a unit by `RON_DEBUG_UNIT`'s `TY` — the record —
    /// read it as another type; the print names both now).
    pub unit_type_names: Vec<String>,
    /// Each simulation unit type's own id, so a queue entry holding a unit
    /// can be turned into a `TypeIndex` through `type_index` above.
    pub unit_tree: Vec<usize>,
    /// **A chat script this walk stages itself** (item 3733, the first
    /// melee): [`Built::tick`] runs [`crate::golden::Script::stage`] at
    /// each frame's head, as the golden walk does by hand, so a pair-shaped
    /// walk or widening of a staged lobby stages it with no argument of
    /// its own. Installed by [`build_sim`] inside [`with_staged_script`];
    /// `None` on every other walk.
    pub staged: Option<Staging>,
}

impl Built {
    /// A bare simulation with no log behind it: every map back into a
    /// dump empty, no staged script. What a test that pumps orders into a
    /// hand-built fixture stands its [`crate::input::Stream`] on (items
    /// 5326 and 5329).
    pub fn bare(sim: Sim) -> Self {
        Built {
            gaia_reseat_skip: None,
            correction_audit: None,
            sim,
            units: vec![],
            builds: vec![],
            region_map: vec![],
            notes: vec![],
            frame_seeds: vec![],
            rng_frames: vec![],
            frame_guys: Default::default(),
            frame_sites: vec![],
            type_index: vec![],
            unit_type_names: Vec::new(),
            unit_tree: vec![],
            staged: None,
        }
    }
}

/// [`Built::staged`]: the script, the tables its `add` lines read, and what
/// it has done so far.
#[derive(Clone, Debug)]
pub struct Staging {
    pub script: crate::golden::Script,
    pub loaded: std::sync::Arc<Loaded>,
    pub applied: crate::golden::Applied,
}

thread_local! {
    static STAGED_SCRIPT: std::cell::RefCell<Option<crate::golden::Script>> =
        const { std::cell::RefCell::new(None) };
}

/// Whether [`with_staged_script`] has a script waiting on this thread: a
/// staged walk takes no shared prefix (item 3981), since a prefix put by an
/// unstaged walk of the same start carries no [`Built::staged`].
#[cfg(test)]
pub(crate) fn script_staged() -> bool {
    STAGED_SCRIPT.with(|s| s.borrow().is_some())
}

/// The script waiting on this thread, word for word: a staged walk's inputs.
#[cfg(test)]
pub(crate) fn staged_words() -> String {
    STAGED_SCRIPT.with(|s| format!("{:?}", s.borrow()))
}

/// Run `f` with `script` handed to every [`build_sim`] on this thread
/// (item 3733): the walk and the widening stand their own simulation up,
/// and this is how a staged lobby reaches it without a parameter.
#[cfg(test)]
pub(crate) fn with_staged_script<R>(script: crate::golden::Script, f: impl FnOnce() -> R) -> R {
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            STAGED_SCRIPT.with(|s| *s.borrow_mut() = None);
        }
    }
    STAGED_SCRIPT.with(|s| *s.borrow_mut() = Some(script));
    let _clear = Clear;
    f()
}

/// A sim guy from a dump's `GUY` record, when the record carries the
/// clock.
pub(crate) fn guy_of(g: &crate::gamelog::Guy) -> Option<sim::units::anim::Guy> {
    if !g.has_clock() {
        return None;
    }
    Some(sim::units::anim::Guy {
        cur_time: g.cur_time? as u32,
        end_time: match g.end_time? {
            0 => 0,
            e => e as u32,
        },
        last_time: g.last_time.unwrap_or(-1) as i32,
        anim: g.cur_anim? as i8,
        gpiece: g.gpiece.unwrap_or(-1) as i32,
        // The piece `init_real` read `guy_flags & 8` off: the dumped one,
        // which is the answer the derivation gave before the field existed.
        flag_piece: g.gpiece.unwrap_or(-1) as i32,
        stopped: g.stopped.unwrap_or(1) != 0,
        // `GuyData +0x9e` and `+0xa0`, the attack a guy owes and the one
        // queued behind it (`docs/ANIM.md` §6.2). **No `GUY` record
        // prints either**, at any detail level, so a capture that opens
        // mid-fight starts them at zero and may miss one deferred swing.
        pending_attack: 0,
        queued_attack: 0,
        // `GuyData +0x8e`/`+0x9f`, what the figure last swung at. The
        // record prints it, but a stand-up has no slot map yet to turn
        // `(ox, whom)` into an object. Every capture on disk stands up
        // before its first strike, so the dump reads −1 here too
        // (item 530).
        aim: None,
        // A crew guy's own body is derived, not read: `Sim::seat_guys`
        // installs it from the piece's track offset once the whole unit
        // is in.
        follow: None,
        parked: None,
        own_angle: None,
        // A trackless crew figure's own speeds (items 5469 and 5488) are
        // read as guy 0's: a stand-up whose crew figure prints another
        // `last_speed` or `avg_speed` starts it on guy 0's.
        own_speed: None,
        // A pivot figure's turret (`GuyData +0x20`/`+0x30`/`+0x96`) is
        // printed at `GUYS=4` only. Every capture that stands one up
        // stands it up before its first attack. That is `Guy::clear`'s
        // zero only where every node rests at zero: `init_real` bears a
        // wrapped arc at half a turn (`Sim::init_guys`; run1165's packet
        // reads its Battleship at `[0, 0, 180°, 0]`). SEAM: a seated ship
        // with a wrapped row starts at zero here.
        turret: sim::units::anim::Turret::ZERO,
        last: None,
        // The heights are the ground's: a stand-up holds none (item 4660).
        z_held: None,
        last_z_held: None,
    })
}

/// How many player slots the log's leaders occupy: the `who`s below eight.
/// The original keeps eight slots and uses 8 and 9 for the two non-player
/// leaders (`LEADERDATA who 8`, `who 9` in every dump).
pub fn player_count(init: &Initial) -> usize {
    init.leaders
        .iter()
        .filter(|l| (0..8).contains(&l.who))
        .map(|l| l.who as usize + 1)
        .max()
        .unwrap_or(0)
}

pub(crate) fn pos_of(p: LogPos) -> Pos {
    Pos::new(p.x as i32, p.y as i32)
}

/// Stands a simulation up from the initial dump.
///
/// The world is `xs × ys` cells from `WORLD`; every unit the dump lists for
/// a player slot becomes one simulation unit at its object position, typed
/// by its first `GUY`'s `type` (a `TypeIndex`; `0x32` is the Citizen), with
/// its squad size the number of `GUY`s and its health the type's `HITS`.
/// Each player's tribe comes from `LEADERDATA`. The city each player starts
/// with is placed by type at the `CITIES` position when the placement rules
/// allow it, and as an untyped building otherwise — with a note.
/// **The `PLAYER` row `LeaderData::get_team@006ec040:17`-`:21` reads for
/// `who`** (item 5489, 5454a): of the eight rows, the first that names
/// `who` with `flags & 1` set and `flags & 0x50` clear, else the last that
/// names it with `flags & 1`, else row 0.
pub(crate) fn team_row<'a, 'b>(
    rows: &'a [Vec<(&'b str, &'b str)>],
    who: i64,
) -> Option<&'a Vec<(&'b str, &'b str)>> {
    let flags = |p: &Vec<(&str, &str)>| player_int(p, "flags").unwrap_or(0);
    let named = || {
        rows.iter()
            .take(8)
            .filter(|p| player_int(p, "who") == Some(who) && flags(p) & 1 != 0)
    };
    named()
        .find(|p| flags(p) & 0x50 == 0)
        .or_else(|| named().next_back())
        .or(rows.first())
}

/// A `PLAYER` row's integer field.
fn player_int(p: &[(&str, &str)], key: &str) -> Option<i64> {
    p.iter()
        .find(|(k, _)| *k == key)
        .and_then(|(_, v)| v.trim().parse().ok())
}

/// Each seat's lobby team into the one field that holds it
/// ([`sim::Sim::set_team`]), off the row [`team_row`] picks. A builder that
/// leaves it out opens every seat as a defender under `GAME_RULES` 8, the
/// team being 0 (item 5405).
pub(crate) fn set_teams(sim: &mut Sim, rows: &[Vec<(&str, &str)>], players: usize) {
    for who in 0..players {
        let Some(p) = team_row(rows, who as i64) else {
            continue;
        };
        sim.setup().set_team(
            who as sim::Player,
            player_int(p, "flags").unwrap_or(0) as u32,
            player_int(p, "team").unwrap_or(8) as i32,
        );
    }
}

/// The lobby, from the dump's `GAMEINFO` block — every `GameInfo` option
/// field is logged under its own upper-case name (`docs/AI.md` §12.1). A
/// field the block lacks keeps the run7 default.
pub fn lobby_of(game_info: &[(&str, &str)], loaded: &crate::load::Loaded) -> sim::ai::Lobby {
    let mut l = sim::ai::Lobby::default();
    let int = |key: &str| -> Option<i32> {
        game_info
            .iter()
            .find(|(k, _)| *k == key)
            .and_then(|(_, v)| v.trim().parse().ok())
    };
    if let Some(v) = int("TEAM_STYLE") {
        l.team_style = v;
    }
    // `GameInfo.seed`, the lobby's own (item 4347): not `world->seed`.
    l.seed = int("(int)seed");
    if let Some(v) = int("MAP_STYLE") {
        l.map_style = v;
        if let Some(name) = usize::try_from(v)
            .ok()
            .and_then(|i| loaded.map_styles.get(i))
        {
            l.map_style_name = name.clone();
        }
    }
    if let Some(v) = int("DIFFICULTY") {
        l.difficulty = v;
    }
    if let Some(v) = int("STARTING_TOWN") {
        l.starting_town = v;
    }
    if let Some(v) = int("STARTING_RESOURCES") {
        l.starting_resources = v;
        // The row's `lo`/`hi` (`Game::init_starting_resources`); a setting
        // past the table keeps the Standard row.
        if let Some(&row) = usize::try_from(v)
            .ok()
            .and_then(|i| loaded.starting_resources.get(i))
        {
            l.starting_resources_row = row;
        }
    }
    if let Some(v) = int("STARTING_RESOURCES2") {
        l.starting_resources2 = v;
    }
    if let Some(v) = int("STARTING_TECHNOLOGY") {
        l.starting_technology = v;
    }
    if let Some(v) = int("STARTING_TECHNOLOGY2") {
        l.starting_technology2 = v;
    }
    if let Some(v) = int("ENDING_TECHNOLOGY") {
        l.ending_technology = v;
    }
    if let Some(v) = int("GAME_RULES") {
        l.game_rules = v;
    }
    if let Some(v) = int("TECH_COST") {
        l.tech_cost = v;
    }
    if let Some(v) = int("RUSH_RULES") {
        l.rush_rules = v;
        if let Some(&m) = usize::try_from(v)
            .ok()
            .and_then(|i| loaded.rush_minutes.get(i))
        {
            l.rush_minutes = m;
        }
    }
    if let Some(v) = int("ELIMINATION") {
        l.elimination = v;
    }
    if let Some(v) = int("VICTORY") {
        l.victory = v;
    }
    if let Some(&v) = int("WONDERWIN")
        .and_then(|v| usize::try_from(v).ok())
        .and_then(|i| loaded.wonder_wins.get(i))
    {
        l.wonder_win_points = v;
    }
    if let Some(&v) = int("POPWIN")
        .and_then(|v| usize::try_from(v).ok())
        .and_then(|i| loaded.pop_wins.get(i))
    {
        l.pop_win_percent = v;
    }
    // The entry a setting names in one of rules.xml's categories.
    let entry = |key: &str, rows: &[i32]| -> Option<i32> {
        let i = usize::try_from(int(key)?).ok()?;
        rows.get(i).copied()
    };
    // A setting past the table keeps the default, the largest (item 5727).
    if let Some(v) = entry("POP_LIMIT", &loaded.pop_limits) {
        l.pop_limit = v;
    }
    l.score_goal = entry("SCORE_GOAL", &loaded.scores);
    l.income_goal = entry("ECONWIN", &loaded.econ_wins);
    l.chairs = entry("CHAIRS", &loaded.chairs);
    // Entry 8 and past are the custom scenario's, whose row the arm never
    // reads (item 5485).
    let rows = loaded.time_limits.len();
    let rows = rows.min(sim::leaders::endgame::CUSTOM_TIME_LIMIT);
    l.time_limit = entry("TIME_LIMIT", &loaded.time_limits[..rows]);
    if let Some(v) = int("REVEAL_MAP") {
        l.reveal_map = v;
    }
    if let Some(v) = int("flags") {
        l.no_nation_powers = v & 4 != 0;
    }
    // `CANNON_TIMES` indexes the `cannontimes` rows; `Leader::init` seeds
    // each leader's `cannon_time` with the row's `DATA` (`docs/LEADERS.md`
    // §16.2). A setting past the table keeps the default 0.
    if let Some(&v) = int("CANNON_TIMES")
        .and_then(|v| usize::try_from(v).ok())
        .and_then(|i| loaded.cannon_times.get(i))
    {
        l.cannon_time = v;
    }
    l
}

/// The sim's world from a dump's `WORLD` block — the fields of the block,
/// and the `master_land_heights` table when the dump carries one. Returns
/// the world and the dump-region → sim-region map. A start-of-game block
/// or any `DUMP_ALL` frame block will do: what it holds is the map as it
/// stood at that block.
pub fn world_from(
    fields: &[(&str, &str)],
    heights: &[i64],
    notes: &mut Vec<String>,
) -> (World, Vec<(i64, u16)>) {
    let get = |k: &str| -> Option<i64> {
        fields
            .iter()
            .find(|(key, _)| *key == k)
            .and_then(|(_, v)| v.trim().parse().ok())
    };
    let xs = get("xs").unwrap_or(60).max(1) as i32;
    let ys = get("ys").unwrap_or(60).max(1) as i32;
    // The dump carries no terrain at level 0 (`docs/DATALAYER.md`, "what is
    // not established"), so the harness's map is **one land region covering
    // every cell** — flat, unblocked, no water. That assumption was implicit
    // before and cost something: a cell in no region is `Blocked::Ruins` to
    // `blocked_tcoord`, so every `place_building` was refused and every
    // building came out untyped and city-less.
    let mut world = World::new(xs, ys);
    let cells = crate::gamelog::world_cells(fields);
    let mut region_map: Vec<(i64, u16)> = Vec::new();
    if cells.len() == (xs as usize) * (ys as usize) {
        // A `WORLD ≥ 5` start dump: the map's own cells — region, the
        // coastal `region2`, the site value, the goods bits, the owners
        // (`docs/ORACLE.md`, "The map is a dump too"). The dump's region
        // numbers are the original's — land `< 0x40`, sea `≥ 0x40`, the
        // boundary `Region::is_coast` and `Regions::set_coastals` test
        // (`docs/TRANSPORT.md` §9; run20's one ocean is 65) — and each
        // distinct one becomes a sim region.
        let mut region_of = |n: i64, world: &mut World| -> Option<u16> {
            if n < 0 {
                return None;
            }
            if let Some((_, r)) = region_map.iter().find(|(d, _)| *d == n) {
                return Some(*r);
            }
            let terrain = if n < 0x40 {
                sim::world::Terrain::Land
            } else {
                sim::world::Terrain::Sea
            };
            let r = world.add_region(terrain);
            // The original's own number, which `Sim::land_size` ranges
            // over (item 3575).
            world.set_region_number(r, n as u16);
            region_map.push((n, r));
            Some(r)
        };
        // `CellData.land` is the original's `land_key[]` index and the dump
        // prints the name. The table is a static in the executable —
        // `dynamic_initializer_for_'land_key'@004058a0`: `BASELAND`,
        // `SANDY`, `OCEAN`, `NONE`, in that order — and the census's water
        // test is `land == 1 || land == 2` (shallows or ocean). Until run20
        // the harness numbered the names in order of first appearance,
        // which agreed with the table only because run9's first cell is
        // BASELAND; on the islands map the first cell is OCEAN, every land
        // cell became "water" to the sweep, and the home region's
        // `reg_land` came out 0 against the original's 45.
        const LAND_KEY: [&str; 4] = ["BASELAND", "SANDY", "OCEAN", "NONE"];
        let mut land_names: Vec<&str> = LAND_KEY.to_vec();
        for (i, c) in cells.iter().enumerate() {
            let cell = sim::world::Cell::new((i % xs as usize) as i32, (i / xs as usize) as i32);
            if let Some(r) = region_of(c.region, &mut world) {
                world.set_region(cell, r);
            }
            let region2 = region_of(c.region2, &mut world);
            let land = match land_names.iter().position(|n| *n == c.land) {
                Some(i) => i,
                None => {
                    land_names.push(c.land);
                    land_names.len() - 1
                }
            } as i8;
            let owner = |w: i64| -> sim::world::Owner {
                match w {
                    -2 => sim::world::Owner::Ambiguous,
                    w if (0..=255).contains(&w) => sim::world::Owner::Player(w as sim::Player),
                    _ => sim::world::Owner::None,
                }
            };
            world.set_owner(cell, owner(c.who), owner(c.who2));
            world.set_cell_data(
                cell,
                sim::world::CellData {
                    flags: c.flags as u16,
                    land,
                    land_sub: c.land_sub as u8,
                    region2,
                    val: c.val as u8,
                    goods: c.goods as u8,
                    blocked: c.blocked as u8,
                    solid: c.solid as i8,
                    bad: c.bad as u8,
                    down: c.down as i16,
                    down_who: c.down_who as i16,
                },
            );
        }
        // The per-tile masks — forest, mountain, river, ocean, the city
        // radii and the footprints — `tile_xs × tile_ys` row-major.
        let tiles = crate::gamelog::world_tiles(fields);
        let tw = (xs * sim::world::TILES_PER_CELL) as usize;
        let th = (ys * sim::world::TILES_PER_CELL) as usize;
        let tiles_loaded = tiles.len() == tw * th;
        if tiles_loaded {
            for (i, m) in tiles.iter().enumerate() {
                let t = Pos::new((i % tw) as i32, (i / tw) as i32);
                world.set_tile_mask(t, *m);
            }
        }
        // The heights — `TerrainOut::find_tcoord_z@008544a0` per tile:
        // `(int)((h[ty+1][tx] + h[ty][tx+1]) × 0.5)` on the corner grid of
        // `4·xs + 1` columns, 0 where the tile's surface bits are ocean
        // (`mask & 0x30 == 0x20`). The mean of two exact millionths,
        // truncated toward zero, is the float's truncation exactly.
        // The fog grid — `seen2`, what `was_seen` reads — when the block
        // carries it (`WORLD ≥ 6`, or any `DUMP_ALL`). A start-of-game
        // snapshot: the simulation does not advance it.
        let fog = crate::gamelog::world_fog(fields);
        let fog_loaded = !fog.is_empty() && world.set_fog(fog);
        if fog_loaded {
            notes.push("fog: seen2 loaded from the WORLD dump".to_string());
        }
        let hw = tw + 1;
        // The **corner** grid goes into the world whole, and every tile's
        // height is derived from it: a building re-terraforms it when it is
        // placed (`sim::world::terrain`), so this is no longer a table the loader
        // pins once and nothing writes.
        let heights_loaded = tiles_loaded
            && heights.len() == hw * (th + 1)
            && world.set_corner_grid(heights.to_vec());
        notes.push(format!(
            "world: {} cells from the WORLD dump, {} regions, land kinds {:?}, {} tile masks{}, {}",
            cells.len(),
            region_map.len(),
            land_names,
            tiles.len(),
            if tiles_loaded {
                ""
            } else {
                " (not applied: count differs)"
            },
            if heights_loaded {
                "heights pinned per tile"
            } else if heights.is_empty() {
                "no height table (flat)"
            } else {
                "height table not applied: size differs"
            }
        ));
    } else {
        // The dump carries no cells (`WORLD < 3`), so the harness's map is
        // **one land region covering every cell** — flat, unblocked, no
        // water. That assumption was implicit before and cost something: a
        // cell in no region is `Blocked::Ruins` to `blocked_tcoord`, so
        // every `place_building` was refused and every building came out
        // untyped and city-less.
        let land = world.add_region(sim::world::Terrain::Land);
        for y in 0..ys {
            for x in 0..xs {
                world.set_region(sim::world::Cell::new(x, y), land);
            }
        }
    }
    // `world+0x34`, the style's sea class, printed with the WORLD scalars
    // at every level (`sea_map 1` on run9's Great Lakes, 4 on run20's
    // islands). Not derivable from the cells: `World::sea_map`.
    world.set_sea_map(get("sea_map").unwrap_or(0) as i32);
    // `world+0x38..+0x4c`, the style's six territory limits, printed with
    // the same scalars (item 3963): `Map::make` copies them, and
    // `compute_reg_territory` reads the player triple on a region whose
    // flags carry bit 4 and the colonized one elsewhere. A block that
    // prints none of the six leaves the world on the rules' triple.
    let six = [
        "player_territory_limit",
        "player_territory_limit_civic",
        "player_territory_limit_city",
        "colonized_territory_limit",
        "colonized_territory_limit_civic",
        "colonized_territory_limit_city",
    ]
    .map(|k| get(k).map(|v| v as i32));
    if let [Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)] = six {
        world.set_territory_limits(sim::world::TerritoryLimits {
            player: [a, b, c],
            colonized: [d, e, f],
        });
    }
    (world, region_map)
}

/// One `DUMP_ALL` frame block, stood up as a simulation.
pub struct AtFrame {
    pub sim: Sim,
    /// The buildings that were created: simulation handle → the log's
    /// object number.
    pub builds: Vec<(usize, i64)>,
    pub notes: Vec<String>,
}

impl AtFrame {
    /// The handle of the building the log calls `who`/`o`.
    pub fn build(&self, who: i64, o: i64) -> Option<usize> {
        self.builds
            .iter()
            .find(|(b, n)| *n == o && i64::from(self.sim.buildings[*b].owner) == who)
            .map(|(b, _)| *b)
    }
}

/// The state at the **end of sim-frame `frame − 1`**, from a windowed
/// `DUMP_ALL` capture: the map exactly as the block prints it — cells,
/// tile masks, fog and `master_land_heights` — with every dumped building
/// stood up on it, typed and active.
///
/// [`build_sim`] is the start-of-game path and cannot be this: it infers a
/// building's type from its object number (`start_of_game`), which only
/// holds for the setup's own list. A frame block carries `orig_type` on
/// every record, so a mid-game state needs no inference at all.
///
/// What it is for is a mechanic whose input is the world and whose output
/// is the world — the road plan is the first (`docs/ROADS.md` §7). It is
/// deliberately **not** a whole game: units, orders, the economy and the
/// leaders are not restored, so nothing here can be ticked. Building the
/// objects moves the map (a footprint is reserved, a city masks its radius
/// and re-syncs the borders), so the world is put back to the dump's
/// afterwards and the dump is what the mechanic then reads.
pub fn sim_at_frame(loaded: &Loaded, log: &Log, frame: i64, tuning: Tuning) -> Option<AtFrame> {
    let mut notes = Vec::new();
    let (_, body) = log.dumps().into_iter().find(|(n, _)| *n == frame)?;
    let w = body.kid("WORLD")?;
    let heights = log.frame_heights(frame);
    if heights.is_empty() {
        notes.push("no master_land_heights in this block: the map is flat".to_string());
    }
    let (world, region_map) = world_from(&w.fields().to_vec(), &heights, &mut notes);
    let (_, builds, leaders) = crate::gamelog::records(body, false);
    let players = builds
        .iter()
        .map(|b| b.who)
        .chain(leaders.iter().map(|l| l.who))
        .filter(|w| (0..8).contains(w))
        .max()
        .map_or(1, |m| m as usize + 1);
    let mut sim = loaded.sim(tuning, world.clone(), players);
    for l in &leaders {
        if (0..players as i64).contains(&l.who) {
            sim.cities.nation[l.who as usize].human = l.leader_flags & 4 != 0;
        }
    }

    // Cities first: a building joins its city at placement, so the centre
    // has to be standing before its members are.
    let mut out: Vec<(usize, i64)> = Vec::new();
    let place = |sim: &mut Sim, b: &crate::gamelog::BuildDump, notes: &mut Vec<String>| {
        let Some(ty) = b
            .orig_type
            .and_then(|t| loaded.build_of_type_index(t as i32))
        else {
            notes.push(format!(
                "build {}/{}: orig_type {:?} is not a build type — skipped",
                b.who, b.o, b.orig_type
            ));
            return None;
        };
        let h = sim
            .setup()
            .init_build(b.who as sim::Player, ty, pos_of(b.pos), false);
        sim.buildings[h].index = b.o as i16;
        sim.setup().activate(h, false, false);
        Some((h, b.o))
    };
    let city_of = |b: &crate::gamelog::BuildDump| {
        b.orig_type
            .and_then(|t| loaded.build_of_type_index(t as i32))
            .is_some_and(|ty| sim::cities::build::is_city(&loaded.build_types, ty))
    };
    for b in builds
        .iter()
        .filter(|b| (0..players as i64).contains(&b.who))
    {
        if city_of(b)
            && let Some(p) = place(&mut sim, b, &mut notes)
        {
            out.push(p);
        }
    }
    for b in builds
        .iter()
        .filter(|b| (0..players as i64).contains(&b.who))
    {
        if !city_of(b)
            && let Some(p) = place(&mut sim, b, &mut notes)
        {
            out.push(p);
        }
    }

    // Standing the objects up wrote to the map — the footprints' `PLACED`,
    // `mask_city`'s radius, `sync_territory`'s owners. The dump's map is
    // the one the mechanic under test read, so it goes back.
    sim.world = world;
    notes.push(format!(
        "frame {frame}: {} buildings, {} cities, {} regions mapped",
        out.len(),
        sim.cities.cities.iter().filter(|c| c.alive).count(),
        region_map.len()
    ));
    Some(AtFrame {
        sim,
        builds: out,
        notes,
    })
}

/// **The install's takes** (`docs/START.md` §7): what `build_sim` stands
/// in a `Sim` from the install alone, never from a dump — which types take
/// gaia's three-piece rule, the gaia types' and every unit piece's slot
/// lists and skeletons, the craft table, the crew track offsets, the
/// arrow-release frames and the pivot restrictions. Lobby-independent, so
/// the built start ([`crate::diff::built_from_lobby`]) takes them exactly
/// as the installed one does.
pub(crate) fn install_art(sim: &mut Sim, loaded: &Loaded, notes: &mut Vec<String>) {
    for t in 0x192..0x19e {
        if let Some(k) = loaded.unit_of_type_index(t) {
            sim.roster.art.gaia_types.insert(k);
        }
    }
    // And the gaia types' whole slot lists, from the install rather than
    // the dump — which is what gives a bird a length at all
    // (`crate::artdata`, `docs/SYNC.md` §3.9).
    sim.roster.art.set_gaia_lengths(loaded.gaia_lengths.clone());
    // And which variant's piece each gaia figure plays, so a built start's
    // herds carry the piece a dump would print (item 4208).
    sim.roster.art.gaia_variants = loaded.gaia_variants.clone();
    if !loaded.gaia_lengths.is_empty() {
        notes.push(format!(
            "anim: {} (type, variant, slot) gaia lengths from the install",
            loaded.gaia_lengths.len()
        ));
    }
    // And every player unit piece's whole slot list, from the same three
    // files — which is what stops an idle variant nothing has played from
    // being handed the default's length (`docs/ANIM.md` §3.2).
    sim.roster
        .art
        .set_piece_lengths(loaded.piece_lengths.clone());
    sim.roster
        .art
        .casualty_attachments
        .clone_from(&loaded.casualty_attachments);
    sim.roster.art.piece_skeletons = loaded.piece_skeletons.clone();
    sim.roster.art.piece_scorches = loaded.piece_scorches.clone();
    if !loaded.piece_lengths.is_empty() {
        notes.push(format!(
            "anim: {} unit pieces' slot lists from the install",
            loaded.piece_lengths.len()
        ));
    }
    // The craft table — `craftrules.xml`'s own rows, which is what tells a
    // cast how long it takes (`docs/ORDERS.md` §6.9). Without it every
    // `JOB_TIME` reads 0 and the fishing boat's deploy would land on the
    // frame it is queued instead of forty frames later.
    sim.orders.spells = loaded.spells.clone();
    if !loaded.spells.is_empty() {
        notes.push(format!(
            "crafts: {} rows from the install",
            loaded.spells.len()
        ));
    }
    // And every piece's crew-follow offset, from the same file — which is
    // what gives a scout's dog a body of its own instead of the man's
    // (`docs/MOVEMENT.md`, "The follower's destination").
    sim.roster.art.tracks = loaded.piece_tracks.clone();
    // And every piece's arrow-release frames, from the same file. This is
    // when a unit's shot comes into existence (`docs/COMBAT.md` §9.0) —
    // gameplay data the original's own simulation reads, resolved to
    // integer frames at load.
    sim.roster.art.releases = loaded.piece_releases.clone();
    sim.roster.art.plane_releases = loaded.plane_releases.clone();
    // And which types aim a pivot rather than turn to shoot
    // (`docs/COMBAT.md` §52).
    sim.roster.art.pivots = loaded.pivot_restrictions.clone();
    // And the missiles' `fire_proj` (item 4175).
    sim.roster.art.fire_proj = loaded.instant_hits.clone();
}

pub fn build_sim(loaded: &Loaded, init: &Initial, tuning: Tuning) -> Built {
    let mut notes = Vec::new();
    let get = |k: &str| -> Option<i64> {
        init.world
            .iter()
            .find(|(key, _)| *key == k)
            .and_then(|(_, v)| v.trim().parse().ok())
    };
    let players = player_count(init).max(1);
    let (mut world, region_map) = world_from(&init.world, &init.heights, &mut notes);
    // `Region.flags`, from the dump's own `REGIONS` block, through the same
    // map the cells were numbered by. Bit 8 is the resource-region flag —
    // the gate on `Region::go_here`'s "free to settle" and so on the AI
    // sending a scout to another island at all (`docs/TRANSPORT.md` §7,
    // §9.4). Only an `InitialDump` carries the block; without it every
    // region's flags stay 0 and `go_here` answers as it did before.
    let mut flagged = 0;
    for rec in &init.regions {
        if let Some(&(_, sim_r)) = region_map.iter().find(|(d, _)| *d == rec.region) {
            world.set_region_flags(sim_r, rec.flags as i32);
            flagged += 1;
        }
    }
    if flagged > 0 {
        notes.push(format!("regions: {flagged} carry the dump's own flags"));
    }
    // The dump's site values are the map **after** `City::init` wore them
    // down round every city it stands on (`City::fix_world_vals`,
    // `docs/AI.md` §67). Standing those cities up below runs the same
    // `init_city` and would wear them twice, so the values are kept here
    // and written back once every building stands.
    let vals: Vec<(sim::world::Cell, u8)> = (0..world.height())
        .flat_map(|y| (0..world.width()).map(move |x| sim::world::Cell::new(x, y)))
        .map(|c| (c, world.cell_data(c).val))
        .collect();
    let mut sim = loaded.sim(tuning, world, players);
    // The harness is where the per-phase fold is wanted: it is what the
    // sim's own draws are lined up against the trace's sites with
    // (`docs/SYNC.md` §4.2). Everything else leaves it off.
    sim.trace.trace_phases = true;
    sim.ai.lobby = lobby_of(&init.game_info, loaded);
    // `info.flags & 4` is asked of two layers — the AI's host function
    // `get_is_no_nation_powers` reads the lobby, `has_tribe_bonus` reads the
    // tech tree's `Setup` — and it is one bit, so they are kept the same.
    sim.setup().sync_setup_from_lobby();
    set_teams(&mut sim, &init.players, players);
    // The map seed, which picks a gaia guy's piece (`docs/ANIM.md` §3).
    sim.game_seed = get("seed").unwrap_or(0) as i32;
    // The animation art: the lengths a `DUMP_ALL` dump (or a sibling)
    // showed, and which types take gaia's three-piece rule.
    for &(p, a, e) in &init.anim_lengths {
        sim.roster.art.lengths.insert((p as i32, a as i8), e as u32);
    }
    if !init.anim_lengths.is_empty() {
        notes.push(format!(
            "anim: {} (piece, slot) lengths from the dump",
            init.anim_lengths.len()
        ));
    }
    install_art(&mut sim, loaded, &mut notes);
    // The generator's placed mountains, each laid out from its template
    // (`docs/AI.md` §60): what a mine's reach and its gather list are
    // measured on. A capture with neither a `DUMP_ALL` head nor such a
    // sibling keeps the stand-in range.
    if !init.mountains.is_empty() && !loaded.mountain_templates.is_empty() {
        let placed: Vec<(sim::world::Cell, usize)> = init
            .mountains
            .iter()
            .map(|m| {
                (
                    sim::world::Cell::new(m.x as i32, m.y as i32),
                    usize::try_from(m.t).unwrap_or(usize::MAX),
                )
            })
            .collect();
        sim.setup()
            .place_mountains(&placed, &loaded.mountain_templates);
        notes.push(format!(
            "mountains: {} placed ranges, {} solid cells, from the templates",
            placed.len(),
            sim.terrain
                .mountains
                .iter()
                .map(|m| m.solid.len())
                .sum::<usize>()
        ));
    }
    // **And a Southwest Mesa game's cliffs** (item 3943; parked 3942b): no
    // dump prints `cliff_mining_data`, so the generator's own chain to
    // `Cliffs::init` (`crate::mapgen::mesa`, checked phase by phase on
    // run1493, `docs/MAPGEN.md` §18.3) runs at the lobby's seed and its
    // mining lists are laid by queue index — what a Mine's cliff arm
    // (`sim::economy::cliff_mine`, `docs/AI.md` §400) reads. It needs the setup
    // trace's 7805 seed: a start dump without the trace (or a sibling's)
    // lays none, and its Mines take the old empty list.
    // both sides: no install root (tables alone) or no Mesa lobby at 7805
    // lays no cliffs — the base's behaviour, not an agreement.
    if let (Some(root), Some(lobby)) = (
        loaded.install_root.as_deref(),
        crate::mapgen::mesa::MesaLobby::of_initial(init),
    ) {
        let (.., cliffs) = crate::mapgen::mesa::southwest_mesa_at_894(root, &lobby);
        sim.setup().place_cliffs(&cliffs.mining);
        notes.push(format!(
            "cliffs: {} mining lists, {} tiles, from the generator at 7805's seed {}",
            sim.terrain.cliffs.len(),
            sim.terrain
                .cliffs
                .iter()
                .map(|c| c.tiles.len())
                .sum::<usize>(),
            lobby.at_7805
        ));
    }
    if !loaded.piece_releases.is_empty() {
        notes.push(format!(
            "anim: {} unit pieces' arrow-release frames from the install",
            loaded.piece_releases.len()
        ));
    }
    if !loaded.piece_tracks.is_empty() {
        notes.push(format!(
            "anim: {} unit pieces' crew track offsets from the install",
            loaded.piece_tracks.len()
        ));
    }

    for l in &init.leaders {
        if (0..players as i64).contains(&l.who) {
            let who = l.who as usize;
            // The nation, and every power that follows from it
            // (`crates/sim/src/cities/nations.rs`). The dump's `tribe` is the
            // roster index — run40's 11 and 4 are the British and the
            // Nubians — and `-1`, which a gaia leader carries, is a leader
            // with no nation rather than the Aztecs.
            sim.setup().set_tribe(who as u8, l.tribe);
            // `leader_flags & 4` is `LeaderData::is_human` — the bit that
            // picks `find_wpath`'s pull-back variant and withholds the
            // `army`/`worker` cost modes (`docs/PATHFINDER.md` §3).
            sim.cities.nation[who].human = l.leader_flags & 4 != 0;
            // **`diplos`, which nothing installed until 2026-09-02.** The
            // harness built every capture with an all-peace matrix while
            // every one of them opens at war, so `is_enemy` was false for
            // forty-six readers and `do_danger`'s enemy arm halved twice
            // (`crates/sim/src/world/danger.rs`). The diagonal is the leader's
            // own 2 and is skipped; a dump below `LEADERS=1` carries no
            // `diplos` at all and leaves the matrix alone.
            for (other, &d) in l.diplos.iter().enumerate().take(players) {
                if other != who {
                    sim.leaders.at_war[who][other] = d == 0;
                    sim.leaders.allied[who][other] = d == 2;
                }
            }
        }
    }

    // **And the starting position is re-laid, now that the nations are
    // known.** `Loaded::sim` calls `Sim::start_techs` for every player as
    // it builds them, which is before this function has read a single
    // `LEADER` record — so every leader's opening tech set was computed
    // for `tribe = 0`, the Aztecs. `Leader::init` sets the nation first
    // and its unit arm is `has_preq && tribe_can_type` (`docs/TECH.md`,
    // "The starting position"), so the bits are a *function* of the
    // nation: the British AI of run53 started owning **Atl-Atls**, the
    // Aztec light-infantry variant, and not **Slingers**, whose
    // `TRIBE_MASK` excludes the Aztecs. Nothing here draws, and the
    // players are still empty — the cities and units below are placed
    // after this — so the honest fix is to lay them down again against
    // the leader's real tribe. The lobby is installed above too, so this
    // also gives `starting_age` the dump's own value rather than the
    // default.
    for who in 0..players {
        sim.setup().start_techs(who as sim::Player);
    }

    // The opening scripts, compiled against the host's table
    // (`Leaders::init_production_script`), then `Leader::init`'s AI tail for
    // every computer leader: the personality roll and the script choice.
    // The roll draws from the sync stream at the point `Setup::build_game`
    // calls `Leader::init` — after the map maker's and the start
    // permutation's draws (`docs/ORDERS.md` §9.2), which the harness does
    // not model. A dump with the setup path's checksum trace
    // (`docs/ORACLE.md`, "The setup path's checksum trace is the RNG
    // state") carries that state exactly: `leaders.cpp` line 13383 is the
    // checkpoint just before `random_personality` and 13457 the one after
    // the script choice, so each computer leader's roll is seeded from its
    // bracket and checked against the far end. Without the trace the roll
    // draws from the sim's own stream and a test that needs the original's
    // personality sets it from a `LEADERS=9` dump's `PERSONALITY` block
    // (`docs/AI.md` §5).
    if !loaded.scripts.is_empty() {
        let sources: Vec<sim::ai::bhs::Source> = loaded
            .scripts
            .iter()
            .map(|(name, text)| sim::ai::bhs::Source { name, text })
            .collect();
        if let Err(e) = sim
            .setup()
            .load_scripts(&["economic.bhs", "defensive.bhs"], &sources)
        {
            notes.push(format!("the opening scripts did not compile: {e}"));
        }
    }
    // The leaders are visited in `Setup::build_game`'s start permutation,
    // not seat order (item 3849): the brackets are handed out in that
    // order, and a seat order that differs puts each roll on another seat.
    let mut brackets = personality_brackets(&init.checksums).into_iter();
    let order = match leader_visit_order(&init.checksums) {
        Some(o) => {
            keep_start_list(&mut sim, &o);
            o.into_iter().filter(|&w| w < players).collect()
        }
        None => (0..players).collect::<Vec<_>>(),
    };
    for who in order {
        if sim.cities.nation[who].human {
            continue;
        }
        let flags = init
            .players
            .iter()
            .find(|p| {
                p.iter()
                    .any(|(k, v)| *k == "who" && v.trim() == who.to_string())
            })
            .and_then(|p| p.iter().find(|(k, _)| *k == "flags"))
            .and_then(|(_, v)| v.trim().parse::<u32>().ok())
            .unwrap_or(0);
        let bracket = brackets.next();
        if let Some((before, _)) = bracket {
            sim.rng.seed = before;
        }
        sim.setup().init_leader_ai(who as sim::Player, flags);
        if let Some((before, after)) = bracket {
            if sim.rng.seed == after {
                notes.push(format!(
                    "player {who}: personality rolled from the trace's Leader::init state {before:#010x}, landing on {after:#010x} as the original did"
                ));
            } else {
                notes.push(format!(
                    "player {who}: personality rolled from {before:#010x} lands on {:#010x}, the original on {after:#010x} — the draw count differs",
                    sim.rng.seed
                ));
            }
        }
    }

    // **The goods before the roster** (item 3952, `docs/MAPGEN.md` §33.3):
    // the generator laid them before `Setup::build_game` stands a building,
    // and `terraform_for_building`'s good arm holds back a corner whose tile
    // is `AS_BUILDING` over a good — run1535's Wine beside player 1's type-418
    // building. The goods, in the dump's own order — which is the `goods` list order
    // `WData.down_who` indexes. The record names the *type*, so the id
    // comes back through `good_names`; a name the tables do not carry is
    // dropped with a note rather than guessed, because the id is what
    // `type_avail` is asked about.
    let mut unknown: Vec<&str> = Vec::new();
    // The dump's goods slot → this crate's goods index, for a herd's
    // `good_o` (item 4229): an unknown good is not laid.
    let mut good_index: Vec<Option<i32>> = Vec::new();
    for g in &init.goods {
        let Some(row) = loaded.good_names.iter().position(|n| n == g.name) else {
            if !unknown.contains(&g.name) {
                unknown.push(g.name);
            }
            good_index.push(None);
            continue;
        };
        good_index.push(Some(sim.world.goods().len() as i32));
        sim.world.add_good(sim::world::Good {
            pos: Pos::new(g.x as i32, g.y as i32),
            ty: loaded.good_tree[row],
            alive: g.flags & 1 != 0,
        });
    }
    // Map generation's grid, when a test hands one, goes under the
    // starting cities: `build_cities` terraforms too (item 3812).
    #[cfg(test)]
    let generated = PRE_ROSTER_HEIGHTS.with(|h| h.borrow_mut().take());
    #[cfg(test)]
    if let Some(z) = generated {
        assert!(
            sim.world.set_corner_singles(z),
            "a generated grid of the wrong size"
        );
        ON_GENERATED.with(|g| g.set(true));
    }

    // The starting city, by type at the logged position.
    let city_ty = loaded.build_named("Small City");
    for c in &init.cities {
        if !(0..players as i64).contains(&c.who) {
            continue;
        }
        let who = c.who as sim::Player;
        let pos = Pos::new(c.x as i32, c.y as i32);
        // `build_cities@005ab910`: `Build::init(who, VILLAGE, o, x, y, 0)`
        // then `Build::activate(0, 0, 0)` — no cost, no placement test, and
        // the starting city is finished and active at frame 0 (§9.2). Going
        // through `place_building` would charge for it and re-run
        // `blocked_site`, neither of which the original does here.
        let placed = match city_ty {
            Some(ty) => {
                let b = sim.setup().init_build(who, ty, pos, false);
                // The Chinese village becomes a Large City before its
                // start (item 4436).
                sim.setup().chinese_start_city(b);
                sim.setup().activate(b, false, false);
                Ok(b)
            }
            None => Err("no Small City type".to_string()),
        };
        if let Err(why) = placed {
            let b = sim.setup().add_building(who, pos, 8);
            sim.buildings[b].ty = city_ty;
            notes.push(format!(
                "player {who}: the city at {} {} was added untyped — place_building refused it ({why})",
                c.x, c.y
            ));
        }
    }

    // The units — the players' and gaia's (owners 8 and 9: the animals and
    // the birds, whose animation clocks are on the sync stream).
    let mut units = Vec::new();
    let mut clocks = 0usize;
    for u in &init.units {
        let gaia = (8..10).contains(&u.who);
        if !(0..players as i64).contains(&u.who) && !gaia {
            continue;
        }
        let kind = u
            .guys
            .first()
            .and_then(|g| g.kind)
            .and_then(|t| loaded.unit_of_type_index(t as i32));
        if u.guys.first().is_some_and(|g| g.kind.is_some()) && kind.is_none() {
            notes.push(format!(
                "unit who {} o {}: GUY type {:?} is not a unit TypeIndex",
                u.who, u.o, u.guys[0].kind
            ));
        }
        let ty = kind.map(|k| &loaded.unit_types[k]);
        // The unit's `myhits` as `Unit::update_hits` has it for its leader:
        // a Citizen of an all-technology start is born with the Militia
        // line's hits, not the type's 40 (item 1496, run651: 85 against 40
        // on 26 units). Gaia has no leader and keeps the type's.
        let health = match kind {
            Some(k) if (0..players as i64).contains(&u.who) => {
                sim.unit_hits(u.who as sim::Player, k).max(1)
            }
            _ => ty.map_or(1, |t| t.hits.max(1)),
        };
        let mut unit = Unit::new(u.who as sim::Player, u.o as i16, pos_of(u.pos), health);
        unit.squad_size = u.guys.len().max(1) as i32;
        unit.ty = kind;
        unit.type_index = u.guys.first().and_then(|g| g.kind).unwrap_or(-1) as i32;
        if let Some(t) = ty {
            unit.kind = t.kind;
            // `Unit::init@00612100`'s `update_speed` for its leader, at
            // birth (item 4340): a Bantu citizen is born at 31 on a `MOVES`
            // of 25, as the nation is known by here. Gaia keeps the type's.
            unit.movement.speed = match kind {
                Some(k) if (0..players as i64).contains(&u.who) => {
                    sim.type_speed(u.who as sim::Player, k)
                }
                _ => t.moves,
            };
            unit.movement.turning = sim::turning_of(t);
        }
        if gaia {
            // The herd: not logged per animal, so the herd of the animal's
            // own type — one sheep herd on this lobby; the fish never reach
            // the wander (`docs/ANIM.md` §7).
            unit.herd = init
                .herds
                .iter()
                .position(|h| Some(h.t) == u.guys.first().and_then(|g| g.kind));
            // **The animal's own angles** (item 4348, `docs/RENDERER.md`
            // §3.30): `Herd::create_units@007417f0` turns each animal it
            // places (a fish to 0, a type 0x19c to a half turn, the rest to
            // a random degree) through `Unit::set_angle@00605400`, which
            // writes `UnitData::angle` (`+0x50`) and the figures and flips
            // the mirror, and never `dest_angle` (`+0x58`). The start dump
            // prints the angle it left; it is installed as
            // `sim::gaia::herd_create_view`'s `set_angle` does, from
            // `Unit::init`'s `0x55555555`.
            if let Some(a) = u.angle.or_else(|| u.guys.first().and_then(|g| g.angle)) {
                let m = &mut unit.movement;
                let dest = m.des_angle;
                m.set_facing(sim::movement::Angle(a as i32));
                m.des_angle = dest;
            }
        }
        // `UnitData::stance` (`sim::units::stance`). A unit stood up from a dump
        // takes the dump's, which is the stronger seed: it carries whatever
        // a player's clicks have done to the byte since the unit was born.
        // Where the dump is thin enough not to print it, the crate computes
        // the born value — `Unit::init`'s, since a **seeded** unit is a
        // starting one and never came out of `Build::train`.
        unit.stance = match u.stance {
            Some(v) => u8::try_from(v).unwrap_or(0),
            None => kind.map_or(0, |t| sim.init_stance(u.who as sim::Player, t)),
        };
        let idx = sim.setup().add_unit(unit);
        // `Unit::init`'s Iroquois Scout mask (item 3107): the forest walker
        // `invalid_loc` reads on frame 0's explore.
        if (0..players as i64).contains(&u.who) {
            sim.setup().init_iroquois_masks(idx);
        }
        // The figures' clocks and pieces (`docs/ANIM.md` §1, §3). A
        // `DUMP_ALL` start dump carries both; any other carries neither,
        // and a sibling's clocks land here through `borrow_from_siblings`.
        for (n, g) in u.guys.iter().enumerate() {
            // both sides: `gpiece` is the dump's and `kind` the type's; a
            // start dump without pieces seeds no clock, and nothing of this
            // crate's is on either side.
            if let (Some(piece), Some(k)) = (g.gpiece, kind) {
                let o = u.o as i16;
                let sub = if sim.roster.art.gaia_types.contains(&k) {
                    (sim.info_seed().wrapping_add(i32::from(o))).rem_euclid(3) as u8
                } else {
                    (o & 1) as u8
                };
                sim.roster
                    .art
                    .pieces
                    .insert((u.who as sim::Player, k, sub, n as u8), piece as i32);
            }
            if let Some(guy) = guy_of(g) {
                sim.setup().set_guy(idx, n, guy);
                clocks += 1;
            }
        }
        // `Unit::set_new_location`'s placement snap, once the pieces are
        // in: a crew guy whose piece names a track offset is put on it
        // rather than on its leader. Deriving the position rather than
        // reading the dump's `GUY x/y` is deliberate — it is what lets
        // `run56_s_scout_dog_walks_its_own_body` compare the two.
        sim.setup().seat_guys(idx);
        // `Unit::init`'s tally — `num_units`, the group count, `control`
        // and `active` — which the price ramp, `population()` and the make
        // list read. A unit stood up from the dump counts exactly as a
        // trained one does, which is why this is [`sim::Sim::track_unit_type`]
        // and not a fourth copy of the four increments: `active` was
        // missing from this one until item 303, and a human player's
        // record has no sweep to re-derive it. `docs/AI.md` §37.
        if let Some(ty) = kind
            && !gaia
        {
            sim.setup().track_unit_type(u.who as sim::Player, ty, 1);
        }
        units.push(UnitLink {
            who: u.who,
            o: u.o,
            unit: idx,
            kind,
        });
    }
    if clocks > 0 {
        notes.push(format!(
            "anim: {clocks} guy clocks installed from the start dump, {} pieces known",
            sim.roster.art.pieces.len()
        ));
    }

    let builds = start_of_game(&mut sim, loaded, init, players, &units, &mut notes);
    // `Farms::log_data`'s list: each farm's `farm_type`, and with it the
    // pasture — the farm that grows nothing, so `Farms::inc_time` spends no
    // draw on it, and that carries five animals of **owner 9** which do
    // (`docs/SYNC.md` §3.6). No dump prints an owner-9 object, so the five
    // are stood up here from the farm alone.
    if !init.farms.is_empty() {
        let (mut pastures, mut animals) = (0usize, 0usize);
        for f in &init.farms {
            let Some(b) = sim
                .buildings
                .iter()
                .position(|bd| i64::from(bd.owner) == f.who && i64::from(bd.index) == f.o)
            else {
                notes.push(format!("farms: no building for who {} o {}", f.who, f.o));
                continue;
            };
            sim.buildings[b].farm.farm_type = u8::try_from(f.farm_type).unwrap_or(0);
            // The 25 corner heights as the dump prints them: a starting
            // farm is stood up without `Farms::add`, so they are the
            // dump's (item 4048). A list short of 25 leaves them zero.
            if let Ok(h) = <[i64; 25]>::try_from(f.heights.as_slice()) {
                sim.buildings[b].farm.heights = h.map(|v| v as i32);
            }
            if sim.buildings[b].farm.farm_type == sim::cities::farms::ANIMAL_FARM {
                // The five's species and their two offsets, from the run's
                // own trace where it reached the setup — the harness cannot
                // draw them (`docs/SYNC.md` §3.11).
                let seeds: &[sim::cities::farms::AnimalSeed] =
                    init.pasture.get(pastures).map_or(&[], Vec::as_slice);
                pastures += 1;
                animals += sim.setup().farm_add_animals(b, seeds).len();
            }
        }
        notes.push(format!(
            "farms: {} from the dump, {pastures} pasture(s) carrying {animals} animals of owner 9",
            init.farms.len()
        ));
        // **The list's own order, where the dump printed it** (item 3757,
        // `docs/GOLDEN.md` §149.1): `Farms::log_data` walks the list, so
        // the start dump is the activation order `start_of_game`'s
        // higher-slot-first sort only guesses at. The guess holds for two
        // seats; run1412's three print player 1's farms, then 0's, then
        // 2's, and the sort's 2, 1, 0 handed the frame-37 sprout to
        // `1/2002` where theirs gives it to `0/2002`. A farm the dump does
        // not list keeps its place behind the listed ones.
        let rank = |h: usize| {
            let bd = &sim.buildings[h];
            init.farms
                .iter()
                .position(|f| f.who == i64::from(bd.owner) && f.o == i64::from(bd.index))
                .unwrap_or(usize::MAX)
        };
        let mut order = std::mem::take(&mut sim.cities.farm_order);
        order.sort_by_key(|&h| rank(h));
        sim.cities.farm_order = order;
    }
    // On the flat fallback world a camp's survey (`gather.rs`) finds no
    // forest and would cap it at zero slots; the map-less dumps (run6, run7)
    // keep the old uncapped stand-in so their pins measure what they did.
    if region_map.is_empty() {
        for b in &mut sim.buildings {
            let flat = b
                .ty
                .is_some_and(|t| sim.tables.build_types[t].has(sim::cities::build::flags::FLAT));
            if !flat {
                b.gather_max = None;
            }
        }
    }
    // The herds, as the dump's `HERDS` block prints them — their walk every
    // 64 frames is on the sync stream (`docs/SYNC.md` §3.2).
    for h in &init.herds {
        sim.gaia.gaia.herds.push(sim::gaia::Herd {
            cx: h.cx as i32,
            cy: h.cy as i32,
            wx: h.wx as i32,
            wy: h.wy as i32,
            kind: h.t as i32,
            alive: h.herd_flags & 1 != 0,
            good_o: usize::try_from(h.good_o)
                .ok()
                .and_then(|s| good_index.get(s).copied().flatten())
                .unwrap_or(-1),
        });
    }
    if !init.herds.is_empty() {
        notes.push(format!("herds: {} from the dump", init.herds.len()));
    }
    // The goody boxes and the leaders' bits on each (`ItemData::ever_seen`,
    // item 3335): the dump's own, never replayed off `seen2` — a box under
    // a building's light is in `seen2` and in no item's `ever_seen`.
    for it in &init.items {
        sim.setup().add_goody_item(
            Pos::new(it.x as i32, it.y as i32),
            it.flags & 1 != 0,
            it.ever_seen as u8,
        );
    }
    // **The reveals the dump's own `seen2` stands in for.** The fog grid
    // is installed rather than swept, so every `reveal_fog` the original
    // had already made before the block was written is missing — and with
    // it every rare already in the leader's `new_rares`. Replayed here,
    // once, after the goods are in and the leaders' `human` bits are set,
    // because `Leader::new_rare` reads both (item 207,
    // `sim::Sim::seed_new_rares_from_fog`).
    sim.setup().seed_new_rares_from_fog();
    // The oil patches the same two passes left in each leader's list: the
    // fog reveals above (the oil arm of `reveal_fog`) and the owner grid's
    // per-cell goods scan (`compute_reg_territory`), the one the installed
    // owners stand in for (`docs/AI.md` §133).
    sim.setup().claim_oil_from_owners();
    let seeded: usize = (0..players).map(|w| sim.ai.ai[w].new_rares.len()).sum();
    if seeded > 0 {
        notes.push(format!(
            "rares: {seeded} already-seen good(s) replayed into new_rares"
        ));
    }
    if !init.goods.is_empty() {
        notes.push(format!(
            "goods: {} from the dump, {} linked to a cell{}",
            init.goods.len(),
            sim.world
                .goods()
                .iter()
                .filter(|g| g.ty != sim::world::OIL_GOOD)
                .count(),
            if unknown.is_empty() {
                String::new()
            } else {
                format!(" (unnamed types: {unknown:?})")
            }
        ));
    }
    for (c, v) in vals {
        let mut d = sim.world.cell_data(c);
        d.val = v;
        sim.world.set_cell_data(c, d);
    }
    // The sync stream entering frame 0: the trace's last record is the end
    // of `Game::init` (`game.cpp` 5024 on this build), after the empires,
    // the herds and the scripts — every draw between `Leader::init` and the
    // first `do_frame` the harness does not model (`build_empire`'s 1,293
    // on run11, `Herd::create_units`' 44). Nothing draws between there and
    // `GameLog::begin_game`, so this is the state the first frame reads.
    if let Some(last) = init.checksums.last() {
        sim.rng.seed = last.seed;
        notes.push(format!(
            "rng: seeded {:#010x} from the trace's last checkpoint ({} {}, CHECKSUM {})",
            last.seed, last.file, last.line, last.n
        ));
    } else {
        notes.push(
            "rng: no checksum trace in the dump; the stream is the sim's own (frame-0 AI draws will not match)"
                .to_string(),
        );
    }
    // A start building's own height is the setup block's `z_internal`
    // (item 4035): the original's ground settled under the whole start,
    // where standing the buildings up one by one leaves each on the ground
    // as its own terraform left it, before its neighbours' (run1428's
    // capitals: 536 and 284 against 546 and 274). Nothing in the
    // simulation reads it; the renderer anchors a building on it.
    for bd in sim.buildings.iter_mut().filter(|b| b.alive) {
        let (who, o) = (i64::from(bd.owner), i64::from(bd.index));
        if let Some(b) = init.builds.iter().find(|b| b.who == who && b.o == o) {
            bd.z = b.pos.z as i32;
        }
    }
    Built {
        gaia_reseat_skip: None,
        correction_audit: None,
        sim,
        units,
        builds,
        region_map,
        notes,
        frame_seeds: init.frame_seeds.clone(),
        rng_frames: Vec::new(),
        frame_guys: init.frame_guys.clone(),
        frame_sites: Vec::new(),
        unit_type_names: loaded.unit_type_names.clone(),
        type_index: (0..loaded.good_tree.len()
            + loaded.unit_tree.len()
            + loaded.build_tree.len()
            + loaded.tech_tree.len())
            .map(|id| loaded.type_index(id))
            .collect(),
        unit_tree: loaded.unit_tree.clone(),
        staged: STAGED_SCRIPT
            .with(|s| s.borrow().clone())
            .map(|script| Staging {
                script,
                loaded: std::sync::Arc::new(loaded.clone()),
                applied: crate::golden::Applied::default(),
            }),
    }
}

/// `Leader::init`'s source lines around `random_personality` on this build
/// (`leaders.cpp` in the EE-era `rise.pdb`): 13383 (`0x3447`) is the
/// checkpoint just before the roll, 13457 (`0x3491`) the one after the
/// script choice. A human's visit passes both with no draw; a computer
/// leader's moves the seed.
pub(crate) const PERSONALITY_BEFORE: (&str, i64) = ("leaders.cpp", 13383);
pub(crate) const PERSONALITY_AFTER: (&str, i64) = ("leaders.cpp", 13457);

/// Each computer leader's `(before, after)` sync-stream states around its
/// personality roll, in `Setup::build_game`'s visiting order — the
/// consecutive checkpoint pairs at the two lines whose seed changed.
pub fn personality_brackets(checksums: &[crate::gamelog::Checksum<'_>]) -> Vec<(u32, u32)> {
    checksums
        .windows(2)
        .filter(|w| {
            (w[0].file, w[0].line) == PERSONALITY_BEFORE
                && (w[1].file, w[1].line) == PERSONALITY_AFTER
                && w[0].seed != w[1].seed
        })
        .map(|w| (w[0].seed, w[1].seed))
        .collect()
}

/// `Setup::build_game@005ac190`'s checkpoint just before each
/// `Leader::init` visit (`setup.cpp` 955, `0x3bb`).
pub(crate) const LEADER_VISIT: (&str, i64) = ("setup.cpp", 955);

/// **The order `Setup::build_game` visits the leaders in** (item 3849,
/// `docs/GOLDEN.md` §153.1): the start permutation. The loop before the
/// visits fills the eight slots of `game->info.player[..] − 0x44` with
/// `Random::get(0, 0xffff) & 7`, a draw per try, a slot taken once,
/// until all eight are filled; the visits then walk that array. Replayed
/// from the setup trace's checkpoint before the first visit, it must land
/// on the first visit's own state — the draws between the two are the
/// permutation's and nothing else's — or this answers `None` (no trace,
/// or a draw this does not model). A trace whose two states agree drew no
/// permutation, and the order is the seats'.
pub fn leader_visit_order(checksums: &[crate::gamelog::Checksum<'_>]) -> Option<Vec<usize>> {
    let i = checksums
        .iter()
        .position(|c| (c.file, c.line) == LEADER_VISIT)?;
    let (from, to) = (checksums.get(i.checked_sub(1)?)?.seed, checksums[i].seed);
    if from == to {
        return Some((0..8).collect());
    }
    let mut rng = sim::combat::Rng { seed: from };
    let mut taken = [false; 8];
    let mut order = Vec::with_capacity(8);
    while order.len() < 8 {
        let slot = (rng.roll() & 7) as usize;
        if !taken[slot] {
            taken[slot] = true;
            order.push(slot);
        }
    }
    (rng.seed == to).then_some(order)
}

/// Keeps a replayed permutation as the lobby's `Game::start_list`
/// ([`sim::Sim::leader_target`] reads it).
fn keep_start_list(sim: &mut Sim, order: &[usize]) {
    if let Ok(list) = <[usize; 8]>::try_from(order) {
        sim.ai.lobby.start_list = list;
    }
}

/// `TypeIndex` values the start-of-game rule names (`docs/ORDERS.md` §9.2).
pub(crate) const FARM: i32 = 417;
pub(crate) const WOODCUTTER: i32 = 418;

/// The pre-placed buildings and the starting citizens' gather orders, derived
/// from `docs/ORDERS.md` §9.2 and §9.3 — **not** read out of the dump.
///
/// The dump's `BUILDDATA` carries no type at any detail level, so the
/// buildings are typed by `Leader::produce_building`'s order: `2001` is the
/// woodcutter, then the farms, then the rest (a library, towers, a
/// civ-specific building). Only the gather types matter to the simulation —
/// a farm is flat and a woodcutter is not, which is the difference between
/// "walk to the centre and stand" and the whole §6.4 walk-out machine — so
/// everything after the farms is left untyped.
///
/// The citizens are then assigned by §9.3's four-step rule, as the second
/// reading corrected it (`docs/audit/2026-08-21-orders.md` R5 U10, U11):
/// the first `ordered` of them take `2001` **unconditionally**, and the rest
/// scan from `2002` for successive farms.
pub(crate) fn start_of_game(
    sim: &mut Sim,
    loaded: &Loaded,
    init: &Initial,
    players: usize,
    units: &[UnitLink],
    notes: &mut Vec<String>,
) -> Vec<(usize, i64)> {
    let Some(woodcutter) = loaded.build_of_type_index(WOODCUTTER) else {
        notes.push("no WOODCUTTER build type; start-of-game not placed".into());
        return Vec::new();
    };
    let Some(farm) = loaded.build_of_type_index(FARM) else {
        notes.push("no FARM build type; start-of-game not placed".into());
        return Vec::new();
    };

    let mut all_builds: Vec<(usize, i64)> = Vec::new();
    for who in 0..players as sim::Player {
        let w = who as i64;
        let first_build = all_builds.len();
        // The citizens of this player, by object number — `Setup::build_units`
        // creates them in index order after the scout.
        let mut citizens: Vec<&UnitLink> = units
            .iter()
            .filter(|l| {
                l.who == w
                    && l.kind.is_some_and(|k| {
                        sim.tables.unit_types[k].worker != sim::orders::Worker::None
                    })
            })
            .collect();
        citizens.sort_by_key(|l| l.o);
        if citizens.is_empty() {
            continue;
        }

        // `get_starting_citizens`: (n, ordered) is (5, 2) for a Small Town and
        // (10, 5) for a Large Town, and the two lists carry three and five
        // farms. `starting_resources` and the nation powers adjust n, so the
        // match is on the plain counts and anything else falls back. The
        // lobby's own adjustment is taken off first (`Setup::build_units`:
        // `starting_resources == 7` adds 8, `== 8` adds 12), which is what
        // lets run651's thirteen citizens read as a Small Town's five
        // (item 1496, `docs/AI.md` §129).
        let lobby_extra = match sim.ai.lobby.starting_resources {
            7 => 8,
            8 => 12,
            _ => 0,
        };
        let (ordered, farms) = match citizens.len().saturating_sub(lobby_extra) {
            5 => (2usize, 3usize),
            10 => (5, 5),
            n => {
                notes.push(format!(
                    "player {who}: {n} citizens is neither a Small ({}) nor a Large ({}) Town — \
                     assuming the Small Town list; §9.3's count adjustments are not modelled",
                    5, 10
                ));
                (2, 3)
            }
        };

        // Place the buildings `2001..` in production order.
        let mut sites: Vec<(i64, usize)> = Vec::new();
        for b in init.builds.iter().filter(|b| b.who == w && b.o >= 2001) {
            let idx = (b.o - 2001) as usize;
            let derived = if idx == 0 {
                Some(woodcutter)
            } else if idx <= farms {
                Some(farm)
            } else {
                None
            };
            // **Derive, then read.** At `BUILDS=6` and above the dump carries
            // `orig_type`, so the type no longer has to be inferred from
            // `produce_building`'s order — but §9.2's rule is still a claim
            // worth checking, so the derivation runs anyway and any
            // disagreement is a note. The dump wins where it speaks.
            let logged = b
                .orig_type
                .and_then(|t| loaded.build_of_type_index(t as i32));
            // both sides: `derived` None is a building §9.2 cannot type from
            // its order and `logged` None a dump under `BUILDS=6`; the
            // disagreement is a note and never a score, so a quiet side costs
            // a note and not a green.
            if let (Some(d), Some(l)) = (derived, logged)
                && d != l
            {
                notes.push(format!(
                    "player {who} building {}: §9.2 derives {:?}, the dump's orig_type is {:?}",
                    b.o,
                    loaded.build_names.get(d),
                    loaded.build_names.get(l)
                ));
            }
            let ty = logged.or(derived);
            let pos = Pos::new(b.pos.x as i32, b.pos.y as i32);
            // Every pre-placed building is complete and active at frame 0:
            // `produce_building` at `frame == 0` skips `pay_cost` and the
            // swarm, and is `Objects::init_build(…)` then `activate(0, 1, 0)`
            // (§9.2, R5 C5). `init_build` is what joins the building to the
            // city it stands in (`Wall::find_city`), and that membership is
            // load-bearing: `do_gather` sends a citizen away from a farm
            // outside a city, which is what the order diff caught when the
            // harness went through `place_building` and it was refused.
            let handle = match ty {
                Some(t) => sim.setup().init_build(who, t, pos, false),
                None => {
                    let h = sim.setup().add_building(who, pos, 8);
                    sim.buildings[h].active = true;
                    sim.buildings[h].activated = true;
                    sim.buildings[h].started = true;
                    h
                }
            };
            // The mining list, straight from the dump — `BUILDS=7`. It is an
            // input by construction: the original fills it from the terrain
            // (`Build::find_gather_tiles`), which no dump carries, and
            // without it §6.4's machine has nowhere to send a woodcutter's
            // citizen and the citizen never leaves the camp.
            //
            // **Before `activate`, and that is the whole of item 162.**
            // `Build::init` fills the list at placement and `Build::activate`
            // then adds the `gather_max` surveyed from it to the leader's
            // `gather_slots`. `init_build` above runs the walk itself, but on
            // a *pre-placed* camp it can only come back empty: the dump's own
            // tile masks are loaded into the world verbatim, the camp's
            // tiles already carry `0x1000` (`is_gathered_from`), and the walk
            // skips every cell that does. So the list has to be installed
            // from the dump — and the count with it — while `activate` can
            // still see it, or the starting camp joins the game claiming
            // nothing. run59's census is what caught it: the human, which
            // builds nothing all game, held `gather_slots[timber]` 0 against
            // the original's 6 (`docs/ECONOMY.md`, "The census at the word").
            if let Some(size) = b
                .mining_size
                .and_then(|n| i32::try_from(n).ok())
                .filter(|&n| n > 0)
            {
                sim.buildings[handle].gather_from_capacity = size;
            }
            if !b.gather_from.is_empty() {
                sim.buildings[handle].gather_from = b
                    .gather_from
                    .iter()
                    .map(|&(x, y)| Pos::new(x as i32, y as i32))
                    .collect();
                sim.buildings[handle].update_gather_capacity();
                // `Build::find_gather_tiles` line 88: the list is what the
                // slot count is surveyed from (`crates/sim/src/economy/gather.rs`).
                sim.buildings[handle].gather_max = Some(sim.max_gatherers(handle));
            }
            // `activate(0, 1, 0)`: uncounted, as the comment above says, so
            // no `last_building_finished` (item 4187, `docs/LEADERS.md` §19:
            // run1496's packet, frame 1539, leader 0's cells 3, 4, 21 and
            // 22 ours 2004, 2001, 2005, 2006 against theirs −1) and no
            // nation's free units.
            if ty.is_some() {
                sim.setup().activate(handle, false, false);
            }
            // `find_free` numbers the building as it is placed; the dump's
            // `o` is the original's own numbering of the same placement
            // order, so the two agree unless the order here is wrong.
            if i64::from(sim.buildings[handle].index) != b.o {
                notes.push(format!(
                    "player {who} building {}: find_free numbered it {} — \
                     the buildings were not placed in the original's order",
                    b.o, sim.buildings[handle].index
                ));
            }
            all_builds.push((handle, b.o));
            if ty.is_some() {
                sites.push((b.o, handle));
            }
        }
        if sites.is_empty() {
            continue;
        }

        // §9.3's assignment. `2001` for the first `ordered`; then successive
        // farms from `2002`, the cursor advancing past each one taken.
        let site_at = |o: i64| sites.iter().find(|(n, _)| *n == o).map(|(_, h)| *h);
        // `build_mark`: one past the player's last placed building. Every
        // pre-placed building is alive at frame 0, so a slot below the mark
        // is alive and a slot at or past it is the scan's end.
        let build_mark = all_builds[first_build..]
            .iter()
            .map(|&(_, o)| o + 1)
            .max()
            .unwrap_or(2001);
        let alive_at = |o: i64| {
            all_builds[first_build..]
                .iter()
                .find(|&&(_, n)| n == o)
                .map(|&(h, _)| h)
        };
        // The step-3 and step-4 guard, `is_active && is_gather_type && !is(
        // UNIVERSITY)` (`build_units` at `005ab5f0`..`005ab5fa`).
        let workable = |sim: &Sim, b: usize| {
            sim.buildings[b].active
                && sim.is_gather_type(b)
                && sim.building_ident(b) != sim::cities::build::Ident::University
        };
        let mut births: Vec<(usize, i64, usize)> = Vec::new();
        let mut cursor = 0i64;
        let skip_orders = sim.ai.lobby.starting_resources == 8;
        for (i, link) in citizens.iter().enumerate() {
            let target = if i < ordered {
                // Unconditional — a dead `2001` sends the citizen idle rather
                // than to a farm (R5 U10).
                site_at(2001)
            } else {
                // Step 2: scan from `2002 + cursor` while the slot is alive
                // and not a `FARM`; the cursor ends one past the stop.
                let mut t = 2002 + cursor;
                let mut stop = None;
                while t < build_mark {
                    let Some(h) = alive_at(t) else { break };
                    stop = Some(h);
                    if sim.buildings[h].ty == Some(farm) {
                        break;
                    }
                    t += 1;
                }
                cursor = t - 2002 + 1;
                // Step 3: the stopping object, behind the guard; step 4:
                // `2001` again behind the guard and `num_gatherers <
                // gather_max` — what puts a citizen past the farm list at
                // the woodcutter until it is full (item 1496, run651's
                // thirteen: four of the eight past the farms), the rest
                // `place_unit`, idle.
                let stopped = stop.filter(|&h| t < build_mark && workable(sim, h));
                stopped.or_else(|| {
                    site_at(2001).filter(|&h| {
                        workable(sim, h)
                            && sim.buildings[h]
                                .gather_max
                                .is_some_and(|m| sim.num_gatherers(h, false, false) < m)
                    })
                })
            };
            let Some(b) = target else {
                continue; // `place_unit`, idle — the fallback's last step.
            };
            if !sim.is_gather_type(b) {
                continue;
            }
            // `starting_resources == 8` places the citizen at the building
            // and gives it no order.
            if !skip_orders {
                sim.command()
                    .add_gather_order(link.unit, b, sim::orders::QueuePos::New, false);
            }
            births.push((link.unit, link.o, b));
        }
        // **Born at the building, then out** (`docs/COLLISION.md` §20):
        // each citizen's `come_out` clears what its birth disc and its new
        // one do not share, in creation order. A cell a unit born later
        // covers is painted again by that unit; SEAM: another player's and
        // gaia's units are treated as painted later, since the order
        // `Setup::build_game` builds the players in is not modelled here.
        for &(u, o, b) in &births {
            let birth = sim.buildings[b].pos;
            let later: Vec<usize> = units
                .iter()
                .filter(|l| l.who != w || l.o > o)
                .map(|l| l.unit)
                .collect();
            sim.setup().birth_come_out(u, birth, &later);
        }
    }
    // `Setup::build_game@005ac190` builds the starting positions in the
    // order of `info.player[k]`'s start-slot field (unread), and every
    // `DUMP_ALL` dump on hand — run3, run5 (a different lobby) and run13 —
    // shows the result: the `Farms` list is player 1's three farms, then
    // player 0's, while `BUILDDATA` runs player 0 first. The farm draws are
    // spent in `Farms` order (`docs/SYNC.md` §4.1: run13's frame-101 sprout
    // is the AI's `2003`, the list's second), so the starting farms are
    // ordered here as the original activated them: the higher slot first,
    // stable within a player.
    let owners: Vec<sim::Player> = sim.buildings.iter().map(|b| b.owner).collect();
    sim.cities
        .farm_order
        .sort_by_key(|&h| std::cmp::Reverse(owners[h]));
    // **The dump's height grid is already terraformed for every building
    // the dump lists** — run12's frame-0 heights have p0's city standing on
    // its own plateau — so standing the roster up through `Wall::start`
    // flattens ground that is flat already, and a second pass over a box
    // whose border was blended is not the identity. The grid the dump
    // printed is the truth at frame 0; put it back
    // (`sim::world::terrain`, `docs/ROADS.md` §7.4).
    #[cfg(test)]
    if ON_GENERATED.with(|g| g.replace(false)) {
        let after = sim.world.corner_singles().to_vec();
        POST_ROSTER_HEIGHTS.with(|h| *h.borrow_mut() = Some(after));
    }
    if !init.heights.is_empty() {
        sim.world.set_corner_grid(init.heights.clone());
    }
    all_builds
}

#[cfg(test)]
thread_local! {
    /// **Map generation's grid under the start roster** (item 3812,
    /// `docs/MAPGEN.md` §10): a grid set here is installed before
    /// [`build_sim`] stands the starting cities and [`start_of_game`] the
    /// rest of the roster up, and the grid their
    /// terraforms leave is kept in [`POST_ROSTER_HEIGHTS`] before the
    /// dump's own is put back — so a generated grid meets the start dump's
    /// print through the roster's own `terraform_for_building`.
    pub(crate) static PRE_ROSTER_HEIGHTS: std::cell::RefCell<Option<Vec<sim::num::single::Single>>> =
        const { std::cell::RefCell::new(None) };
    pub(crate) static POST_ROSTER_HEIGHTS: std::cell::RefCell<Option<Vec<sim::num::single::Single>>> =
        const { std::cell::RefCell::new(None) };
    static ON_GENERATED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// **The ground guard** (`docs/COMBAT.md` §46.3): every replay the
/// harness runs answers, when it is dropped, for how many of its height
/// reads touched a corner this crate cannot pin to the original's own
/// single — a six-decimal print a neighbouring single shares, or a corner
/// a terraform rewrote in millionths ([`sim::Sim::ground_inexact`]).
///
/// The count is held against [`super::testkit::GROUND_INEXACT`], keyed on
/// the test the replay runs in (libtest names the thread after it), and is
/// zero for any test the table does not name. So the day a rolled shot or
/// a launch height lands on such a corner, the window it happens in fails
/// by name rather than drifting by an ulp nobody measured. A replay that
/// is already unwinding is left alone: its own failure is the report.
#[cfg(test)]
impl Drop for Built {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        self.answer_for_the_ground();
    }
}

#[cfg(test)]
impl Built {
    /// The ground guard's check, under the name of the thread it runs on.
    /// `Drop` makes it for a replay a test owns to its end; a walk handed
    /// back to the process-wide kept walk (`harness::prefix`, item 4216)
    /// makes it at the hand-back, since the state then outlives the test
    /// that must answer for it.
    pub(crate) fn answer_for_the_ground(&self) {
        let name = std::thread::current()
            .name()
            .unwrap_or_default()
            .to_string();
        let pin = super::testkit::GROUND_INEXACT
            .iter()
            .find(|(t, _)| name.ends_with(t))
            .map_or(0, |&(_, n)| n);
        assert!(
            self.sim.trace.ground_inexact <= pin,
            "{name}: {} height read(s) touched a corner that is not known to be \
             the original's single, against a pin of {pin} — see docs/COMBAT.md §46.3",
            self.sim.trace.ground_inexact
        );
    }

    /// Drop a kept state on a thread that never walked it: the test that
    /// handed it back answered for its ground then, and the thread that
    /// replaces it has its own pin for its own walk.
    pub(crate) fn retire(mut self) {
        self.sim.trace.ground_inexact = 0;
    }
}

impl Built {
    /// The frame the sim just stepped, folded by phase — the harness's
    /// answer to `tools/trace/report.py … sites`, which folds the
    /// original's draws by return address (`docs/SYNC.md` §4.2). Phases
    /// that drew nothing are dropped; the unit loop is one entry per unit
    /// that drew, because that is the half that has to be lined up against
    /// the trace. `None` when nothing drew, or when the marks are off.
    pub(crate) fn phase_fold(&self) -> Option<String> {
        let mut rows: Vec<(String, u32)> = Vec::new();
        for pair in self.sim.trace.phase_marks.windows(2) {
            let (label, from) = &pair[0];
            let n = draws_between(*from, pair[1].1)?;
            if n > 0 {
                rows.push((label.clone(), n));
            }
        }
        // A hundred animals rolling one idle each is one fact, not a
        // hundred: a run of neighbouring units drawing the same number
        // folds to its first and last.
        let mut out: Vec<String> = Vec::new();
        let mut i = 0;
        while i < rows.len() {
            let mut j = i;
            while j + 1 < rows.len()
                && rows[j + 1].1 == rows[i].1
                && rows[i].0.starts_with("unit ")
                && rows[j + 1].0.starts_with("unit ")
            {
                j += 1;
            }
            if j > i {
                out.push(format!(
                    "{}..{} ×{} {}",
                    rows[i].0,
                    rows[j].0.trim_start_matches("unit "),
                    j - i + 1,
                    rows[i].1
                ));
            } else {
                out.push(format!("{} {}", rows[i].0, rows[i].1));
            }
            i = j + 1;
        }
        (!out.is_empty()).then(|| out.join(", "))
    }

    /// One engine frame, the harness's way: `Sim::tick`, then — when the
    /// dump or a sibling traced this frame's end (`docs/SYNC.md` §5) — the
    /// frame's draw count on both sides is recorded and **the original's
    /// word is installed**, so the next frame starts on the true stream.
    /// That is a correction, and it is noted as one; the counts are the
    /// number each modelled draw site moves.
    pub fn tick(&mut self) {
        if let Some(mut st) = self.staged.take() {
            let did = st.script.stage(self.sim.frame, self, &st.loaded);
            st.applied.merge(&did);
            self.staged = Some(st);
        }
        let frame = self.sim.frame;
        let word_before = self.sim.rng.seed;
        self.sim.command().tick();
        // The frame's own draws, named, before anything is installed —
        // the harness's side of `Trace::labels(frame)`.
        if self.sim.trace.trace_phases
            && let Some(sites) = mark_sites(&self.sim.trace.phase_marks, self.sim.rng.seed)
        {
            self.frame_sites.push((frame, sites));
        }
        if let Some(&(_, theirs)) = self.frame_seeds.iter().find(|(n, _)| *n == frame) {
            let ours = draws_between(word_before, self.sim.rng.seed);
            let orig = draws_between(word_before, theirs);
            self.rng_frames.push((frame, ours, orig));
            if let Some(fold) = self.phase_fold() {
                self.notes
                    .push(format!("rng: frame {frame}: ours by phase — {fold}"));
            }
            self.notes.push(format!(
                "rng: frame {frame}: ours {} draws, the original's {} — installed {theirs:#010x}",
                ours.map_or("?".to_string(), |n| n.to_string()),
                orig.map_or("?".to_string(), |n| n.to_string()),
            ));
            if let Some(audit) = &mut self.correction_audit {
                let before = self.sim.rng.seed;
                audit
                    .seed
                    .observe(frame, before != theirs, || format!("{before} -> {theirs}"));
            }
            self.sim.rng.seed = theirs;
            // And the clocks, where the dump printed them: every linked
            // unit's guys as they stood at this frame's end, so the next
            // wrap falls where the original's does (`docs/ANIM.md` §8).
            if let Some((_, states)) = self.frame_guys.iter().find(|(n, _)| *n == frame) {
                let mut installed = 0;
                let mut skipped = 0;
                let mut arrivals = 0;
                let (mut reseated, mut drift) = (0usize, 0i32);
                for state in states {
                    let (who, o, guys) = (&state.who, &state.o, &state.guys);
                    let unit = self
                        .units
                        .iter()
                        .find(|l| l.who == *who && l.o == *o)
                        .map(|l| l.unit)
                        .or_else(|| {
                            i16::try_from(*o)
                                .ok()
                                .and_then(|o| self.sim.unit_by_o(*who as sim::Player, o))
                        });
                    let Some(u) = unit else {
                        if let Some(audit) = &mut self.correction_audit {
                            audit.unlinked_units += 1;
                        }
                        continue;
                    };
                    // **Gaia's animals are re-seated, not compared.** Where
                    // they wander is decided by draws on a stream the
                    // harness only holds at the traced frames, so between
                    // two of them they drift — and an animal's arrival
                    // costs a draw in the middle of the unit loop, between
                    // one player's units and the next (`sim::Sim::
                    // reseat_animal`, `docs/SYNC.md` §4.1). Putting them
                    // back is what keeps the players' units on the
                    // original's draws; the drift is reported rather than
                    // hidden.
                    if *who >= 8 {
                        let before = self
                            .correction_audit
                            .as_ref()
                            .map(|_| self.sim.units[u].clone());
                        let key = ReseatKey {
                            frame,
                            who: *who,
                            o: *o,
                        };
                        let skip = self
                            .gaia_reseat_skip
                            .as_mut()
                            .filter(|skip| skip.key == key);
                        let d = if let Some(skip) = skip {
                            skip.hits += 1;
                            0
                        } else {
                            self.sim.setup().reseat_animal(
                                u,
                                pos_of(state.pos),
                                state.goal.map(pos_of),
                            )
                        };
                        // both sides: the audit is optional and `before` is
                        // None exactly when it is off; nothing is compared
                        // with the audit off.
                        if let (Some(audit), Some(before)) = (&mut self.correction_audit, before)
                            && !self
                                .gaia_reseat_skip
                                .as_ref()
                                .is_some_and(|skip| skip.key == key)
                        {
                            let after = &self.sim.units[u];
                            if before != *after {
                                audit.record_reseat_change(key);
                            }
                            audit.gaia_reseat.observe(frame, before != *after, || format!(
                                "unit {who}/{o}: position {:?} -> {:?}; path {:?} -> {:?}; orders {:?} -> {:?}",
                                before.pos, after.pos, before.path, after.path, before.orders, after.orders));
                        }
                        if d > 0 {
                            reseated += 1;
                            drift = drift.max(d);
                        }
                        for (n, g) in guys.iter().enumerate() {
                            if let Some(guy) = guy_of(g) {
                                super::corrections::install_clock(
                                    &mut self.sim,
                                    &mut self.correction_audit,
                                    frame,
                                    u,
                                    n,
                                    guy,
                                );
                                installed += 1;
                            }
                        }
                        continue;
                    }
                    // A walking clock on a unit the sim has standing (or
                    // the reverse) is no correction: the sim would then
                    // read every idle request as an arrival. Such a unit
                    // keeps its own clock and is counted.
                    //
                    // **Unless the dump's own unit is standing there too.**
                    // A walk animation over an *empty* order list is the
                    // arrival itself — the order popped this frame and the
                    // figure still holds the walk it was playing, which is
                    // exactly the state `Guy::set_anim` reads as an arrival
                    // on the next frame and draws for (`docs/ANIM.md` §4).
                    // The sheep of run10's frame 101 is this and nothing
                    // else: it wandered on an untraced frame the sim's
                    // stream cannot reach, and without its clock the sim
                    // skipped the arrival draw that stands between the AI's
                    // farmers and the human's in `docs/SYNC.md` §4.1.
                    let walking_here = self.sim.units[u]
                        .orders
                        .front()
                        .is_some_and(|o| matches!(o.body, sim::orders::Body::Move(_)));
                    let walking_there = guys
                        .first()
                        .and_then(|g| g.cur_anim)
                        .is_some_and(|a| sim::units::anim::category(a as i8) == 8);
                    if walking_here != walking_there {
                        if !(walking_there && state.orderless && !walking_here) {
                            if let Some(audit) = &mut self.correction_audit {
                                audit.predicate_skipped_units += 1;
                            }
                            skipped += 1;
                            continue;
                        }
                        arrivals += 1;
                    }
                    for (n, g) in guys.iter().enumerate() {
                        if let Some(guy) = guy_of(g) {
                            super::corrections::install_clock(
                                &mut self.sim,
                                &mut self.correction_audit,
                                frame,
                                u,
                                n,
                                guy,
                            );
                            installed += 1;
                        }
                    }
                }
                self.notes.push(format!(
                    "anim: frame {frame}: {installed} guy clocks installed ({arrivals} arrivals the sim had not made), \
                     {skipped} units skipped (walking on one side only), \
                     {reseated} of gaia's animals re-seated (drift up to {drift})"
                ));
            }
        }
    }

    /// `(whom, ox)` — the log's ids for a simulation building handle, for the
    /// pre-placed buildings the start-of-game rule created. A building the
    /// simulation made itself has no logged id and reads back `None`.
    pub(crate) fn build_ids(&self, handle: usize) -> Option<(i64, i64)> {
        let o = self
            .builds
            .iter()
            .find(|(h, _)| *h == handle)
            .map(|(_, o)| *o)?;
        Some((i64::from(self.sim.buildings[handle].owner), o))
    }

    /// `(whom, ox)` for a simulation unit handle.
    pub(crate) fn unit_ids(&self, handle: usize) -> Option<(i64, i64)> {
        // **The fallback is the whole of the check for a unit born since
        // `BEGIN GAME`** (item 462). [`Built::units`] is the link table the
        // *start* dump built, so a unit trained or staged later is not in
        // it — and [`crate::diff::harness::compare`] knows that, which is
        // why it links such a unit ad hoc by `(owner, index)` before
        // comparing it. Nothing did the same for a unit named as a
        // **target**, so [`crate::diff::order::OrderMismatch::Target`]
        // answered `None` and went silently uncompared for every target
        // that was not on the board at the start: chapter two's whole
        // cast. `compare`'s own ad-hoc link is `who == owner && o ==
        // index`, so reading the pair off the simulation is the same
        // identity, and this can only add rows.
        self.units
            .iter()
            .find(|l| l.unit == handle)
            .map(|l| (l.who, l.o))
            .or_else(|| {
                let u = self.sim.units.get(handle)?;
                u.alive().then(|| (i64::from(u.owner), i64::from(u.index)))
            })
    }

    /// `(whom, ox)` for a unit handle **whether or not it is still alive**
    /// — the pair a `TargetOrder` holds, which is a slot number and not a
    /// liveness claim (item 502, `docs/COMBAT.md` §43.3).
    ///
    /// [`Self::unit_ids`] gates its fallback on `alive()`, which is right
    /// wherever the question is "which unit of the dump is this" — a dead
    /// figure is in no `UNITDATA` block to be compared against. It is
    /// wrong for an order's target: the original leaves `ox`/`whom`/`uid`
    /// where they are when the object dies and lets
    /// `Object::valid_target` find out at the next use, so the dump keeps
    /// naming a dead `1/8` for twelve blocks after its death. Answering
    /// `None` there is the **third** appearance of §43.3.1's hole in this
    /// one function — item 462's was a target not on the board at the
    /// start, item 496's an attack order with no target at all, and this
    /// one an attack order whose target is dead — and it is the one that
    /// would have hidden this landing: with `forget`'s clear removed the
    /// crate carries exactly what the dump carries, and `unit_ids` still
    /// read it back as nothing.
    ///
    /// This crate never recycles a unit slot (`Unit::hold_frames`), so
    /// `(owner, index)` is stable past the death and cannot collide with
    /// a later unit's pair.
    pub(crate) fn unit_ids_dead_or_alive(&self, handle: usize) -> Option<(i64, i64)> {
        self.units
            .iter()
            .find(|l| l.unit == handle)
            .map(|l| (l.who, l.o))
            .or_else(|| {
                let u = self.sim.units.get(handle)?;
                Some((i64::from(u.owner), i64::from(u.index)))
            })
    }

    /// What a simulation order targets, in the log's ids — `TargetOrder`'s
    /// `whom` and `ox`.
    ///
    /// An attack order names its own `(ox, whom)`, as the original's
    /// `TargetOrder` does (item 4797).
    pub(crate) fn target_ids(
        &self,
        _unit: usize,
        order: &sim::orders::Order,
    ) -> Option<(i64, i64)> {
        use sim::orders::Body;
        match order.body {
            Body::Build(b) | Body::Repair(b) | Body::Garrison { building: b, .. } => {
                self.build_ids(b)
            }
            Body::Gather(g) => self.build_ids(g.building),
            // A building the link table does not hold is named by its own
            // `(owner, index)`, as [`Self::unit_ids_dead_or_alive`] names a
            // unit: on an attack order `None` scores as "attacking
            // nothing", and Napata (`0/2000`, handle 0) read so on every
            // attack of the French East Indies gap while the unit's combat
            // target was that city (item 1502). `find_free` numbers a
            // building as the original does, which `start_of_game`'s
            // note checks for every pre-placed one.
            // **The order's own `+8`/`+0xc`** (item 4797): every
            // `AttackOrder` carries its pair, which the dump prints per
            // order; the unit's copy names the last attack added and
            // read a `QUEUE_LAST` append's target onto the head.
            Body::Attack(a) => a
                .target
                .map(|(ox, whom, _)| (i64::from(whom), i64::from(ox))),
            // A `TradeOrder`'s `(o, who)` at `+0x8` name a **city**, not
            // an object of the unit lists this compares — and the dump
            // prints the city's own centre object there, which
            // `build_ids` cannot resolve from a city index.
            Body::Trade(_) => None,
            // A `CastOrder` for the transport spell is untargeted
            // (`docs/TRANSPORT.md` §6): its `(o, who)` are `(-1, -1)`.
            // A `GuardOrder`'s `(o, who)` is the escorted unit, always a
            // squad's captain (`docs/ORDERS.md` §24).
            Body::Guard(g) => self.unit_ids_dead_or_alive(g.target),
            // A `FollowOrder`'s `(o, who)` is the leader the command named
            // (`docs/ORDERS.md` §28).
            Body::Follow(f) => self.unit_ids_dead_or_alive(f.target),
            // A `StrafeOrder`'s `(o, who)` is the strike's target, and
            // `(-1, -1)` on a flight home (`docs/ORDERS.md` §32).
            Body::Strafe(s) => match s.target? {
                sim::combat::Obj::Unit(u) => self.unit_ids_dead_or_alive(u),
                sim::combat::Obj::Building(b) => self.build_ids(b),
            },
            // An `AttackGroundOrder` is a `UnitOrder`, not a
            // `TargetOrder`: it holds a point, and the dump prints no
            // `ox/whom` for it (`docs/COMBAT.md` §57).
            // A `GroupPatrolOrder` is a `UnitOrder` with two points and a
            // `GROUPORDER` row; no `TARGETORDER` (`docs/ORDERS.md` §27).
            // An `AirPatrolOrder` is a `PatrolOrder` and an `AirOrder`: a
            // point, a home, no `TARGETORDER` (`docs/ORDERS.md` §34).
            // An `AirAttackGroundOrder` is the ground order's point and an
            // `AirOrder`'s home: no `TARGETORDER` either (item 1050).
            Body::Move(_)
            | Body::Cast(_)
            | Body::AttackGround(_)
            | Body::Patrol(_)
            | Body::AirPatrol(_)
            | Body::AirAttackGround(_)
            | Body::Think => None,
        }
    }
}

/// Fills `init`'s checksum trace and height grid from the first sibling
/// dump that has each, when `init` itself has none (see [`run_traced`]).
/// Whether two dumps opened on the same board: every starting building, by
/// owner, object number and position. It is the test a *terraformed* field
/// needs — [`Initial::heights`] is the grid after `Wall::init` has flattened
/// each footprint, so a sibling that placed its buildings elsewhere has a
/// different table however well its map seed matches.
/// Whether two dumps' lobbies are one game's: every `GAMEINFO` field equal,
/// or either dump without the block (item 979).
pub(crate) fn same_lobby(a: &Initial, b: &Initial) -> bool {
    a.game_info.is_empty() || b.game_info.is_empty() || a.game_info == b.game_info
}

pub(crate) fn same_start(a: &Initial, b: &Initial) -> bool {
    let key = |i: &Initial| -> Vec<(i64, i64, i64, i64)> {
        let mut v: Vec<(i64, i64, i64, i64)> = i
            .builds
            .iter()
            .map(|b| (b.who, b.o, b.pos.x, b.pos.y))
            .collect();
        v.sort_unstable();
        v
    };
    !a.builds.is_empty() && key(a) == key(b)
}

/// **The pasture's five, from the run's own trace.**
///
/// Every other input the harness stands its roster up from is a dump's;
/// this one cannot be, because owner 9 is in no dump block at all and the
/// three draws that place each animal are spent inside
/// `Setup::build_empire` (`docs/SYNC.md` §3.11). A trace that reached the
/// setup carries them, and [`crate::trace::Trace::add_animals`] reads them
/// back out of the seeds the records hold; a windowed trace carries
/// nothing and the simulation keeps its stand-in.
pub fn borrow_pasture(init: &mut Initial<'_>, tr: &crate::trace::Trace) {
    if init.pasture.is_empty() {
        init.pasture = tr.add_animals();
    }
}

/// A `WORLD` block's leading scalars — `forest_size` through
/// `colonized_territory_limit_city`, the fields `WorldData::log_data`
/// writes at every detail — up to the first bare line.
fn world_scalars<'w>(world: &'w [(&str, &str)]) -> &'w [(&'w str, &'w str)] {
    let n = world
        .iter()
        .position(|(_, v)| v.is_empty())
        .unwrap_or(world.len());
    &world[..n]
}

pub fn borrow_from_siblings<'a, 'b: 'a>(init: &mut Initial<'a>, siblings: &[&Initial<'b>]) {
    if init.checksums.is_empty()
        && let Some(s) = siblings.iter().find(|s| !s.checksums.is_empty())
    {
        init.checksums = s.checksums.clone();
    }
    // **The map itself**, on the same terms as the heights.
    // `WorldData::log_data` writes the cells and the per-tile masks only at
    // `WORLD ≥ 5`; a capture taken for another category — run6 is
    // `BUILDS=7` — writes the block's seventeen scalars and stops. On such
    // a world every cell is region-less and every tile reads back `mask 0`,
    // so `has_gather_access` is false everywhere and no woodcutter can ever
    // choose a tile: a gap in the *capture* that reads exactly like a gap in
    // the mechanic.
    //
    // The gate is those seventeen scalars. They are the map seed, the
    // extent, the eight totals the generator wrote and the territory limits;
    // a sibling whose block opens with the same values, field for field,
    // generated the same map, and the rest of its block is therefore ours.
    // A sibling that disagrees anywhere contributes nothing.
    if !init.world.is_empty()
        && crate::gamelog::world_cells(&init.world).is_empty()
        && let Some(s) = siblings.iter().find(|s| {
            s.world.len() > init.world.len()
                && s.world[..init.world.len()]
                    .iter()
                    .zip(&init.world)
                    .all(|(a, b)| a == b)
        })
    {
        init.world = s.world.clone();
    }
    // **The heights are not the map's; they are the map *after* the setup
    // buildings.** `TerrainOut::terraform_for_building` flattens every
    // non-farm footprint out of `Wall::init`, before the first frame, so
    // two runs of the same seed, style and size whose starting buildings
    // stand anywhere else have different tables — and the difference is
    // not local to the footprints, because the border blend
    // `(h + mean) × 0.5` reaches a tile further and every later placement
    // compounds it.
    //
    // run3 is exactly that sibling: seed 12345, style 14, size 2 like
    // run10–14, but `GAME_RULES 0` rather than 1, and its grid differs
    // from run12's and run13's on **237 corners spread from (7, 83) to
    // (230, 163)** — over the human's own city as well as the AI's. It is
    // the first sibling in the list, so it is what the road search has
    // been reading, and a search whose climb term is a third of its cost
    // cannot survive that (`docs/ROADS.md` §7).
    //
    // The test is the starting buildings themselves: same owner, same
    // object number, same position, all of them.
    if init.heights.is_empty()
        && let Some(s) = siblings
            .iter()
            .find(|s| !s.heights.is_empty() && same_start(init, s))
    {
        init.heights = s.heights.clone();
    }
    // The `REGIONS` block travels with the map, on the map's own terms:
    // a sibling whose world block is ours generated the same regions.
    if init.regions.is_empty()
        && let Some(s) = siblings.iter().find(|s| !s.regions.is_empty())
    {
        init.regions = s.regions.clone();
    }
    if init.herds.is_empty()
        && let Some(s) = siblings.iter().find(|s| !s.herds.is_empty())
    {
        init.herds = s.herds.clone();
    }
    // The goods are the map's, laid down by the generator before frame 0
    // and never moved (`Objects::init_good@00653f30`), so a capture that
    // did not print them takes its sibling's exactly as it takes the cells.
    if init.goods.is_empty()
        && let Some(s) = siblings.iter().find(|s| !s.goods.is_empty())
    {
        init.goods = s.goods.clone();
    }
    // The goody boxes are the generator's too (`Objects::init_item`), and
    // their `ever_seen` is the sibling's as of its own block: the start
    // sibling's, which is the frame the walk starts from (item 3335).
    if init.items.is_empty()
        && let Some(s) = siblings.iter().find(|s| !s.items.is_empty())
    {
        init.items = s.items.clone();
    }
    // The placed mountains are the map generator's, like the cells, and on
    // the cells' terms: a sibling whose world block opens with the same
    // scalars — the map seed, the extent, the generator's totals — placed
    // the same ranges. The ranges are not the setup buildings', so the
    // heights' stricter test is not theirs.
    if init.mountains.is_empty()
        && let Some(s) = siblings.iter().find(|s| {
            !s.mountains.is_empty() && {
                let (a, b) = (world_scalars(&init.world), world_scalars(&s.world));
                !a.is_empty() && a == b
            }
        })
    {
        init.mountains = s.mountains.clone();
    }
    // The farm list is a `DUMP_ALL` block too, and it is the same map's
    // (`docs/SYNC.md` §3.6): which farm is the pasture does not depend on
    // the window the capture opened.
    if init.farms.is_empty()
        && let Some(s) = siblings.iter().find(|s| !s.farms.is_empty())
    {
        init.farms = s.farms.clone();
        // The 25 corner heights are the ground under the farm, so a farm
        // takes them only from a sibling whose own building of that `who`
        // and `o` stands where ours does, or not at all (item 4048): run10's
        // first sibling with a list is run3, the same map from another
        // start, whose farms stand elsewhere — run12, its own game, prints
        // the heights of the farms run10 holds.
        let at = |i: &Initial<'_>, who: i64, o: i64| {
            i.builds
                .iter()
                .find(|b| b.who == who && b.o == o)
                .map(|b| (b.pos.x, b.pos.y))
        };
        let own: Vec<Option<(i64, i64)>> =
            init.farms.iter().map(|f| at(init, f.who, f.o)).collect();
        for (f, here) in init.farms.iter_mut().zip(own) {
            f.heights = siblings
                .iter()
                .filter(|s| here.is_some() && at(s, f.who, f.o) == here)
                .find_map(|s| s.farms.iter().find(|g| g.who == f.who && g.o == f.o))
                .map(|g| g.heights.clone())
                .unwrap_or_default();
        }
    }
    // The per-frame words are only the same run's if the setup stream is:
    // a sibling's count from the trace's last word, so its own trace must
    // end where ours does (run3 is the map's `DUMP_ALL` but a different
    // start; run12 is run11's stream continued).
    // Every qualifying sibling contributes the frames it traced — run12's
    // 0–3 and run13's 94–103 together (`docs/SYNC.md` §5); the dump's own
    // word wins where two name the same frame.
    //
    // **And the lobby must be ours** (item 979). The setup stream does not
    // read the difficulty, so run347 — run53's game at Toughest — ends its
    // setup on run12's word, and run12's frame-0 word, one draw short of a
    // Toughest frame 0 (the spellcaster's coin, `docs/AI.md` §80.5), was
    // installed over ours: frame 1's eight `rand_int` rolls came out one
    // draw behind the trace's own seeds, and who=1's rush roll with them
    // (`docs/AI.md` §81). A sibling whose `GAMEINFO` differs from ours in
    // any field is another game past the setup; one either side lacks the
    // block for cannot be told apart and is taken, as before. The start
    // dump's figures are the setup's, so they still travel on the stream
    // alone.
    let ours = init.checksums.last().map(|c| c.seed);
    let games: Vec<bool> = siblings.iter().map(|s| same_lobby(init, s)).collect();
    for (s, same) in siblings
        .iter()
        .zip(&games)
        .filter(|(s, _)| !s.frame_seeds.is_empty() && s.checksums.last().map(|c| c.seed) == ours)
    {
        // The clocks travel with the words: a frame's guys from the sibling
        // that traced it, and the start dump's guys from any sibling of the
        // same stream — the same setup put the same figures on the map.
        if *same {
            for &(frame, word) in &s.frame_seeds {
                if !init.frame_seeds.iter().any(|(f, _)| *f == frame) {
                    init.frame_seeds.push((frame, word));
                }
            }
            for (frame, guys) in &s.frame_guys {
                if !init.frame_guys.iter().any(|(f, _)| *f == *frame) {
                    init.frame_guys.push((*frame, guys.clone()));
                }
            }
        }
        for su in &s.units {
            if !su.guys.iter().any(crate::gamelog::Guy::has_clock) {
                continue;
            }
            match init
                .units
                .iter_mut()
                .find(|u| u.who == su.who && u.o == su.o)
            {
                Some(u) if !u.guys.iter().any(crate::gamelog::Guy::has_clock) => {
                    u.guys = su.guys.clone();
                }
                // Gaia's animals, which a `UNITS`-level dump lists without
                // their clocks or not at all.
                None if su.who >= 8 => init.units.push(su.clone()),
                _ => {}
            }
        }
    }
    init.frame_seeds.sort_unstable();
    init.frame_guys.sort_by_key(|(f, _)| *f);
    // The lengths are art, the same on every dump of the install.
    for s in siblings {
        init.anim_lengths.extend(s.anim_lengths.iter().copied());
    }
    init.anim_lengths.sort_unstable();
    init.anim_lengths.dedup();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **`get_team`'s row** (item 5489; `LeaderData::get_team@006ec040:17`):
    /// a seat with a dropped row (`flags & 0x10`) and a live one after it
    /// reads the live one, and so with the live one first; with none live
    /// the last active row; with none active row 0. Then the team each
    /// seat's tree reads. Seen red with the last row naming the seat, as it
    /// stood, and `build_sim`'s half with its call left out.
    #[test]
    fn a_seat_s_team_is_the_row_get_team_reads() {
        let row = |who, flags, team| vec![("who", who), ("flags", flags), ("team", team)];
        let rows = [
            row("0", "7", "2"),
            row("1", "1", "1"),
            row("1", "17", "3"),
            row("2", "17", "3"),
            row("2", "65", "0"),
            row("3", "0", "1"),
        ];
        let team = |who| team_row(&rows, who).and_then(|p| player_int(p, "team"));
        assert_eq!([0, 1, 2, 3].map(team), [Some(2), Some(1), Some(0), Some(2)]);
        assert_eq!(team_row(&[], 0), None);
    }

    /// **A game built from a dump's start block gives each seat its team**
    /// (item 5489, 5454a): `build_sim` never wrote it, so a `GAME_RULES` 8
    /// dump opened every seat as a defender.
    #[test]
    fn a_game_built_from_a_dump_seats_its_teams() {
        let Some(i) = install() else {
            println!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let Some(path) = dump("gamelog-run1012-greatlakes-dutch-diff4-start.txt") else {
            println!("skipping: no run1012 dump");
            return;
        };
        let loaded = crate::load::load(&i).expect("the install loads");
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let init = log.initial().expect("the start block");
        let built = build_sim(&loaded, &init, Tuning::RON);
        let want: Vec<i32> = (0..built.sim.tech.len() as i64)
            .map(|w| {
                let p = team_row(&init.players, w).expect("a row");
                player_int(p, "team").expect("a team") as i32
            })
            .collect();
        let teams: Vec<i32> = built.sim.leaders.team.clone();
        assert!(want.iter().any(|t| *t != 0), "the dump has teams: {want:?}");
        assert_eq!(teams, want);
    }

    use crate::diff::testkit::*;
    use crate::gamelog::LeaderDump;
    use sim::ai::{MAKE_SLOTS, MakeObject};

    use crate::testenv::{dump, install};

    /// **The style's six territory limits are the start dump's** (item
    /// 3963, `docs/AI.md` §407, parked T71-4): `WorldData::log_data` prints
    /// `World +0x38..+0x4c` among the block's leading scalars, and the world
    /// the harness stands up carries all six — Nile Delta and Sea Power's
    /// player triple 48/8/8 (run1098, run1126), New World's colonized
    /// 32/4/4 (run1123); every other triple the rules' 44/4/4 — and the
    /// pinned lobby's start dump is the rules' on both, so the override is
    /// inert on it.
    #[test]
    fn the_style_s_six_territory_limits_are_the_start_dump_s() {
        let rules = [
            sim::core::tuning::Tuning::RON.territory_limit_base,
            sim::core::tuning::Tuning::RON.territory_limit_civic,
            sim::core::tuning::Tuning::RON.territory_limit_city,
        ];
        let carried = |init: &Initial<'_>| -> [i32; 6] {
            let (world, _) = world_from(&init.world, &[], &mut Vec::new());
            let l = world
                .territory_limits()
                .map_or([rules, rules], |l| [l.player, l.colonized]);
            [l[0][0], l[0][1], l[0][2], l[1][0], l[1][1], l[1][2]]
        };
        let printed = |init: &Initial<'_>| -> [i32; 6] {
            let get = |k: &str| -> i32 {
                init.world
                    .iter()
                    .find(|(key, _)| *key == k)
                    .and_then(|(_, v)| v.trim().parse().ok())
                    .unwrap_or_else(|| panic!("the start dump prints `{k}`"))
            };
            [
                get("player_territory_limit"),
                get("player_territory_limit_civic"),
                get("player_territory_limit_city"),
                get("colonized_territory_limit"),
                get("colonized_territory_limit_civic"),
                get("colonized_territory_limit_city"),
            ]
        };
        // The pinned lobby's siblings: every one that prints the six is the
        // rules' on both triples (448 of the 451 kept start dumps are).
        let inert = with_sibling_initials(|inits| {
            let mut n = 0;
            for init in inits.iter().filter(|i| {
                i.world
                    .iter()
                    .any(|(k, _)| *k == "colonized_territory_limit_city")
            }) {
                assert_eq!(printed(init), [44, 4, 4, 44, 4, 4], "a pinned sibling");
                assert_eq!(carried(init), [44, 4, 4, 44, 4, 4], "a pinned sibling");
                n += 1;
            }
            n
        });
        eprintln!("{inert} pinned siblings print the rules' six");
        let styles = [
            (
                "gamelog-run1098-niledelta-cover1-clickfree-diagonal.txt",
                [48, 8, 8, 44, 4, 4],
            ),
            (
                "gamelog-run1123-newworld-cover1-clickfree-diagonal.txt",
                [44, 4, 4, 32, 4, 4],
            ),
            (
                "gamelog-run1126-atlanticseapower-cover1-clickfree-diagonal.txt",
                [48, 8, 8, 44, 4, 4],
            ),
        ];
        let mut read = 0;
        for (name, six) in styles {
            let Some(path) = dump(name) else {
                eprintln!("skipped: {name} is not on this machine");
                continue;
            };
            let text = crate::capture::read(std::path::Path::new(&path));
            let log = Log::parse(&text);
            let init = log.initial().expect("the start dump");
            assert_eq!(printed(&init), six, "{name}: the dump's six");
            assert_eq!(carried(&init), six, "{name}: the world's six");
            read += 1;
        }
        eprintln!("{read} of 3 styles' start dumps read");
    }

    /// **`World::analyze_map`'s tallies on eighteen maps** (item 4147,
    /// `docs/MAPGEN.md` §36): every start dump's `WORLD` record prints eight
    /// of the ten (`WorldData::log_data`: `forest_size` to `sea_resources`;
    /// the two region counts are not printed), and a world built from the
    /// dump's own cells, tiles and placed mountains, counted by the port,
    /// gives each of them. Fourteen styles' cover dumps, two East Indies
    /// maps, the fuzz game and Great Lakes: the sea arm (a non-`HALFLAND`
    /// `SANDY` or `OCEAN` cell) and the land arm are both exercised, and
    /// Southwest Mesa's 0 mountain cells and Himalayas' 523 bracket the tile
    /// arm. `total_metal` where the dump lays its ranges: run38's 18 (67)
    /// and run12's 13 (79).
    #[test]
    fn the_map_s_tallies_are_every_start_dump_s() {
        let Some(inst) = install() else { return };
        let loaded = crate::load::load(&inst).unwrap();
        let standard =
            crate::mapgen::standard_map_size(inst.root()).expect("rules.xml's Standard map size");
        const KEYS: [&str; 8] = [
            "forest_size",
            "mountain_size",
            "rock_size",
            "total_metal",
            "total_oil",
            "goodies",
            "land_resources",
            "sea_resources",
        ];
        let (mut read, mut metal) = (0, 0);
        for name in [
            "gamelog-run1098-niledelta-cover1-clickfree-diagonal.txt",
            "gamelog-run1099-amazon-cover1-clickfree-diagonal.txt",
            "gamelog-run1117-oldworld-cover1-clickfree-diagonal.txt",
            "gamelog-run1118-southwestmesa-cover1-clickfree-diagonal.txt",
            "gamelog-run1119-africanwateringhole-cover1-clickfree-diagonal.txt",
            "gamelog-run1120-mediterranean-cover1-clickfree-diagonal.txt",
            "gamelog-run1121-australianoutback-cover1-clickfree-diagonal.txt",
            "gamelog-run1122-warringstates-cover1-clickfree-diagonal.txt",
            "gamelog-run1123-newworld-cover1-clickfree-diagonal.txt",
            "gamelog-run1124-colonialpowers-cover1-clickfree-diagonal.txt",
            "gamelog-run1125-eastmeetswest-cover1-clickfree-diagonal.txt",
            "gamelog-run1126-atlanticseapower-cover1-clickfree-diagonal.txt",
            "gamelog-run1127-britishisles-cover1-clickfree-diagonal.txt",
            "gamelog-run1128-himalayas-cover1-clickfree-diagonal.txt",
            "gamelog-run1483-eastindies-information-melee-trace.txt",
            "gamelog-fuzz-424242-early.txt",
            "gamelog-run38-islands-start.txt",
            "gamelog-run12-dumpall-seeds.txt",
        ] {
            let Some(path) = dump(name) else {
                eprintln!("skipped: {name} is not on this machine");
                continue;
            };
            let text = crate::capture::read(std::path::Path::new(&path));
            let log = Log::parse(&text);
            let init = replay_initial(&log).expect("a start dump");
            let printed: Vec<i32> = KEYS
                .iter()
                .map(|k| {
                    init.world
                        .iter()
                        .find(|(n, _)| n == k)
                        .and_then(|(_, v)| v.trim().parse().ok())
                        .unwrap_or_else(|| panic!("{name}: the dump prints {k}"))
                })
                .collect();
            let built = build_sim(&loaded, &init, sim::core::tuning::Tuning::RON);
            let t = built.sim.map_analysis(standard).tallies;
            let ours = vec![
                t.forest_size,
                t.mountain_size,
                t.rock_size,
                t.total_metal,
                t.total_oil,
                t.goodies,
                t.land_resources,
                t.sea_resources,
            ];
            eprintln!(
                "{name}: printed {printed:?}, ours {ours:?}, {} mountains, player_reg {} resource_reg {}",
                built.sim.terrain.mountains.len(),
                t.player_reg,
                t.resource_reg
            );
            // `total_metal` counts the placed mountains, which a dump
            // carries only at its `MOUNTAINS` detail; without them the
            // world holds no range and the tally is not compared.
            let held = !built.sim.terrain.mountains.is_empty();
            for (k, key) in KEYS.iter().enumerate() {
                if *key == "total_metal" && !held {
                    continue;
                }
                assert_eq!(ours[k], printed[k], "{name}: {key}");
            }
            read += 1;
            metal += usize::from(held);
        }
        eprintln!("{read} of 18 start dumps' tallies read, {metal} with their mountains");
        assert!(metal > 0, "some dump's mountains check total_metal");
    }

    /// **The style's limits move the setup's borders to the original's**
    /// (item 3963, `docs/AI.md` §407): the start dump prints every cell's
    /// `who`/`who2` as the setup's `compute_all_territory` left them, and
    /// the harness's own setup recomputes them from the starting cities.
    /// Each style's dump is stood up twice — with its six limits, and with
    /// the six struck from the block so the world reads the rules' 44/4/4 —
    /// and both owners are compared on every cell.
    #[test]
    fn the_style_s_limits_give_the_start_dump_s_owners() {
        let Some(inst) = install() else { return };
        let loaded = crate::load::load(&inst).unwrap();
        let six = [
            "player_territory_limit",
            "player_territory_limit_civic",
            "player_territory_limit_city",
            "colonized_territory_limit",
            "colonized_territory_limit_civic",
            "colonized_territory_limit_city",
        ];
        let owner = |w: i64| match w {
            -2 => sim::world::Owner::Ambiguous,
            w if (0..=255).contains(&w) => sim::world::Owner::Player(w as sim::Player),
            _ => sim::world::Owner::None,
        };
        let mut got = Vec::new();
        for name in [
            "gamelog-run1098-niledelta-cover1-clickfree-diagonal.txt",
            "gamelog-run1123-newworld-cover1-clickfree-diagonal.txt",
            "gamelog-run1126-atlanticseapower-cover1-clickfree-diagonal.txt",
        ] {
            let Some(path) = dump(name) else {
                eprintln!("skipped: {name} is not on this machine");
                continue;
            };
            let text = crate::capture::read(std::path::Path::new(&path));
            let log = Log::parse(&text);
            let init = log.initial().expect("the start dump");
            let cells = crate::gamelog::world_cells(&init.world);
            let xs = init
                .world
                .iter()
                .find(|(k, _)| *k == "xs")
                .and_then(|(_, v)| v.trim().parse::<i32>().ok())
                .expect("xs");
            let wrong = |init: &Initial<'_>| -> (usize, usize) {
                let built = build_sim(&loaded, init, sim::core::tuning::Tuning::RON);
                let w = &built.sim.world;
                let mut n = (0, 0);
                for (i, c) in cells.iter().enumerate() {
                    let cell = sim::world::Cell::new(i as i32 % xs, i as i32 / xs);
                    if w.owner(cell) != owner(c.who) {
                        n.0 += 1;
                    }
                    if w.second(cell) != owner(c.who2) {
                        n.1 += 1;
                    }
                }
                n
            };
            let styled = wrong(&init);
            let mut rules = init.clone();
            rules.world.retain(|(k, _)| !six.contains(k));
            let plain = wrong(&rules);
            eprintln!(
                "{name}: who/who2 wrong — the style's six {styled:?}, the rules' {plain:?}, of {}",
                cells.len()
            );
            got.push((name, styled, plain));
        }
        // Every cell the original's setup owns, ours owns alike with the
        // style's six; the rules' triple was 110, 3 and 90 `who` cells
        // short or over (no `who2` moves). New World's three are the
        // colonized 32 on a region no start stands in — the player region
        // keeps 44, so the bit `analyze_map` sets is what holds them.
        for (name, styled, plain) in got {
            assert_eq!(styled, (0, 0), "{name}: the style's six");
            let want = match &name[..15] {
                "gamelog-run1098" => (110, 0),
                "gamelog-run1123" => (3, 0),
                _ => (90, 0),
            };
            assert_eq!(plain, want, "{name}: the rules' six");
        }
    }

    /// **The start permutation is replayed onto the first visit's state**
    /// (item 3849, `docs/GOLDEN.md` §153.1): run1482's setup trace holds
    /// 1,332,463,473 at `setup.cpp` 884 and 3,862,369,593 at the first
    /// `setup.cpp` 955, eight draws apart; the permutation they make is
    /// 3, 2, 5, 4, 7, 6, 1, 0, so who 2 is visited before who 1 and the
    /// human who 0 last — the order its `leaders.cpp` 13383/13457 brackets
    /// show (the third visit draws nothing). A state the replay misses is
    /// `None`, and two equal states drew no permutation.
    #[test]
    fn the_leaders_are_visited_in_the_start_permutation() {
        use crate::gamelog::Checksum;
        let ck = |file, line, seed| Checksum {
            n: 0,
            file,
            line,
            seed,
        };
        let run1482 = [
            ck("setup.cpp", 884, 1_332_463_473),
            ck("setup.cpp", 955, 3_862_369_593),
        ];
        assert_eq!(
            leader_visit_order(&run1482),
            Some(vec![3, 2, 5, 4, 7, 6, 1, 0])
        );
        let missed = [run1482[0], ck("setup.cpp", 955, 3_862_369_594)];
        assert_eq!(leader_visit_order(&missed), None);
        let still = [run1482[0], ck("setup.cpp", 955, 1_332_463_473)];
        assert_eq!(leader_visit_order(&still), Some((0..8).collect()));
        assert_eq!(leader_visit_order(&run1482[..1]), None, "no visit");
    }

    /// **A sibling's per-frame words are borrowed only from the same lobby**
    /// (item 979, `docs/AI.md` §81). The setup stream does not read the
    /// difficulty, so a Toughest capture and an Easiest sibling end their
    /// setups on one word — and the sibling's frame words are another
    /// game's. Before the gate, run12's frame-0 word was installed over
    /// run347's and put frame 1's rolls one draw behind. The start dump's
    /// figures are the setup's, and still travel on the stream alone.
    #[test]
    fn a_sibling_s_frame_words_are_borrowed_only_from_the_same_lobby() {
        let setup = crate::gamelog::Checksum {
            n: 9,
            file: "game.cpp",
            line: 5024,
            seed: 0x1234_5678,
        };
        let easiest = [("MAP_STYLE", "14"), ("DIFFICULTY", "0")];
        let toughest = [("MAP_STYLE", "14"), ("DIFFICULTY", "5")];
        let clocked = crate::gamelog::Guy {
            cur_anim: Some(1),
            cur_time: Some(0),
            end_time: Some(33),
            ..Default::default()
        };
        let sibling = Initial {
            game_info: easiest.to_vec(),
            checksums: vec![setup],
            frame_seeds: vec![(0, 0xb619_4ba1)],
            frame_guys: vec![(0, vec![])],
            units: vec![crate::gamelog::UnitDump {
                who: 1,
                o: 2,
                guys: vec![clocked],
                ..Default::default()
            }],
            ..Initial::default()
        };
        let ours = |info: &[(&'static str, &'static str)]| Initial {
            game_info: info.to_vec(),
            checksums: vec![setup],
            units: vec![crate::gamelog::UnitDump {
                who: 1,
                o: 2,
                ..Default::default()
            }],
            ..Initial::default()
        };

        let mut same = ours(&easiest);
        borrow_from_siblings(&mut same, &[&sibling]);
        assert_eq!(same.frame_seeds, [(0, 0xb619_4ba1)], "the same game's word");
        assert_eq!(same.frame_guys.len(), 1, "and its clocks");

        let mut other = ours(&toughest);
        borrow_from_siblings(&mut other, &[&sibling]);
        assert!(
            other.frame_seeds.is_empty(),
            "another lobby's word is not ours"
        );
        assert!(other.frame_guys.is_empty(), "nor its frames' clocks");
        assert_eq!(
            other.units[0].guys,
            [clocked],
            "the start dump's figures are the setup's, and travel"
        );
    }

    /// **A leader's opening unit set is its own nation's** — the ordering
    /// [`build_sim`] had wrong until 2026-09-04.
    ///
    /// `Loaded::sim` lays the starting position down as it builds the
    /// players, which is before this function has read a `LEADER` record,
    /// so every capture opened with its leaders' unit bits computed for
    /// `tribe = 0`. run53's AI is British (tribe 11) and its light
    /// infantry is the generic `Slingers`, whose `TRIBE_MASK` clears the
    /// Aztec bit; `Atl-Atls` is the Aztec variant and carries mask `0x1`.
    /// Before the fix the British AI owned `Atl-Atls` and not `Slingers`,
    /// which made `Slingers` `RESEARCHABLE` and put it in front of
    /// `Leader::upgrade_units` — two draws on frame 6779
    /// (`docs/TECH.md`, "The starting position is a function of the
    /// nation").
    ///
    /// This asserts the state rather than the frame, because the frame is
    /// four thousand ticks downstream of it and says nothing about why.
    #[test]
    fn a_leader_s_opening_units_are_its_own_nation_s() {
        let Some(inst) = install() else { return };
        let Some(path) = dump("gamelog-run53-greatlakes-24k-trace.txt") else {
            eprintln!("skipping: no run53 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let built = build_sim(&loaded, &log.initial().unwrap(), Tuning::RON);
        let tree = &built.sim.tables.tech_tree;
        let id = |name: &str| {
            tree.types
                .iter()
                .position(|d| d.name == name)
                .unwrap_or_else(|| panic!("no {name} in the tree"))
        };
        let (slingers, atlatls) = (id("Slingers"), id("Atl-Atls"));
        assert_eq!(tree.types[atlatls].tribe_mask, 1, "Atl-Atls is the Aztecs'");
        assert_eq!(
            tree.types[slingers].tribe_mask & 1,
            0,
            "and Slingers is not"
        );
        // Player 1 is the British AI, player 0 the Nubian human; neither
        // is the Aztecs, so neither owns Atl-Atls and both own Slingers.
        assert_eq!(built.sim.tech[1].tribe, 11, "run53's AI is British");
        for who in 0..2 {
            let p = &built.sim.tech[who];
            assert!(
                p.tech[slingers] && p.tech_at_start[slingers],
                "player {who} (tribe {}) does not start with Slingers",
                p.tribe
            );
            assert!(
                !p.tech[atlatls],
                "player {who} (tribe {}) starts with the Aztecs' Atl-Atls",
                p.tribe
            );
        }
    }

    #[test]
    fn player_count_is_the_highest_player_slot_plus_one() {
        assert_eq!(player_count(&initial()), 1);
        let mut i = initial();
        i.leaders.push(LeaderDump {
            who: 1,
            ..LeaderDump::default()
        });
        assert_eq!(player_count(&i), 2);
    }

    #[test]
    fn the_simulation_is_built_from_the_dump_and_idle_units_hold() {
        let Some(inst) = install() else { return };
        let loaded = crate::load::load(&inst).unwrap();
        let init = initial();
        let built = build_sim(&loaded, &init, Tuning::RON);
        assert_eq!(built.units.len(), 2);
        assert_eq!(built.units[0].kind, Some(19)); // the Scout
        assert_eq!(built.units[1].kind, Some(0)); // the Citizen
        assert_eq!(built.sim.units[built.units[1].unit].health, 40);
        assert_eq!(built.sim.units[built.units[0].unit].squad_size, 2);
        assert_eq!(built.sim.tech[0].tribe, 11);
        assert_eq!(built.sim.units[built.units[1].unit].movement.speed, 25);
        // Idle units stand still, so a frame that repeats the positions agrees.
        let frame = Frame {
            n: 1,
            units: init.units.clone(),
            ..Frame::default()
        };
        let mut built = built;
        built.sim.command().tick();
        let r = compare(&built, &frame, 1);
        assert_eq!(r.compared, 2);
        assert!(r.diverged.is_empty());
        // And a moved one is reported.
        let mut moved = frame.clone();
        moved.units[1].pos.x += 10;
        let r = compare(&built, &moved, 1);
        assert_eq!(r.diverged.len(), 1);
        assert_eq!(r.diverged[0].o, 1);
    }

    /// The census against the original's own leader record: run9's `FRAME 1`
    /// `LEADERDATA who 1` is the AI after its frame-0 sweep (`LEADERS=9`,
    /// `docs/ORACLE.md`), and the harness's frame 0 runs the same sweep on
    /// the same map (run9 carries the tiles). Every count the sweep writes
    /// is compared under its own name; the per-region arrays through
    /// `Built.region_map`. What is left out is named: `explored`
    /// (`check_explore`'s visibility recount is a seam), `reg_known_rares`
    /// (not compared here; its sum is, as `known_rares`, on the leader
    /// windows since item 327), `territory`/`reg_terr` (the
    /// territory pass is `docs/ATTRITION.md`'s and compared elsewhere).
    #[test]
    fn run9_s_frame_1_leader_record_is_the_census_after_the_sweep() {
        let Some(inst) = install() else { return };
        let Some(path) = dump("gamelog-run9-world6.txt") else {
            eprintln!("skipping: no gamelog-run9-world6.txt (set RON_GAMELOG_DIR)");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        // Run9 predates the trace and never had the heights; run11 (the
        // trace) and run3 (`DUMP_ALL`, the heights) are the same map.
        let texts = sibling_texts();
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let mut init = log.initial().unwrap();
        let logs: Vec<Log> = texts.iter().map(|t| Log::parse(t)).collect();
        let inits: Vec<Initial> = logs.iter().filter_map(|l| l.initial()).collect();
        let refs: Vec<&Initial> = inits.iter().collect();
        borrow_from_siblings(&mut init, &refs);
        // A sibling on disk that yields nothing is a reader bug, not a
        // reason to skip: the assertion below must not evaporate.
        if texts.len() == 4 {
            assert!(!init.checksums.is_empty(), "run11's trace was not read");
            assert!(!init.heights.is_empty(), "run3's height table was not read");
            assert_eq!(init.herds.len(), 13, "run12's herds were not read");
            assert_eq!(
                (init.herds[0].wx, init.herds[0].wy, init.herds[0].t),
                (22, 34, 408)
            );
            assert_eq!(
                &init.frame_seeds[..4],
                &[
                    (0, 0xb619_4ba1),
                    (1, 0x4554_ec0f),
                    (2, 0xab3b_035d),
                    (3, 0xc242_06bb)
                ],
                "run12's end-of-frame words"
            );
            assert_eq!(init.frame_seeds.len(), 14, "plus run13's ten, 94–103");
            assert_eq!(init.frame_seeds[4], (94, 0x5f8f_3d9d));
        }
        let traced = !init.checksums.is_empty() && !init.heights.is_empty();
        let mut built = build_sim(&loaded, &init, Tuning::RON);
        let theirs = log.leader_block(1, 1).expect("FRAME 1 LEADERDATA who 1");
        assert_eq!(theirs.int("peasants"), Some(5), "the record is level 9");

        // Frame 0: the sweep, which arms the step machine.
        built.sim.command().tick();
        let c = &built.sim.ai.ai[1].census;
        let scalars: [(&str, i32); 15] = [
            ("active", c.active),
            ("combat", c.combat),
            ("siege", c.siege),
            ("non_siege", c.non_siege),
            ("defense", c.defense),
            ("attack", c.attack),
            ("naval", c.naval),
            ("peasants", c.peasants),
            ("scholars", c.scholars),
            ("caras", c.caras),
            ("merchants", c.merchants),
            ("free_peasants", c.free_peasants),
            ("gatherers", c.gatherers),
            ("full_cities", c.full_cities),
            // `pop` is the city lifecycle's, not the sweep's, and it was
            // identically zero here until 2026-09-04 — `create_units`'
            // `base` and `research_techs`' are `pop × 1000 / city_num` and
            // `pop × 200 / city_num`, so every value either produced was
            // zero (`docs/AI.md` §27). It is in this list now because it
            // is in the record, which is the rule the widening ledger
            // exists for.
            ("pop", c.pop),
        ];
        let mut wrong = Vec::new();
        for (name, ours) in scalars {
            let t = theirs.int(name).unwrap_or(i64::MIN);
            if i64::from(ours) != t {
                wrong.push(format!("{name}: ours {ours} theirs {t}"));
            }
        }
        let arr = |key: &str| -> Vec<i64> {
            theirs
                .all(key)
                .iter()
                .map(|v| v.trim().parse().unwrap_or(0))
                .collect()
        };
        for (key, ours) in [
            ("filled_gather_slots[scan]", c.filled_gather_slots),
            ("escrow_rate[scan]", c.escrow_rate),
        ] {
            let t = arr(key);
            let o: Vec<i64> = ours.iter().map(|&v| i64::from(v)).collect();
            if t.len() >= 6 && o != t[..6] {
                wrong.push(format!("{key}: ours {o:?} theirs {:?}", &t[..6]));
            }
        }
        // `gather_slots` sums each finished gather building's `gather_max`:
        // the farms (flat, 1 each) and the woodcutter camp's five, surveyed
        // from its `gather_from` list by `crates/sim/src/economy/gather.rs`.
        let t = arr("gather_slots[scan]");
        let slots = built.sim.economy.ledgers[1].gather_slots;
        assert_eq!(i64::from(slots[0]), t[0], "food slots");
        assert_eq!(i64::from(slots[1]), t[1], "wood slots");
        // The home region: the dump's region 1 is the sim's region_map entry.
        let home_dump = theirs.int("home_reg").unwrap();
        let (_, home) = built
            .region_map
            .iter()
            .find(|(d, _)| *d == home_dump)
            .copied()
            .expect("the home region is in the map");
        for (key, ours) in [
            ("reg_active", &c.reg_active),
            ("reg_peasants", &c.reg_peasants),
            ("reg_free_peasants", &c.reg_free_peasants),
            ("reg_gatherers", &c.reg_gatherers),
            ("reg_gather_slots", &c.reg_gather_slots),
            ("reg_cities", &c.reg_cities),
            ("reg_pop", &c.reg_pop),
            ("reg_land", &c.reg_land),
            ("strategy", &c.strategy),
        ] {
            let t = arr(&format!("{key}[scan]"));
            let o = i64::from(sim::ai::Census::reg(ours, home));
            if t.get(home_dump as usize).copied() != Some(o) {
                wrong.push(format!(
                    "{key}[home]: ours {o} theirs {:?}",
                    t.get(home_dump as usize)
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "the census disagrees:\n  {}",
            wrong.join("\n  ")
        );

        // The sites (`compute_sites`, `docs/AI.md` §2.7): the record holds
        // ten `SITE`s, taken from the frame-1 record — the state after
        // frame 1, which is when the script first runs (its `city_placement`
        // would force a second pass through `place_city_with_cost`, but
        // only once City State is in, so at frame 1 both sides have the
        // frame-0 sweep's single pass). The sampler's stride is a
        // sync-stream draw; with run11's trace the harness's stream is the
        // original's, and with run3's heights the slide is the original's,
        // so the record's best site is asserted when both are on hand and
        // reported otherwise.
        built.sim.command().tick();
        let theirs_sites: Vec<(i64, i64, i64, i64)> = theirs
            .kids("SITE")
            .map(|s| {
                (
                    s.int("wx").unwrap_or(0),
                    s.int("wy").unwrap_or(0),
                    s.int("val").unwrap_or(0),
                    s.int("rank").unwrap_or(0),
                )
            })
            .collect();
        let ours_sites: Vec<(i32, i32, i32, i32)> = built.sim.ai.ai[1]
            .sites
            .iter()
            .map(|s| (s.wx, s.wy, s.val, s.rank))
            .collect();
        eprintln!(
            "sites — theirs: {theirs_sites:?}\n        ours:   {ours_sites:?}\n  site_mark theirs {:?} ours {}",
            theirs.int("site_mark"),
            built.sim.ai.ai[1].site_mark
        );
        if traced {
            let best_theirs = theirs_sites
                .iter()
                .max_by_key(|s| s.2)
                .map(|s| (s.0 as i32, s.1 as i32, s.2 as i32))
                .unwrap();
            let best_ours = ours_sites
                .iter()
                .max_by_key(|s| s.2)
                .map(|s| (s.0, s.1, s.2))
                .unwrap();
            assert_eq!(
                best_ours, best_theirs,
                "the best site (wx, wy, val), sampled on the original's stream"
            );

            // All ten, not just the best. The second reading
            // (`docs/audit/2026-08-25-ai.md`) found two site-layer claims
            // wrong that a best-site-only assertion cannot see — the ring's
            // centre (B4-k) and `Site::dist`'s clobber (B4-f) — so the
            // record is compared slot for slot. `dist` is included
            // deliberately: it carries the last enemy capital's
            // `distance / num_nations` whenever the enemy-capital loop runs,
            // which is a real output of the original and a real thing to
            // reproduce.
            let theirs_full: Vec<(i64, i64, i64, i64, i64)> = theirs
                .kids("SITE")
                .map(|s| {
                    (
                        s.int("wx").unwrap_or(0),
                        s.int("wy").unwrap_or(0),
                        s.int("val").unwrap_or(0),
                        s.int("rank").unwrap_or(0),
                        s.int("dist").unwrap_or(0),
                    )
                })
                .collect();
            let ours_full: Vec<(i64, i64, i64, i64, i64)> = built.sim.ai.ai[1]
                .sites
                .iter()
                .map(|s| {
                    (
                        i64::from(s.wx),
                        i64::from(s.wy),
                        i64::from(s.val),
                        i64::from(s.rank),
                        i64::from(s.dist),
                    )
                })
                .collect();
            let differing: Vec<String> = theirs_full
                .iter()
                .zip(ours_full.iter())
                .enumerate()
                .filter(|(_, (t, o))| t != o)
                .map(|(i, (t, o))| format!("slot {i}: theirs {t:?} ours {o:?}"))
                .collect();
            assert!(
                differing.is_empty(),
                "the ten site records differ (wx, wy, val, rank, dist):\n  {}",
                differing.join("\n  ")
            );
        }

        // The make list, all eleven slots and all ten fields (audit B7-f).
        // Nothing has written it yet at frame 1 — the script blocks the
        // producers for the whole opening — so this is the record
        // `Array<MakeObject>::init@0047d300` fills and `MakeList::clear`
        // rewrites, and the harness must start from the same one.
        let theirs_list = make_list_of(theirs);
        let ours_list = built.sim.ai.ai[1].make_list.list;
        assert_eq!(
            theirs_list
                .iter()
                .filter(|m| **m != MakeObject::EMPTY)
                .count(),
            0,
            "frame 1's list is untouched"
        );
        assert_list_eq("run9 frame 1", &theirs_list, &ours_list);
    }

    /// The sim's record of a dumped `MAKEOBJECT`, or the whole eleven.
    fn make_object(m: &crate::gamelog::MakeObjectDump) -> MakeObject {
        let i = |v: i64| i32::try_from(v).expect("a make-list field fits i32");
        MakeObject {
            t: i(m.t),
            val: i(m.val),
            escrow: i(m.escrow),
            city: i(m.city),
            up: i(m.up),
            o: i(m.o),
            num: i(m.num),
            cat: i(m.cat),
            wx: i(m.wx),
            wy: i(m.wy),
        }
    }

    fn make_list_of(leader: crate::gamelog::Block<'_>) -> [MakeObject; MAKE_SLOTS] {
        let v: Vec<MakeObject> = leader.make_list().iter().map(make_object).collect();
        v.try_into()
            .unwrap_or_else(|v: Vec<MakeObject>| panic!("{} MAKEOBJECTs, not eleven", v.len()))
    }

    /// Every slot, every field; the message names each slot that differs.
    fn assert_list_eq(
        what: &str,
        theirs: &[MakeObject; MAKE_SLOTS],
        ours: &[MakeObject; MAKE_SLOTS],
    ) {
        let differing: Vec<String> = theirs
            .iter()
            .zip(ours.iter())
            .enumerate()
            .filter(|(_, (t, o))| t != o)
            .map(|(i, (t, o))| format!("slot {i}:\n    theirs {t:?}\n    ours   {o:?}"))
            .collect();
        assert!(
            differing.is_empty(),
            "{what}: the eleven make-list records differ:\n  {}",
            differing.join("\n  ")
        );
    }

    /// The orderings of `n` items, by index.
    fn permutations(n: usize) -> Vec<Vec<usize>> {
        fn go(rest: Vec<usize>, head: Vec<usize>, out: &mut Vec<Vec<usize>>) {
            if rest.is_empty() {
                out.push(head);
                return;
            }
            for (i, &x) in rest.iter().enumerate() {
                let mut r = rest.clone();
                r.remove(i);
                let mut h = head.clone();
                h.push(x);
                go(r, h, out);
            }
        }
        let mut out = Vec::new();
        go((0..n).collect(), Vec::new(), &mut out);
        out
    }

    /// **The make list across a whole window, slot for slot** — every
    /// consecutive pair of `LEADERS=9` blocks in run18b (dump-frames
    /// 6374–6590) and run19 (8174–8191), all eleven slots and all ten fields
    /// (audit B7-f, the widening `SITES` got). The dump prints the list at
    /// the end of each frame, so a pair `(prev, next)` is one step of the
    /// production ladder (`docs/AI.md` §2.4), and each step is replayed with
    /// the simulation's own operation on `prev`'s record and compared to
    /// `next`'s:
    ///
    /// - **unchanged** — most frames; nothing to replay, counted.
    /// - **step 2's `clear`** — `next` is the init record throughout;
    ///   `MakeList::clear` on `prev` must produce it, which pins that the
    ///   clear rewrites all ten fields (`MakeList::clear@006c9db0`), not
    ///   `t` alone.
    /// - **a producer** (steps 3–7, 9, 10) — the entries `next` has that
    ///   `prev` lacks are the offers that landed; some ordering of them
    ///   through `MakeList::make_me` must reproduce `next` exactly. One
    ///   frame needs an offer the end state does not show: at dump-frame
    ///   8184 the second pass's `create_units` offered a merchant before
    ///   the scholar, and the scholar overwrote it at the head — the only
    ///   trace it leaves is the duplicate-clear of the merchant already at
    ///   slot 3. The offer is taken from the same producer's entry three
    ///   frames earlier.
    /// - **`make_stuff`** (steps 8 and 11) — the head's expiry walk and the
    ///   bought slots' own, with the seeds the trace recorded before each
    ///   `Random::get` (`docs/AI.md` §15.3, §15.6) and the bought slots'
    ///   `val /= 100`. The expiry writes `t` alone, so a cleared slot keeps
    ///   its `val`, and the compare sees it.
    ///
    /// The frames each class covers are asserted, so the test cannot pass
    /// by classifying everything as unchanged.
    #[test]
    fn run18b_and_run19_s_make_list_windows_replay_slot_for_slot() {
        let Some(inst) = install() else { return };
        let loaded = crate::load::load(&inst).unwrap();

        /// A `make_stuff` frame: the dump-frame that shows its result, the
        /// sync stream before its first draw, the slots whose `make_this`
        /// bought (the head first when it did), and the stream after.
        struct Expiry {
            frame: i64,
            seed: u32,
            bought: &'static [usize],
            after: u32,
        }
        let expiries = [
            // run18b, sim-frame 6383: the temple at the head and slot 8,
            // nothing bought; 61545 clears the head, 25792 keeps slot 8.
            Expiry {
                frame: 6384,
                seed: 0xc593_8177,
                bought: &[],
                after: 0xbb3f_64c1,
            },
            // sim-frame 6582: 17105 keeps the head, 1032 clears slot 8; the
            // citizen bought out of slot 5 (714 → 7) and 48595 keeps it.
            Expiry {
                frame: 6583,
                seed: 0x833a_ab7f,
                bought: &[5],
                after: 0x35dc_bdd4,
            },
            // run19, sim-frame 8182: the head (Coinage) bought and kept on
            // 11233, its duplicate at slot 4 cleared on 14808; the scholar
            // bought out of slot 1 and kept on 22883.
            Expiry {
                frame: 8183,
                seed: 0xa6d1_84cf,
                bought: &[0, 1],
                after: 0x78f6_5964,
            },
            // sim-frame 8185: a scholar at the head, cleared outright on a
            // roll (45911) that would have kept it anywhere else.
            Expiry {
                frame: 8186,
                seed: 0x3f5a_529d,
                bought: &[],
                after: 0x8244_b358,
            },
        ];
        // The offer the end state hides (dump-frame 8184): the merchant
        // `create_units` listed at slot 3 three frames earlier, re-offered
        // and overwritten at the head by the scholar that followed.
        let hidden: &[(i64, MakeObject)] = &[(
            8184,
            MakeObject {
                t: 61,
                val: 869_565,
                escrow: 1,
                city: 0,
                up: 0,
                o: -1,
                num: 1,
                cat: 4,
                wx: 0,
                wy: 0,
            },
        )];

        struct Window {
            file: &'static str,
            who: i64,
            clears: &'static [i64],
            producers: &'static [i64],
            make_stuffs: &'static [i64],
        }
        let windows = [
            Window {
                file: "gamelog-run18b-window-6374-6590.txt",
                who: 1,
                clears: &[6577],
                producers: &[6382, 6383, 6581, 6582],
                make_stuffs: &[6384, 6583],
            },
            Window {
                file: "gamelog-run19-window-8174-8192.txt",
                who: 1,
                clears: &[8177],
                producers: &[8179, 8180, 8181, 8182, 8184, 8185],
                make_stuffs: &[8183, 8186],
            },
        ];

        for w in &windows {
            let Some(path) = dump(w.file) else {
                eprintln!("skipping: no {} (set RON_GAMELOG_DIR)", w.file);
                return;
            };
            let text = crate::capture::read(&path);
            let log = Log::parse(&text);
            // The AI's list at the end of every frame that dumps it whole;
            // a block below level 9 (the quit's) has no MAKEOBJECTs and is
            // left out.
            let lists: Vec<(i64, [MakeObject; MAKE_SLOTS])> = log
                .frames()
                .into_iter()
                .filter_map(|(n, b)| {
                    let l = b.kids("LEADERDATA").find(|l| l.int("who") == Some(w.who))?;
                    let m = l.make_list();
                    assert!(
                        m.is_empty() || m.len() == MAKE_SLOTS,
                        "{n}: {} slots",
                        m.len()
                    );
                    (m.len() == MAKE_SLOTS).then(|| (n, make_list_of(l)))
                })
                .collect();
            assert!(
                lists.len() > 10,
                "{}: {} level-9 blocks",
                w.file,
                lists.len()
            );

            let (mut unchanged, mut clears, mut producers, mut make_stuffs) =
                (0usize, Vec::new(), Vec::new(), Vec::new());
            for pair in lists.windows(2) {
                let (_, prev) = pair[0];
                let (frame, next) = pair[1];
                let what = format!("{} dump-frame {frame}", w.file);
                if prev == next {
                    unchanged += 1;
                    continue;
                }
                if next.iter().all(|m| *m == MakeObject::EMPTY) {
                    let mut l = sim::ai::MakeList { list: prev };
                    l.clear();
                    assert_list_eq(&what, &next, &l.list);
                    clears.push(frame);
                    continue;
                }
                if let Some(e) = expiries.iter().find(|e| e.frame == frame) {
                    let mut s = loaded.sim(Tuning::RON, World::new(4, 4), 2);
                    let who = w.who as sim::Player;
                    s.ai.ai[w.who as usize].make_list.list = prev;
                    s.rng = sim::combat::Rng::new(e.seed);
                    // Step 3: the head's `make_this` demotes it before step
                    // 4's walk; step 6: each bought slot's `make_this`, then
                    // its own walk from that slot.
                    let head = prev[0];
                    let wi = w.who as usize;
                    if e.bought.contains(&0) {
                        s.ai.ai[wi].make_list.list[0].val /= 100;
                    }
                    let unc = s.expire_all(head.t as usize, true);
                    s.expire(who, head.t, 0, unc);
                    for &slot in e.bought.iter().filter(|&&k| k != 0) {
                        s.ai.ai[wi].make_list.list[slot].val /= 100;
                        let t = s.ai.ai[wi].make_list.list[slot].t;
                        let unc = s.expire_all(t as usize, false);
                        s.expire(who, t, slot, unc);
                    }
                    assert_eq!(
                        s.rng.seed, e.after,
                        "{what}: the walk's draw count, by the trace's seeds"
                    );
                    assert_list_eq(&what, &next, &s.ai.ai[wi].make_list.list);
                    make_stuffs.push(frame);
                    continue;
                }
                // A producer: the offers that landed, each once, in some
                // order — plus the one the end state hides.
                let mut offers: Vec<MakeObject> = Vec::new();
                for m in next.iter().filter(|m| m.t != -1 && !prev.contains(m)) {
                    if !offers.contains(m) {
                        offers.push(*m);
                    }
                }
                for (_, m) in hidden.iter().filter(|(f, _)| *f == frame) {
                    offers.push(*m);
                }
                assert!(!offers.is_empty(), "{what}: changed, and no new entry");
                let mut reproduced = Vec::new();
                for order in permutations(offers.len()) {
                    let mut l = sim::ai::MakeList { list: prev };
                    for &k in &order {
                        let m = offers[k];
                        l.make_me(m.t, m.val, m.escrow, m.cat, m.city, m.up, m.num, m.wx, m.wy);
                    }
                    if l.list == next {
                        reproduced.push(order.iter().map(|&k| offers[k].t).collect::<Vec<_>>());
                    }
                }
                eprintln!(
                    "{what}: {} offers {:?}; orders that reproduce it: {reproduced:?}",
                    offers.len(),
                    offers
                        .iter()
                        .map(|m| (m.t, m.val, m.cat))
                        .collect::<Vec<_>>()
                );
                assert!(
                    !reproduced.is_empty(),
                    "{what}: no ordering of the offers reproduces the record through make_me\n  prev {prev:?}\n  next {next:?}"
                );
                producers.push(frame);
            }
            eprintln!(
                "{}: {} blocks — {unchanged} unchanged, clears {clears:?}, producers {producers:?}, make_stuff {make_stuffs:?}",
                w.file,
                lists.len()
            );
            assert_eq!(clears, w.clears, "{}: the clear frames", w.file);
            assert_eq!(producers, w.producers, "{}: the producer frames", w.file);
            assert_eq!(
                make_stuffs, w.make_stuffs,
                "{}: the make_stuff frames",
                w.file
            );
        }
    }

    /// **The install's animation lengths against the dump's.**
    ///
    /// `crate::artdata` reads `unit_graphics.xml`, `anim_graphics.xml` and
    /// the `.bha` headers to say what every gaia type's slots are worth;
    /// `Log::anim_lengths` reads the same numbers back off a `DUMP_ALL`
    /// dump's `GUY` blocks. They are two independent oracles for one
    /// table, and this is what makes the reader's arithmetic — the key
    /// times in milliseconds, `round(times * 3 / 200)` — an assertion
    /// rather than a story.
    ///
    /// Run12 shows six of them: the three sheep pieces' `CHAR_DEFAULT`
    /// (90, 109, 250 — `Sheep Idle1`, `Idle3`, `Idle5`) and the three fish
    /// pieces' idles (170, 101, 116 — `Fish Idle1`, `Idle2`, `Idle3`). It
    /// is also what pins the `-TYPE<v>` suffix to the variant `(seed + o)
    /// % 3` picks, which is the one step of the chain neither file states
    /// outright.
    /// **A gaia figure's piece is `get_unit_gpiece`'s gaia arm** (item
    /// 4208): on three maps' start dumps, every gaia figure whose piece the
    /// dump prints holds the one [`sim::Sim::gaia_piece`] derives from the
    /// install's shipped variants — `(seed + o) % 3` walked down. Run1148's
    /// whales are the walk's witness: `HERDWHALES` ships `-TYPE0` alone, so
    /// all of them print 60075 whatever their `o`.
    #[test]
    fn a_gaia_figure_s_piece_is_the_gaia_arm_s() {
        let Some(inst) = install() else { return };
        let loaded = crate::load::load(&inst).unwrap();
        let mut seen = std::collections::BTreeMap::<i32, usize>::new();
        for name in [
            "gamelog-run12-dumpall-seeds.txt",
            "gamelog-run1148-eastindies-russian-modern-start.txt",
            crate::diff::third::SAHARA_START,
        ] {
            let Some(path) = dump(name) else {
                eprintln!("skipping: no {name} (set RON_GAMELOG_DIR)");
                return;
            };
            let text = crate::capture::read(&path);
            let log = Log::parse(&text);
            let init = log.initial().unwrap();
            let built = build_sim(&loaded, &init, Tuning::RON);
            let sim = &built.sim;
            for u in sim.units.iter().filter(|u| u.owner >= 8) {
                let Some(printed) = u.guys.first().map(|g| g.gpiece).filter(|&p| p >= 0) else {
                    continue;
                };
                assert_eq!(
                    sim.gaia_piece(u.type_index, u.index),
                    Some(printed),
                    "{name}: {}/{} (TypeIndex {:#x}): the dump's piece",
                    u.owner,
                    u.index,
                    u.type_index
                );
                *seen.entry(u.type_index).or_default() += 1;
            }
        }
        // The types the three dumps print a piece for, so a run that stops
        // printing one reads as a thinner check rather than a passing one.
        assert!(
            seen.get(&0x19c).is_some_and(|&n| n >= 4),
            "the whales, the walk's witness: {seen:?}"
        );
        eprintln!("gaia pieces checked by type: {seen:x?}");
    }

    #[test]
    fn the_install_s_gaia_lengths_match_the_dump_s() {
        let Some(inst) = install() else { return };
        let Some(path) = dump("gamelog-run12-dumpall-seeds.txt") else {
            eprintln!("skipping: no gamelog-run12-dumpall-seeds.txt (set RON_GAMELOG_DIR)");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        assert!(
            !loaded.gaia_lengths.is_empty(),
            "the install's graphics tables read"
        );
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let init = log.initial().unwrap();
        let built = build_sim(&loaded, &init, Tuning::RON);
        let sim = &built.sim;
        // Every gaia piece the dump named, and every length it showed for
        // it, against the install's own row.
        let mut checked = Vec::new();
        for (&(who, ty, sub, _), &piece) in &sim.roster.art.pieces {
            // Gaia is owners 8 and 9: the herds the map generator laid
            // down are 8 and the birds `Objects::process_all` hatches are
            // 9, which is why no dump has ever printed a bird.
            if who < 8 {
                continue;
            }
            let index = sim.tables.unit_types[ty].type_index;
            for (&(p, slot), &n) in &sim.roster.art.lengths {
                if p != piece {
                    continue;
                }
                let theirs = sim
                    .roster
                    .art
                    .gaia_lengths()
                    .get(&(index, sub, slot))
                    .copied();
                assert_eq!(
                    theirs,
                    Some(n),
                    "type {index:#x} variant {sub} slot {slot}: the dump says {n}, \
                     the install {theirs:?}"
                );
                checked.push((index, sub, slot, n));
            }
        }
        checked.sort_unstable();
        checked.dedup();
        // The sheep and the fish, by type and variant — named so a run
        // that stops showing them reads as a thinner check rather than as
        // a passing one.
        assert_eq!(
            checked,
            vec![
                (0x198, 0, sim::units::anim::DEFAULT, 90),
                (0x198, 1, sim::units::anim::DEFAULT, 109),
                (0x198, 2, sim::units::anim::DEFAULT, 250),
                (0x19b, 0, sim::units::anim::DEFAULT, 170),
                (0x19b, 0, sim::units::anim::IDLE1, 170),
                (0x19b, 0, sim::units::anim::IDLE2, 170),
                (0x19b, 0, sim::units::anim::IDLE3, 170),
                (0x19b, 1, sim::units::anim::DEFAULT, 101),
                (0x19b, 1, sim::units::anim::IDLE1, 101),
                (0x19b, 1, sim::units::anim::IDLE2, 101),
                (0x19b, 2, sim::units::anim::DEFAULT, 116),
                (0x19b, 2, sim::units::anim::IDLE1, 116),
                (0x19b, 2, sim::units::anim::IDLE3, 116),
            ],
            "the six lengths both oracles state"
        );
        // And the bird's two, which only the install has: no dump prints
        // owner 9's bird at all (`docs/SYNC.md` §3.9). *Bird Soar* is the
        // `CHAR_WALK` and *Bird Flap* the `CHAR_JOG`, and their wraps are
        // what run14's stream confirms.
        for v in 0..3u8 {
            assert_eq!(
                loaded.gaia_lengths.get(&(0x192, v, sim::units::anim::WALK)),
                Some(&31),
                "the bird's Bird Soar"
            );
            assert_eq!(
                loaded.gaia_lengths.get(&(0x192, v, sim::units::anim::JOG)),
                Some(&23),
                "the bird's Bird Flap"
            );
            assert_eq!(
                loaded
                    .gaia_lengths
                    .get(&(0x192, v, sim::units::anim::DEFAULT)),
                None,
                "and no idle at all, which is worth three frames"
            );
        }
    }

    /// **`Unit::init`'s stance, re-derived and checked against two maps'
    /// first blocks** — item 190.
    ///
    /// `UnitData::stance` is one byte that means four things, and this crate
    /// wrote a flat 1 into it on every unit it created until 2026-09-03.
    /// `Unit::init@00612100:282–309` asks the *type* which of the four kinds
    /// it carries (`UnitTypeData::get_stance_type@0061d350`) and then reads a
    /// different place for each — the player's options, the leader's flags,
    /// the lobby (`sim::units::stance`).
    ///
    /// Two captures print the whole table at their start block, and they
    /// agree object for object across two maps and two lobbies:
    ///
    /// | who | type | stance | why |
    /// | --- | --- | --- | --- |
    /// | 0 (human) | citizen, `0x32` | **0** | `Worker` → `leader_options.peasants`, and `init` leaves it 0 |
    /// | 1 (AI) | citizen, `0x32` | **1** | `Worker` → `(starting_resources == 8) + 1`, and the lobby is 1 |
    /// | 0 and 1 | scout, `0x45` | **1** | `Caster` → `!bit4`, and `init` leaves bit 4 clear |
    /// | 8 (gaia) | `407`/`411`/`412` | **0** | `None` → the `default:` arm |
    ///
    /// The human/AI split is the half that is easy to get backwards:
    /// `leader_flags & 4` is the **human** bit and it is the human that takes
    /// the option, so the branch a name would put on the player is the AI's.
    /// The leaders' own flags say so — run69's leader 0 is `176160775`
    /// (`… 111`, bit 2 set) and its leader 1 `176160787` (`… 10011`, clear).
    ///
    /// This asserts the derivation, not the seed: [`build_sim`] takes the
    /// dump's byte where the dump prints one, so a wrong rule cannot hide
    /// behind a right seed.
    #[test]
    fn init_stance_is_the_original_s_on_both_maps_first_blocks() {
        let Some(inst) = install() else { return };
        let loaded = crate::load::load(&inst).unwrap();
        let mut checked = 0usize;
        let mut seen_zero = 0usize;
        let mut seen_one = 0usize;
        for name in [
            "gamelog-run68-islands-citizenword.txt",
            "gamelog-run69-greatlakes-3k.txt",
        ] {
            let Some(path) = dump(name) else {
                eprintln!("skipping {name} (set RON_GAMELOG_DIR)");
                continue;
            };
            let text = crate::capture::read(&path);
            let log = Log::parse(&text);
            let init = log.initial().unwrap();
            let built = build_sim(&loaded, &init, Tuning::RON);
            for link in &built.units {
                // Gaia's two bands are `who` 8 and 9; the rule answers 0 for
                // them through the `None` arm, and the dump agrees, but the
                // leader table has no row for them.
                let Some(ty) = link.kind else { continue };
                let Some(them) = init
                    .units
                    .iter()
                    .find(|u| u.who == link.who && u.o == link.o)
                    .and_then(|u| u.stance)
                else {
                    continue;
                };
                let who = u8::try_from(link.who).unwrap_or(0);
                let ours = built.sim.init_stance(who, ty);
                assert_eq!(
                    i64::from(ours),
                    them,
                    "{name}: {}/{} (type_index {}) stance",
                    link.who,
                    link.o,
                    built.sim.tables.unit_types[ty].type_index
                );
                checked += 1;
                match them {
                    0 => seen_zero += 1,
                    1 => seen_one += 1,
                    _ => {}
                }
            }
        }
        if checked == 0 {
            eprintln!("skipping: no capture with a start block");
            return;
        }
        assert!(
            seen_zero > 0 && seen_one > 0,
            "a check that only ever sees one value is not checking the switch \
             ({checked} units, {seen_zero} at 0, {seen_one} at 1)"
        );
    }

    /// The personality block of one leader's start-of-game `LEADERDATA`
    /// (`LEADERS=9` under `[Start Game]`), by field name.
    fn personality_of<'a>(log: &'a Log<'a>, who: i64) -> Vec<(&'a str, i64)> {
        log.game()
            .expect("GAME")
            .kids("LEADERDATA")
            .find(|l| l.int("who") == Some(who))
            .and_then(|l| l.kid("PERSONALITY"))
            .expect("a PERSONALITY block")
            .fields()
            .filter_map(|(k, v)| Some((k, v.trim().parse().ok()?)))
            // The 24 ints; what follows is the next sibling's fields at the
            // same indent, which the parser records on both candidates.
            .take(24)
            .collect()
    }

    fn personality_fields(p: &sim::ai::Personality) -> Vec<(&'static str, i64)> {
        vec![
            ("rush", p.rush.into()),
            ("cities", p.cities.into()),
            ("upgrades", p.upgrades.into()),
            ("arms", p.arms.into()),
            ("army", p.army.into()),
            ("army_size", p.army_size.into()),
            ("raid", p.raid.into()),
            ("invade", p.invade.into()),
            ("target", p.target.into()),
            ("strategy", p.strategy.into()),
            ("raze", p.raze.into()),
            ("spells", p.spells.into()),
            ("forts", p.forts.into()),
            ("nukes", p.nukes.into()),
            ("air", p.air.into()),
            ("naval", p.naval.into()),
            ("market", p.market.into()),
            ("scouts", p.scouts.into()),
            ("civilians", p.civilians.into()),
            ("early_army", p.early_army.into()),
            ("friendly_human", p.friendly_human.into()),
            ("alliance_human", p.alliance_human.into()),
            ("friendly_ai", p.friendly_ai.into()),
            ("alliance_ai", p.alliance_ai.into()),
        ]
    }

    /// Run11 (`gamelog-run11-checksum.txt`, 2026-08-24, the run9/run10
    /// lobby with `check_all_level=14` and `[Misc Logging] CHECKSUM=2`): the
    /// setup path's own sync trace — 146 `say_checksum` records from
    /// `init_rules_and_teams` to the end of `Game::init`, each with the
    /// sync stream's state (`docs/ORACLE.md`, "The setup path's checksum
    /// trace is the RNG state"). Three pins. The trace starts at the lobby
    /// seed. The AI's `Leader::init` bracket is exactly the personality
    /// roll: `Personality::roll` from its near end reproduces the record's
    /// own `PERSONALITY` block field for field **and** lands on the far
    /// end — twenty draws, the original's count. And the last record is the
    /// state entering frame 0, which `build_sim` now installs.
    #[test]
    fn run11_s_checksum_trace_pins_the_setup_stream() {
        let Some(inst) = install() else { return };
        let Some(path) = dump("gamelog-run11-checksum.txt") else {
            eprintln!("skipping: no gamelog-run11-checksum.txt (set RON_GAMELOG_DIR)");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let c = log.checksums();
        assert_eq!(c.len(), 146, "every accepted call site printed its seed");
        assert_eq!(
            (c[0].file, c[0].line, c[0].seed),
            ("game.cpp", 6136, 12345),
            "the trace opens at the lobby seed"
        );
        let brackets = personality_brackets(&c);
        assert_eq!(
            brackets,
            vec![(0x9991b076, 0xf2299eda)],
            "one computer leader, one roll"
        );
        // Twenty draws between the two checkpoints, counted on the LCG.
        let mut r = sim::combat::Rng::new(0x9991b076);
        let mut n = 0;
        while r.seed != 0xf2299eda && n < 1000 {
            r.roll();
            n += 1;
        }
        assert_eq!(
            n, 20,
            "the original's personality roll draws twenty times here"
        );
        assert_eq!(
            c.last().map(|l| (l.file, l.line, l.seed)),
            Some(("game.cpp", 5024, 0x3bd39ae9)),
            "the state entering frame 0"
        );

        let built = build_sim(&loaded, &log.initial().unwrap(), Tuning::RON);
        assert!(
            built
                .notes
                .iter()
                .any(|n| n.contains("landing on 0xf2299eda as the original did")),
            "the roll's draw count matches the trace: {:?}",
            built.notes
        );
        assert_eq!(
            personality_fields(&built.sim.ai.ai[1].pers),
            personality_of(&log, 1),
            "the personality, rolled from the original's own state, is the original's"
        );
        assert_eq!(built.sim.rng.seed, 0x3bd39ae9, "seeded for frame 0");
    }

    /// **The production step machine's ladder, against the original's own
    /// function coverage** (`docs/AI.md` §2.4, §25 — item 160, 2026-09-02).
    ///
    /// `Leader::production_ai`'s switch runs one step a frame and steps 3–7
    /// are the five producers. Nothing on this side had ever said *when*
    /// the original reaches them, and the question came up as a defect
    /// report: `Sim::building_value` is not entered on any of run58's 5,201
    /// frames, so the AI's make list can never ask for a gathering
    /// building there.
    ///
    /// **It is not a defect. The original does not reach them either.**
    /// The script at step 1 answers `BLOCK_ON_THIS` on every sweep for as
    /// long as it is live, and `BLOCK_ON_THIS` clears the machine — so the
    /// ladder never leaves step 1 until the script *ends*, and the shipped
    /// opening runs for two hours of game time. The trace's HIT records
    /// say so exactly: a whole-run capture arms every function once, so
    /// each of these addresses carries the frame the original first entered
    /// it on, and there is one for every producer.
    ///
    /// | | East Indies (run54) | Great Lakes (run53) |
    /// | --- | --- | --- |
    /// | `production_ai_setup` (step 2) | 9977 | 6377 |
    /// | `found_cities` (step 3) | — already 576 — | — |
    /// | `research_techs` (step 4) | 9979 | 6379 |
    /// | `upgrade_units` (step 5) | 9980 | 6380 |
    /// | `create_units` (step 6) | 9981 | 6381 |
    /// | `create_buildings` (step 7) | **9982** | **6382** |
    ///
    /// Five consecutive frames with **one gap**, and the gap is step 3 —
    /// `found_cities`, which was entered at frame 576 already and so has no
    /// second HIT. That is §2.4's ladder read straight off the original,
    /// and the 576 is the second half of the finding: `found_cities` and
    /// `make_stuff` are reached there by
    /// `ScenarioFuncSet::place_city_with_cost`, the **script's** own host
    /// function, not by steps 3 and 8. Every producer entry before the
    /// script ends is the script's.
    ///
    /// **What it means for the queue.** `create_buildings` — and with it
    /// the whole make-list road, `building_value`, `gather_value`, the
    /// `ter` gate and `oil_patches` — is first driven at 9982 on East
    /// Indies and 6382 on Great Lakes, which is 4,606 and 4,580 frames past
    /// each map's word. Nothing in that block can move either headline
    /// until the word reaches it, and no dump on disk is long enough to
    /// compare it: run58, the longest, stops at 5,201.
    #[test]
    fn the_producers_are_not_reached_until_the_ai_script_ends() {
        let (Some(east), Some(lakes)) = (trace("rontrace-run54.log"), trace("rontrace-run53.log"))
        else {
            eprintln!("skipping: no run53/run54 trace (set RON_GAMELOG_DIR)");
            return;
        };
        // `Leader::` unless said otherwise; the export's own addresses.
        const PRODUCTION_AI: u32 = 0x006c_1960;
        const PRODUCTION_AI_SETUP: u32 = 0x006c_83e0;
        const FOUND_CITIES: u32 = 0x006c_7a60;
        const RESEARCH_TECHS: u32 = 0x006c_6ba0;
        const UPGRADE_UNITS: u32 = 0x006c_6430;
        const CREATE_UNITS: u32 = 0x006c_40a0;
        const CREATE_BUILDINGS: u32 = 0x006c_1be0;
        const MAKE_STUFF: u32 = 0x006c_8af0;
        const PLAN_STRATEGY: u32 = 0x006b_9620;
        const STRATEGY_ALL: u32 = 0x006e_d430;
        /// `ScenarioFuncSet::place_city_with_cost` — the script's.
        const PLACE_CITY: u32 = 0x009f_5860;

        for (name, t, ladder) in [
            ("run54", &east, [9977, 9979, 9980, 9981, 9982]),
            ("run53", &lakes, [6377, 6379, 6380, 6381, 6382]),
        ] {
            let at = |va: u32| t.first_entry(va);
            assert_eq!(at(STRATEGY_ALL), Some(0), "{name}: the sweep is frame 0's");
            assert_eq!(at(PLAN_STRATEGY), Some(0), "{name}: and so is its caller");
            assert_eq!(
                at(PRODUCTION_AI),
                Some(1),
                "{name}: the machine is armed on frame 0 and runs on frame 1"
            );
            // The script's own producer calls, long before the ladder.
            assert_eq!(at(PLACE_CITY), Some(576), "{name}: the script's city");
            assert_eq!(
                (at(FOUND_CITIES), at(MAKE_STUFF)),
                (Some(576), Some(576)),
                "{name}: reached by `place_city_with_cost`, not by steps 3 and 8"
            );
            // And the ladder itself, one step a frame.
            let steps = [
                ("production_ai_setup", PRODUCTION_AI_SETUP),
                ("research_techs", RESEARCH_TECHS),
                ("upgrade_units", UPGRADE_UNITS),
                ("create_units", CREATE_UNITS),
                ("create_buildings", CREATE_BUILDINGS),
            ];
            for (i, (label, va)) in steps.iter().enumerate() {
                assert_eq!(
                    at(*va),
                    Some(ladder[i]),
                    "{name}: {label} is first entered on frame {}",
                    ladder[i]
                );
            }
        }

        // And the capture the report came from is a third of the way there.
        let Some(run58) = trace("rontrace-run58.log") else {
            return;
        };
        assert_eq!(
            run58.first_entry(CREATE_BUILDINGS),
            None,
            "run58 is 5,201 frames and the ladder does not leave step 1 until 9977"
        );
        assert_eq!(run58.first_entry(PRODUCTION_AI_SETUP), None, "nor step 2");
        assert_eq!(
            (
                run58.first_entry(FOUND_CITIES),
                run58.first_entry(MAKE_STUFF)
            ),
            (Some(576), Some(576)),
            "run58 is run54's game, and its script buys a city on the same frame"
        );

        // **And the dump says it from the other side.** run18b is run53's
        // own game with a `LEADERS=9` window over the very frames the
        // coverage dates, so the two instruments lie on each other: a
        // `FRAME n` block is the end of sim-frame n − 1, and the ladder
        // starts on the frame after `prod_script_run` falls.
        let Some(run18b) = dump("gamelog-run18b-window-6374-6590.txt") else {
            return;
        };
        let text = crate::capture::read(&run18b);
        let log = Log::parse(&text);
        let at = |sim_frame: i64| -> (i64, i64) {
            let b = log
                .leader_block(sim_frame + 1, 1)
                .expect("run18b's window covers it");
            (
                b.int("production_step").expect("production_step"),
                b.int("prod_script_run").expect("prod_script_run"),
            )
        };
        assert_eq!(at(6375), (1, 1), "the sweep arms the machine, script live");
        assert_eq!(at(6376), (2, 0), "SCRIPT_DONE: the script is dropped here");
        assert_eq!(at(6377), (3, 0), "and step 2 — production_ai_setup — ran");
        assert_eq!(at(6378), (4, 0));
        assert_eq!(
            at(6379),
            (5, 0),
            "one producer a frame, as run53's HITs date"
        );
    }
}
