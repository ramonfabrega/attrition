//! End-to-end tests for cities and buildings — `docs/CITIES.md` — run through
//! the harness against the mechanics already there: territory, production,
//! combat, the tech tree's availability.

use super::*;
use crate::cities::build::{BuildType, Ident, flags};
use crate::cities::city::{PlaceFail, capture_value, health_level};
use crate::cities::place::Blocked;
use crate::combat::Obj;
use crate::orders::Coll;
use crate::units::garrison::{GarrisonRefused, UnitTraits};
use crate::world::{UNITS_PER_CELL, cell, tile};

#[path = "cities/tests/defeated_ally.rs"]
mod defeated_ally;
#[path = "cities/tests/forbidden_city.rs"]
mod forbidden_city;

const TILE: i32 = world::UNITS_PER_TILE;

fn tile_pos(tx: i32, ty: i32) -> Pos {
    Pos::new(tx * TILE + TILE / 2, ty * TILE + TILE / 2)
}

/// A 16×16-cell (64×64-tile) land world, two players at war, both rich.
fn world_sim() -> Sim {
    let mut w = World::new(16, 16);
    w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(15, 15));
    let mut sim = Sim::new(Tuning::RON, w, 2);
    sim.declare_war(0, 1);
    for l in &mut sim.economy.ledgers {
        l.bucket = [10_000; economy::RESOURCES];
    }
    sim
}

#[allow(clippy::too_many_arguments)]
fn bt(
    ident: Ident,
    from: Option<usize>,
    flag: &str,
    xs: i32,
    ys: i32,
    job: i32,
    hits: i32,
    garrison: i32,
) -> BuildType {
    BuildType {
        ident,
        from,
        x_size: xs,
        y_size: ys,
        flags: flags::parse(flag),
        job_time: job,
        hits,
        garrison_max: garrison,
        price: crate::economy::cost::Price {
            kind: crate::economy::cost::Kind::Building,
            // `BUILD_COST_FACTOR` is ten: a hundred timber.
            ..crate::economy::cost::Price::free().with_base(economy::Resource::Timber, 10)
        },
        ..BuildType::default()
    }
}

/// The shipped rows this mechanic's tests lean on, by index.
struct Types {
    village: usize,
    town: usize,
    metropolis: usize,
    barracks: usize,
    farm: usize,
    library: usize,
    market: usize,
    temple: usize,
    senate: usize,
    granary: usize,
    tower: usize,
    fort: usize,
}

fn install_types(sim: &mut Sim) -> Types {
    let village = sim.add_build_type(bt(Ident::Village, None, "ean", 7, 7, 600, 1200, 10));
    let town = sim.add_build_type(bt(Ident::Town, Some(village), "ean", 7, 7, 600, 2500, 15));
    let metropolis = sim.add_build_type(bt(
        Ident::Metropolis,
        Some(town),
        "ean",
        7,
        7,
        600,
        5000,
        20,
    ));
    let barracks = sim.add_build_type(bt(Ident::Barracks, None, "ean", 4, 4, 420, 1200, 10));
    let mut farm = bt(Ident::Farm, None, "gda", 4, 4, 150, 400, 0);
    farm.flags |= flags::FLAT;
    let farm = sim.add_build_type(farm);
    let library = sim.add_build_type(bt(Ident::Library, None, "jam", 5, 5, 420, 1200, 0));
    let market = sim.add_build_type(bt(Ident::Market, None, "jam", 4, 4, 420, 1200, 10));
    let temple = sim.add_build_type(bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0));
    let senate = sim.add_build_type(bt(Ident::Senate, None, "jam", 4, 7, 500, 1200, 0));
    let granary = sim.add_build_type(bt(Ident::Granary, None, "ja", 5, 5, 1000, 1000, 0));
    let mut tower = bt(Ident::Tower, None, "ean", 2, 2, 1000, 750, 5);
    tower.attack = 12;
    tower.combat = Some(combat::Profile {
        attack: 12,
        max_range: 10,
        recharge: 30,
        base_arrows: 0,
        most_shots: 2,
        ..combat::Profile::default()
    });
    let tower = sim.add_build_type(tower);
    let fort = sim.add_build_type(bt(Ident::Fort, None, "ean", 5, 5, 2000, 2000, 10));
    Types {
        village,
        town,
        metropolis,
        barracks,
        farm,
        library,
        market,
        temple,
        senate,
        granary,
        tower,
        fort,
    }
}

fn citizen_type(village: usize) -> UnitType {
    UnitType {
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free().with_base(economy::Resource::Food, 20)
        },
        hits: 40,
        garrison: UnitTraits {
            trained_at: Some(village),
            ..UnitTraits::default()
        },
        ..UnitType::default()
    }
}

fn hoplite_type(barracks: usize) -> UnitType {
    UnitType {
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free().with_base(economy::Resource::Food, 40)
        },
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            max_range: 0,
            obj_masks: 0x20, // FOOT
            uber_size: 1,
            // `role & 0x10000`, as every soldier's row carries it: the
            // capture tally counts only an armed combat type (item 1099).
            combat_role: true,
            ..combat::Profile::default()
        },
        garrison: UnitTraits {
            fortify: true,
            trained_at: Some(barracks),
            ..UnitTraits::default()
        },
        ..UnitType::default()
    }
}

fn spawn(sim: &mut Sim, owner: Player, ty: usize, pos: Pos) -> usize {
    let index = i16::try_from(sim.units.len()).unwrap();
    let hits = sim.tables.unit_types[ty].hits;
    let mut u = Unit::new(owner, index, pos, hits);
    u.ty = Some(ty);
    u.kind = sim.tables.unit_types[ty].kind;
    // A citizen's speed and turning, so the walk to a site is the
    // original's 25 a frame.
    u.movement.speed = 25;
    u.movement.turning = movement::Turning {
        type_turn_speed: movement::degrees_to_angle(45).0,
        packed: false,
        instant_from_stop: true,
        wide_limit: false,
    };
    sim.add_unit(u)
}

/// Builds a placed building to completion the way the original does: one
/// builder's contribution a frame, until `activate`.
fn finish(sim: &mut Sim, b: usize) {
    let mut guard = 0;
    while !sim.buildings[b].active && sim.buildings[b].alive {
        sim.do_construct(b, 1_000_000);
        guard += 1;
        assert!(guard < 10, "a million a frame should finish anything");
    }
    sim.buildings[b].helpers = 0;
}

/// A city of player 0 at tile (32, 32), finished.
fn city_at(sim: &mut Sim, t: &Types, who: Player, tx: i32, ty: i32) -> (usize, usize) {
    let b = sim
        .place_building(who, t.village, tile_pos(tx, ty))
        .unwrap_or_else(|e| panic!("the city should place: {e:?}"));
    finish(sim, b);
    let c = sim.buildings[b].city.expect("a finished city has a record");
    (b, c)
}

// ----------------------------------------------------------------------
// Placement
// ----------------------------------------------------------------------

#[test]
fn the_first_city_is_a_foothold_and_the_second_keeps_its_distance() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    // Unowned ground, no city anywhere: the foothold.
    assert_eq!(
        sim.blocked_site(Some(0), t.village, tile_pos(32, 32), None),
        Blocked::Clear
    );
    let b = sim.place_building(0, t.village, tile_pos(32, 32)).unwrap();
    assert!(!sim.buildings[b].started && !sim.buildings[b].active);
    // The placed ghost already counts for spacing and for the foothold.
    assert_eq!(
        sim.blocked_site(Some(0), t.village, tile_pos(50, 32), None),
        Blocked::CityDistance,
        "18 tiles away is inside CITY_SPACING"
    );
    assert_eq!(
        sim.blocked_site(Some(0), t.village, tile_pos(56, 32), None),
        Blocked::CityDistance,
        "exactly 24 tiles is still refused: the test is <="
    );
    assert_eq!(
        sim.blocked_site(Some(0), t.village, tile_pos(57, 32), None),
        Blocked::Territory,
        "25 tiles is far enough, but a second city in the region needs friendly ground"
    );
    // The placement was paid for.
    assert_eq!(sim.economy.ledgers[0].bucket[1], 10_000 - 100);
    // Another player's unstarted ghost does not count against us.
    assert_eq!(
        sim.blocked_site(Some(1), t.village, tile_pos(50, 32), None),
        Blocked::Clear
    );
}

/// **A city that finishes keeps the disk its site laid** (item 5188,
/// `docs/RECGAME.md` §70): `Build::activate`'s city arm goes from
/// `Cities::init_city` to `City::find_buildings` and masks nothing, so a
/// tile an unmask cleared out of the site's disk stays clear. Who 1's
/// city `1/2044` on run2348's 6286: ours laid its disk again and set 46
/// tiles theirs left clear.
#[test]
fn a_finished_city_keeps_the_disk_its_site_laid() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let b = sim.place_building(0, t.village, tile_pos(32, 32)).unwrap();
    sim.do_construct(b, 1);
    assert!(sim.buildings[b].started && !sim.buildings[b].active);
    let lens = tile_pos(32 + 10, 32).tile();
    assert!(
        sim.world.tile_mask(lens) & tile::CITY_RADIUS != 0,
        "the site laid its disk when it started"
    );
    sim.world.clear_tile_bits(lens, tile::CITY_RADIUS);
    finish(&mut sim, b);
    assert!(sim.buildings[b].active && sim.buildings[b].city.is_some());
    assert_eq!(
        sim.world.tile_mask(lens) & tile::CITY_RADIUS,
        0,
        "the finished city lays no disk of its own"
    );
    assert!(sim.world.tile_mask(tile_pos(32 + 9, 32).tile()) & tile::CITY_RADIUS != 0);
}

#[test]
fn a_finished_city_projects_territory_and_the_radius_mask() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    assert!(sim.buildings[b].active && sim.cities.cities[c].alive);
    assert_eq!(sim.cities.cities[c].race, Some(0));
    assert!(
        sim.cities.cities[c].capital,
        "the first city is the capital"
    );
    assert_eq!(sim.city_num(0), 1);
    // Territory: the cell under the city and its neighbours are player 0's.
    assert_eq!(sim.world.owner_at(tile_pos(32, 32)), Owner::Player(0));
    assert_eq!(sim.world.owner_at(tile_pos(20, 32)), Owner::Player(0));
    // The radius mask is the even circle: 20 tiles on the negative side,
    // 19 on the positive — the disc is centred on a tile corner.
    assert!(sim.world.tile_mask(tile_pos(32 - 20, 32).tile()) & tile::CITY_RADIUS != 0);
    assert!(sim.world.tile_mask(tile_pos(32 - 21, 32).tile()) & tile::CITY_RADIUS == 0);
    assert!(sim.world.tile_mask(tile_pos(32 + 19, 32).tile()) & tile::CITY_RADIUS != 0);
    assert!(sim.world.tile_mask(tile_pos(32 + 20, 32).tile()) & tile::CITY_RADIUS == 0);
    // And the count: every (u, v) with round(√(u²+v²)) ≤ 20, no zero row.
    let n = sim.city_mask_tiles(tile_pos(32, 32), 20).len();
    let expect = (-21..=20)
        .flat_map(|dx| (-21..=20).map(move |dy| (dx, dy)))
        .filter(|&(dx, dy)| {
            let u = if dx >= 0 { dx + 1 } else { dx };
            let v = if dy >= 0 { dy + 1 } else { dy };
            4 * (u * u + v * v) <= 41 * 41
        })
        .count();
    assert_eq!(n, expect);
    // The footprint is marked and blocked.
    let m = sim.world.tile_mask(tile_pos(32, 32).tile());
    assert_eq!(m & tile::OBJECT, tile::OBJECT_BUILDING);
    assert!(m & tile::BLOCKED != 0);
    // And a second city now wants friendly territory: 25 tiles out is owned
    // by us, so it places; the same spot in someone else's name is refused.
    assert_eq!(
        sim.blocked_site(Some(0), t.village, tile_pos(57, 32), None),
        Blocked::Clear
    );
}

/// **A region a starting city stands in is a player region** (item 3963,
/// `docs/AI.md` §407): `World::analyze_map@006b58b0` sets `Region.flags & 4`
/// on every land region an active leader has a city in, once, at setup, and
/// `compute_reg_territory:114–123` gives that region the style's player
/// limits — 16 tiles here, where the colonized 32 would have reached two
/// cells further. A city founded in play flags nothing.
#[test]
fn a_starting_city_s_region_is_a_player_region_and_takes_the_player_limits() {
    let mut w = World::new(16, 16);
    let west = w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(7, 15));
    let east = w.fill_region(Terrain::Land, Cell::new(8, 0), Cell::new(15, 15));
    w.set_territory_limits(crate::world::TerritoryLimits {
        player: [16, 4, 4],
        colonized: [32, 4, 4],
    });
    let mut sim = Sim::new(Tuning::RON, w, 2);
    for l in &mut sim.economy.ledgers {
        l.bucket = [10_000; economy::RESOURCES];
    }
    let t = install_types(&mut sim);
    city_at(&mut sim, &t, 0, 8, 32);
    assert_eq!(sim.world.region_flags(west), crate::world::REGION_PLAYER);
    assert_eq!(sim.world.region_flags(east), 0);
    // Tile 8 to cell 5's centre tile (22) is 14; to cell 6's (26), 18.
    assert_eq!(sim.world.owner(Cell::new(5, 8)), Owner::Player(0));
    assert_eq!(sim.world.owner(Cell::new(6, 8)), Owner::None);

    sim.in_play = true;
    city_at(&mut sim, &t, 1, 48, 32);
    assert_eq!(sim.world.region_flags(east), 0, "analyze_map is setup's");
}

/// **A city finished in play counts in its region at once and reaches its
/// ground at the border pass's pace** (item 1106, `docs/AI.md` §84): its
/// `City::init` raises `reg_cities` on the frame it is made, and the fix it
/// raises writes 256 cells a frame, row-major, so its own cell — the region
/// list's 1,221st — is its owner's on the fifth pass, and `territory` is
/// summed again only when the region is done. Before the first frame a fix
/// is setup's and lands whole
/// (`a_finished_city_projects_territory_and_the_radius_mask`). East Indies'
/// `1/14` finished `1/2017` on tick 5517, and the original's colonist gate,
/// which reads that cell, passed on 5521 (run407's packet).
#[test]
fn a_city_finished_in_play_counts_at_once_and_takes_its_ground_at_the_pass_s_pace() {
    let mut w = World::new(40, 40);
    let r = w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(39, 39));
    let mut sim = Sim::new(Tuning::RON, w, 2);
    for l in &mut sim.economy.ledgers {
        l.bucket = [10_000; economy::RESOURCES];
    }
    let t = install_types(&mut sim);
    sim.ai.ai[0].census.reg_cities = vec![0; sim.world.region_count()];
    sim.in_play = true;
    let here = tile_pos(80, 120);
    assert_eq!(here.cell(), Cell::new(20, 30), "row-major index 1,220");
    let (_, c) = city_at(&mut sim, &t, 0, 80, 120);
    assert!(sim.cities.cities[c].alive);
    assert_eq!(
        sim.ai.ai[0].census.reg_cities[r as usize], 1,
        "City::init counts it"
    );
    assert_eq!(
        sim.world.owner_at(here),
        Owner::None,
        "the fix writes no cell"
    );
    assert_eq!(sim.economy.holdings[0].territory, 0);
    let mut frames = 0;
    while sim.world.owner_at(here) != Owner::Player(0) {
        sim.check_borders();
        frames += 1;
        assert!(frames < 10, "the pass ends");
    }
    assert_eq!(frames, 5, "1,221 cells at 256 a frame");
    assert_eq!(
        sim.economy.holdings[0].territory, 0,
        "the region is not done yet"
    );
    while sim.territory.border_pass.is_some() {
        sim.check_borders();
    }
    assert!(
        sim.economy.holdings[0].territory > 0,
        "summed when the pass ends"
    );
}

/// **`City::fix_world_vals`: a city wears the map's site values down
/// round it** (`docs/AI.md` §67). The last thing `City::init` does is
/// quarter `WData.val` on every cell of the circle round the centre out to
/// ring `k = (radius + 3) / 4`, and halve it on the three rings beyond.
/// This fixture's radius is 20 tiles, so `k` is 5 and the walk ends with
/// ring 8; a cell past it keeps its value. Great Lakes 14382's Barracks
/// went up on the cell Norwich's founding had halved, and every one of
/// the leader's ten site scores stood at double the original's for want
/// of it.
#[test]
fn a_founded_city_quarters_the_site_values_inside_its_rings_and_halves_three_beyond() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    for y in 0..16 {
        for x in 0..16 {
            let c = Cell::new(x, y);
            let mut d = sim.world.cell_data(c);
            d.val = 200;
            sim.world.set_cell_data(c, d);
        }
    }
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    let centre = sim.cities.cities[c].pos.cell();
    assert_eq!(centre, Cell::new(8, 8));
    assert_eq!(sim.radius_of(c), 20, "the fixture's radius, so k is 5");
    let circle = crate::ai::ai_place::circle();
    let val = |sim: &Sim, i: usize| {
        let at = Cell::new(centre.x + circle.x[i], centre.y + circle.y[i]);
        sim.world.cell_data(at).val
    };
    assert_eq!(val(&sim, 0), 50, "the centre is quartered");
    assert_eq!(
        val(&sim, circle.radius[5] - 1),
        50,
        "ring 5's last is quartered"
    );
    assert_eq!(val(&sim, circle.radius[5]), 100, "ring 6's first is halved");
    assert_eq!(
        val(&sim, circle.radius[7] - 1),
        100,
        "ring 7's last is halved"
    );
    assert_eq!(
        sim.world.cell_data(Cell::new(0, 0)).val,
        200,
        "a corner twelve cells out is past ring 8"
    );
}

/// **`mask_me`'s first write: the `BUILDING` bit on the building's own
/// cell** — `006312a0`, `cells[y / 0x300 * xs + x / 0x300].flags |= 0x4000`
/// when marking and `&= 0xbfff` when unmarking. `docs/CITIES.md` §3.6 named
/// it at the first reading and nothing wrote it until item 352.
///
/// It is a **cell** bit, not a tile one, and it marks one cell per building
/// however large the footprint — which is why `tile::OBJECT_BUILDING` above
/// is not a substitute for it. Its one reader in the export is
/// `Army::find_muster_spot`'s ring score (`docs/ARMY.md` §13), and with the
/// bit missing the AI scored the middle of its own town as open ground:
/// Great Lakes 8442 mustered nine units on cell (50, 27) where the original
/// takes (58, 29), the cell of that ring with the fewest buildings beside
/// it. run34's own start block is the confirmation that the original writes
/// it — thirteen cells carry `0x4000` and each is a starting building's.
#[test]
fn a_building_marks_its_own_cell_and_unmarks_it_when_it_closes() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let centre = tile_pos(32, 32).cell();
    assert_eq!(
        sim.world.cell_data(centre).flags & cell::BUILDING,
        0,
        "nothing has been placed yet"
    );
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    assert_ne!(
        sim.world.cell_data(centre).flags & cell::BUILDING,
        0,
        "a started building marks the cell holding its own position"
    );
    // One cell, not the footprint: the village is four tiles across and
    // the tile mask covers all of them, but only its own cell is flagged.
    assert_eq!(
        sim.world.cell_data(tile_pos(36, 32).cell()).flags & cell::BUILDING,
        0,
        "the neighbouring cell is not marked"
    );
    // And the unmark. `Build::close` calls `mask_me(0)` for a started
    // building, which clears the bit it set.
    sim.close_building(b, false);
    assert_eq!(
        sim.world.cell_data(centre).flags & cell::BUILDING,
        0,
        "closing a started building unmarks its cell"
    );
}

/// **A site that goes back releases a double-placed tile only when no other
/// building still covers it** (item 4778, `Wall::start_me@0063d790(0)`):
/// a tile placed once loses `PLACED`; a tile placed twice keeps both bits
/// while `find_building_placed_at(t, −1, o, who)` finds another building
/// over it, and loses both when none does. Row 83's who=1 site `1/2048`
/// went back over who=2's unstarted Village on 4698 and theirs kept 0xc0
/// on the five shared tiles where ours had cleared them.
#[test]
fn a_site_that_goes_back_keeps_the_tiles_another_site_still_covers() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let a = sim.place_building(0, t.village, tile_pos(32, 32)).unwrap();
    let b = sim.place_building(1, t.village, tile_pos(34, 32)).unwrap();
    let ty = sim.buildings[a].ty.unwrap();
    let fa = sim.footprint(ty, sim.tile_corner(ty, sim.buildings[a].pos));
    let fb = sim.footprint(ty, sim.tile_corner(ty, sim.buildings[b].pos));
    let shared: Vec<Pos> = fa.iter().copied().filter(|p| fb.contains(p)).collect();
    let alone: Vec<Pos> = fa.iter().copied().filter(|p| !fb.contains(p)).collect();
    assert!(
        !shared.is_empty() && !alone.is_empty(),
        "the two sites overlap in part"
    );
    let both = tile::PLACED | tile::PLACED_TWICE;
    for p in &shared {
        assert_eq!(
            sim.world.tile_mask(*p) & both,
            both,
            "{p:?} is placed twice"
        );
    }
    sim.close_building(a, false);
    for p in &shared {
        assert_eq!(
            sim.world.tile_mask(*p) & both,
            both,
            "{p:?}: the other site still covers it, so both bits stay"
        );
    }
    for p in &alone {
        assert_eq!(sim.world.tile_mask(*p) & both, 0, "{p:?} is released");
    }
    sim.close_building(b, false);
    for p in fa.iter().chain(&fb) {
        assert_eq!(
            sim.world.tile_mask(*p) & both,
            0,
            "{p:?}: nothing covers it now"
        );
    }
}

/// Goody ruins are a cell flag; visibility changes the refusal, not its presence.
#[test]
fn goody_ruins_refuse_placement_with_the_players_visibility_verdict() {
    let mut sim = world_sim();
    let types = install_types(&mut sim);
    let at = Pos::new(32, 32);
    let cell = World::cell_of_tile(at);
    let mut data = sim.world.cell_data(cell);
    data.flags |= cell::GOODY;
    sim.world.set_cell_data(cell, data);
    assert!(sim.world.set_fog(vec![0; 32 * 32]));
    let verdict = |s: &Sim| s.blocked_tcoord(Some(0), types.town, at, None);

    sim.ai.lobby.reveal_map = 1;
    assert_eq!(verdict(&sim), Blocked::Seen, "not even territorially seen");
    sim.ai.lobby.reveal_map = 2;
    assert_eq!(
        verdict(&sim),
        Blocked::Unseen,
        "seen without revealing ruins"
    );
    sim.ai.lobby.reveal_map = 3;
    assert_eq!(verdict(&sim), Blocked::Ruins, "fully revealed");
    sim.ai.lobby.reveal_map = 1;
    assert!(sim.world.set_seen2_only(at.x >> 1, at.y >> 1, 1));
    assert_eq!(verdict(&sim), Blocked::Ruins, "actually explored");
    assert_eq!(
        sim.blocked_tcoord(None, types.town, at, None),
        Blocked::Ruins
    );

    data.flags &= !cell::GOODY;
    sim.world.set_cell_data(cell, data);
    assert_eq!(
        verdict(&sim),
        Blocked::Clear,
        "collected ruins cease to block"
    );
}

/// **`blocked_tcoord`'s seen flag** (item 3346, swept against `0x636db0`):
/// every refusal but the three that read the tile's contents answers `Seen`
/// (`0x24`) on a tile `who` has not seen, and the contents arms (a building
/// tile, `Rare`) answer `Seen` too when the tile is not *really* seen; with
/// no `who` everything is seen.
#[test]
fn blocked_tcoord_answers_seen_for_a_tile_the_leader_has_not_seen() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let at = Pos::new(44, 32);
    let plain = sim.world.tile_mask(at);
    sim.world
        .set_tile_mask(at, plain | tile::RIVER | tile::CITY_RADIUS);
    assert!(sim.world.set_fog(vec![0; 32 * 32]));
    sim.ai.lobby.reveal_map = 1;
    assert_eq!(sim.blocked_tcoord(None, t.farm, at, None), Blocked::River);
    assert_eq!(
        sim.blocked_tcoord(Some(0), t.farm, at, None),
        Blocked::Seen,
        "unseen: 0x24, not the river"
    );
    sim.world.set_tile_mask(at, plain | tile::AS_BUILDING);
    assert_eq!(sim.blocked_tcoord(None, t.farm, at, None), Blocked::Rare);
    assert_eq!(
        sim.blocked_tcoord(Some(0), t.farm, at, None),
        Blocked::Seen,
        "unseen: the contents arm answers 0x24 too"
    );
}

/// **`blocked_tcoord`'s tile arms, as `0x636db0` has them** (twenty-fourth
/// pass, group 12; A8 rows 40, 42, 43, 44, 52): a `0x200` tile answers RARE,
/// not BUILDING; a mountain is the tile's object bits **or** the cell's
/// `0x10`; a sea type that is no dock is refused a leader with no transport
/// level; a cell with no region is not ruins; and `blocked_site` returns a
/// first refusal of `Seen` before `blocked_location` can replace it.
#[test]
fn blocked_tcoord_s_tile_arms_follow_the_listing() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let at = Pos::new(44, 32);
    let c = World::cell_of_tile(at);
    let ask = |sim: &Sim| sim.blocked_tcoord(None, t.farm, at, None);
    // 44: `TData & 0x200`.
    let plain = sim.world.tile_mask(at);
    sim.world.set_tile_mask(at, plain | tile::AS_BUILDING);
    assert_eq!(ask(&sim), Blocked::Rare, "0x200 is RARE");
    sim.world.set_tile_mask(at, plain);
    // 43: a blocked tile on a mountain-flagged cell.
    sim.world.set_tile_mask(at, plain | tile::BLOCKED);
    assert_eq!(ask(&sim), Blocked::Rare, "blocked, no mountain bit");
    let mut d = sim.world.cell_data(c);
    d.flags |= cell::MOUNTAIN;
    sim.world.set_cell_data(c, d);
    assert_eq!(
        ask(&sim),
        Blocked::Mountain,
        "the cell's 0x10 is a mountain"
    );
    d.flags &= !cell::MOUNTAIN;
    sim.world.set_cell_data(c, d);
    sim.world.set_tile_mask(at, plain);
    // 42: a sea-domain type, no dock, no transport.
    let platform = bt(Ident::Other, None, "gb", 4, 4, 150, 400, 0);
    let platform = sim.add_build_type(platform);
    assert_eq!(
        sim.blocked_tcoord(Some(0), platform, at, None),
        Blocked::CantTransport,
        "no transport level"
    );
    sim.ai.transport[0].civilian = true;
    assert_ne!(
        sim.blocked_tcoord(Some(0), platform, at, None),
        Blocked::CantTransport
    );
    // 52: the first refusal's `Seen` is the site's answer.
    let ruins = Pos::new(60, 60);
    let rc = World::cell_of_tile(ruins);
    let mut d = sim.world.cell_data(rc);
    d.flags |= cell::GOODY;
    sim.world.set_cell_data(rc, d);
    assert!(sim.world.set_fog(vec![0; 32 * 32]));
    sim.ai.lobby.reveal_map = 1;
    let centre = tile_pos(ruins.x, ruins.y);
    let camp = sim.add_build_type(bt(Ident::Woodcutter, None, "gaef", 2, 2, 150, 400, 0));
    let (verdict, _) = sim.blocked_site_slots(Some(0), camp, centre, None);
    assert_eq!(verdict, Blocked::Seen, "not replaced by the location test");
}

/// **`blocked_site`'s unseen tally** (`blocked_site@00636a50`, item 2956,
/// `docs/AI.md` §241): a footprint more than half of whose tiles `was_seen`
/// denies `who` is refused `0x24` — the Town's 7×7 at 25 unseen tiles and
/// not at 24 — with no tally for no `who`, and none for the Dock's lineage.
#[test]
fn a_footprint_more_than_half_unseen_is_refused_seen() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.ai.lobby.reveal_map = 1;
    let pos = tile_pos(32, 32);
    let corner = sim.tile_corner(t.town, pos);
    let tiles = sim.footprint(t.town, corner);
    assert_eq!(tiles.len(), 49);
    let mut halves: Vec<(i32, i32)> = tiles.iter().map(|p| (p.x >> 1, p.y >> 1)).collect();
    halves.dedup();
    halves.sort_unstable();
    halves.dedup();
    let (mut refused, mut taken) = (false, false);
    for k in 0..=halves.len() {
        assert!(sim.world.set_fog(vec![0; 16 * 16 * 4]));
        for &(fx, fy) in &halves[..k] {
            assert!(sim.world.set_seen2_only(fx, fy, 1));
        }
        let unseen = tiles
            .iter()
            .filter(|p| !sim.was_seen_fog(p.x >> 1, p.y >> 1, 0))
            .count();
        let verdict = sim.blocked_site(Some(0), t.town, pos, None);
        assert_eq!(
            verdict == Blocked::Seen,
            unseen > 24,
            "{unseen} of 49 unseen: {verdict:?}"
        );
        refused |= verdict == Blocked::Seen;
        taken |= verdict != Blocked::Seen && unseen > 0;
        assert_ne!(
            sim.blocked_site(None, t.town, pos, None),
            Blocked::Seen,
            "no who, no tally"
        );
    }
    assert!(refused && taken, "both sides of the half");
    // The Dock's lineage is exempt: whatever it is refused on dry, unseen
    // land, it is not `0x24`.
    assert!(sim.world.set_fog(vec![0; 16 * 16 * 4]));
    let dock = sim.add_build_type(bt(Ident::Dock, None, "gb", 4, 4, 150, 400, 0));
    // `blocked_tcoord` answers `0x24` for any refusal on an unseen tile, and
    // `blocked_site` returns a first `0x24` before the tally: a dock the
    // tiles do not refuse (no city radius needed) is what the exemption is
    // about.
    sim.tables.build_types[dock].flags |= flags::NO_CITY;
    assert_ne!(sim.blocked_site(Some(0), dock, pos, None), Blocked::Seen);
}

/// **Setup's territory pass leaves every region flagged for a gather
/// refind** (item 5371, `docs/RECGAME.md` §190): `compute_all_territory@
/// 006b5700` runs `compute_reg_territory(r, 1)` on each region of regions 0
/// to 63 with a size, and its tail (`006b0bb0:280`–`:282`) sets `0x20`; the
/// first tick's cycle trades it for the refind. In play the wholesale call
/// is a test's, and it flags nothing.
#[test]
fn setup_s_territory_pass_flags_every_region_for_a_gather_refind() {
    use crate::world::{REGION_REFIND_GATHER, REGION_VERIFY_GATHER};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 20, 20);
    let sized: Vec<u16> = (0..64u16)
        .filter(|&r| sim.world.region_size(r) != 0)
        .collect();
    assert!(!sized.is_empty());
    for &r in &sized {
        sim.world.set_region_flags(r, 0);
    }
    sim.in_play = true;
    sim.settle_borders();
    assert!(
        sized
            .iter()
            .all(|&r| sim.world.region_flags(r) & REGION_VERIFY_GATHER == 0),
        "in play the wholesale pass flags nothing"
    );
    sim.in_play = false;
    sim.settle_borders();
    assert!(
        sized
            .iter()
            .all(|&r| sim.world.region_flags(r) & REGION_VERIFY_GATHER != 0),
        "every region with a size"
    );
    sim.world.cycle_gather_flags();
    assert!(
        sized
            .iter()
            .all(|&r| sim.world.region_flags(r) & REGION_REFIND_GATHER != 0),
        "the first tick refinds"
    );
}

/// **Setup's territory pass walks by slot, so the water keeps 0** (item 5371,
/// `docs/RECGAME.md` §190): `compute_all_territory@006b5700`'s loop stops at
/// `0x2200` (64 records of 0x88), the land slots; a water region is numbered
/// from 0x40 and is never walked, whatever index this crate gives it. The
/// harness lobby's installed start holds 0 on its regions 65 to 70, which
/// this crate's loader indexes ahead of the land.
#[test]
fn setup_s_territory_pass_leaves_the_water_regions_unflagged() {
    use crate::world::REGION_VERIFY_GATHER;
    let mut w = World::new(16, 16);
    let sea = w.fill_region(Terrain::Sea, Cell::new(0, 0), Cell::new(15, 3));
    let land = w.fill_region(Terrain::Land, Cell::new(0, 4), Cell::new(15, 15));
    w.set_region_number(sea, 0x41);
    w.set_region_number(land, 1);
    assert_eq!(
        (sea, land),
        (0, 1),
        "the sea indexed first, as the loader does"
    );
    assert!(w.region_size(sea) != 0 && w.region_size(land) != 0);
    let mut sim = Sim::new(Tuning::RON, w, 2);
    sim.world.set_region_flags(sea, 0);
    sim.world.set_region_flags(land, 0);
    sim.in_play = false;
    sim.settle_borders();
    assert_eq!(
        sim.world.region_flags(sea) & REGION_VERIFY_GATHER,
        0,
        "slot 0x41 is past the walk"
    );
    assert_ne!(
        sim.world.region_flags(land) & REGION_VERIFY_GATHER,
        0,
        "slot 1 is walked"
    );
}

/// **A fort's close fixes the borders only once it is built** (item 3901,
/// `docs/GOLDEN.md` §157): `Build::close@00628980:211`–`:222` reaches
/// `Forts::close_fort` — and its `Region::fix_borders` — only for a fort
/// index `Build::activate` has set; an unbuilt site's close is
/// `UnbuiltForts::remove_unbuilt_fort` alone. A fix restarts the border
/// pass and zeroes `reg_known_rares` on the next `check_borders`.
#[test]
fn a_fort_s_close_fixes_the_borders_only_once_it_is_built() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 20, 20);
    sim.settle_borders();
    sim.in_play = true;
    let site = sim
        .place_building(0, t.fort, tile_pos(40, 40))
        .expect("a fort site");
    assert!(!sim.buildings[site].active, "a placed site is unbuilt");
    sim.settle_borders();
    sim.close_building(site, false);
    assert!(
        sim.territory.border_pass.is_none() && !sim.territory.borders_fixed,
        "an unbuilt fort's close fixes nothing"
    );
    let fort = sim
        .place_building(0, t.fort, tile_pos(44, 20))
        .expect("a second fort site");
    finish(&mut sim, fort);
    sim.settle_borders();
    sim.territory.borders_fixed = false;
    sim.close_building(fort, false);
    assert!(
        sim.territory.border_pass.is_some() && sim.territory.borders_fixed,
        "a built fort's close fixes the borders"
    );
}

/// **`was_seen`'s allied-owner arm tests forts as well as cities** (group 12;
/// A8 row 38, `WorldData::was_seen@006b53f0`: `reg_cities[region]` **or**
/// `reg_forts[region]`), and a cell with no region is not ruins (row 40).
/// **A closed fort keeps counting** (item 4869, `docs/LEADERS.md` §13.2):
/// `Build::close@00628980` clears `ObjectData +0x8` through `Wall::close`
/// (`628b5e`) before `Forts::close_fort` (`628ce7`), so `Fort::close`'s step
/// down, under `+0x8 & 1` (`73ea79`), never runs. The region stays seen.
#[test]
fn an_owner_s_fort_makes_its_region_seen_and_a_regionless_cell_is_no_ruin() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let fort = sim
        .place_building(0, t.fort, tile_pos(32, 32))
        .expect("a first fort in the region");
    finish(&mut sim, fort);
    assert!(sim.buildings[fort].active);
    let at = Pos::new(20, 20);
    let c = World::cell_of_tile(at);
    assert!(sim.world.set_fog(vec![0; 32 * 32]));
    sim.ai.lobby.reveal_map = 1;
    sim.world.set_owner(c, Owner::Player(0), Owner::None);
    assert!(
        sim.was_seen_fog(at.x >> 1, at.y >> 1, 0),
        "an ally's (here its own) fort in the region shows its ground"
    );
    let reg = sim
        .world
        .region_of(sim.buildings[fort].pos.cell())
        .expect("the fort's region");
    assert_eq!(sim.reg_forts(0, reg), 1, "the activation steps reg_forts");
    sim.close_building(fort, false);
    assert!(!sim.buildings[fort].alive);
    assert_eq!(
        sim.reg_forts(0, reg),
        1,
        "a fort's close never steps reg_forts down"
    );
    // The close fixes the borders; the cell is given back to the owner so
    // the territory arm is the one asked.
    sim.world.set_owner(c, Owner::Player(0), Owner::None);
    assert!(
        sim.was_seen_fog(at.x >> 1, at.y >> 1, 0),
        "so its region stays seen after it is gone"
    );

    // Row 40: no region, no ruins.
    let mut bare = Sim::new(Tuning::RON, World::new(16, 16), 2);
    let farm = bare.add_build_type(bt(Ident::Farm, None, "gda", 4, 4, 150, 400, 0));
    assert_eq!(bare.world.region_of(c), None);
    assert_ne!(bare.blocked_tcoord(None, farm, at, None), Blocked::Ruins);
}

/// **`blocked_tcoord`'s two cell arms** (`docs/CITIES.md` §2.5, item 904,
/// `docs/AI.md` §78). A rock cell refuses every type but the oil pair
/// (`006370b2`), which needs the cell's oil instead (`00637105`); and a
/// flat gather type needs its good on the tile's land (`00637532`: the
/// tile form of `get_land`, then `LandData::get_amount`). East Indies'
/// word 23182 was the first: slot 4's Farm jitter reached a rock cell.
#[test]
fn a_rock_cell_refuses_a_farm_and_a_flat_gather_type_needs_its_good() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut well = bt(Ident::OilWell, None, "gd", 4, 4, 150, 400, 0);
    well.flags |= flags::FLAT;
    let well = sim.add_build_type(well);
    city_at(&mut sim, &t, 0, 32, 32);
    let at = Pos::new(44, 32);
    let c = World::cell_of_tile(at);
    let plain = sim.world.cell_data(c);
    let verdicts =
        |sim: &Sim| [t.farm, t.barracks, well].map(|ty| sim.blocked_tcoord(Some(0), ty, at, None));
    let with = |sim: &mut Sim, flags: u16, land: i8| {
        let mut d = plain;
        d.flags |= flags;
        d.land = land;
        sim.world.set_cell_data(c, d);
    };
    // Plain land grows food and holds no oil.
    assert_eq!(
        verdicts(&sim),
        [Blocked::Clear, Blocked::Clear, Blocked::NoOil]
    );
    // Rock refuses the Farm and the Barracks; oil is what the well asks.
    with(&mut sim, cell::ROCK, 0);
    assert_eq!(
        verdicts(&sim),
        [Blocked::Rock, Blocked::Rock, Blocked::NoOil]
    );
    // Rock and oil, East Indies' cell (47, 50): the rock arm speaks first
    // for the Farm, and the well's land is oil.
    with(&mut sim, cell::ROCK | cell::OIL, 0);
    assert_eq!(
        verdicts(&sim),
        [Blocked::Rock, Blocked::Rock, Blocked::Clear]
    );
    // Oil alone: no rock, but an oil cell grows no food.
    with(&mut sim, cell::OIL, 0);
    assert_eq!(
        verdicts(&sim),
        [Blocked::NoResources, Blocked::Clear, Blocked::Clear]
    );
    // A forest cell's land is Forest whatever its tiles, and sand makes
    // nothing: neither is refused a Barracks.
    with(&mut sim, cell::FOREST, 0);
    assert_eq!(
        verdicts(&sim),
        [Blocked::NoResources, Blocked::Clear, Blocked::NoOil]
    );
    with(&mut sim, 0, 1);
    assert_eq!(
        verdicts(&sim),
        [Blocked::NoResources, Blocked::Clear, Blocked::NoOil]
    );
    // A coast cell is plain land under a land tile.
    with(&mut sim, cell::COAST, 0);
    assert_eq!(
        verdicts(&sim),
        [Blocked::Clear, Blocked::Clear, Blocked::NoOil]
    );
}

#[test]
fn a_library_needs_a_city_and_there_is_one_per_city() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    // Before any city: the territory rule speaks first — unowned ground —
    // and the tile-level "outside every radius" is what it would say next.
    assert_eq!(
        sim.blocked_site(Some(0), t.library, tile_pos(40, 32), None),
        Blocked::NeutralTerritory
    );
    assert_eq!(
        sim.blocked_tcoord(Some(0), t.library, tile_pos(40, 32).tile(), None),
        Blocked::OutsideRadius
    );
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    assert_eq!(
        sim.blocked_site(Some(0), t.library, tile_pos(40, 32), None),
        Blocked::Clear
    );
    let l1 = sim.place_building(0, t.library, tile_pos(40, 32)).unwrap();
    assert_eq!(
        sim.buildings[l1].city,
        Some(c),
        "membership is decided at placement"
    );
    assert!(sim.cities.cities[c].members.contains(&l1));
    // A second library in the same city is refused even before the first is
    // built — `count_buildings` counts placed ones.
    assert_eq!(
        sim.blocked_site(Some(0), t.library, tile_pos(24, 32), None),
        Blocked::One
    );
    // A barracks needs no city but does need friendly territory.
    assert_eq!(
        sim.blocked_site(Some(0), t.barracks, tile_pos(40, 40), None),
        Blocked::Clear
    );
    assert_eq!(
        sim.blocked_site(Some(1), t.barracks, tile_pos(40, 40), None),
        Blocked::EnemyTerritory,
        "player 1 is at war with the owner of that ground"
    );
    // A second city's library may stand at the edge where only one city covers.
    let _ = c;
}

/// **A Civic level sweeps a building that straddled the city mask into
/// its city** (item 661, `docs/AI.md` §63). Placement's `get_town` wants
/// every footprint tile inside the mask; `City::find_buildings` wants only
/// the centre tile within the radius, and `Leader::gain_tech`'s Civic arm
/// runs it on every city. A Science level runs no sweep. Great Lakes'
/// who=1 Barracks and Stable stood cityless until block 8734 in the
/// original for exactly this, and their absence from Norwich's chain was
/// 16 of each trade route's 176.
///
/// Made to fail once with the arm's call removed from `Sim::gain_tech`:
/// the Barracks stays cityless.
#[test]
fn a_civic_level_sweeps_a_straddling_building_into_its_city() {
    use crate::tech::{Line, TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let civic = tree.add(TypeDef::epoch("Civic 1", Line::Civic, 0));
    let science = tree.add(TypeDef::epoch("Science 1", Line::Science, 0));
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    let r = sim.radius_of(c);
    let centre = sim.cities.cities[c].pos.tile();
    // The first site east of the city that places, joins no city, and
    // whose centre tile the sweep's radius still reaches.
    let b = (33..60)
        .find_map(|tx| {
            let p = tile_pos(tx, 32);
            if sim.blocked_site(Some(0), t.barracks, p, None) != Blocked::Clear
                || sim.get_town(0, t.barracks, p).is_some()
            {
                return None;
            }
            let b = sim.place_building(0, t.barracks, p).ok()?;
            let bt = sim.buildings[b].pos.tile();
            if sim.buildings[b].city.is_none()
                && world::vector_dist(centre.x - bt.x, centre.y - bt.y) <= r
            {
                Some(b)
            } else {
                sim.close_building(b, false);
                None
            }
        })
        .expect("a Barracks site straddling the city mask");
    finish(&mut sim, b);
    assert_eq!(sim.buildings[b].city, None, "placement joins no city");
    sim.gain_tech(0, science);
    assert_eq!(
        sim.buildings[b].city, None,
        "a Science level sweeps nothing"
    );
    let before = sim.num_buildings(c);
    sim.gain_tech(0, civic);
    assert_eq!(sim.buildings[b].city, Some(c), "the Civic level seats it");
    assert!(sim.cities.cities[c].members.contains(&b));
    assert_eq!(
        sim.num_buildings(c),
        before + 1,
        "and a route's worth counts it"
    );
}

#[test]
fn the_farm_limit_and_the_one_per_city_redirect() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    let mut placed = 0;
    for i in 0..6 {
        let pos = tile_pos(20 + 5 * i, 40);
        match sim.place_building(0, t.farm, pos) {
            Ok(_) => placed += 1,
            Err(PlaceFail::Blocked(Blocked::Farm)) => break,
            Err(e) => panic!("{e:?} at farm {i}"),
        }
    }
    assert_eq!(placed, 5, "FARMS_PER_CITY_BASE");
    assert_eq!(sim.count_buildings(c, Ident::Farm, false), 5);
}

#[test]
fn the_city_limit_follows_the_civic_level() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    assert_eq!(sim.city_limit(0), 1);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    assert!(sim.at_city_limit(0));
    assert_eq!(
        sim.place_building(0, t.village, tile_pos(57, 32)),
        Err(PlaceFail::CityLimit)
    );
    sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
    assert_eq!(sim.city_limit(0), 2);
    assert!(sim.place_building(0, t.village, tile_pos(57, 32)).is_ok());
    sim.cities.nation[0].pyramids = true;
    sim.cities.nation[0].bantu = true;
    assert_eq!(sim.city_limit(0), 4, "civic 1 + Bantu 1 + 1 + Pyramids 1");
}

// ----------------------------------------------------------------------
// Construction
// ----------------------------------------------------------------------

/// **A group's `QUEUE_FIRST` keeps a builder's site behind the new walk**
/// (`docs/GROUPS.md` §24, item 632). `Unit::get_goody_box` sends a
/// one-member group to the box at `QUEUE_FIRST`. The group copies the
/// leader's action-flagged `BUILDORDER` aside, halts, walks, and
/// `finish_insert`'s case 6 re-issues the build as
/// `action_swarm_around(…, QUEUE_LAST, BUILD_AT, 1)`: a fresh approach and
/// the order, both behind the walk. run157's `1/1` on 990 is that list
/// (three orders, `orders_x` on the approach). And the citizen carries
/// the group's `form_mod`, 50, but keeps its own `form`: the citizen
/// exemption at `00705749` guards `+0xaa` alone.
///
/// Made to fail once with the `Body::Build` arm removed from the insert:
/// the list comes out holding the walk alone.
#[test]
fn a_group_s_queue_first_keeps_the_build_behind_the_walk() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.cities.nation[0].human = false;
    let mut ct = citizen_type(t.village);
    ct.worker = Worker::Citizen;
    ct.cols.role = crate::ai::ai_load::role::ROLE_CITIZEN;
    let citizen = sim.add_unit_type(ct);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let u = spawn(&mut sim, 0, citizen, tile_pos(30, 44));
    sim.swarm_around(u, b, Body::Build(b), true);
    let approach = |sim: &Sim, i: usize| match sim.units[u].orders[i].body.clone() {
        Body::Move(m) => m,
        other => panic!("an approach move, not {other:?}"),
    };
    let first = approach(&sim, 0);
    assert!(matches!(sim.units[u].orders[1].body, Body::Build(x) if x == b));

    let box_at = tile_pos(26, 44);
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, u);
    assert!(sim.push_group(&mut g, true));
    sim.group_action_move_to(
        &g,
        box_at,
        QueuePos::First,
        false,
        movement::Angle(0),
        MoveKind::ExploreTo,
        false,
    );
    let orders = &sim.units[u].orders;
    assert_eq!(
        orders.len(),
        3,
        "the walk, the approach, the build: {orders:?}"
    );
    let walk = approach(&sim, 0);
    let again = approach(&sim, 1);
    assert_eq!(walk.kind, MoveKind::ExploreTo);
    assert_ne!(walk.dest.cell(), first.dest.cell(), "the box's walk leads");
    assert_eq!(again.kind, MoveKind::ExploreTo, "a computer's approach");
    assert_eq!(again.dest, first.dest, "the same unit, the same ring spot");
    let build = sim.units[u].orders[2].clone();
    assert!(matches!(build.body, Body::Build(x) if x == b));
    assert!(
        build.has(crate::orders::flag::ACTION),
        "the action bit rides"
    );
    assert_eq!(
        sim.units[u].orders_pos, again.dest,
        "`orders_x` is the approach's, as run157 prints 37080 on 990"
    );
    assert_eq!(sim.units[u].form_width, 50, "the width twin is written");
    assert_eq!(sim.units[u].form, -1, "and the citizen's form is not");
}

/// **A computer's builder gets an approach before each build it is
/// given** (item 1532, `docs/AI.md` §144). `Leader::produce_building`
/// sends a citizen whose action is already a `BUILD_AT` through
/// `action_swarm_around(…, QUEUE_LAST, BUILD_AT, 1)`, whose member arm
/// appends an `EXPLORE_TO` to the new site's ring and then the build:
/// run669's `1/9` holds `[Build 2014, ExploreTo, Build 2022]` on block
/// 186.
///
/// Made to fail once with the `QUEUE_LAST` arm as a bare
/// `add_build_order`: the list comes out three orders long.
#[test]
fn a_busy_builder_gets_an_approach_before_its_next_build() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.cities.nation[0].human = false;
    let mut ct = citizen_type(t.village);
    ct.worker = Worker::Citizen;
    ct.cols.role = crate::ai::ai_load::role::ROLE_CITIZEN;
    let citizen = sim.add_unit_type(ct);
    let first = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let next = sim.place_building(0, t.barracks, tile_pos(24, 40)).unwrap();
    let u = spawn(&mut sim, 0, citizen, tile_pos(30, 44));
    sim.order_builder(0, u, crate::orders::index::NONE, first);
    let action = sim.action_of(u).map(|i| sim.units[u].orders[i].index());
    assert_eq!(
        action,
        Some(crate::orders::index::BUILD_AT),
        "the builder's action"
    );
    sim.order_builder(0, u, crate::orders::index::BUILD_AT, next);
    let orders = &sim.units[u].orders;
    assert_eq!(
        orders.len(),
        4,
        "approach, build, approach, build: {orders:?}"
    );
    assert!(matches!(orders[1].body, Body::Build(x) if x == first));
    match orders[2].body.clone() {
        Body::Move(m) => assert_eq!(m.kind, MoveKind::ExploreTo, "a computer's approach"),
        other => panic!("an approach move, not {other:?}"),
    }
    assert!(matches!(orders[3].body, Body::Build(x) if x == next));
    assert!(
        orders[3].has(crate::orders::flag::ACTION),
        "the action bit rides"
    );
}

/// **A human's drop places and pays for one site and gives each citizen a
/// move, then the build** (item 779, `docs/GOLDEN.md` §26, run241).
/// `Group::action_build@00707510` pays once and `action_swarm_around(site,
/// who, QUEUE_NEW, BUILD_AT, 1)` gives each member its ring spot's
/// approach and a `BUILDORDER` with the action bit behind it; the
/// approach is `local_40`'s class, `MOVE_TO` for a human and `EXPLORE_TO`
/// for a computer. The list each citizen held before is cleared.
///
/// Made to fail once with the approach's kind forced to `EXPLORE_TO`
/// (the human's class), and once with `QUEUE_NEW` passed as `QUEUE_LAST`
/// (the stale order survives).
#[test]
fn a_human_s_build_drop_gives_each_citizen_a_move_then_the_build() {
    use crate::tech::{TechTree, TypeDef};
    for human in [true, false] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let mut tree = TechTree::new();
        let barracks_t = tree.add(TypeDef::building("Barracks"));
        sim.set_tech_tree(tree);
        sim.tables.build_types[t.barracks].tree = Some(barracks_t);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        sim.cities.nation[0].human = human;
        let mut ct = citizen_type(t.village);
        ct.worker = Worker::Citizen;
        let citizen = sim.add_unit_type(ct);
        let us: Vec<usize> = [44, 46, 48]
            .iter()
            .map(|&x| spawn(&mut sim, 0, citizen, tile_pos(x, 44)))
            .collect();
        // A stale order the drop must clear.
        sim.add_move_facing_order(
            us[0],
            tile_pos(20, 20),
            MoveKind::MoveTo,
            QueuePos::New,
            true,
            movement::Angle(0),
            None,
            false,
        );
        let price = sim.building_price(0, t.barracks);
        let before = sim.economy.ledgers[0].bucket;
        let mut g = crate::groups::group::Group::stack(0);
        for &u in &us {
            sim.group_add(&mut g, u);
        }
        assert!(sim.push_group(&mut g, true));
        // `action_swarm_around@0070fbe0:111` writes the record's `form`
        // −1 (items 4419, 4422; the 2017 sample's slot 195 on 961).
        sim.gstate_mut(&g).expect("a seated group").form = 9;
        let b = sim
            .group_action_build(&g, tile_pos(40, 40), t.barracks, QueuePos::New)
            .expect("the site is placed");
        assert_eq!(
            sim.gstate_mut(&g).map(|st| st.form),
            Some(-1),
            "the swarm's form"
        );
        for (r, (was, cost)) in before.iter().zip(price).enumerate() {
            assert_eq!(
                sim.economy.ledgers[0].bucket[r],
                was - cost,
                "paid once, resource {r}"
            );
        }
        let want = if human {
            MoveKind::MoveTo
        } else {
            MoveKind::ExploreTo
        };
        for &u in &us {
            let orders = &sim.units[u].orders;
            assert_eq!(orders.len(), 2, "the approach and the build: {orders:?}");
            assert!(
                matches!(orders[0].body, Body::Move(m) if m.kind == want && m.dest != tile_pos(20, 20)),
                "human {human}: the approach is {want:?}: {orders:?}"
            );
            assert!(!orders[0].has(crate::orders::flag::ACTION));
            assert!(matches!(orders[1].body, Body::Build(x) if x == b));
            assert!(orders[1].has(crate::orders::flag::ACTION));
        }
    }
}

/// **A build group's non-builder walks to the site** (item 5027,
/// `docs/RECGAME.md` §20.5). `Group::action_swarm_around@0070fbe0` gathers a
/// `BUILD_AT` member that is no Citizen, carries none and casts nothing into
/// its scratch group (`local_a58`) and ends with `action_move_to(site,
/// QUEUE_NEW, MOVE_TO)`. Row 81's person groups the Caravan `0/12` under a
/// build on 6006, and theirs walks it to the site on 6007; ours left it on
/// its trade. Made to fail with the scratch group's move a no-op.
#[test]
fn a_build_group_s_non_builder_walks_to_the_site() {
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let barracks_t = tree.add(TypeDef::building("Barracks"));
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.barracks].tree = Some(barracks_t);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.cities.nation[0].human = true;
    let mut ct = citizen_type(t.village);
    ct.worker = Worker::Citizen;
    let citizen = sim.add_unit_type(ct);
    let other = sim.add_unit_type(citizen_type(t.village));
    let c = spawn(&mut sim, 0, citizen, tile_pos(44, 44));
    let o = spawn(&mut sim, 0, other, tile_pos(48, 44));
    let stale = tile_pos(20, 20);
    sim.add_move_facing_order(
        o,
        stale,
        MoveKind::MoveTo,
        QueuePos::New,
        true,
        movement::Angle(0),
        None,
        false,
    );
    let mut g = crate::groups::group::Group::stack(0);
    for u in [c, o] {
        sim.group_add(&mut g, u);
    }
    assert!(sim.push_group(&mut g, true));
    let b = sim
        .group_action_build(&g, tile_pos(40, 40), t.barracks, QueuePos::New)
        .expect("the site is placed");
    let orders = &sim.units[c].orders;
    assert_eq!(
        orders.len(),
        2,
        "the citizen's approach and build: {orders:?}"
    );
    assert!(matches!(orders[1].body, Body::Build(x) if x == b));
    let site = sim.buildings[b].pos;
    let orders = &sim.units[o].orders;
    assert_eq!(orders.len(), 1, "the non-builder's walk alone: {orders:?}");
    match orders[0].body {
        Body::Move(m) => {
            assert_eq!(m.kind, MoveKind::MoveTo, "{orders:?}");
            assert!(
                (m.dest.x - site.x).abs() < 0x300 && (m.dest.y - site.y).abs() < 0x300,
                "the walk ends at the site {site:?}: {orders:?}"
            );
        }
        _ => panic!("the non-builder walks: {orders:?}"),
    }
}

/// **A human's one-unit swarm walks under a move** (item 779, run241's
/// `0/8` on 1097). `find_build_spot`'s help and `do_build`'s re-entry are
/// `action_swarm_around` on one citizen, and its approach is `local_40`'s
/// class like the group's: `MOVE_TO` for a human. Made to fail once with
/// the kind fixed at `EXPLORE_TO`, as this crate had it.
#[test]
fn a_human_s_one_unit_swarm_walks_under_a_move() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    for (human, want) in [(true, MoveKind::MoveTo), (false, MoveKind::ExploreTo)] {
        sim.cities.nation[0].human = human;
        let u = spawn(&mut sim, 0, citizen, tile_pos(30, 44));
        sim.swarm_around(u, b, Body::Build(b), false);
        assert!(
            matches!(sim.units[u].orders[0].body, Body::Move(m) if m.kind == want),
            "human {human}: {:?}",
            sim.units[u].orders
        );
    }
}

/// **A builder's re-entry swarms the build queued behind it afresh** (item
/// 1726, `docs/AI.md` §189). `Unit::do_build`'s re-entry is a one-member
/// group's `action_swarm_around(QUEUE_FIRST)`: the insert dance copies the
/// action-flagged orders aside, halts the member, lays the new swarm and
/// re-issues each copy at `QUEUE_LAST`, so the approach to the second site
/// is the ring spot from where the builder now stands (run767's `1/12` on
/// 2877: (33144, 16680) became (33144, 16440)). Made to fail with the
/// re-entry's plain `swarm_around`, which left the stale approach standing.
#[test]
fn a_builder_s_re_entry_swarms_the_build_queued_behind_it_afresh() {
    let (mut sim, t, citizen, _) = alarm_sim();
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.cities.nation[0].human = false;
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    let b1 = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let b2 = sim.place_building(0, t.barracks, tile_pos(48, 36)).unwrap();
    let u = sim.init_unit(0, citizen, tile_pos(30, 44));
    sim.swarm_around(u, b1, Body::Build(b1), true);
    sim.swarm_around_last(
        u,
        b2,
        Body::Build(b2),
        true,
        MoveKind::ExploreTo,
        QueuePos::Last,
    );
    let dest = |sim: &Sim| -> Vec<Pos> {
        sim.units[u]
            .orders
            .iter()
            .filter_map(|o| match o.body {
                Body::Move(m) => Some(m.dest),
                _ => None,
            })
            .collect()
    };
    let before = dest(&sim);
    assert_eq!(before.len(), 2, "{:?}", sim.units[u].orders);
    // The builder is carried off, its first approach spent: the build on
    // `b1` heads the list and it is not beside it.
    sim.units[u].pos = tile_pos(30, 36);
    sim.units[u].orders.remove(0);
    sim.tick();
    let after = dest(&sim);
    assert_eq!(after.len(), 2, "{:?}", sim.units[u].orders);
    assert_ne!(after[1], before[1], "the second approach is laid afresh");
}

/// **A goody box's `QUEUE_FIRST` move leaves a builder's record at form
/// −1** (item 4422). `Unit::get_goody_box@005f7690` pushes a one-member
/// group and moves the **pool record** at `QUEUE_FIRST`:
/// `action_move_near` saves the leader's action orders, halts, stores
/// `get_form` (9 for a Citizen) at `QUEUE_NEW`, and `finish_insert`
/// re-issues the saved `BUILDORDER` through `action_swarm_around`, whose
/// `:111` writes the record's `form` −1. run1383's record 65 on 1180,
/// the Citizen `1/2`'s group stamped 808: ours 9, theirs −1.
///
/// Made to fail with `SimSwarm::set_form` emptied (the record keeps 9).
#[test]
fn a_goody_box_move_over_a_queued_build_leaves_its_record_at_form_minus_one() {
    let (mut sim, t, citizen, _) = alarm_sim();
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let u = sim.init_unit(0, citizen, tile_pos(30, 44));
    sim.swarm_around(u, b, Body::Build(b), true);
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, u);
    assert!(sim.push_group(&mut g, true));
    sim.group_action_move_to(
        &g,
        tile_pos(20, 44),
        QueuePos::First,
        false,
        movement::Angle(0),
        MoveKind::ExploreTo,
        false,
    );
    assert!(
        sim.units[u]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Build(x) if x == b)),
        "the build is re-issued: {:?}",
        sim.units[u].orders
    );
    assert_eq!(
        sim.gstate_mut(&g).map(|st| st.form),
        Some(-1),
        "the swarm's form, after the move's get_form"
    );
}

/// **A re-entry re-issues a queued build on whatever now holds its
/// site's number** (item 2229, `docs/AI.md` §215). `Group::finish_insert`
/// hands `action_swarm_around` the copy's `ox` and `whom` and no uid, and
/// the swarm asks only that the slot be alive: run788's `1/82`, re-entering
/// `2053` on 2972, takes `BUILD 2057` uid 214 for the copy of a build on
/// the closed `2057` uid 196. This crate dropped the copy on the dead
/// building's alive bit.
#[test]
fn a_re_entry_re_issues_a_queued_build_on_the_site_that_took_its_number() {
    let (mut sim, t, citizen, _) = alarm_sim();
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.cities.nation[0].human = false;
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    let b1 = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let b2 = sim.place_building(0, t.barracks, tile_pos(48, 36)).unwrap();
    let u = sim.init_unit(0, citizen, tile_pos(30, 44));
    sim.swarm_around(u, b1, Body::Build(b1), true);
    sim.swarm_around_last(
        u,
        b2,
        Body::Build(b2),
        true,
        MoveKind::ExploreTo,
        QueuePos::Last,
    );
    sim.close_building(b2, false);
    // The close's hold run out (`docs/COMBAT.md` §59.3), so the number is
    // free again.
    sim.buildings[b2].hold_frames = 0;
    let b3 = sim.place_building(0, t.barracks, tile_pos(48, 44)).unwrap();
    assert_eq!(sim.buildings[b3].index, sim.buildings[b2].index);
    // The builder is carried off, its first approach spent: the build on
    // `b1` heads the list and it is not beside it.
    sim.units[u].pos = tile_pos(30, 36);
    sim.units[u].orders.remove(0);
    sim.tick();
    let builds: Vec<usize> = sim.units[u]
        .orders
        .iter()
        .filter_map(|o| match o.body {
            Body::Build(b) => Some(b),
            _ => None,
        })
        .collect();
    assert_eq!(builds, vec![b1, b3], "{:?}", sim.units[u].orders);
}

/// **A closed site's builder walks on until its number is reused** (item
/// 644). `Unit::work@0060d180:319` ends the action on a `uid` mismatch,
/// and a closed building keeps its uid until `Objects::find_free` hands the
/// number to the next one. run157's `1/7` keeps its walk and `BUILDORDER`
/// on the camp the script placed and destroyed on 1176 to the end of the
/// capture; this crate used to drop both on the alive bit.
#[test]
fn a_closed_site_s_builder_walks_on_until_its_number_is_reused() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let u = spawn(&mut sim, 0, citizen, tile_pos(30, 44));
    sim.swarm_around(u, b, Body::Build(b), true);
    assert_eq!(sim.units[u].orders.len(), 2, "the approach, then the build");
    sim.close_building(b, false);
    let start = sim.units[u].pos;
    for _ in 0..3 {
        sim.tick();
    }
    assert!(
        sim.units[u]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Build(x) if x == b)),
        "the build on the closed site stands: {:?}",
        sim.units[u].orders
    );
    assert_ne!(sim.units[u].pos, start, "and the walk under it goes on");
    // Once the close's hold has run out (`docs/COMBAT.md` §59.3) the next
    // building takes the dead one's number, and the uid test fails.
    sim.buildings[b].hold_frames = 0;
    let b2 = sim.place_building(0, t.barracks, tile_pos(46, 40)).unwrap();
    assert_eq!(
        sim.buildings[b2].index, sim.buildings[b].index,
        "the number is reused"
    );
    sim.tick();
    assert!(
        !sim.units[u]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Build(x) if x == b)),
        "a reused number ends it: {:?}",
        sim.units[u].orders
    );
}

/// **A closed building's number is held thirty frames** (item 3335,
/// `docs/COMBAT.md` §59.3): `Build::close` reaches `Object::close` through
/// `Wall::close:155`, whose last write to an active object is `hold_frames
/// = 0x1e`, and `Objects::process_all`'s building band takes one off a
/// frame. run970b's script places a Woodcutter's Camp on 1176, destroys
/// it and places another: theirs' second is `1/2010`, the first's 2009
/// still held.
#[test]
fn a_closed_building_s_number_is_held_thirty_frames() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    sim.close_building(b, false);
    assert_eq!(sim.buildings[b].hold_frames, Sim::CLOSE_HOLD);
    let b2 = sim.place_building(0, t.barracks, tile_pos(46, 40)).unwrap();
    assert_eq!(
        sim.buildings[b2].index,
        sim.buildings[b].index + 1,
        "a held number is not reused"
    );
    for _ in 0..Sim::CLOSE_HOLD {
        sim.tick();
    }
    assert_eq!(sim.buildings[b].hold_frames, 0, "one off a frame");
    let b3 = sim.place_building(0, t.barracks, tile_pos(40, 46)).unwrap();
    assert_eq!(
        sim.buildings[b3].index, sim.buildings[b].index,
        "and then it is"
    );
}

#[test]
fn one_builder_finishes_a_barracks_in_job_time_frames_and_the_site_grows() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    assert_eq!(sim.buildings[b].constr_time, 42_000);
    assert_eq!(
        sim.buildings[b].construct_hits, 1,
        "a site starts at one hit point"
    );
    let u = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
    sim.order_build(u, b);
    let mut frames = 0;
    while !sim.buildings[b].active {
        sim.tick();
        frames += 1;
        assert!(frames < 1000);
    }
    // A builder standing on the footprint walks off it first — `do_build`
    // kills itself and `action_swarm_around` re-queues an approach to the
    // ring `min(xs, ys) × 96 + 48`, nudged 48 further out (`docs/ORDERS.md`
    // §5.2, §5.4): one frame for that, sixteen to walk the 384 units at 25 a
    // frame, one for the build order to be current again — eighteen — and
    // then `JOB_TIME` frames at `ACCEL_CONSTRUCT` 1/1.
    assert_eq!(
        frames,
        420 + 18,
        "the walk off the footprint, then JOB_TIME"
    );
    assert!(sim.buildings[b].started);
    assert_eq!(sim.buildings[b].hits, 1200);
    assert_eq!(sim.buildings[b].health, 1200);
    assert!(
        sim.units[u].orders.is_empty()
            || !matches!(sim.units[u].orders[0].body, crate::orders::Body::Build(_)),
        "the order ends with the building"
    );
    // Midway the site was at about half health.
    let b2 = sim.place_building(0, t.barracks, tile_pos(46, 40)).unwrap();
    sim.order_build(u, b2);
    // Put the citizen — and its body, which would otherwise chase it across
    // six tiles and slow its turn — on the new site.
    sim.units[u].pos = tile_pos(46, 40);
    sim.units[u].movement.body.pos = tile_pos(46, 40);
    for _ in 0..210 {
        sim.tick();
    }
    // Eighteen frames to walk off the footprint again, then 100 a frame;
    // the site's hit points follow the progress (`docs/CITIES.md` §3.4).
    assert_eq!(sim.buildings[b2].job_counter, (210 - 18) * 100);
    assert!(
        (545..=550).contains(&sim.buildings[b2].construct_hits),
        "{}",
        sim.buildings[b2].construct_hits
    );
}

/// **A decoy builds nothing** (item 3295, `Unit::do_build@005eebf0`'s
/// `test byte [edi+0x68], 1; jne` at `5eeedd`, after the work animation and
/// the turn and before the construction): the sweep found the crate had
/// no such return. A decoy standing at its site, order kept, adds not a
/// frame of work, where the same builder undecoyed adds 100 a frame.
///
/// Made to fail with the decoy return dropped from `do_build_steps`.
#[test]
fn a_decoy_builder_adds_nothing_to_its_site() {
    let run = |decoy: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        let b = sim.place_building(0, t.barracks, tile_pos(46, 40)).unwrap();
        let u = spawn(&mut sim, 0, citizen, tile_pos(46, 40));
        sim.units[u].decoy = decoy;
        sim.order_build(u, b);
        for _ in 0..60 {
            sim.tick();
        }
        let keeps = sim.units[u]
            .orders
            .iter()
            .any(|o| matches!(o.body, crate::orders::Body::Build(x) if x == b));
        (sim.buildings[b].job_counter, keeps)
    };
    let (work, _) = run(false);
    assert!(work > 0, "a builder adds work: {work}");
    assert_eq!(
        run(true),
        (0, true),
        "a decoy adds none and keeps the order"
    );
}

/// **A builder with a build queued behind the site it just finished takes
/// the gather only from a group of two Citizens** (item 3295,
/// `Unit::do_build@005eebf0`, `5eefc6`–`5ef050`: with orders left, the
/// site a gather type and no University, the unit's group `normalize`d and
/// `count(COUNT_PEASANTS)` read; below two it is `check_build_order`, from
/// two the same adoption as an idle builder's). The crate sent every such
/// builder to `check_build_order`.
///
/// Made to fail with the group count dropped from `do_build_steps`.
#[test]
fn a_finished_builder_with_a_queued_build_gathers_only_from_a_group_of_two() {
    use crate::orders::{Body, index};
    let run = |members: usize| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.cities.nation[0].human = true;
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        let site = sim.place_building(0, t.farm, tile_pos(44, 20)).unwrap();
        let later = sim.place_building(0, t.farm, tile_pos(44, 26)).unwrap();
        let us: Vec<usize> = (0..members)
            .map(|i| {
                let u = spawn(&mut sim, 0, citizen, tile_pos(43, 20 + i as i32));
                sim.units[u].on_map = true;
                u
            })
            .collect();
        let mut g = crate::groups::group::Group::stack(0);
        for &u in &us {
            sim.group_add(&mut g, u);
        }
        assert!(sim.push_group(&mut g, true));
        let builder = us[0];
        sim.add_build_order(builder, site, QueuePos::New, true);
        sim.add_build_order(builder, later, QueuePos::Last, true);
        // One frame of work from done.
        sim.buildings[site].job_counter = sim.buildings[site].constr_time.saturating_sub(100);
        let mut frames = 0;
        while !sim.buildings[site].active {
            sim.tick();
            frames += 1;
            assert!(frames < 400, "the site should finish");
        }
        let front = sim.units[builder]
            .orders
            .front()
            .map(|o| (o.index(), o.body.clone()));
        (front, later)
    };
    let (front, _) = run(1);
    assert_eq!(
        front.map(|f| f.0),
        Some(index::BUILD_AT),
        "alone: the queued site is re-added"
    );
    let (front, _) = run(2);
    assert!(
        matches!(front, Some((i, Body::Gather(_))) if i == index::GATHER),
        "two Citizens: the site is gathered: {front:?}"
    );
}

#[test]
fn two_builders_are_one_and_a_half_builders() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    for _ in 0..2 {
        let u = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
        sim.order_build(u, b);
    }
    let mut frames = 0;
    while !sim.buildings[b].active {
        sim.tick();
        frames += 1;
        assert!(frames < 1000);
    }
    // The same eighteen-frame walk off the footprint for both, then
    // `42000 / (100 + 50)` a frame.
    assert_eq!(
        frames,
        280 + 18,
        "the walk, then 42000 / (100 + 50) a frame"
    );
}

/// `Object::disband(full)` through [`crate::units::disband::disband_steps`] (item
/// 3346): a full disband returns the whole price; a finished building
/// disbanded part-way returns nothing; and a Lakota owner's raze makes the
/// part-way one full (`LAKOTA_RAZE_PRICE != 0`).
#[test]
fn a_full_disband_returns_the_price_and_a_lakota_raze_makes_every_disband_full() {
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    // The goods in front of the tree, so `type_avail` is asked of each.
    let mut tree = TechTree::new();
    for name in ["Food", "Timber", "Wealth", "Knowledge", "Metal", "Oil"] {
        tree.add(TypeDef::good(name));
    }
    sim.set_tech_tree(tree);
    let pos = tile_pos(32, 32);
    let b = sim.place_building(0, t.village, pos).unwrap();
    for _ in 0..300 {
        sim.do_construct(b, 100);
        sim.buildings[b].helpers = 0;
    }
    let price = sim.building_price(0, t.village);
    assert!(price.iter().any(|&p| p > 0));
    let before = sim.economy.ledgers[0].bucket;
    sim.disband_building(b, true);
    for g in 0..price.len() {
        assert_eq!(
            sim.economy.ledgers[0].bucket[g] - before[g],
            price[g],
            "good {g}"
        );
    }
    let b = sim.place_building(0, t.village, pos).unwrap();
    finish(&mut sim, b);
    let before = sim.economy.ledgers[0].bucket;
    sim.disband_building(b, false);
    assert!(!sim.buildings[b].alive);
    assert_eq!(
        sim.economy.ledgers[0].bucket, before,
        "a finished building: nothing"
    );
    // A person who lost a city waits 75 frames for the next (`0x2d`).
    sim.frame += 75;
    let b = sim.place_building(0, t.village, pos).unwrap();
    finish(&mut sim, b);
    sim.cities.nation[0].lakota = true;
    sim.tables.tuning.lakota_raze_price = 1;
    let price = sim.building_price(0, t.village);
    let before = sim.economy.ledgers[0].bucket;
    sim.disband_building(b, false);
    for g in 0..price.len() {
        assert_eq!(
            sim.economy.ledgers[0].bucket[g] - before[g],
            price[g],
            "raze, good {g}"
        );
    }
}

/// **A disband prices after the close** (item 3516): `disband@006455c0`
/// closes the building before it reads the price, so the building no longer
/// counts in its own type's ramp. Two barracks with a `SUPPORT` ramp, the
/// second disbanded full: the refund is the one-barracks price, not the
/// two-barracks one the live count would read (run1162c's site `1/2038`,
/// 160 timber against 180).
#[test]
fn a_disband_refunds_the_price_without_itself_in_the_ramp() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tables.build_types[t.barracks].price = sim.tables.build_types[t.barracks]
        .price
        .clone()
        .with_support(economy::Resource::Timber, 20);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let a = sim.place_building(0, t.barracks, tile_pos(24, 40)).unwrap();
    finish(&mut sim, a);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let live = sim.building_price(0, t.barracks);
    let before = sim.economy.ledgers[0].bucket;
    sim.disband_building(b, true);
    assert!(!sim.buildings[b].alive);
    let closed = sim.building_price(0, t.barracks);
    assert_ne!(live, closed, "the ramp counts the building while it stands");
    for g in 0..closed.len() {
        assert_eq!(
            sim.economy.ledgers[0].bucket[g] - before[g],
            closed[g],
            "good {g}: the price after the close"
        );
    }
}

#[test]
fn a_nomads_first_city_takes_three_times_as_long_and_is_refunded_by_what_is_left() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let b = sim.place_building(0, t.village, tile_pos(32, 32)).unwrap();
    assert_eq!(
        sim.buildings[b].constr_time, 180_000,
        "CAPITAL_BUILD_TIME 300 %"
    );
    // Build a sixth of it, then cancel: five sixths of the price come back.
    let before = sim.economy.ledgers[0].bucket[1];
    for _ in 0..300 {
        sim.do_construct(b, 100);
        sim.buildings[b].helpers = 0;
    }
    assert_eq!(sim.buildings[b].job_counter, 30_000);
    sim.disband_building(b, false);
    assert!(!sim.buildings[b].alive);
    assert_eq!(sim.economy.ledgers[0].bucket[1], before + 83);
    // Past the type's own `job_time × 100` — sixty thousand — the partial
    // refund gate closes, tripled clock or not: the original tests
    // `job_counter < type.time(who)`, the unmodified figure.
    let b = sim.place_building(0, t.village, tile_pos(32, 32)).unwrap();
    for _ in 0..700 {
        sim.do_construct(b, 100);
        sim.buildings[b].helpers = 0;
    }
    let before = sim.economy.ledgers[0].bucket[1];
    sim.disband_building(b, false);
    assert_eq!(sim.economy.ledgers[0].bucket[1], before);
    // Its tiles are free again.
    assert_eq!(
        sim.world.tile_mask(tile_pos(32, 32).tile()) & tile::OBJECT,
        0
    );
    assert_eq!(
        sim.blocked_site(Some(0), t.village, tile_pos(32, 32), None),
        Blocked::Clear
    );
}

/// **`Wall::do_construct@006434d0`'s `recharging`** (sweep `wall_do_construct`):
/// the first builder of a frame counts the site once (`BuildData +0x7a += 1`,
/// `+0x60 |= 0x800`), a second builder the same frame does not, and
/// `Build::activate@00623e20:132` starts the count again from nothing.
#[test]
fn a_site_counts_once_a_frame_and_activation_clears_it() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let b = sim.place_building(0, t.village, tile_pos(32, 32)).unwrap();
    sim.do_construct(b, 100);
    assert_eq!(sim.buildings[b].recharging, 1);
    assert!(sim.buildings[b].gather_bumped);
    sim.do_construct(b, 100);
    assert_eq!(
        sim.buildings[b].recharging, 1,
        "the second builder is not counted"
    );
    sim.buildings[b].helpers = 0;
    sim.buildings[b].gather_bumped = false;
    sim.do_construct(b, 100);
    assert_eq!(sim.buildings[b].recharging, 2);
    assert!(sim.do_construct(b, 1_000_000), "finished");
    assert!(sim.buildings[b].active);
    assert_eq!(sim.buildings[b].recharging, 0, "activate zeroes it");
}

#[test]
fn a_placed_ghost_is_free_to_cancel_and_blocks_nothing_but_placement() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let b = sim.place_building(0, t.village, tile_pos(32, 32)).unwrap();
    let before = sim.economy.ledgers[0].bucket[1];
    // The site verdict (spacing) wins over the tile verdict, so ask the
    // tile: a placed, unstarted building already blocks its tiles.
    assert_eq!(
        sim.blocked_tcoord(Some(0), t.village, tile_pos(32, 32).tile(), None),
        Blocked::Building
    );
    assert_eq!(
        sim.blocked_site(Some(0), t.village, tile_pos(32, 32), None),
        Blocked::CityDistance
    );
    sim.disband_building(b, false);
    assert_eq!(
        sim.economy.ledgers[0].bucket[1],
        before + 100,
        "the whole price: nothing was built"
    );
}

#[test]
fn a_building_bleeds_in_enemy_territory_and_a_ghost_is_removed() {
    let mut sim = world_sim();
    // This measures a refund; the city's own trickle is switched off so
    // the ledger moves for no other reason.
    sim.tables.tuning.city_gather = [0; 6];
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    // Player 1 takes the ground under it.
    sim.world
        .set_owner(tile_pos(40, 40).cell(), Owner::Player(1), Owner::None);
    let hits = sim.buildings[b].hits;
    for _ in 0..64 {
        sim.tick();
    }
    assert_eq!(
        sim.buildings[b].damage,
        8 * 2,
        "eight hits every thirty-two frames"
    );
    assert_eq!(sim.buildings[b].health, hits - 16);
    // A ghost on enemy ground is simply removed, with its price back.
    let g = sim.place_building(0, t.barracks, tile_pos(46, 46)).unwrap();
    sim.world
        .set_owner(tile_pos(46, 46).cell(), Owner::Player(1), Owner::None);
    let before = sim.economy.ledgers[0].bucket[1];
    for _ in 0..32 {
        sim.tick();
    }
    assert!(!sim.buildings[g].alive);
    assert_eq!(sim.economy.ledgers[0].bucket[1], before + 100);
}

/// **While the rush rules bar war, a building on a rival's land bleeds on
/// the sixteen-frame step** (item 5460, `docs/RECGAME.md` §203):
/// `Wall::process@00640450` asks `(frame + o) & 31` only when `rush_rules
/// == 0 || Game::war_allowed`. Row 1059 (`RUSH_RULES` 5): seat 5's ghost
/// `5/2026`, on ground seat 2's border took, is disbanded on 7,718 (phase
/// 9,744, ≡ 16 mod 32) in the original.
#[test]
fn a_building_on_a_rival_s_land_bleeds_every_sixteen_frames_while_the_rush_rules_bar_war() {
    let mut sim = world_sim();
    sim.tables.tuning.city_gather = [0; 6];
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    sim.world
        .set_owner(tile_pos(40, 40).cell(), Owner::Player(1), Owner::None);
    // A phase of 16 mod 32: the step the rush rules add.
    let f = (1000..)
        .find(|f| sim.buildings[b].phase(*f) % 32 == 16)
        .unwrap();
    sim.process_building(b, f);
    assert_eq!(
        sim.buildings[b].damage, 0,
        "no rush rules: the 32-frame step"
    );
    sim.ai.lobby.rush_rules = 5;
    assert!(!sim.war_allowed(), "every leader below age five");
    sim.process_building(b, f + 32);
    assert_eq!(sim.buildings[b].damage, 8, "war barred: the 16-frame step");
    for p in &mut sim.tech {
        p.ages = 5;
    }
    assert!(sim.war_allowed());
    sim.process_building(b, f + 64);
    assert_eq!(sim.buildings[b].damage, 8, "war allowed: the 32-frame step");
    sim.process_building(b, f + 80);
    assert_eq!(sim.buildings[b].damage, 16);
    // A ghost on the 16 mod 32 step, war barred: removed.
    for p in &mut sim.tech {
        p.ages = 0;
    }
    let g = sim.place_building(0, t.barracks, tile_pos(46, 46)).unwrap();
    sim.world
        .set_owner(tile_pos(46, 46).cell(), Owner::Player(1), Owner::None);
    let f = (1000..)
        .find(|f| sim.buildings[g].phase(*f) % 32 == 16)
        .unwrap();
    sim.process_building(g, f);
    assert!(
        !sim.buildings[g].alive,
        "the ghost is disbanded on the rush step"
    );
}

/// **A building on the ground of a leader holding Computerization is seen
/// by that leader** (item 5118, `docs/RECGAME.md` §35.1):
/// `Wall::process@00640450`, between the enemy-land refusals and the
/// started test, ors the land's owner into `ever_seen` (`+0x62`) when
/// `leader_flags & 0x2000` (the territory reveal) is set, then calls
/// `check_ever_seen(this, 1)`. Row 132's seat-1 city `1/2044` on seat 5's
/// land read `ever_seen` 202 in ours and 234 in the original from 3109.
#[test]
fn a_building_on_a_computerized_rival_s_ground_is_ever_seen_by_it() {
    use crate::tech::{Kind, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let mut tree = sim.tables.tech_tree.clone();
    let computerization = tree.types.len();
    tree.types
        .push(TypeDef::new("Computerization", Kind::Final));
    tree.roles.territory_reveal_preq = Some(computerization);
    sim.set_tech_tree(tree);
    for p in &mut sim.tech {
        p.tech.resize(computerization + 1, false);
    }
    sim.world
        .set_owner(tile_pos(40, 40).cell(), Owner::Player(1), Owner::None);
    let f = (1000..)
        .find(|f| sim.buildings[b].phase(*f) % 32 == 0)
        .unwrap();
    let before = sim.buildings[b].ever_seen & 2;
    assert_eq!(before, 0, "nobody of seat 1 has looked");
    sim.process_building(b, f);
    assert_eq!(sim.buildings[b].damage, 8, "the bleed's step");
    assert_eq!(sim.buildings[b].ever_seen & 2, 0, "without the bonus");
    sim.tech[1].tech[computerization] = true;
    sim.process_building(b, f + 16);
    assert_eq!(sim.buildings[b].ever_seen & 2, 0, "off the 32-frame step");
    sim.process_building(b, f + 32);
    assert_eq!(
        sim.buildings[b].ever_seen & 2,
        2,
        "the land's owner holds Computerization: its bit"
    );
    assert_eq!(sim.buildings[b].damage, 16, "and the bleed still lands");
}

/// **A capital shows itself to the leader who hunts its owner, on whatever
/// frame it is processed** (item 5606, `docs/RECGAME.md` §243.2):
/// `Build::process@0061edf0:566`–`:580`, under `team_style` 2 alone. The
/// original, run on run2906's packet, takes the bit at 0, 1 and 77 frames
/// off the capital's phase of 200, and lights the ground by
/// `Wall::update_local_seen` once.
#[test]
fn a_capital_is_ever_seen_by_the_leader_who_hunts_its_owner() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    assert!(sim.cities.cities[c].capital);
    assert_eq!(sim.leader_target(1), 0, "leader 1 hunts leader 0");
    let off = (1000..)
        .find(|f| sim.buildings[b].phase(*f) % 200 == 77)
        .unwrap();
    sim.frame = off;
    let seen = |sim: &Sim, style: i32, capital: bool, beaten: bool| {
        let mut s = sim.clone();
        s.ai.lobby.team_style = style;
        s.cities.cities[c].capital = capital;
        s.leaders.defeated[1] = beaten;
        s.buildings[b].ever_seen = 1;
        s.process_building_tail(b, off);
        s.buildings[b].ever_seen
    };
    assert_eq!(seen(&sim, 2, true, false), 3, "the hunter's bit");
    assert_eq!(seen(&sim, 1, true, false), 1, "another team style");
    assert_eq!(seen(&sim, 2, false, false), 1, "a city that is no capital");
    assert_eq!(seen(&sim, 2, true, true), 1, "a beaten leader hunts nobody");
    // The write lights the ground, once.
    let side = (sim.world.width() * 2) as usize;
    let half = side * (sim.world.height() * 2) as usize;
    assert!(sim.world.set_fog(vec![0; half]));
    sim.ai.lobby.team_style = 2;
    sim.buildings[b].ever_seen = 1;
    let mut dark = sim.clone();
    dark.buildings[b].ever_seen = 3;
    dark.process_building_tail(b, off);
    let already = dark.update_local_seen_build(b);
    sim.process_building_tail(b, off);
    assert_eq!(sim.update_local_seen_build(b), 0, "the write lit it");
    assert!(already > 0, "a bit already there lights nothing");
}

#[test]
fn the_clock_is_rebaked_when_the_wall_stats_go_stale() {
    // Two land regions, so a nomad may place a foothold city in each.
    let mut w = World::new(16, 16);
    w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(7, 15));
    w.fill_region(Terrain::Land, Cell::new(8, 0), Cell::new(15, 15));
    let mut sim = Sim::new(Tuning::RON, w, 2);
    for l in &mut sim.economy.ledgers {
        l.bucket = [10_000; economy::RESOURCES];
    }
    let t = install_types(&mut sim);
    // `BUILDINGS_FASTER_1..3`'s prerequisites, as the shipped file's
    // Construction, Architecture and Engineering.
    let mut tree = tech::TechTree::new();
    let ladder = ["Construction", "Architecture", "Engineering"]
        .map(|n| tree.add(tech::TypeDef::plain(n, 0)));
    tree.roles.buildings_speed_preq = ladder.map(Some);
    sim.set_tech_tree(tree);
    // A nomad places two cities: both clocks are tripled. When the first
    // finishes, `calc_wall_stats` on the next frame re-bakes the second at
    // the plain rate — the ×3 is not frozen at placement.
    sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
    let a = sim.place_building(0, t.village, tile_pos(20, 32)).unwrap();
    let b = sim.place_building(0, t.village, tile_pos(48, 32)).unwrap();
    assert_eq!(sim.buildings[a].constr_time, 180_000);
    assert_eq!(sim.buildings[b].constr_time, 180_000);
    finish(&mut sim, a);
    assert!(sim.cities.wall_stats_dirty[0]);
    assert_eq!(
        sim.buildings[b].constr_time, 180_000,
        "not until Leader::process runs"
    );
    sim.tick();
    assert_eq!(sim.buildings[b].constr_time, 60_000);
    assert!(!sim.cities.wall_stats_dirty[0]);
    // A speed tech arriving mid-build does the same.
    for x in ladder {
        sim.tech[0].tech[x] = true;
    }
    sim.cities.wall_stats_dirty[0] = true;
    sim.tick();
    assert_eq!(sim.buildings[b].constr_time, 42_000);
}

/// **`Wall::set_type` leaves the hits to the wall stats** (item 3336):
/// neither `Wall::set_type@00640da0` nor `SubObject::set_type@00662450`
/// calls `update_hits`, so a Village become a Town keeps the Village's
/// figure until the next `calc_wall_stats`. run967g's who=1 cities on
/// block 20036 hold 6000 the frame they level and 12000 the frame after.
/// Made to fail with the call put back (item 3336's M5).
#[test]
fn a_set_type_keeps_the_hits_until_the_wall_stats_run() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    sim.tick();
    let before = sim.buildings[b].hits;
    sim.set_type(b, t.town);
    assert_eq!(sim.buildings[b].hits, before, "no re-rate on the spot");
    sim.cities.wall_stats_dirty[0] = true;
    sim.tick();
    assert_ne!(sim.buildings[b].hits, before, "the wall stats re-rate it");
}

/// Item 1476 (`docs/AI.md` §121): Construction is `BUILDINGS_FASTER_1`'s
/// and `BUILDINGS_HP_1`'s prerequisite. run636's who=1 gained it on 13782
/// and holds its five unfinished sites at `constr_time` 90000 and its
/// Smelter `1/2047` at `myhits` 1100 — a tenth off the clock, a tenth on
/// the hit points — where this crate held 100000 and 1000.
#[test]
fn construction_takes_a_tenth_off_the_clock_and_adds_a_tenth_to_the_hits() {
    let mut w = World::new(16, 16);
    w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(15, 15));
    let mut sim = Sim::new(Tuning::RON, w, 2);
    for l in &mut sim.economy.ledgers {
        l.bucket = [10_000; economy::RESOURCES];
    }
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let construction = tree.add(tech::TypeDef::plain("Construction", 0));
    let other = tree.add(tech::TypeDef::plain("Herbal Lore", 0));
    tree.roles.buildings_speed_preq = [Some(construction), None, None];
    tree.roles.buildings_hp_preq = [Some(construction), None, None];
    sim.set_tech_tree(tree);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 32)).unwrap();
    sim.tick();
    let (clock, hits) = (sim.buildings[b].constr_time, sim.buildings[b].hits);
    // A tech off both ladders moves neither.
    sim.tech[0].tech[other] = true;
    sim.cities.wall_stats_dirty[0] = true;
    sim.tick();
    assert_eq!(sim.buildings[b].constr_time, clock);
    assert_eq!(sim.buildings[b].hits, hits);
    sim.tech[0].tech[construction] = true;
    sim.cities.wall_stats_dirty[0] = true;
    sim.tick();
    assert_eq!(
        sim.buildings[b].constr_time,
        9 * clock / 10,
        "(10 − 1) × t / 10"
    );
    assert_eq!(
        sim.buildings[b].hits,
        110 * hits / 100,
        "BUILDING_HP_UPGRADE, 10 % a level"
    );
}

/// Item 1497 (`docs/GOLDEN.md` §62): a City with a Temple takes
/// `TEMPLE_UPGRADE_HP[level − 1]`, the level `Wall::update_hits` reads off
/// `TEMPLEHP4`, then `get_temple_hp` (`TEMPLEHP3` is 3, else 1 plus
/// `TEMPLEHP2`). `Nation::temple_level` held it and nothing wrote it, so
/// run683's City `1/2000` read `myhits` 6500 where the original's read
/// 16250 (level 4, 150 %) from the frame its Temple finished.
#[test]
fn the_temple_s_hit_point_level_follows_templehp_from_the_top() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let l2 = tree.add(tech::TypeDef::plain("TEMPLEHP2", 0));
    let l3 = tree.add(tech::TypeDef::plain("TEMPLEHP3", 0));
    let l4 = tree.add(tech::TypeDef::plain("TEMPLEHP4", 0));
    tree.roles.temple_hp_preq = [Some(l2), Some(l3), Some(l4)];
    sim.set_tech_tree(tree);
    assert_eq!(sim.temple_hp_level(0), 1, "none held");
    sim.tech[0].tech[l2] = true;
    assert_eq!(sim.temple_hp_level(0), 2);
    sim.tech[0].tech[l3] = true;
    assert_eq!(sim.temple_hp_level(0), 3);
    sim.tech[0].tech[l2] = false;
    assert_eq!(sim.temple_hp_level(0), 3, "TEMPLEHP3 alone is 3");
    sim.tech[0].tech[l3] = false;
    sim.tech[0].tech[l4] = true;
    assert_eq!(sim.temple_hp_level(0), 4, "TEMPLEHP4 alone is 4");
    assert_eq!(sim.temple_hp_level(1), 1, "the other player holds none");
}

/// **The President's clause of `BuildData::construct_time`** (item 1503, Great
/// Sahara at Toughest's Smelter `1/2053`, finished on 14363 at a clock of
/// 75187 — `100000 × 100 / 133`). `has_general(0, 0x163)` finds one of the
/// owner's THEPRESIDENT heroes, on the map and within `get_radius × 0xc0`
/// of the building less its footprint's `(x_size + y_size) × 0x60`.
///
/// Made to fail with the clause back at `president: false` (the clock stays
/// the base), with the owner test dropped (a rival's President shortens it),
/// and with the type test dropped (a Senator does).
#[test]
fn the_president_near_a_site_shortens_its_clock_by_a_quarter() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 32)).unwrap();
    let base = sim.buildings[b].constr_time;
    assert_eq!(sim.construct_time_of(b), base, "no President");
    let hero = |sim: &mut Sim, type_index: i32| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            type_index,
            cols: crate::ai::ai_load::UnitCols {
                unit_flags2: crate::ai::ai_load::uflags2::FLAG2_GENERAL,
                ..crate::ai::ai_load::UnitCols::default()
            },
            ..crate::UnitType::default()
        })
    };
    let senator = hero(&mut sim, 0x161);
    let president = hero(&mut sim, 0x163);
    let _ = sim.init_unit(0, senator, tile_pos(41, 33));
    assert_eq!(
        sim.construct_time_of(b),
        base,
        "a Senator is not The President"
    );
    let _ = sim.init_unit(1, president, tile_pos(41, 34));
    assert_eq!(sim.construct_time_of(b), base, "a rival's President");
    let far = sim.init_unit(0, president, tile_pos(110, 110));
    assert_eq!(sim.construct_time_of(b), base, "out of reach");
    sim.units[far].pos = tile_pos(41, 34);
    assert_eq!(
        sim.construct_time_of(b),
        base * 100 / (sim.tables.tuning.thepresident_building_speed + 100),
        "THEPRESIDENT_BUILDING_SPEED 33 %"
    );
}

/// **The Despot's unit plunder** (item 3279, `docs/AI.md` §259): a kill
/// beside the killer's Despot draws once per available good, knowledge
/// skipped, and adds `THEDESPOT_UNIT_PLUNDER` to the good whose `bucket +
/// roll % 25` is least. run943's who=1 took metal 44 → 59 on 10852 over
/// four draws.
///
/// Made to fail with the call dropped, with the Despot's owner test
/// dropped (the victim's own Despot pays), with the killer-and-victim
/// test dropped (a kill of one's own pays), and with knowledge not skipped
/// (its empty bucket wins).
#[test]
fn the_despot_beside_a_kill_plunders_the_least_stocked_good() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = t;
    let despot = sim.add_unit_type(crate::UnitType {
        hits: 100,
        type_index: 0x160,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let foot = sim.add_unit_type(crate::UnitType {
        hits: 40,
        type_index: 0x32,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        ..crate::UnitType::default()
    });
    let victim = sim.init_unit(0, foot, tile_pos(40, 40));
    let killer = sim.init_unit(1, foot, tile_pos(41, 40));
    // Food, timber, wealth and metal available; oil not; knowledge
    // available and empty, and skipped.
    sim.economy.holdings[1].available = [true, true, true, true, true, false];
    sim.economy.ledgers[1].bucket = [500, 500, 500, 0, 44, 0];
    let start = sim.economy.ledgers[1].bucket;
    sim.unit_plunder(victim, killer);
    assert_eq!(
        sim.economy.ledgers[1].bucket, start,
        "no Despot, no plunder"
    );
    let own = sim.init_unit(0, despot, tile_pos(40, 41));
    sim.unit_plunder(victim, killer);
    assert_eq!(
        sim.economy.ledgers[1].bucket, start,
        "the victim's own Despot"
    );
    let far = sim.init_unit(1, despot, tile_pos(110, 110));
    let rng = sim.rng;
    sim.unit_plunder(victim, killer);
    assert_eq!(
        sim.economy.ledgers[1].bucket, start,
        "a Despot out of reach"
    );
    assert_eq!(sim.rng, rng, "and no draw");
    let _ = own;
    sim.units[far].pos = tile_pos(41, 41);
    let mut want = sim.rng;
    for _ in 0..4 {
        let _ = want.roll();
    }
    sim.unit_plunder(victim, killer);
    assert_eq!(sim.rng, want, "four draws: food, timber, wealth, metal");
    assert_eq!(
        sim.economy.ledgers[1].bucket,
        [
            500,
            500,
            500,
            0,
            44 + sim.tables.tuning.thedespot_unit_plunder,
            0
        ],
        "metal, the least stocked of the four drawn; THEDESPOT_UNIT_PLUNDER 15"
    );
    assert_eq!(sim.tables.tuning.thedespot_unit_plunder, 15);
    // Its own side's kill, beside its own Despot: the leaders are one.
    let mate = sim.init_unit(0, foot, tile_pos(40, 39));
    let before = (sim.economy.ledgers[0].bucket, sim.rng);
    sim.unit_plunder(victim, mate);
    assert_eq!(
        (sim.economy.ledgers[0].bucket, sim.rng),
        before,
        "no plunder of one's own"
    );
}

/// **An Inca unit refunds a quarter of its price** (item 3788,
/// `docs/GOLDEN.md` §149.12): `Object::take_damage@00652020`'s
/// `LAB_00653354` arm calls `Unit::plunder(v, v.index, v.who, 0, 0)` for a
/// captain killed by a non-ally whose leader holds tribe bonus 2, and the
/// refund adds `INCA_REFUND`% of the type's price in each available good.
/// run1461b's who=2 took +25 timber and +25 metal for its Bombard.
#[test]
fn an_inca_unit_killed_by_an_enemy_refunds_a_quarter_of_its_price() {
    let mut sim = world_sim();
    let _ = install_types(&mut sim);
    let foot = sim.add_unit_type(crate::UnitType {
        hits: 40,
        type_index: 0x32,
        price: crate::economy::cost::Price {
            base: [64, 47, 0, 0, 100, 0],
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        ..crate::UnitType::default()
    });
    let victim = sim.init_unit(0, foot, tile_pos(40, 40));
    let killer = sim.init_unit(1, foot, tile_pos(41, 40));
    let mate = sim.init_unit(0, foot, tile_pos(40, 41));
    sim.economy.holdings[0].available = [true, true, true, true, true, false];
    sim.economy.ledgers[0].bucket = [500, 500, 500, 0, 44, 0];
    let start = sim.economy.ledgers[0].bucket;
    sim.inca_refund(victim, Obj::Unit(killer));
    assert_eq!(
        sim.economy.ledgers[0].bucket, start,
        "not the Inca, no refund"
    );
    sim.cities.nation[0].inca = true;
    sim.inca_refund(victim, Obj::Unit(mate));
    assert_eq!(sim.economy.ledgers[0].bucket, start, "its own side's kill");
    let price = sim.price_of(0, foot);
    let rng = sim.rng;
    sim.inca_refund(victim, Obj::Unit(killer));
    assert_eq!(sim.tables.tuning.inca_refund, 25);
    let want: Vec<i32> = (0..6)
        .map(|g| start[g] + if g == 5 { 0 } else { price[g] * 25 / 100 })
        .collect();
    assert_eq!(
        sim.economy.ledgers[0].bucket.to_vec(),
        want,
        "a quarter, oil unavailable"
    );
    assert_ne!(
        sim.economy.ledgers[0].bucket, start,
        "the price is not empty"
    );
    assert_eq!(sim.rng, rng, "and no draw");
}

/// **A transport's kill plunders as its cargo** (item 4631,
/// `docs/RECGAME.md` §14.4): `take_damage@00652020` at `6530a5`..`6530ba`
/// redirects a victim whose type carries `+0x2b4 & 0x10` to the head of
/// its `inside_down`, and `Unit::plunder@00605b00` asks that unit whether
/// it is a hero. run1815's who=1 took 100 wealth on 2882 for who=2's
/// barge `2/61`, carrying the Despot `2/24`, with its own Despot `1/14` in
/// reach: four draws, and `GENERAL_PLUNDER` beats the Despot's 15. An
/// empty transport (`js 0x6533b2`) pays nothing and draws nothing.
#[test]
fn a_transport_s_kill_plunders_as_its_cargo() {
    let mut sim = world_sim();
    let _ = install_types(&mut sim);
    let hero = sim.add_unit_type(crate::UnitType {
        hits: 100,
        type_index: 0x160,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let barge = sim.add_unit_type(crate::UnitType {
        hits: 200,
        type_index: 0x10e,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            unit_flags: crate::ai::ai_load::uflags::FLAG_TRANSPORT,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let foot = sim.add_unit_type(crate::UnitType {
        hits: 40,
        type_index: 0x32,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        ..crate::UnitType::default()
    });
    let boat = sim.init_unit(0, barge, tile_pos(40, 40));
    let killer = sim.init_unit(1, foot, tile_pos(41, 40));
    let _despot = sim.init_unit(1, hero, tile_pos(41, 41));
    sim.economy.holdings[1].available = [true, true, true, true, true, false];
    sim.economy.ledgers[1].bucket = [500, 500, 500, 0, 44, 0];
    let start = sim.economy.ledgers[1].bucket;
    let rng = sim.rng;
    sim.unit_plunder(boat, killer);
    assert_eq!(
        sim.economy.ledgers[1].bucket, start,
        "an empty barge pays nothing"
    );
    assert_eq!(sim.rng, rng, "and draws nothing, the Despot in reach");
    let rider = sim.init_unit(0, hero, tile_pos(40, 40));
    sim.units[rider].inside_unit = Some(boat);
    let mut want = sim.rng;
    for _ in 0..4 {
        let _ = want.roll();
    }
    sim.unit_plunder(boat, killer);
    assert_eq!(sim.rng, want, "four draws: the Despot's search found one");
    assert_eq!(
        sim.economy.ledgers[1].bucket,
        [500, 500, 600, 0, 44, 0],
        "GENERAL_PLUNDER 100 in wealth, over the Despot's 15 in metal"
    );
}

/// **A hero's killer takes `GENERAL_PLUNDER` in wealth** (item 3788):
/// `take_damage`'s `is(GENERAL)`/`is(CARA)`/`is(SUPPLYWAGON)` arm calls
/// `plunder(v, k, who, 0, 0)`, the base constant with no draw. run1461b's
/// who=2 took 100 wealth for who=1's Despot `1/28` on 1463.
#[test]
fn a_hero_s_killer_takes_general_plunder_in_wealth() {
    let mut sim = world_sim();
    let _ = install_types(&mut sim);
    let hero = sim.add_unit_type(crate::UnitType {
        hits: 100,
        type_index: 0x160,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let wagon = sim.add_unit_type(crate::UnitType {
        hits: 90,
        type_index: 0x3f,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::SUPPLY_OR_HERO,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let foot = sim.add_unit_type(crate::UnitType {
        hits: 40,
        type_index: 0x32,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        ..crate::UnitType::default()
    });
    let victim = sim.init_unit(0, hero, tile_pos(40, 40));
    let carrier = sim.init_unit(0, wagon, tile_pos(40, 42));
    let killer = sim.init_unit(1, foot, tile_pos(41, 40));
    sim.economy.holdings[1].available = [true, true, true, true, true, false];
    sim.economy.ledgers[1].bucket = [500, 500, 500, 0, 44, 0];
    let rng = sim.rng;
    sim.unit_plunder(victim, killer);
    assert_eq!(sim.tables.tuning.general_plunder, 100);
    assert_eq!(
        sim.economy.ledgers[1].bucket,
        [500, 500, 600, 0, 44, 0],
        "100 wealth"
    );
    sim.unit_plunder(carrier, killer);
    assert_eq!(sim.tables.tuning.caravan_plunder, 50);
    assert_eq!(
        sim.economy.ledgers[1].bucket,
        [500, 500, 650, 0, 44, 0],
        "a wagon's 50"
    );
    assert_eq!(sim.rng, rng, "and no draw");
}

/// **The Aztec slay arm** (item 3657, `docs/AI.md` §338):
/// `Object::take_damage@00652020`'s kill arm calls `plunder(v, k, who, 1,
/// 0)` for an Aztec killer whose trainer is by equality a Barracks,
/// Stable or Dock, whatever the victim and with no Despot near: one draw
/// per available good, and `(ages + 1) × AZTEC_SLAY_BONUS` up to
/// `AZTEC_SLAY_CAP` into the least stocked. run1308b's Heavy Horse Archer
/// `1/29` paid who=1 45 timber at Medieval (`ages` 2) on 2556.
///
/// Made to fail with the arm dropped, with the Aztec gate always held,
/// with the trainer gate always held, with `ages` read as `ages + 1`, and
/// with the steps' own Despot search inverted (a Despot cut of 15 on top,
/// 60 where theirs paid 45).
#[test]
fn an_aztec_kill_from_a_barracks_line_trainer_pays_its_age() {
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let stable_t = tree.add(TypeDef::building("Stable"));
    let village_t = tree.add(TypeDef::building("Village"));
    let mut rider = TypeDef::unit("Rider", crate::tech::UnitTraits::default());
    rider.where_ = Some(stable_t);
    let rider_t = tree.add(rider);
    let mut peasant = TypeDef::unit("Peasant", crate::tech::UnitTraits::default());
    peasant.where_ = Some(village_t);
    let peasant_t = tree.add(peasant);
    sim.set_tech_tree(tree);
    let stable = sim.add_build_type(sim.tables.build_types[t.barracks].clone());
    sim.tables.build_types[stable].ident = Ident::Stable;
    sim.tables.build_types[stable].tree = Some(stable_t);
    sim.tables.build_types[t.village].tree = Some(village_t);
    let foot = |tree| crate::UnitType {
        hits: 40,
        tree,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        ..crate::UnitType::default()
    };
    let (horse, citizen) = (
        sim.add_unit_type(foot(Some(rider_t))),
        sim.add_unit_type(foot(Some(peasant_t))),
    );
    assert_eq!(sim.trainer_ident(horse), Some(Ident::Stable));
    let victim = sim.init_unit(0, citizen, tile_pos(40, 40));
    let killer = sim.init_unit(1, horse, tile_pos(41, 40));
    let peasant_killer = sim.init_unit(1, citizen, tile_pos(41, 41));
    // Food, timber, wealth and metal available, oil not; knowledge
    // skipped. Timber is the least stocked.
    sim.economy.holdings[1].available = [true, true, true, true, true, false];
    sim.economy.ledgers[1].bucket = [20000, 12714, 20000, 0, 20000, 0];
    let start = sim.economy.ledgers[1].bucket;
    sim.tech[1].ages = 2;
    sim.unit_plunder(victim, killer);
    assert_eq!(sim.economy.ledgers[1].bucket, start, "not an Aztec");
    sim.cities.nation[1].aztecs = true;
    sim.unit_plunder(victim, peasant_killer);
    assert_eq!(sim.economy.ledgers[1].bucket, start, "a Village's unit");
    let mut want = sim.rng;
    for _ in 0..4 {
        let _ = want.roll();
    }
    sim.unit_plunder(victim, killer);
    assert_eq!(sim.rng, want, "four draws: food, timber, wealth, metal");
    assert_eq!(
        sim.economy.ledgers[1].bucket[1], 12759,
        "run1308b's 2557: (2 + 1) × AZTEC_SLAY_BONUS 15, no Despot cut"
    );
    sim.tech[1].ages = 7;
    sim.unit_plunder(victim, killer);
    assert_eq!(
        sim.economy.ledgers[1].bucket[1],
        12759 + sim.tables.tuning.aztec_slay_cap,
        "AZTEC_SLAY_CAP 60"
    );
    assert_eq!(
        (
            sim.tables.tuning.aztec_slay_bonus,
            sim.tables.tuning.aztec_slay_cap
        ),
        (15, 60)
    );
}

/// **The Aztec slayer's mark** (item 4637, `docs/RECGAME.md` §14.6):
/// `Object::take_damage@00652020` at `0x652947`..`0x6529da` sets the
/// victim captain's `unit_masks |= 0x4000` on a hit by an Aztec unit whose
/// trainer is by equality a Barracks, Stable or Dock, ahead of the kill
/// test; `process_healing`'s on-map arms clear it on a whole captain, the
/// garrison heal always; `Object::disband@006455c0` pays a marked captain's
/// last striker, an Aztec leader seated and alive, the slay arm's pay.
/// run1836's 10879: the Pikemen `2/49` marks the Citizen `0/1`.
#[test]
fn an_aztec_slayer_marks_its_victim_and_a_disband_pays_it() {
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let stable_t = tree.add(TypeDef::building("Stable"));
    let village_t = tree.add(TypeDef::building("Village"));
    let mut rider = TypeDef::unit("Rider", crate::tech::UnitTraits::default());
    rider.where_ = Some(stable_t);
    let rider_t = tree.add(rider);
    let mut peasant = TypeDef::unit("Peasant", crate::tech::UnitTraits::default());
    peasant.where_ = Some(village_t);
    let peasant_t = tree.add(peasant);
    sim.set_tech_tree(tree);
    let stable = sim.add_build_type(sim.tables.build_types[t.barracks].clone());
    sim.tables.build_types[stable].ident = Ident::Stable;
    sim.tables.build_types[stable].tree = Some(stable_t);
    sim.tables.build_types[t.village].tree = Some(village_t);
    let foot = |tree| crate::UnitType {
        hits: 40,
        tree,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::default()
        },
        ..crate::UnitType::default()
    };
    let (horse, citizen) = (
        sim.add_unit_type(foot(Some(rider_t))),
        sim.add_unit_type(foot(Some(peasant_t))),
    );
    let victim = sim.init_unit(0, citizen, tile_pos(40, 40));
    let killer = sim.init_unit(1, horse, tile_pos(41, 40));
    let peasant_killer = sim.init_unit(1, citizen, tile_pos(41, 41));
    sim.mark_slain_by_aztec(victim, killer);
    assert!(!sim.units[victim].slay_marked, "not an Aztec");
    sim.cities.nation[1].aztecs = true;
    sim.mark_slain_by_aztec(victim, peasant_killer);
    assert!(!sim.units[victim].slay_marked, "a Village's unit");
    sim.mark_slain_by_aztec(victim, killer);
    assert!(sim.units[victim].slay_marked, "a Stable's unit marks");

    // The heal's clear: a hurt captain keeps it, a whole one drops it.
    sim.units[victim].health -= 1;
    sim.heal_clears_slay_mark(victim);
    assert!(sim.units[victim].slay_marked, "still hurt");
    sim.units[victim].health += 1;
    sim.heal_clears_slay_mark(victim);
    assert!(!sim.units[victim].slay_marked, "whole: cleared");

    // The disband's plunder: the slay arm's pay to `damage_who`.
    sim.economy.holdings[1].available = [true, true, true, true, true, false];
    sim.economy.ledgers[1].bucket = [20000, 12714, 20000, 0, 20000, 0];
    let start = sim.economy.ledgers[1].bucket;
    sim.tech[1].ages = 2;
    sim.units[victim].combat.damage_o = i32::from(sim.units[killer].index);
    sim.units[victim].combat.damage_who = 1;
    sim.disband_slay_plunder(victim);
    assert_eq!(sim.economy.ledgers[1].bucket, start, "unmarked: no pay");
    sim.units[victim].slay_marked = true;
    sim.cities.nation[1].aztecs = false;
    sim.disband_slay_plunder(victim);
    assert_eq!(
        sim.economy.ledgers[1].bucket, start,
        "the striker's leader is not Aztec"
    );
    sim.cities.nation[1].aztecs = true;
    sim.leaders.defeated[1] = true;
    sim.disband_slay_plunder(victim);
    assert_eq!(sim.economy.ledgers[1].bucket, start, "a defeated leader");
    sim.leaders.defeated[1] = false;
    sim.disband_slay_plunder(victim);
    assert_eq!(
        sim.economy.ledgers[1].bucket[1], 12759,
        "(2 + 1) × AZTEC_SLAY_BONUS 15 into the least stocked"
    );
}

/// **An Iroquois leader's first Senate is free and instant** (item 3231,
/// `docs/AI.md` §254): `TypeData::get_cost@00664090`'s building arm returns
/// 0 (`006656f5`..`0066576b`) and `BuildData::construct_time@0062d5c0`'s
/// last arm sets the clock to 0, floored at 1, both on tribe bonus `0x12`,
/// `is(0x1b6, 0)`, `IROQUOIS_QUICK_SENATE` and a zero `high_buildings`
/// short for the type. run934's block 6982 has the original list the
/// Senate at val 80000 (a free type's `check_income` is 0x100), and block
/// 6983 its site `1/2023` at full `construct_hits`.
///
/// Made to fail with each arm dropped, and with the `high_buildings` test
/// dropped (the second Senate is priced and clocked).
#[test]
fn an_iroquois_leader_s_first_senate_is_free_and_instant() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let full = sim.building_price(0, t.senate);
    assert_ne!(full, [0; economy::RESOURCES], "a Senate costs");
    sim.tech[0].power = Some(crate::cities::nations::power::IROQUOIS);
    assert!(
        sim.tables.tech_tree.has_tribe_bonus(
            &sim.tables.setup,
            &sim.tech[0],
            crate::ai::tribe::IROQUOIS
        ),
        "the bonus holds in this setup"
    );
    assert_eq!(
        sim.building_price(0, t.senate),
        [0; economy::RESOURCES],
        "the first is free"
    );
    assert_ne!(
        sim.building_price(0, t.barracks),
        [0; economy::RESOURCES],
        "only the Senate"
    );
    assert_eq!(sim.building_price(1, t.senate), full, "another nation's");
    let b = sim.place_building(0, t.senate, tile_pos(40, 32)).unwrap();
    assert!(sim.buildings[b].constr_time > 1);
    assert_eq!(sim.construct_time_of(b), 1, "the first is instant");
    sim.tables.tuning.iroquois_quick_senate = 0;
    assert_eq!(
        sim.building_price(0, t.senate),
        full,
        "the constant gates it"
    );
    assert_eq!(sim.construct_time_of(b), sim.buildings[b].constr_time);
    sim.tables.tuning.iroquois_quick_senate = 1;
    if sim.cities.building_high[0].len() <= t.senate {
        sim.cities.building_high[0].resize(t.senate + 1, 0);
    }
    sim.cities.building_high[0][t.senate] = 1;
    assert_eq!(sim.building_price(0, t.senate), full, "one has stood");
    assert_eq!(sim.construct_time_of(b), sim.buildings[b].constr_time);
}

/// **The Senate arm of `LeaderData::type_avail@006e33a0`** (item 3597,
/// `docs/AI.md` §320.1): no capital, no Senate; a placed Senate site
/// (`num_queued[SENATE]`, which `Wall::increment_stats` files while the
/// site is inactive) refuses a second; and an active Senate in the capital
/// (`count_buildings(SENATE, 0, 1)`) keeps refusing it. The Maya Ancient
/// pair's who=1 listed the Senate for two cities on 4182 and the original
/// placed only the first.
///
/// Made to fail with the arm's call removed (the site answers 4).
#[test]
fn a_senate_site_or_a_finished_senate_in_the_capital_refuses_a_second() {
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let senate_t = tree.add(TypeDef::building("Senate"));
    sim.set_tech_tree(tree);
    sim.start_techs(0);
    sim.tables.build_types[t.senate].tree = Some(senate_t);
    assert_eq!(
        sim.type_avail(0, senate_t),
        tech::NOT_AVAILABLE,
        "no capital"
    );
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    assert!(
        sim.cities.cities[c].capital,
        "the first city is the capital"
    );
    assert_eq!(sim.type_avail(0, senate_t), tech::AVAILABLE);
    let b = sim.place_building(0, t.senate, tile_pos(40, 32)).unwrap();
    assert!(!sim.buildings[b].active);
    assert_eq!(
        sim.type_avail(0, senate_t),
        tech::NOT_AVAILABLE,
        "a placed site is num_queued"
    );
    finish(&mut sim, b);
    assert_eq!(
        sim.buildings[b].city,
        Some(c),
        "the Senate joins the capital"
    );
    assert_eq!(
        sim.type_avail(0, senate_t),
        tech::NOT_AVAILABLE,
        "an active Senate in the capital"
    );
    assert_eq!(
        sim.type_avail(1, senate_t),
        tech::NOT_AVAILABLE,
        "no capital of 1's"
    );
}

/// **The President's arm of `ObjectData::train_time`** (item 2491,
/// `train_time@006508c0:103`–`107`, `docs/AI.md` §225): a trained unit's time
/// at a building with one of the owner's THEPRESIDENT heroes in
/// `construct_time`'s reach takes `THEPRESIDENT_UNIT_BUILD_SPEED` (100 %)
/// off — the peace pair's Airbase `1/2005` trains a Strategic Bomber in 16500
/// on 4859, `33000 × 100 / 200` (run865's packet). A research entry, which
/// never reaches the arm, keeps its time.
///
/// Made to fail with the arm removed (the time stays whole) and with the
/// owner test of `president_near_building` dropped (a rival's President).
#[test]
fn the_president_near_a_trainer_halves_a_trained_unit_s_time() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.init_build(0, t.barracks, tile_pos(40, 32), false);
    finish(&mut sim, b);
    let ty = sim.add_unit_type(UnitType {
        hits: 40,
        times: crate::cities::production::Times {
            job_time: 225,
            research_premium_time: 2,
            job_extra_time: 10,
        },
        ..UnitType::default()
    });
    sim.roster.muster[0].researched[ty] = true;
    let c = [0; crate::economy::RESOURCES];
    sim.buildings[b]
        .queue
        .items
        .push(crate::cities::production::Item::queued(ty, &c));
    let base = sim.queue_target(b, 0);
    assert!(base > 1, "a time to halve");
    let president = sim.add_unit_type(crate::UnitType {
        hits: 100,
        type_index: 0x163,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let _ = sim.init_unit(1, president, tile_pos(41, 34));
    assert_eq!(sim.queue_target(b, 0), base, "a rival's President");
    let _ = sim.init_unit(0, president, tile_pos(41, 34));
    assert_eq!(
        sim.queue_target(b, 0),
        base * 100 / (sim.tables.tuning.thepresident_unit_build_speed + 100),
        "THEPRESIDENT_UNIT_BUILD_SPEED 100 %"
    );
    assert_eq!(sim.tables.tuning.thepresident_unit_build_speed, 100);
    sim.roster.muster[0].researched[ty] = false;
    let research = sim.queue_target(b, 0);
    for u in sim.units.iter_mut().filter(|u| u.owner == 0) {
        u.pos = tile_pos(110, 110);
    }
    assert_eq!(
        sim.queue_target(b, 0),
        research,
        "a research entry never reaches the arm"
    );
}

#[test]
fn a_repair_takes_twice_the_build_time_and_costs_the_price_again() {
    let mut sim = world_sim();
    // This measures a price; the city's own trickle is switched off so the
    // ledger moves for no other reason.
    sim.tables.tuning.city_gather = [0; 6];
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    sim.buildings[b].damage = 600;
    sim.buildings[b].sync_health();
    let u = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
    sim.order_repair(u, b);
    let before = sim.economy.ledgers[0].bucket[1];
    let mut frames = 0;
    while sim.buildings[b].damage > 0 {
        sim.tick();
        frames += 1;
        assert!(frames < 2000);
    }
    // (42000 << 9) / (1200 × 100) = 179.2 → 179 per 256 frames: 0.7 hits a
    // frame, 600 hits in 420 frames — the build time of the whole building
    // for half its hits, i.e. twice the build time for all of them.
    assert!((418..=422).contains(&frames), "{frames}");
    assert_eq!(
        before - sim.economy.ledgers[0].bucket[1],
        50,
        "half the hits, half the price"
    );
}

/// **An ally's repairer pays for a good the owner cannot use** (item 5534):
/// `Unit::do_repair@005ee420:233` asks `type_avail` of the repairer's leader
/// and the price of the site's owner's, and `get_cost` prices an unavailable
/// good beside its redirect. The owner here has no timber: its Barracks is
/// 100 timber still, and 150 wealth for the redirect.
#[test]
fn an_ally_s_repair_charges_the_good_its_owner_cannot_use() {
    let mut sim = world_sim();
    sim.tables.tuning.city_gather = [0; 6];
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 1, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(1, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    sim.leaders.allied[0][1] = true;
    sim.leaders.allied[1][0] = true;
    sim.economy.holdings[1].available[1] = false;
    sim.economy.holdings[1].discovered[1] = false;
    assert_eq!(sim.building_price(1, t.barracks)[1..3], [0, 150]);
    assert_eq!(sim.building_costs(1, t.barracks)[1..3], [100, 150]);
    sim.buildings[b].damage = 600;
    sim.buildings[b].sync_health();
    let u = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
    sim.order_repair(u, b);
    let before = sim.economy.ledgers[0].bucket;
    let mut frames = 0;
    while sim.buildings[b].damage > 0 {
        sim.tick();
        frames += 1;
        assert!(frames < 2000);
    }
    let paid = |g: usize| before[g] - sim.economy.ledgers[0].bucket[g];
    assert_eq!((paid(1), paid(2)), (50, 75), "half the hits, half of each");
}

/// **A repair prices the hits it mends against `hits_left`, which is never
/// below 0** (item 5098, `docs/ORDERS.md` §5.6): `Unit::do_repair@005ee420`
/// asks the site's vslot `+0x114`, `ObjectData::hits_left@006535c0`, which
/// answers 0 when `hits − damage` is negative and `min(hits, hits −
/// damage)` otherwise. Row 107's who 2 (run2096, state 4414) mended a
/// building at `hits` 2500 and `damage` 3750: read unclamped, `left` −1250
/// put `before` at −110 and `after` (−1248) at −109, and ours charged a
/// food and a wood from the escrow that theirs kept (`escrow` 1, 1; food
/// 6001, wood 12027). Clamped, both quotients are 0 and nothing is due on
/// the step that mends from past the hits (`repair_damage` clamps the
/// damage to the hits first, so it is one step). Here the Barracks' 1200
/// hits at 100 wood price twelve hits a wood: unclamped, `left` −300 puts
/// `before` at −25 and `after` at −24.
///
/// Made to fail with the view's `hits_left` back at `hits_now() − damage`.
#[test]
fn a_repair_past_the_building_s_hits_is_charged_nothing_until_it_is_back_under_them() {
    let mut sim = world_sim();
    sim.tables.tuning.city_gather = [0; 6];
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let hits = sim.buildings[b].hits_now();
    sim.buildings[b].damage = hits + 300;
    sim.buildings[b].sync_health();
    assert_eq!(sim.buildings[b].hits_left(), 0, "hits_left floors at 0");
    let u = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
    sim.order_repair(u, b);
    let before = sim.economy.ledgers[0].bucket[1];
    let mut frames = 0;
    while sim.buildings[b].damage > hits {
        sim.tick();
        frames += 1;
        assert!(frames < 10, "the first mending step clamps the damage");
    }
    assert_eq!(
        sim.economy.ledgers[0].bucket[1], before,
        "nothing is due on the step from past the hits"
    );
    while sim.buildings[b].damage > hits - 600 {
        sim.tick();
        frames += 1;
        assert!(frames < 4000);
    }
    assert_eq!(
        before - sim.economy.ledgers[0].bucket[1],
        50,
        "under the hits, half of them cost half the price, as before"
    );
}

/// **A repair's period reads `construct_time(1)`, which the President does
/// not shorten** (item 4720, `docs/RECGAME.md` §13.3):
/// `Unit::do_repair@005ee420` pushes 1 to the site's vslot `+0x18c`
/// (`0x5ee6f7`), and `construct_time@0062d5c0` returns the walked
/// `constr_time` before its Hanging Gardens, President and Iroquois arms
/// when its argument is non-zero. run1799's who=1 Small City `1/2039`, its
/// President near, mended at period 418 (54000) where the shortened 40601
/// gave 314, a point ahead of theirs on 4154.
///
/// Made to fail with the view's `construct_time` back at
/// `construct_time_of` (the 31578 clock: 134 per 256 frames, 600 hits in
/// about 315 frames).
#[test]
fn a_repair_beside_the_president_takes_the_unshortened_build_time() {
    let mut sim = world_sim();
    sim.tables.tuning.city_gather = [0; 6];
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let president = sim.add_unit_type(crate::UnitType {
        hits: 100,
        type_index: 0x163,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    let _ = sim.init_unit(0, president, tile_pos(41, 42));
    let base = sim.buildings[b].constr_time;
    assert!(sim.construct_time_of(b) < base, "the President is near");
    assert_eq!(sim.repair_construct_time(b), base, "construct_time(1)");
    sim.buildings[b].damage = 600;
    sim.buildings[b].sync_health();
    let u = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
    sim.order_repair(u, b);
    let mut frames = 0;
    while sim.buildings[b].damage > 0 {
        sim.tick();
        frames += 1;
        assert!(frames < 2000);
    }
    // (42000 << 9) / (1200 × 100) = 179 per 256 frames, as with no
    // President at all: 600 hits in 420 frames.
    assert!((418..=422).contains(&frames), "{frames}");
}

// ----------------------------------------------------------------------
// Cities
// ----------------------------------------------------------------------

/// A completion's road request precedes the radius sweep it triggers.
/// run721 holds the same transition on four newly attached buildings (AI §176).
#[test]
fn a_city_growth_does_not_retroactively_flag_its_new_members_roads() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (center, c) = city_at(&mut sim, &t, 0, 32, 32);
    let outside = sim.place_building(0, t.barracks, tile_pos(54, 32)).unwrap();
    finish(&mut sim, outside);
    assert_eq!(sim.buildings[outside].city, None);
    let mut sites = Vec::new();
    for (ty, pos) in [
        (t.barracks, tile_pos(40, 40)),
        (t.library, tile_pos(24, 40)),
        (t.market, tile_pos(40, 24)),
        (t.temple, tile_pos(24, 24)),
        (t.farm, tile_pos(44, 32)),
    ] {
        sites.push(sim.place_building(0, ty, pos).unwrap());
    }
    for &b in &sites[..4] {
        finish(&mut sim, b);
    }
    assert_eq!(sim.city_level_of(c), 1);
    for b in &mut sim.buildings {
        b.regen_roads = false;
    }
    finish(&mut sim, sites[4]);
    assert_eq!(sim.city_level_of(c), 2);
    assert_eq!(sim.buildings[outside].city, Some(c));
    assert!(sim.cities.cities[c].members.contains(&outside));
    assert!(
        !sim.buildings[outside].regen_roads,
        "joined after the road request"
    );
    for b in std::iter::once(center).chain(sites) {
        assert!(
            sim.buildings[b].regen_roads,
            "old member keeps its road request"
        );
    }
}

#[test]
fn a_city_levels_up_on_five_kinds_and_grows_its_radius() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    assert_eq!(sim.city_level_of(c), 1);
    assert_eq!(sim.radius_of(c), 20);
    let sites = [
        (t.barracks, tile_pos(40, 40)),
        (t.library, tile_pos(24, 40)),
        (t.market, tile_pos(40, 24)),
        (t.temple, tile_pos(24, 24)),
        (t.farm, tile_pos(44, 32)),
    ];
    let mut placed = Vec::new();
    for (ty, pos) in sites {
        let b = sim.place_building(0, ty, pos).unwrap();
        placed.push(b);
    }
    // Four kinds finished: still a city. The fifth finishes it.
    for &p in &placed[..4] {
        finish(&mut sim, p);
    }
    assert_eq!(sim.num_kinds(c), 5, "the city itself plus four");
    assert_eq!(sim.city_level_of(c), 1);
    finish(&mut sim, placed[4]);
    assert_eq!(sim.city_level_of(c), 2, "CITY_BUILDINGS + 1 distinct kinds");
    assert_eq!(sim.buildings[b].ty, Some(t.town));
    assert_eq!(sim.radius_of(c), 24);
    assert!(sim.world.tile_mask(tile_pos(32 + 23, 32).tile()) & tile::CITY_RADIUS != 0);
    // The Senate bonus arrives with the wall stats, on the next frame.
    sim.tick();
    // The city gained the new type's hits and kept its damage.
    // 2500 plus the Temple's level-1 25 % (item 1497: `TEMPLE_UPGRADE_HP[0]`,
    // which no level written here ever applied).
    assert_eq!(sim.buildings[b].hits, 3125);
    // Members got the senate bonus: a market in a Large City has 35 % more.
    let market = placed[2];
    assert_eq!(sim.buildings[market].hits, 1620);
    // A second farm is a kind already counted; nine kinds need four more.
    assert!(sim.ready_to_upgrade(c).is_none());
    let more = [
        (t.senate, tile_pos(20, 32)),
        (t.granary, tile_pos(32, 44)),
        (t.tower, tile_pos(32, 20)),
        (t.fort, tile_pos(44, 44)),
    ];
    for (ty, pos) in more {
        let b = sim
            .place_building(0, ty, pos)
            .unwrap_or_else(|e| panic!("{e:?}"));
        finish(&mut sim, b);
    }
    assert_eq!(sim.city_level_of(c), 3, "METRO_BUILDINGS + 1");
    assert_eq!(sim.buildings[b].ty, Some(t.metropolis));
    assert_eq!(sim.radius_of(c), 28);
    let _ = t.fort;
}

/// `Leader::gain_tech`'s buildings cascade, the city arm (`0x6dec2f`,
/// `docs/AI.md` §98): a city that already holds its kinds while the Large
/// City is still locked levels up **on the gain** of the Large City's
/// prerequisite, not at its next building's completion. East Indies'
/// London and Norwich did so with the Medieval Age in the original and
/// stood Small here until a building finished, which put the AI's `pop` at
/// 3 against 7 and every research offer at three sevenths.
#[test]
fn the_age_the_large_city_needs_levels_a_ready_city_up_on_the_gain() {
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let classical = tree.add(TypeDef::age("Classical Age", 0));
    let medieval = tree.add(TypeDef::age("Medieval Age", 1));
    let town = tree.add(TypeDef::building("Large City").needs(0, medieval));
    tree.ages[0] = Some(classical);
    tree.ages[1] = Some(medieval);
    tree.roles.town = Some(town);
    tree.add_tribe(tech::Tribe::default());
    tree.finalize();
    sim.tables.build_types[t.town].tree = Some(town);
    sim.tables.tech_tree = tree;
    for w in 0..sim.tech.len() {
        sim.tech[w] = tech::PlayerTech::new(&sim.tables.tech_tree);
    }
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let sites = [
        (t.barracks, tile_pos(40, 40)),
        (t.library, tile_pos(24, 40)),
        (t.market, tile_pos(40, 24)),
        (t.temple, tile_pos(24, 24)),
        (t.farm, tile_pos(44, 32)),
    ];
    for (ty, pos) in sites {
        let p = sim.place_building(0, ty, pos).unwrap();
        finish(&mut sim, p);
    }
    assert_eq!(sim.num_kinds(c), 6, "the kinds are there");
    assert_eq!(sim.city_level_of(c), 1, "the Large City is locked");
    assert_eq!(sim.ai.ai[0].census.pop, 1);
    sim.gain_tech(0, classical);
    assert_eq!(
        sim.city_level_of(c),
        1,
        "an age the Large City does not need"
    );
    sim.gain_tech(0, medieval);
    assert_eq!(sim.city_level_of(c), 2, "levelled up on the gain");
    assert_eq!(sim.buildings[b].ty, Some(t.town));
    assert_eq!(sim.ai.ai[0].census.pop, 3, "and `pop` follows it");
}

/// **A city ready twice counts its inner step twice** (item 5179): a
/// building whose completion makes a Village ready for a Town that is
/// already ready for a Metropolis. `City::check_upgrade@00738b20` takes
/// `before` ahead of its `set_type` and adds `get_pop_value() − before`
/// after `find_buildings`, which ends in `check_upgrade` again: the inner
/// call adds 3 → 5, the outer 1 → 5, and the sum reads 7 over a recount
/// of 5. Row 130 of the twentieth: who=2's Senate on 524 made its Village
/// a Metropolis, `pop` 2 → 8 theirs and 2 → 6 ours.
#[test]
fn a_city_ready_twice_counts_its_inner_upgrade_twice() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tables.tuning.city_buildings = 4;
    sim.tables.tuning.metro_buildings = 4;
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let sites = [
        (t.barracks, tile_pos(40, 40)),
        (t.library, tile_pos(24, 40)),
        (t.market, tile_pos(40, 24)),
    ];
    for (ty, pos) in sites {
        let p = sim.place_building(0, ty, pos).unwrap();
        finish(&mut sim, p);
    }
    assert_eq!(sim.num_kinds(c), 4, "one kind short of both levels");
    assert_eq!(sim.city_level_of(c), 1);
    let reg = sim
        .world
        .region_of(sim.buildings[b].pos.cell())
        .expect("the city stands in a region");
    let pop = |s: &crate::Sim| {
        (
            s.ai.ai[0].census.pop,
            crate::ai::Census::reg(&s.ai.ai[0].census.reg_pop, reg),
        )
    };
    assert_eq!(pop(&sim), (1, 1), "a Village is worth one");
    let p = sim.place_building(0, t.temple, tile_pos(24, 24)).unwrap();
    finish(&mut sim, p);
    assert_eq!(sim.city_level_of(c), 3, "a Town and then a Metropolis");
    assert_eq!(pop(&sim), (7, 7), "the Town's step to five, twice");
    sim.sync_pop_cities(0);
    assert_eq!(pop(&sim), (7, 7), "and a recount keeps the overlap");
}

/// **The Spice rare and the caravans' nation power scale a route** —
/// `Caravan::trade_value@0073d9d0`'s tail, on the leader of the end the
/// original passes in `ecx`/`edx`, which `compute_trade` makes the city's
/// own owner (`docs/CARAVAN.md` §4). Great Sahara's who=1 holds Spice,
/// and its two Villages' routes read 26 where 22 is the bare sum (item
/// 1189). Each city here is a Major City of one finished building, `1 + 4`
/// a side, in opposite corners, and the pair is foreign so each owner's
/// rare is its own: 10, doubled by band 3, half again foreign.
#[test]
fn spice_and_the_caravan_power_scale_a_route_on_the_computing_city_s_owner() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, c0) = city_at(&mut sim, &t, 0, 6, 6);
    let (b1, c1) = city_at(&mut sim, &t, 1, 56, 56);
    sim.buildings[b0].ty = Some(t.metropolis);
    sim.buildings[b1].ty = Some(t.metropolis);
    let v = sim.init_caravan(1, 0).expect("a slot");
    let slot = &mut sim.economy.caravans[1].slots[v];
    slot.city_a = Some(c1);
    slot.city_b = Some(c0);
    (slot.linked, slot.delivered) = (true, true);
    assert_eq!(
        sim.trade_value(c0, c1),
        30,
        "(5 + 5) · (3 + 3) / 3 · 3 / 2, bare"
    );
    sim.compute_trade(c0);
    sim.compute_trade(c1);
    assert_eq!(
        (
            sim.cities.cities[c0].trade_val,
            sim.cities.cities[c1].trade_val
        ),
        (240, 240),
        "30 · 16 / 2 at each end"
    );
    // Spice for who=1 alone: its own city's end is worth 30 · 120 / 100.
    sim.economy.ledgers[1].rare |= 1 << (economy::SPICE - economy::BASE_RARE);
    sim.compute_trade(c0);
    sim.compute_trade(c1);
    assert_eq!(
        (
            sim.cities.cities[c0].trade_val,
            sim.cities.cities[c1].trade_val
        ),
        (240, 288),
        "the rare is the computing city's owner's"
    );
    // The caravans' power for who=0 alone: 30 · 115 / 100.
    sim.tech[0].power = Some(0x15);
    sim.tech[0].has_city = true;
    sim.compute_trade(c0);
    assert_eq!(
        sim.cities.cities[c0].trade_val,
        34 * 8,
        "and so is the power"
    );
}

/// **A new route refreshes both its cities' trade** (item 1275):
/// `do_trade@005ed270:393–396` runs `City::compute_trade` on the two ends
/// the first time the order is stepped, after the pair is linked and before
/// `build_road`. The route itself adds nothing — it has not delivered — but
/// every route those cities already hold is re-summed at today's
/// `trade_value`, which a round trip is otherwise the only thing to
/// refresh. Great Sahara at Toughest's `1/52` takes city 2 ↔ 3 on 6587 and
/// city 2's delivered route to city 1 goes from 176 to 184.
#[test]
fn a_new_route_recomputes_the_trade_its_cities_already_hold() {
    use crate::orders::TradeOrder;
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 2;
    let (b0, c0) = city_at(&mut sim, &t, 0, 6, 6);
    let (b1, c1) = city_at(&mut sim, &t, 0, 32, 32);
    let (_, c2) = city_at(&mut sim, &t, 0, 56, 56);
    sim.buildings[b0].ty = Some(t.metropolis);
    sim.buildings[b1].ty = Some(t.metropolis);
    // The old route, city 0 ↔ 1, has delivered and was summed.
    let old = sim.init_caravan(0, 0).expect("a slot");
    let slot = &mut sim.economy.caravans[0].slots[old];
    slot.alive = true;
    slot.linked = true;
    slot.city_a = Some(c0);
    slot.city_b = Some(c1);
    slot.delivered = true;
    sim.compute_trade(c1);
    let before = sim.cities.cities[c1].trade_val;
    assert!(before > 0);
    // City 0 is worth less since: the stored sum is stale.
    sim.buildings[b0].ty = Some(t.village);
    let fresh = sim.trade_value(c1, c0) * 16 / 2;
    assert_ne!(fresh, before, "the partner's value moved");
    assert_eq!(sim.cities.cities[c1].trade_val, before);
    // A caravan at city 1 takes a route to city 2.
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let u = spawn(&mut sim, 0, citizen, tile_pos(34, 34));
    let v = sim.init_caravan(0, u).expect("a slot");
    sim.units[u].caravan = Some(v);
    sim.enqueue_order(
        u,
        crate::orders::Order {
            flags: 0,
            body: Body::Trade(TradeOrder {
                home: c1,
                dest: Some(c2),
                far: None,
                started: false,
                loaded: false,
            }),
        },
        crate::orders::QueuePos::New,
    );
    sim.do_trade(u);
    assert!(
        sim.economy.caravans[0].slots[v].linked,
        "the pair is linked"
    );
    assert!(!sim.economy.caravans[0].slots[v].delivered);
    assert_eq!(
        sim.cities.cities[c1].trade_val, fresh,
        "city 1's old route is re-summed at today's value"
    );
}

/// `LeaderData::pop` and `reg_pop` — `CityData::get_pop_value@00738450`,
/// which is **1, 3, 5** and not the level, summed over the leader's live
/// cities. The number is `create_units`' and `research_techs`' whole `base`
/// (`docs/AI.md` §27), and it was zero here until 2026-09-04.
#[test]
fn a_leader_s_pop_is_one_three_five_by_city_level() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let (b2, _) = city_at(&mut sim, &t, 1, 8, 8);
    let reg = sim
        .world
        .region_of(tile_pos(32, 32).cell())
        .expect("the city stands in a region");
    let pop = |s: &crate::Sim, who: usize| {
        (
            s.ai.ai[who].census.pop,
            crate::ai::Census::reg(&s.ai.ai[who].census.reg_pop, reg),
        )
    };
    assert_eq!(pop(&sim, 0), (1, 1), "a Small City is worth one");
    // Per leader, and the other leader's city is not in this one's count.
    assert_eq!(pop(&sim, 1).0, 1);
    // The Large City is three and the Major City five — `2 · level − 1`.
    sim.buildings[b].ty = Some(t.town);
    sim.sync_pop_cities(0);
    assert_eq!(pop(&sim, 0), (3, 3), "a Large City is worth three");
    sim.buildings[b].ty = Some(t.metropolis);
    sim.sync_pop_cities(0);
    assert_eq!(pop(&sim, 0), (5, 5), "a Major City is worth five");
    // A city that dies leaves with its own value, not with one.
    sim.close_building(b, true);
    assert_eq!(pop(&sim, 0), (0, 0));
    assert_eq!(pop(&sim, 1).0, 1, "the other leader is untouched");
    let _ = (b2, c);
}

// ----------------------------------------------------------------------
// Garrisons
// ----------------------------------------------------------------------

/// Run1827's Senator exits on its owner's phase. Each city flag, the
/// player's AI bit, the host's city bit and the preceding tick were also
/// checked independently on the original unit's frame-10206 packet.
#[test]
fn city_occupants_check_the_all_clear_on_the_players_phase() {
    let mut base = world_sim();
    let t = install_types(&mut base);
    let (host, city) = city_at(&mut base, &t, 1, 32, 32);
    let ty = base.add_unit_type(citizen_type(t.village));
    let u = spawn(&mut base, 1, ty, tile_pos(32, 32));
    base.go_inside(u, host);
    for (frame, human, alarm, attacked, village, exits) in [
        (31, false, false, false, true, true),
        (30, false, false, false, true, false),
        (31, true, false, false, true, false),
        (31, false, true, false, true, false),
        (31, false, false, true, true, false),
        (31, false, false, false, false, false),
    ] {
        let mut sim = base.clone();
        sim.frame = frame;
        sim.cities.nation[1].human = human;
        sim.cities.cities[city].alarm = alarm;
        sim.cities.cities[city].no_heal = attacked;
        if !village {
            sim.buildings[host].ty = Some(t.barracks);
        }
        sim.process_unit(u, frame, &mut Vec::new());
        assert_eq!(sim.units[u].inside.is_none(), exits);
        assert_eq!(sim.buildings[host].garrison.is_empty(), exits);
    }
}

/// `LeaderData::peasants_garr` (`+0xa28`, item 3964, `docs/AI.md` §408):
/// `Object::insert_inside@00647e90` adds one for a citizen captain going
/// into a building and `remove_from_inside` takes it off — and both skip a
/// decoy (`unit_masks & 1`), which this crate counted going in.
#[test]
fn a_decoy_moves_no_garrison_count_in_or_out() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(UnitType {
        worker: crate::orders::Worker::Citizen,
        ..citizen_type(t.village)
    });
    let c = spawn(&mut sim, 0, citizen, tile_pos(32, 32));
    sim.units[c].captain = true;
    sim.go_inside(c, b);
    assert_eq!(
        sim.ai.ai[0].census.peasants_garr, 1,
        "a citizen captain counts"
    );
    let d = spawn(&mut sim, 0, citizen, tile_pos(32, 32));
    sim.units[d].captain = true;
    sim.units[d].decoy = true;
    sim.go_inside(d, b);
    assert_eq!(
        sim.ai.ai[0].census.peasants_garr, 1,
        "a decoy goes in uncounted"
    );
    sim.eject_contents(b, false);
    for _ in 0..4 {
        sim.tick();
    }
    assert_eq!(sim.squads_inside(b), 0);
    assert_eq!(
        sim.ai.ai[0].census.peasants_garr, 0,
        "and comes out uncounted"
    );
}

/// **A unit that dies in a building leaves its chain** (item 4806,
/// `docs/RECGAME.md` §14.3): `Object::close@00647160`'s off-map arm runs
/// `remove_from_inside` before `remove_from_world`. A dead captain whose
/// squad lives hands its seat to the heir; the last of a squad leaves the
/// list, and a citizen takes `peasants_garr` down with it. run1848's
/// 10301: who=2's Catapults `2/306`, `2/307` die inside the Capital
/// `2/2068`, and on 10399, every live rider out, the city's `inside_down`
/// reads −1 in theirs where this crate's head was the dead `2/306`.
#[test]
fn a_unit_that_dies_in_a_building_leaves_its_garrison() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, _) = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(UnitType {
        worker: crate::orders::Worker::Citizen,
        ..citizen_type(t.village)
    });
    let c = spawn(&mut sim, 0, citizen, tile_pos(32, 32));
    let d = spawn(&mut sim, 0, citizen, tile_pos(32, 32));
    for u in [c, d] {
        sim.units[u].captain = true;
        sim.go_inside(u, city);
    }
    assert_eq!(sim.ai.ai[0].census.peasants_garr, 2);
    let head = |sim: &Sim| {
        let v = sim.object_bytes(city);
        i16::from_le_bytes([v[8], v[9]])
    };
    assert_eq!(head(&sim), sim.units[c].index);
    sim.die_quietly(c);
    assert_eq!(
        sim.buildings[city].garrison,
        vec![d],
        "the dead head leaves"
    );
    assert_eq!(
        sim.ai.ai[0].census.peasants_garr, 1,
        "and its count with it"
    );
    assert_eq!(sim.num_inside(city), 1);
    assert_eq!(head(&sim), sim.units[d].index);
    sim.die_quietly(d);
    assert!(sim.buildings[city].garrison.is_empty());
    assert_eq!(head(&sim), -1, "an empty chain reads -1");
    assert_eq!(sim.ai.ai[0].census.peasants_garr, 0);

    // A squad: the captain dies and the heir takes its seat.
    let mut squad = hoplite_type(t.barracks);
    squad.combat.uber_size = 3;
    squad.combat.block_radius = 48;
    let squad = sim.add_unit_type(squad);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let cap = sim.build_train(b, squad).unit;
    let members = sim.squad_members(cap);
    assert_eq!(members.len(), 3);
    sim.go_inside(cap, b);
    assert_eq!(sim.buildings[b].garrison, vec![cap]);
    sim.die_quietly(cap);
    let heir = sim.units[cap].o_up.map(|_| sim.captain_of(members[1]));
    assert_eq!(heir, Some(members[1]), "the next figure is the captain");
    assert_eq!(
        sim.buildings[b].garrison,
        vec![members[1]],
        "and holds the seat"
    );
    sim.die_quietly(members[1]);
    sim.die_quietly(members[2]);
    assert!(
        sim.buildings[b].garrison.is_empty(),
        "the last figure leaves"
    );
}

#[test]
fn a_full_town_admits_a_decoy_and_a_zero_cost_patriot() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let pos = tile_pos(32, 32);
    let (town, _) = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let mut patriot = citizen_type(t.village);
    patriot.price.pop = 0;
    patriot.garrison.gov_hero = true;
    let patriot = sim.add_unit_type(patriot);
    let limit = sim.garrison_limit(town);
    assert!(limit > 0);
    for _ in 0..limit {
        let u = spawn(&mut sim, 0, citizen, pos);
        assert_eq!(sim.garrison(u, town), Ok(()));
    }
    let decoy = spawn(&mut sim, 0, citizen, pos);
    assert_eq!(sim.garrison(decoy, town), Err(GarrisonRefused::Full));
    sim.units[decoy].decoy = true;
    assert_eq!(sim.garrison(decoy, town), Ok(()));
    assert_eq!(sim.num_inside(town), limit);
    let hero = spawn(&mut sim, 0, patriot, pos);
    assert_eq!(sim.garrison(hero, town), Ok(()));
    assert_eq!(sim.num_inside(town), limit + 1);
}

#[test]
fn hoplites_fill_a_barracks_to_its_limit_and_leave_one_squad_a_frame() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let h = spawn(&mut sim, 0, hoplite, tile_pos(40, 40));
    assert_eq!(sim.garrison(h, b), Err(GarrisonRefused::Inactive));
    finish(&mut sim, b);
    assert_eq!(sim.garrison_limit(b), 10);
    let mut inside = vec![h];
    assert_eq!(sim.garrison(h, b), Ok(()));
    assert!(!sim.units[h].on_map && sim.units[h].inside == Some(b));
    for _ in 1..10 {
        let u = spawn(&mut sim, 0, hoplite, tile_pos(40, 40));
        assert_eq!(sim.garrison(u, b), Ok(()));
        inside.push(u);
    }
    assert_eq!(sim.num_inside(b), 10);
    let extra = spawn(&mut sim, 0, hoplite, tile_pos(40, 40));
    assert_eq!(sim.garrison(extra, b), Err(GarrisonRefused::Full));
    // A citizen cannot enter a barracks; a hoplite cannot enter a farm.
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let c = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
    assert_eq!(sim.garrison(c, b), Err(GarrisonRefused::CantGarrison));
    let f = sim.place_building(0, t.farm, tile_pos(44, 32)).unwrap();
    finish(&mut sim, f);
    assert_eq!(sim.garrison(extra, f), Err(GarrisonRefused::NoCapacity));
    // Eject all: one squad a frame, FIFO.
    sim.eject_contents(b, false);
    sim.tick();
    assert!(sim.units[inside[0]].on_map, "the first in is the first out");
    assert!(!sim.units[inside[1]].on_map);
    assert_eq!(sim.squads_inside(b), 9);
    for _ in 0..9 {
        sim.tick();
    }
    assert_eq!(sim.squads_inside(b), 0);
    // The flag clears on the frame after the last squad is out.
    assert!(sim.buildings[b].eject_pending);
    sim.tick();
    assert!(!sim.buildings[b].eject_pending);
    // They stand on the exit ring: `find_nearby_spot` sweeping from due
    // south at `(4 + 4) × 0x30 + 288`, and its first candidate — the ring
    // point itself — snapped to its quarter-tile centre, which is what puts
    // the pair 24 off a tile corner in both axes.
    let (u, bp) = (sim.units[inside[0]].pos, sim.buildings[b].pos);
    assert_eq!((u.x - bp.x, u.y - bp.y), (24, 8 * 0x30 + 288 + 24));
}

/// `Unit::come_out@00617c10:535` recurses on `o_down` with the "already the
/// captain" flag, so **every member of a squad runs the exit search for
/// itself**, with the siblings already placed standing in it
/// (`docs/CITIES.md` §6.5.1). This crate placed the whole squad on the
/// captain's spot, which is what stacked run76's three Archers on one point.
///
/// The captain still takes the ring's first candidate — due south at
/// `(4 + 4) * 0x30 + 288`, snapped — which run76 confirms to the unit.
#[test]
fn a_squad_comes_out_one_member_at_a_time_and_no_two_share_a_spot() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut squad = hoplite_type(t.barracks);
    squad.combat.uber_size = 3;
    // `coll_size` is `block_radius / 48`, so a radius of 1 occupies no cell
    // at all and no sibling could ever block another.
    squad.combat.block_radius = 48;
    let squad = sim.add_unit_type(squad);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);

    let produced = sim.build_train(b, squad);
    let members = sim.squad_members(produced.unit);
    assert_eq!(members.len(), 3, "uber_size 3 is three objects");

    let spots: Vec<Pos> = members.iter().map(|&m| sim.units[m].pos).collect();
    for &m in &members {
        assert!(sim.units[m].on_map && sim.units[m].inside.is_none());
    }
    // The whole point: three searches, three answers.
    let mut seen = spots.clone();
    seen.sort_by_key(|p| (p.x, p.y));
    seen.dedup();
    assert_eq!(
        seen.len(),
        3,
        "each member searches for itself, so no two share a spot: {spots:?}"
    );
    // And the captain is still on the ring's own first candidate, due south
    // of the trainer at the inner radius, snapped to its quarter-tile centre.
    let bp = sim.buildings[b].pos;
    let hp = sim.units[produced.unit].pos;
    assert_eq!(
        (hp.x - bp.x, hp.y - bp.y),
        (24, 8 * 0x30 + 288 + 24),
        "the captain keeps the ring's own first candidate"
    );
}

/// **A computer's member comes out with its own orders** (item 1457,
/// `docs/CITIES.md` §6.5.3): each member's `come_out` runs the tail, and
/// for a computer's unit that is not a plane, a Citizen or a Scholar the
/// tail ends in `update_action`, so a member's `orders_x/y` are its new
/// place. A human's members are left as they were trained.
#[test]
fn a_computer_s_squad_members_come_out_with_their_own_orders() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut squad = hoplite_type(t.barracks);
    squad.combat.uber_size = 3;
    squad.combat.block_radius = 48;
    squad.type_index = 0x52;
    let squad = sim.add_unit_type(squad);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    sim.cities.nation[0].human = false;
    let cap = sim.build_train(b, squad).unit;
    for m in sim.squad_members(cap) {
        let u = &sim.units[m];
        assert_eq!(u.orders_pos, u.pos, "1/{}'s orders are its place", u.index);
    }
}

/// **A computer's Citizen trained during the setup keeps the point it was
/// born on as its orders' place** (item 5611, `docs/START.md` §2.1):
/// `come_out`'s wipe spares the Citizen (`0x32`), and the EXIT whose
/// `update_action` rewrites `orders_x/y` waits for a frame past 0
/// (`619ff2`). One frame on, the same Citizen holds its new place; and a
/// type the wipe takes holds it on the setup's frame too.
#[test]
fn a_citizen_trained_at_the_setup_keeps_its_birth_point_as_its_orders_place() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut lone = hoplite_type(t.barracks);
    lone.combat.block_radius = 48;
    lone.type_index = 0x32;
    let citizen = sim.add_unit_type(lone.clone());
    lone.type_index = 0x52;
    let soldier = sim.add_unit_type(lone);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    sim.cities.nation[0].human = false;
    let born = {
        let u = sim.init_unit(0, citizen, sim.buildings[b].pos);
        sim.units[u].pos
    };
    for (frame, ty, stale) in [(0, citizen, true), (1, citizen, false), (0, soldier, false)] {
        sim.frame = frame;
        let u = sim.build_train(b, ty).unit;
        let u = &sim.units[u];
        assert_ne!(u.pos, born, "it walked out");
        let want = if stale { born } else { u.pos };
        assert_eq!(u.orders_pos, want, "frame {frame}, type {ty}");
    }
}

/// **`come_out`'s push** (`618900`..`6189aa`, item 882, `docs/GOLDEN.md`
/// §33): a trained squad — the captain out of a building, its type's
/// `uber_size` over 1 — is `Group::add`ed and `push_group(who, g, 1)`ed,
/// so every member names one pool slot and the slot lists the squad in
/// `captain, o_down…` order. There is no owner test: a computer's squad
/// is pushed exactly as a human's. A one-object type is not pushed.
#[test]
fn a_trained_squad_is_pushed_into_a_pool_slot_of_its_own_and_a_single_unit_is_not() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut squad = hoplite_type(t.barracks);
    squad.combat.uber_size = 3;
    squad.combat.block_radius = 48;
    let squad = sim.add_unit_type(squad);
    let single = sim.add_unit_type(hoplite_type(t.barracks));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);

    let lone = sim.build_train(b, single).unit;
    assert_eq!(sim.pool_group_of(lone), -1, "uber_size 1 takes no slot");

    let cap = sim.build_train(b, squad).unit;
    let members = sim.squad_members(cap);
    assert_eq!(members.len(), 3);
    let g = sim.pool_group_of(cap);
    assert!(g >= 0, "the captain names a slot");
    for &m in &members {
        assert_eq!(sim.pool_group_of(m), g, "every member names the same slot");
    }
    let listed: Vec<i16> = members.iter().map(|&m| sim.units[m].index).collect();
    assert_eq!(
        sim.pool_list(0, g as u8),
        listed,
        "the slot lists the squad"
    );

    // A second squad takes a fresh slot: the first is live and is
    // `last_group`'s.
    let cap2 = sim.build_train(b, squad).unit;
    let g2 = sim.pool_group_of(cap2);
    assert!(g2 >= 0 && g2 != g);
}

/// **A command's building group of two** (item 888, `docs/GOLDEN.md`
/// §37, run304). `process_group` adds every listed building and pushes
/// once: one record lists both, in the command's order; the same group
/// again is `equals_group`'s against `last_group`'s record and seats
/// nothing; the two in the other order are another group, and take the
/// next open slot; a building listed twice is added once.
#[test]
fn a_command_s_two_buildings_take_one_slot_in_its_order_and_an_equal_group_takes_none() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let a = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let b = sim.place_building(0, t.barracks, tile_pos(48, 40)).unwrap();
    finish(&mut sim, a);
    finish(&mut sim, b);
    let (oa, ob) = (sim.buildings[a].index, sim.buildings[b].index);
    let seat = |sim: &crate::Sim, want: &[i16]| {
        (0..64u8).find_map(|s| {
            sim.pool_building_group(0, s)
                .filter(|(_, o)| o.as_slice() == want)
                .map(|(st, _)| (s, st.stamp))
        })
    };

    sim.frame = 641;
    sim.push_command_buildings(0, &[a, b]);
    let (s1, stamp) = seat(&sim, &[oa, ob]).expect("one record lists both, in order");
    assert_eq!(stamp, 641);

    sim.frame = 661;
    sim.push_command_buildings(0, &[a, b]);
    assert_eq!(
        seat(&sim, &[oa, ob]),
        Some((s1, 641)),
        "an equal group seats nothing and keeps its stamp"
    );

    sim.frame = 681;
    sim.push_command_buildings(0, &[b, a]);
    let (s2, stamp) = seat(&sim, &[ob, oa]).expect("the other order is another group");
    assert_ne!(s2, s1);
    assert_eq!(stamp, 681);
    assert_eq!(
        seat(&sim, &[oa, ob]),
        Some((s1, 641)),
        "the first record is kept"
    );

    sim.frame = 701;
    sim.push_command_buildings(0, &[a, a]);
    assert!(
        seat(&sim, &[oa]).is_some(),
        "a building listed twice is added once"
    );
}

/// **`Group::action_queue_up@006fdbb0`'s train arm on two buildings**
/// (item 888, `docs/GOLDEN.md` §37, run304): the members sorted once by
/// `queued`, least first, then `num` passes of one entry a member, the
/// answer of each `queue_up` unread. With money for exactly three entries
/// and the busier listed first, the idle member takes the first and third
/// and the busier the second; laid a member at a time it would take all
/// three, and unsorted the busier would take two.
#[test]
fn a_press_on_two_buildings_lays_one_entry_a_member_a_pass_from_the_least_queued() {
    let food = economy::Resource::Food.index();
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let ty = sim.add_unit_type(hoplite_type(t.barracks));
    sim.roster.muster[0].researched[ty] = true;
    let busy = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let idle = sim.place_building(0, t.barracks, tile_pos(48, 40)).unwrap();
    finish(&mut sim, busy);
    finish(&mut sim, idle);
    // A Barracks' room, twenty (`docs/PRODUCTION.md`, "Queueing charges
    // the price"), so no member is refused for room.
    sim.buildings[busy].queue.capacity = 20;
    sim.buildings[idle].queue.capacity = 20;
    sim.economy.ledgers[0].bucket[food] = 100_000;
    sim.queue_up(busy, ty).unwrap();
    // Exactly three more entries' worth, whatever the ramp.
    let mut probe = sim.clone();
    let before = probe.economy.ledgers[0].bucket[food];
    for _ in 0..3 {
        probe.queue_up(idle, ty).unwrap();
    }
    sim.economy.ledgers[0].bucket[food] = before - probe.economy.ledgers[0].bucket[food];

    assert_eq!(sim.action_queue_up(&[busy, idle], ty, 3), 3);
    assert_eq!(
        sim.buildings[idle].queue.items.len(),
        2,
        "the first and third"
    );
    assert_eq!(
        sim.buildings[busy].queue.items.len(),
        2,
        "its own and the second"
    );
    assert_eq!(sim.economy.ledgers[0].bucket[food], 0);
    let paid = |b: usize, i: usize| sim.buildings[b].queue.items[i].cost[0];
    assert!(paid(idle, 0) <= paid(busy, 1) && paid(busy, 1) <= paid(idle, 1));
}

/// **A player's garrison command, and the building's eject** (item 718,
/// `docs/ORDERS.md` §29, run208). `Group::action_garrison` gives each
/// member that `can_garrison` the building one GARRISON with the action
/// bit, and a member that cannot — a citizen at a barracks — nothing.
/// The first of the squad through the door takes the whole squad in, and
/// `kill_garrison_order` walks the captain's chain, so no member keeps
/// its walk or its GARRISON inside. On the way out a unit keeps its own
/// heading and each member takes its captain's.
#[test]
fn a_player_s_garrison_takes_the_squad_in_whole_and_its_eject_keeps_their_angles() {
    use crate::orders::{Body, QueuePos, flag};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut squad = hoplite_type(t.barracks);
    squad.combat.uber_size = 3;
    squad.combat.block_radius = 48;
    let squad = sim.add_unit_type(squad);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let produced = sim.build_train(b, squad);
    let cap = produced.unit;
    let members = sim.squad_members(cap);
    assert_eq!(members.len(), 3);
    let c = spawn(&mut sim, 0, citizen, tile_pos(40, 52));

    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, cap);
    sim.group_add(&mut g, c);
    assert!(sim.push_group(&mut g, true));
    sim.group_action_garrison(&g, b, QueuePos::New);
    for &m in &members {
        let o = sim.units[m].orders.front().cloned().expect("a GARRISON");
        assert!(matches!(o.body, Body::Garrison { building, search: false } if building == b));
        assert_ne!(
            o.flags & flag::ACTION,
            0,
            "the command's order is an action"
        );
    }
    assert!(
        sim.units[c].orders.is_empty(),
        "a citizen cannot garrison a barracks, so it gets no order"
    );

    for _ in 0..300 {
        if members.iter().all(|&m| sim.units[m].inside == Some(b)) {
            break;
        }
        sim.tick();
    }
    for &m in &members {
        assert_eq!(sim.units[m].inside, Some(b), "the squad goes in whole");
        assert!(
            sim.units[m].orders.is_empty(),
            "no member keeps its walk or its GARRISON inside: {:?}",
            sim.units[m].orders
        );
    }

    let heading = crate::movement::Angle(0x1234_0000);
    for &m in &members {
        sim.units[m].movement.heading = crate::movement::Angle(m as i32);
    }
    sim.units[cap].movement.heading = heading;
    sim.action_eject_all(0, 0, &[b], -1, -1);
    sim.tick();
    for &m in &members {
        assert!(
            sim.units[m].on_map,
            "one squad a frame, and this is the one"
        );
        assert_eq!(
            sim.units[m].movement.heading, heading,
            "the captain keeps its heading, and each member takes it"
        );
    }
}

/// **`Group::action_eject_all@00710b40` writes −1 over the group's `form`**
/// (`:32`, item 5628, `docs/RECGAME.md` §253) before its walk, so a building
/// with nobody inside has it too; the arm that pulls another player's units
/// out (`eject_who` and `cmd_who` both 0 or more) writes nothing.
/// `copy_group@006fa690` leaves `form` alone, so the slot's last group's
/// stands until then.
#[test]
fn an_eject_all_leaves_its_building_group_at_form_minus_one() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let other = sim.place_building(0, t.barracks, tile_pos(48, 40)).unwrap();
    finish(&mut sim, b);
    finish(&mut sim, other);
    sim.push_command_buildings(0, &[other]);
    let untouched = sim.orders.last_group[0];
    sim.push_command_buildings(0, &[b]);
    let pushed = sim.orders.last_group[0];
    assert_ne!(pushed, untouched);
    let form = |s: &Sim, slot| s.pool_building_group(0, slot).expect("seated").0.form;
    for p in &mut sim.orders.pushed {
        p.state.form = 0;
    }
    sim.action_eject_all(0, 0, &[b], 1, 1);
    assert_eq!((form(&sim, pushed), form(&sim, untouched)), (0, 0));
    sim.action_eject_all(0, 0, &[b], -1, -1);
    assert_eq!((form(&sim, pushed), form(&sim, untouched)), (-1, 0));
}

/// The same write on a group of units, whose members are walked after it
/// (item 5628): one that carries nobody is left as it stands.
#[test]
fn an_eject_all_leaves_its_unit_group_at_form_minus_one() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let h = spawn(&mut sim, 0, hoplite, tile_pos(52, 40));
    let c = spawn(&mut sim, 0, hoplite, tile_pos(56, 40));
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, h);
    sim.group_add(&mut g, c);
    assert!(sim.push_group(&mut g, true));
    sim.gstate_mut(&g).expect("seated").form = 0;
    sim.group_action_eject_all(&g);
    assert_eq!(sim.gstate_mut(&g).expect("seated").form, -1);
    assert!(
        [h, c]
            .iter()
            .all(|&u| sim.units[u].alive() && sim.units[u].on_map)
    );
}

/// `docs/COLLISION.md` §25, the building half (item 4456): a unit out of a
/// building has its disc painted at the point it stood inside, then moved
/// to its spot, so a bit another unit painted there while it was inside
/// is cleared with the old footprint. run1724's Inca Citizen `4/4`, in at
/// (10152, 10104), out on 3878, left world cell (13, 13) an empty block.
#[test]
fn a_unit_out_of_a_building_clears_the_disc_it_stood_inside() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    // A disc to paint: `coll_size` 1, as every unit in the captures.
    sim.tables.unit_types[hoplite].combat.block_radius = 48;
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let h = spawn(&mut sim, 0, hoplite, tile_pos(52, 40));
    assert_eq!(sim.coll_size(h), 1);
    let inside = crate::movement::collide::ucell(sim.units[h].movement.body.pos);
    sim.go_inside(h, b);
    // Another unit's bit, on the point the hoplite stands at inside.
    sim.movement.coll.set(inside.x, inside.y, true);
    assert!(sim.come_out(h));
    let spot = crate::movement::collide::ucell(sim.units[h].pos);
    assert!(
        (spot.x - inside.x).abs() > 1 || (spot.y - inside.y).abs() > 1,
        "the spot's disc does not reach the inside point"
    );
    assert!(
        !sim.movement.coll.get(inside.x, inside.y),
        "the inside disc is painted and cleared, the other unit's bit with it"
    );
    assert!(
        sim.movement.coll.get(spot.x, spot.y),
        "the spot's disc is set"
    );
    assert_eq!(sim.units[h].coll_at, Some(sim.units[h].pos));
}

/// `Unit::come_out@00617c10:510`–`:513` and `:518` (item 4684): a unit out
/// of a building stores the ground at its spot's tile as its `z`, whatever
/// height a terraform held it at inside. run1797's Citizen `2/3`, held at
/// 661 in `2/2018`, came out on 3613 where the ground reads 770.
#[test]
fn a_unit_out_of_a_building_takes_the_ground_at_its_spot_as_its_z() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let h = spawn(&mut sim, 0, hoplite, tile_pos(52, 40));
    sim.go_inside(h, b);
    let held = sim.world.object_z(sim.units[h].pos.tile()) + 109;
    sim.units[h].z_held = Some(held);
    assert_eq!(sim.unit_stored_z(h), held, "held inside");
    assert!(sim.come_out(h));
    assert_eq!(
        sim.unit_stored_z(h),
        sim.world.object_z(sim.units[h].pos.tile()),
        "the ground at the spot, not the held height"
    );
}

#[test]
fn the_garrison_heal_runs_every_twenty_frames_where_the_unit_was_trained() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let h = spawn(&mut sim, 0, hoplite, tile_pos(40, 40));
    sim.units[h].health = 50;
    assert_eq!(sim.garrison(h, b), Ok(()));
    for _ in 0..100 {
        sim.tick();
    }
    assert_eq!(
        sim.units[h].health, 55,
        "UNIT_HEAL_RATE 20: five steps in a hundred frames"
    );
    // In a market — not its trainer, not a city, fort or tower — nothing.
    let m = sim.place_building(0, t.market, tile_pos(40, 24)).unwrap();
    finish(&mut sim, m);
    sim.come_out(h);
    sim.units[h].pos = tile_pos(40, 24);
    sim.units[h].health = 50;
    // A hoplite cannot garrison a market by order; put it in directly to
    // ask the heal alone.
    assert_eq!(sim.garrison(h, m), Err(GarrisonRefused::CantGarrison));
    sim.go_inside(h, m);
    for _ in 0..100 {
        sim.tick();
    }
    assert_eq!(sim.units[h].health, 50);
    // The Red Fort owner heals at 20 × 100 / 600 = 3.
    sim.come_out(h);
    sim.units[h].pos = tile_pos(40, 40);
    sim.cities.nation[0].red_fort = true;
    assert_eq!(sim.garrison(h, b), Ok(()));
    for _ in 0..30 {
        sim.tick();
    }
    assert_eq!(sim.units[h].health, 60);
}

/// **The garrison heal's period is `UNIT_HEAL_RATE[get_heal_level]`**
/// (item 3987, `docs/GOLDEN.md` §180; parked 3959a): with Herbal Lore held
/// the trained Hoplite heals every 15 frames, and `healing` reads 15.
/// run1545's `0/8` prints 15 inside its capital; its squad there is not
/// this crate's, so the walk does not hold the level, and this does.
#[test]
fn the_garrison_heal_takes_the_heal_level_s_period() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut tree = sim.tables.tech_tree.clone();
    let herbal = tree.add(crate::tech::TypeDef::plain("Herbal Lore", 0));
    tree.roles.heal_faster_preq = [Some(herbal), None, None];
    sim.set_tech_tree(tree);
    sim.tech[0].tech[herbal] = true;
    assert_eq!(sim.heal_level(0), 1, "Herbal Lore is the first rung");
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let h = spawn(&mut sim, 0, hoplite, tile_pos(40, 40));
    sim.units[h].health = 50;
    assert_eq!(sim.garrison(h, b), Ok(()));
    for _ in 0..90 {
        sim.tick();
    }
    assert_eq!(
        sim.units[h].health, 56,
        "UNIT_HEAL_RATE[1] 15: six steps in ninety frames"
    );
    assert!(sim.units[h].healing <= 15 && sim.units[h].healing > 0);
}

/// **A squad short a figure regrows it under the garrison heal** (item
/// 3993, `docs/GOLDEN.md` §186): `process_healing`'s `has_damage(1)`
/// counts the dead tail `Unit::close` relinks, and `Unit::repair_damage`
/// hands the point past the last live figure to `Unit::init` on the dead
/// tail's number, born `hits / uber_size` down and inside behind the tail.
/// run1545's `0/9` (uid 20) on block 863: `damage` 39 of 120, `0/10`'s
/// `o_down` 9.
#[test]
fn a_squad_short_a_figure_regrows_it_under_the_garrison_heal() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut squad = hoplite_type(t.barracks);
    squad.combat.uber_size = 3;
    let squad = sim.add_unit_type(squad);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let cap = sim.build_train(b, squad).unit;
    let members = sim.squad_members(cap);
    assert_eq!(members.len(), 3);
    let (mid, tail) = (members[1], members[2]);
    let number = sim.units[mid].index;
    sim.units[mid].health = 0;
    sim.relink_squad(mid);
    assert_eq!(
        sim.units[tail].o_down,
        Some(mid),
        "the dead figure goes to the tail"
    );
    assert_eq!(sim.curr_uber_size(cap), 2);
    assert!(sim.has_damage(cap), "a dead figure still linked is damage");
    sim.go_inside(cap, b);
    assert_eq!(sim.units[tail].inside, Some(b));
    let before = sim.units.len();
    let mut born = None;
    for _ in 0..600 {
        sim.tick();
        if sim.units.len() > before {
            born = Some(before);
            break;
        }
    }
    let n = born.expect("the heal regrows a figure");
    let max = sim.units[n].max_health;
    assert_eq!(
        sim.units[n].index, number,
        "born into the dead tail's number"
    );
    assert!(sim.units[n].alive() && !sim.units[n].captain);
    assert_eq!(
        sim.units[n].health,
        max - max / 3 + 1,
        "hits / uber down, less the point"
    );
    assert_eq!(sim.units[n].inside, Some(b));
    assert!(!sim.units[n].on_map);
    assert_eq!(sim.units[n].o_up, Some(tail));
    assert_eq!(sim.units[tail].o_down, Some(n));
    assert_eq!(sim.units[mid].o_up, None, "the dead occupant is unlinked");
    assert_eq!(sim.curr_uber_size(cap), 3);
    assert!(sim.units[cap].healing > 0);
}

/// **A regrown figure's number is its own: the body it replaced holds
/// nothing** (item 4847, `docs/RECGAME.md` §13.3). `Unit::repair_damage`
/// re-inits the dead tail's number in place, so the original has one
/// object there and `Objects::find_free@0065ad60` reads that one. This
/// crate keeps the replaced body as its own entry, dead at its close's
/// hold, and nothing counts that hold down again; the reuse test reads the
/// latest occupant. Row 93's Volksgrenadier `1/16` (TI 109), dead on 8623
/// and regrown on 9218, died again and theirs gave 16 to an Infantry on
/// 10819, where ours, reading the first body's 31, gave 38 (run1799).
#[test]
fn a_regrown_figure_s_number_is_freed_by_its_own_death_alone() {
    let mut sim = world_sim();
    let mut ty = hoplite_type(0);
    ty.combat.uber_size = 3;
    let ty = sim.add_unit_type(ty);
    let cap = sim.init_unit(0, ty, tile_pos(32, 32));
    let members = sim.squad_members(cap);
    let (dead, tail) = (members[1], members[2]);
    let number = sim.units[dead].index;
    sim.units[dead].health = 0;
    sim.relink_squad(dead);
    sim.hold_dead_slot(dead);
    let n = sim.units.len();
    sim.repair_unit_damage(cap, 1);
    assert_eq!(
        sim.units[n].index, number,
        "regrown into the dead tail's number"
    );
    // The whole squad dies; the three newest bodies close with a hold,
    // and the regrown one's is spent.
    for f in [n, tail, cap] {
        sim.units[f].health = 0;
        sim.relink_squad(f);
        sim.hold_dead_slot(f);
    }
    sim.units[n].hold_frames = 0;
    assert_ne!(
        sim.units[dead].hold_frames, 0,
        "the replaced body keeps its close's hold"
    );
    assert_eq!(sim.units[n].o_up, None, "the squad's last death unlinks it");
    assert_eq!(
        sim.find_free(0, crate::UNIT_BASE, crate::BUILD_BASE),
        Some(number),
        "the number's latest occupant is the one the reuse test reads"
    );
}

/// The recorded regrowth's centre was open. Block the tail's tile so a
/// move to the birth point alone cannot satisfy the outdoor repair.
#[test]
fn an_outdoor_regrown_figure_orders_a_move_off_a_blocked_birth_tile() {
    use crate::orders::{Body, MoveKind};

    let mut sim = world_sim();
    let mut ty = hoplite_type(0);
    ty.combat.uber_size = 3;
    ty.combat.big_radius = 96;
    let ty = sim.add_unit_type(ty);
    let cap = sim.init_unit(0, ty, tile_pos(32, 32));
    let members = sim.squad_members(cap);
    let dead = members[1];
    let tail = members[2];
    sim.units[dead].health = 0;
    sim.relink_squad(dead);
    let tile = sim.units[tail].pos.tile();
    sim.world
        .set_tile_mask(tile, sim.world.tile_mask(tile) | tile::BLOCKED);

    let new = sim.units.len();
    sim.repair_unit_damage(cap, 1);
    let figure = &sim.units[new];
    assert_eq!(figure.index, sim.units[dead].index);
    assert_eq!(figure.pos.tile(), tile);
    let Body::Move(order) = figure.orders[0].body else {
        panic!("an outdoor regrowth receives a move");
    };
    assert_eq!(order.kind, MoveKind::MoveTo);
    assert_ne!(order.dest.tile(), tile);
    assert_eq!(sim.world.tile_mask(order.dest.tile()) & tile::BLOCKED, 0);
}

/// **A unit garrisoned inside its reload counts it down inside** (item
/// 3993, `docs/GOLDEN.md` §186): `Unit::process@00610bc0`'s head takes a
/// frame off `recharging` (`UnitData +0xae`) for every unit, before the
/// `inside_up` split.
#[test]
fn a_unit_garrisoned_inside_its_reload_counts_it_down_inside() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let h = spawn(&mut sim, 0, hoplite, tile_pos(40, 40));
    assert_eq!(sim.garrison(h, b), Ok(()));
    sim.units[h].combat.recharging = 10;
    for _ in 0..4 {
        sim.tick();
    }
    assert_eq!(sim.units[h].combat.recharging, 6, "one a frame, inside");
}

#[test]
fn a_garrisoned_tower_reloads_faster() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let tw = sim.place_building(0, t.tower, tile_pos(40, 40)).unwrap();
    finish(&mut sim, tw);
    assert_eq!(sim.garrison_attack_sum(tw), 0);
    for _ in 0..3 {
        let h = spawn(&mut sim, 0, hoplite, tile_pos(40, 40));
        assert_eq!(sim.garrison(h, tw), Ok(()));
    }
    // Three melee hoplites: (15/10 + 1) / 2 = 1 each.
    assert_eq!(sim.garrison_attack_sum(tw), 3);
}

/// **A garrisoned worker counts as militia when its owner has the militia**
/// (item 4535, `docs/COMBAT.md` §8.6): `ObjectData::count_inside@0064dda0`'s
/// `COUNT_GARRISON_ARROWS` case adds `(attack / 10 + 2) / 3` of the
/// building owner's `current_upgrade(MILITIA)` for a worker whose owner
/// `has_tech(MILITIA)`, in place of the worker's own halved attack. The
/// 2017 sample's Village `0/2000` held five Citizens on 5999 and reloaded
/// in 15 there, 30 here.
#[test]
fn a_garrisoned_worker_counts_a_third_of_the_militia_s_attack() {
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut tree = TechTree::new();
    while tree.types.len() < 0x42 {
        let name = format!("filler {}", tree.types.len());
        tree.add(TypeDef::building(&name));
    }
    let line = tree.add(TypeDef::unit("Militia", crate::tech::UnitTraits::default()));
    assert_eq!(line, 0x42, "MILITIA's TypeIndex");
    tree.add_tribe(tech::Tribe::default());
    tree.finalize();
    sim.tables.tech_tree = tree;
    for w in 0..sim.tech.len() {
        sim.tech[w] = tech::PlayerTech::new(&sim.tables.tech_tree);
    }
    // The militia line's newest type: attack 9.0, so a third is 3.
    let _militia = sim.add_unit_type(UnitType {
        type_index: 0x42,
        tree: Some(line),
        combat: combat::Profile {
            attack: 90,
            obj_masks: 0x20,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    });
    // A Citizen (`TypeIndex` 0x32, a worker) of attack 4.0, melee, FOOT.
    let mut ct = citizen_type(t.village);
    ct.type_index = 0x32;
    ct.combat.attack = 40;
    ct.combat.obj_masks = 0x20;
    ct.garrison.fortify = true;
    let citizen = sim.add_unit_type(ct);
    let tw = sim.place_building(0, t.tower, tile_pos(40, 40)).unwrap();
    finish(&mut sim, tw);
    for _ in 0..5 {
        let c = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
        sim.units[c].type_index = 0x32;
        assert_eq!(sim.garrison(c, tw), Ok(()));
    }
    // No militia: the regular arm, (40/10 + 1) / 2 = 2 each.
    assert_eq!(sim.garrison_attack_sum(tw), 10);
    // The owner has the militia: (90/10 + 2) / 3 = 3 each.
    sim.tech[0].tech[line] = true;
    assert_eq!(sim.garrison_attack_sum(tw), 15);
    // The building's arrows at the sample's Village (attack 80, no base
    // arrow, two at most): one, then two.
    assert_eq!(combat::garrison_arrows(80, 0, 2, 10), 1);
    assert_eq!(combat::garrison_arrows(80, 0, 2, 15), 2);
}

// ----------------------------------------------------------------------
// Capture
// ----------------------------------------------------------------------

#[test]
fn capture_values_and_health_levels() {
    assert_eq!(capture_value(false, 3, 1), 1);
    assert_eq!(capture_value(true, 3, 1), 0);
    assert_eq!(capture_value(false, 1, 0), 1);
    assert_eq!(health_level(1200, 0), 0);
    assert_eq!(health_level(1200, 120), 0);
    assert_eq!(health_level(1200, 121), 1);
    assert_eq!(health_level(1200, 1080), 4);
    assert_eq!(health_level(1200, 1081), 5);
    assert_eq!(health_level(1200, 1200), 6);
}

/// **A friendly capture carries the old `0x100`** (item 4873, ledger
/// A-9): `City::capture@00736c40` writes the old `flags & 0xf13f` into the
/// new record and ORs `0x100` only on a capture from neither the captor
/// nor a mutual ally. run1853's packet (logger frame 5182): who=1's city
/// 6 (building 2067, race 2) holds `0x1109`, and the original's
/// `capture` into a spare record with the captor 1 writes `0x1109`;
/// with the bit poked off, `0x1009`. Red on the base, whose friendly arm
/// cleared it.
#[test]
fn a_friendly_capture_keeps_the_old_unassimilated_bit() {
    for old_bit in [true, false] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (b, c) = city_at(&mut sim, &t, 1, 32, 32);
        sim.cities.cities[c].unassimilated = old_bit;
        sim.cities.cities[c].race = Some(0);
        let nc = sim.cities.cities.len();
        sim.cities.cities.push(sim.cities.cities[c].clone());
        sim.city_capture_record(nc, c, 1, b);
        assert_eq!(
            sim.cities.cities[nc].unassimilated, old_bit,
            "the captor is the owner: the old bit, as it was"
        );
    }
}

#[test]
fn a_city_at_zero_falls_to_three_hoplites_but_not_two() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 1, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    // Knock it to zero: the clamp holds it there.
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    assert!(sim.capture_eligible(b));
    sim.frame = 1000;
    let h1 = spawn(&mut sim, 0, hoplite, tile_pos(36, 32));
    let h2 = spawn(&mut sim, 0, hoplite, tile_pos(36, 33));
    // def_base is 2 for a city captured more than 900 frames ago — or never.
    assert!(
        !sim.check_capture(b, h1),
        "one attacker against a base of two"
    );
    assert!(
        !sim.check_capture(b, h2),
        "two against two: the defender holds"
    );
    let h3 = spawn(&mut sim, 0, hoplite, tile_pos(36, 34));
    assert!(sim.check_capture(b, h3), "three against two");
    // The old record is closed, a new one owns the place.
    assert!(!sim.cities.cities[c].alive);
    assert!(!sim.buildings[b].alive);
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .expect("player 0 has the city now");
    let nb = sim.cities.cities[nc].building;
    assert_eq!(sim.buildings[nb].owner, 0);
    assert_eq!(
        sim.buildings[nb].health, 10,
        "handed over with ten hit points"
    );
    assert_eq!(
        sim.cities.cities[nc].race,
        Some(1),
        "still the old nation's: unassimilated"
    );
    assert!(sim.cities.cities[nc].unassimilated);
    assert_eq!(
        sim.cities.cities[nc].capture_strength, 1,
        "the triggering hoplite's own value"
    );
    assert_eq!(sim.cities.cities[nc].capture_stamp, 1000);
    assert!(sim.city_unassimilated(nc));
    // Territory changed hands, but an unassimilated city's claim wins as
    // −2 (item 4469, `compute_reg_territory@006b0bb0:467`, run1724's 3889).
    assert_eq!(sim.world.owner_at(tile_pos(32, 32)), Owner::Ambiguous);
    // Player 1 lost their last city: defeated.
    assert!(sim.leaders.defeated[1]);
    assert_eq!(sim.cities.city_tally[0].captured, 1);
    assert_eq!(sim.cities.city_tally[1].lost, 1);
}

#[test]
fn an_unassimilated_city_does_not_heal_or_make_anything_and_assimilates_at_two_thousand_frames() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    // Give player 1 a second city so the capture is not an elimination.
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .unwrap();
    let nb = sim.cities.cities[nc].building;
    assert_eq!(sim.buildings[nb].health, 10);
    // Not assimilated: no heal, nothing queued, nobody garrisons.
    for _ in 0..100 {
        sim.tick();
    }
    assert_eq!(sim.buildings[nb].health, 10);
    let h = spawn(&mut sim, 0, hoplite, tile_pos(32, 32));
    assert_eq!(sim.garrison(h, nb), Err(GarrisonRefused::Unassimilated));
    let citizen = sim.add_unit_type(citizen_type(t.village));
    assert_eq!(
        sim.queue_up(nb, citizen),
        Err(crate::cities::production::QueueFail::CantTrain)
    );
    // 2000 frames after the capture it assimilates, and then heals its level
    // every four frames.
    while sim.frame < 1000 + 2000 {
        sim.tick();
    }
    assert!(sim.city_unassimilated(nc), "1999 frames elapsed");
    sim.tick();
    assert!(!sim.city_unassimilated(nc));
    assert_eq!(sim.cities.cities[nc].race, Some(0));
    let before = sim.buildings[nb].health;
    for _ in 0..40 {
        sim.tick();
    }
    assert_eq!(
        sim.buildings[nb].health - before,
        10,
        "level 1 every CITY_HEAL_RATE frames"
    );
    // Now it admits the garrison — but not while under a tenth of its hits.
    assert_eq!(sim.garrison(h, nb), Err(GarrisonRefused::CityTooHurt));
    // And the 75-frame grace after a capture blocks the old owner's revenge.
    assert!(!sim.leaders.defeated[1]);
}

/// **What a capture carries across, and what it leaves** (item 4463,
/// run1724's 3887: the Inca capital taken by the person). The copy keeps
/// the old building's `max_age` when it is the greater
/// (`Build::swap_team@00628210:44`–`48`), its `visible` and the flags
/// byte's `0x10` (`Wall::swap_team@00640c00`); the new city record takes
/// the old one's `traded_with` (`City::capture@00736c40:77`–`84`); and the
/// loser's other city keeps its slot, 1, since a closed city's slot stays
/// where it is (`City::close@00737550`, from `capture_city:1157`).
#[test]
fn a_capture_carries_max_age_visible_and_traded_with_and_leaves_the_slots() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let (b2, _) = city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    sim.tech[1].ages = 1;
    sim.tech[0].ages = 0;
    let c0 = sim.buildings[b].city.expect("the capital's record");
    sim.cities.cities[c0].traded_with[4] = 2;
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    bd.visible = 1 << 0;
    bd.damage_marked = true;
    let c2 = sim.buildings[b2].city.expect("the second city");
    assert_eq!(sim.city_index_in_owner(c2), 1, "slot 1 before");
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .expect("player 0 has the city now");
    let nb = sim.cities.cities[nc].building;
    assert_eq!(sim.build_max_age(nb), 1, "the old building's age, not 0");
    assert_eq!(sim.buildings[nb].visible, 1, "ObjectData::visible copied");
    assert!(sim.buildings[nb].damage_marked, "flags & 0x10 copied");
    assert_eq!(
        sim.cities.cities[nc].traded_with[4], 2,
        "traded_with copied"
    );
    assert!(sim.cities.cities[c2].alive);
    assert_eq!(sim.city_index_in_owner(c2), 1, "the slot stays 1, not 0");
}

/// **A captured city's old centre leaves its city before it closes**
/// (item 5197, `docs/RECGAME.md` §84): `Cities::capture_city@00733380:1170`
/// writes the old building's `+0x72` to −1 ahead of its `close(5)`, so a
/// round it fired that lands after the capture — priced on the closed slot
/// (`docs/COMBAT.md` §7.1) — fails `BuildData::attack@0062e610`'s
/// `flags & 0x20 && city >= 0` gate and takes none of the garrison terms.
/// Row 45 of the twenty-first: who 6's city `6/2062` (Obsidian held) is
/// taken as `5/2075` with an arrow in flight, which strikes `5/128` on 7966
/// for 5 at 90, where the kept city's Obsidian 10 made 6.
#[test]
fn a_captured_city_s_old_centre_takes_no_garrison_term() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    sim.economy.ledgers[1].rare |= 1 << (economy::OBSIDIAN - economy::BASE_RARE);
    assert_eq!(sim.build_attack_terms(b), 10, "the live centre's Obsidian");
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    assert!(!sim.buildings[b].alive, "the old centre closed");
    assert_eq!(sim.buildings[b].city, None, "`+0x72` is −1");
    assert_eq!(
        sim.build_attack_terms(b),
        0,
        "the closed slot takes no garrison term"
    );
}

/// **A last city's capture defeats its owner and keeps its footprint**
/// (item 4521, run1771's 5256: computer 1's last Village `1/2007`, taken as
/// `3/2029`). The old record's close reaches `Leader::defeat` with the
/// captor while the old centre is still the loser's; `defeat_by@006d1c80`'s
/// building walk skips an active city centre (`+0x8 & 0x20`), so it is
/// `capture_city`'s `close(5)` that closes it, and the cells the new
/// centre stands on stay blocked. A death there unstamped them.
#[test]
fn a_last_city_s_capture_defeats_its_owner_and_keeps_its_cells() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let cell = sim.buildings[b].pos.cell();
    assert_ne!(sim.world.cell_data(cell).blocked, 0, "the centre stands");
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    assert!(sim.leaders.defeated[1], "its last city: defeated");
    assert_eq!(sim.leader_endgame(1).defeated_by, 0);
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .expect("player 0 has the city now");
    let nb = sim.cities.cities[nc].building;
    assert!(sim.buildings[nb].alive);
    assert!(!sim.buildings[b].alive, "the old centre is closed");
    assert_eq!(sim.buildings[nb].pos.cell(), cell);
    assert_ne!(
        sim.world.cell_data(cell).blocked,
        0,
        "the new centre's cells stay blocked"
    );
}

/// **A last city's close defeats its owner before it re-homes the members**
/// (item 5232, `docs/RECGAME.md` §111): `City::close@00737550` calls
/// `Leader::lost_a_city` (`:88`) before its member walk writes each member's
/// city −1 (`:97`), so the defeat's captor walk closes a member the capture
/// left (a `NOT_CIVILIAN` one) while it still holds the city, and its
/// unmask's ring arm ("otherwise, and in a city", `docs/ROADS.md` §3) takes
/// the widened ring away. Row 103's 15424: who 7 falls to who 6, and theirs
/// strips the Missile Silo `7/2024`'s ring (cell 694's `ROAD`) where ours,
/// re-homing first, kept it.
#[test]
fn a_last_city_s_close_defeats_before_it_re_homes_its_members() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 1, 32, 32);
    let silo_t = sim.add_build_type(bt(Ident::Other, None, "en", 2, 2, 420, 1200, 0));
    let silo = sim.init_build(1, silo_t, tile_pos(38, 32), false);
    finish(&mut sim, silo);
    assert_eq!(sim.buildings[silo].city, Some(c), "the silo is a member");
    let corner = sim.tile_corner(silo_t, sim.buildings[silo].pos);
    // The widened ring's far corner: the third arm walks one column and row
    // past the city arm's.
    let far = Pos::new(corner.x + 2, corner.y + 2);
    sim.place_ring_roads(silo);
    let road = |sim: &Sim, p: Pos| sim.world.tile_mask(p) & tile::SURFACE == tile::SURFACE_ROAD;
    assert!(road(&sim, far), "the ring's road is down");
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 28 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    assert!(sim.leaders.defeated[1], "its last city: defeated");
    assert!(
        !sim.buildings[silo].alive,
        "the defeat's walk closed the silo"
    );
    assert!(
        (0..sim.buildings.len()).any(|n| sim.buildings[n].alive
            && sim.buildings[n].owner == 0
            && sim.buildings[n].ty == Some(silo_t)),
        "and handed it to the captor"
    );
    assert!(
        !road(&sim, far),
        "the close, still in the city, took the ring away"
    );
}

/// **A countdown's captor arm runs ahead of the defeated guard, and its walk
/// spares a fort, a Tower and a Lookout** (item 4867, `docs/LEADERS.md`
/// §10.3; the 2017 sample's 18138: leader 0's capital countdown runs out,
/// `defeat(1, 3)`). `Leader::defeat@006ecb00` calls `defeat_by` first: its
/// cities go to the captor, and the last one's `lost_a_city` re-enters
/// `defeat(0, 3)`, which passes the guard and writes `defeat_type` 0; the
/// outer call finishes its walk and returns at the guard. The walk leaves an
/// active building standing whose type `is_fort`, or `is(TOWER)` (the Keep
/// derives from it) or `is(LOOKOUT)`; anything else not a trainer dies.
#[test]
fn a_countdown_s_captor_arm_runs_before_the_guard_and_spares_the_keep() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let keep_t = sim.add_build_type(bt(Ident::Other, Some(t.tower), "ean", 2, 2, 1000, 750, 5));
    let _ = city_at(&mut sim, &t, 1, 32, 32);
    let keep = sim.init_build(1, keep_t, tile_pos(37, 33), false);
    finish(&mut sim, keep);
    let fort = sim.init_build(1, t.fort, tile_pos(26, 26), false);
    finish(&mut sim, fort);
    let lookout_t = sim.add_build_type(bt(Ident::Lookout, None, "ean", 2, 2, 1000, 750, 5));
    let lookout = sim.init_build(1, lookout_t, tile_pos(27, 37), false);
    finish(&mut sim, lookout);
    let store_t = sim.add_build_type(bt(Ident::Granary, None, "ean", 4, 4, 420, 1200, 0));
    let granary = sim.init_build(1, store_t, tile_pos(6, 6), false);
    finish(&mut sim, granary);
    let barracks = sim.init_build(1, t.barracks, tile_pos(6, 14), false);
    finish(&mut sim, barracks);
    let bpos = sim.buildings[barracks].pos;
    for b in [keep, fort, lookout, granary, barracks] {
        assert!(
            sim.buildings[b].alive && sim.buildings[b].active,
            "{b} stands"
        );
    }
    sim.frame = 2000;
    sim.defeat(
        1,
        crate::leaders::endgame::DEFEAT_ELIMINATION,
        Some(0),
        false,
    );
    let e = sim.leader_endgame(1);
    assert!(sim.leaders.defeated[1]);
    assert_eq!(
        (e.defeated_by, e.defeat_stamp, e.defeat_type),
        (0, 2000, crate::leaders::endgame::DEFEAT_CONQUEST),
        "the last city's re-entry writes type 0"
    );
    assert_eq!(sim.city_num(1), 0);
    for b in [keep, fort, lookout] {
        assert!(
            sim.buildings[b].alive,
            "{b}: a fort, a Keep and a Lookout stand"
        );
        assert_eq!(sim.buildings[b].owner, 1);
    }
    // `:186`–`:205`: the Granary is handed over, and so is the Barracks, a
    // military trainer inside the captor's (captured) city's mask.
    assert!(!sim.buildings[granary].alive, "the old half closes");
    let handed = |ty: usize| {
        (0..sim.buildings.len()).any(|b| {
            sim.buildings[b].alive && sim.buildings[b].owner == 0 && sim.buildings[b].ty == Some(ty)
        })
    };
    assert!(handed(store_t), "the Granary is the captor's");
    assert!(!sim.buildings[barracks].alive, "the old half closes");
    assert!(
        (0..sim.buildings.len()).any(|b| sim.buildings[b].alive
            && sim.buildings[b].owner == 0
            && sim.buildings[b].pos == bpos),
        "the Barracks is the captor's"
    );
}

/// **A city's close re-masks every other city whole** (item 5111,
/// `docs/RECGAME.md` §33): `Build::close@00628980`'s city arm hands each
/// in-use, active city building, leader by leader from object 2000, to
/// `Wall::mask_me(1, REGEN_NONE)`, whose footprint walk re-runs
/// `set_blocked_at` and so puts `BAD_PATH` back on every neighbour,
/// blocked or not. Row 52's who=3 building at (140, 81) blocked its tile
/// (143, 84) on 1745, clearing the tile's own bit; on 2637 (run2230's
/// packet) a city's close re-masked who=3's city at (141, 85) below it, and
/// the tile reads `0x6107` and its cell's `bad` 16 in the original's world
/// line. A re-lay of the circle alone left `0x4107` and 15.
#[test]
fn a_city_s_close_remasks_the_other_cities_whole() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (gone, _) = city_at(&mut sim, &t, 1, 8, 8);
    let (kept, _) = city_at(&mut sim, &t, 0, 32, 32);
    let ty = sim.buildings[kept].ty.unwrap();
    let corner = sim.tile_corner(ty, sim.buildings[kept].pos);
    // The tile just above the footprint's first tile, which blocks.
    let edge = Pos::new(corner.x, corner.y - 1);
    assert!(
        sim.world.tile_mask(corner) & tile::BLOCKED != 0,
        "the city's first tile blocks"
    );
    // Something blocks it after the city: its own bit goes, its cell's
    // count with it (row 52's (140, 81) building on 1745).
    sim.world.set_blocked_at(edge, true);
    assert_eq!(
        sim.world.tile_mask(edge) & tile::BAD_PATH,
        0,
        "blocking clears its own bit"
    );
    let cell = crate::world::World::cell_of_tile(edge);
    let bad = sim.world.cell_data(cell).bad;
    sim.close_building(gone, false);
    assert!(!sim.buildings[gone].alive, "the other city closes");
    assert_ne!(
        sim.world.tile_mask(edge) & tile::BAD_PATH,
        0,
        "the kept city's re-mask sets it again"
    );
    assert_eq!(
        sim.world.cell_data(cell).bad,
        bad + 1,
        "and the cell counts it"
    );
    assert!(
        sim.world.tile_mask(edge) & tile::BLOCKED != 0,
        "still blocked"
    );
}

/// **An unmask unblocks the template's blocking tiles alone** (item 5216,
/// `docs/RECGAME.md` §96): `BuildType::mask_me@006312a0`'s footprint walk
/// hands `param_4` to `set_blocked_at` only where the template byte is 1;
/// its other arm's `set_blocked_at(…, 0)` runs under `param_4 != 0`. An
/// unblock clears each neighbour's `BAD_PATH` with no blocked neighbour
/// left, so unblocking a non-blocking edge row wiped the tiles beside it.
/// Row 103 of the twenty-third (run2416): a nuke closes who 2's building
/// 2021, whose top row (y 220) does not block, and the three tiles above it
/// (56..58, 219), Dock 2023's water apron, keep `0x2000` in the original's
/// world line and their cell's `bad` 15. Ours read 12.
#[test]
fn an_unmask_unblocks_the_template_s_blocking_tiles_alone() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 1, 32, 32);
    let store_t = sim.add_build_type(bt(Ident::Granary, None, "ean", 4, 4, 420, 1200, 0));
    // The top row (v = 0) is open ground, the rest blocks.
    let mut mask = vec![1u8; 16];
    mask[..4].fill(0);
    sim.tables.build_types[store_t].block_mask = mask;
    let granary = sim.init_build(1, store_t, tile_pos(6, 6), false);
    finish(&mut sim, granary);
    let corner = sim.tile_corner(store_t, sim.buildings[granary].pos);
    assert_eq!(
        sim.world.tile_mask(corner) & tile::BLOCKED,
        0,
        "the top row is open"
    );
    assert!(
        sim.world.tile_mask(Pos::new(corner.x, corner.y + 1)) & tile::BLOCKED != 0,
        "the second row blocks"
    );
    // The tile above the open row, two rows from any blocked tile: a dock's
    // apron put the bit there (row 103's Dock 2023).
    let above = Pos::new(corner.x + 1, corner.y - 1);
    sim.world.set_bad_path(above, true);
    let cell = crate::world::World::cell_of_tile(above);
    let bad = sim.world.cell_data(cell).bad;
    sim.close_building(granary, false);
    assert!(!sim.buildings[granary].alive, "the Granary closes");
    assert!(
        sim.world.tile_mask(Pos::new(corner.x, corner.y + 1)) & tile::BLOCKED == 0,
        "its blocking tiles unblock"
    );
    assert_ne!(
        sim.world.tile_mask(above) & tile::BAD_PATH,
        0,
        "the open row's unmask leaves the apron's bit"
    );
    assert_eq!(sim.world.cell_data(cell).bad, bad, "and the cell's count");
}

/// **A defeat's hand-over unmasks the old half and masks the new one**
/// (item 5081, `docs/RECGAME.md` §25.9): `Leader::defeat_by@006d1c80`
/// closes the old half with reason 0, which unmasks it, then calls
/// `Wall::mask_me(new, 1, 1)`. The footprint walk is column by column, and a
/// tile it blocks clears its own `BAD_PATH`, so the last tile walked ends
/// without the bit whatever it held before. Row 97's who=2 falls on 20788:
/// its Factory's last tile (27, 184) loses the bit in the original's world
/// line, where a silent close with no remask left it.
#[test]
fn a_defeat_s_hand_over_remasks_the_new_half() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 1, 32, 32);
    let store_t = sim.add_build_type(bt(Ident::Granary, None, "ean", 4, 4, 420, 1200, 0));
    let granary = sim.init_build(1, store_t, tile_pos(6, 6), false);
    finish(&mut sim, granary);
    let corner = sim.tile_corner(store_t, sim.buildings[granary].pos);
    let last = Pos::new(corner.x + 3, corner.y + 3);
    assert!(
        sim.world.tile_mask(last) & tile::BLOCKED != 0,
        "the footprint blocks"
    );
    assert_eq!(
        sim.world.tile_mask(last) & tile::BAD_PATH,
        0,
        "the walk left it off"
    );
    // A neighbour's later walk put it back on (row 97: the AutoPlant beside
    // the Oil Well).
    sim.world.set_bad_path(last, true);
    let bad = sim
        .world
        .cell_data(crate::world::World::cell_of_tile(last))
        .bad;
    sim.frame = 2000;
    sim.defeat(
        1,
        crate::leaders::endgame::DEFEAT_ELIMINATION,
        Some(0),
        false,
    );
    assert!(!sim.buildings[granary].alive, "the old half closes");
    assert!(
        (0..sim.buildings.len()).any(|b| sim.buildings[b].alive
            && sim.buildings[b].owner == 0
            && sim.buildings[b].ty == Some(store_t)),
        "the Granary is the captor's"
    );
    assert!(
        sim.world.tile_mask(last) & tile::BLOCKED != 0,
        "the new half blocks"
    );
    assert_eq!(
        sim.world.tile_mask(last) & tile::BAD_PATH,
        0,
        "the remask's last tile clears its own bit"
    );
    assert_eq!(
        sim.world
            .cell_data(crate::world::World::cell_of_tile(last))
            .bad,
        bad - 1,
        "and the cell's count with it"
    );
}

/// **A defeat cleans the loser's queues with no refund, ahead of the
/// hand-over** (item 4875, `docs/LEADERS.md` §10.2): `Leader::defeat@006ecb00`
/// walks the loser's buildings from 2000 and calls `Build::clean_queue(this,
/// 0)`. The last city's re-entered `defeat` runs that walk inside the outer
/// captor arm, so the Barracks `Build::swap_team` hands over has nothing
/// left for its `clean_queue(1)` to repay. The 2017 sample's Stable
/// `0/2017` and Barracks `0/2025` on 18138: leader 0's `bucket` takes no
/// refund. Two twins, one with a Hoplite queued and paid, end on the
/// same stock.
#[test]
fn a_defeat_cleans_the_loser_s_queues_with_no_refund() {
    let run = |queued: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        sim.roster.muster[0].researched[hoplite] = true;
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let barracks = sim.init_build(0, t.barracks, tile_pos(6, 14), false);
        finish(&mut sim, barracks);
        sim.buildings[barracks].queue.capacity = 20;
        sim.economy.ledgers[0].bucket = [5000; 6];
        if queued {
            sim.queue_up(barracks, hoplite).expect("the Hoplite");
            assert_eq!(sim.buildings[barracks].queue.items.len(), 1);
            assert_ne!(sim.economy.ledgers[0].bucket, [5000; 6], "paid");
        }
        sim.economy.ledgers[0].bucket = [4000; 6];
        sim.frame = 2000;
        sim.in_play = true;
        sim.defeat(
            0,
            crate::leaders::endgame::DEFEAT_ELIMINATION,
            Some(1),
            false,
        );
        assert!(sim.leaders.defeated[0]);
        let handed = (0..sim.buildings.len())
            .filter(|&b| {
                sim.buildings[b].alive
                    && sim.buildings[b].owner == 1
                    && sim.buildings[b].ty == Some(t.barracks)
            })
            .collect::<Vec<_>>();
        assert_eq!(handed.len(), 1, "the Barracks is the captor's");
        assert!(sim.buildings[handed[0]].queue.items.is_empty());
        sim.economy.ledgers[0].bucket
    };
    assert_eq!(run(true), run(false), "the queue repays nothing");
}

/// **A cleaned queue goes from its end, so no slot is copied down** (item
/// 5532, `docs/PRODUCTION.md`): `Build::clean_queue@00620b60` takes entry
/// `queued - 1` each time round, zeroes its `job_counter` and lowers
/// `queued`, and its `memcpy` wants an entry above the one it removes. Every
/// slot keeps its own type and price. Row 2015's who 4 is defeated on 1801
/// with Citizens at 31 and 32 queued at its record 2000: the original's
/// slot 0 reads 31 and slot 1 32, where a clean from the head left 32 in
/// both. The mask's `0x40` clears on every way out, an empty queue's too.
#[test]
fn a_cleaned_queue_leaves_every_slot_its_own_bytes() {
    for refund in [false, true] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let citizen = sim.add_unit_type(hoplite_type(t.barracks));
        let barracks = sim.init_build(0, t.barracks, tile_pos(6, 14), false);
        finish(&mut sim, barracks);
        let q = &mut sim.buildings[barracks].queue;
        q.capacity = 20;
        for food in [31, 32] {
            let mut price = [0; 6];
            price[0] = food;
            q.push(citizen, &price);
        }
        q.items[0].job_counter = 700;
        q.items[1].job_counter = 9;
        q.infinite = true;
        let mut left = q.items.clone();
        for item in &mut left {
            item.job_counter = 0;
        }
        assert_ne!(left[0], left[1], "two prices");
        sim.economy.ledgers[0].bucket = [4000; 6];
        sim.clean_queue(barracks, refund);
        let q = &sim.buildings[barracks].queue;
        assert!(q.items.is_empty());
        assert_eq!(q.vacated, left, "refund {refund}: each slot its own");
        assert!(!q.infinite);
        let back = if refund { 63 } else { 0 };
        assert_eq!(sim.economy.ledgers[0].bucket[0], 4000 + back);

        sim.buildings[barracks].queue.infinite = true;
        sim.clean_queue(barracks, refund);
        assert!(
            !sim.buildings[barracks].queue.infinite,
            "an empty queue's bit clears too"
        );
    }
}

/// **A city born in play reads zero enhancer bytes until its reassembly**
/// (item 4875): `City::init@00737050:104` zeroes `+0x56..=+0x59`. The 2017
/// sample's city 20, captured from leader 0 on 18138 with its Granary and
/// Lumber Mill standing, prints `granary` and `lumber_mill` 0 there.
#[test]
fn a_city_captured_in_play_reads_zero_enhancer_bytes() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let store_t = sim.add_build_type(bt(Ident::Granary, None, "ean", 4, 4, 420, 1200, 0));
    let (centre, _) = city_at(&mut sim, &t, 1, 32, 32);
    let granary = sim.init_build(1, store_t, tile_pos(36, 32), false);
    finish(&mut sim, granary);
    let c = sim.buildings[centre].city.expect("a city");
    assert_eq!(
        sim.cities.enhancers.get(c).copied().flatten(),
        None,
        "a city stood up out of play stores no bytes"
    );
    sim.frame = 2000;
    sim.in_play = true;
    sim.defeat(
        1,
        crate::leaders::endgame::DEFEAT_ELIMINATION,
        Some(0),
        false,
    );
    let n = (0..sim.cities.cities.len())
        .find(|&k| sim.cities.cities[k].alive && sim.cities.cities[k].owner == 0)
        .expect("the captor's city");
    assert_eq!(
        sim.cities.enhancers.get(n).copied().flatten(),
        Some([0; 3]),
        "City::init's zeroes"
    );
}

/// **A hangar handed over with its repeat off keeps `0x8` and not `0x80`**
/// (item 5674, `docs/RECGAME.md` §272): `Build::init` gives the new half
/// both, and `Wall::swap_team@00640c00:27` writes the old half's word over
/// them.
#[test]
fn a_hangar_handed_over_keeps_its_word() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let airbase = sim.add_build_type(bt(Ident::Airbase, None, "ean", 4, 4, 420, 1200, 0));
    let _ = city_at(&mut sim, &t, 1, 32, 32);
    let b = sim.init_build(1, airbase, tile_pos(40, 32), false);
    finish(&mut sim, b);
    assert!(sim.buildings[b].alive && sim.buildings[b].active);
    assert_eq!(sim.build_masks_word(b) & 0x88, 0x88, "init's pair");
    assert_eq!(sim.action_buildmask(&[b], 0x80), 1);
    assert_eq!(sim.build_masks_word(b) & 0x88, 0x8, "off");
    let n = sim.swap_team(b, 0).expect("the swap");
    assert_eq!(sim.build_masks_word(n) & 0x88, 0x8, "the new half");
    assert_eq!(sim.action_buildmask(&[n], 0x80), 1);
    assert_eq!(sim.build_masks_word(n) & 0x88, 0x88, "on again");
}

/// **A hand-over carries `build_masks` whole** (item 4871, `docs/CITIES.md`
/// §7.5): `Wall::swap_team@00640c00:27` copies the old half's `+0x60` short
/// onto the new one. The sample's trainers `0/2008`, `0/2017` and `0/2025`,
/// flagged `regen_roads` by city 0's capture on 18137, print 0x1100 as
/// `3/2092`, `3/2094` and `3/2095` on 18138.
#[test]
fn a_hand_over_carries_the_old_half_s_build_masks() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let barracks = sim.init_build(1, t.barracks, tile_pos(6, 14), false);
    finish(&mut sim, barracks);
    {
        let bd = &mut sim.buildings[barracks];
        bd.regen_roads = true;
        bd.repeat_air = true;
        bd.had_helpers = true;
        bd.gather_bumped = true;
        bd.no_builder = true;
        bd.jammed = true;
    }
    let n = sim.swap_team(barracks, 0).expect("the swap");
    let bd = &sim.buildings[n];
    assert_eq!(
        (
            bd.regen_roads,
            bd.repeat_air,
            bd.had_helpers,
            bd.gather_bumped,
            bd.no_builder,
            bd.jammed,
        ),
        (true, true, true, true, true, true),
        "the new half takes the old half's mask"
    );
    // The queue was emptied first: `Build::clean_queue`'s `0x40` clear.
    assert!(!bd.queue.infinite);
}

/// The trainers' lines, each tier owned as the tests poke it: `(types, tree)`
/// for Stable to Auto Plant, Siege Factory to Factory, Dock to Anchorage to
/// Shipyard, in that order.
fn trainer_lines(sim: &mut Sim) -> ([usize; 7], [usize; 7]) {
    use crate::tech::{Kind, TechTree, TypeDef};
    let names = [
        ("Stable", Ident::Stable, None),
        ("Auto Plant", Ident::AutoPlant, Some(0)),
        ("Siege Factory", Ident::SiegeFactory, None),
        ("Factory", Ident::Factory, Some(2)),
        ("Dock", Ident::Dock, None),
        ("Anchorage", Ident::Dock, Some(4)),
        ("Shipyard", Ident::Dock, Some(5)),
    ];
    let mut tree = TechTree::new();
    let mut ids = [0; 7];
    for (k, &(name, _, from)) in names.iter().enumerate() {
        let mut def = TypeDef::building(name);
        if let Some(f) = from {
            def = def.from(ids[f]);
            def.kind = Kind::Building {
                auto: true,
                wonder: false,
            };
        }
        ids[k] = tree.add(def);
        if let Some(f) = from {
            tree.types[ids[f]].upgrade = Some(ids[k]);
        }
    }
    sim.set_tech_tree(tree);
    let recs = std::array::from_fn(|k| {
        let mut ty = bt(
            names[k].1,
            None,
            "ean",
            4,
            4,
            420,
            1200 + 100 * k as i32,
            10,
        );
        ty.tree = Some(ids[k]);
        sim.add_build_type(ty)
    });
    (recs, ids)
}

/// **A trainer handed to a captor an age ahead is made again as the captor's
/// newest** (item 5706, ledger A-20; `docs/CITIES.md` §7.5):
/// `Wall::swap_team@00640c00` hands `Objects::init_build` the new owner's
/// `current_upgrade` of the old type. Each line is the original's
/// (`pass-1241/runner-8/swap.py` on run2906's packet, the tiers poked): what
/// the captor holds, the loser's building, the copy's type.
#[test]
fn a_stable_handed_to_a_captor_an_age_ahead_is_an_auto_plant() {
    const NAMES: [&str; 7] = [
        "Stable",
        "Auto Plant",
        "Siege Factory",
        "Factory",
        "Dock",
        "Anchorage",
        "Shipyard",
    ];
    // `(the captor's tiers, the loser's building, the copy)`, by `NAMES`.
    let table: [(&[usize], usize, usize); 11] = [
        (&[1], 0, 1),
        (&[1], 1, 1),
        (&[], 0, 0),
        // A captor a tier behind takes it as it stands.
        (&[], 1, 1),
        (&[3], 2, 3),
        (&[], 2, 2),
        (&[3], 3, 3),
        // The other line's tier says nothing.
        (&[1], 2, 2),
        // Two tiers in one.
        (&[5, 6], 4, 6),
        (&[5, 6], 5, 6),
        (&[], 4, 4),
    ];
    let mut parted = Vec::new();
    for (held, was, theirs) in table {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (recs, ids) = trainer_lines(&mut sim);
        let _ = city_at(&mut sim, &t, 1, 32, 32);
        for &k in held {
            sim.tech[0].tech[ids[k]] = true;
        }
        let b = sim
            .setup()
            .init_build(1, recs[was], tile_pos(40, 32), false);
        // Started already: `do_construct` refuses a Dock its ground on land.
        sim.buildings[b].started = true;
        finish(&mut sim, b);
        sim.buildings[b].damage = 23;
        sim.buildings[b].recharging = 7;
        sim.buildings[b].ever_seen = 0x5a;
        let n = sim.swap_team(b, 0).expect("the swap");
        let (old, new) = (&sim.buildings[b], &sim.buildings[n]);
        if new.ty != Some(recs[theirs]) {
            let ours = recs
                .iter()
                .position(|&r| Some(r) == new.ty)
                .expect("a tier");
            parted.push(format!(
                "a {} to a holder of {held:?}: ours {}, theirs {}",
                NAMES[was], NAMES[ours], NAMES[theirs]
            ));
            continue;
        }
        // `orig_type` is the new record's own, and the hits are made again.
        assert_eq!(new.orig_ty, new.ty);
        assert_eq!(new.hits, sim.tables.build_types[recs[theirs]].hits);
        assert_eq!(
            (new.damage, new.recharging, new.founder, new.ever_seen),
            (23, 7, 1, 0x5a),
            "what comes over"
        );
        assert_eq!(new.pos, old.pos, "it stands where it stood");
        assert_eq!(
            (old.alive, old.active, new.active, new.queue.items.len()),
            (true, true, true, 0),
            "a {} to a holder of {held:?}",
            NAMES[was]
        );
    }
    assert!(parted.is_empty(), "{}", parted.join("\n"));
}

/// **The defeat's walk whole** (item 5706; `pass-1241/runner-8/swap2.py`:
/// `Leader::defeat@006ecb00`'s captor counts an Auto Plant and no Stable for
/// the Stable it is handed). The captor's `num_buildings` is the count the
/// leaders line folds.
#[test]
fn a_beaten_leader_s_stable_counts_as_the_captor_s_auto_plant() {
    for ahead in [true, false] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (recs, ids) = trainer_lines(&mut sim);
        sim.tech[0].tech[ids[1]] = ahead;
        let _ = city_at(&mut sim, &t, 1, 32, 32);
        let stable = sim.setup().init_build(1, recs[0], tile_pos(40, 32), false);
        finish(&mut sim, stable);
        assert_eq!(sim.num_buildings_of(1, recs[0]), 1);
        sim.frame = 2000;
        sim.in_play = true;
        sim.defeat(
            1,
            crate::leaders::endgame::DEFEAT_ELIMINATION,
            Some(0),
            false,
        );
        let counts = [recs[0], recs[1]].map(|r| sim.num_buildings_of(0, r));
        let want = if ahead { [0, 1] } else { [1, 0] };
        assert_eq!(counts, want, "ahead {ahead}: Stables, Auto Plants");
    }
}

/// **A capture closes the members before the old city** (item 4466,
/// run1724's 3887: the Inca capital's library held an epoch). The close
/// loop of `Cities::capture_city@00733380` skips the city centre, so the
/// library closes while still its city's, the owner's first library; with
/// no other, `Build::close@00628980:468` cleans its queue with a refund,
/// `num_queued` and `epochs_queued` down. The first capital loss raises
/// the loser's `leader_flags & 0x400000` (`capture_city:833`) on the line.
#[test]
fn a_capture_cleans_the_captured_library_s_queue_and_marks_the_capital_plundered() {
    use crate::tech::{Line, TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let library_t = tree.add(TypeDef::building("Library"));
    let mut ww = TypeDef::epoch("Written Word", Line::Science, 0).at(library_t);
    ww.cost[economy::Resource::Food.index()] = 4;
    ww.job_time = 400;
    let written_word = tree.add(ww);
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.library].tree = Some(library_t);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let lib = sim.init_build(1, t.library, tile_pos(36, 32), false);
    finish(&mut sim, lib);
    assert_eq!(sim.first_library(1), Some(lib));
    let food = sim.economy.ledgers[1].bucket[0];
    assert_eq!(sim.queue_tech(lib, written_word), Ok(0));
    let paid = food - sim.economy.ledgers[1].bucket[0];
    assert!(paid > 0);
    assert_eq!(sim.tech[1].epochs_queued, 1);
    assert_eq!(sim.tech[1].queued[written_word], 1);
    assert_eq!(sim.leader_flag_words(1).0.unwrap() & 0x40_0000, 0);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    assert!(!sim.buildings[lib].alive || sim.buildings[lib].owner != 1);
    assert_eq!(sim.tech[1].epochs_queued, 0, "epochs_queued down");
    assert_eq!(sim.tech[1].queued[written_word], 0, "num_queued down");
    assert_eq!(
        sim.economy.ledgers[1].bucket[0], food,
        "the queue cleaned with a refund"
    );
    assert_ne!(
        sim.leader_flag_words(1).0.unwrap() & 0x40_0000,
        0,
        "the capital's plunder bit on the line"
    );
}

/// **A taken capital disbands its loser's unfinished Senates** (item 5270,
/// `docs/RECGAME.md` §149; `City::capture@00736c40:96`–`:140`). Row 106's
/// who=4 loses its capital `4/2000` to who=2 on the tick from 10408, and
/// theirs disbands `4/2019`, an unfinished Senate (TI 438) of who=4's other
/// city. The walk asks `is(0x1b6)` of an inactive building: an unfinished
/// Library of the same city stays.
#[test]
fn a_taken_capital_disbands_its_loser_s_unfinished_senate_in_another_city() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[crate::tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let site = sim.init_build(1, t.senate, tile_pos(12, 8), false);
    let lib = sim.init_build(1, t.library, tile_pos(8, 12), false);
    assert!(!sim.buildings[site].active && !sim.buildings[lib].active);
    assert!(
        sim.cities.cities[c].capital,
        "the city taken is the capital"
    );
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    assert!(
        !sim.buildings[site].alive,
        "the unfinished Senate is disbanded"
    );
    assert!(sim.buildings[lib].alive, "an unfinished Library stays");
}

/// **A capture remasks the buildings it swaps** (item 4808,
/// `docs/RECGAME.md` §7.1; `Cities::capture_city@00733380:1117`–`:1131`,
/// `Wall::mask_me(1, REGEN_SIMPLE)` over `local_98`). The swap closes the
/// old farm with reason 5, which leaves the footprint as it stood, and the
/// copy's `BuildType::mask_me@006312a0` takes the road off every tile of a
/// gatherer's footprint (`set_road_at(…, 0, 0, 0)`). The sample's Farm
/// `3/2066` on 15968: the road a Siege Factory's ring laid over the top row
/// of Farm `0/2019`'s footprint goes, as theirs (world range 3624, mask
/// `0x2113` → `0x2103`).
#[test]
fn a_capture_remasks_the_swapped_farm_and_takes_the_road_off_its_footprint() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tables.build_types[t.farm].flags |= flags::GATHERER;
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[crate::tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let farm = sim.init_build(1, t.farm, tile_pos(38, 32), false);
    finish(&mut sim, farm);
    assert_eq!(sim.buildings[farm].city, sim.buildings[b].city);
    let corner = sim.tile_corner(t.farm, sim.buildings[farm].pos);
    let row: Vec<Pos> = (0..4).map(|u| Pos::new(corner.x + u, corner.y)).collect();
    // A neighbour's ring over the farm's top row, as the sample's Siege
    // Factory laid it on 5769.
    for &p in &row {
        sim.world_set_road_at(p, true, 0, 0);
    }
    let road = |sim: &Sim, p: Pos| sim.world.tile_mask(p) & tile::SURFACE == tile::SURFACE_ROAD;
    assert!(
        row.iter().all(|&p| road(&sim, p)),
        "the ring's road is down"
    );
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 28 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    assert!(!sim.buildings[farm].alive, "the old farm closed");
    let copy = (0..sim.buildings.len())
        .find(|&n| {
            let x = &sim.buildings[n];
            x.alive && x.owner == 0 && x.ty == Some(t.farm)
        })
        .expect("the farm swapped to the captor");
    assert_eq!(sim.buildings[copy].pos, sim.buildings[farm].pos);
    for &p in &row {
        assert!(!road(&sim, p), "{p:?}: the copy's mask_me took the road");
        assert_eq!(
            sim.world.tile_mask(p) & tile::OBJECT,
            tile::OBJECT_BUILDING,
            "{p:?}: still the farm's footprint"
        );
    }
}

/// **A Lakota captor's capture closes the city's farm with reason 0**
/// (item 5025, `docs/RECGAME.md` §20.5; `Cities::capture_city@00733380`'s
/// close loop at `00734e93`): a Farm or Granary member the head did not
/// swap, because the captor is Lakota, is closed `(0, -1, 0)`, not as a
/// transfer, so its footprint is unmasked, its centre's cell loses
/// [`cell::BUILDING`] and takes [`cell::CLOSED`]. Row 81's 5523: the Lakota
/// (who 1) take who 2's Village `2/2024`, and theirs' cells (16,32) and
/// (17,32) under Farms `2/2045` and `2/2044` read `0x2` with mask 0, where a
/// close(5) left `0x4000` and mask 3.
#[test]
fn a_lakota_capture_closes_the_city_s_farm_and_unmasks_it() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[crate::tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let farm = sim.init_build(1, t.farm, tile_pos(38, 32), false);
    finish(&mut sim, farm);
    assert_eq!(sim.buildings[farm].city, sim.buildings[b].city);
    let centre = sim.buildings[farm].pos.cell();
    let corner = sim.tile_corner(t.farm, sim.buildings[farm].pos);
    assert_ne!(
        sim.world.cell_data(centre).flags & cell::BUILDING,
        0,
        "the standing farm marks its centre"
    );
    sim.cities.nation[0].lakota = true;
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 28 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    assert!(!sim.buildings[farm].alive, "the farm closed");
    assert!(
        !(0..sim.buildings.len()).any(|n| {
            let x = &sim.buildings[n];
            x.alive && x.owner == 0 && x.ty == Some(t.farm)
        }),
        "a Lakota captor takes no farm"
    );
    let flags = sim.world.cell_data(centre).flags;
    assert_eq!(flags & cell::BUILDING, 0, "the close unmasked the centre");
    assert_ne!(flags & cell::CLOSED, 0, "a close but 5 marks the cell");
    assert_eq!(
        sim.world.tile_mask(corner) & tile::OBJECT,
        0,
        "the footprint is gone"
    );
}

/// **A capture's spoils skip Knowledge and reach Oil** (item 4533, the 2017
/// sample's 5485: the person took who 4's city, base 75, and the original
/// paid Metal where the crate paid Knowledge). `capture_city@00733380`
/// lines 672-688 walk the goods `BASE_GOODTYPES` while `< 6`, skip
/// `KNOWLEDGE`, and pay the captor's least among those both can use.
#[test]
fn a_capture_s_spoils_skip_knowledge_and_reach_oil() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 1, 32, 32);
    for w in [0, 1] {
        sim.economy.holdings[w].available = [true; economy::RESOURCES];
    }
    sim.frame = 1000;
    let held = [1000, 1000, 1000, 10, 40, 30];
    let spoils = |sim: &mut crate::Sim, held: [i32; 6]| {
        sim.economy.ledgers[0].bucket = held;
        sim.plunder_on_capture(0, 1, c, 75, false);
        (0..economy::RESOURCES)
            .map(|g| sim.economy.ledgers[0].bucket[g] - held[g])
            .collect::<Vec<i32>>()
    };
    assert_eq!(
        spoils(&mut sim, held),
        [0, 0, 0, 0, 0, 75],
        "Oil, not Knowledge"
    );
    // The sample's own: Knowledge least, then Metal.
    assert_eq!(
        spoils(&mut sim, [500, 400, 300, 104, 162, 900]),
        [0, 0, 0, 0, 75, 0],
        "Metal"
    );
    // A tie is the first good walked.
    assert_eq!(
        spoils(&mut sim, [500, 162, 300, 104, 162, 900]),
        [0, 75, 0, 0, 0, 0],
        "Timber before Metal"
    );
}

/// **A Russian victim steals a city's plunder, and not its capital's**
/// (item 5210, `docs/CITIES.md` §8.3; row 95 of the twenty-second, run2403's
/// 3421: the French took the Russian capital, and the original paid the
/// French 500 of each good but Knowledge where the crate paid the Russians).
/// `capture_city@00733380:478`: on an Extended Edition game the steal is
/// `local_30 == 0`, the city's `flags & 0x10`.
#[test]
fn a_russian_victim_steals_a_city_s_plunder_and_not_its_capital_s() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 1, 32, 32);
    for w in [0, 1] {
        sim.economy.holdings[w].available = [true; economy::RESOURCES];
    }
    sim.cities.nation[1].russians = true;
    sim.tables.tuning.russian_plunder_steal = 1;
    sim.frame = 1000;
    let held = [1000, 1000, 1000, 1000, 1000, 1000];
    let paid = |sim: &mut crate::Sim, base: i32, capital: bool| {
        for w in [0, 1] {
            sim.economy.ledgers[w].bucket = held;
        }
        sim.cities.city_tally[1].capital_plundered = false;
        sim.plunder_on_capture(0, 1, c, base, capital);
        [0, 1].map(|w| {
            (0..economy::RESOURCES)
                .map(|g| sim.economy.ledgers[w].bucket[g] - held[g])
                .collect::<Vec<i32>>()
        })
    };
    let cap = sim.tables.tuning.capital_plunder;
    assert_eq!(
        paid(&mut sim, 0, true),
        [vec![cap, cap, cap, 0, cap, cap], vec![0; 6]],
        "the capital's plunder is the captor's, Knowledge skipped"
    );
    assert_eq!(
        paid(&mut sim, 75, false),
        [vec![0; 6], vec![75, 0, 0, 0, 0, 0]],
        "a city that is not the capital is stolen by its Russian owner"
    );
}

/// **A Persian loser whose second capital stands is plundered as a plain
/// city, and left unmarked** (item 5302, `docs/RECGAME.md` §161; row 131 of
/// the thirtieth, run2503's 3766: who 6 took the Persian who 1's capital,
/// and the original paid who 6 225 of Food alone and left who 1's
/// `leader_flags & 0x400000` clear, where the crate paid 500 of each good
/// but Knowledge and marked it). `capture_city@00733380:153`–`:158`: a
/// loser with tribe bonus `0x17` losing a capital writes `local_88` when
/// `find_capital`, skipping this city, answers one of its own; `:653`
/// sends a set `local_88` to the plain arm. With the Persians' first
/// capital alone, or another nation's two, the first capital's arm stands.
#[test]
fn a_persian_loser_s_standing_second_capital_sends_its_capital_to_the_plain_arm() {
    for (tribe, second, plain) in [(23, true, true), (23, false, false), (11, true, false)] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.set_tribe(1, tribe);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 3;
        let (_, c) = city_at(&mut sim, &t, 1, 8, 8);
        let (_, c1) = city_at(&mut sim, &t, 1, 33, 8);
        // A second capital the tree grants the Persians alone; written by
        // hand, so the gate under test is the loser's tribe and not the grant.
        sim.cities.cities[c1].capital = second;
        for w in [0, 1] {
            sim.economy.holdings[w].available = [true; economy::RESOURCES];
            sim.economy.ledgers[w].bucket = [1000; economy::RESOURCES];
        }
        sim.ai.lobby.team_style = 1;
        sim.leaders.defeated = vec![false; sim.economy.ledgers.len()];
        sim.frame = 1000;
        sim.plunder_on_capture(0, 1, c, 225, true);
        let got: Vec<i32> = (0..economy::RESOURCES)
            .map(|g| sim.economy.ledgers[0].bucket[g] - 1000)
            .collect();
        let cap = sim.tables.tuning.capital_plunder;
        let (want, marked) = if plain {
            (vec![225, 0, 0, 0, 0, 0], false)
        } else {
            (vec![cap, cap, cap, 0, cap, cap], true)
        };
        assert_eq!(
            (got, sim.cities.city_tally[1].capital_plundered),
            (want, marked),
            "tribe {tribe}, a second capital {second}"
        );
    }
}

/// **A locked-teams game pays a first capital `CAPITAL_PLUNDER_ASSASSIN` per
/// defeated seat, and team style 3 pays it as a plain city** (item 5239,
/// `docs/RECGAME.md` §118; row 133 of the twenty-fourth, run2445's 16771:
/// who 5 took a capital whose plunder base was 650 under `TEAM_STYLE 1`, and
/// the original paid 500 of each good but Knowledge where the crate paid
/// 650). `capture_city@00733380:834`–`:880`: styles 1, 2 and 9 replace the
/// base by the constant times the seats whose `leader_flags & 3 == 1`, at
/// least one; `:653`–`:654`: style 3 takes the plain arm and leaves the
/// loser unmarked.
#[test]
fn a_locked_teams_capital_pays_its_plunder_per_defeated_seat() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 1, 32, 32);
    for w in [0, 1] {
        sim.economy.holdings[w].available = [true; economy::RESOURCES];
    }
    sim.frame = 1000;
    let held = [1000; economy::RESOURCES];
    let paid = |sim: &mut crate::Sim, style: i32, base: i32| {
        sim.ai.lobby.team_style = style;
        sim.economy.ledgers[0].bucket = held;
        sim.cities.city_tally[1].capital_plundered = false;
        sim.plunder_on_capture(0, 1, c, base, true);
        let got = sim.economy.ledgers[0].bucket[0] - held[0];
        (got, sim.cities.city_tally[1].capital_plundered)
    };
    let cap = sim.tables.tuning.capital_plunder;
    assert_eq!(cap, 500);
    sim.leaders.defeated = vec![false; sim.economy.ledgers.len()];
    assert_eq!(
        paid(&mut sim, 0, 650),
        (650, true),
        "style 0 floors the base"
    );
    assert_eq!(
        paid(&mut sim, 0, 75),
        (cap, true),
        "style 0 floors the base"
    );
    for style in [1, 2, 9] {
        assert_eq!(
            paid(&mut sim, style, 650),
            (cap, true),
            "style {style}, nobody defeated: one share, the base dropped"
        );
    }
    sim.leaders.defeated[1] = true;
    assert_eq!(
        paid(&mut sim, 1, 650),
        (cap, true),
        "one defeated: one share"
    );
    // The count is the walk's over every seat, whoever they are.
    sim.leaders.defeated[0] = true;
    assert_eq!(paid(&mut sim, 1, 650), (2 * cap, true), "two defeated: two");
    assert_eq!(
        paid(&mut sim, 3, 650),
        (650, false),
        "style 3 pays the plain arm and leaves the loser unmarked"
    );
}

/// **An unassimilated city's claim wins as −2** (item 4469, run1724's
/// 3889: the Inca capital taken on 3887). `compute_reg_territory@006b0bb0:
/// 425`–`:483` compares the city's `race` (`+0x5f`) with the slot whose
/// list holds it; a city taken from a foe keeps the loser's `race`, so the
/// cells it wins are `Ambiguous` and count in nobody's `reg_terr`, until
/// `City::assimilate` sets `race` and fixes the borders.
#[test]
fn an_unassimilated_city_s_cells_count_for_nobody_until_it_assimilates() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .expect("player 0 has the city now");
    assert_eq!(sim.cities.cities[nc].race, Some(1), "the loser's race");
    sim.settle_borders();
    let at = sim.cities.cities[nc].pos.cell();
    let r = sim.world.region_of(at).expect("a land region");
    assert_eq!(
        sim.world.owner(at),
        crate::world::Owner::Ambiguous,
        "the city's own cell"
    );
    assert_eq!(sim.reg_terr(0, r), 0, "nothing counts for the taker");
    sim.assimilate(nc);
    sim.settle_borders();
    assert_eq!(sim.cities.cities[nc].race, Some(0));
    assert_eq!(
        sim.world.owner(at),
        crate::world::Owner::Player(0),
        "assimilated: its own"
    );
    assert!(
        sim.reg_terr(0, r) > 0,
        "the taker's count, once assimilated"
    );
}

/// **A Chinese taker's assimilated Village projects as the Town it becomes**
/// (item 5160, run2209's who=6 city 27 on 13751). `City::assimilate@00738e90`
/// calls `Region::fix_borders`, which only resets the regions' cursors, and
/// then `set_type(0x19f)`; the pass reads the city when it reaches a cell, so
/// the Town's step and limit are what it writes.
#[test]
fn a_chinese_assimilation_s_border_target_is_the_town_s() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .expect("player 0 has the city now");
    sim.settle_borders();
    sim.cities.nation[0].chinese = true;
    sim.tables.tuning.chinese_large_cities = 1;
    let village = sim.city_level_of(nc);
    sim.in_play = true;
    sim.assimilate(nc);
    assert_eq!(sim.city_level_of(nc), village + 1, "the Village is a Town");
    let pass = sim
        .territory
        .border_pass
        .clone()
        .expect("the fix starts a pass");
    let src = sim.cities.cities[nc].source.expect("the city projects");
    let projected = sim.territory.sources[src];
    // A fix taken now, with nothing changed since the call: the Town's.
    let mut now = sim.clone();
    now.sync_territory();
    let fresh = now
        .territory
        .border_pass
        .expect("a second fix starts a pass");
    let town = now.territory.sources[now.cities.cities[nc].source.unwrap()];
    assert_eq!(projected, town, "the city projects as the Town");
    assert!(
        pass.target == fresh.target,
        "the pass writes the Town's border, not the Village's"
    );
}

/// **A Chinese assimilation's Town keeps the Village's pop** (item 5163,
/// `docs/RECGAME.md` §50). `City::assimilate@00738e90`'s `set_type(0x19f)`
/// goes through `Wall::set_type`, which writes no `LeaderData::pop`
/// (`+0x95c`) or `reg_pop` (`+0xe62`): the running sum keeps the Village's
/// 1 on every later recount, and `City::close@00737550` takes the Town's 3
/// off it. Row 92 of the eighteenth: who=6's census on 13775 read 19, theirs
/// 17.
#[test]
fn a_chinese_assimilation_s_town_keeps_the_village_s_pop() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .expect("player 0 has the city now");
    sim.settle_borders();
    sim.cities.nation[0].chinese = true;
    sim.tables.tuning.chinese_large_cities = 1;
    let reg = sim
        .world
        .region_of(sim.buildings[sim.cities.cities[nc].building].pos.cell())
        .expect("the city stands in a region");
    let pop = |s: &crate::Sim| {
        (
            s.ai.ai[0].census.pop,
            crate::ai::Census::reg(&s.ai.ai[0].census.reg_pop, reg),
        )
    };
    sim.sync_pop_cities(0);
    assert_eq!(pop(&sim), (1, 1), "the captured Village is worth one");
    sim.in_play = true;
    sim.assimilate(nc);
    assert_eq!(sim.city_level_of(nc), 2, "the Village is a Town");
    // The census sweep's recount, the writer that read 19 on 13775.
    sim.sync_pop_cities(0);
    assert_eq!(pop(&sim), (1, 1), "the sum keeps the Village's one");
    // `City::close` takes the Town's three off the sum.
    let nb = sim.cities.cities[nc].building;
    sim.close_building(nb, true);
    assert_eq!(pop(&sim), (-2, -2), "the close takes three off one");
}

/// **A Chinese assimilation makes a Major City a Town** (item 5227,
/// `docs/RECGAME.md` §106). `City::assimilate@00738e90` hands the city
/// building's slot `+0x84` `(0x19f, 0)` whatever it is, and
/// `Wall::set_type@00640da0` → `SubObject::set_type@00662450` tests nothing:
/// row 103 of the twenty-third, who 1's Major City `1/2036` (founder 5),
/// reads `type` 415 in theirs on 12136 and stayed 416 in ours. A taker
/// without the bonus keeps the Major City.
#[test]
fn a_chinese_assimilation_makes_a_major_city_a_town() {
    let take = |chinese: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let _ = city_at(&mut sim, &t, 1, 8, 8);
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        let bd = &mut sim.buildings[b];
        bd.damage = bd.hits;
        bd.sync_health();
        sim.frame = 1000;
        let hs: Vec<usize> = (0..3)
            .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
            .collect();
        assert!(sim.check_capture(b, hs[2]));
        let nc = sim
            .cities
            .cities
            .iter()
            .position(|c| c.alive && c.owner == 0)
            .expect("player 0 has the city now");
        let nb = sim.cities.cities[nc].building;
        sim.set_type(nb, t.metropolis);
        sim.settle_borders();
        sim.cities.nation[0].chinese = chinese;
        sim.tables.tuning.chinese_large_cities = 1;
        sim.in_play = true;
        sim.assimilate(nc);
        (sim.buildings[nb].ty, t)
    };
    let (ty, t) = take(true);
    assert_eq!(ty, Some(t.town), "the Major City is a Town");
    let (ty, t) = take(false);
    assert_eq!(ty, Some(t.metropolis), "without the bonus it stays");
}

/// **A captured city's record is `City::init`'s on a transfer, then
/// `City::capture`'s** (item 2106, Great Sahara's Napata `1/2086` on its
/// capture frame 4340): all five clocks — `attack_stamp`, `raid_stamp`,
/// `reduce_stamp`, `capture_stamp`, `assimilation_timer` — read the frame;
/// the AI half is `land` 9, `filled` 1 and the rest zero until the owner's
/// next sweep; and `Wall::swap_team` carries who has ever seen the
/// building.
#[test]
fn a_captured_city_takes_city_init_s_record_and_its_building_s_ever_seen() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    bd.ever_seen = 0b11;
    bd.ever_seen_completed = 0b11;
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .expect("player 0 has the city now");
    let c = &sim.cities.cities[nc];
    assert_eq!(
        [
            c.attack_stamp,
            c.raid_stamp,
            c.reduce_stamp,
            c.capture_stamp,
            c.assimilation_timer
        ],
        [1000; 5],
        "every clock City::init stamps on a transfer"
    );
    let rec = sim.ai.ai[0].city_ai[nc];
    assert_eq!((rec.land, rec.filled), (9, 1), "City::init's literal");
    assert_eq!(
        (rec.free, rec.busy, rec.gatherers, rec.ocean, rec.space),
        (0, 0, 0, 0, [0; 3])
    );
    let nb = sim.cities.cities[nc].building;
    assert_eq!(
        (
            sim.buildings[nb].ever_seen,
            sim.buildings[nb].ever_seen_completed
        ),
        (0b11, 0b11),
        "Wall::swap_team copies +0x62 and +0x63"
    );
}

/// **A captured city keeps the old record's flags under `0xf13f`** (item
/// 4686): `City::capture@00736c40:86` writes the new record's
/// `city_flags` as the old one's masked, so the border pass's near mark
/// (`0x1000`, held on the owner's half of the record here), the army's
/// no-muster mark (`0x2000`) and "once the founding capital" (`0x8000`)
/// come across to the taker. Row 133's who=1 takes city 12 on 3619 at
/// 0x110f in the original. The record hand-over alone: a whole capture
/// re-marks the new city through its own border pass and capital arm.
#[test]
fn a_captured_city_keeps_the_old_record_s_border_muster_and_founding_marks() {
    for marked in [true, false] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (_, old) = city_at(&mut sim, &t, 1, 32, 32);
        let (n, nc) = city_at(&mut sim, &t, 0, 8, 8);
        sim.ai.ai[1].city_ai[old].near_border = marked;
        sim.cities.cities[old].no_muster = marked;
        sim.cities.cities[old].was_founding_capital = marked;
        // Not a capital now, so the capital arm adds no `0x8000` of its own.
        sim.cities.cities[old].capital = false;
        sim.cities.cities[old].founding_capital = false;
        sim.ai.ai[0].city_ai[nc].near_border = false;
        sim.cities.cities[nc].no_muster = false;
        sim.cities.cities[nc].was_founding_capital = false;
        sim.city_capture_record(nc, old, 0, n);
        let city = &sim.cities.cities[nc];
        assert_eq!(
            (
                sim.ai.ai[0].city_ai[nc].near_border,
                city.no_muster,
                city.was_founding_capital
            ),
            (marked, marked, marked),
            "0x1000, 0x2000 and 0x8000 under the mask (old marked: {marked})"
        );
    }
}

/// **A founded city's AI record is `City::init`'s too** (item 2106): a
/// reused slot does not keep the dead city's picture, and a new one reads
/// `land` 9 and `filled` 1 before its owner's sweep — Great Lakes' `1/2007`
/// for the 157 frames from 1819 (run58).
#[test]
fn a_new_city_s_ai_record_is_nine_open_one_filled() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 1, 32, 32);
    let rec = sim.ai.ai[1].city_ai[c];
    assert_eq!((rec.land, rec.filled, rec.gatherers), (9, 1, 0));
    let c0 = &sim.cities.cities[c];
    assert_eq!(
        (c0.raid_stamp, c0.reduce_stamp, c0.capture_stamp),
        (0, 0, 0),
        "a founding stamps nothing"
    );
}

/// **An American's first wonder takes one frame of clock** (item 3374,
/// `docs/CITIES.md` §3.2 (a)): `construct_time@0062d5c0`'s first arm, on
/// tribe bonus `0x14`, a leader that holds and has built no wonder, not
/// the Supercollider or the Space Program, and no other player's site of
/// the same wonder unfinished. run999c's Pyramids `1/2031` stood at
/// `construct_hits` 2200 on block 17209 against ours' 1101.
#[test]
fn an_american_first_wonder_is_instant_unless_a_rival_builds_it() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    let wonder = |sim: &mut Sim, k: usize| {
        let mut w = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
        w.ident = Ident::default();
        w.wonder = true;
        w.tree = Some(line[k]);
        sim.add_build_type(w)
    };
    let pyramids = wonder(&mut sim, tech::wonder::PYRAMIDS);
    let collider = wonder(&mut sim, tech::wonder::SUPERCOLLIDER);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let _ = city_at(&mut sim, &t, 1, 56, 56);
    sim.tech[0].power = Some(crate::cities::nations::power::AMERICANS);
    let c = sim.place_building(0, collider, tile_pos(32, 25)).unwrap();
    assert_eq!(
        sim.construct_time_of(c),
        sim.buildings[c].constr_time,
        "never the Supercollider"
    );
    sim.buildings[c].alive = false;
    let p = sim.place_building(0, pyramids, tile_pos(32, 25)).unwrap();
    let full = sim.buildings[p].constr_time;
    assert!(full > 1);
    assert_eq!(sim.construct_time_of(p), 1, "the first wonder");
    sim.tech[0].power = None;
    assert_eq!(sim.construct_time_of(p), full, "not American");
    sim.tech[0].power = Some(crate::cities::nations::power::AMERICANS);
    let r = sim.place_building(1, pyramids, tile_pos(56, 49)).unwrap();
    assert_eq!(sim.construct_time_of(p), full, "a rival's unfinished site");
    finish(&mut sim, r);
    assert_eq!(sim.construct_time_of(p), 1, "a rival's finished one");
    finish(&mut sim, p);
    assert_eq!(sim.construct_time_of(p), full, "one already built");
}

/// **A finished wonder disbands every other site of its type in full**
/// (item 4322, `Build::activate@00623e20` lines 1294–1356, `docs/CITIES.md`
/// §4): run1646's Russian wonder `2/2030` finished on 3037 and the French
/// site of the same type, `1/2027`, went with it, its city's roads
/// replanned from 3037 (`1/2019` first). A site of another type stays.
#[test]
fn a_finished_wonder_disbands_the_rivals_sites_of_its_type() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| {
            tree.add(tech::TypeDef::new(
                &format!("WONDER{i}"),
                tech::Kind::Building {
                    auto: false,
                    wonder: true,
                },
            ))
        })
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    let wonder = |sim: &mut Sim, k: usize| {
        let mut w = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
        w.ident = Ident::default();
        w.wonder = true;
        w.tree = Some(line[k]);
        sim.add_build_type(w)
    };
    let pyramids = wonder(&mut sim, tech::wonder::PYRAMIDS);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let (rc, c1) = city_at(&mut sim, &t, 1, 56, 56);
    let mine = sim.place_building(0, pyramids, tile_pos(32, 25)).unwrap();
    let theirs = sim.place_building(1, pyramids, tile_pos(56, 49)).unwrap();
    let other = sim.place_building(1, t.barracks, tile_pos(49, 56)).unwrap();
    assert_eq!(sim.buildings[theirs].city, Some(c1));
    sim.do_construct(theirs, 100);
    sim.buildings[theirs].helpers = 0;
    sim.buildings[rc].regen_roads = false;
    let price = sim.building_price(1, pyramids);
    let before = sim.economy.ledgers[1].bucket;
    finish(&mut sim, mine);
    assert!(
        !sim.buildings[theirs].alive,
        "the rival's site of the type goes"
    );
    assert!(sim.buildings[other].alive, "a site of another type stays");
    assert!(sim.buildings[mine].alive && sim.buildings[mine].active);
    assert!(
        sim.buildings[rc].regen_roads,
        "the loser's city replans, by `remove_from_city`"
    );
    let after = sim.building_price(1, pyramids);
    for g in 0..after.len() {
        assert_eq!(
            sim.economy.ledgers[1].bucket[g] - before[g],
            after[g],
            "good {g}: the whole price back, not the part unbuilt ({:?})",
            price
        );
    }
}

/// **An unfinished wonder site's close raises no `0x4000000`** (item 4540,
/// `Build::close@00628980:315`–`369`, `docs/VISION.md` §2): the close's
/// wonder arm — `close_wonder`, the unit-stats bit, the Colossus's pop cap —
/// is gated on `BuildData::wonder >= 0`, the slot only `Build::activate`'s
/// `Wonders::init_wonder` gives. run1742's 5408: who=2's wonder `2/2030`
/// finishes, who=1's site of the type closes with it, and theirs' who=1
/// `leader_flags` byte 3 reads `0a` (the wall bit) on 5409, not `0e`. A
/// finished wonder's close still raises it.
#[test]
fn an_unfinished_wonder_site_s_close_raises_no_unit_stats_bit() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| {
            tree.add(tech::TypeDef::new(
                &format!("WONDER{i}"),
                tech::Kind::Building {
                    auto: false,
                    wonder: true,
                },
            ))
        })
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    let mut w = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    w.ident = Ident::default();
    w.wonder = true;
    w.tree = Some(line[tech::wonder::PYRAMIDS]);
    let pyramids = sim.add_build_type(w);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let _ = city_at(&mut sim, &t, 1, 56, 56);
    let mine = sim.place_building(0, pyramids, tile_pos(32, 25)).unwrap();
    let theirs = sim.place_building(1, pyramids, tile_pos(56, 49)).unwrap();
    sim.roster.unit_stats_dirty[0] = false;
    sim.roster.unit_stats_dirty[1] = false;
    sim.cities.wall_stats_dirty[1] = false;
    finish(&mut sim, mine);
    assert!(!sim.buildings[theirs].alive, "the rival's site goes");
    assert!(
        sim.roster.unit_stats_dirty[0],
        "the finished wonder's activation"
    );
    assert!(
        !sim.roster.unit_stats_dirty[1],
        "the unfinished site's close holds no slot"
    );
    assert!(
        sim.cities.wall_stats_dirty[1],
        "the close's wall bit stands"
    );
    sim.roster.unit_stats_dirty[0] = false;
    sim.close_building(mine, false);
    assert!(sim.roster.unit_stats_dirty[0], "a finished wonder's close");
}

/// **The fourth Civic epoch recomputes `att` on the gain** (item 4990,
/// `docs/RECGAME.md` §19.3): `Leader::gain_tech@006dcb60:427`–`:436` runs
/// `calc_attrition` at once when the gained type is a Civic epoch and the
/// Civic word then reads `CTW_WONDER_MIN_CIVICS` (4), in every game. A
/// Colosseum activated after the frame's fold therefore shows on the gain's
/// frame: run1953's who=1 finishes its Colosseum and its fourth Civic epoch
/// on 3971, and theirs' `att` reads 3 there against this crate's 2 a frame
/// late. The first three Civic gains leave the stale value for the fold.
#[test]
fn the_fourth_civic_epoch_recomputes_att_on_the_gain() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| {
            tree.add(tech::TypeDef::new(
                &format!("WONDER{i}"),
                tech::Kind::Building {
                    auto: false,
                    wonder: true,
                },
            ))
        })
        .collect();
    tree.roles.wonder_line = line.clone();
    let mut civic = Vec::new();
    for level in 0..5u8 {
        let mut d = tech::TypeDef::epoch(&format!("Civic {level}"), tech::Line::Civic, level);
        if let Some(&before) = civic.last() {
            d = d.needs(0, before);
        }
        civic.push(tree.add(d));
    }
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    let mut w = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    w.ident = Ident::default();
    w.wonder = true;
    w.tree = Some(line[tech::wonder::COLOSSEUM]);
    let colosseum = sim.add_build_type(w);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.calc_attrition(0);
    assert_eq!(sim.territory.players[0].strength, 0, "no step, no arm");
    let c = sim.place_building(0, colosseum, tile_pos(32, 25)).unwrap();
    finish(&mut sim, c);
    assert_eq!(
        sim.territory.players[0].strength, 0,
        "the activation leaves `att` for the fold"
    );
    let civ = tech::Line::Civic.index();
    for (level, &e) in civic.iter().enumerate().take(3) {
        let _ = sim.gain_tech(0, e);
        assert_eq!(sim.tech[0].epoch[civ], level as i32 + 1);
        assert_eq!(
            sim.territory.players[0].strength,
            0,
            "Civic {} is not the arm's level",
            level + 1
        );
    }
    let _ = sim.gain_tech(0, civic[3]);
    assert_eq!(sim.tech[0].epoch[civ], 4);
    assert_eq!(
        sim.territory.players[0].strength, 1,
        "Civic 4: the Colosseum's arm over a base of 0, floored to 1, on the gain"
    );
    sim.territory.players[0].strength = 0;
    let _ = sim.gain_tech(0, civic[4]);
    assert_eq!(
        sim.territory.players[0].strength, 0,
        "Civic 5 is past the arm's level"
    );
}

/// **The Civic-4 arm counts the attrition steps held at `:427`, not the
/// cascade's** (item 4990, `docs/RECGAME.md` §19.3): the Russians' free
/// attrition techs (`gain_tech@006dcb60`, `6df58b`–`6df62c`) gain
/// Patriotism from Divine Right *after* the arm, so the arm's
/// `calc_attrition` asks `has_preq(ATTRITION3)` with Patriotism unheld.
/// run1961's packet: who=2's arm on Divine Right counts two steps, `att` 4,
/// where the cascade's end holds three (ours 8 before this, on run1735's
/// 2786). The free tech still arrives on the gain.
#[test]
fn the_civic_four_arm_counts_the_steps_before_the_free_attrition_techs() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let mut civic = Vec::new();
    for level in 0..5u8 {
        let mut d = tech::TypeDef::epoch(&format!("Civic {level}"), tech::Line::Civic, level);
        if let Some(&before) = civic.last() {
            d = d.needs(0, before);
        }
        civic.push(tree.add(d));
    }
    // ALLEGIANCE, OATH_OF_FEALTY, PATRIOTISM (needs the fourth Civic, as
    // Patriotism needs Divine Right) and NATIONALISM.
    let steps: Vec<tech::TypeId> = [0, 1, 3, 4]
        .iter()
        .enumerate()
        .map(|(k, &c)| tree.add(tech::TypeDef::plain(&format!("ATT{k}"), 0).needs(0, civic[c])))
        .collect();
    tree.roles.attrition_preq = [
        Some(steps[0]),
        Some(steps[1]),
        Some(steps[2]),
        Some(steps[3]),
    ];
    tree.free_rules.push(tech::FreeRule {
        gate: tech::Gate::Power(13),
        enabled: 1,
        candidates: steps.clone(),
        shape: tech::Shape::PreqMatch,
    });
    sim.set_tech_tree(tree);
    sim.tech[0].power = Some(13);
    sim.tech[0].has_city = true;
    for &e in civic.iter().take(3) {
        let _ = sim.gain_tech(0, e);
    }
    assert!(sim.tech[0].tech[steps[0]] && sim.tech[0].tech[steps[1]]);
    assert!(!sim.tech[0].tech[steps[2]]);
    sim.territory.players[0].strength = 0;
    let _ = sim.gain_tech(0, civic[3]);
    assert!(
        sim.tech[0].tech[steps[2]],
        "the fourth Civic hands Patriotism over"
    );
    let improved = sim.tables.tuning.attrition_improved;
    assert_eq!(
        sim.territory.players[0].strength, improved[1],
        "two steps at the arm: Patriotism arrives after it"
    );
    sim.calc_attrition(0);
    assert_eq!(
        sim.territory.players[0].strength, improved[2],
        "the fold counts three"
    );
}

/// **Tikal's temple bonus is `has_wonder(0x214)`'s** (item 2106): a held,
/// finished Tikal multiplies a templed city's `TEMPLE_UPGRADE_HP` by
/// `TIKAL_TEMPLE_HP` (Great Sahara's six templed cities, `myhits` 16250 →
/// 21125 in the original from the frame `1/2048` finished). `Nation::tikal`
/// had no writer, so the bonus never applied.
#[test]
fn a_held_tikal_raises_a_templed_city_s_hit_points() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    let mut tikal = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    tikal.ident = Ident::default();
    tikal.tree = Some(line[tech::wonder::TIKAL]);
    let tikal = sim.add_build_type(tikal);
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let tp = sim.place_building(0, t.temple, tile_pos(25, 32)).unwrap();
    finish(&mut sim, tp);
    sim.update_hits(b);
    let without = sim.buildings[b].hits;
    let w = sim.place_building(0, tikal, tile_pos(32, 25)).unwrap();
    finish(&mut sim, w);
    assert_ne!(
        sim.wonders_held(0) & (1 << tech::wonder::TIKAL),
        0,
        "the finished Tikal is held"
    );
    sim.update_hits(b);
    let tu = &sim.tables.tuning;
    let bonus = tu.temple_upgrade_hp[0];
    let k = ((tu.tikal_temple_hp + 100) * bonus + 99) / 100;
    assert_eq!(without, (bonus + 100) * 1200 / 100, "the Temple's level 1");
    assert_eq!(sim.buildings[b].hits, (k + 100) * 1200 / 100, "and Tikal's");
}

/// **The Porcelain Tower's rare pass** (item 4159r12a, `docs/ECONOMY.md`,
/// "The Porcelain Tower's pass"): `Leader::calc_gather@006ceee0:82`–`107`
/// sets `rare_owned`'s bit for every live, seen, available good whose cell
/// the holder owns, with nobody standing on it. Before the Tower is
/// finished the same goods claim nothing; a good outside the territory and
/// a dead one never do.
#[test]
fn a_held_porcelain_tower_claims_every_rare_in_its_territory() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    let mut tower = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    tower.ident = Ident::default();
    tower.tree = Some(line[tech::wonder::PORCELAIN_TOWER]);
    let tower = sim.add_build_type(tower);
    city_at(&mut sim, &t, 0, 20, 20);
    city_at(&mut sim, &t, 1, 50, 50);
    let good = |sim: &mut Sim, tx: i32, ty: i32, kind: usize, alive: bool| {
        sim.world.add_good(world::Good {
            pos: tile_pos(tx, ty),
            ty: kind,
            alive,
        })
    };
    // Two rares inside the holder's ground, one on the other player's, one
    // dead.
    let (inside, other, outside, dead) = (10, 13, 9, 11);
    good(&mut sim, 24, 20, inside, true);
    good(&mut sim, 16, 20, other, true);
    good(&mut sim, 54, 50, outside, true);
    good(&mut sim, 20, 24, dead, false);
    let owner = |sim: &Sim, tx, ty| sim.world.owner(tile_pos(tx, ty).cell()).player();
    assert_eq!(owner(&sim, 24, 20), Some(0), "the holder's ground");
    assert_eq!(owner(&sim, 16, 20), Some(0));
    assert_eq!(owner(&sim, 54, 50), Some(1), "the other player's");
    let bit = |ty: usize| 1u64 << (ty - economy::BASE_RARE);
    assert_eq!(sim.gather_rares(0).1, 0, "no Tower, no claim");
    let w = sim.place_building(0, tower, tile_pos(20, 13)).unwrap();
    assert_eq!(
        sim.gather_rares(0).1,
        0,
        "an unfinished Tower claims nothing"
    );
    finish(&mut sim, w);
    assert_ne!(
        sim.wonders_held(0) & (1 << tech::wonder::PORCELAIN_TOWER),
        0,
        "the finished Tower is held"
    );
    assert_eq!(
        sim.gather_rares(0).1,
        bit(inside) | bit(other),
        "every live rare on the holder's ground, and nothing else"
    );
    assert_eq!(sim.gather_rares(1).1, 0, "another leader's walk");
    assert!(
        sim.economy.holdings[0]
            .rares_collected
            .iter()
            .all(|&n| n == 0),
        "the pass sets bits and collects nothing"
    );
}

/// **`gain_tech` feeds the player's wonder set** (item 3194): the blocks
/// at the end of `Leader::gain_tech@006dcb60` ask `has_wonder` live.
#[test]
fn gain_tech_feeds_the_players_held_wonders() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    let other = tree.add(tech::TypeDef::building("OTHER"));
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    let mut tikal = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    tikal.ident = Ident::default();
    tikal.tree = Some(line[tech::wonder::TIKAL]);
    let tikal = sim.add_build_type(tikal);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.gain_tech(0, other);
    assert!(sim.tech[0].wonders.is_empty());
    let w = sim.place_building(0, tikal, tile_pos(32, 25)).unwrap();
    finish(&mut sim, w);
    sim.gain_tech(0, other);
    assert_eq!(sim.tech[0].wonders, vec![line[tech::wonder::TIKAL]]);
}

/// **The Colossus adds `COLOSSUS_POP_CAP` to its owner's cap** (item 3326,
/// `docs/AI.md` §266): `calc_pop_cap@006dc490`'s last term asks
/// `has_wonder(0x20f)`, and `Build::activate:1795` and `Build::close:328`
/// recompute the cap for a Colossus. run961d's Greeks are at 160, not 110.
#[test]
fn a_finished_colossus_raises_its_owner_s_pop_cap_and_its_loss_lowers_it() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let mut col = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    col.ident = Ident::default();
    col.tree = Some(line[tech::wonder::COLOSSUS]);
    let col = sim.add_build_type(col);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    for m in &mut sim.roster.muster {
        m.military_level = 3;
    }
    for w in 0..2 {
        sim.recompute_pop_cap(w);
    }
    assert_eq!(
        (sim.roster.muster[0].cap, sim.roster.muster[1].cap),
        (100, 100)
    );
    let w = sim.place_building(0, col, tile_pos(32, 25)).unwrap();
    finish(&mut sim, w);
    assert_eq!(
        (sim.roster.muster[0].cap, sim.roster.muster[1].cap),
        (100 + sim.tables.tuning.colossus_pop_cap, 100),
        "the owner's alone, on activation"
    );
    sim.close_building(w, false);
    assert_eq!(sim.roster.muster[0].cap, 100, "and gone with the wonder");
}

/// **A held Space Program halves an aircraft's time** (item 2526,
/// `docs/AI.md` §226): `train_time@006508c0:316`–`340`'s unit wonders'
/// arm, by the type's domain (`+0x218`) — `SPACE_AIR_SPEED` 100 % on an
/// aircraft, and nothing on a land unit or a ship. The peace pair's who=1
/// finishes `1/2042` on 5036 and its three air trainers finish that frame.
#[test]
fn a_held_space_program_halves_an_aircraft_s_time() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let mut sp = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    sp.ident = Ident::default();
    sp.tree = Some(line[tech::wonder::SPACE_PROGRAM]);
    let sp = sim.add_build_type(sp);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.init_build(0, t.barracks, tile_pos(40, 32), false);
    finish(&mut sim, b);
    let times = crate::cities::production::Times {
        job_time: 225,
        research_premium_time: 2,
        job_extra_time: 10,
    };
    let c = [0; crate::economy::RESOURCES];
    let mut base = Vec::new();
    for domain in [
        crate::territory::attrition::Domain::Air,
        crate::territory::attrition::Domain::Land,
        crate::territory::attrition::Domain::Sea,
    ] {
        let mut ut = UnitType {
            hits: 40,
            times,
            ..UnitType::default()
        };
        ut.combat.domain = domain;
        let ty = sim.add_unit_type(ut);
        sim.roster.muster[0].researched[ty] = true;
        sim.buildings[b]
            .queue
            .items
            .push(crate::cities::production::Item::queued(ty, &c));
        base.push(sim.queue_target(b, base.len()));
    }
    assert!(base[0] > 1, "a time to halve");
    let w = sim.place_building(0, sp, tile_pos(32, 25)).unwrap();
    finish(&mut sim, w);
    assert_ne!(
        sim.wonders_held(0) & (1 << tech::wonder::SPACE_PROGRAM),
        0,
        "the finished Space Program is held"
    );
    assert_eq!(sim.tables.tuning.space_air_speed, 100);
    assert_eq!(
        sim.queue_target(b, 0),
        base[0] * 100 / (sim.tables.tuning.space_air_speed + 100),
        "an aircraft takes half"
    );
    assert_eq!(
        sim.queue_target(b, 1),
        base[1],
        "a land unit keeps its time"
    );
    assert_eq!(sim.queue_target(b, 2), base[2], "a ship keeps its time");
}

/// **A held Kremlin trains a Spy in five frames** (item 3527, `docs/AI.md`
/// §304): `train_time@006508c0:344`–`354` returns `ACCEL_TRAIN × 5 − 1` from
/// the whole function for a type of the Spy line (`is(0x3a, 1)`) whose
/// leader holds the Kremlin (`has_wonder(0x21a)`). The Russian pair's
/// Redoubt `1/2034` reads 499 on 5651 and its Spy `1/261` is born on 5652.
/// Another unit keeps its time, and so does the Spy before the Kremlin
/// stands.
#[test]
fn a_held_kremlin_trains_a_spy_in_five_frames() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    // The tree reaches the Spy's `TypeIndex`, `0x3a`.
    while tree.types.len() <= 0x3a {
        tree.add(tech::TypeDef::building("PAD"));
    }
    sim.set_tech_tree(tree);
    let mut kr = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    kr.ident = Ident::default();
    kr.tree = Some(line[tech::wonder::KREMLIN]);
    let kr = sim.add_build_type(kr);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.init_build(0, t.barracks, tile_pos(40, 32), false);
    finish(&mut sim, b);
    let times = crate::cities::production::Times {
        job_time: 120,
        research_premium_time: 2,
        job_extra_time: 10,
    };
    let c = [0; crate::economy::RESOURCES];
    let mut base = Vec::new();
    for tree in [Some(0x3a), None] {
        let ty = sim.add_unit_type(UnitType {
            hits: 90,
            times,
            tree,
            ..UnitType::default()
        });
        sim.roster.muster[0].researched[ty] = true;
        sim.buildings[b]
            .queue
            .items
            .push(crate::cities::production::Item::queued(ty, &c));
        base.push(sim.queue_target(b, base.len()));
    }
    assert!(base[0] > 499, "a Spy takes its time: {}", base[0]);
    let w = sim.place_building(0, kr, tile_pos(32, 25)).unwrap();
    finish(&mut sim, w);
    assert_ne!(
        sim.wonders_held(0) & (1 << tech::wonder::KREMLIN),
        0,
        "the finished Kremlin is held"
    );
    assert_eq!(sim.tables.tuning.accel_train, 100);
    assert_eq!(sim.queue_target(b, 0), 499, "the Spy: ACCEL_TRAIN × 5 − 1");
    assert_eq!(
        sim.queue_target(b, 1),
        base[1],
        "another unit keeps its time"
    );
}

/// **Artificial Intelligence trains every unit in five frames** (item 5187,
/// `docs/RECGAME.md` §71): `train_time@006508c0:344`–`349`'s second arm,
/// `has_preq(INSTANT_UNIT_BONUS)`, returns `ACCEL_TRAIN × 5 − 1` from the
/// whole function for any trained unit, not the Spy alone. run2347's who=7
/// takes Artificial Intelligence on 7232 and its four queued heads (1900,
/// 5500, 19200, 19700) all finish on that tick. Before the bonus a unit keeps
/// its time, and a research job (the availability bit clear) keeps it after.
#[test]
fn artificial_intelligence_trains_every_unit_in_five_frames() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let ai = tree.add(tech::TypeDef::new(
        "Artificial Intelligence",
        tech::Kind::Final,
    ));
    tree.roles.instant_unit_preqs = Some([tech::Preq::Of(ai), tech::Preq::None, tech::Preq::None]);
    sim.set_tech_tree(tree);
    for p in &mut sim.tech {
        p.tech.resize(ai + 1, false);
    }
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.init_build(0, t.barracks, tile_pos(40, 32), false);
    finish(&mut sim, b);
    let times = crate::cities::production::Times {
        job_time: 120,
        research_premium_time: 2,
        job_extra_time: 10,
    };
    let c = [0; crate::economy::RESOURCES];
    let mut base = Vec::new();
    for researched in [true, true, false] {
        let ty = sim.add_unit_type(UnitType {
            hits: 90,
            times,
            ..UnitType::default()
        });
        sim.roster.muster[0].researched[ty] = researched;
        sim.buildings[b]
            .queue
            .items
            .push(crate::cities::production::Item::queued(ty, &c));
        base.push(sim.queue_target(b, base.len()));
    }
    assert!(
        base[..2].iter().all(|&x| x > 499),
        "every trained unit takes its time: {base:?}"
    );
    sim.tech[0].tech[ai] = true;
    assert!(
        sim.instant_units_held(0),
        "Artificial Intelligence is the bonus"
    );
    assert!(
        !sim.instant_units_held(1),
        "and another seat does not hold it"
    );
    assert_eq!(sim.tables.tuning.accel_train, 100);
    assert_eq!(
        sim.queue_target(b, 0),
        499,
        "a trained unit: ACCEL_TRAIN × 5 − 1"
    );
    assert_eq!(sim.queue_target(b, 1), 499, "and any other");
    assert_eq!(
        sim.queue_target(b, 2),
        base[2],
        "a research job keeps its time"
    );
}

/// **A held Supercollider prices the space race as its own site** (item
/// 5168, `docs/RECGAME.md` §55): `get_cost`'s race arm asks
/// `LeaderData::has_unbuilt_wonder@006da470`, which answers `has_wonder(t)`
/// before it looks for an unbuilt site, so a standing Supercollider or Space
/// Program adds one held wonder to a race wonder's count, and an ally's adds
/// the team's step. run2342's packet on 6404: who=5 holds the Supercollider
/// it repairs, and `get_cost(0x21d)` answers 2720, a count of 8 (held 2, team
/// 2, own race); a site-only test reads 6 and 2240.
#[test]
fn a_held_supercollider_prices_the_space_race_as_its_own_site() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let wonder = |sim: &mut Sim, k: usize| {
        let mut w = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
        w.ident = Ident::default();
        w.wonder = true;
        w.tree = Some(line[k]);
        w.price = crate::economy::cost::Price {
            kind: crate::economy::cost::Kind::Building,
            ..crate::economy::cost::Price::free()
                .with_base(economy::Resource::Food, 80)
                .with_base(economy::Resource::Wealth, 80)
                .with_support(economy::Resource::Food, 48)
                .with_support(economy::Resource::Wealth, 48)
        };
        sim.add_build_type(w)
    };
    let collider = wonder(&mut sim, tech::wonder::SUPERCOLLIDER);
    let space = wonder(&mut sim, tech::wonder::SPACE_PROGRAM);
    let taj = wonder(&mut sim, tech::wonder::TAJ_MAHAL);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let _ = city_at(&mut sim, &t, 1, 56, 56);
    let quiet = sim.building_price(0, space);
    assert_eq!(quiet, sim.building_price(0, taj), "nothing held");
    let c = sim.init_build(0, collider, tile_pos(32, 25), false);
    finish(&mut sim, c);
    assert_ne!(sim.wonders_held(0) & (1 << tech::wonder::SUPERCOLLIDER), 0);
    let off_race = sim.building_price(0, taj);
    let race = sim.building_price(0, space);
    assert!(
        race[economy::Resource::Food as usize] > off_race[economy::Resource::Food as usize],
        "a held Supercollider is the race's own site: {race:?} against {off_race:?}"
    );
    assert_eq!(
        sim.building_price(0, collider),
        race,
        "the Supercollider prices the same way"
    );
    sim.make_allies(0, 1);
    let ally_off = sim.building_price(1, taj);
    let ally_race = sim.building_price(1, space);
    assert!(
        ally_race[economy::Resource::Food as usize] > ally_off[economy::Resource::Food as usize],
        "an ally's held Supercollider is the team's step: {ally_race:?} against {ally_off:?}"
    );
}

/// **A held Supercollider finishes a research job on its next tick**
/// (item 2259, `docs/AI.md` §216): `train_time@006508c0`'s tech block sets
/// the time to zero under `has_wonder(0x21d)`, so the floor answers one and
/// `do_queue`'s `done` test passes at any counter. run838's 4671: who=1's
/// Supercollider completes and its Senate's Monarchy, at 28900 of 42000,
/// finishes the same frame.
#[test]
fn a_held_supercollider_finishes_a_research_job_on_its_next_tick() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    let senate_t = tree.add(tech::TypeDef::building("Senate"));
    let monarchy = tree.add(tech::TypeDef::gov("Monarchy", 0, 0).at(senate_t));
    tree.types[monarchy].job_time = 700;
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.senate].tree = Some(senate_t);
    let mut sc = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    sc.ident = Ident::default();
    sc.tree = Some(line[tech::wonder::SUPERCOLLIDER]);
    let sc = sim.add_build_type(sc);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let senate = sim.init_build(0, t.senate, tile_pos(36, 32), false);
    finish(&mut sim, senate);
    let long = sim.tech_time(0, monarchy);
    assert!(long > 100 * 10, "a government takes its time: {long}");
    assert_eq!(sim.queue_tech(senate, monarchy), Ok(0));
    for _ in 0..10 {
        sim.tick();
    }
    assert!(!sim.tech[0].tech[monarchy], "ten frames are not enough");
    let w = sim.place_building(0, sc, tile_pos(32, 25)).unwrap();
    finish(&mut sim, w);
    assert_ne!(
        sim.wonders_held(0) & (1 << tech::wonder::SUPERCOLLIDER),
        0,
        "the finished Supercollider is held"
    );
    assert_eq!(
        sim.tech_time(0, monarchy),
        crate::cities::production::MIN_TIME
    );
    sim.tick();
    assert!(
        sim.tech[0].tech[monarchy],
        "the job finishes on the next tick"
    );
}

/// `TypeData::get_cost@00664090`'s domain arm (item 3514, `docs/AI.md`
/// §301): Angkor Wat takes `ANGKOR_SHIPS` off a sea unit; Aluminium then the
/// Space Program take `ALUMINUM_AIR_COST` and `SPACE_AIR_COST` off an air
/// unit, each truncating; a land unit takes neither. The Aztecs' ICBM on
/// run1147b's 4383 is 750 knowledge halved to 375 by the Space Program.
///
/// Made to fail once with the Space Program's step removed.
#[test]
fn the_space_program_halves_an_aircraft_and_angkor_wat_takes_a_quarter_off_a_ship() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let wonder = |sim: &mut Sim, k: usize| {
        let mut w = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
        w.ident = Ident::default();
        w.wonder = true;
        w.tree = Some(line[k]);
        sim.add_build_type(w)
    };
    let space = wonder(&mut sim, tech::wonder::SPACE_PROGRAM);
    let angkor = wonder(&mut sim, tech::wonder::ANGKOR_WAT);
    let kn = economy::Resource::Knowledge;
    let unit_in = |sim: &mut Sim, domain: crate::territory::attrition::Domain| {
        let mut u = citizen_type(t.village);
        u.price = crate::economy::cost::Price {
            class: crate::economy::cost::RampClass::Military,
            pop: 1,
            ..crate::economy::cost::Price::free().with_base(kn, 75)
        };
        u.combat.domain = domain;
        sim.add_unit_type(u)
    };
    let air = unit_in(&mut sim, crate::territory::attrition::Domain::Air);
    let sea = unit_in(&mut sim, crate::territory::attrition::Domain::Sea);
    let land = unit_in(&mut sim, crate::territory::attrition::Domain::Land);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    assert_eq!(sim.domain_cost_discounts(0, air), [0, 0], "nothing held");
    assert_eq!(sim.price_of(0, air)[kn.index()], 750);
    let w = sim.place_building(0, space, tile_pos(32, 25)).unwrap();
    finish(&mut sim, w);
    assert_eq!(sim.domain_cost_discounts(0, air), [0, 50]);
    assert_eq!(sim.price_of(0, air)[kn.index()], 375, "750 halved");
    assert_eq!(sim.domain_cost_discounts(0, sea), [0, 0], "not a ship's");
    sim.economy.ledgers[0].rare |= 1 << (economy::ALUMINUM - economy::BASE_RARE);
    assert_eq!(sim.domain_cost_discounts(0, air), [15, 50]);
    // `(100 − 15) × 750 / 100 = 637`, then `50 × 637 / 100 = 318`.
    assert_eq!(sim.price_of(0, air)[kn.index()], 318);
    // The same standing wonder, retyped: `wonders_held` reads its type.
    sim.buildings[w].ty = Some(angkor);
    assert_eq!(
        sim.domain_cost_discounts(0, air),
        [15, 0],
        "the Space Program gone"
    );
    assert_eq!(sim.domain_cost_discounts(0, sea), [25, 0]);
    assert_eq!(sim.price_of(0, sea)[kn.index()], 562, "750 less a quarter");
    assert_eq!(
        sim.domain_cost_discounts(0, land),
        [0, 0],
        "land takes neither"
    );
}

/// `TypeData::get_cost@00664090`'s trainer arm (`:313`–`319`, item 4857,
/// `docs/RECGAME.md` §13.5): Angkor Wat takes `ANGKOR_SHIPS` off a unit
/// trained at the Barracks, the Stable or the Auto Plant — by equality,
/// so the Siege Factory's (`0x1ae`) takes nothing — and `TERRA_COTTA_COST`
/// stands with no wonder test, 0 % as shipped. Iroquois `2/2003`'s
/// Flamethrower on run1797's 5758 is the case: 80 food carried into the
/// ramp as 60 on run1859's packet.
///
/// Made to fail once with the Angkor test removed (`tools/mutate.py`).
#[test]
fn angkor_wat_takes_a_quarter_off_a_barracks_stable_or_auto_plant_unit() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| tree.add(tech::TypeDef::building(&format!("WONDER{i}"))))
        .collect();
    while tree.types.len() < 0x1ab {
        tree.add(tech::TypeDef::building("pad"));
    }
    let trainers: Vec<tech::TypeId> = ["BARRACKS", "STABLE", "AUTOPLANT", "SIEGEFACTORY"]
        .iter()
        .map(|n| tree.add(tech::TypeDef::building(n)))
        .collect();
    assert_eq!(trainers, [0x1ab, 0x1ac, 0x1ad, 0x1ae]);
    let lines: Vec<tech::TypeId> = trainers
        .iter()
        .map(|&w| tree.add(tech::TypeDef::unit("u", tech::UnitTraits::default()).at(w)))
        .collect();
    tree.roles.wonder_line = line.clone();
    sim.set_tech_tree(tree);
    let mut w = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
    w.ident = Ident::default();
    w.wonder = true;
    w.tree = Some(line[tech::wonder::ANGKOR_WAT]);
    let angkor = sim.add_build_type(w);
    let food = economy::Resource::Food;
    let tys: Vec<usize> = lines
        .iter()
        .map(|&l| {
            let mut u = citizen_type(t.village);
            u.tree = Some(l);
            u.price = crate::economy::cost::Price {
                class: crate::economy::cost::RampClass::Military,
                pop: 1,
                ..crate::economy::cost::Price::free().with_base(food, 8)
            };
            sim.add_unit_type(u)
        })
        .collect();
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let arms = |sim: &Sim| -> Vec<[i32; 2]> {
        tys.iter()
            .map(|&ty| sim.trainer_wonder_discounts(0, ty))
            .collect()
    };
    assert_eq!(arms(&sim), [[0, 0]; 4], "no Angkor held");
    let b = sim.place_building(0, angkor, tile_pos(32, 25)).unwrap();
    finish(&mut sim, b);
    assert_eq!(
        arms(&sim),
        [[0, 25], [0, 25], [0, 25], [0, 0]],
        "the Barracks, Stable and Auto Plant, not the Siege Factory"
    );
    assert_eq!(
        sim.trainer_wonder_discounts(1, tys[0]),
        [0, 0],
        "who=1 holds none"
    );
    for &l in &lines {
        sim.tech[0].tech[l] = true;
    }
    let paid: Vec<i32> = tys
        .iter()
        .map(|&ty| sim.price_of(0, ty)[food.index()])
        .collect();
    assert_eq!(paid, [60, 60, 60, 80], "80 less a quarter, the train arm");
}

/// **An American leader's Bomber line counts one fewer per Airbase**
/// (`LeaderData::get_support_count@006da110:40`–`:55`, item 4902,
/// `docs/COSTS.md` "The ramp"): a type of the Bomber's lineage
/// (`is(0x130, 0)`) takes `AMERICANS_FREE_BOMBER` off its by-type count for
/// each Airbase, floored at 0, and only for an American. run1164's who=1
/// queues a Bomber at each of three Airbases for 100, 105 and 110 wealth
/// and oil; counting all three, this crate charged 115, 120 and 125.
///
/// Made to fail once with the subtraction removed (`tools/mutate.py`).
#[test]
fn an_american_bomber_counts_one_fewer_per_airbase() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    while tree.types.len() < 0x130 {
        tree.add(tech::TypeDef::building("pad"));
    }
    let bomber_t = tree.add(tech::TypeDef::unit("BOMBER", tech::UnitTraits::default()));
    let strategic_t = tree.add(tech::TypeDef::unit(
        "STRATEGIC",
        tech::UnitTraits::default(),
    ));
    tree.types[strategic_t].from = Some(bomber_t);
    let fighter_t = tree.add(tech::TypeDef::unit("FIGHTER", tech::UnitTraits::default()));
    while tree.types.len() < 0x1bf {
        tree.add(tech::TypeDef::building("pad"));
    }
    let airbase_t = tree.add(tech::TypeDef::building("AIRBASE"));
    assert_eq!(
        (bomber_t, strategic_t, airbase_t),
        (0x130, 0x131, crate::ids::ty::AIRBASE)
    );
    sim.set_tech_tree(tree);
    let mut a = bt(Ident::Barracks, None, "ean", 4, 4, 420, 1200, 0);
    a.ident = Ident::default();
    a.tree = Some(airbase_t);
    let airbase = sim.add_build_type(a);
    let (wealth, oil) = (economy::Resource::Wealth, economy::Resource::Oil);
    let unit = |sim: &mut Sim, tree: tech::TypeId| {
        let mut u = citizen_type(t.village);
        u.tree = Some(tree);
        u.price = crate::economy::cost::Price {
            class: crate::economy::cost::RampClass::Military,
            pop: 1,
            ..crate::economy::cost::Price::free()
                .with_base(wealth, 11)
                .with_base(oil, 11)
                .with_support(wealth, 5)
                .with_support(oil, 5)
        };
        sim.add_unit_type(u)
    };
    let tys = [
        unit(&mut sim, bomber_t),
        unit(&mut sim, strategic_t),
        unit(&mut sim, fighter_t),
    ];
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    for &l in &[bomber_t, strategic_t, fighter_t] {
        sim.tech[0].tech[l] = true;
    }
    for &ty in &tys {
        sim.roster.muster[0].queued_by_type[ty] = 3;
    }
    let paid = |sim: &Sim| -> Vec<i32> {
        tys.iter()
            .map(|&ty| sim.price_of(0, ty)[wealth.index()])
            .collect()
    };
    // 110 and three counted at 5 each; no Airbase, so nothing comes off.
    sim.tech[0].power = Some(crate::cities::nations::power::AMERICANS);
    assert_eq!(paid(&sim), [125, 125, 125], "no Airbase stands");
    for x in [25, 40] {
        let b = sim.place_building(0, airbase, tile_pos(x, 25)).unwrap();
        finish(&mut sim, b);
    }
    assert_eq!(sim.american_free_bombers(0, tys[0]), Some(2));
    assert_eq!(sim.american_free_bombers(0, tys[2]), None, "not a bomber");
    assert_eq!(
        paid(&sim),
        [115, 115, 125],
        "two Airbases: the Bomber's line counts one, the fighter three"
    );
    sim.roster.muster[0].queued_by_type[tys[0]] = 1;
    assert_eq!(paid(&sim)[0], 110, "floored at 0, never below");
    sim.tech[0].power = None;
    assert_eq!(paid(&sim)[1], 125, "not American");
}

/// **The Modern age hands an American a Bomber at every finished Airbase**
/// (`Leader::gain_tech@006dcb60`, `6dd83b`-`6dd966`, item 5609,
/// `docs/RECGAME.md` §245): the age's own number, tribe bonus `0x14`, each
/// building in number order that is active and `is(0x1bf, 0)`, and
/// `check_population(BOMBER)` before each. The unit stays in its hangar.
/// Run2942's who 2 holds `2/90` in `2/2023` and `2/94` in `2/2029` on
/// 9,308. Not an American, not another age, not a site, not another kind of
/// building, and none past the cap.
#[test]
fn the_modern_age_hands_an_american_a_bomber_at_each_airbase() {
    // (the tribe's bonus, the population cap, the age gained) and the
    // Bombers each of the two finished Airbases then holds.
    let born = |power: Option<usize>, cap: i32, age: usize| -> Vec<usize> {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let mut tree = tech::TechTree::new();
        while tree.types.len() < 0x130 {
            tree.add(tech::TypeDef::building("pad"));
        }
        let bomber_t = tree.add(tech::TypeDef::unit("BOMBER", tech::UnitTraits::default()));
        while tree.types.len() < 0x1bf {
            tree.add(tech::TypeDef::building("pad"));
        }
        let airbase_t = tree.add(tech::TypeDef::building("AIRBASE"));
        let ages: Vec<_> = (0..7u8)
            .map(|i| tree.add(tech::TypeDef::age(&format!("Age {i}"), i)))
            .collect();
        for (i, &a) in ages.iter().enumerate() {
            tree.ages[i] = Some(a);
        }
        sim.set_tech_tree(tree);
        let mut a = bt(Ident::Airbase, None, "ean", 4, 4, 420, 1200, 0);
        a.tree = Some(airbase_t);
        let airbase = sim.add_build_type(a);
        let mut u = citizen_type(t.village);
        u.tree = Some(bomber_t);
        u.price.pop = 1;
        let bomber = sim.add_unit_type(u);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        // A typed building of another line: `is(0x1bf, 0)` refuses it.
        let mut x = bt(Ident::Barracks, None, "ean", 4, 4, 420, 1200, 0);
        x.tree = Some(0);
        let other_kind = sim.add_build_type(x);
        let barracks = sim.place_building(0, other_kind, tile_pos(32, 25)).unwrap();
        finish(&mut sim, barracks);
        let bases = [25, 40].map(|x| {
            let b = sim.place_building(0, airbase, tile_pos(x, 25)).unwrap();
            finish(&mut sim, b);
            b
        });
        let site = sim.place_building(0, airbase, tile_pos(25, 40)).unwrap();
        let _ = city_at(&mut sim, &t, 1, 54, 54);
        let other = sim.place_building(1, airbase, tile_pos(54, 47)).unwrap();
        finish(&mut sim, other);
        sim.tech[1].power = power;
        sim.roster.muster[1].cap = 50;
        sim.tech[0].power = power;
        sim.roster.muster[0].cap = cap;
        sim.roster.muster[0].control = 0;
        let _ = sim.gain_tech(0, ages[age]);
        let all = (0..sim.units.len())
            .filter(|&u| sim.units[u].alive() && sim.units[u].ty == Some(bomber))
            .count();
        let held = bases.map(|b| sim.squads_inside(b) as usize).to_vec();
        assert_eq!(all, held.iter().sum::<usize>(), "every Bomber is in a base");
        assert_eq!(sim.squads_inside(site), 0, "a site is not active");
        assert_eq!(sim.squads_inside(barracks), 0, "not an Airbase");
        assert_eq!(
            sim.squads_inside(other),
            0,
            "another leader's, whose age it is not"
        );
        held
    };
    let us = Some(crate::cities::nations::power::AMERICANS);
    assert_eq!(born(us, 50, 5), [1, 1], "one at each");
    assert_eq!(born(us, 1, 5), [1, 0], "the cap is asked before each");
    assert_eq!(born(us, 0, 5), [0, 0], "no room, no Bomber");
    assert_eq!(born(us, 50, 4), [0, 0], "the Industrial age");
    assert_eq!(born(us, 50, 6), [0, 0], "the Information age");
    assert_eq!(
        born(Some(crate::cities::nations::power::GERMANS), 50, 5),
        [0, 0],
        "not an American"
    );
    assert_eq!(born(None, 50, 5), [0, 0], "no nation");
}

#[test]
fn a_garrisoned_city_is_emptied_rather_than_captured() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let g = spawn(&mut sim, 1, hoplite, tile_pos(32, 32));
    assert_eq!(sim.garrison(g, b), Ok(()));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..4)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(!sim.check_capture(b, hs[3]), "the garrison goes out first");
    assert!(sim.buildings[b].eject_pending);
    sim.tick();
    assert!(sim.units[g].on_map);
    // The tick also ran the city heal — an assimilated city at zero gets a
    // point back every four frames — so a besieger has to hit it again.
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    // The defender stands by the city now and counts: 2 + 1 against 4.
    assert!(sim.check_capture(b, hs[3]));
}

/// **Only what is armed counts in the capture tally** (item 1099,
/// `docs/CITIES.md` §7.2): `Search::valid_filter(…, 8)` passes an armed
/// combat unit and an armed, finished building that is not a city. A
/// temple, a market, a granary and two citizens round a city at zero
/// defend it with nothing, so
/// three hoplites take it against the base of 2; a tower counts its 7.
#[test]
fn unarmed_buildings_and_citizens_do_not_defend_a_city() {
    let setup = |tower: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let _ = city_at(&mut sim, &t, 1, 8, 8);
        for (ty_, tx, ty) in [(t.temple, 25, 32), (t.market, 32, 25), (t.granary, 32, 39)] {
            let x = sim
                .place_building(1, ty_, tile_pos(tx, ty))
                .unwrap_or_else(|e| panic!("a building at ({tx}, {ty}): {e:?}"));
            finish(&mut sim, x);
        }
        if tower {
            let x = sim
                .place_building(1, t.tower, tile_pos(39, 36))
                .unwrap_or_else(|e| panic!("the tower: {e:?}"));
            finish(&mut sim, x);
        }
        let citizen = sim.add_unit_type(citizen_type(t.village));
        for i in 0..2 {
            spawn(&mut sim, 1, citizen, tile_pos(28, 28 + i));
        }
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        let bd = &mut sim.buildings[b];
        bd.damage = bd.hits;
        bd.sync_health();
        sim.frame = 1000;
        let hs: Vec<usize> = (0..3)
            .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
            .collect();
        (sim, b, hs[2])
    };
    let (mut sim, b, h) = setup(false);
    assert!(
        sim.check_capture(b, h),
        "three hoplites against the base of 2: the unarmed buildings and citizens count nothing"
    );
    let (mut sim, b, h) = setup(true);
    assert!(
        !sim.check_capture(b, h),
        "the tower counts 1 + 6, and 2 + 7 holds against 3"
    );
}

/// **`Object::valid_target`'s capture attempt** (`docs/CITIES.md` §7.1's
/// fourth caller, `docs/AI.md` §145, item 1535): asking whether a unit may
/// target a capture-eligible city is itself a `Build::check_capture` with the
/// asker as the captor — and the answer to the question is *no* for a
/// hoplite either way, the city being the capture path's and not the
/// attack's. Three hoplites against the base of 2 take it on the third's
/// question; a decoy's question takes nothing.
#[test]
fn valid_target_on_a_city_at_its_ceiling_is_a_capture_attempt() {
    let setup = |n: i32| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let _ = city_at(&mut sim, &t, 1, 8, 8);
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        let bd = &mut sim.buildings[b];
        bd.damage = bd.hits;
        bd.sync_health();
        sim.frame = 1000;
        let hs: Vec<usize> = (0..n)
            .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
            .collect();
        (sim, b, hs)
    };
    let (mut sim, b, hs) = setup(3);
    assert!(sim.capture_eligible(b));
    let city = Obj::Building(b);
    assert!(
        !sim.valid_target(Obj::Unit(hs[2]), city),
        "a hoplite never targets a city at its ceiling"
    );
    assert!(
        sim.cities.cities.iter().any(|c| c.alive && c.owner == 0),
        "…and its question took the city: three against the base of 2"
    );
    let (mut sim, b, hs) = setup(2);
    assert!(!sim.valid_target(Obj::Unit(hs[1]), Obj::Building(b)));
    assert!(
        !sim.cities.cities.iter().any(|c| c.alive && c.owner == 0),
        "two against 2 holds"
    );
    let (mut sim, b, hs) = setup(3);
    sim.units[hs[2]].decoy = true;
    assert!(!sim.valid_target(Obj::Unit(hs[2]), Obj::Building(b)));
    assert!(
        !sim.cities.cities.iter().any(|c| c.alive && c.owner == 0),
        "a decoy captures nothing"
    );
}

/// **A follower bumped by an enemy takes its captain's city at its
/// ceiling** (item 4856, `docs/COLLISION.md` §6 step 3, `docs/RECGAME.md`
/// §14.4): the enemy ladder's arm C asks the captain's target order
/// `target_exists` and `ObjectData::is_in_range@00648d70`
/// (`resolve_unit_collision@005f9d30:205`–`:212`), the slot and never the
/// health, so a city with `damage` at `hits` is still the target the
/// follower queues first, with its walk and its own attack dropped. Row
/// 88's 4953 (run1846): who=2's Elite Javelineers `2/140` (TI 84), a
/// follower of `2/84`, bumps the Pikemen `1/36` on its way to the
/// Trebuchet `1/61` and attacks `1/2054` (health 0) on 4954 in theirs.
#[test]
fn a_follower_bumped_by_an_enemy_takes_its_captains_city_at_its_ceiling() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    let ty = sim.add_unit_type(UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            max_range: 6,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    });
    let city = Obj::Building(b);
    let cap = spawn(&mut sim, 0, ty, tile_pos(38, 31));
    sim.units[cap].captain = true;
    sim.add_attack_order(cap, city, crate::orders::QueuePos::New, false, false);
    let f = spawn(&mut sim, 0, ty, tile_pos(38, 33));
    sim.units[f].captain = false;
    sim.units[f].o_up = Some(cap);
    let far = spawn(&mut sim, 1, ty, tile_pos(60, 60));
    let bump = spawn(&mut sim, 1, ty, tile_pos(39, 33));
    for u in [cap, f, far, bump] {
        sim.units[u].on_map = true;
    }
    assert!(
        !sim.is_in_range(Obj::Unit(f), city),
        "the health term refuses it"
    );
    assert!(
        sim.is_in_range_struck(Obj::Unit(f), city),
        "the slot keeps it"
    );
    sim.add_attack_order(
        f,
        Obj::Unit(far),
        crate::orders::QueuePos::New,
        false,
        false,
    );
    sim.add_move_order(
        f,
        tile_pos(50, 50),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::First,
        false,
    );
    assert_eq!(sim.units[f].orders.len(), 2);
    sim.units[f].collide_o = sim.units[bump].index;
    sim.units[f].collide_who = 1;
    sim.resolve_unit_collision(f);
    assert_eq!(
        sim.units[f].combat.target,
        Some(city),
        "{:?}",
        sim.units[f].orders
    );
    assert_eq!(sim.units[f].orders.len(), 1, "{:?}", sim.units[f].orders);
    assert_eq!(sim.units[f].collide, 0, "no count");
}

/// **A Raiding follower mirrors its captain's target at its ceiling**
/// (item 5041, `docs/COMBAT.md` §97, `docs/RECGAME.md` §25.1):
/// `Unit::fight@005fd4d0:168`–`:173` asks `get_combat_stance() < 2`, else
/// the eight-argument `ObjectData::is_in_range@006486b0`, whose head tests
/// the slot and never the health. Row 137's Raiding `IRQSPEAR` `1/50` (TI
/// 166) on run2025's 22917 takes its captain `1/49`'s site `2/2033`
/// (`damage` at `construct_hits`) into its own order, `new_ord` 0, and
/// strikes; the health-gated form kept its old target.
#[test]
fn a_raiding_follower_mirrors_its_captain_s_site_at_its_ceiling() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let b = sim.init_build(1, t.barracks, tile_pos(32, 32), false);
    let bd = &mut sim.buildings[b];
    assert!(!bd.active, "a site");
    bd.job_counter = 500;
    bd.construct_hits = 6;
    bd.damage = 6;
    bd.sync_health();
    assert_eq!(sim.buildings[b].health, 0, "at its ceiling");
    let ty = sim.add_unit_type(UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            max_range: 6,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    });
    let city = Obj::Building(b);
    let cap = spawn(&mut sim, 0, ty, tile_pos(38, 31));
    sim.units[cap].captain = true;
    sim.add_attack_order(cap, city, crate::orders::QueuePos::New, false, false);
    let f = spawn(&mut sim, 0, ty, tile_pos(36, 33));
    sim.units[f].captain = false;
    sim.units[f].o_up = Some(cap);
    sim.units[cap].o_down = Some(f);
    let far = spawn(&mut sim, 1, ty, tile_pos(60, 60));
    for u in [cap, f, far] {
        sim.units[u].on_map = true;
    }
    assert!(
        !sim.is_in_range(Obj::Unit(f), city),
        "the health term refuses it"
    );
    assert!(
        sim.is_in_range_struck(Obj::Unit(f), city),
        "the slot keeps it"
    );
    assert!(sim.valid_target(Obj::Unit(f), city));
    sim.add_attack_order(
        f,
        Obj::Unit(far),
        crate::orders::QueuePos::New,
        false,
        false,
    );
    sim.units[f].combat.stance = combat::Stance::Raid;
    sim.units[f].collide_frame = 0;
    sim.do_attack_fight(f, 100);
    let held = sim.units[f].orders.iter().find_map(|o| match o.body {
        crate::orders::Body::Attack(a) => Some((a.target, a.in_range, a.new_ord)),
        _ => None,
    });
    let id = sim.buildings[b].index;
    // Theirs' `1/50` on 22918: `in_range 1`, `new_ord 0`, the site struck.
    assert_eq!(
        held.map(|(t, r, n)| (t.map(|(ox, whom, _)| (ox, whom)), r, n)),
        Some((Some((id, 1)), true, false)),
        "the follower's own order takes the captain's site and strikes: {:?}",
        sim.units[f].orders
    );
}

/// **A packed engine unpacks on a city at its ceiling** (item 2864,
/// `docs/AI.md` §238): `do_attack`'s in-range test is
/// `fight@005fd4d0:482`'s eight-argument `is_in_range@006486b0`, whose
/// head asks the slot and never the health, so a city building with
/// `damage` at `hits` still stands in range and a packed computer siege
/// engine's mandatory attack unpacks there — run883b's packet on the peace
/// pair's MLRS `1/95` against `0/2000`, 4500 of 4806. With the health term
/// the same engine chased a target it already reached.
#[test]
fn a_packed_engine_unpacks_on_a_city_at_its_ceiling() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    sim.cities.nation[0].human = false;
    sim.frame = 1000;
    // An MLRS is a `VEHICLE` and a `WAR_MACHINE`: what keeps a city at its
    // ceiling a valid target under a mandatory attack.
    let engine = sim.add_unit_type(UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 40,
            obj_masks: combat::mask::VEHICLE | combat::mask::WAR_MACHINE,
            max_range: 25,
            packs: true,
            siege: true,
            combat_role: true,
            uber_size: 1,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    });
    let u = spawn(&mut sim, 0, engine, tile_pos(38, 32));
    sim.units[u].combat.packed = true;
    let city = Obj::Building(b);
    assert!(sim.capture_eligible(b));
    assert!(
        !sim.is_in_range(Obj::Unit(u), city),
        "the health term refuses it"
    );
    assert!(
        sim.is_in_range_struck(Obj::Unit(u), city),
        "the slot keeps it"
    );
    sim.add_attack_order(u, city, crate::orders::QueuePos::New, true, false);
    sim.work(u, 15);
    assert_eq!(
        sim.order_type(u),
        crate::orders::index::CAST_SPELL,
        "the unpack heads the queue: {:?}",
        sim.units[u].orders
    );
}

/// **A computer's unit walks to capture a city at its ceiling** (item 3528,
/// `docs/ORDERS.md` §7.2): `Unit::fight@005fd4d0`'s capture approach. The
/// refused target's out-word says the city is capturable; a computer's land
/// unit with a capture value, eighteen tiles off — past `city_capture_radius`
/// — walks to a spot round the midpoint at `QUEUE_FIRST`, the attack kept
/// under it (run1171's Light Tank `1/49` on Napata, 4342). A human's unit on
/// the same unordered attack takes `find_new_target` instead, and so does a
/// computer's inside the radius.
#[test]
fn a_computer_s_unit_walks_to_capture_a_city_at_its_ceiling() {
    let setup = |human: bool, ty: i32| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let _ = city_at(&mut sim, &t, 1, 8, 8);
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        let bd = &mut sim.buildings[b];
        bd.damage = bd.hits;
        bd.sync_health();
        sim.cities.nation[0].human = human;
        sim.frame = 1000;
        let u = spawn(&mut sim, 0, hoplite, tile_pos(32, ty));
        let city = Obj::Building(b);
        sim.add_attack_order(u, city, crate::orders::QueuePos::New, false, false);
        (sim, b, u)
    };
    let (mut sim, b, u) = setup(false, 50);
    assert!(sim.capture_eligible(b));
    let (here, there) = (sim.units[u].pos, sim.pos_of(Obj::Building(b)));
    sim.do_attack_fight(u, 1000);
    let kinds: Vec<_> = sim.units[u].orders.iter().map(|o| o.index()).collect();
    assert_eq!(
        kinds,
        [crate::orders::index::MOVE_TO, crate::orders::index::ATTACK],
        "the walk heads the queue and the attack stays under it"
    );
    let crate::orders::Body::Move(m) = sim.units[u].orders[0].body else {
        unreachable!()
    };
    let mid = Pos::new((here.x + there.x) / 2, (here.y + there.y) / 2);
    assert!(
        crate::world::vector_dist((m.dest.x - mid.x).abs(), (m.dest.y - mid.y).abs()) <= 0x180,
        "the spot is round the midpoint: {:?} against {mid:?}",
        m.dest
    );
    assert_eq!(sim.units[u].combat.target, Some(Obj::Building(b)));
    for (human, ty) in [(true, 50), (false, 40)] {
        let (mut sim, _, u) = setup(human, ty);
        sim.do_attack_fight(u, 1000);
        assert!(
            !sim.units[u]
                .orders
                .iter()
                .any(|o| o.index() == crate::orders::index::MOVE_TO),
            "no walk: human {human}, {ty}"
        );
    }
}

#[test]
fn the_turks_assimilate_three_times_faster() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    sim.cities.nation[0].turks = true;
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .unwrap();
    while sim.frame < 1000 + 666 {
        sim.tick();
    }
    assert!(sim.city_unassimilated(nc));
    sim.tick();
    sim.tick();
    assert!(!sim.city_unassimilated(nc), "2000 × 100 / 300 = 667 frames");
}

/// **The owner's Citizen in reach walks a taken city's stamp back three a
/// frame** (item 4570, `docs/CITIES.md` §8.1): `Build::process@0061edf0:698`
/// asks `has_general(this, 0, 0x164)` of the unassimilated city building —
/// one of the owner's THECITIZEN heroes on the map within `get_radius ×
/// 0xc0` of the building less its footprint's `(x_size + y_size) × 0x60` —
/// and adds `1 − THECITIZEN_ASSIMILATION_SPEED` to `assimilation_timer`.
/// run1784's city `1/2043` reads 3644 then 3641 as who=1's Citizen `1/15`
/// walks in.
///
/// Made to fail with the ask back at `false` (the stamp stands), with the
/// owner test dropped (a rival's Citizen walks it), and with the type test
/// dropped (a President does).
#[test]
fn the_owner_s_citizen_in_reach_walks_a_taken_city_s_stamp_back() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 8, 8);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
        .collect();
    assert!(sim.check_capture(b, hs[2]));
    let nc = sim
        .cities
        .cities
        .iter()
        .position(|c| c.alive && c.owner == 0)
        .unwrap();
    let hero = |sim: &mut Sim, type_index: i32| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            type_index,
            cols: crate::ai::ai_load::UnitCols {
                unit_flags2: crate::ai::ai_load::uflags2::FLAG2_GENERAL,
                ..crate::ai::ai_load::UnitCols::default()
            },
            ..crate::UnitType::default()
        })
    };
    let citizen = hero(&mut sim, 0x164);
    let president = hero(&mut sim, 0x163);
    let stamp = |sim: &Sim| sim.cities.cities[nc].assimilation_timer;
    let step = |sim: &mut Sim| {
        let s = stamp(sim);
        sim.tick();
        stamp(sim) - s
    };
    assert_eq!(step(&mut sim), 0, "no Citizen");
    let _ = sim.init_unit(1, citizen, tile_pos(33, 36));
    assert_eq!(step(&mut sim), 0, "a rival's Citizen");
    let _ = sim.init_unit(0, president, tile_pos(34, 36));
    assert_eq!(step(&mut sim), 0, "a President is not The Citizen");
    let far = sim.init_unit(0, citizen, tile_pos(110, 110));
    assert_eq!(step(&mut sim), 0, "out of reach");
    sim.units[far].pos = tile_pos(35, 36);
    assert!(sim.city_unassimilated(nc));
    assert_eq!(
        step(&mut sim),
        1 - i64::from(sim.tables.tuning.thecitizen_assimilation_speed),
        "THECITIZEN_ASSIMILATION_SPEED 4: three a frame"
    );
}

#[test]
fn killing_a_barracks_plunders_its_good() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 1, 32, 32);
    let mut barracks = bt(Ident::Barracks, None, "ean", 4, 4, 420, 1200, 10);
    barracks.plunder_value = 40;
    barracks.plunder_good = Some(0);
    let bty = sim.add_build_type(barracks);
    let b = sim.place_building(1, bty, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let before = sim.economy.ledgers[0].bucket[0];
    sim.plunder_kill(b, 0);
    assert_eq!(
        sim.economy.ledgers[0].bucket[0] - before,
        40,
        "PLUNDER 100 % of 40"
    );
    // An unfinished one plunders by its progress: a third built, a third.
    let s = sim.place_building(1, bty, tile_pos(46, 40)).unwrap();
    for _ in 0..140 {
        sim.do_construct(s, 100);
        sim.buildings[s].helpers = 0;
    }
    let before = sim.economy.ledgers[0].bucket[0];
    sim.plunder_kill(s, 0);
    assert_eq!(
        sim.economy.ledgers[0].bucket[0] - before,
        13,
        "40 × 14000 / 42000"
    );
}

#[test]
fn the_bare_building_of_the_earlier_mechanics_is_untouched() {
    // `add_building` still makes the typeless, active production object, and
    // the new per-frame work leaves it alone.
    let mut sim = world_sim();
    let b = sim.add_building(0, tile_pos(32, 32), 20);
    for _ in 0..100 {
        sim.tick();
    }
    assert!(sim.buildings[b].alive && sim.buildings[b].active);
    assert_eq!(sim.buildings[b].ty, None);
    assert_eq!(sim.cities.cities.len(), 0);
    let _ = UNITS_PER_CELL;
}

// ----------------------------------------------------------------------
// Orders — `docs/ORDERS.md`
// ----------------------------------------------------------------------

use crate::orders::{Body, MoveKind, QueuePos, Worker};

/// `QUEUE_LAST` appends, `QUEUE_FIRST` rotates the new order to the front,
/// `QUEUE_NEW` replaces everything (§1.5).
#[test]
fn the_three_queue_modes_append_rotate_and_replace() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    // On a quarter-tile centre, so a move due east is exactly east.
    let at = tile_pos(20, 20);
    let u = spawn(&mut sim, 0, citizen, Pos::new(at.x + 24, at.y + 24));
    sim.order_move(u, tile_pos(21, 20));
    assert_eq!(sim.units[u].orders.len(), 1);
    let first = sim.units[u].orders[0].clone();
    sim.add_move_order(u, tile_pos(22, 20), MoveKind::MoveTo, QueuePos::Last, true);
    assert_eq!(sim.units[u].orders.len(), 2);
    assert_eq!(
        sim.units[u].orders[0], first,
        "QUEUE_LAST leaves the current order"
    );
    sim.add_move_order(
        u,
        tile_pos(23, 20),
        MoveKind::MoveTo,
        QueuePos::First,
        false,
    );
    assert_eq!(sim.units[u].orders.len(), 3);
    assert!(
        matches!(sim.units[u].orders[0].body, Body::Move(m) if m.dest.x == tile_pos(23, 20).x.div_euclid(48) * 48 + 24),
        "QUEUE_FIRST runs now"
    );
    assert_eq!(
        sim.units[u].orders[1], first,
        "and the old current resumes after it"
    );
    sim.order_move(u, tile_pos(24, 20));
    assert_eq!(
        sim.units[u].orders.len(),
        1,
        "QUEUE_NEW replaces everything"
    );
    // Every destination is a quarter-tile centre, and the facing to apply
    // on arrival is the direction at order time (§4.1) — **to the point the
    // caller named, not to the snap of it** (§4.3). `tile_pos` is a
    // 192-tile centre, which is never a 48-cell centre, so the two differ
    // here by 24 units on each axis and the bearings by 1.7°.
    let Body::Move(m) = sim.units[u].orders[0].body else {
        panic!()
    };
    assert_eq!(m.dest.x.rem_euclid(48), 24);
    assert_eq!(m.dest.y.rem_euclid(48), 24);
    let here = Pos::new(at.x + 24, at.y + 24);
    let to = tile_pos(24, 20);
    assert_eq!(
        m.angle,
        movement::find_angle(to.x - here.x, to.y - here.y),
        "the bearing to the caller's point"
    );
    assert_eq!(
        movement::find_angle(m.dest.x - here.x, m.dest.y - here.y),
        movement::Angle::EAST,
        "and the snapped destination is due east, which the order's angle is not"
    );
    assert_ne!(m.angle, movement::Angle::EAST);
}

/// **The two arrival arms, and the one clause between them** (§4.5).
///
/// `move_step@005faf30` ends a final leg two ways. The **Manhattan snap**
/// (`manh <= step`, the destination written in outright) faces the order's
/// angle when the move was the only order **or the action beneath is a
/// gather** — `005fb562`. The **partial step** (the unit walked its whole
/// step and happened to land on the destination) faces it only when the
/// move was the only order — `005fb4a8`, no gather clause. A farmer's last
/// leg is routinely the second kind: run10's AI farmers land on their cells
/// by a 29-unit Manhattan step at speed 25 whose sine and cosine still
/// reach, so they keep the bearing of that step, and the human's land by a
/// 7-unit snap and take the order's angle. Both are on frames 110 and 116
/// of the same capture, which is what made the pair readable.
///
/// Made to fail by giving `arrive` the gather clause on both arms: the
/// partial-step citizen then faces east with the rest.
#[test]
fn only_the_snap_arm_s_arrival_faces_the_order_s_angle_under_a_gather() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    // The farm is far away: the gather order beneath is the *action*, and
    // nothing it does interferes with the leg under test.
    let farm = sim.place_building(0, t.farm, tile_pos(20, 20)).unwrap();
    finish(&mut sim, farm);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    sim.tables.unit_types[citizen].worker = Worker::Citizen;

    // A 48-snapped destination, and two starts: one 7 units of Manhattan
    // away (the snap takes it) and one 29 (a full 25-unit step lands on it
    // exactly — `sin/cos` of the bearing are −5 and 24).
    let dest = Pos::new(176 * 48 + 24, 130 * 48 + 24);
    let arrive_from = |sim: &mut Sim, d: (i32, i32), gather: bool| -> movement::Angle {
        let from = Pos::new(dest.x - d.0, dest.y - d.1);
        let u = spawn(sim, 0, citizen, from);
        // Settled on the bearing, so the step is taken along it and no
        // frame is spent turning.
        let bearing = movement::find_angle(d.0, d.1);
        sim.units[u].movement.facing = bearing;
        sim.units[u].movement.heading = bearing;
        if gather {
            sim.add_gather_order(u, farm, QueuePos::New, false);
        }
        // The order's own angle is due east, which neither bearing is.
        sim.add_move_facing_order(
            u,
            dest,
            MoveKind::MoveTo,
            QueuePos::First,
            false,
            movement::Angle::EAST,
            None,
            false,
        );
        let mut frames = 0;
        while sim.units[u]
            .orders
            .front()
            .is_some_and(crate::orders::Order::is_move)
        {
            sim.tick();
            frames += 1;
            assert!(frames < 20, "never arrived from {d:?}");
        }
        assert_eq!(sim.units[u].pos, dest, "landed on the destination");
        sim.units[u].movement.heading
    };

    // The snap arm, gather beneath: the order's angle.
    assert_eq!(
        arrive_from(&mut sim, (3, -4), true),
        movement::Angle::EAST,
        "the snap arm takes the order's angle under a gather"
    );
    // The partial arm, gather beneath: the bearing of its own last step.
    assert_eq!(
        arrive_from(&mut sim, (-5, -24), true),
        movement::find_angle(-5, -24),
        "the partial step keeps its own bearing"
    );
    // The same partial arm with the move as the only order: the order's
    // angle after all, which is the clause the gather one sits beside.
    assert_eq!(
        arrive_from(&mut sim, (-5, -24), false),
        movement::Angle::EAST,
        "a lone move takes the order's angle on either arm"
    );
}

/// The dump's starting citizen (§4.8, §6.3): a gather order on a farm joins
/// the chain at once, queues the walk inside its own step (so the unit
/// stands that frame), steps the next, arrives at the farm's centre, and
/// counts for the economy only from `been_there`.
#[test]
fn a_citizen_with_a_gather_order_walks_to_the_farm_and_then_counts() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let farm = sim.place_building(0, t.farm, tile_pos(40, 32)).unwrap();
    finish(&mut sim, farm);
    assert!(sim.buildings[farm].active);
    assert_eq!(
        sim.buildings[farm].gather_max,
        Some(1),
        "a flat type has one slot"
    );
    let citizen = sim.add_unit_type(citizen_type(t.village));
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    // Beside the farm, off its footprint: four tiles east of the centre.
    let u = spawn(&mut sim, 0, citizen, tile_pos(44, 32));
    sim.add_gather_order(u, farm, QueuePos::New, false);
    assert!(sim.is_gathered_by(farm, u), "the chain is joined at issue");
    assert_eq!(sim.num_gatherers(farm, false, false), 1);
    assert_eq!(
        sim.num_gatherers(farm, true, true),
        0,
        "not arrived: the economy's count is 0"
    );

    let start = sim.units[u].pos;
    sim.tick(); // the gather step queues the walk; nothing moves
    assert_eq!(sim.units[u].pos, start);
    assert_eq!(sim.units[u].orders.len(), 2);
    assert!(matches!(sim.units[u].orders[0].body, Body::Move(_)));
    assert!(matches!(sim.units[u].orders[1].body, Body::Gather(_)));
    sim.tick(); // the move steps
    assert_ne!(
        sim.units[u].pos, start,
        "the inserted move runs from the next frame"
    );

    let mut frames = 2;
    while sim.units[u].orders.len() == 2 {
        sim.tick();
        frames += 1;
        assert!(frames < 100);
    }
    // Arrived at the farm's centre — the 48-snapped centre — with the gather
    // order current again; it runs its own step the next frame.
    let centre = sim.buildings[farm].pos;
    let snapped = Pos::new(
        centre.x.div_euclid(48) * 48 + 24,
        centre.y.div_euclid(48) * 48 + 24,
    );
    assert_eq!(sim.units[u].pos, snapped);
    assert!(matches!(sim.units[u].orders[0].body, Body::Gather(g) if !g.been_there));
    sim.tick();
    assert!(matches!(sim.units[u].orders[0].body, Body::Gather(g) if g.been_there));
    assert_eq!(
        sim.num_gatherers(farm, true, true),
        1,
        "now the economy counts it"
    );
    assert!(sim.economy.ledgers[0].dirty, "and the rate is marked stale");
    // A second citizen finds the farm full and gives the order up for a
    // THINK.
    let v = spawn(&mut sim, 0, citizen, tile_pos(44, 33));
    sim.add_gather_order(v, farm, QueuePos::New, false);
    assert!(!sim.is_gathered_by(farm, v), "no room: refused at issue");
    sim.tick();
    assert!(!matches!(
        sim.units[v].orders.front().map(|o| &o.body),
        Some(Body::Gather(_))
    ));
}

/// **The farm switch reads the guy's live `cur_anim`, not a flag of the
/// farm's own** — `docs/ORDERS.md` §6.5. `do_gather@005ef2a0:454` tests
/// `*(char *)(**(int **)&this->field_0xf4 + 0x9c)`, `GuyData +0x9c`, so
/// an empty cell is sown by anyone *not* mid-reap and re-picked by a
/// reaper — and anything at all that plays an animation between two farm
/// frames decides which.
///
/// That is the difference between a byte and a flag, and it is worth two
/// hundred frames of Great Lakes' word (item 84). The AI's farmer stands
/// on a cell it has been reaping, `Farms::inc_time` decays the cell empty
/// under it, it re-picks a tile — and is blocked on the way, so
/// `Unit::move_step+0x823`'s stand replaces the reap **without the body
/// moving a unit**. The next farm frame the original sows. A flag written
/// only by this branch and cleared only by a step re-picks for ever.
///
/// The two sims here differ in one byte and nothing else.
#[test]
fn an_empty_farm_cell_is_sown_unless_the_guy_is_still_reaping() {
    fn farmer_on_a_fresh_farm(anim: i8) -> (Sim, usize, usize) {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let farm = sim.place_building(0, t.farm, tile_pos(40, 32)).unwrap();
        finish(&mut sim, farm);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        // Standing on the farm, so `do_gather` arrives on the first tick
        // and reaches the switch on the same frame.
        let stand = sim.buildings[farm].pos;
        let u = spawn(&mut sim, 0, citizen, stand);
        sim.units[u].guys = vec![crate::units::anim::Guy::fresh(-1)];
        sim.units[u].guys[0].anim = anim;
        sim.add_gather_order(u, farm, QueuePos::New, false);
        sim.trace.trace_phases = true;
        (sim, u, farm)
    }

    // The re-target's own draws, counted by name: the farm's sprout clock
    // is on the same stream, so a seed is not the instrument here.
    let re_picks = |sim: &Sim| {
        sim.trace
            .phase_marks
            .iter()
            .filter(|(site, _)| site == orders::SITE_FARM_CELL)
            .count()
    };

    // Every cell of a fresh farm is empty, and the guy is playing nothing.
    let (mut sowing, u, farm) = farmer_on_a_fresh_farm(crate::units::anim::DEFAULT);
    sowing.tick();
    assert_eq!(
        sowing.buildings[farm]
            .farm
            .state
            .iter()
            .filter(|&&c| c == crate::cities::farms::GROWING)
            .count(),
        1,
        "the cell under the farmer is sown"
    );
    assert_eq!(re_picks(&sowing), 0, "and a sow draws for no new tile");
    assert!(matches!(
        sowing.units[u].orders.front().map(|o| &o.body),
        Some(Body::Gather(_))
    ));

    // The same farmer, mid-reap: the cell is left alone and a new tile is
    // drawn for — `GameAccess::rnd(x_size)` then `rnd(y_size)`, one mark.
    let (mut reaping, v, farm2) = farmer_on_a_fresh_farm(crate::units::anim::REAP);
    reaping.tick();
    assert_eq!(
        reaping.buildings[farm2].farm.state,
        [crate::cities::farms::EMPTY; 16],
        "a reaper sows nothing"
    );
    assert!(
        matches!(
            reaping.units[v].orders.front().map(|o| &o.body),
            Some(Body::Move(_))
        ),
        "it walks to the new tile instead: {:?}",
        reaping.units[v].orders.front().map(|o| &o.body)
    );
    assert_eq!(re_picks(&reaping), 1, "the pair, and one of it");
}

/// **A gather's walk to an occupied spot dies where it stands** —
/// `docs/ORDERS.md` §4.4's waypoint take, the third and last call site of
/// `Unit::detect_unit_collision`. It runs **once per leg**, on the frame
/// the waypoint is first read off the path stack, and a *final* waypoint
/// somebody is already standing on under a `GATHER`, `ATTACK` or
/// `BUILD_AT` action kills the whole move rather than walking it.
///
/// This is run10's frames 199–201: the AI's farmer `1/4` re-picked the farm
/// cell its sibling `1/2` was working, the original named `1/2` on
/// `collide_o`/`collide_who` and killed the walk without a step, and
/// `do_farm` picked a different cell the frame after. Without the test the
/// walk is planned and taken, and the farmer wanders off across its own
/// farm.
#[test]
fn a_gather_walk_onto_an_occupied_spot_is_killed_where_it_stands() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let farm = sim.place_building(0, t.farm, tile_pos(40, 32)).unwrap();
    finish(&mut sim, farm);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    // Both blockable: `coll_size` is `block_radius / 48`, and a type with
    // none never collides at all (`docs/COLLISION.md` §2).
    sim.tables.unit_types[citizen].combat.block_radius = 48;
    sim.tables.unit_types[citizen].combat.big_radius = 48;

    // The spot the gather's walk ends on: the farm's 48-snapped centre.
    let centre = sim.buildings[farm].pos;
    let snapped = Pos::new(
        centre.x.div_euclid(48) * 48 + 24,
        centre.y.div_euclid(48) * 48 + 24,
    );
    let blocker = spawn(&mut sim, 0, citizen, snapped);
    let u = spawn(&mut sim, 0, citizen, tile_pos(44, 32));
    sim.add_gather_order(u, farm, QueuePos::New, false);

    let start = sim.units[u].pos;
    sim.tick(); // the gather step queues the walk; nothing moves yet
    assert!(matches!(sim.units[u].orders[0].body, Body::Move(_)));
    assert_eq!(sim.units[u].pos, start);

    sim.tick(); // `do_move` plans, takes the waypoint — and finds it taken
    assert_eq!(
        sim.units[u].pos, start,
        "not one step of the walk was taken"
    );
    assert!(
        matches!(sim.units[u].orders[0].body, Body::Gather(_)),
        "the move is gone and the gather is current again: {:?}",
        sim.units[u].orders[0].body
    );
    assert_eq!(
        sim.units[u].collide_o, sim.units[blocker].index,
        "and the blocker is named on the record"
    );
    assert_eq!(sim.units[u].collide_who, 0);
    assert_eq!(sim.units[u].collide_guy, 0);

    // With nobody there the same walk is planned and taken.
    let mut sim2 = world_sim();
    let t2 = install_types(&mut sim2);
    let _ = city_at(&mut sim2, &t2, 0, 32, 32);
    let farm2 = sim2.place_building(0, t2.farm, tile_pos(40, 32)).unwrap();
    finish(&mut sim2, farm2);
    let c2 = sim2.add_unit_type(citizen_type(t2.village));
    sim2.tables.unit_types[c2].worker = Worker::Citizen;
    sim2.tables.unit_types[c2].combat.block_radius = 48;
    sim2.tables.unit_types[c2].combat.big_radius = 48;
    let v = spawn(&mut sim2, 0, c2, tile_pos(44, 32));
    sim2.add_gather_order(v, farm2, QueuePos::New, false);
    let from = sim2.units[v].pos;
    sim2.tick();
    sim2.tick();
    assert_ne!(sim2.units[v].pos, from, "the unblocked walk steps");
}

/// **Only a human builder keeps the site it just finished** — `docs/ORDERS.md`
/// §5.2's note. Step 6's gather arm is `OILPLATFORM or (`unit_masks &
/// 0x40000` clear and worker_stance ∈ {0, 1})`, so an AI citizen never
/// adopts its own site: it goes back through `build_done`, whose arm (§5.5)
/// is `find_build_spot` → `find_repair_spot` → a fresh `find_gather_spot`
/// **gated on the lobby's `starting_resources != 8`**.
///
/// That gate is what makes the two arms separable here without geometry: a
/// human keeps its farm under either lobby, and an AI under the unlimited
/// one ends the frame holding nothing at all. Which building the AI's fresh
/// search lands on when it does run is run10's frame 167, where it walks
/// past the farm it built to the Woodcutter's Camp — the distinction is
/// invisible whenever the search would pick the site anyway, which is how
/// the missing term survived a month in this crate.
#[test]
fn only_a_human_builder_adopts_the_site_it_has_just_finished() {
    // `run` stands a citizen on an unfinished farm, lets it build the farm
    // out, and answers with the order it is left holding.
    fn run(human: bool, unlimited: bool) -> Option<Body> {
        use crate::tech::{TechTree, TypeDef};
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.cities.nation[0].human = human;
        sim.ai.lobby.starting_resources = if unlimited { 8 } else { 1 };
        // An AI leader runs `Leaders::strategy_all` on every tick, and its
        // research step indexes the tech tree by resource. Six goods is the
        // least that makes that sweep legal here; nothing else reads them.
        let mut tree = TechTree::new();
        for name in ["Food", "Timber", "Metal", "Wealth", "Knowledge", "Oil"] {
            tree.add(TypeDef::good(name));
        }
        sim.set_tech_tree(tree);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;

        let site = sim.place_building(0, t.farm, tile_pos(44, 32)).unwrap();
        assert!(!sim.buildings[site].active, "the site starts unfinished");
        let builder = spawn(&mut sim, 0, citizen, tile_pos(44, 32));
        sim.add_build_order(builder, site, QueuePos::New, true);

        let mut frames = 0;
        while !sim.buildings[site].active {
            sim.tick();
            frames += 1;
            assert!(frames < 4_000, "the farm should go up");
        }
        assert!(
            !matches!(
                sim.units[builder].orders.front().map(|o| o.body.clone()),
                Some(Body::Build(_))
            ),
            "the build order dies on the frame the site finishes"
        );
        sim.units[builder].orders.front().map(|o| o.body.clone())
    }

    let gathers = |b: Option<Body>| matches!(b, Some(Body::Gather(_)));
    assert!(
        gathers(run(true, false)),
        "a human builder gathers at the farm it raised"
    );
    assert!(
        gathers(run(true, true)),
        "and the lobby's resource rule is none of the human arm's business"
    );
    // The AI's arm ran and found the site, which is the case the missing
    // term could not be told apart from...
    assert!(
        gathers(run(false, false)),
        "the AI's own search lands on the site when nothing beats it"
    );
    // ...and this is the one it can.
    let ai = run(false, true);
    assert_eq!(
        ai, None,
        "an unlimited-resources AI builder searches for nothing at all: {ai:?}"
    );
}

/// **`Unit::find_build_spot@00603e20`** — where a builder with nothing left
/// to do goes, and the first of `build_done`'s three searches
/// (`docs/ORDERS.md` §5.5).
///
/// Four things at once, because they are one walk: an AI citizen that has
/// just finished a site takes the **next** one rather than gathering at
/// the one it raised; a site out of `UNIT_BUILD_RESPOND_RANGE` is not a
/// candidate; among candidates the **nearest ring** wins a tie on builder
/// count, because the found list is the circle's own order and the
/// min-search is a strict `<` from index 0; and a site that already has
/// builders loses to one that has none however much further out it is.
///
/// Great Lakes' 2803 is the capture behind it: `1/1` finishes building
/// `2010` and walks to `2011`, which is the whole of the map's word going
/// 2808 → 2930.
#[test]
fn an_ai_builder_takes_the_next_site_nearest_first_and_least_crowded() {
    use crate::tech::{TechTree, TypeDef};

    /// An AI player 0 with a city, a citizen type and the six goods its
    /// research sweep indexes.
    fn ground() -> (Sim, Types, usize) {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.cities.nation[0].human = false;
        sim.ai.lobby.starting_resources = 1;
        let mut tree = TechTree::new();
        for name in ["Food", "Timber", "Metal", "Wealth", "Knowledge", "Oil"] {
            tree.add(TypeDef::good(name));
        }
        sim.set_tech_tree(tree);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        (sim, t, citizen)
    }

    // 1. The end-to-end shape: two sites, the builder finishes one and is
    //    left holding a `BUILD_AT` on the other — not a `GATHER` on its
    //    own farm, which is what a **human** builder would take.
    let (mut sim, t, citizen) = ground();
    let mine = sim.place_building(0, t.farm, tile_pos(44, 32)).unwrap();
    let next = sim.place_building(0, t.farm, tile_pos(50, 32)).unwrap();
    let builder = spawn(&mut sim, 0, citizen, tile_pos(44, 32));
    sim.add_build_order(builder, mine, QueuePos::New, true);
    let mut frames = 0;
    while !sim.buildings[mine].active {
        sim.tick();
        frames += 1;
        assert!(frames < 4_000, "the farm should go up");
    }
    let held: Vec<Body> = sim.units[builder]
        .orders
        .iter()
        .map(|o| o.body.clone())
        .collect();
    assert!(
        held.contains(&Body::Build(next)),
        "the AI's builder walks to the site it has not built: {held:?}"
    );

    // 2. Range. `UNIT_BUILD_RESPOND_RANGE` is 12 tiles, doubled to 24 on
    //    worker stance 1, and the search is over **cells** — so a site 40
    //    tiles away is not a candidate and the citizen finds nothing.
    let (mut sim, t, citizen) = ground();
    let far = sim.place_building(0, t.farm, tile_pos(20, 32)).unwrap();
    let u = spawn(&mut sim, 0, citizen, tile_pos(60, 32));
    assert!(
        !sim.find_build_spot(u),
        "a site 40 tiles out is past the doubled respond range"
    );
    assert!(sim.units[u].orders.is_empty());
    // And in range it is found.
    let u2 = spawn(&mut sim, 0, citizen, tile_pos(30, 32));
    assert!(sim.find_build_spot(u2));
    assert!(
        sim.units[u2]
            .orders
            .iter()
            .any(|o| o.body == Body::Build(far)),
        "the same site ten tiles out is one"
    );

    // 3. The tie goes to the **nearer** ring: both sites are empty, and
    //    the circle reaches the closer cell first.
    let (mut sim, t, citizen) = ground();
    let close = sim.place_building(0, t.farm, tile_pos(38, 32)).unwrap();
    let further = sim.place_building(0, t.farm, tile_pos(48, 32)).unwrap();
    let u = spawn(&mut sim, 0, citizen, tile_pos(36, 32));
    assert!(sim.find_build_spot(u));
    let held: Vec<Body> = sim.units[u].orders.iter().map(|o| o.body.clone()).collect();
    assert!(
        held.contains(&Body::Build(close)) && !held.contains(&Body::Build(further)),
        "an empty tie goes to the nearer site: {held:?}"
    );

    // 4. …and one builder on the near site is enough to lose it, because
    //    the choice is the count and only then the order.
    let (mut sim, t, citizen) = ground();
    let close = sim.place_building(0, t.farm, tile_pos(38, 32)).unwrap();
    let further = sim.place_building(0, t.farm, tile_pos(48, 32)).unwrap();
    let busy = spawn(&mut sim, 0, citizen, tile_pos(38, 34));
    sim.add_build_order(busy, close, QueuePos::New, false);
    let u = spawn(&mut sim, 0, citizen, tile_pos(36, 32));
    assert!(sim.find_build_spot(u));
    assert!(
        sim.units[u]
            .orders
            .iter()
            .any(|o| o.body == Body::Build(further)),
        "the crowded near site loses to the empty far one"
    );

    // 5. `build_masks & 0x20` — a site under attack is no candidate at
    //    all, whoever is free.
    let (mut sim, t, citizen) = ground();
    let hot = sim.place_building(0, t.farm, tile_pos(38, 32)).unwrap();
    sim.buildings[hot].under_attack |= 0x2;
    let u = spawn(&mut sim, 0, citizen, tile_pos(36, 32));
    assert!(
        !sim.find_build_spot(u),
        "a site under attack is not offered to a free builder"
    );

    // 6. **The count is by number** (item 5092): the second pass compares
    //    the action's target `ox` and `whom` with the sites' numbers and
    //    reads no `uid`, so a builder still holding a `BUILD_AT` on a dead
    //    site counts on the newer site that took its number. run2095's
    //    `2/39`, `2/43` and `2/53` hold `(2032, uid 85)` on 5019 where 2032
    //    is a fresh site of uid 243, and theirs sends `2/9` to 2041.
    let (mut sim, t, citizen) = ground();
    let old = sim.place_building(0, t.farm, tile_pos(38, 32)).unwrap();
    sim.close_building(old, true);
    let close = sim.place_building(0, t.farm, tile_pos(38, 32)).unwrap();
    let further = sim.place_building(0, t.farm, tile_pos(48, 32)).unwrap();
    assert_ne!(close, old, "the new site is another building");
    // `Objects::find_free` hands a closed number to a later object; this
    // ground's placer numbers onward, so the reuse is written in.
    sim.buildings[close].index = sim.buildings[old].index;
    let stale = spawn(&mut sim, 0, citizen, tile_pos(38, 34));
    sim.add_build_order(stale, old, QueuePos::New, false);
    let u = spawn(&mut sim, 0, citizen, tile_pos(36, 32));
    assert!(sim.find_build_spot(u));
    let held: Vec<Body> = sim.units[u].orders.iter().map(|o| o.body.clone()).collect();
    assert!(
        held.contains(&Body::Build(further)) && !held.contains(&Body::Build(close)),
        "a stale order on the number crowds the near site: {held:?}"
    );
}

/// **`game->total_units` counts owners below nine** (`Unit::init@00612100
/// :379`), and it is what picks `find_units`' walk for the builder tally
/// `find_build_spot` takes (`docs/AI.md` §148). The list walk keeps a
/// builder only within `range` plus its radius; the circle walk keeps every
/// builder whose **cell** is in the ring, and a cell at offset (−4, −5) is
/// in ring 6 while its unit can stand 4,900 units out. run672's `1/8` on
/// 690: 134 counted units against `circle_radius[6]`'s 145, and nineteen
/// owner-9 birds and beasts beside them.
#[test]
fn the_builder_tally_walks_the_lists_while_the_counted_units_are_few() {
    use crate::tech::{TechTree, TypeDef};
    let run = |pad_owner: Player| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.cities.nation[0].human = false;
        sim.ai.lobby.starting_resources = 1;
        let mut tree = TechTree::new();
        for name in ["Food", "Timber", "Metal", "Wealth", "Knowledge", "Oil"] {
            tree.add(TypeDef::good(name));
        }
        sim.set_tech_tree(tree);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        let near = sim.place_building(0, t.farm, tile_pos(44, 40)).unwrap();
        let far = sim.place_building(0, t.farm, tile_pos(40, 30)).unwrap();
        let on_near = spawn(&mut sim, 0, citizen, tile_pos(44, 42));
        sim.add_build_order(on_near, near, QueuePos::New, false);
        // Cell (6, 5) against the searcher's (10, 10): ring 6 by the
        // circle, 4,916 units out by `vector_dist`.
        let on_far = spawn(&mut sim, 0, citizen, Pos::new(4776, 4076));
        sim.add_build_order(on_far, far, QueuePos::New, false);
        for _ in 0..150 {
            let _ = spawn(&mut sim, pad_owner, citizen, tile_pos(4, 60));
        }
        let u = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
        assert!(sim.find_build_spot(u));
        let held: Vec<Body> = sim.units[u].orders.iter().map(|o| o.body.clone()).collect();
        (held, near, far)
    };
    // Three counted units and 150 of owner 9: the lists, so the far site's
    // builder is out of reach and the far site is the emptier one.
    let (held, _, far) = run(9);
    assert!(
        held.contains(&Body::Build(far)),
        "owner 9 is not counted, so the tally walks the lists: {held:?}"
    );
    // 150 of the enemy's instead: counted, so the circle, the far site's
    // builder in ring 6, and the tie goes to the nearer site.
    let (held, near, _) = run(1);
    assert!(
        held.contains(&Body::Build(near)),
        "a player's units are counted, so the tally walks the circle: {held:?}"
    );
}

/// **The circle walk counts a builder by its own tile's region**
/// (`Objects::find_units@0065a620`'s `0x200` gate, `docs/AI.md` §155): a
/// builder standing on the water of a coastal cell — land by the cell's
/// `region`, the sea by its `region2` for an ocean tile — is in the ring
/// and is not counted. run679's `1/24`, carried at sea towards the Mine
/// `1/2028` on 1340, left that site the emptier one, and `1/8` went to it.
/// 150 of the enemy's units keep the tally on the circle (§148).
#[test]
fn the_builder_tally_counts_no_builder_on_a_coastal_cell_s_water() {
    use crate::tech::{TechTree, TypeDef};
    let run = |at_sea: bool| {
        let mut w = World::new(16, 16);
        let land = w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(15, 15));
        let coast = Cell::new(12, 12);
        let mut d = w.cell_data(coast);
        d.flags |= cell::HALFLAND;
        d.region2 = Some(land + 1);
        w.set_cell_data(coast, d);
        for tx in 48..52 {
            for ty in 48..52 {
                w.set_tile_field(Pos::new(tx, ty), tile::SURFACE, tile::SURFACE_OCEAN);
            }
        }
        let mut sim = Sim::new(Tuning::RON, w, 2);
        sim.declare_war(0, 1);
        for l in &mut sim.economy.ledgers {
            l.bucket = [10_000; economy::RESOURCES];
        }
        let t = install_types(&mut sim);
        sim.cities.nation[0].human = false;
        sim.ai.lobby.starting_resources = 1;
        let mut tree = TechTree::new();
        for name in ["Food", "Timber", "Metal", "Wealth", "Knowledge", "Oil"] {
            tree.add(TypeDef::good(name));
        }
        sim.set_tech_tree(tree);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        // Cell (9, 10) comes before (11, 10) on the circle (ring 1, `x`
        // ascending), so a tie goes to `first`.
        let first = sim.place_building(0, t.farm, tile_pos(36, 40)).unwrap();
        let second = sim.place_building(0, t.farm, tile_pos(44, 40)).unwrap();
        let on_first = spawn(&mut sim, 0, citizen, tile_pos(36, 42));
        sim.add_build_order(on_first, first, QueuePos::New, false);
        let on_second = spawn(&mut sim, 0, citizen, tile_pos(44, 42));
        sim.add_build_order(on_second, second, QueuePos::New, false);
        // A second builder on `first`: on the coastal cell's water, or on
        // its land beside it.
        let shore = if at_sea {
            tile_pos(49, 49)
        } else {
            tile_pos(46, 46)
        };
        let carried = spawn(&mut sim, 0, citizen, shore);
        sim.add_build_order(carried, first, QueuePos::New, false);
        for _ in 0..150 {
            let _ = spawn(&mut sim, 1, citizen, tile_pos(4, 60));
        }
        let u = spawn(&mut sim, 0, citizen, tile_pos(40, 40));
        assert!(sim.find_build_spot(u));
        let held: Vec<Body> = sim.units[u].orders.iter().map(|o| o.body.clone()).collect();
        (held, first, second)
    };
    // At sea: one builder counted on each, and the tie goes to `first`.
    let (held, first, _) = run(true);
    assert!(
        held.contains(&Body::Build(first)),
        "the builder on the water is in another region: {held:?}"
    );
    // On land: two on `first`, so `second` is the emptier.
    let (held, _, second) = run(false);
    assert!(
        held.contains(&Body::Build(second)),
        "the builder on land is counted: {held:?}"
    );
}

/// On open ground no move draws from the sync stream: a near one never
/// asks the pathfinder, and a far one is planned by `find_wpath` at order
/// time — before the RNG-thresholded re-plan branch, which only runs when
/// `find_path` refuses a line (§4.4). The far move walks the planned chain
/// of cell centres and arrives.
#[test]
fn moves_on_open_ground_draw_nothing_and_a_far_move_walks_the_chain() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let u = spawn(&mut sim, 0, citizen, tile_pos(20, 20));
    // The frame's own draws — the market, the birds' sampling — are the
    // same with or without the move: a control that stands still says what
    // they are.
    let mut control = world_sim();
    let ct = install_types(&mut control);
    let cc = control.add_unit_type(citizen_type(ct.village));
    spawn(&mut control, 0, cc, tile_pos(20, 20));
    sim.order_move(u, tile_pos(24, 20)); // one cell
    for _ in 0..40 {
        sim.tick();
        control.tick();
    }
    assert!(sim.units[u].orders.is_empty(), "arrived");
    assert_eq!(sim.rng.seed, control.rng.seed, "a near move draws nothing");
    let before = sim.units[u].pos;
    sim.order_move(u, tile_pos(44, 20)); // five cells
    sim.tick();
    control.tick();
    assert!(
        sim.units[u].path.len() > 1,
        "a far move is planned as a chain at order time"
    );
    assert_ne!(sim.units[u].pos, before, "and steps that frame");
    for _ in 0..400 {
        sim.tick();
        control.tick();
    }
    assert!(sim.units[u].orders.is_empty(), "the chain arrives");
    assert_eq!(
        sim.rng.seed, control.rng.seed,
        "and no move on open ground drew"
    );
}

/// `find_nearby_spot` starts its sweep on the unit's side of the target and
/// refuses the target's own footprint (§10).
#[test]
fn the_spot_search_starts_on_the_units_side_and_keeps_off_the_footprint() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let east = spawn(&mut sim, 0, citizen, tile_pos(46, 40));
    let site = sim.buildings[b].pos;
    let here = sim.units[east].pos;
    let angle = movement::find_angle(here.x - site.x, here.y - site.y);
    let spot = sim
        .find_nearby_spot(east, site, 3 * 0x60 + 0x30, 0, -1, angle, Some(b))
        .expect("open ground has a spot");
    assert!(spot.x > site.x, "east of the site: {spot:?}");
    assert_eq!(
        spot.y,
        site.y.div_euclid(48) * 48 + 24,
        "on the unit's bearing"
    );
    assert!(!sim.covers_tile(b, spot.tile()));
    // From the centre itself, radius 0 is one candidate — the footprint — and
    // is refused; the same point with no footprint to refuse is accepted.
    assert_eq!(
        sim.find_nearby_spot(east, site, 0, 0, 0, angle, Some(b)),
        None
    );
    assert!(
        sim.find_nearby_spot(east, site, 0, 0, 0, angle, None)
            .is_some()
    );
}

/// `find_nearby_spot`'s collision half (§10, `docs/COLLISION.md` §5.2):
/// the sweep refuses a candidate another unit is **standing on** and one
/// another unit has been **ordered to**, and `Coll::None` takes either.
///
/// This is item 66's mechanic on a bench. In run10 the AI's new citizen
/// `1/7` was sent to the exact quarter-tile `1/6` was standing on, because
/// the sweep's last test had never been written.
#[test]
fn the_spot_search_refuses_a_unit_standing_there_and_one_walking_there() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    let citizen = sim.add_unit_type(citizen_type(t.village));
    // `coll_size` is `block_radius / 48`, and a type with none is in
    // neither index — the whole test would pass vacuously.
    sim.tables.unit_types[citizen].combat.block_radius = 48;
    let east = spawn(&mut sim, 0, citizen, tile_pos(46, 40));
    let other = spawn(&mut sim, 0, citizen, tile_pos(20, 20));
    let site = sim.buildings[b].pos;
    let here = sim.units[east].pos;
    let angle = movement::find_angle(here.x - site.x, here.y - site.y);
    let ring = 3 * 0x60 + 0x30;

    let clear = sim
        .find_nearby_spot(east, site, ring, 0, -1, angle, Some(b))
        .expect("open ground has a spot");

    // Standing on it. The next candidate must be somewhere else, and far
    // enough that the two blocks do not overlap: Chebyshev `> 2` unit
    // cells, which is `coll_size 1` twice over.
    sim.set_new_location(other, clear, true);
    let pushed = sim
        .find_nearby_spot(east, site, ring, 0, -1, angle, Some(b))
        .expect("the ring is not full");
    assert_ne!(pushed, clear, "the occupied quarter-tile is refused");
    let (a, c) = (
        crate::movement::collide::ucell(pushed),
        crate::movement::collide::ucell(clear),
    );
    assert!(
        (a.x - c.x).abs() > 2 || (a.y - c.y).abs() > 2,
        "and so is every candidate whose block overlaps it: {pushed:?}"
    );
    assert_eq!(
        sim.find_nearby_spot_coll(east, site, ring, 0, -1, angle, Some(b), Coll::None),
        Some(clear),
        "`nocoll` takes it regardless"
    );

    // Walking to it. Two unit cells clear of the spot is far enough that
    // the *position* test passes, and near enough to stay on the chain
    // the nine world cells around the candidate walk.
    let aside = Pos::new(clear.x, clear.y + 3 * 0x30);
    sim.set_new_location(other, aside, true);
    sim.units[other].orders_pos = aside;
    assert_eq!(
        sim.find_nearby_spot(east, site, ring, 0, -1, angle, Some(b)),
        Some(clear),
        "standing aside, it blocks nothing"
    );
    sim.units[other].orders_pos = clear;
    assert_ne!(
        sim.find_nearby_spot(east, site, ring, 0, -1, angle, Some(b)),
        Some(clear),
        "but a spot it has been ordered to is taken"
    );
    assert_eq!(
        sim.find_nearby_spot_coll(east, site, ring, 0, -1, angle, Some(b), Coll::None),
        Some(clear),
        "`nocoll` takes that too"
    );
}

// ----------------------------------------------------------------------
// Object numbers — `Objects::find_free`, `docs/AI.md` §12.1
// ----------------------------------------------------------------------

#[test]
fn object_numbers_are_per_player_and_a_dead_slot_is_reused() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(citizen_type(t.village));

    // Buildings: each player's band starts at 2000.
    let (b0, _) = city_at(&mut sim, &t, 0, 32, 32);
    let (b1, _) = city_at(&mut sim, &t, 1, 8, 8);
    assert_eq!(sim.buildings[b0].index, 2000);
    assert_eq!(sim.buildings[b1].index, 2000);
    let farm = sim.init_build(0, t.farm, tile_pos(36, 32), false);
    assert_eq!(sim.buildings[farm].index, 2001);

    // A dead building's number is the first reused; the mark is untouched.
    sim.buildings[farm].alive = false;
    let farm2 = sim.init_build(0, t.farm, tile_pos(36, 36), false);
    assert_eq!(sim.buildings[farm2].index, 2001);
    let farm3 = sim.init_build(0, t.farm, tile_pos(28, 36), false);
    assert_eq!(sim.buildings[farm3].index, 2002);
    assert_eq!(sim.roster.marks[0].build, 2003);
    assert_eq!(sim.building_by_o(0, 2001), Some(farm2));
    assert_eq!(sim.building_by_o(1, 2001), None);

    // Units: the band starts at 0, per player, and a dead unit's is reused.
    let u0 = sim.produce(0, citizen, tile_pos(32, 30)).unwrap();
    let u1 = sim.produce(1, citizen, tile_pos(8, 6)).unwrap();
    assert_eq!(sim.units[u0].index, 0);
    assert_eq!(sim.units[u1].index, 0);
    sim.units[u0].health = 0;
    let u2 = sim.produce(0, citizen, tile_pos(32, 30)).unwrap();
    assert_eq!(sim.units[u2].index, 0);
    assert_eq!(sim.unit_by_o(0, 0), Some(u2));

    // A unit handed in already numbered (the harness, from a dump) moves the
    // mark past itself, and the numbers it skipped are free — a dump omits
    // exactly the dead.
    let mut u = Unit::new(0, 7, tile_pos(30, 30), 40);
    u.ty = Some(citizen);
    sim.add_unit(u);
    assert_eq!(sim.roster.marks[0].unit, 8);
    let u3 = sim.produce(0, citizen, tile_pos(32, 30)).unwrap();
    assert_eq!(sim.units[u3].index, 1);
}

/// **A building's periodic phase is its object number, not its handle**
/// (`Build::process@0061edf0:728`; `docs/CITIES.md` §5.8, item 233).
///
/// This is the assertion that would have caught the defect: the handle and
/// the object number agree in **no** game — `o` is per player and starts at
/// [`crate::BUILD_BASE`] (2000, which is 16 mod 32), the handle is global
/// and starts at 0 — so the whole 32-frame family fired sixteen frames off
/// for player 0's first building and somewhere else again for everyone
/// else's. Both directions are tested on the same building, so a keying
/// that happened to agree on one frame cannot pass.
#[test]
fn a_building_s_periodic_phase_is_its_object_number() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, _) = city_at(&mut sim, &t, 0, 32, 32);
    let (b1, _) = city_at(&mut sim, &t, 1, 8, 8);
    // Handle 0 and 1; object number 2000 for both, because the band is per
    // player. Neither handle is congruent to 2000 mod 32.
    assert_eq!((b0, sim.buildings[b0].index), (0, 2000));
    assert_eq!((b1, sim.buildings[b1].index), (1, 2000));
    for b in [b0, b1] {
        assert_ne!(
            (b as i64) % 32,
            i64::from(sim.buildings[b].index) % 32,
            "the fixture must be one where the two keyings disagree",
        );
    }

    // The under-attack decay (§1.3) is the cheapest of the family to
    // observe: `0x3` becomes `0x2` on the phase frame and on no other.
    for b in [b0, b1] {
        let o = i64::from(sim.buildings[b].index);
        let mut fired = Vec::new();
        for frame in 0..64 {
            sim.buildings[b].under_attack = 0x3;
            sim.process_building(b, frame);
            if sim.buildings[b].under_attack != 0x3 {
                fired.push(frame);
            }
        }
        assert_eq!(
            fired,
            (0..64).filter(|f| (f + o) % 32 == 0).collect::<Vec<i64>>(),
            "building {b} (o {o}): the 32-frame work is phased by o, not by \
             the handle",
        );
    }
}

// ----------------------------------------------------------------------
// A technology in the queue — `docs/PRODUCTION.md`, the research step
// ----------------------------------------------------------------------

#[test]
fn a_technology_queues_at_the_library_and_completes_as_research() {
    use crate::tech::{Line, TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let library_t = tree.add(TypeDef::building("Library"));
    let mut ww = TypeDef::epoch("Written Word", Line::Science, 0).at(library_t);
    ww.cost[economy::Resource::Food.index()] = 4;
    ww.job_time = 40;
    let written_word = tree.add(ww);
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.library].tree = Some(library_t);
    let (city_b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let lib = sim.init_build(0, t.library, tile_pos(36, 32), false);
    finish(&mut sim, lib);

    // Only a building whose type makes it takes the order.
    assert_eq!(
        sim.queue_tech(city_b, written_word),
        Err(crate::cities::production::QueueFail::CantTrain)
    );
    let food = sim.economy.ledgers[0].bucket[0];
    assert_eq!(sim.queue_tech(lib, written_word), Ok(0));
    assert_eq!(
        sim.economy.ledgers[0].bucket[0],
        food - 4 * sim.tables.tuning.tech_cost_factor,
        "COST times TECH_COST_FACTOR, charged on queue"
    );
    assert!(sim.researching(0, written_word));
    assert_eq!(sim.queue_target(lib, 0), 40 * 100, "JOB_TIME × 100 × 1/1");

    // Forty calls reach the target, the forty-first observes it: the bit is
    // set, the entry is gone, nothing was placed.
    let mut frames = 0;
    while !sim.tech[0].tech[written_word] {
        sim.tick();
        frames += 1;
        assert!(frames < 100);
    }
    assert_eq!(frames, 41);
    assert!(!sim.researching(0, written_word));
    assert!(sim.buildings[lib].queue.items.is_empty());
    assert_eq!(sim.tech[0].epochs, 1);
    assert!(sim.units.is_empty());
}

/// **The player's research** (item 883, `docs/GOLDEN.md` §35,
/// `docs/PRODUCTION.md` "The player's research"): `action_queue_up`'s
/// research arm. `researching` refuses the command whole; the first pass
/// offers the job only to an idle member and a refusal goes on, so a
/// research on [an idle building that cannot make it, a busy Library]
/// lands behind the busy one; `can_make` refuses a technology already
/// held; and a cancel clears the gate. Made to fail with each of the gate,
/// the second pass and the held refusal dropped.
#[test]
fn the_player_s_research_lands_once_behind_its_gate() {
    use crate::tech::{Line, TechTree, TypeDef};
    let food = economy::Resource::Food.index();
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let library_t = tree.add(TypeDef::building("Library"));
    let mut ww = TypeDef::epoch("Written Word", Line::Science, 0).at(library_t);
    ww.cost[food] = 4;
    ww.job_time = 40;
    let written_word = tree.add(ww);
    let mut cs = TypeDef::epoch("City State", Line::Civic, 0).at(library_t);
    cs.cost[food] = 6;
    cs.job_time = 40;
    let city_state = tree.add(cs);
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.library].tree = Some(library_t);
    let (city_b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let lib = sim.init_build(0, t.library, tile_pos(36, 32), false);
    finish(&mut sim, lib);
    sim.economy.ledgers[0].bucket[food] = 1_000;
    let factor = sim.tables.tuning.tech_cost_factor;

    assert_eq!(sim.action_queue_research(&[lib], written_word), 1);
    assert_eq!(sim.economy.ledgers[0].bucket[food], 1_000 - 4 * factor);
    assert_eq!(
        sim.action_queue_research(&[lib], written_word),
        0,
        "researching: the command refused whole"
    );
    assert_eq!(sim.buildings[lib].queue.items.len(), 1);
    assert_eq!(sim.economy.ledgers[0].bucket[food], 1_000 - 4 * factor);

    // The city is idle and cannot make it; the Library is busy. The first
    // pass offers it to the city alone, which refuses, and the second
    // lands it behind the Library's head.
    assert_eq!(sim.action_queue_research(&[city_b, lib], city_state), 1);
    let q = &sim.buildings[lib].queue.items;
    assert_eq!(q.len(), 2, "behind the busy member");
    assert_eq!(q[1].tech, Some(city_state));
    assert!(sim.buildings[city_b].queue.items.is_empty());

    while !sim.tech[0].tech[written_word] {
        sim.tick();
    }
    let before = sim.economy.ledgers[0].bucket[food];
    assert_eq!(
        sim.action_queue_research(&[lib], written_word),
        0,
        "held: can_make's has_tech"
    );
    assert_eq!(sim.buildings[lib].queue.items.len(), 1);
    assert_eq!(
        sim.economy.ledgers[0].bucket[food], before,
        "nothing charged"
    );

    assert!(sim.cancel(lib, 0).is_some());
    assert!(!sim.researching(0, city_state));
    assert_eq!(
        sim.action_queue_research(&[lib], city_state),
        1,
        "the cancel cleared the gate"
    );
}

/// **run39's library, end to end**: Written Word on 201, City State on 382.
///
/// The two entries the AI queues at frame 2 in both long captures, with the
/// shipped numbers — both `JOB_TIME 200`, City State `12f`. Only slot 0
/// advances (one library city), so they run one after the other, and the pair
/// exercises every side of the science discount at once:
///
/// - **The gate is strict.** Written Word is itself the Science epoch, so
///   while it is being researched `epoch[3]` is still zero against its own
///   level of zero and it takes the full 20,000 hundredths — 200 frames of
///   climbing, observed done on the 201st.
/// - **The refund.** Gaining it re-prices what is still queued *before* the
///   counter it is about to raise, so City State's 120 food comes back to 108
///   (`docs/COSTS.md` §Paying).
/// - **The speedup.** From frame 202 `epoch[3]` is one and City State's own
///   level is zero, so its target is 18,000 rather than 20,000 and it lands on
///   382. Before item 86 this simulation charged it the full 20,000 and landed
///   on 402; those twenty frames were the whole of the twenty-one fields
///   `run39_s_build_queues_are_the_original_s_clock` disagreed on.
///
/// The target is recomputed every frame rather than stored, which is what lets
/// a level arriving mid-queue shorten a job already under way.
#[test]
fn the_science_epoch_shortens_the_entry_behind_it_and_refunds_its_price() {
    use crate::tech::{Line, TechTree, TypeDef};
    let food = economy::Resource::Food.index();
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let library_t = tree.add(TypeDef::building("Library"));
    // `JOB_TIME 200` on both, as `techrules.xml` writes them.
    let mut ww = TypeDef::epoch("Written Word", Line::Science, 0).at(library_t);
    ww.job_time = 200;
    let written_word = tree.add(ww);
    let mut cs = TypeDef::epoch("City State", Line::Commerce, 0).at(library_t);
    cs.job_time = 200;
    cs.cost[food] = 12;
    let city_state = tree.add(cs);
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.library].tree = Some(library_t);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let lib = sim.init_build(0, t.library, tile_pos(36, 32), false);
    finish(&mut sim, lib);
    sim.economy.ledgers[0].bucket[food] = 1_000;

    assert_eq!(sim.queue_tech(lib, written_word), Ok(0));
    assert_eq!(sim.queue_tech(lib, city_state), Ok(1));
    assert_eq!(
        sim.economy.ledgers[0].bucket[food],
        1_000 - 120,
        "12f × TECH_COST_FACTOR, charged on queue with no science discount: \
         City State is an epoch, so its level is its AGE of zero and the \
         player is level with it"
    );
    assert_eq!(sim.buildings[lib].queue.items[1].cost[0], 120);
    // Neither entry is sped up while the player has no Science level: the
    // gate is `level < science`, and both are zero.
    assert_eq!(sim.queue_target(lib, 0), 20_000);
    assert_eq!(sim.queue_target(lib, 1), 20_000);

    let mut frames = 0;
    while !sim.tech[0].tech[written_word] {
        sim.tick();
        frames += 1;
        assert!(frames < 600);
    }
    assert_eq!(frames, 201, "200 frames of climbing, the 201st observes it");
    assert_eq!(sim.tech[0].epoch[Line::Science.index()], 1);
    // The refund landed: the entry carries the re-struck price, and the
    // twelve food that came back with it is
    // `run40_s_census_prices_the_ai_s_second_city_at_sixty`'s. (The ledger is
    // not asserted here because the city beside the library is also earning.)
    assert_eq!(sim.buildings[lib].queue.items[0].cost[0], 108);
    // And the entry behind it is now a level behind the player's Science.
    assert_eq!(sim.queue_target(lib, 0), 18_000);

    while !sim.tech[0].tech[city_state] {
        sim.tick();
        frames += 1;
        assert!(frames < 600);
    }
    assert_eq!(frames, 382, "the original's frame, not 402");
    assert!(sim.buildings[lib].queue.items.is_empty());
}

/// `Unit::go_around_building` (`docs/ORDERS.md` §4.6): a straight line that
/// clips a **building** is answered with a detour, not with a re-plan — and
/// the re-plan is what costs a sync draw.
///
/// The pull-back cannot help here. It walks the *goal* back until its own
/// tile is clear, and the goal's tile is clear already; the obstacle is in
/// the middle of the march. So the sim used to march into the barracks,
/// find the tile invalid, give up, and pay `Unit::do_move+0xe84` for a
/// pathfinder call the original never makes.
#[test]
fn a_line_that_clips_a_building_detours_instead_of_re_planning() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    // A city well clear of the walk, only so that the barracks has
    // territory to stand in.
    let _ = city_at(&mut sim, &t, 0, 24, 30);
    // Two cells east, so `find_wpath` leaves the goal alone and the
    // straight-line verifier is what plans the walk — with a 4×4 barracks
    // squarely across the middle of it.
    let b = sim
        .place_building(0, t.barracks, tile_pos(24, 20))
        .expect("open ground");
    finish(&mut sim, b);
    assert!(
        sim.world.tile_mask(Pos::new(24, 20)) & tile::BLOCKED != 0,
        "the barracks blocks its own tiles"
    );
    let u = spawn(&mut sim, 0, citizen, tile_pos(20, 20));
    sim.trace.trace_phases = true;
    sim.order_move(u, tile_pos(28, 20));
    sim.tick();
    let grid = |s: &Sim| {
        s.trace
            .phase_marks
            .iter()
            .any(|(l, _)| l == orders::SITE_MOVE_GRID)
    };
    assert!(!grid(&sim), "the detour is free; a re-plan would not be");
    // The stack is the goal plus what the edge walk pushed, and the detour
    // is off the line: the goal's row is 20, the waypoint's is not.
    assert!(
        sim.units[u].path.len() > 1,
        "a detour was pushed: {:?}",
        sim.units[u].path
    );
    let top = *sim.units[u].path.last().expect("a waypoint");
    assert_eq!(top.tolerance, 0, "a detour point has no tolerance");
    assert_ne!(top.to.tile().y, 20, "and it leaves the line: {top:?}");
    for _ in 0..600 {
        sim.tick();
        assert!(!grid(&sim), "and never re-plans on the way");
        if sim.units[u].orders.is_empty() {
            break;
        }
    }
    assert!(sim.units[u].orders.is_empty(), "it arrives");
    assert!(
        !sim.covers_tile(b, sim.units[u].pos.tile()),
        "and not through the barracks"
    );
}

/// **A detour's points are placed by the order's stored offset, and a point
/// off the map stores a negative one** (item 5610, `docs/RECGAME.md` §246).
/// `go_around_building@005fc350` reads the shorts `+0x4c`/`+0x4e` that
/// `add_move_facing_order@005e55c0` wrote as `x - (x / 0x300) * 0x300`, a
/// division that truncates: a `y` of −120 is −120 in its block and not 648,
/// and half its tile part is −60 and not 36. Row 2033's Transport Freighter
/// `2/63`, ordered to (7800, −120), took its near node at (17004, 11316) in
/// the original and 96 south of it, at (17004, 11412), in ours.
///
/// **Made to fail on purpose**: with the offset taken from `dest` by
/// `rem_euclid`, the node is 96 further south.
#[test]
fn a_detour_toward_a_point_off_the_map_is_placed_by_the_order_s_own_offset() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let _ = city_at(&mut sim, &t, 0, 24, 30);
    // The barracks stands across the line north.
    let b = sim
        .place_building(0, t.barracks, tile_pos(24, 20))
        .expect("open ground");
    finish(&mut sim, b);
    let u = spawn(&mut sim, 0, citizen, tile_pos(24, 24));
    let lane = sim.units[u].pos.tile();
    sim.order_move(u, Pos::new(24 * TILE + TILE / 2, -120));
    let made = match sim.current_order(u).expect("an order").body {
        orders::Body::Move(m) => m,
        ref o => panic!("a move, not {o:?}"),
    };
    assert_eq!((made.dest.y, made.off.1), (-120, -120), "the stored short");
    sim.tick();
    let path = &sim.units[u].path;
    assert!(path.len() > 1, "a detour was pushed: {path:?}");
    let top = *path.last().expect("a waypoint");
    assert_ne!(top.to.tile().x, lane.x, "it leaves the line: {top:?}");
    // The node's lane is the row the unit's march stopped in, off its low
    // corner by 0x30 and half the offset's tile part.
    assert_eq!(
        (top.to.y - 0x30 + 60).rem_euclid(TILE),
        0,
        "half of -120 is -60, never half of 648 % 192: {top:?}"
    );
    assert_eq!(
        (top.to.x - 0x30 - i32::from(made.off.0) % TILE / 2).rem_euclid(TILE),
        0,
        "{top:?}"
    );
}

/// `Unit::find_path@005fb910`'s first test (item 1667): a unit whose own
/// tile has become one it may not stand on is moved to the nearest spot that
/// does and the call answers "plan" — the grid draw follows.
#[test]
fn a_unit_on_a_refusing_tile_is_moved_off_it_and_replans() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let u = spawn(&mut sim, 0, citizen, tile_pos(20, 20));
    let from = sim.units[u].pos;
    // A pond: water refuses a walker, and the nearest dry spot is a tile away.
    sim.world.set_tile_bits(from.tile(), tile::SURFACE_OCEAN);
    sim.trace.trace_phases = true;
    sim.order_move(u, tile_pos(24, 20));
    let mut grid = false;
    for _ in 0..8 {
        sim.tick();
        grid |= sim
            .trace
            .phase_marks
            .iter()
            .any(|(l, _)| l == orders::SITE_MOVE_GRID);
    }
    assert_ne!(
        sim.units[u].pos.tile(),
        from.tile(),
        "the unit is moved off the tile that refuses it"
    );
    assert!(grid, "and the call answers plan: the grid draw is spent");
}

/// **The pull-back lights the whole disc where it sets the unit down**
/// (item 5186). `find_path@005fb910:74` moves the unit with
/// `set_new_location(spot, 1, 0)`, and the half-cell test inside
/// `set_new_location@005f8d20:144` calls `update_seen(param_3 == 0)`, the
/// whole disc, whose `+0x164` relights `visible` for the players the unit
/// has attacked. Row 130 of the twentieth: who 2's Missile Cruiser `2/39`
/// (`visible` `0x80`), pulled back on 2549 from (9096, 50904) to
/// (9325, 51346), lit who 7's bit round the spot in theirs alone (run2359).
///
/// **Made to fail on purpose**: without the reveal in `relocate`, who 1's
/// bit is never written there.
#[test]
fn a_pulled_back_unit_relights_its_visible_disc_where_it_lands() {
    let mut sim = world_sim();
    assert!(sim.world.set_fog(vec![0; 32 * 32]));
    let t = install_types(&mut sim);
    let mut ty = UnitType {
        los: 8,
        ..citizen_type(t.village)
    };
    // `CIRCLE_RADIUS`, the index of the `visible` relight's disc.
    ty.combat.circle_radius = 2;
    let citizen = sim.add_unit_type(ty);
    let u = spawn(&mut sim, 0, citizen, tile_pos(20, 20));
    sim.units[u].visible = 1 << 1;
    // Off the `(frame + o) % 32` slot that clears `visible` (§9.3).
    sim.frame = 5;
    let from = sim.units[u].pos;
    // A pond three tiles across: the nearest dry spot is past the unit's
    // half-cell.
    for ty in 19..=21 {
        for tx in 19..=21 {
            sim.world
                .set_tile_bits(Pos::new(tx, ty), tile::SURFACE_OCEAN);
        }
    }
    sim.order_move(u, tile_pos(40, 20));
    for _ in 0..8 {
        sim.tick();
        if sim.units[u].pos.tile() != from.tile() {
            break;
        }
    }
    let fog = |p: Pos| (crate::vision::fog_of(p.x), crate::vision::fog_of(p.y));
    let to = fog(sim.units[u].pos);
    assert_ne!(to, fog(from), "pulled back across a half-cell");
    assert!(
        sim.world.seen(to.0, to.1).is_some_and(|v| v & 0b10 != 0),
        "who=1's bit on the spot the pull-back set the unit down on: {:?}",
        sim.world.seen(to.0, to.1)
    );
}

/// The other half of the same mechanic: an obstacle the edge walk cannot
/// get past **gives up**, and giving up is what spends the draw.
///
/// A wall of barracks from the top of the map to the bottom leaves the walk
/// nothing to find in either direction; it runs off the map both ways,
/// `path_recursion` is pinned at ten, and `do_move` rolls its `% 5` grid
/// threshold exactly as it did before any of this existed.
#[test]
fn a_wall_with_no_way_round_gives_up_and_pays_the_grid_draw() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    // A mountain ridge from the top of the map to the bottom. The trigger
    // is `invalid_loc`, not a building, so terrain exercises the same
    // branch and needs no territory to stand in.
    for ty in 0..sim.world.height() * world::TILES_PER_CELL {
        sim.world
            .set_tile_bits(Pos::new(24, ty), tile::OBJECT_MOUNTAIN);
    }
    let u = spawn(&mut sim, 0, citizen, tile_pos(20, 20));
    sim.trace.trace_phases = true;
    sim.order_move(u, tile_pos(28, 20));
    sim.tick();
    assert!(
        sim.trace
            .phase_marks
            .iter()
            .any(|(l, _)| l == orders::SITE_MOVE_GRID),
        "no way round: the grid draw is the original's answer too"
    );
    // And the ridge holds: nothing walks through it, and the walk that
    // cannot get round it never reaches the goal.
    for _ in 0..300 {
        sim.tick();
        assert!(sim.units[u].pos.tile().x < 24, "through the ridge");
    }
    assert!(!sim.units[u].orders.is_empty(), "still trying");
}

/// **`find_gather_spot`'s region is `get_tregion`'s, the coastal-refined
/// one** (item 3335, `docs/AI.md` §271): a unit on the ocean tile of a
/// coastal cell — a citizen turned barge beside the Dock it built — is in
/// the cell's `region2`, the sea, and a camp on the land beside it is in
/// no region the search accepts. The plain cell region calls the same tile
/// land, and sent run970e's `1/77` to gather on 14594.
#[test]
fn a_unit_on_a_coastal_cell_s_water_gathers_nowhere_on_the_land() {
    fn found(coastal: bool) -> bool {
        let mut sim = world_sim();
        let sea = sim
            .world
            .fill_region(Terrain::Sea, Cell::new(15, 15), Cell::new(15, 15));
        let t = install_types(&mut sim);
        let camp = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        city_at(&mut sim, &t, 0, 30, 30);
        sim.plant_camp_forest(tile_pos(24, 30));
        let wood = sim.place_building(0, camp, tile_pos(24, 30)).unwrap();
        finish(&mut sim, wood);
        sim.buildings[wood].gather_max = Some(4);
        let l = &mut sim.economy.ledgers[0];
        l.cap = [70 * economy::RATE_SCALE; economy::RESOURCES];
        l.income = [0; economy::RESOURCES];
        l.over_cap = [economy::OverCap::Under; economy::RESOURCES];

        let here = Cell::new(7, 7);
        if coastal {
            let mut d = sim.world.cell_data(here);
            d.flags |= 0x100;
            d.region2 = Some(sea);
            sim.world.set_cell_data(here, d);
            sim.world
                .set_tile_field(here.centre_tile(), tile::SURFACE, tile::SURFACE_OCEAN);
        }
        let t = here.centre_tile();
        let u = spawn(&mut sim, 0, citizen, tile_pos(t.x, t.y));
        let range = sim.tables.tuning.unit_gather_respond_range * TILE;
        sim.find_gather_spot(u, range)
    }
    assert!(found(false), "on land the camp is found");
    assert!(!found(true), "on the coastal cell's water it is not");
}

/// **`find_gather_spot` scores the headroom under the commerce cap, not the
/// distance** — `docs/ORDERS.md` §6.6, and the whole of queue item 70.
///
/// The numerator is `Σ_g resource_cap[g] − income[g]` over the goods the
/// leader has and the building gathers, so two candidates that land in the
/// same distance bucket are separated entirely by which good the player is
/// further from maxing. run10's frame 321 is exactly that shape: the AI's
/// ninth citizen stands 1,958 from a Woodcutter's Camp and 2,041 from a
/// farm, both `/ 0xc0 == 10`, and the original takes the farm.
///
/// Here the geometry is made a dead heat on purpose — one gather building
/// six tiles east, one six tiles west — so nothing but the ledger can
/// decide, and the choice flips when the ledger does.
#[test]
fn a_citizen_gathers_where_the_cap_has_the_most_room_left() {
    fn pick(food_income: i32, timber_income: i32, timber_over_cap: bool) -> Option<Ident> {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let camp = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        city_at(&mut sim, &t, 0, 30, 30);

        // Six tiles either way: `vector_dist` is 1,152 to both, and
        // `1152 / 0xc0 + 2` is 8 for both. The distance term cancels.
        let farm = sim.place_building(0, t.farm, tile_pos(36, 30)).unwrap();
        sim.plant_camp_forest(tile_pos(24, 30));
        let wood = sim.place_building(0, camp, tile_pos(24, 30)).unwrap();
        for b in [farm, wood] {
            finish(&mut sim, b);
            // The camp's own slot count is the map survey (`gather.rs`) and
            // there are no trees here; the search only asks for room.
            sim.buildings[b].gather_max = Some(4);
        }

        let food = economy::Resource::Food.index();
        let timber = economy::Resource::Timber.index();
        let l = &mut sim.economy.ledgers[0];
        l.cap = [70 * economy::RATE_SCALE; economy::RESOURCES];
        l.income = [0; economy::RESOURCES];
        l.income[food] = food_income;
        l.income[timber] = timber_income;
        l.over_cap = [economy::OverCap::Under; economy::RESOURCES];
        if timber_over_cap {
            l.over_cap[timber] = economy::OverCap::At;
        }

        let u = spawn(&mut sim, 0, citizen, tile_pos(30, 30));
        // The range the caller passes; both candidates are well inside it.
        let range = sim.tables.tuning.unit_gather_respond_range * TILE;
        if !sim.find_gather_spot(u, range) {
            return None;
        }
        match sim.units[u].orders.front().map(|o| &o.body) {
            Some(Body::Gather(g)) => Some(sim.building_ident(g.building)),
            other => panic!("a gather order was expected, got {other:?}"),
        }
    }

    // Timber further from its cap than food: the camp, which is also the
    // building the walk-order tie would have given anyway.
    assert_eq!(
        pick(600, 100, false),
        Some(Ident::Woodcutter),
        "the good with the most headroom wins"
    );
    // Food further from its cap: the farm, at the same distance. This is
    // the row a distance-only score could never produce.
    assert_eq!(
        pick(100, 600, false),
        Some(Ident::Farm),
        "and it wins from the other side too"
    );
    // A good already over its cap contributes nothing at all — not a
    // smaller number, nothing — so its building drops out of the search
    // even though it is the nearer half of a dead heat.
    assert_eq!(
        pick(600, 100, true),
        Some(Ident::Farm),
        "an over-cap good takes its building out of the running"
    );
    // And with every good at its cap there is no positive score anywhere:
    // `local_20` starts at 0 and the comparison is strict, so the search
    // finds nothing rather than falling back on the nearest.
    assert_eq!(
        pick(70 * economy::RATE_SCALE, 70 * economy::RATE_SCALE, false),
        None,
        "a zero score is not a candidate"
    );
}

/// **`find_gather_spot` walks the owner's objects by `o`, so a tie goes to
/// the lower `o`** (item 5069, `docs/RECGAME.md` §20.5.5): the original's
/// loop is `objects[who][i]` from `obj_base[1]` up (`005f5170`) and keeps
/// its best on a strict `<`. A reused `o` puts a building in a later slot
/// than one with a higher `o`; run2059's who 2 Farm 2035 (slot 116) and
/// Farm 2050 (slot 113) both score 37 for the Citizen `2/169` on 22938, and
/// the original takes 2035.
///
/// Two farms six tiles either side of the citizen, a dead heat, with the
/// `o` written across the slots both ways: the lower `o` wins each time,
/// whichever slot it sits in.
#[test]
fn a_tied_gather_spot_goes_to_the_lower_o_whatever_its_slot() {
    fn pick(west_o: i16, east_o: i16) -> i16 {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        city_at(&mut sim, &t, 0, 30, 30);
        let west = sim.place_building(0, t.farm, tile_pos(24, 30)).unwrap();
        let east = sim.place_building(0, t.farm, tile_pos(36, 30)).unwrap();
        assert!(west < east, "the west farm takes the lower slot");
        for (b, o) in [(west, west_o), (east, east_o)] {
            finish(&mut sim, b);
            sim.buildings[b].gather_max = Some(4);
            sim.buildings[b].index = o;
        }
        let l = &mut sim.economy.ledgers[0];
        l.cap = [70 * economy::RATE_SCALE; economy::RESOURCES];
        l.income = [0; economy::RESOURCES];
        l.over_cap = [economy::OverCap::Under; economy::RESOURCES];
        // Midway between the two farms' own points: the distance term ties.
        let (w, e) = (sim.buildings[west].pos, sim.buildings[east].pos);
        let u = spawn(&mut sim, 0, citizen, Pos::new((w.x + e.x) / 2, w.y));
        let range = sim.tables.tuning.unit_gather_respond_range * TILE;
        assert!(sim.find_gather_spot(u, range), "a farm is found");
        match sim.units[u].orders.front().map(|o| &o.body) {
            Some(Body::Gather(g)) => sim.buildings[g.building].index,
            other => panic!("a gather order was expected, got {other:?}"),
        }
    }
    assert_eq!(pick(2035, 2050), 2035, "the lower o in the lower slot");
    assert_eq!(pick(2050, 2035), 2035, "the lower o in the higher slot");
}

/// **A walk goes in front of the order that issued it, and the order is
/// still the order** (`docs/ORDERS.md` §6.4).
///
/// `Unit::do_non_flat_gather` is handed a pointer to the `GatherOrder` and
/// keeps it for the whole function; `add_move_order(…, QUEUE_FIRST, …)`
/// only relinks the list head. So the `goto_build = 1` and `wait = 32` the
/// return-to-camp branch writes *after* it issues the walk land on the
/// gather order that is now second in the list — never on the move.
///
/// Writing the front instead was a silent no-op, and it cost the whole of
/// a woodcutter's working life: `0/2` on run33 finished its shift on frame
/// 426, reached its camp on 431, and with `goto_build` still 0 and `wait`
/// still −1 re-entered the same branch on 432 and every other frame after
/// it for the rest of the capture — a stand and a walk to the spot it was
/// already standing on, never an unload and never another tile. That
/// stand is where run33's word parted.
#[test]
fn the_return_walk_goes_in_front_of_the_gather_order_it_updates() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let camp = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
    let citizen = sim.add_unit_type(citizen_type(t.village));
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    city_at(&mut sim, &t, 0, 30, 30);
    sim.plant_camp_forest(tile_pos(24, 30));
    let wood = sim.place_building(0, camp, tile_pos(24, 30)).unwrap();
    finish(&mut sim, wood);
    sim.buildings[wood].gather_max = Some(4);
    // Out at a tree, five tiles from the camp, with the shift just over:
    // `goto_build == 0` and `wait < 0` is "return to the camp".
    let u = spawn(&mut sim, 0, citizen, tile_pos(30, 30));
    sim.add_gather_order(u, wood, orders::QueuePos::Last, false);
    let Some(Body::Gather(g)) = sim.units[u].orders.front_mut().map(|o| &mut o.body) else {
        panic!("the gather order");
    };
    g.goto_build = false;
    g.been_there = true;
    g.wait = -1;
    g.tile = Some(Pos::new(31, 30));

    sim.work(u, 0);

    // The walk is in front, and it is a carrying one.
    assert!(
        sim.units[u]
            .orders
            .front()
            .is_some_and(orders::Order::is_move),
        "the return walk goes in front: {:?}",
        sim.units[u].orders
    );
    assert_eq!(sim.units[u].carry, orders::CARRY_WITH_WOOD);
    // And the two fields behind it are the gather order's, not the move's.
    let g = sim.units[u]
        .orders
        .iter()
        .find_map(|o| match o.body {
            Body::Gather(g) => Some(g),
            _ => None,
        })
        .expect("the gather order is still there");
    assert!(g.goto_build, "goto_build was written to the walk instead");
    assert_eq!(g.wait, 32, "wait was written to the walk instead");
}

/// **A dock, a market or a temple is a wealth gather slot, and the first of
/// them past the mark pays thirty** (`docs/ECONOMY.md`, "The wealth slot,
/// and the thirty it pays" — `Build::activate@00623e20` line 590).
///
/// The block reads and writes `gather_slots[2]` and `gather_slots_high[2]`
/// — `LeaderData +0x8ac` and `+0x8dc`, which are those two array entries
/// and not the separate counters they were once read as. So the shape is
/// the gather block's: claim always, pay only past the high-water mark, and
/// never at frame 0.
#[test]
fn a_dock_a_market_and_a_temple_each_claim_a_wealth_slot() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let dock = sim.add_build_type(bt(Ident::Dock, None, "jam", 4, 4, 420, 1200, 0));
    city_at(&mut sim, &t, 0, 32, 32);
    let w = economy::Resource::Wealth.index();
    sim.economy.ledgers[0].bucket[w] = 0;
    sim.frame = 1;

    // The market is the first: one slot, and thirty wealth for it.
    let m = sim.place_building(0, t.market, tile_pos(20, 20)).unwrap();
    finish(&mut sim, m);
    assert_eq!(sim.economy.ledgers[0].gather_slots[w], 1);
    assert_eq!(sim.economy.ledgers[0].gather_slots_high[w], 1);
    assert_eq!(sim.economy.ledgers[0].bucket[w], 30);

    // A temple and a dock are the same kind, and each is past the mark.
    let te = sim.place_building(0, t.temple, tile_pos(20, 28)).unwrap();
    finish(&mut sim, te);
    // A dock wants water under it, which this bare world has none of, so
    // it is stood up the way the diff harness stands a dump's own
    // buildings: `Build::init` then `Build::activate`.
    let d = sim.init_build(0, dock, tile_pos(44, 20), false);
    sim.activate(d, false, true);
    assert_eq!(sim.economy.ledgers[0].gather_slots[w], 3);
    assert_eq!(sim.economy.ledgers[0].bucket[w], 90);

    // A library is not, and neither is a farm.
    let l = sim.place_building(0, t.library, tile_pos(44, 28)).unwrap();
    finish(&mut sim, l);
    assert_eq!(
        sim.economy.ledgers[0].gather_slots[w], 3,
        "a library is not a slot"
    );
    assert_eq!(sim.economy.ledgers[0].bucket[w], 90);

    // `Build::close` gives the slot back; the mark stands, so the rebuild
    // is free of bonus. That is the whole point of the high-water pair.
    sim.disband_building(te, true);
    assert_eq!(sim.economy.ledgers[0].gather_slots[w], 2);
    assert_eq!(sim.economy.ledgers[0].gather_slots_high[w], 3);
    sim.economy.ledgers[0].bucket[w] = 0;
    let te2 = sim.place_building(0, t.temple, tile_pos(20, 28)).unwrap();
    finish(&mut sim, te2);
    assert_eq!(sim.economy.ledgers[0].gather_slots[w], 3);
    assert_eq!(
        sim.economy.ledgers[0].bucket[w], 0,
        "a rebuild is not a new slot"
    );
}

/// **And at frame 0 the slot is claimed and nothing is paid** — the same
/// gate the gather bonuses take, which is what keeps a dump's own starting
/// market from paying. run59's human is the record: a Market it was handed
/// at setup, `gather_slots[wealth]` 1, and a wealth bucket that never saw
/// the thirty.
#[test]
fn a_market_stood_up_at_frame_zero_claims_its_slot_and_pays_nothing() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    city_at(&mut sim, &t, 0, 32, 32);
    let w = economy::Resource::Wealth.index();
    sim.economy.ledgers[0].bucket[w] = 0;
    assert_eq!(sim.frame, 0);

    let m = sim.place_building(0, t.market, tile_pos(20, 20)).unwrap();
    finish(&mut sim, m);
    assert_eq!(sim.economy.ledgers[0].gather_slots[w], 1);
    assert_eq!(
        sim.economy.ledgers[0].gather_slots_high[w], 1,
        "the mark still rises"
    );
    assert_eq!(sim.economy.ledgers[0].bucket[w], 0);
}

/// **The carrying walk is `unit_masks & 0x78000000`, not the order.**
///
/// `Guy::set_anim`'s walk arm reads four bits off the unit and nothing else
/// (`005db61f`–`005db665`); `Unit::do_non_flat_gather` is the only writer,
/// and it sets one on each walk it issues. This crate had been deriving the
/// slot from the gather order's `goto_build`, which made the citizen's very
/// first walk to its camp — issued by `find_gather_spot`, before
/// `do_non_flat_gather` has ever run — a `CHAR_WALK_WITH_WOOD`. The
/// original plays that walk as the plain `CHAR_WALK` and takes the arrival
/// stand at the end of it, which is a draw (`docs/ANIM.md` §4.4); run33's
/// `1/7` carries `unit_masks 262146` on the frame it arrives, and the two
/// sides parted on frame 232 over exactly that.
#[test]
fn the_carrying_walk_comes_off_the_mask_and_not_off_goto_build() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let camp = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
    let citizen = sim.add_unit_type(citizen_type(t.village));
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    city_at(&mut sim, &t, 0, 30, 30);
    sim.plant_camp_forest(tile_pos(24, 30));
    let wood = sim.place_building(0, camp, tile_pos(24, 30)).unwrap();
    finish(&mut sim, wood);
    sim.buildings[wood].gather_max = Some(4);
    let u = spawn(&mut sim, 0, citizen, tile_pos(30, 30));
    sim.add_gather_order(u, wood, orders::QueuePos::Last, false);

    // The order says it is heading to the building; the mask is clear, so
    // the walk is the plain one and the arrival stand can fire.
    assert!(matches!(
        sim.units[u].orders.front().map(|o| &o.body),
        Some(Body::Gather(g)) if g.goto_build
    ));
    assert_eq!(sim.units[u].carry, 0);
    assert_eq!(sim.gather_walk(u), None);
    assert_eq!(sim.walk_for(u), crate::units::anim::WALK);

    // One bit at a time, in the order the walk arm tests them.
    for (bit, slot) in [
        (orders::CARRY_WITH_WOOD, crate::units::anim::WALK_WITH_WOOD),
        (orders::CARRY_TO_WOOD, crate::units::anim::WALK_TO_WOOD),
        (orders::CARRY_WITH_ORE, crate::units::anim::WALK_WITH_ORE),
        (orders::CARRY_TO_ORE, crate::units::anim::WALK_TO_ORE),
    ] {
        sim.units[u].carry = bit;
        assert_eq!(sim.gather_walk(u), Some(slot));
    }
    // Two at once — the walk out is only ever cleared by the arrival, so a
    // worker that has been both carries both, and `WALK_TO_WOOD` is asked
    // for first.
    sim.units[u].carry = orders::CARRY_WITH_WOOD | orders::CARRY_TO_WOOD;
    assert_eq!(sim.gather_walk(u), Some(crate::units::anim::WALK_TO_WOOD));
    sim.units[u].carry = orders::CARRY_WITH_ORE | orders::CARRY_TO_ORE;
    assert_eq!(sim.gather_walk(u), Some(crate::units::anim::WALK_TO_ORE));

    // And the job's end takes them with it (`kill_current_order:107`).
    sim.units[u].carry = orders::CARRY_WITH_WOOD;
    sim.kill_current_order(u);
    assert_eq!(sim.units[u].carry, 0);
}

/// **`Guy::move@005d9240`'s carrying-walk arm** (item 4097, `docs/ORDERS.md`
/// §6.11): a moving figure of a unit carrying a gather bit, whose action is
/// its gather order with `been_there`, bumps the order's live gather
/// building's `recharging` by one under the frame's `0x800` latch — past a
/// transit move in front of the order, and never from the standing arm.
#[test]
fn a_carrying_walk_bumps_its_camp_s_recharging_once_a_frame() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let camp = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
    let citizen = sim.add_unit_type(citizen_type(t.village));
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    city_at(&mut sim, &t, 0, 30, 30);
    sim.plant_camp_forest(tile_pos(24, 30));
    let wood = sim.place_building(0, camp, tile_pos(24, 30)).unwrap();
    finish(&mut sim, wood);
    sim.buildings[wood].gather_max = Some(4);
    let u = spawn(&mut sim, 0, citizen, tile_pos(30, 30));
    sim.add_gather_order(u, wood, orders::QueuePos::Last, false);
    let r = |sim: &Sim| {
        (
            sim.buildings[wood].recharging,
            sim.buildings[wood].gather_bumped,
        )
    };
    let start = sim.buildings[wood].recharging;
    // A new frame: `Build::process` has cleared the latch.
    sim.buildings[wood].gather_bumped = false;

    // No carry bit: the arm is not entered.
    sim.carrying_walk_bump(u);
    assert_eq!(r(&sim), (start, false), "no carry bit");
    // A carry bit, but the order has not been there.
    sim.units[u].carry = orders::CARRY_TO_WOOD;
    sim.carrying_walk_bump(u);
    assert_eq!(r(&sim), (start, false), "not been_there");
    // Been there: one, and the latch.
    if let Some(Body::Gather(g)) = sim.units[u].orders.front_mut().map(|o| &mut o.body) {
        g.been_there = true;
    }
    sim.carrying_walk_bump(u);
    assert_eq!(r(&sim), (start + 1, true), "the bump");
    sim.carrying_walk_bump(u);
    assert_eq!(r(&sim), (start + 1, true), "once a frame");

    // A transit move in front of the gather: the action is still the
    // gather (`get_action` walks past it).
    sim.buildings[wood].gather_bumped = false;
    sim.add_move_order(
        u,
        tile_pos(27, 30),
        orders::MoveKind::MoveTo,
        orders::QueuePos::First,
        false,
    );
    sim.carrying_walk_bump(u);
    assert_eq!(r(&sim), (start + 2, true), "past a transit move");

    // Through `Guy::move`'s two halves: the standing arm writes nothing,
    // the moving arm bumps.
    if sim.units[u].guys.is_empty() {
        sim.units[u].guys.push(crate::units::anim::Guy::fresh(-1));
    }
    sim.buildings[wood].gather_bumped = false;
    sim.guy_follow_anim(u, 0, true, true);
    assert_eq!(r(&sim), (start + 2, false), "the standing arm");
    sim.guy_follow_anim(u, 0, false, true);
    assert_eq!(r(&sim), (start + 3, true), "the moving arm");

    // A dead building takes nothing.
    sim.buildings[wood].gather_bumped = false;
    sim.buildings[wood].alive = false;
    sim.carrying_walk_bump(u);
    assert_eq!(r(&sim), (start + 3, false), "a dead camp");
}

/// `Build::activate`'s tail (`docs/ECONOMY.md`, "What a finished gather
/// building pays"): the slots join the leader's count, and only the part of
/// them past the high-water mark is paid for. So the first farm of a game is
/// worth twenty food and a farm rebuilt where one was razed is worth nothing,
/// which is what run40 measures — the AI's fourth farm on frame 166 is the
/// twenty of the thirty-two it was short.
#[test]
fn a_finished_farm_pays_once_and_a_rebuilt_one_pays_nothing() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    // Frame 0 is the setup path and pays nothing whatever is finished on it.
    sim.frame = 1;
    for l in &mut sim.economy.ledgers {
        l.gather_slots = [0; economy::RESOURCES];
        l.gather_slots_high = [0; economy::RESOURCES];
    }
    let food = |s: &Sim| s.economy.ledgers[0].bucket[0];
    let bonus = sim.tables.tuning.food_bonus_for_farm;

    let before = food(&sim);
    let farm = sim.place_building(0, t.farm, tile_pos(40, 32)).unwrap();
    finish(&mut sim, farm);
    assert_eq!(
        sim.economy.ledgers[0].gather_slots[0], 1,
        "a flat type has one slot"
    );
    assert_eq!(sim.economy.ledgers[0].gather_slots_high[0], 1);
    assert_eq!(food(&sim) - before, bonus, "FOOD_BONUS_FOR_FARM, once");

    // A second farm is a second slot, so it pays again.
    let before = food(&sim);
    let second = sim.place_building(0, t.farm, tile_pos(44, 36)).unwrap();
    finish(&mut sim, second);
    assert_eq!(sim.economy.ledgers[0].gather_slots[0], 2);
    assert_eq!(food(&sim) - before, bonus);

    // Raze one and rebuild it: `Build::close` gives the slot back, the
    // high-water does not fall, and the rebuild is free of bonus.
    sim.disband_building(second, true);
    assert_eq!(
        sim.economy.ledgers[0].gather_slots[0], 1,
        "the slot goes back"
    );
    let before = food(&sim);
    let third = sim.place_building(0, t.farm, tile_pos(44, 36)).unwrap();
    finish(&mut sim, third);
    assert_eq!(sim.economy.ledgers[0].gather_slots[0], 2);
    assert_eq!(
        sim.economy.ledgers[0].gather_slots_high[0], 2,
        "the mark does not fall"
    );
    assert_eq!(
        food(&sim) - before,
        0,
        "a slot the player has held before pays nothing"
    );
}

/// **A nation power needs "a starting town or a city"** (twenty-fourth
/// pass, group 22): `has_tribe_bonus@006e1370` returns 0 when the lobby's
/// starting town is nomad *and* `city_num == 0`. The lobby's starting town
/// alone opens the gate; in a nomad lobby the first city founded opens it and
/// the last one closed shuts it, each recomputing the cached flags.
#[test]
fn a_nomad_has_no_power_between_its_cities() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.ai.lobby.starting_town = 0;
    sim.sync_setup_from_lobby();
    assert!(!sim.tables.setup.starting_town);
    assert!(!sim.tech[0].has_city, "no city yet");
    sim.set_tribe(0, 11);
    assert!(
        !sim.cities.nation[0].british,
        "a nomad with no city: no power"
    );
    let (_, village) = city_at(&mut sim, &t, 0, 32, 32);
    assert!(
        sim.cities.nation[0].british,
        "the first city opens the gate"
    );
    sim.close_building(village, false);
    assert!(
        !sim.cities.nation[0].british,
        "the last city closed shuts it"
    );
    // And a starting town is the other half: no city, still a power.
    sim.ai.lobby.starting_town = 2;
    sim.sync_setup_from_lobby();
    sim.refresh_nation_powers(0);
    assert!(sim.cities.nation[0].british);
}

/// **The next city gives a Spaniard the map again** (item 5745,
/// `docs/RECGAME.md` §192): `Build::activate@00623e20:509` raises
/// `leader_flags & 0x1000` on the count the new city is in, so a Nomad's
/// first raises it. `fix_tech_flags@006d2480` takes it at a technology lost;
/// a Farm finished leaves it down (run on five packets), the next city
/// raises it (row 2087, run3072), and another nation's raises nothing. A
/// stored bit: the last city closed leaves it.
#[test]
fn the_next_city_gives_a_spaniard_the_map_again() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = tech::TechTree::new();
    for n in 0..3 {
        let line = tech::Line::Science;
        let kind = tech::Kind::Epoch { line, level: n };
        tree.add(tech::TypeDef::new("science", kind));
    }
    sim.set_tech_tree(tree);
    sim.ai.lobby.starting_town = 0;
    sim.sync_setup_from_lobby();
    sim.set_tribe(0, crate::cities::nations::power::SPANISH as i64);
    sim.set_tribe(1, crate::cities::nations::power::FRENCH as i64);
    // Two cities: past the limit a bare tree allows.
    sim.tech[0].epoch[tech::Line::Civic as usize] = 3;
    let map = |s: &Sim| [0, 1].map(|w| s.sees_every_cell_bit(w));
    assert_eq!(map(&sim), [false, false], "a Nomad, no city");
    let (_, first) = city_at(&mut sim, &t, 0, 32, 32);
    assert_eq!(map(&sim), [true, false], "its first city");
    let mut nomad = sim.clone();
    nomad.close_building(first, false);
    assert!(!nomad.tech[0].has_city);
    assert_eq!(map(&nomad), [true, false], "its last city closed");
    for w in [0, 1] {
        sim.set_leader_epoch(w, 3, 2);
        sim.set_leader_epoch(w, 3, 1);
    }
    assert_eq!(map(&sim), [false, false], "a level lost");
    let farm = sim.add_building(0, tile_pos(36, 36), 1);
    sim.buildings[farm].ty = Some(t.farm);
    sim.activate(farm, false, true);
    assert_eq!(map(&sim), [false, false], "a Farm finished");
    city_at(&mut sim, &t, 1, 56, 56);
    assert_eq!(map(&sim), [false, false], "another leader's city");
    city_at(&mut sim, &t, 0, 8, 8);
    assert_eq!(map(&sim), [true, false], "the next city");
}

/// **A city's site closed unfinished computes its owner's cap** (item 5727,
/// `docs/RECGAME.md` §287): `Build::close@00628980:209` calls `calc_pop_cap`
/// for the whole city lineage, built or not. A Nomad's 0 becomes the level's
/// row, a cap a lost level left standing falls, and the other leader's stands.
/// A Fort's site, no city, computes nothing. A reading: no take holds it.
#[test]
fn a_city_site_closed_unfinished_computes_the_cap() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let row = sim.tables.tuning.pop_cap[0];
    let mut closed = |ty: usize, before: i32| {
        let b = sim
            .place_building(0, ty, tile_pos(32, 32))
            .expect("a site on open ground");
        assert!(!sim.buildings[b].active);
        for m in &mut sim.roster.muster {
            m.cap = before;
        }
        sim.close_building(b, false);
        [0, 1].map(|w: usize| sim.roster.muster[w].cap)
    };
    assert_eq!(closed(t.fort, 75), [75, 75], "no city");
    assert_eq!(closed(t.village, 0), [row, 0], "a Nomad's first site");
    assert_eq!(closed(t.village, 75), [row, 75], "a stale cap");
}

/// **A nation's first city is a Large City in a Nomad start** (item 5533,
/// row 2021 of the thirty-eighth, `docs/RECGAME.md`):
/// `Build::activate@00623e20` raises `city_num` by one before it asks for
/// bonus `0xe` and lowers it after, so `has_tribe_bonus`' city gate is open
/// for the city that is finishing. run2871's `6/2000` reads `type` 415 on
/// 1348 with no city before it. "No Nation Powers" and a capture keep the
/// Small City, and the raise does not outlive the head.
#[test]
fn a_nomad_chinese_first_city_is_a_large_city() {
    let first = |powers: bool, captured: bool, tribe: i64| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.ai.lobby.starting_town = 0;
        sim.ai.lobby.no_nation_powers = !powers;
        sim.sync_setup_from_lobby();
        sim.tables.tuning.chinese_large_cities = 1;
        sim.set_tribe(0, tribe);
        assert!(!sim.cities.nation[0].chinese, "no city, no power");
        let b = sim
            .place_building(0, t.village, tile_pos(32, 32))
            .expect("the first city is a foothold");
        if captured {
            sim.activate(b, true, false);
        } else {
            finish(&mut sim, b);
        }
        assert_eq!(sim.city_num(0), 1);
        assert_eq!(
            sim.cities.nation[0].chinese,
            powers && tribe == 14,
            "the city stands: the cache is the tree's answer"
        );
        let large = sim.buildings[b].ty == Some(t.town);
        assert!(large || sim.buildings[b].ty == Some(t.village));
        sim.calc_wall_stats(0);
        (large, sim.buildings[b].hits, sim.ai.ai[0].census.pop)
    };
    assert_eq!(first(true, false, 14), (true, 2500, 3), "a Large City");
    assert_eq!(first(false, false, 14), (false, 1200, 1), "no powers");
    assert_eq!(first(true, true, 14), (false, 1200, 1), "captured");
    assert_eq!(first(true, false, 11), (false, 1200, 1), "the British");
}

/// The head's raise is taken back whole: a building that is no city, or a
/// city's own head before its record is made, leaves a nomad's gate shut.
#[test]
fn the_activation_head_s_city_count_is_lowered_again() {
    use crate::cities::activate::{SimHead, activate_head_steps};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.ai.lobby.starting_town = 0;
    sim.sync_setup_from_lobby();
    sim.tables.tuning.chinese_large_cities = 1;
    sim.set_tribe(0, 14);
    let b = sim
        .place_building(0, t.village, tile_pos(32, 32))
        .expect("the first city is a foothold");
    activate_head_steps(&mut SimHead::new(&mut sim, b, 0), 0, 0, 1);
    assert_eq!(sim.buildings[b].ty, Some(t.town), "converted");
    assert!(!sim.tech[0].has_city, "no record yet: the count is 0 again");
    assert!(!sim.cities.nation[0].chinese, "and the gate is shut");
}

/// **The caps ask the nation's bonus every frame** (item 5539, row 2021 of
/// the thirty-eighth on 1663, `docs/RECGAME.md` §70):
/// `Leader::gather@006ce280:58` runs `calc_resource_caps@006ce900` outside
/// the reassembly gate, and its four nation arms call `has_tribe_bonus`
/// themselves. A nomad's first city completes and the very next frame caps
/// by the bonus, whatever frame its rate is next assembled on.
#[test]
fn a_nomad_s_first_city_opens_its_nation_s_cap_on_the_next_frame() {
    use crate::economy::Resource;
    let caps = |tribe: i64| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.ai.lobby.starting_town = 0;
        sim.sync_setup_from_lobby();
        sim.set_tribe(0, tribe);
        let b = sim
            .place_building(0, t.village, tile_pos(32, 32))
            .expect("the first city is a foothold");
        while !sim.holdings_due(0, sim.frame) {
            sim.tick();
        }
        sim.tick();
        let before = sim.economy.ledgers[0].cap;
        finish(&mut sim, b);
        // The frame under test is not a reassembly's: the copy is stale.
        sim.economy.ledgers[0].dirty = false;
        assert!(!sim.holdings_due(0, sim.frame));
        sim.tick();
        (before, sim.economy.ledgers[0].cap)
    };
    let t = Tuning::RON;
    for (tribe, good, percent) in [
        (7, Resource::Food, t.egyptian_food_commerce),
        (10, Resource::Timber, t.french_timber_commerce),
        (2, Resource::Wealth, t.inca_wealth_cap),
        (11, Resource::Metal, t.british_commerce),
    ] {
        let (before, after) = caps(tribe);
        let (i, base) = (good.index(), t.commerce_cap[0]);
        assert_eq!(before[i], base * 16, "tribe {tribe}: no city, no bonus");
        assert_eq!(
            after[i],
            base * (100 + percent) / 100 * 16,
            "tribe {tribe}: the city stands"
        );
    }
}

/// **The Dutch interest asks every frame too**: `do_gather@006ce450:117`
/// calls `has_tribe_bonus(0x16)` itself, so a Dutch nomad's stockpile earns
/// from the frame after its first city completes.
#[test]
fn a_dutch_nomad_s_interest_starts_the_frame_after_its_first_city() {
    let i = crate::economy::Resource::Timber.index();
    let earned = |tribe: i64| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.ai.lobby.starting_town = 0;
        sim.sync_setup_from_lobby();
        sim.set_tribe(0, tribe);
        let b = sim
            .place_building(0, t.village, tile_pos(32, 32))
            .expect("the first city is a foothold");
        while !sim.holdings_due(0, sim.frame) {
            sim.tick();
        }
        sim.tick();
        let before = sim.economy.ledgers[0].income[i];
        finish(&mut sim, b);
        sim.economy.ledgers[0].dirty = false;
        assert!(!sim.holdings_due(0, sim.frame));
        sim.tick();
        sim.economy.ledgers[0].income[i] - before
    };
    assert_eq!(earned(11), 0, "the British earn no interest");
    assert!(earned(22) > 0, "the Dutch do, from the next frame");
}

/// **A first city is worn before its nation's bonus opens** (item 5539, row
/// 2021 on 1683, `docs/RECGAME.md` §70): `Build::activate@00623e20` counts
/// the city (`:503`) after `Cities::init_city` and `City::find_buildings`
/// (`:479`, `:482`), so an Indian nomad's first city wears its site values
/// at the radius without `INDIANS_CITY_RADIUS`, and a second city, or a
/// first one in a lobby with a starting town, at the radius with it.
#[test]
fn an_indian_nomad_s_first_city_is_worn_without_the_bonus() {
    let worn = |town: i32, tribe: i64, first: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.ai.lobby.starting_town = town;
        sim.sync_setup_from_lobby();
        // Four tiles are one cell's ring.
        sim.tables.tuning.indians_city_radius = 4;
        sim.set_tribe(0, tribe);
        if !first {
            let _ = city_at(&mut sim, &t, 0, 8, 8);
        }
        for y in 0..16 {
            for x in 0..16 {
                let cell = Cell::new(x, y);
                let mut d = sim.world.cell_data(cell);
                d.val = 64;
                sim.world.set_cell_data(cell, d);
            }
        }
        let b = sim.init_build(0, t.village, tile_pos(40, 40), false);
        sim.activate(b, false, true);
        assert!(sim.buildings[b].active, "the city completes");
        assert_eq!(sim.cities.nation[0].indians, tribe == 21, "open after it");
        (0..16)
            .flat_map(|y| (0..16).map(move |x| Cell::new(x, y)))
            .map(|c| i32::from(sim.world.cell_data(c).val))
            .sum::<i32>()
    };
    let (plain, wide) = (worn(2, 11, true), worn(2, 21, true));
    assert!(wide < plain, "a wider disk wears more: {wide} {plain}");
    assert_eq!(worn(0, 21, true), plain, "a nomad's first");
    assert_eq!(worn(0, 21, false), wide, "a nomad's second");
}

/// **A first city is searched before its nation's bonus opens** (item 5549;
/// `Build::activate@00623e20:482` ahead of `:503`): an Indian nomad's first
/// city takes in a cityless building of its own out to `CITY_CENTER_RADIUS`,
/// where a second one, or a first in a lobby with a starting town, reaches
/// `INDIANS_CITY_RADIUS` further. The original run on 20 and 6: 20, 26, 26,
/// a Briton 20 always (the pass of 2026-12-22, reader B's B9).
#[test]
fn an_indian_nomad_s_first_city_is_searched_without_the_bonus() {
    let reach = |town: i32, tribe: i64, first: bool| {
        let joins = |tiles: i32| {
            let mut sim = world_sim();
            let t = install_types(&mut sim);
            sim.ai.lobby.starting_town = town;
            sim.sync_setup_from_lobby();
            sim.tables.tuning.city_center_radius = 20;
            sim.tables.tuning.indians_city_radius = 6;
            sim.set_tribe(0, tribe);
            if !first {
                let _ = city_at(&mut sim, &t, 0, 8, 56);
            }
            let m = sim.init_build(0, t.market, tile_pos(48 - tiles, 12), false);
            sim.activate(m, false, true);
            assert_eq!(sim.buildings[m].city, None, "no city covers it");
            let b = sim.init_build(0, t.village, tile_pos(48, 12), false);
            sim.activate(b, false, true);
            sim.buildings[m].city.is_some()
        };
        let far = (15..32)
            .rev()
            .find(|&d| joins(d))
            .expect("a near one joins");
        assert!((15..far).all(joins), "a disc, not a ring");
        far
    };
    assert_eq!(reach(0, 21, true), 20, "a nomad's first");
    assert_eq!(reach(0, 21, false), 26, "a nomad's second");
    assert_eq!(reach(2, 21, true), 26, "a first with a starting town");
    assert_eq!(reach(0, 11, false), 20, "no Indian");
}

/// **A Barracks-trained unit garrisons in a Siege Factory or a Factory**
/// (twenty-fourth pass, group 3): above patch version 3 the `WHERE ==
/// BARRACKS` arm of `can_garrison` admits Barracks, Stable, Auto Plant, Siege
/// Factory and Factory (`61d8d7..61d978`), not the first three only.
#[test]
fn a_barracks_unit_garrisons_in_a_siege_factory_and_a_factory() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let sf = sim.add_build_type(bt(Ident::SiegeFactory, None, "ean", 4, 4, 420, 1200, 10));
    let fac = sim.add_build_type(bt(Ident::Factory, None, "ean", 4, 4, 420, 1200, 10));
    let ut = sim.add_unit_type(hoplite_type(t.barracks));
    assert!(sim.can_garrison(ut, t.barracks));
    assert!(sim.can_garrison(ut, sf), "a Siege Factory takes it");
    assert!(sim.can_garrison(ut, fac), "and so does a Factory");
    assert!(!sim.can_garrison(ut, t.market), "a market still does not");
}

/// **The British arm of `train_time`'s tail** — `docs/PRODUCTION.md`,
/// "The tail's first caller".
///
/// Three tests inside one `has_tribe_bonus(0xb)`, and each is its own
/// `t * 100 / (K + 100)`: the sea domain at `BRITISH_SHIP_SPEED`, the
/// Bowmen root at `BRITISH_ARCHER_SPEED`, the anti-air root at
/// `BRITISH_AA_SPEED`. The shipped file makes the middle one **0**, so the
/// arm is live and inert at once — the assertion below is that a British
/// archer costs exactly what everyone else's does, which is the sort of
/// thing an implementation gets wrong by leaving the test out and looking
/// right.
///
/// The numbers are run58's own: a Fisherman is `JOB_TIME 94`, so the base
/// is 9,400, `UNIT_RATE_BASE` is 120 and the ramp's first step puts a
/// British player's target at **11,280 × 100 / 133 = 8,481** — the value
/// the AI's Dock `1/2010` caps at on frame 4461.
#[test]
fn the_british_ship_bonus_is_a_third_off_the_clock() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    // A Fisherman as the shipped row has it, and two land types beside it
    // that differ only in which lineage bit they carry.
    let mut fisher = citizen_type(t.barracks);
    fisher.times.job_time = 94;
    fisher.combat.domain = crate::territory::attrition::Domain::Sea;
    let fisher = sim.add_unit_type(fisher);
    let mut archer = citizen_type(t.barracks);
    archer.times.job_time = 94;
    archer.archer = true;
    let archer = sim.add_unit_type(archer);
    let mut aa = citizen_type(t.barracks);
    aa.times.job_time = 94;
    aa.anti_air = true;
    let aa = sim.add_unit_type(aa);

    // The nation power needs a city — `has_tribe_bonus`' own gate — and the
    // three types are made at the barracks beside it.
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.init_build(0, t.barracks, tile_pos(38, 32), false);
    finish(&mut sim, b);
    // Train jobs, not research ones: the availability bit is what puts a
    // type on the national side of the tail's partition at all.
    for ty in [fisher, archer, aa] {
        sim.roster.muster[0].researched[ty] = true;
    }
    // Each type is read on its own and put back: the target is recomputed
    // every frame, and the ramp has to see nothing of the type owned.
    let target = |sim: &mut Sim, ty: usize| {
        let slot = sim.queue_up(b, ty).expect("the barracks takes the order");
        let t = sim.queue_target(b, slot);
        sim.cancel(b, slot);
        t
    };

    // No nation: `JOB_TIME × 100`, through `UNIT_RATE_BASE` and a ramp with
    // nothing owned. All three types are the same row but for one bit.
    let plain = target(&mut sim, fisher);
    assert_eq!(plain, 11_280, "94 × 100 × UNIT_RATE_BASE / 100");
    assert_eq!(target(&mut sim, archer), plain);
    assert_eq!(target(&mut sim, aa), plain);

    // `tribe 11` is the British, and it is player 0 that gets it.
    sim.set_tribe(0, 11);
    assert!(
        sim.cities.nation[0].british,
        "the power needs a city, and there is one"
    );
    assert_eq!(
        target(&mut sim, fisher),
        8_481,
        "11280 × 100 / 133 — run58's frame 4461, to the hundredth"
    );
    assert_eq!(
        target(&mut sim, archer),
        plain,
        "BRITISH_ARCHER_SPEED ships as 0: the arm runs and changes nothing"
    );
    assert_eq!(
        target(&mut sim, aa),
        8_481,
        "BRITISH_AA_SPEED is 33 like the ship one"
    );

    // And it is the *nation*, not the player: nobody else is sped up.
    sim.set_tribe(0, 2);
    assert_eq!(
        target(&mut sim, fisher),
        plain,
        "the Inca build ships at cost"
    );
}

/// **The speed-upgrade step of `train_time`'s tail** — `docs/PRODUCTION.md`,
/// "The tail's first caller". `t = (10 − n) × t / 10` (`0065102d`), `n`
/// counted on **one** ladder: the ships' for a sea type, else the troops'
/// for `obj_masks` `F` or `M`, else the vehicles' for `V`, else none.
///
/// The numbers are run547's: who=1's Citizen at `1/2022`, `JOB_TIME 50`
/// and 38 owned, sits at the ramp's ceiling, 18,000; Herbal Lore
/// (`TROOPS_FASTER_1`'s prerequisite) takes it to **16,200**, the counter
/// the original trains `1/89` on at frame 10144.
#[test]
fn a_speed_upgrade_takes_a_tenth_per_level_off_its_own_ladder_only() {
    use crate::combat::mask;
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new().with_tuning(&Tuning::RON);
    let herbal = tree.add(TypeDef::plain("Herbal Lore", 0));
    let medicine = tree.add(TypeDef::plain("Medicine", 0));
    let forage = tree.add(TypeDef::plain("Forage", 0));
    tree.roles.troops_speed_preq = [Some(herbal), Some(medicine), None];
    tree.roles.ships_speed_preq = [Some(forage), None, None];
    tree.roles.vehicles_speed_preq = [Some(forage), None, None];
    sim.set_tech_tree(tree);
    let typed = |sim: &mut Sim, masks: u32, sea: bool| {
        let mut u = citizen_type(t.barracks);
        u.times.job_time = 50;
        u.times.job_extra_time = 10;
        u.times.research_premium_time = 2;
        u.combat.obj_masks = masks;
        if sea {
            u.combat.domain = crate::territory::attrition::Domain::Sea;
        }
        sim.add_unit_type(u)
    };
    // The Citizen's `FCWP`, a horseman's `M`, a tank's `V`, a boat that
    // carries `F` as well, and a type with none of the three.
    let citizen = typed(&mut sim, mask::FOOT | mask::CIVILIAN, false);
    let rider = typed(&mut sim, mask::MOUNTED, false);
    let tank = typed(&mut sim, mask::VEHICLE, false);
    let boat = typed(&mut sim, mask::FOOT, true);
    let other = typed(&mut sim, mask::SIEGE, false);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.init_build(0, t.barracks, tile_pos(38, 32), false);
    finish(&mut sim, b);
    let all = [citizen, rider, tank, boat, other];
    for ty in all {
        sim.roster.muster[0].researched[ty] = true;
        sim.roster.muster[0].by_type[ty] = 38;
    }
    let target = |sim: &mut Sim, ty: usize| {
        let slot = sim.queue_up(b, ty).expect("the barracks takes the order");
        let t = sim.queue_target(b, slot);
        sim.cancel(b, slot);
        t
    };
    let targets = |sim: &mut Sim| all.map(|ty| target(sim, ty));

    assert_eq!(
        targets(&mut sim),
        [18_000; 5],
        "the ramp's ceiling, 3 × 6000"
    );
    sim.tech[0].tech[herbal] = true;
    assert_eq!(
        targets(&mut sim),
        [16_200, 16_200, 18_000, 18_000, 18_000],
        "TROOPS_FASTER_1: foot and mounted, and not a boat that is foot too"
    );
    sim.tech[0].tech[medicine] = true;
    assert_eq!(
        targets(&mut sim),
        [14_400, 14_400, 18_000, 18_000, 18_000],
        "every level held is counted"
    );
    sim.tech[0].tech[forage] = true;
    assert_eq!(
        targets(&mut sim),
        [14_400, 14_400, 16_200, 16_200, 18_000],
        "the ships' and the vehicles' ladders"
    );
    // A research job — the availability bit clear — never reaches it: the
    // step sits inside the availability branch.
    sim.roster.muster[0].researched[citizen] = false;
    let held = target(&mut sim, citizen);
    for t in [herbal, medicine, forage] {
        sim.tech[0].tech[t] = false;
    }
    assert_eq!(
        target(&mut sim, citizen),
        held,
        "the research half is untouched"
    );
}

/// **A dock's own warships are born off its bad water** (`docs/ORDERS.md`
/// §25). `BuildType::mask_me`'s `is(DOCK)` arm marks every ocean tile of the
/// footprint grown by three `BAD_PATH`, and a sea type with an attack may
/// neither be placed on (`find_nearby_spot`'s `0x2400` test) nor stand on
/// (`invalid_loc` answers 3) such a tile. A boat with no attack — a
/// fishing boat — is refused neither. East Indies' Trireme `1/32` is the
/// capture: due east of Dock `1/2010`, where the ring's south is the margin.
#[test]
fn a_warship_keeps_off_its_dock_s_margin_and_a_fishing_boat_does_not() {
    let mut sim = world_sim();
    // Ocean from tile column 30 eastward.
    for tx in 30..64 {
        for ty in 0..64 {
            sim.world
                .set_tile_field(Pos::new(tx, ty), tile::SURFACE, tile::SURFACE_OCEAN);
        }
    }
    let dock_ty = sim.add_build_type(bt(Ident::Dock, None, "ean", 4, 4, 420, 2400, 0));
    let dock = sim.add_building(1, Pos::new(30 * TILE, 32 * TILE), 8);
    sim.buildings[dock].ty = Some(dock_ty);
    assert_eq!(
        sim.tile_corner(dock_ty, sim.buildings[dock].pos),
        Pos::new(28, 30)
    );
    sim.mask_dock_water(dock, true);
    let bad =
        |sim: &Sim, tx: i32, ty: i32| sim.world.tile_mask(Pos::new(tx, ty)) & tile::BAD_PATH != 0;
    // The margin is [corner − 3, corner + size + 3) on both axes, ocean only.
    assert!(bad(&sim, 34, 30) && bad(&sim, 30, 36) && bad(&sim, 30, 27));
    assert!(!bad(&sim, 35, 30) && !bad(&sim, 30, 37) && !bad(&sim, 30, 26));
    assert!(!bad(&sim, 27, 32), "land takes no mark");
    let sea_type = |attack: i32| UnitType {
        hits: 100,
        combat: combat::Profile {
            attack,
            domain: crate::territory::attrition::Domain::Sea,
            block_radius: 48,
            big_radius: 48,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    let trireme = sim.add_unit_type(sea_type(200));
    let fishing = sim.add_unit_type(sea_type(0));
    let centre = sim.buildings[dock].pos;
    let south = crate::movement::Angle(i32::MIN);
    // The fishing boat takes the ring's first bearing, due south and inside
    // the margin; the warship's first free candidate is past it.
    let f = sim
        .find_nearby_spot_type(fishing, centre, 600, 1200, 0, south)
        .expect("a fishing boat finds water");
    assert_eq!(f, Pos::new(centre.x + 24, centre.y + 600 + 24 - 600 % 48));
    assert!(bad(&sim, f.tile().x, f.tile().y));
    let w = sim
        .find_nearby_spot_type(trireme, centre, 600, 1200, 0, south)
        .expect("a warship finds water");
    assert!(
        !bad(&sim, w.tile().x, w.tile().y),
        "the warship's spot {w:?} is in the margin"
    );
    // And standing: the hazard, on the margin and not past it.
    let u = sim.init_unit(1, trireme, w);
    assert_eq!(
        sim.invalid_loc(u, Pos::new(32, 35), false, false, false, false, false),
        3
    );
    assert_eq!(
        sim.invalid_loc(u, Pos::new(36, 32), false, false, false, false, false),
        0
    );
    let b = sim.init_unit(1, fishing, f);
    assert_eq!(
        sim.invalid_loc(b, Pos::new(32, 35), false, false, false, false, false),
        0
    );
    // The unmask clears it.
    sim.mask_dock_water(dock, false);
    assert!(!bad(&sim, 34, 30));
}

/// **A Senate finished in a city of the owner's own race moves the capital
/// there** when the capital holds none (`docs/CITIES.md` §15,
/// `Build::activate@00623e20`'s Senate arm). Great Lakes' Senate `1/2024`
/// moves who=1's capital from London to Norwich on tick 14528, and a
/// second Senate in the old capital does not move it back: the new
/// capital holds one.
///
/// Made to fail once with the arm's call removed: the capital stays put.
#[test]
fn a_senate_moves_the_capital_to_its_city_unless_the_capital_has_one() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, a) = city_at(&mut sim, &t, 0, 32, 32);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
    let (_, b) = city_at(&mut sim, &t, 0, 57, 32);
    assert!(sim.cities.cities[a].capital && !sim.cities.cities[b].capital);
    let s = sim
        .place_building(0, t.senate, tile_pos(57, 42))
        .unwrap_or_else(|e| panic!("the senate should place: {e:?}"));
    assert_eq!(sim.buildings[s].city, Some(b));
    finish(&mut sim, s);
    assert!(
        sim.cities.cities[b].capital,
        "the capital moves to the Senate's city"
    );
    assert!(!sim.cities.cities[a].capital, "and leaves the old one");
    assert!(
        sim.cities.cities[a].founding_capital,
        "the founding mark is the first city's for good"
    );
    let s2 = sim
        .place_building(0, t.senate, tile_pos(32, 42))
        .unwrap_or_else(|e| panic!("the second senate should place: {e:?}"));
    finish(&mut sim, s2);
    assert!(
        sim.cities.cities[b].capital && !sim.cities.cities[a].capital,
        "a capital that holds a Senate keeps the flag"
    );
}

/// **`Build::finished`'s caravan arm and `get_next_non_caravan`** (item
/// 2107, `docs/AI.md` §211): a done Caravan at the head of a Market's queue
/// is held at full progress while the owner's Caravans number
/// `get_caravan_limit(0)` — the Commerce level plus one, with no city bound
/// — and the first entry behind it that is not a `CARA` trains instead;
/// under the limit the Caravan itself trains. run834's Market `1/2019`
/// holds its Caravan at 17304 from 2995 and trains the Merchant behind it.
///
/// Made to fail by dropping either arm: the held Caravan trains, or
/// nothing does.
#[test]
fn a_caravan_at_the_limit_is_held_and_the_merchant_behind_it_trains() {
    let build = |owned: i32| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let unit = |sim: &mut Sim| {
            sim.add_unit_type(UnitType {
                price: crate::economy::cost::Price {
                    pop: 1,
                    ..crate::economy::cost::Price::free().with_base(economy::Resource::Wealth, 100)
                },
                hits: 40,
                ..UnitType::default()
            })
        };
        let caravan = unit(&mut sim);
        let merchant = unit(&mut sim);
        while sim.tables.tech_tree.types.len() <= crate::cities::nations::ty::CARAVAN {
            sim.tables
                .tech_tree
                .add(tech::TypeDef::unit("Caravan", tech::UnitTraits::default()));
        }
        let n = sim.tables.tech_tree.types.len();
        sim.tech[0].queued.resize(n, 0);
        sim.tables.unit_types[caravan].tree = Some(crate::cities::nations::ty::CARAVAN);
        sim.tables.unit_types[caravan].type_index = 0x3b;
        sim.tables.unit_types[caravan].cols.unit_flags2 |=
            crate::ai::ai_load::uflags2::FLAG2_CARAVAN;
        // Commerce level 0: the limit is one.
        sim.tech[0].epoch[tech::Line::Commerce as usize] = 0;
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let m = sim.init_build(0, t.market, tile_pos(38, 32), false);
        finish(&mut sim, m);
        sim.roster.muster[0].cap = 1000;
        sim.roster.muster[0].by_type[caravan] = owned;
        let c = [0; crate::economy::RESOURCES];
        for ty in [caravan, merchant] {
            sim.roster.muster[0].researched[ty] = true;
            sim.buildings[m]
                .queue
                .items
                .push(crate::cities::production::Item::queued(ty, &c));
        }
        sim.buildings[m].queue.items[0].job_counter = 1_000_000;
        sim.buildings[m].queue.items[1].job_counter = 1_000_000;
        (sim, m, caravan, merchant)
    };
    let (mut sim, m, caravan, _) = build(1);
    assert_eq!(sim.caravan_cap(0), 1, "Commerce 0, plus one");
    let out = sim.process_queues();
    assert_eq!(out.len(), 1, "the Merchant behind the held Caravan trains");
    assert_eq!(sim.buildings[m].queue.items.len(), 1);
    assert_eq!(
        sim.buildings[m].queue.items[0].ty, caravan,
        "the Caravan stays at the head"
    );
    let (mut sim, m, _, merchant) = build(0);
    assert_eq!(sim.process_queues().len(), 1, "under the limit");
    assert_eq!(
        sim.buildings[m].queue.items[0].ty, merchant,
        "the Caravan trained"
    );
}

/// **`get_caravan_limit(1)` counts a mutual ally's cities under Trade**
/// (`LeaderData::get_caravan_limit@006dca50`, item 4545, run1784): `n` is
/// the leader's own cities plus, with `has_preq(BASE_BONUSTYPES)` held,
/// every mutual ally's; the bound is `n (n − 1) / 2`. One city of mine and
/// one of my ally's make one pairing; a one-way alliance, or Trade unheld,
/// makes none.
#[test]
fn the_caravan_limit_counts_a_mutual_ally_s_cities_under_trade() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tech[0].epoch[tech::Line::Commerce as usize] = 2;
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let _ = city_at(&mut sim, &t, 1, 57, 32);
    // A tree that names no prerequisite grants the bonus.
    sim.tables.tech_tree.roles.ally_caravan_preq = None;
    assert_eq!(sim.caravan_cap(0), 3, "Commerce 2, plus one");
    assert_eq!(sim.caravan_limit(0), 0, "one city and no ally");
    sim.leaders.allied[0][1] = true;
    assert_eq!(sim.caravan_limit(0), 0, "an alliance one way is no ally");
    sim.make_allies(0, 1);
    assert_eq!(
        sim.caravan_limit(0),
        1,
        "my city and my ally's: one pairing"
    );
    sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 1, 32, 57);
    assert_eq!(sim.caravan_limit(0), 3, "three cities: three pairings");
    // Trade named and unheld: the ally's cities leave the count.
    let n = sim.tables.tech_tree.types.len();
    sim.tables
        .tech_tree
        .add(tech::TypeDef::new("Trade", tech::Kind::Final));
    sim.tables.tech_tree.roles.ally_caravan_preq = Some(n);
    sim.tech[0].tech.resize(n + 1, false);
    assert!(!sim.ally_caravan_preq_held(0));
    assert_eq!(sim.caravan_limit(0), 0, "Trade unheld");
    sim.tech[0].tech[n] = true;
    assert_eq!(sim.caravan_limit(0), 3, "Trade held");
}

/// **The Persians' Market trains a caravan on its fifteen-frame slot**
/// (`Build::process@0061edf0:362–381`, `docs/AI.md` §146): a finished
/// Market of a leader with `has_tribe_bonus(0x17)` trains a `CARA` through
/// `Build::train` — no queue, no price — on `(o + frame) % 15 == 0`, while
/// `caras` is under `get_caravan_limit(1)` (here one: two cities make one
/// pairing). The second slot trains nothing, because the first caravan is
/// already counted; a British Market trains nothing at all. The coverage
/// pair's Persians: the Market `1/2018`, finished on 661, trains `1/15` on
/// 667.
///
/// Made to fail by dropping the tick's call: no caravan is ever born.
#[test]
fn a_persian_market_trains_a_caravan_on_its_slot_up_to_the_limit() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let caravan = sim.add_unit_type(UnitType {
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free().with_base(economy::Resource::Wealth, 100)
        },
        hits: 40,
        ..UnitType::default()
    });
    // `init_unit` reads the type's kind off the tree, so the tree reaches
    // `CARA`'s own number.
    while sim.tables.tech_tree.types.len() <= crate::cities::nations::ty::CARAVAN {
        sim.tables
            .tech_tree
            .add(tech::TypeDef::unit("Caravan", tech::UnitTraits::default()));
    }
    sim.tables.unit_types[caravan].tree = Some(crate::cities::nations::ty::CARAVAN);
    sim.tables.unit_types[caravan].cols.unit_flags2 |= crate::ai::ai_load::uflags2::FLAG2_CARAVAN;
    sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let _ = city_at(&mut sim, &t, 0, 57, 32);
    let m = sim.init_build(0, t.market, tile_pos(38, 32), false);
    finish(&mut sim, m);
    let caravans = |sim: &Sim| {
        (0..sim.units.len())
            .filter(|&u| sim.units[u].alive() && sim.units[u].ty == Some(caravan))
            .count()
    };
    // The British first: the slot comes and goes, and nothing is born.
    sim.set_tribe(0, 11);
    for _ in 0..15 {
        sim.tick();
    }
    assert_eq!(caravans(&sim), 0, "only the Persians' Market trains one");
    sim.set_tribe(0, 23);
    assert_eq!(sim.caravan_limit(0), 1, "two cities, one pairing");
    let o = i64::from(sim.buildings[m].index);
    let mut born = None;
    for _ in 0..15 {
        let f = sim.frame;
        sim.tick();
        if born.is_none() && caravans(&sim) == 1 {
            born = Some(f);
        }
    }
    let f = born.expect("a Persian Market trains a caravan within fifteen frames");
    assert_eq!((o + f) % 15, 0, "on the Market's own slot");
    assert_eq!(
        sim.ai.ai[0].census.caras, 1,
        "and the caravan is counted at birth"
    );
    for _ in 0..30 {
        sim.tick();
    }
    assert_eq!(
        caravans(&sim),
        1,
        "at the limit, the next slots train nothing"
    );
}

/// **The Terra Cotta Army counts a clock and trains a soldier**
/// (`Build::activate@00623e20:1370`, `Build::process@0061edf0:384`,
/// `docs/AI.md` §182): the finished wonder starts at `TERRA_COTTA_FREE *
/// 15` = 450 and counts down a frame; at zero it resets to 450 plus
/// `barracks_units * 15 / 2` and, with room (`control < cap`), trains the
/// newest type of the Slingers' line at itself. The coverage pair's
/// Persians: `1/2042` holds 449 on 3395, 6 on 3838, and on 3843 births a
/// squad of the Mech Infantry and reads 607 (21 Barracks units).
///
/// Made to fail by dropping the tick's call: the clock never moves.
#[test]
fn a_terra_cotta_army_counts_its_clock_and_trains_a_soldier() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let soldier = sim.add_unit_type(UnitType {
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free().with_base(economy::Resource::Food, 50)
        },
        hits: 40,
        ..UnitType::default()
    });
    while sim.tables.tech_tree.types.len() <= 0x52 {
        sim.tables
            .tech_tree
            .add(tech::TypeDef::unit("Slingers", tech::UnitTraits::default()));
    }
    sim.tables.unit_types[soldier].tree = Some(0x52);
    while sim.tables.tech_tree.types.len() <= 0x211 {
        sim.tables.tech_tree.add(tech::TypeDef::building("Filler"));
    }
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut wonder = sim.tables.build_types[t.market].clone();
    wonder.tree = Some(0x211);
    let wonder = sim.add_build_type(wonder);
    let w = sim.init_build(0, wonder, tile_pos(38, 32), false);
    finish(&mut sim, w);
    let soldiers = |sim: &Sim| {
        (0..sim.units.len())
            .filter(|&u| sim.units[u].alive() && sim.units[u].ty == Some(soldier))
            .count()
    };
    assert_eq!(sim.buildings[w].recharging, 450, "activation starts it");
    sim.tick();
    assert_eq!(sim.buildings[w].recharging, 449, "and it counts down");
    assert_eq!(soldiers(&sim), 0);
    sim.buildings[w].recharging = 1;
    sim.tick();
    assert_eq!(soldiers(&sim), 1, "at zero it trains a soldier");
    assert_eq!(
        sim.buildings[w].recharging, 450,
        "and starts the clock again"
    );
    // A player at the cap is not trained for, but the clock still resets.
    sim.roster.muster[0].cap = sim.roster.muster[0].control;
    sim.buildings[w].recharging = 1;
    sim.tick();
    assert_eq!(soldiers(&sim), 1, "no room, no soldier");
    assert_eq!(sim.buildings[w].recharging, 450);
}

/// **The Kremlin trains its spy on the first slot after it finishes, and
/// again once that spy dies** (`Build::activate@00623e20:1376`,
/// `Build::process@0061edf0:306`, `Unit::close@0060ee50:80`, `docs/AI.md`
/// §188). The finished wonder starts at `recharging` 1 with the owner's
/// `leader_flags & 0x10000000` set; on a slot where `(o + frame) % 15 == 0`
/// the clock drops under 1, the flag clears, the clock rewinds to
/// `KREMLIN_SPY` and a `SPY` is trained, tagged `0x400` and kept out of
/// `control`. Run762's `1/2033` finishes on 4573 and births `1/169` on 4582.
///
/// Made to fail by dropping the tick's call: no spy is ever trained.
#[test]
fn a_kremlin_trains_its_spy_on_the_first_slot_and_again_after_it_dies() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let spy = sim.add_unit_type(UnitType {
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free().with_base(economy::Resource::Food, 50)
        },
        hits: 40,
        ..UnitType::default()
    });
    while sim.tables.tech_tree.types.len() <= 0x3a {
        sim.tables
            .tech_tree
            .add(tech::TypeDef::unit("Filler", tech::UnitTraits::default()));
    }
    sim.tables.unit_types[spy].tree = Some(0x3a);
    while sim.tables.tech_tree.types.len() <= 0x21a {
        sim.tables.tech_tree.add(tech::TypeDef::building("Filler"));
    }
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut wonder = sim.tables.build_types[t.market].clone();
    wonder.tree = Some(0x21a);
    let wonder = sim.add_build_type(wonder);
    let w = sim.init_build(0, wonder, tile_pos(38, 32), false);
    finish(&mut sim, w);
    let spies = |sim: &Sim| {
        (0..sim.units.len())
            .filter(|&u| sim.units[u].alive() && sim.units[u].ty == Some(spy))
            .collect::<Vec<_>>()
    };
    assert_eq!(sim.buildings[w].recharging, 1, "activation starts it at 1");
    assert!(sim.tech[0].kremlin_spy_due, "and marks the spy due");
    let control = sim.roster.muster[0].control;
    for _ in 0..16 {
        sim.tick();
    }
    let born = spies(&sim);
    assert_eq!(born.len(), 1, "the first slot trains a spy");
    assert_ne!(
        sim.units[born[0]].unit_masks2 & crate::combat::umask2::KREMLIN_SPY,
        0,
        "tagged unit_masks2 0x400"
    );
    assert_eq!(
        sim.roster.muster[0].control, control,
        "outside the population"
    );
    assert_eq!(sim.buildings[w].recharging, 30, "KREMLIN_SPY");
    assert!(!sim.tech[0].kremlin_spy_due, "the flag clears");
    for _ in 0..60 {
        sim.tick();
    }
    assert_eq!(spies(&sim).len(), 1, "no second spy while the first lives");
    sim.kremlin_spy_closed(born[0]);
    assert!(sim.tech[0].kremlin_spy_due, "its death makes the next due");
}

/// **A Senate that finishes a government trains its patriot, once**
/// (`Build::finished@00628490`'s tail, `docs/TECH.md` §"The government
/// patriot"). `get_gov` reads the government bonus's prerequisite,
/// `get_gov_hero` finds the patriot that names it, `Build::train` places it
/// at the Senate with no queue, and `Unit::init` stamps `gov_hero_frame`,
/// which is what stops the second government from training another — the
/// original `set_type`s the standing one instead, a seam here. Great Lakes'
/// Despot `1/79` on tick 14982 and East Indies' Senator `1/60` on 15782.
#[test]
fn capitalism_gained_after_frame_zero_gifts_its_oil() {
    use crate::tech::{Preq, TechTree, TypeDef};
    let mut sim = world_sim();
    let mut tree = TechTree::new();
    let socialism = tree.add(TypeDef::gov("Socialism", 1, 0));
    let capitalism = tree.add(TypeDef::gov("Capitalism", 1, 1));
    // `get_gov`'s own order: Socialism, then Capitalism.
    tree.roles.gov_bonuses = vec![
        ([Preq::Of(socialism), Preq::None, Preq::None], socialism),
        ([Preq::Of(capitalism), Preq::None, Preq::None], capitalism),
    ];
    sim.set_tech_tree(tree);
    let oil = crate::economy::Resource::Oil.index();
    // Frame 0 is the lobby's grant, and takes no gift (`006de2bd`).
    let before = sim.economy.ledgers[0].bucket[oil];
    sim.gain_tech(0, capitalism);
    assert_eq!(sim.economy.ledgers[0].bucket[oil], before);
    assert!(sim.holds_capitalism_bonus(0));
    sim.frame = 10;
    sim.gain_tech(1, socialism);
    assert_eq!(sim.economy.ledgers[1].bucket[oil], before);
    assert!(!sim.holds_capitalism_bonus(1));
    sim.gain_tech(1, capitalism);
    assert_eq!(sim.economy.ledgers[1].bucket[oil], before + 500);
    assert!(sim.holds_capitalism_bonus(1));
}

/// **A Senate that finishes after its government's patriot has been born
/// and lost trains another** — `Build::activate@00623e20`'s Senate arm head
/// (lines 210–225, item 3364): `gov_hero_frame` is set, no patriot of the
/// owner's stands, the frame has come, `get_gov_hero` names a type. A
/// captured Senate, or one finished while a patriot stands, trains none.
#[test]
fn a_senate_activating_with_no_patriot_left_trains_one() {
    use crate::tech::{Preq, TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let senate_t = tree.add(TypeDef::building("Senate"));
    let despotism = tree.add(TypeDef::gov("Despotism", 0, 0).at(senate_t));
    let patriot = Traits {
        patriot: true,
        hero: true,
        ..Traits::default()
    };
    let despot_t = tree.add(TypeDef::unit("The Despot", patriot).needs(0, despotism));
    tree.roles.gov_bonuses = vec![([Preq::Of(despotism), Preq::None, Preq::None], despotism)];
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.senate].tree = Some(senate_t);
    let despot = sim.add_unit_type(UnitType {
        tree: Some(despot_t),
        hits: 109,
        ..UnitType::default()
    });
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    for _ in 0..5 {
        sim.tick();
    }
    let despots = |sim: &Sim| {
        (0..sim.units.len())
            .filter(|&u| sim.units[u].alive() && sim.units[u].ty == Some(despot))
            .count()
    };
    sim.tech[0].tech[despotism] = true;
    // Never born: `gov_hero_frame` is -1 and the arm's head is shut.
    let first = sim.init_build(0, t.senate, tile_pos(36, 32), false);
    finish(&mut sim, first);
    assert_eq!(despots(&sim), 0);
    // Born and lost: the stamp is set, nobody stands, its frame has come.
    sim.tech[0].gov_hero_frame = 1;
    let second = sim.init_build(0, t.senate, tile_pos(28, 32), false);
    finish(&mut sim, second);
    for _ in 0..40 {
        sim.tick();
    }
    assert_eq!(despots(&sim), 1, "the second Senate trains the patriot");
}

/// **A dead government hero is reborn at its Senate** (item 3786,
/// `docs/GOLDEN.md` §149.11): `Unit::close@0060ee50:105` stamps
/// `gov_hero_frame = GOV_HERO_RESPAWN × 15 + frame` on the hero's death,
/// and `Build::process@0061edf0:332` trains `get_gov_hero`'s type at a
/// Senate on the frame the stamp is one ahead of — not before.
#[test]
fn a_dead_government_hero_is_reborn_at_its_senate_on_the_stamped_frame() {
    use crate::tech::{Preq, TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let senate_t = tree.add(TypeDef::building("Senate"));
    let despotism = tree.add(TypeDef::gov("Despotism", 0, 0).at(senate_t));
    let patriot = Traits {
        patriot: true,
        hero: true,
        ..Traits::default()
    };
    let despot_t = tree.add(TypeDef::unit("The Despot", patriot).needs(0, despotism));
    tree.roles.gov_bonuses = vec![([Preq::Of(despotism), Preq::None, Preq::None], despotism)];
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.senate].tree = Some(senate_t);
    let despot = sim.add_unit_type(UnitType {
        tree: Some(despot_t),
        hits: 109,
        ..UnitType::default()
    });
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let senate = sim.init_build(0, t.senate, tile_pos(36, 32), false);
    finish(&mut sim, senate);
    for _ in 0..5 {
        sim.tick();
    }
    let despots = |sim: &Sim| {
        (0..sim.units.len())
            .filter(|&u| sim.units[u].alive() && sim.units[u].ty == Some(despot))
            .collect::<Vec<_>>()
    };
    assert_eq!(sim.queue_tech(senate, despotism), Ok(0));
    let mut frames = 0;
    while !sim.tech[0].tech[despotism] {
        sim.tick();
        frames += 1;
        assert!(frames < 600);
    }
    let born = despots(&sim);
    assert_eq!(born.len(), 1, "the Senate trains the Despot");
    let death = sim.frame;
    sim.units[born[0]].health = 0;
    sim.die_by_attrition(born[0], death);
    assert!(despots(&sim).is_empty(), "the Despot is gone");
    let due = i64::from(sim.tables.tuning.gov_hero_respawn) * 15 + death;
    assert_eq!(due, death + 450, "GOV_HERO_RESPAWN's 30 seconds");
    assert_eq!(
        sim.tech[0].gov_hero_frame, due,
        "the death stamps the respawn"
    );
    while sim.frame + 1 < due {
        sim.tick();
        assert!(despots(&sim).is_empty(), "nobody before the frame");
    }
    sim.tick();
    assert_eq!(despots(&sim).len(), 1, "the Senate trains the Despot again");
    assert_eq!(sim.tech[0].gov_hero_frame, due - 1, "and stamps its birth");
}

/// **A leader with no Senate has its government hero reborn at its first
/// city** (item 4827, `docs/RECGAME.md` §7.1): `Build::process@0061edf0:345`
/// trains `get_gov_hero`'s type at a city centre (`flags & 0x20`) when the
/// leader's Senate count is under 1, and the trainer's `Unit::init` stamps
/// the frame, so a second city trains nobody. The 2017 sample's who=0 lost
/// its patriot `0/74` on 16176 with no Senate standing, and theirs trains
/// it again at the Large City on 16625.
#[test]
fn a_leader_with_no_senate_has_its_hero_reborn_at_its_first_city() {
    use crate::tech::{Preq, TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let senate_t = tree.add(TypeDef::building("Senate"));
    let despotism = tree.add(TypeDef::gov("Despotism", 0, 0).at(senate_t));
    let patriot = Traits {
        patriot: true,
        hero: true,
        ..Traits::default()
    };
    let despot_t = tree.add(TypeDef::unit("The Despot", patriot).needs(0, despotism));
    tree.roles.gov_bonuses = vec![([Preq::Of(despotism), Preq::None, Preq::None], despotism)];
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.senate].tree = Some(senate_t);
    let despot = sim.add_unit_type(UnitType {
        tree: Some(despot_t),
        hits: 109,
        ..UnitType::default()
    });
    sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
    let (first, _) = city_at(&mut sim, &t, 0, 32, 32);
    let (second, _) = city_at(&mut sim, &t, 0, 57, 32);
    assert!(first < second, "the pass walks the first city first");
    for _ in 0..5 {
        sim.tick();
    }
    sim.tech[0].tech[despotism] = true;
    assert_eq!(sim.senates_counted(0), 0, "no Senate stands");
    let despots = |sim: &Sim| {
        (0..sim.units.len())
            .filter(|&u| sim.units[u].alive() && sim.units[u].ty == Some(despot))
            .collect::<Vec<_>>()
    };
    let due = sim.frame + 3;
    sim.tech[0].gov_hero_frame = due;
    while sim.frame + 1 < due {
        sim.tick();
        assert!(despots(&sim).is_empty(), "nobody before the frame");
    }
    sim.tick();
    let born = despots(&sim);
    assert_eq!(born.len(), 1, "one city trains the Despot, not two");
    let p = sim.units[born[0]].pos;
    let d = |sim: &Sim, p: crate::Pos, b: usize| {
        let q = sim.buildings[b].pos;
        (i64::from(p.x) - i64::from(q.x)).abs() + (i64::from(p.y) - i64::from(q.y)).abs()
    };
    assert!(
        d(&sim, p, first) < d(&sim, p, second),
        "at the first city: {p:?}"
    );
    assert_eq!(sim.tech[0].gov_hero_frame, due - 1, "and stamps its birth");

    // A finished Senate shuts the city arm: the next stamp is the Senate's.
    let senate = sim.init_build(0, t.senate, tile_pos(32, 38), false);
    finish(&mut sim, senate);
    assert_eq!(sim.senates_counted(0), 1);
    sim.units[born[0]].health = 0;
    sim.die_by_attrition(born[0], sim.frame);
    let due = sim.frame + 3;
    sim.tech[0].gov_hero_frame = due;
    while sim.frame < due {
        sim.tick();
    }
    let born = despots(&sim);
    assert_eq!(born.len(), 1, "one Despot again");
    let p = sim.units[born[0]].pos;
    let q = sim.buildings[senate].pos;
    let at_senate =
        (i64::from(p.x) - i64::from(q.x)).abs() + (i64::from(p.y) - i64::from(q.y)).abs();
    assert!(
        at_senate < d(&sim, p, first).min(d(&sim, p, second)),
        "at the Senate: {p:?}"
    );
}

#[test]
fn a_senate_that_finishes_a_government_trains_its_patriot_once() {
    use crate::tech::{Preq, TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let senate_t = tree.add(TypeDef::building("Senate"));
    let despotism = tree.add(TypeDef::gov("Despotism", 0, 0).at(senate_t));
    let monarchy = tree.add(TypeDef::gov("Monarchy", 1, 0).at(senate_t));
    let patriot = Traits {
        patriot: true,
        hero: true,
        ..Traits::default()
    };
    let despot_t = tree.add(TypeDef::unit("The Despot", patriot).needs(0, despotism));
    let monarch_t = tree.add(TypeDef::unit("The Monarch", patriot).needs(0, monarchy));
    // `get_gov`'s own order: Monarchy is tested ahead of Despotism.
    tree.roles.gov_bonuses = vec![
        ([Preq::Of(monarchy), Preq::None, Preq::None], monarchy),
        ([Preq::Of(despotism), Preq::None, Preq::None], despotism),
    ];
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.senate].tree = Some(senate_t);
    let hero = |tt| UnitType {
        tree: Some(tt),
        hits: 109,
        ..UnitType::default()
    };
    let despot = sim.add_unit_type(hero(despot_t));
    let monarch = sim.add_unit_type(hero(monarch_t));
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let senate = sim.init_build(0, t.senate, tile_pos(36, 32), false);
    finish(&mut sim, senate);
    assert_eq!(sim.tech[0].gov_hero_frame, -1);
    // Off frame 0: a government held at frame 0 counts as its patriot
    // born (`gain_tech:161`), and that is a different rule.
    for _ in 0..5 {
        sim.tick();
    }
    let despots = |sim: &Sim| {
        (0..sim.units.len())
            .filter(|&u| {
                sim.units[u].alive()
                    && matches!(sim.units[u].ty, Some(x) if x == despot || x == monarch)
            })
            .count()
    };

    assert_eq!(sim.queue_tech(senate, despotism), Ok(0));
    let mut frames = 0;
    while !sim.tech[0].tech[despotism] {
        sim.tick();
        frames += 1;
        assert!(frames < 600);
    }
    assert_eq!(despots(&sim), 1, "the Senate trains the Despot");
    assert_eq!(
        sim.tables
            .tech_tree
            .get_gov_hero(&sim.tables.setup, &sim.tech[0]),
        Some(despot_t)
    );
    assert!(sim.tech[0].gov_hero_frame >= 0, "and its birth is stamped");

    assert_eq!(sim.queue_tech(senate, monarchy), Ok(0));
    while !sim.tech[0].tech[monarchy] {
        sim.tick();
        frames += 1;
        assert!(frames < 1200);
    }
    assert_eq!(
        despots(&sim),
        1,
        "a patriot already born is not trained again"
    );
    assert_eq!(
        sim.tables
            .tech_tree
            .get_gov_hero(&sim.tables.setup, &sim.tech[0]),
        Some(monarch_t),
        "get_gov answers the first bonus in its own order"
    );
    // **The other arm** (item 1416): the standing patriot is `set_type`d
    // to the new government's, where the original's `find_unit` finds it.
    let standing: Vec<_> = (0..sim.units.len())
        .filter(|&u| sim.units[u].alive() && sim.units[u].owner == 0)
        .filter_map(|u| sim.units[u].ty)
        .collect();
    assert_eq!(standing, [monarch], "the Despot became the Monarch");
    sim.tech[0].no_patriots = true;
    assert_eq!(
        sim.tables
            .tech_tree
            .get_gov_hero(&sim.tables.setup, &sim.tech[0]),
        None
    );
}

/// **An Oil Platform is priced by the Oil Wells too** (`get_cost@00664090`,
/// `0066598f`..`006659be`; item 3333): the building ramp's count of an Oil
/// Platform adds the leader's Oil Wells, and an Oil Well's its Platforms.
/// run963d's block 23983: the Dutch placed their first Platform beside one
/// Well, and the original charged 120 timber and 70 metal where a count of
/// Platforms alone charges 100 and 50.
#[test]
fn an_oil_platform_is_counted_with_the_oil_wells_and_a_well_with_the_platforms() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let ramp = |ident| {
        let mut b = bt(ident, None, "", 2, 2, 2000, 2000, 0);
        b.price.support = [Some((economy::Resource::Timber, 2)), None];
        b
    };
    let well = sim.add_build_type(ramp(Ident::OilWell));
    let platform = sim.add_build_type(ramp(Ident::OilPlatform));
    let timber = economy::Resource::Timber.index();
    let first = sim.building_price(0, platform)[timber];
    assert_eq!(first, sim.building_price(0, well)[timber], "none of either");

    let w = sim.place_building(0, t.barracks, tile_pos(44, 32)).unwrap();
    sim.buildings[w].ty = Some(well);
    let after_a_well = sim.building_price(0, platform)[timber];
    assert!(after_a_well > first, "the Well counts for the Platform");
    assert_eq!(after_a_well, sim.building_price(0, well)[timber]);

    let p = sim.place_building(0, t.barracks, tile_pos(44, 44)).unwrap();
    sim.buildings[p].ty = Some(platform);
    assert!(
        sim.building_price(0, well)[timber] > after_a_well,
        "and the Platform for the next Well"
    );
    assert_eq!(
        sim.building_price(0, well)[timber],
        sim.building_price(0, platform)[timber]
    );
}

/// **`Wall::process`'s oil-platform arm** (`docs/AI.md` §162, item 1588).
/// On `(frame + o) & 0x7f == 0`, a computer leader's unfinished Oil Platform
/// that no unit of its owner holds as its **action** is disbanded, its price
/// refunded; a citizen with the site queued beneath another build does not
/// keep it. run679's `1/2037` goes on 1419 with `1/10` on `Build 2026` and
/// `Build 2037` two orders down.
#[test]
fn an_oil_platform_site_nobody_is_building_is_disbanded_on_its_128_frame_phase() {
    let mut sim = world_sim();
    sim.tables.tuning.city_gather = [0; 6];
    let t = install_types(&mut sim);
    sim.cities.nation[0].human = false;
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let oil = sim.add_build_type(bt(Ident::OilPlatform, None, "", 2, 2, 2000, 2000, 0));
    // A site placed as a Barracks and then made an Oil Platform: the arm
    // reads the type, and the placement rules for water are not its test.
    let site = sim.place_building(0, t.barracks, tile_pos(44, 32)).unwrap();
    sim.buildings[site].ty = Some(oil);
    let other = sim.place_building(0, t.barracks, tile_pos(44, 44)).unwrap();
    let u = spawn(&mut sim, 0, citizen, tile_pos(40, 32));
    let due = |sim: &Sim, b: usize, after: i64| -> i64 {
        (after..)
            .find(|f| sim.buildings[b].phase(*f) & 0x7f == 0)
            .unwrap()
    };

    // 1. The citizen's action is the site: it stands.
    sim.add_build_order(u, site, QueuePos::New, true);
    let f = due(&sim, site, 200);
    sim.process_building(site, f);
    assert!(sim.buildings[site].alive, "its builder holds it");

    // 2. Another build on top: the site is two orders down, and only on the
    //    128-frame phase — not on a 32-frame one — is it disbanded.
    sim.add_build_order(u, other, QueuePos::First, true);
    assert!(
        sim.units[u]
            .orders
            .iter()
            .any(|o| o.body == Body::Build(site)),
        "the site is still in the stack"
    );
    let f = due(&sim, site, f + 1);
    sim.process_building(site, f - 32);
    assert!(
        sim.buildings[site].alive,
        "a 32-frame phase is not the arm's"
    );
    let before = sim.economy.ledgers[0].bucket[1];
    assert!(!sim.process_building(site, f), "Wall::process returns");
    assert!(!sim.buildings[site].alive, "nobody's action is the site");
    assert_eq!(
        sim.economy.ledgers[0].bucket[1],
        before + 100,
        "the whole price back"
    );
    assert!(
        sim.buildings[other].alive,
        "a Barracks site is not the arm's"
    );

    // 3. A human's site is never the arm's.
    let site = sim.place_building(0, t.barracks, tile_pos(20, 44)).unwrap();
    sim.buildings[site].ty = Some(oil);
    sim.cities.nation[0].human = true;
    let f = due(&sim, site, f + 1);
    sim.process_building(site, f);
    assert!(sim.buildings[site].alive, "the gate is the owner's");
}

/// **`Wall::do_construct@006434d0`'s wonder-limit re-check** (`docs/NATIONS.md`
/// §3, the Egyptians' second enforcement). A site whose first builder
/// arrives asks `blocked_site` again; a `Wonder` answer leaves the site
/// standing only while the city's wonder count (the site counting itself)
/// is at most `1 + has_tribe_bonus(7)`, and otherwise disbands it.
#[test]
fn a_second_wonder_site_survives_its_first_builder_only_for_the_egyptians() {
    fn run(egyptians: bool) -> bool {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        // Placement lets an Egyptian put two down; the flag under test is
        // set after, when the first builder arrives.
        sim.cities.nation[0].egyptians = true;
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let mut wonder_type = bt(Ident::Wonder, None, "a", 4, 4, 2000, 2000, 0);
        wonder_type.wonder = true;
        let wonder = sim.add_build_type(wonder_type);
        let _first = sim.place_building(0, wonder, tile_pos(40, 32)).unwrap();
        let second = sim.place_building(0, wonder, tile_pos(46, 32)).unwrap();
        sim.cities.nation[0].egyptians = egyptians;
        sim.do_construct(second, 1);
        sim.buildings[second].alive
    }
    assert!(!run(false), "one wonder a city, enforced at construction");
    assert!(run(true), "the Egyptians' second is allowed");
}

/// **`Wall::process`'s site recruiter** (`docs/AI.md` §69, item 715). On
/// its `(frame + o) & 31` phase an unfinished wonder or fort of a computer
/// leader wants `max(4, helpers)` builders, and while it is short it hands
/// the **nearest** own citizen that is not busy — idle, gathering or on a
/// plain move — `add_build_order(site, QUEUE_NEW, 0)`: a build order with
/// no action bit. Great Lakes' Pyramids `1/2026` does it on 15382 for
/// `1/70`, whose swarm `do_move` had just refused.
#[test]
fn an_unfinished_wonder_calls_in_the_nearest_citizen_that_is_not_busy() {
    use crate::tech::{TechTree, TypeDef};
    struct Ground {
        sim: Sim,
        t: Types,
        citizen: usize,
        wonder: usize,
    }
    fn ground(human: bool) -> Ground {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.cities.nation[0].human = human;
        sim.ai.lobby.starting_resources = 1;
        let mut tree = TechTree::new();
        // The Citizen is the tree's first unit — `types.list[BASE_UNITTYPES]`,
        // what `FILTER_TYPE 0x32` asks a candidate to be.
        let root = tree.add(TypeDef::unit(
            "Citizen",
            crate::tech::UnitTraits {
                free: false,
                jumpable: false,
                unique: false,
                hero: false,
                patriot: false,
                combat: false,
            },
        ));
        for name in ["Food", "Timber", "Metal", "Wealth", "Knowledge", "Oil"] {
            tree.add(TypeDef::good(name));
        }
        sim.set_tech_tree(tree);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let citizen = sim.add_unit_type(citizen_type(t.village));
        sim.tables.unit_types[citizen].worker = Worker::Citizen;
        sim.tables.unit_types[citizen].tree = Some(root);
        let mut wonder_type = bt(Ident::Wonder, None, "ean", 4, 4, 2000, 2000, 0);
        // The loader sets the range flag with the ident; the recruiter reads
        // the flag (`BuildData::is_wonder`).
        wonder_type.wonder = true;
        let wonder = sim.add_build_type(wonder_type);
        Ground {
            sim,
            t,
            citizen,
            wonder,
        }
    }
    /// The first frame past `after` on which building `b`'s phase is due.
    fn due(sim: &Sim, b: usize, after: i64) -> i64 {
        (after..)
            .find(|f| sim.buildings[b].phase(*f) & 31 == 0)
            .unwrap()
    }
    let held = |sim: &Sim, u: usize| -> Vec<(Body, u8)> {
        sim.units[u]
            .orders
            .iter()
            .map(|o| (o.body.clone(), o.flags))
            .collect()
    };

    // 1. The recruit: the nearer of two idle citizens, on the phase frame
    //    and not a frame before, with `QUEUE_NEW` and no action bit.
    let Ground {
        mut sim,
        citizen,
        wonder,
        ..
    } = ground(false);
    let site = sim.place_building(0, wonder, tile_pos(44, 32)).unwrap();
    assert!(!sim.buildings[site].active);
    let far = spawn(&mut sim, 0, citizen, tile_pos(52, 32));
    let near = spawn(&mut sim, 0, citizen, tile_pos(40, 32));
    let f = due(&sim, site, 100);
    sim.process_building(site, f - 1);
    assert!(
        held(&sim, near).is_empty(),
        "off the phase, nobody is called"
    );
    sim.process_building(site, f);
    assert_eq!(
        held(&sim, near),
        [(Body::Build(site), 0)],
        "the nearer is sent"
    );
    assert!(held(&sim, far).is_empty(), "one citizen a phase");
    // The next phase takes the other: `helpers` is still short of four.
    let f2 = due(&sim, site, f + 1);
    sim.process_building(site, f2);
    assert_eq!(held(&sim, far), [(Body::Build(site), 0)]);

    // 2. A gatherer is not busy, and a builder is: `FILTER_NOT_BUSY` is
    //    `action_type` ∈ {NONE, GATHER, MOVE_TO}.
    let Ground {
        mut sim,
        t,
        citizen,
        wonder,
    } = ground(false);
    let site = sim.place_building(0, wonder, tile_pos(44, 32)).unwrap();
    let farm = sim.place_building(0, t.farm, tile_pos(40, 44)).unwrap();
    let builder = spawn(&mut sim, 0, citizen, tile_pos(42, 32));
    sim.add_build_order(builder, farm, QueuePos::New, false);
    let camp = sim.place_building(0, t.farm, tile_pos(46, 40)).unwrap();
    let gatherer = spawn(&mut sim, 0, citizen, tile_pos(48, 32));
    sim.add_gather_order(gatherer, camp, QueuePos::New, false);
    assert!(
        sim.units[gatherer]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Gather(_))),
        "the fixture's gatherer gathers"
    );
    let f = due(&sim, site, 100);
    sim.process_building(site, f);
    assert_eq!(
        held(&sim, gatherer),
        [(Body::Build(site), 0)],
        "the gatherer is taken"
    );
    assert!(
        held(&sim, builder)
            .iter()
            .all(|(b, _)| *b != Body::Build(site)),
        "the nearer builder is busy"
    );

    // 3. Four builders already at it last frame: `helpers` is read before
    //    the reset, and four is enough.
    let Ground {
        mut sim,
        citizen,
        wonder,
        ..
    } = ground(false);
    let site = sim.place_building(0, wonder, tile_pos(44, 32)).unwrap();
    let idle = spawn(&mut sim, 0, citizen, tile_pos(40, 32));
    sim.buildings[site].helpers = 4;
    let f = due(&sim, site, 100);
    sim.process_building(site, f);
    assert!(held(&sim, idle).is_empty(), "four helpers want nobody");
    assert_eq!(sim.buildings[site].helpers, 0, "and the reset comes after");

    // 4. Neither a farm site nor a human's wonder recruits.
    let Ground {
        mut sim,
        t,
        citizen,
        ..
    } = ground(false);
    let farm = sim.place_building(0, t.farm, tile_pos(44, 32)).unwrap();
    let idle = spawn(&mut sim, 0, citizen, tile_pos(40, 32));
    let f = due(&sim, farm, 100);
    sim.process_building(farm, f);
    assert!(
        held(&sim, idle).is_empty(),
        "a farm is neither wonder nor fort"
    );
    let Ground {
        mut sim,
        citizen,
        wonder,
        ..
    } = ground(true);
    let site = sim.place_building(0, wonder, tile_pos(44, 32)).unwrap();
    let idle = spawn(&mut sim, 0, citizen, tile_pos(40, 32));
    let f = due(&sim, site, 100);
    sim.process_building(site, f);
    assert!(held(&sim, idle).is_empty(), "a human's site calls nobody");

    // 5. A fort recruits too, while undamaged.
    let Ground {
        mut sim,
        t,
        citizen,
        ..
    } = ground(false);
    let fort = sim.place_building(0, t.fort, tile_pos(44, 32)).unwrap();
    let idle = spawn(&mut sim, 0, citizen, tile_pos(40, 32));
    sim.buildings[fort].damage = 1;
    let f = due(&sim, fort, 100);
    sim.process_building(fort, f);
    assert!(held(&sim, idle).is_empty(), "a damaged fort calls nobody");
    sim.buildings[fort].damage = 0;
    let f2 = due(&sim, fort, f + 1);
    sim.process_building(fort, f2);
    assert_eq!(held(&sim, idle), [(Body::Build(fort), 0)]);
}

/// A spy's craft table and a unit type that casts it, for `crate::spells::cast`'s
/// tests: the Informer's row as `craftrules.xml` has it (`fbcml`, job 40,
/// ten tiles, `MANA 500`), cast by the returned type.
fn informer_sim() -> (Sim, usize, Types) {
    use crate::tech::{TechTree, TypeDef};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let spy_t = tree.add(TypeDef::unit("Spy", crate::tech::UnitTraits::default()));
    let barracks_t = tree.add(TypeDef::building("Barracks"));
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.barracks].tree = Some(barracks_t);
    let spy = sim.add_unit_type(UnitType {
        hits: 15,
        mana: 1000,
        tree: Some(spy_t),
        ..UnitType::default()
    });
    let mut rows = vec![crate::orders::SpellType::default(); 55];
    rows[(crate::orders::spell::INFORMER - crate::orders::spell::FIRST) as usize] =
        crate::orders::SpellType {
            job_time: 40,
            flags: 0x1826,
            range: 10 * 192,
            mana: 500,
            from: [Some(spy_t), None],
            ..Default::default()
        };
    sim.orders.spells = rows;
    (sim, spy, t)
}

/// **A player's Informer on an enemy building walks to the ring, then
/// casts on its fortieth frame in range** (item 790, `docs/GOLDEN.md`
/// §27, run245). `Group::action_spell` lays one `CastOrder` with the
/// action bit; `do_cast`'s targeted half pays the mana once and, out of
/// range + radius, queues a `MOVE_TO` ahead of it to a ring spot on the
/// target; in range it holds the cast, the started bit set, and on the
/// fortieth frame the building's `infiltrated` takes the caster's player,
/// the order dies and the bit with it.
///
/// Made to fail once with the approach queued `QUEUE_NEW` (the cast is
/// lost), and once with the range taken whole on a building (the ring is
/// farther out than 1,344).
#[test]
fn a_spy_s_informer_walks_to_the_ring_then_casts_on_its_fortieth_frame() {
    use crate::combat::Obj;
    let (mut sim, spy_ty, t) = informer_sim();
    let _ = city_at(&mut sim, &t, 1, 44, 36);
    let b = sim
        .place_building(1, t.barracks, tile_pos(40, 30))
        .expect("the Barracks places");
    finish(&mut sim, b);
    let spy = spawn(&mut sim, 0, spy_ty, tile_pos(20, 30));
    sim.units[spy].mana_burn = 480;
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, spy);
    assert!(sim.push_group(&mut g, true));
    let at = sim.buildings[b].pos;
    let laid = sim.group_action_spell(
        &g,
        crate::orders::spell::INFORMER,
        Some(Obj::Building(b)),
        at,
    );
    assert_eq!(laid, 1);
    {
        let o = &sim.units[spy].orders;
        assert_eq!(o.len(), 1, "one cast: {o:?}");
        assert!(
            matches!(o[0].body, Body::Cast(c) if !c.paid && c.target == Some(Obj::Building(b)))
        );
        assert!(o[0].has(crate::orders::flag::ACTION));
    }
    assert_eq!(sim.units[spy].cast_target, Some(Obj::Building(b)));
    sim.tick();
    {
        let o = &sim.units[spy].orders;
        assert_eq!(o.len(), 2, "the approach ahead of the cast: {o:?}");
        let Body::Move(m) = o[0].body else {
            panic!("the head is the approach: {o:?}")
        };
        assert_eq!(m.kind, MoveKind::MoveTo);
        let d = crate::world::vector_dist(m.dest.x - at.x, m.dest.y - at.y);
        assert!(d <= 960 + 384, "the spot is in range + radius: {d}");
        assert!(matches!(o[1].body, Body::Cast(c) if c.paid));
    }
    assert_eq!(sim.units[spy].mana_burn, 480 - 1 + 500, "paid in mana once");
    let mut first_in_range = None;
    for f in 0..600 {
        sim.tick();
        if first_in_range.is_none() && sim.units[spy].casting {
            first_in_range = Some(f);
        }
        if sim.buildings[b].infiltrated != 0 {
            let start = first_in_range.expect("the cast started before it landed");
            assert_eq!(f - start, 39, "the fortieth frame in range casts");
            break;
        }
    }
    assert_eq!(sim.buildings[b].infiltrated, 1, "who=0's informer is in");
    assert!(
        sim.units[spy].orders.is_empty(),
        "the order died with the cast"
    );
    assert!(!sim.units[spy].casting, "and the started bit with it");
    assert!(sim.units[spy].alive(), "the Informer costs the Spy nothing");
}

/// **The mana waits while the cast runs** (item 790, run245's 756–795):
/// `Unit::process` recovers one point a frame only while `unit_masks &
/// 0x2a000` is clear, and a targeted cast's started bit is one of the
/// three. Made to fail once with the recovery ignoring the bit.
#[test]
fn a_caster_s_mana_waits_while_its_cast_has_started() {
    let (mut sim, spy_ty, _) = informer_sim();
    let spy = spawn(&mut sim, 0, spy_ty, tile_pos(20, 30));
    sim.units[spy].mana_burn = 900;
    sim.tick();
    assert_eq!(sim.units[spy].mana_burn, 899, "one a frame when idle");
    sim.units[spy].casting = true;
    sim.tick();
    sim.tick();
    assert_eq!(
        sim.units[spy].mana_burn, 899,
        "none while the cast has started"
    );
    sim.units[spy].casting = false;
    sim.tick();
    assert_eq!(sim.units[spy].mana_burn, 898);
}

/// **A verified line reads the stack again** (`Unit::do_move@005f7b30`'s
/// TAKE, `5f8c3d`–`5f8c5d`; `docs/GROUPS.md` §32). A goal eight cells off
/// is planned on the world grid, and the straight line to the new top clips
/// a barracks: `find_path` pushes a detour and verifies it. The step must
/// walk at the detour — the top after the check — with its tolerance 0,
/// not at the world entry under it with 384. Great Lakes' `1/40` walked at
/// the world entry for seventeen frames without this (item 795).
#[test]
fn a_detour_the_line_check_pushes_is_the_waypoint() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let _ = city_at(&mut sim, &t, 0, 24, 30);
    let b = sim
        .place_building(0, t.barracks, tile_pos(11, 20))
        .expect("open ground");
    finish(&mut sim, b);
    let u = spawn(&mut sim, 0, citizen, tile_pos(8, 21));
    // The order as the Great Lakes march held it on 19875: `PATHED`, only
    // its `FINAL` entry on the stack, and no waypoint — so the line check
    // on the far goal refuses, the grid roll plans, and TAKE takes the new
    // top (a first `do_move` without `PATHED` plans before the line check
    // and never reaches TAKE).
    let dest = tile_pos(40, 20);
    sim.order_move(u, dest);
    sim.units[u].orders[0].flags |= orders::flag::PATHED;
    sim.units[u].path.push(orders::PathData {
        to: dest,
        tolerance: 0,
        flags: orders::path_flag::FINAL,
    });
    sim.trace.trace_phases = true;
    sim.tick();
    assert!(
        sim.trace
            .phase_marks
            .iter()
            .any(|(l, _)| l == orders::SITE_MOVE_GRID),
        "the planner ran, through the grid roll"
    );
    let n = sim.units[u].path.len();
    assert!(n > 2, "a world plan: {:?}", sim.units[u].path);
    let top = sim.units[u].path[n - 1];
    let under = sim.units[u].path[n - 2];
    assert_eq!(
        (top.tolerance, under.tolerance),
        (0, 384),
        "a detour over a world entry: {:?}",
        sim.units[u].path
    );
    let Some(orders::Body::Move(m)) = sim.units[u].orders.front().map(|o| &o.body) else {
        panic!("still moving");
    };
    assert_eq!(
        (m.waypoint, sim.units[u].tolerance),
        (top.to, 0),
        "the step walks at the detour"
    );
}

/// **A gather point on a unit that dies falls to the ground where it
/// stood** (item 3989, `docs/GOLDEN.md` §182; adjudication 2 row 32).
/// `Unit::close@0060ee50:288`'s `HotKeyGroups::kill` reaches
/// `Build::replace_gather@00622d10` for each of the owner's buildings with
/// a gather list: an action-3 point naming `(o, who)` whose object shares
/// the dying unit's captain becomes action 0 at the dying unit's position,
/// with no hotkey group to name a successor. A point on another unit, and
/// a point of another action, stand.
///
/// Made to fail by the call in [`Sim::close_count`] removed, or by its
/// gate taken to the count's decoy test (a decoy's close renames the
/// point too).
#[test]
fn a_gather_point_on_a_unit_that_dies_falls_to_the_ground_where_it_stood() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let a = spawn(&mut sim, 0, citizen, tile_pos(36, 36));
    let other = spawn(&mut sim, 0, citizen, tile_pos(30, 36));
    let at = |x, y, action| crate::cities::rally::GatherPoint {
        pos: Pos::new(x, y),
        action,
    };
    let (ao, oo) = (
        i32::from(sim.units[a].index),
        i32::from(sim.units[other].index),
    );
    sim.buildings[b].gather = vec![at(ao, 0, 3), at(oo, 0, 3), at(ao, 0, 0)];
    let stood = sim.units[a].pos;
    sim.units[a].decoy = true;
    sim.die_with(a, 1);
    assert_eq!(
        sim.buildings[b].gather,
        vec![at(stood.x, stood.y, 0), at(oo, 0, 3), at(ao, 0, 0)],
        "the point on the dead unit is on the ground where it stood"
    );
}

/// **A gather point on a unit that dies names its hot key's new leader**
/// (item 4835, `docs/CLIENT_INPUT.md` §22.5): `HotKeyGroups::kill@00714e30`
/// takes the dying unit out of each of its owner's slots that holds it, and
/// the first slot left with members names the successor `find_leader`
/// picks, so `Build::replace_gather@00622d10` keeps the point at action 3
/// on that unit's number. run1844's `3/2047` on `3/139`, 17191.
///
/// Made to fail by `replace_gather`'s successor dropped (the point falls
/// to the ground), or by the slot's `Group::kill` left out (the list keeps
/// the dead number).
#[test]
fn a_gather_point_on_a_unit_that_dies_names_its_hot_key_s_new_leader() {
    use crate::groups::hotkey::HotKeySlot;
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let a = spawn(&mut sim, 0, citizen, tile_pos(36, 36));
    let other = spawn(&mut sim, 0, citizen, tile_pos(30, 36));
    let at = |x, y, action| crate::cities::rally::GatherPoint {
        pos: Pos::new(x, y),
        action,
    };
    let (ao, oo) = (sim.units[a].index, sim.units[other].index);
    sim.orders.hotkeys.insert(
        1,
        HotKeySlot {
            who: 0,
            num: 2,
            list: vec![ao, oo],
            off: vec![(5, 6), (7, 8)],
            curr: vec![(0, 0), (1, 1)],
            angles: vec![3, 4],
            stamp: -1,
            ..HotKeySlot::default()
        },
    );
    sim.buildings[b].gather = vec![at(i32::from(ao), 0, 3)];
    sim.die_with(a, 1);
    assert_eq!(
        sim.buildings[b].gather,
        vec![at(i32::from(oo), 0, 3)],
        "the point names the slot's new leader"
    );
    let s = sim.hotkey_slot(1).unwrap();
    assert_eq!(
        (s.num, s.list.clone(), s.off.clone(), s.angles.clone()),
        (1, vec![oo], vec![(7, 8)], vec![4]),
        "the dead number leaves the slot and the arrays shift down with it"
    );
    assert_eq!(s.stamp, sim.frame, "stamped with the frame");
}

/// **A rally asks for the camp itself, not its line** (item 5593,
/// `docs/RECGAME.md` §238): `action_gather_point@006ff1b0` pushes
/// `FILTER_TYPE` (`6ff3cd`, `6ff417`), and a building's `is(type, 1)` is its
/// own type alone. No shipped building is `FROM` a Woodcutter's Camp or a
/// Mine, so the install cannot tell the two apart. Made to fail with the
/// line.
#[test]
fn a_rally_asks_for_the_camp_itself_and_not_its_line() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let camp = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
    let rung = sim.add_build_type(bt(Ident::Other, Some(camp), "ga", 4, 4, 150, 400, 0));
    sim.plant_camp_forest(tile_pos(24, 30));
    let b = sim.place_building(0, camp, tile_pos(24, 30)).unwrap();
    finish(&mut sim, b);
    let at = sim.buildings[b].pos;
    let find = |sim: &Sim| sim.nearest_friendly_building(0, at, Ident::Woodcutter, 0x600);
    assert_eq!(find(&sim), Some(b), "the camp itself");
    sim.buildings[b].ty = Some(rung);
    assert_eq!(find(&sim), None, "a type of its line");
}

/// **The gather point's command** (item 928, `docs/GOLDEN.md` §39,
/// run312): `Group::action_gather_point` gives a training building one
/// point, replaced by the next press and appended under `add_to_end`; the
/// Clear empties it; a click on the building's own footprint is the
/// "inside" point (−1, −1, 0).
#[test]
fn a_rally_press_writes_one_point_replaced_by_the_next_and_the_clear_empties_it() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let at = |x, y, action| crate::cities::rally::GatherPoint {
        pos: Pos::new(x, y),
        action,
    };
    sim.action_gather_point(0, &[b], Pos::new(1344, 12096), 0, false);
    assert_eq!(sim.buildings[b].gather, vec![at(1344, 12096, 0)]);
    sim.action_gather_point(0, &[b], Pos::new(5000, 6000), 1, false);
    assert_eq!(sim.buildings[b].gather, vec![at(5000, 6000, 1)], "replaced");
    sim.action_gather_point(0, &[b], Pos::new(7000, 8000), 0, true);
    assert_eq!(
        sim.buildings[b].gather.len(),
        2,
        "appended under add_to_end"
    );
    sim.action_gather_point(0, &[b], Pos::new(-1, -1), 0, false);
    assert!(sim.buildings[b].gather.is_empty(), "the Clear");
    let own = sim.buildings[b].pos;
    sim.action_gather_point(0, &[b], own, 1, false);
    assert_eq!(sim.buildings[b].gather, vec![at(-1, -1, 0)], "on itself");
    assert!(sim.gather_inside(b));
}

/// A Barracks and a trained squad of three, for the rally tests below.
fn rally_barracks(sim: &mut Sim) -> (Types, usize, usize) {
    let t = install_types(sim);
    let _ = city_at(sim, &t, 0, 32, 32);
    let mut squad = hoplite_type(t.barracks);
    squad.combat.uber_size = 3;
    squad.combat.block_radius = 48;
    let squad = sim.add_unit_type(squad);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(sim, b);
    (t, b, squad)
}

/// Run1827, slot 55: the hot-key override counts living members without
/// shifting a retired member's number or formation data (item 4646).
#[test]
fn a_trainee_appends_after_a_retired_hotkey_member_and_keeps_the_stored_role() {
    use crate::groups::hotkey::HotKeySlot;

    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut kind = citizen_type(t.village);
    kind.cols.role = 0x20;
    let ty = sim.add_unit_type(kind);
    let retired = spawn(&mut sim, 0, ty, tile_pos(8, 8));
    let target = spawn(&mut sim, 0, ty, tile_pos(10, 8));
    let recruit = spawn(&mut sim, 0, ty, tile_pos(12, 8));
    let target_o = sim.units[target].index;
    let dead_o = sim.units[retired].index;
    let new_o = sim.units[recruit].index;
    sim.units[retired].health = 0;
    let slot = HotKeySlot {
        who: 0,
        num: 2,
        list: vec![dead_o, target_o],
        off: vec![(1, 2), (3, 4)],
        curr: vec![(5, 6), (7, 8)],
        angles: vec![9, 10],
        role: 0x8000,
        ..Default::default()
    };
    sim.orders.hotkeys.insert(1, slot);
    sim.copy_rally_hotkeys(i32::from(target_o), 0, recruit);
    let slot = sim.hotkey_slot(1).unwrap().clone();
    assert_eq!(slot.num, 3);
    assert_eq!(slot.list, [dead_o, target_o, new_o]);
    assert_eq!(slot.off, [(1, 2), (3, 4), (0, 0)]);
    assert_eq!(slot.curr, [(5, 6), (7, 8), (0, 0)]);
    assert_eq!(slot.angles, [9, 10, 0]);
    assert_eq!(slot.role, 0x8020);
    sim.frame += 1;
    sim.copy_rally_hotkeys(i32::from(target_o), 0, recruit);
    assert_eq!(sim.hotkey_slot(1), Some(&slot));

    // The original uses the stored count for capacity even with retired members.
    let mut full = slot.clone();
    full.num = 128;
    full.list = vec![dead_o; 128];
    full.list[0] = target_o;
    full.off.resize(128, (1, 2));
    full.curr.resize(128, (3, 4));
    full.angles.resize(128, 5);
    sim.orders.hotkeys.insert(1, full.clone());
    sim.copy_rally_hotkeys(i32::from(target_o), 0, recruit);
    assert_eq!(sim.hotkey_slot(1), Some(&full));
}

/// **A squad trained under a ground point** (run312's `0/11`..`0/13` on
/// 856): it leaves on the bearing to the point, not due south, and each
/// member is sent there under one group move, `ATTACK_TO` for an armed
/// unit made at a Barracks. With no point it leaves south with no order.
#[test]
fn a_squad_trained_under_a_ground_point_leaves_toward_it_and_attack_moves_there_as_one_group() {
    let mut sim = world_sim();
    let (_, b, squad) = rally_barracks(&mut sim);
    let home = sim.buildings[b].pos;
    let plain = sim.build_train(b, squad).unit;
    assert!(
        sim.units[plain].pos.y > home.y,
        "no point: out on the south"
    );
    assert!(sim.units[plain].orders.is_empty());

    let point = Pos::new(home.x - 2000, home.y - 2000);
    sim.action_gather_point(0, &[b], point, 0, false);
    let cap = sim.build_train(b, squad).unit;
    let p = sim.units[cap].pos;
    assert!(p.x < home.x && p.y < home.y, "out on the north-west: {p:?}");
    let mut ids = Vec::new();
    for m in sim.squad_members(cap) {
        let Some(crate::orders::Order {
            body: crate::orders::Body::Move(mv),
            ..
        }) = sim.units[m].orders.front()
        else {
            panic!("member {m} has no move: {:?}", sim.units[m].orders);
        };
        assert_eq!(mv.kind, crate::orders::MoveKind::AttackTo);
        ids.push(mv.group.map(|g| g.id));
    }
    assert!(
        ids[0].is_some() && ids.iter().all(|&i| i == ids[0]),
        "one group: {ids:?}"
    );
}

/// **A unit trained under its trainer's own point stays in** (run312's
/// `0/14`..`0/16`, inside `0/2008` from 953).
#[test]
fn a_squad_trained_under_its_trainer_s_own_point_stays_inside() {
    let mut sim = world_sim();
    let (_, b, squad) = rally_barracks(&mut sim);
    let own = sim.buildings[b].pos;
    sim.action_gather_point(0, &[b], own, 1, false);
    let cap = sim.build_train(b, squad).unit;
    assert_eq!(sim.units[cap].inside, Some(b));
    assert!(sim.units[cap].orders.is_empty());
}

/// **A squad trained under a friendly building's point garrisons it**
/// (run312's Bowmen into `0/2008`, a `GARRISONORDER` each on 1060).
#[test]
fn a_squad_trained_under_a_friendly_building_s_point_garrisons_it() {
    let mut sim = world_sim();
    let (t, b, squad) = rally_barracks(&mut sim);
    let other = sim.place_building(0, t.barracks, tile_pos(48, 40)).unwrap();
    finish(&mut sim, other);
    let there = sim.buildings[other].pos;
    sim.action_gather_point(0, &[b], there, 1, false);
    let cap = sim.build_train(b, squad).unit;
    for m in sim.squad_members(cap) {
        assert!(
            matches!(
                sim.units[m].orders.front().map(|o| &o.body),
                Some(crate::orders::Body::Garrison { building, .. }) if *building == other
            ),
            "member {m}: {:?}",
            sim.units[m].orders
        );
    }
}

/// **A squad trained under a point on an enemy's building attack-moves
/// to the point itself** (item 4557, `come_out`'s enemy arm: the 2017
/// sample's Bushi out of `3/2041` on 6927, the point (4433, 30955) on
/// `2/2010`). The group's move is `QUEUE_NEW` with no action bit, and its
/// origin is the point as pressed — off the 48-grid — never the free spot
/// the squad's own sweep would snap it to.
#[test]
fn a_squad_trained_under_an_enemy_building_s_point_attack_moves_to_the_point_itself() {
    let mut sim = world_sim();
    let (t, b, squad) = rally_barracks(&mut sim);
    let _ = city_at(&mut sim, &t, 1, 56, 56);
    let theirs = sim.place_building(1, t.barracks, tile_pos(56, 49)).unwrap();
    finish(&mut sim, theirs);
    sim.declare_war(0, 1);
    let there = sim.buildings[theirs].pos;
    let point = Pos::new(there.x + 7, there.y - 19);
    assert_ne!(point.x % 48, 24, "the point is off the 48-grid");
    assert!(sim.covers_tile(theirs, point.tile()));
    sim.action_gather_point(0, &[b], point, 0, false);
    let cap = sim.build_train(b, squad).unit;
    let mut ids = Vec::new();
    for m in sim.squad_members(cap) {
        let Some(crate::orders::Order {
            flags,
            body: crate::orders::Body::Move(mv),
        }) = sim.units[m].orders.front()
        else {
            panic!("member {m} has no move: {:?}", sim.units[m].orders);
        };
        assert_eq!(mv.kind, crate::orders::MoveKind::AttackTo, "member {m}");
        assert_eq!(
            flags & crate::orders::flag::ACTION,
            0,
            "member {m}: no action bit"
        );
        let g = mv.group.expect("a group move");
        assert_eq!(
            g.orig, point,
            "member {m}: the group's point is the point itself"
        );
        assert_eq!(
            sim.units[m].orders.len(),
            1,
            "member {m}: QUEUE_NEW, one order"
        );
        ids.push(g.id);
    }
    assert!(ids.iter().all(|&i| i == ids[0]), "one group: {ids:?}");
}

/// **A lone unit not made at a Barracks, Stable or Dock walks to its
/// point with a plain move** (run312's Citizen `0/10` on 760, a
/// `MOVEORDER` to the Woodcutter's point and no gather order).
#[test]
fn a_lone_unit_trained_under_a_ground_point_walks_there_with_a_plain_move() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, _) = city_at(&mut sim, &t, 0, 32, 32);
    let walker = sim.add_unit_type(hoplite_type(t.village));
    let home = sim.buildings[city].pos;
    let point = Pos::new(home.x + 1500, home.y - 1500);
    sim.action_gather_point(0, &[city], point, 0, false);
    let u = sim.build_train(city, walker).unit;
    let Some(crate::orders::Order {
        body: crate::orders::Body::Move(mv),
        ..
    }) = sim.units[u].orders.front()
    else {
        panic!("no move: {:?}", sim.units[u].orders);
    };
    assert_eq!(mv.kind, crate::orders::MoveKind::MoveTo);
    assert!(mv.group.is_none());
    let p = sim.units[u].pos;
    assert!(p.x > home.x && p.y < home.y, "out on the north-east: {p:?}");
}

/// **A City's click on a forest takes its Woodcutter's point** (run312's
/// `0/2000` on 652: (3936, 28128) pressed, (4224, 28608) stored). Only a
/// group of City centres snaps, only within `0x600`, and the action is
/// kept.
#[test]
fn a_city_s_rally_on_a_forest_takes_its_woodcutter_s_point() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, _) = city_at(&mut sim, &t, 0, 32, 32);
    let camp_t = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
    // Placed by hand: `place_building` wants forest under a camp.
    let camp = sim.add_building(0, tile_pos(44, 32), 2);
    sim.buildings[camp].ty = Some(camp_t);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 48)).unwrap();
    finish(&mut sim, b);
    let camp_at = sim.buildings[camp].pos;
    let forest = tile_pos(46, 32);
    sim.world.set_tile_mask(forest.tile(), 0x30);
    sim.action_gather_point(0, &[city], forest, 0, false);
    assert_eq!(sim.buildings[city].gather[0].pos, camp_at, "snapped");
    assert_eq!(sim.buildings[city].gather[0].action, 0, "the action kept");
    sim.action_gather_point(0, &[city, b], forest, 0, false);
    assert_eq!(
        sim.buildings[city].gather[0].pos, forest,
        "not every member a City"
    );
    let far = tile_pos(60, 32);
    sim.world.set_tile_mask(far.tile(), 0x30);
    sim.action_gather_point(0, &[city], far, 0, false);
    assert_eq!(
        sim.buildings[city].gather[0].pos, far,
        "no Woodcutter within 0x600"
    );
}

/// **The City's snap reaches the ring's cells, measured in tiles, and
/// only its own finished camps** (item 5014, `docs/RECGAME.md` §20.1):
/// `ObjectsData::find_building@0065d260` with radius 0x600 walks
/// `circle_radius[2]` cells round the point and compares `vector_dist`
/// of the tile offsets. Run1974's capital rally on 15602 stood 1,416 and
/// 936 units from the Woodcutter `0/2011` the original snapped it to —
/// 1,725 by a world-unit distance, which never reached it. Here the camp
/// is (7, 5) tiles off, 1,686 world units, two cells and one away; an
/// ally's camp nearer (`SEARCH_FRIENDLY` is the asker alone, case 1 of
/// `Search::valid_search@0067daa0`) and the asker's own unfinished one
/// (vslot `+0x4c`, `WallData::is_active`) are passed over.
#[test]
fn a_city_s_rally_snaps_across_the_ring_s_cells_to_its_own_finished_camp() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, _) = city_at(&mut sim, &t, 0, 32, 32);
    let camp_t = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
    let point = tile_pos(46, 40);
    sim.world.set_tile_mask(point.tile(), 0x30);
    let camp = sim.add_building(0, tile_pos(53, 45), 2);
    sim.buildings[camp].ty = Some(camp_t);
    let camp_at = sim.buildings[camp].pos;
    let (dx, dy) = (camp_at.x - point.x, camp_at.y - point.y);
    assert!(
        crate::world::vector_dist(dx, dy) > 0x600,
        "past 0x600 world units: ({dx}, {dy})"
    );
    sim.make_allies(0, 1);
    let theirs = sim.add_building(1, tile_pos(48, 41), 2);
    sim.buildings[theirs].ty = Some(camp_t);
    let site = sim.add_building(0, tile_pos(47, 42), 2);
    sim.buildings[site].ty = Some(camp_t);
    sim.buildings[site].active = false;
    sim.action_gather_point(0, &[city], point, 0, false);
    assert_eq!(
        sim.buildings[city].gather[0].pos, camp_at,
        "its own finished camp, across the ring"
    );
}

/// **A trained member's turn to its captain's gather bearing flips its
/// mirror** (run312's `0/12` and `0/13` on 856): the member's angle is
/// `Unit::set_angle`'s, whose `reversing` test flips the mirror past 90°;
/// the captain's is a bare store and keeps its own.
#[test]
fn a_member_turned_past_ninety_degrees_to_its_captain_s_bearing_flips_its_mirror() {
    let mut sim = world_sim();
    let (_, b, squad) = rally_barracks(&mut sim);
    let home = sim.buildings[b].pos;
    sim.action_gather_point(0, &[b], Pos::new(home.x - 2000, home.y - 2000), 0, false);
    let cap = sim.build_train(b, squad).unit;
    let before = crate::Movement::at(home).mirror;
    assert_eq!(
        sim.units[cap].movement.mirror, before,
        "the captain keeps its own"
    );
    for m in sim.squad_members(cap).into_iter().filter(|&m| m != cap) {
        assert_ne!(sim.units[m].movement.mirror, before, "member {m} flipped");
    }
}

/// The first candidate of `b`'s land exit ring on `bearing`, snapped to
/// its quarter-tile centre, for the re-seat tests below.
fn ring_first(sim: &Sim, b: usize, bearing: crate::movement::Angle) -> Pos {
    let t = sim.buildings[b].ty.unwrap();
    let (xs, ys) = (
        sim.tables.build_types[t].x_size,
        sim.tables.build_types[t].y_size,
    );
    let r = (xs + ys) * 0x30 + sim.tables.tuning.unit_train_distance;
    let home = sim.buildings[b].pos;
    let x = home.x + crate::movement::sin_component(bearing, r);
    let y = home.y - crate::movement::cos_component(bearing, r);
    Pos::new(x.div_euclid(48) * 48 + 24, y.div_euclid(48) * 48 + 24)
}

/// **A squad trained under a building's point is re-seated on the bearing
/// to that building** (item 945, run312's Bowmen `0/17` on 1060):
/// `come_out`'s routing sweeps the captain round its trainer again from
/// `find_angle(building − trainer)`, due east here, and not from the
/// gather block's bearing to the free spot beside it; the members stay
/// where the exit seated them.
#[test]
fn a_squad_trained_under_a_building_s_point_is_re_seated_on_the_bearing_to_that_building() {
    let mut sim = world_sim();
    let (t, b, squad) = rally_barracks(&mut sim);
    let other = sim.place_building(0, t.barracks, tile_pos(48, 40)).unwrap();
    finish(&mut sim, other);
    let there = sim.buildings[other].pos;
    let home = sim.buildings[b].pos;
    sim.action_gather_point(0, &[b], there, 1, false);
    let cap = sim.build_train(b, squad).unit;
    let east = crate::movement::find_angle(there.x - home.x, there.y - home.y);
    let exit = ring_first(&sim, b, sim.units[cap].movement.heading);
    assert_ne!(exit, ring_first(&sim, b, east), "the two bearings differ");
    assert_eq!(sim.units[cap].pos, ring_first(&sim, b, east));
    for m in sim.squad_members(cap).into_iter().filter(|&m| m != cap) {
        let d = crate::world::vector_dist(sim.units[m].pos.x - exit.x, sim.units[m].pos.y - exit.y);
        assert!(d <= 480, "member {m} seated round the exit: {d}");
    }
}

/// **A lone unit's move arm re-seats it again, on the exit's own bearing**
/// (item 945, run312's Citizen `0/10` on 760, its point on the
/// Woodcutter): the building point's re-seat moves it off its exit point,
/// and the lone arm's sweep from `find_angle(spot − trainer)` puts it back.
#[test]
fn a_lone_unit_under_a_building_s_point_is_put_back_on_its_exit_bearing() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, _) = city_at(&mut sim, &t, 0, 32, 32);
    let walker = sim.add_unit_type(hoplite_type(t.village));
    let b = sim.place_building(0, t.barracks, tile_pos(40, 32)).unwrap();
    finish(&mut sim, b);
    let there = sim.buildings[b].pos;
    let home = sim.buildings[city].pos;
    sim.action_gather_point(0, &[city], there, 0, false);
    let u = sim.build_train(city, walker).unit;
    let bearing = sim.units[u].movement.heading;
    let east = crate::movement::find_angle(there.x - home.x, there.y - home.y);
    assert_ne!(
        ring_first(&sim, city, bearing),
        ring_first(&sim, city, east),
        "the two bearings differ"
    );
    assert_eq!(sim.units[u].pos, ring_first(&sim, city, bearing));
}

/// **A squad trained under two points walks to the first and attack-moves
/// to the second** (item 955, run338's `0/17`..`0/19` on 953): `come_out`'s
/// routing walks the list from its head, the first point a waypoint sent
/// under `MOVE_TO` and the last under its own kind, both `QUEUE_LAST` and
/// one group; the exit leaves on the bearing to the head.
#[test]
fn a_squad_trained_under_two_points_moves_to_the_first_then_attack_moves_to_the_second() {
    let mut sim = world_sim();
    let (_, b, squad) = rally_barracks(&mut sim);
    let home = sim.buildings[b].pos;
    let first = Pos::new(home.x + 1536, home.y - 1536);
    let second = Pos::new(home.x - 1536, home.y - 3072);
    sim.action_gather_point(0, &[b], first, 0, false);
    sim.action_gather_point(0, &[b], second, 0, true);
    let cap = sim.build_train(b, squad).unit;
    let p = sim.units[cap].pos;
    assert!(p.x > home.x && p.y < home.y, "out toward the head: {p:?}");
    for m in sim.squad_members(cap) {
        let legs: Vec<_> = sim.units[m]
            .orders
            .iter()
            .map(|o| match &o.body {
                crate::orders::Body::Move(mv) => (mv.kind, mv.dest, mv.group.map(|g| g.id)),
                other => panic!("member {m}: {other:?}"),
            })
            .collect();
        assert_eq!(legs.len(), 2, "member {m}: {legs:?}");
        assert_eq!(legs[0].0, crate::orders::MoveKind::MoveTo);
        assert_eq!(legs[1].0, crate::orders::MoveKind::AttackTo);
        assert!(
            crate::world::vector_dist(legs[0].1.x - first.x, legs[0].1.y - first.y) < 480,
            "member {m}'s first leg near the head: {legs:?}"
        );
        assert!(
            crate::world::vector_dist(legs[1].1.x - second.x, legs[1].1.y - second.y) < 480,
            "member {m}'s second leg near the tail: {legs:?}"
        );
    }
}

/// **A squad trained under a point on a unit is re-seated on the bearing
/// to that unit** (item 955, run338's `0/13` on 858, its point on the
/// Chariot `0/10`): with no building at the last point,
/// `find_unit_with_radius` finds the unit whose body covers it, and the
/// routing sweeps the captain round its trainer again from
/// `find_angle(unit − trainer)`; the members stay where the exit seated
/// them.
#[test]
fn a_squad_trained_under_a_point_on_a_unit_is_re_seated_on_the_bearing_to_that_unit() {
    let mut sim = world_sim();
    let (t, b, squad) = rally_barracks(&mut sim);
    let home = sim.buildings[b].pos;
    let there = Pos::new(home.x - 648, home.y + 1272);
    let mut standing = hoplite_type(t.barracks);
    standing.combat.block_radius = 48;
    standing.combat.big_radius = 48;
    let standing = sim.add_unit_type(standing);
    let _ = spawn(&mut sim, 0, standing, there);
    sim.action_gather_point(0, &[b], there, 1, false);
    let cap = sim.build_train(b, squad).unit;
    let toward = crate::movement::find_angle(there.x - home.x, there.y - home.y);
    let exit = ring_first(&sim, b, sim.units[cap].movement.heading);
    assert_ne!(exit, ring_first(&sim, b, toward), "the two bearings differ");
    assert_eq!(sim.units[cap].pos, ring_first(&sim, b, toward));
}

/// **A point on a building with a unit on it re-seats twice: on the
/// bearing to the building, then on the bearing to the unit** (item 4921,
/// run1920's packet, row 38's Citizen `0/19` on 3181): `come_out:1441`
/// sends a trainee no building arm ordered to `LAB_00619aa7`, and the
/// unit search runs there with a building at the point as well as
/// without one. A squad's last re-seat is where its captain stands.
#[test]
fn a_point_on_a_building_with_a_unit_on_it_re_seats_on_the_bearing_to_the_unit() {
    let mut sim = world_sim();
    let (t, b, squad) = rally_barracks(&mut sim);
    let other = sim.place_building(0, t.barracks, tile_pos(48, 40)).unwrap();
    finish(&mut sim, other);
    let there = sim.buildings[other].pos;
    let home = sim.buildings[b].pos;
    let mut standing = hoplite_type(t.barracks);
    standing.combat.block_radius = 48;
    standing.combat.big_radius = 480;
    let standing = sim.add_unit_type(standing);
    let at = Pos::new(there.x + 288, there.y - 288);
    let _ = spawn(&mut sim, 0, standing, at);
    sim.action_gather_point(0, &[b], there, 0, false);
    let cap = sim.build_train(b, squad).unit;
    let to_building = crate::movement::find_angle(there.x - home.x, there.y - home.y);
    let to_unit = crate::movement::find_angle(at.x - home.x, at.y - home.y);
    assert_ne!(
        ring_first(&sim, b, to_building),
        ring_first(&sim, b, to_unit),
        "the two bearings differ"
    );
    assert_eq!(sim.units[cap].pos, ring_first(&sim, b, to_unit));
}

/// **The unit on a gather point is the first of the point's own cell's
/// chain whose body covers it, not the first of the array** (item 5612,
/// `docs/RECGAME.md` §249; `ObjectsData::find_unit_with_radius@00659890`'s
/// cell walk, `circle_radius[1]` cells from the centre out). Row 2036's
/// all-clear on 15,440: the capital's point (59808, 25824) is under the
/// Bomber `0/40`, in flight at (60130, 25752) one cell east with a
/// `big_radius` of 336, and under the Citizen `0/63` at (59832, 25848), in
/// the point's own cell. The original re-seats the nineteen on the bearing
/// to the Citizen. With fewer units than the walk has cells the original
/// goes down the players' arrays, and there the lower number is found.
#[test]
fn a_point_under_two_bodies_finds_the_one_in_its_own_cell() {
    for (fillers, own_cell) in [(24, true), (0, false)] {
        let mut sim = world_sim();
        let (t, _, _) = rally_barracks(&mut sim);
        let body = |sim: &mut crate::Sim, big: i32| {
            let mut ty = hoplite_type(t.barracks);
            ty.combat.block_radius = 48;
            ty.combat.big_radius = big;
            sim.add_unit_type(ty)
        };
        let (wide, slim) = (body(&mut sim, 336), body(&mut sim, 48));
        // Row 2036's three places, a cell's corner for the map's origin.
        let c = tile_pos(40, 40).cell();
        let at = |x: i32, y: i32| Pos::new(c.x * 768 + x, c.y * 768 + y);
        let point = at(672, 480);
        let over = spawn(&mut sim, 0, wide, at(994, 408));
        let beside = spawn(&mut sim, 0, slim, at(696, 504));
        assert_ne!(sim.units[over].pos.cell(), point.cell());
        assert_eq!(sim.units[beside].pos.cell(), point.cell());
        for k in 0..fillers {
            let _ = spawn(&mut sim, 0, slim, tile_pos(4 + 2 * k, 4));
        }
        let want = if own_cell { beside } else { over };
        assert_eq!(sim.unit_at_point(point, 0), Some(want), "{fillers} fillers");
    }
}

/// **Two bodies in one cell: the chain's order decides, not the units'
/// numbers** (items 5612 and 5613). Row 2037 on 3,180: the head of cell
/// (62, 24) is `0/7`, 290 off the point, then `0/5` and `0/1`, which both
/// cover it, and the original finds `0/5`. A cell's chain is newest first,
/// so a body moved off the chain and back is found before the other.
#[test]
fn a_point_under_two_bodies_of_one_cell_finds_the_first_on_the_chain() {
    let mut sim = world_sim();
    let (t, _, _) = rally_barracks(&mut sim);
    let mut ty = hoplite_type(t.barracks);
    ty.combat.block_radius = 48;
    ty.combat.big_radius = 48;
    let slim = sim.add_unit_type(ty);
    let c = tile_pos(40, 40).cell();
    let at = |x: i32, y: i32| Pos::new(c.x * 768 + x, c.y * 768 + y);
    // The row's places: on the point, 36 off it, and 290 off it.
    let point = at(672, 672);
    let on = spawn(&mut sim, 0, slim, point);
    let near = spawn(&mut sim, 0, slim, at(648, 648));
    let far = spawn(&mut sim, 0, slim, at(667, 382));
    for k in 0..24 {
        let _ = spawn(&mut sim, 0, slim, tile_pos(4 + 2 * k, 4));
    }
    assert_eq!(sim.cell_chain(point.cell()), [far, near, on]);
    assert_eq!(sim.unit_at_point(point, 0), Some(near));
    sim.chain_remove(on);
    sim.chain_add(on);
    assert_eq!(sim.cell_chain(point.cell()), [on, far, near]);
    assert_eq!(sim.unit_at_point(point, 0), Some(on));
}

/// **An armed trainee whose point holds an enemy's unit attacks it and
/// takes no move** (item 5381, `docs/RECGAME.md` §193; `Unit::come_out@
/// 00617c10`, `619c10`..`619d6f`): after the third re-seat, an armed
/// trainee (`+0x1e8`) whose found unit `is_enemy` takes
/// `add_attack_order(found, QUEUE_LAST, m, m)` down the squad, `m` the
/// point's action nonzero, and the routing ends. Row 129's Citizen `0/16`
/// on 3,744 (run2590): type 10, flags 0, on `3/14`, mandatory 0.
#[test]
fn an_armed_trainee_whose_point_holds_an_enemy_s_unit_attacks_it_and_takes_no_move() {
    for action in [0, 1] {
        let mut sim = world_sim();
        let (t, b, squad) = rally_barracks(&mut sim);
        let mut standing = hoplite_type(t.barracks);
        standing.combat.block_radius = 48;
        standing.combat.big_radius = 480;
        let standing = sim.add_unit_type(standing);
        let home = sim.buildings[b].pos;
        let at = Pos::new(home.x + 1200, home.y - 1200);
        let enemy = spawn(&mut sim, 1, standing, at);
        sim.declare_war(0, 1);
        assert!(sim.is_enemy(0, 1));
        sim.action_gather_point(0, &[b], at, action, false);
        let cap = sim.build_train(b, squad).unit;
        let members = sim.squad_members(cap);
        assert!(members.len() > 1, "a squad");
        for m in members {
            let orders = &sim.units[m].orders;
            assert_eq!(orders.len(), 1, "action {action}, member {m}: {orders:?}");
            let crate::orders::Order {
                flags,
                body: crate::orders::Body::Attack(a),
            } = &orders[0]
            else {
                panic!("action {action}, member {m}: no attack: {orders:?}");
            };
            assert_eq!(
                a.target.map(|(o, who, _)| (o, who)),
                Some((sim.units[enemy].index, 1)),
                "action {action}, member {m}: on the enemy's unit"
            );
            assert_eq!(a.mandatory, action != 0, "action {action}, member {m}");
            assert_eq!(
                flags & crate::orders::flag::ACTION != 0,
                action != 0,
                "action {action}, member {m}: the action bit"
            );
        }
    }
}

/// **A Citizen trained under its own gather building's point, action 1,
/// is sent to gather there; under its own unfinished building's point, to
/// build it** (item 955, run338's `0/12` on 824 and `0/16` on 938): the
/// routing's citizen arms, each ending it before any move.
#[test]
fn a_citizen_under_a_point_on_its_own_building_gathers_there_or_builds_it() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, _) = city_at(&mut sim, &t, 0, 32, 32);
    let mut ct = citizen_type(t.village);
    ct.type_index = 0x32;
    let citizen = sim.add_unit_type(ct);
    let camp_t = sim.add_build_type(bt(Ident::Woodcutter, None, "ga", 4, 4, 150, 400, 0));
    let camp = sim.add_building(0, tile_pos(44, 32), 2);
    sim.buildings[camp].ty = Some(camp_t);
    let camp_at = sim.buildings[camp].pos;
    sim.action_gather_point(0, &[city], camp_at, 1, false);
    let u = sim.build_train(city, citizen).unit;
    assert!(
        sim.units[u]
            .orders
            .iter()
            .any(|o| matches!(&o.body, crate::orders::Body::Gather(g) if g.building == camp)),
        "a gather order on the camp: {:?}",
        sim.units[u].orders
    );
    let site = sim.place_building(0, t.barracks, tile_pos(40, 24)).unwrap();
    assert!(!sim.buildings[site].active);
    let site_at = sim.buildings[site].pos;
    sim.action_gather_point(0, &[city], site_at, 1, false);
    let v = sim.build_train(city, citizen).unit;
    assert!(
        sim.units[v]
            .orders
            .iter()
            .any(|o| matches!(o.body, crate::orders::Body::Build(s) if s == site)),
        "a build order on the site: {:?}",
        sim.units[v].orders
    );
}

/// **A lone unit under a ground point counts itself in its re-seat**
/// (item 955, run338's Citizens `0/11` on 718, `0/12` on 824 and `0/16` on
/// 938): the lone arm sweeps its trainer's ring again from the exit's own
/// bearing, and under `FILTER_ALL` the unit standing on the first
/// candidate is a candidate's blocker like any other, so it moves one
/// candidate on.
#[test]
fn a_lone_unit_under_a_ground_point_is_re_seated_past_the_spot_it_stands_on() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, _) = city_at(&mut sim, &t, 0, 32, 32);
    let mut walker = hoplite_type(t.village);
    walker.combat.block_radius = 48;
    walker.combat.big_radius = 24;
    let walker = sim.add_unit_type(walker);
    let home = sim.buildings[city].pos;
    let point = Pos::new(home.x + 1500, home.y + 300);
    sim.action_gather_point(0, &[city], point, 0, false);
    let u = sim.build_train(city, walker).unit;
    let bearing = sim.units[u].movement.heading;
    let exit = ring_first(&sim, city, bearing);
    let p = sim.units[u].pos;
    assert_ne!(p, exit, "counted: not left on the spot it stood on");
    let d = crate::world::vector_dist(p.x - exit.x, p.y - exit.y);
    assert!(
        d <= 480,
        "one candidate on, on the same ring: {p:?} against {exit:?}"
    );
}

/// **A city hit by another player stops healing for two decay ticks**
/// (item 1034, `docs/COMBAT.md` §69): `Object::take_damage`'s `city_flags
/// |= 0xe` on any building of the city, then `Build::process`'s 200-frame
/// decay on the city building — `CITY_ATTACKING` on the first tick,
/// `CITY_UNDER_ATTACK`, the heal's veto, on the second. Its own owner's
/// hit and attrition set nothing. Great Lakes' 4690 was a city that healed
/// off its first wound while the original's held it.
///
/// Made to fail by taking the setter out of `damage_building` (the
/// second assertion), and by clearing `0x2` on the first decay tick.
#[test]
fn a_city_hit_by_another_player_stops_healing_for_two_decay_ticks() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 1, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let own = spawn(&mut sim, 1, hoplite, tile_pos(36, 32));
    let foe = spawn(&mut sim, 0, hoplite, tile_pos(36, 33));
    let flags = |s: &Sim| {
        let cd = &s.cities.cities[c];
        (cd.no_heal, cd.attacking, cd.ever_attacked)
    };
    let hit = |s: &mut Sim, by: usize, f: i64| {
        s.do_damage(
            combat::Obj::Unit(by),
            combat::Obj::Building(b),
            movement::Angle(0),
            false,
            256,
            false,
            true,
            f,
        );
    };
    hit(&mut sim, own, 100);
    let eight = combat::Sixteenths { whole: 8, frac: 0 };
    sim.damage_building(b, eight, None, 100, true);
    assert_eq!(
        flags(&sim),
        (false, false, false),
        "its owner and attrition"
    );
    hit(&mut sim, foe, 101);
    assert_eq!(flags(&sim), (true, true, true), "another player's hit: 0xe");
    // The decay ticks on the city building's own phase.
    let o = i64::from(sim.buildings[b].index);
    let first = (1000 - o).rem_euclid(200) + 200;
    let bd = &mut sim.buildings[b];
    bd.damage = 10;
    bd.sync_health();
    for f in 102..first {
        sim.process_building_whole(b, f);
    }
    assert_eq!(sim.buildings[b].damage, 10, "no heal while under attack");
    sim.process_building_whole(b, first);
    assert_eq!(flags(&sim), (true, false, true), "the first tick: 0x4");
    for f in first + 1..first + 200 {
        sim.process_building_whole(b, f);
    }
    assert_eq!(sim.buildings[b].damage, 10, "still no heal");
    sim.process_building_whole(b, first + 200);
    assert_eq!(flags(&sim), (false, false, true), "the second: 0x2");
    assert_eq!(sim.buildings[b].damage, 9, "and the heal, the same frame");
}

/// **A caravan trades across water when it `can_transport`**
/// (`docs/CARAVAN.md` §11, item 1115). `Unit::do_trade@005ed270` asks
/// `can_transport` wherever two regions differ: the caravan's and its home
/// city's, each candidate's and the home's, and the chosen pair's. East
/// Indies' AI caravan `1/33` has London in region 11 and its only free
/// partner, Newcastle, in region 5; this crate refused every cross-region
/// partner, found none, and idled it (`idle` 99) where the original laid a
/// road. Its move to the near city faces the **bearing** there, the
/// `ecx`/`edx` pair `add_move_order@00616ed0` loads.
#[test]
fn a_caravan_trades_across_regions_only_when_it_can_transport() {
    let build = |transport: bool| {
        let mut w = World::new(40, 40);
        w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(17, 39));
        w.fill_region(Terrain::Sea, Cell::new(18, 0), Cell::new(21, 39));
        w.fill_region(Terrain::Land, Cell::new(22, 0), Cell::new(39, 39));
        let mut sim = Sim::new(Tuning::RON, w, 2);
        for l in &mut sim.economy.ledgers {
            l.bucket = [10_000; economy::RESOURCES];
        }
        let t = install_types(&mut sim);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let (_, home) = city_at(&mut sim, &t, 1, 40, 60);
        let (_, far) = city_at(&mut sim, &t, 1, 96, 40);
        assert_ne!(
            sim.world.tregion(sim.cities.cities[home].pos.tile()),
            sim.world.tregion(sim.cities.cities[far].pos.tile()),
            "two regions"
        );
        let ty = sim.add_unit_type(citizen_type(t.village));
        let u = spawn(&mut sim, 1, ty, tile_pos(46, 70));
        sim.units[u].auto_transport = transport;
        let v = sim.init_caravan(1, u).expect("a slot");
        sim.units[u].caravan = Some(v);
        sim.economy.caravans[1].slots[v].unit = Some(u);
        // The human arm's threshold under the default option.
        sim.units[u].idle = 12;
        assert!(sim.think_caravan(u), "the order is given");
        sim.do_trade(u);
        (sim, u, v, home, far)
    };

    let (sim, u, v, ..) = build(false);
    assert_eq!(sim.units[u].idle, 99, "no partner: the order dies");
    assert!(sim.units[u].orders.is_empty());
    assert!(!sim.economy.caravans[1].slots[v].linked);

    let (sim, u, v, home, far) = build(true);
    let van = &sim.economy.caravans[1].slots[v];
    assert!(van.linked, "the route is taken");
    assert_eq!((van.city_a, van.city_b), (Some(home), Some(far)));
    // The search stops at its budget here, so `do_trade`'s failure arm
    // sends the caravan to the near city — `home` — with the bearing to
    // its own point (the order's `dest` is that point snapped).
    assert!(van.making_road, "the plan spans frames");
    let (here, to) = (sim.units[u].pos, sim.cities.cities[home].pos);
    let Some(orders::Body::Move(m)) = sim.units[u].orders.front().map(|o| &o.body) else {
        panic!("a move leads: {:?}", sim.units[u].orders);
    };
    assert_eq!(
        m.angle,
        movement::find_angle(to.x - here.x, to.y - here.y),
        "the move faces its bearing"
    );
    assert_ne!(m.angle, movement::find_angle(1, 0), "and not due east");
}

/// **A caravan homed on an ally's city links only under Trade**
/// (`do_trade@005ed270` `5ed97a`..`5ed9b9`, item 4583, `docs/CARAVAN.md`
/// §4). Unless both ends are the caravan owner's, its leader must
/// `has_preq(BASE_BONUSTYPES)`. Without it the partner search still finds the
/// owner's own city, and then `LAB_005eda11` kills the order and
/// `think_caravan(1)` gives it again, ungated and partnerless. run1800,
/// the sixth battery's row 73: who=2's Caravan `2/31` homed on who=1's
/// city 3, refused every tick from 1563, where this crate linked it to
/// who=2's city 1.
#[test]
fn a_caravan_homed_on_an_ally_s_city_links_only_under_trade() {
    let build = |held: bool| {
        let mut w = World::new(40, 40);
        w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(39, 39));
        let mut sim = Sim::new(Tuning::RON, w, 3);
        let t = install_types(&mut sim);
        sim.ai.lobby.reveal_map = 2;
        sim.make_allies(1, 2);
        for p in [1, 2] {
            sim.tech[p].epoch[tech::Line::Civic as usize] = 1;
        }
        let n = sim.tables.tech_tree.types.len();
        sim.tables
            .tech_tree
            .add(tech::TypeDef::new("Trade", tech::Kind::Final));
        sim.tables.tech_tree.roles.ally_caravan_preq = Some(n);
        for p in 0..3 {
            sim.tech[p].tech.resize(n + 1, false);
        }
        // who=1 holds Trade, so its one city can pair with its ally's and
        // `FILTER_CAN_TRADE` hands it to who=2's caravan as the home.
        sim.tech[1].tech[n] = true;
        sim.tech[2].tech[n] = held;
        let (_, home) = city_at(&mut sim, &t, 1, 20, 40);
        let (_, mine) = city_at(&mut sim, &t, 2, 60, 40);
        let ty = sim.add_unit_type(citizen_type(t.village));
        let u = spawn(&mut sim, 2, ty, tile_pos(26, 40));
        let v = sim.init_caravan(2, u).expect("a slot");
        sim.units[u].caravan = Some(v);
        sim.economy.caravans[2].slots[v].unit = Some(u);
        sim.units[u].idle = 12;
        assert!(sim.think_caravan(u), "the order is given");
        sim.units[u].idle = 0;
        sim.do_trade(u);
        (sim, u, v, home, mine)
    };

    let (sim, u, v, home, _) = build(false);
    assert!(
        !sim.economy.caravans[2].slots[v].linked,
        "Trade unheld: no link"
    );
    assert_eq!(sim.units[u].orders.len(), 1, "one order, given again");
    let Some(orders::Body::Trade(o)) = sim.units[u].orders.front().map(|o| &o.body) else {
        panic!("a trade order: {:?}", sim.units[u].orders);
    };
    assert_eq!(
        (o.home, o.dest),
        (home, None),
        "the ally's city, no partner"
    );

    let (sim, _, v, home, mine) = build(true);
    let van = &sim.economy.caravans[2].slots[v];
    assert!(van.linked, "Trade held: the route is taken");
    assert!(
        [van.city_a, van.city_b] == [Some(home), Some(mine)]
            || [van.city_a, van.city_b] == [Some(mine), Some(home)]
    );
}

/// **A pair of cities carries one route, and an order for a second is
/// refused at the link** (`do_trade@005ed270` `5eda62`, `5eda82`, item
/// 5584, `docs/CARAVAN.md` §4): `get_empty_trade_routes@007395c0` 0 is
/// `LAB_005eda11`, so the order dies and `think_caravan(1)` gives the
/// nearest city that can still pair, with no far end, or nothing. Row 2027
/// of the thirty-ninth on 7,299 is the first, row 2030 on 19,881 the second.
#[test]
fn a_second_route_between_two_cities_is_refused_at_the_link() {
    let build = |third: bool| {
        let mut w = World::new(40, 40);
        w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(39, 39));
        let mut sim = Sim::new(Tuning::RON, w, 2);
        for l in &mut sim.economy.ledgers {
            l.bucket = [10_000; economy::RESOURCES];
        }
        let t = install_types(&mut sim);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 2;
        let (_, home) = city_at(&mut sim, &t, 1, 32, 32);
        let (_, far) = city_at(&mut sim, &t, 1, 56, 56);
        let other = third.then(|| city_at(&mut sim, &t, 1, 6, 6).1);
        let ty = sim.add_unit_type(citizen_type(t.village));
        let mut van = |x: i32, y: i32| {
            let u = spawn(&mut sim, 1, ty, tile_pos(x, y));
            let v = sim.init_caravan(1, u).expect("a slot");
            sim.units[u].caravan = Some(v);
            sim.economy.caravans[1].slots[v].unit = Some(u);
            (u, v)
        };
        let (first, second) = (van(38, 30), van(38, 34));
        let order = |sim: &mut Sim, u: usize, to: usize| {
            sim.add_trade_order(u, home, (Some(to), None), orders::QueuePos::New, true);
            sim.do_trade(u);
        };
        order(&mut sim, first.0, far);
        assert!(sim.economy.caravans[1].slots[first.1].linked, "the first");
        // The second holds a route of its own where there is a third city.
        if let Some(c) = other {
            order(&mut sim, second.0, c);
            assert!(sim.economy.caravans[1].slots[second.1].linked, "its own");
            // Its road is planned: the slot's search would hold the step.
            sim.economy.caravans[1].slots[second.1].making_road = false;
        }
        order(&mut sim, second.0, far);
        let van = &sim.economy.caravans[1].slots[second.1];
        assert!(!van.linked, "no second route on one pair");
        let left: Vec<_> = sim.units[second.0]
            .orders
            .iter()
            .map(|o| o.body.clone())
            .collect();
        (left, home)
    };
    let (left, home) = build(true);
    let [orders::Body::Trade(o)] = left[..] else {
        panic!("one trade order: {left:?}");
    };
    assert_eq!(
        (o.home, o.dest, o.started),
        (home, None, false),
        "the nearest city that can pair, and no far end"
    );
    let (left, _) = build(false);
    assert!(left.is_empty(), "no pair is free: {left:?}");
}

/// **A far end that is no finished city is refused** (`do_trade@005ed270`
/// `:297`–`:316` and `:591`–`:600`, item 5584, `docs/CARAVAN.md` §4). The
/// order keeps the building a person named. One going up is refused with no
/// link made; one finished, a city's Market, links its city and is refused at
/// the arrival test, which asks the building `is_trade`. Row 2027 of the
/// thirty-ninth on 7,299 is the first.
#[test]
fn a_trade_sent_to_a_building_that_is_no_finished_city_is_refused() {
    for done in [false, true] {
        let mut w = World::new(40, 40);
        w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(39, 39));
        let mut sim = Sim::new(Tuning::RON, w, 2);
        for l in &mut sim.economy.ledgers {
            l.bucket = [10_000; economy::RESOURCES];
        }
        let t = install_types(&mut sim);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let (_, home) = city_at(&mut sim, &t, 1, 10, 32);
        let (_, far) = city_at(&mut sim, &t, 1, 50, 32);
        let market = sim
            .place_building(1, t.market, tile_pos(58, 24))
            .unwrap_or_else(|e| panic!("the market should place: {e:?}"));
        if done {
            finish(&mut sim, market);
        }
        assert_eq!(sim.buildings[market].city, Some(far), "the far city's");
        assert_eq!(sim.buildings[market].active, done);
        let ty = sim.add_unit_type(citizen_type(t.village));
        let u = spawn(&mut sim, 1, ty, tile_pos(16, 32));
        let v = sim.init_caravan(1, u).expect("a slot");
        sim.units[u].caravan = Some(v);
        sim.economy.caravans[1].slots[v].unit = Some(u);
        let end = (Some(far), Some(market));
        sim.add_trade_order(u, home, end, orders::QueuePos::New, true);
        let trade = |sim: &Sim| match sim.units[u].orders.back().map(|o| o.body.clone()) {
            Some(orders::Body::Trade(o)) => o,
            o => panic!("a trade order: {o:?}"),
        };
        // The step, past the walk and the search a parked road leaves.
        for _ in 0..200 {
            sim.do_trade(u);
            if trade(&sim).far.is_none() {
                break;
            }
            assert!(done, "a building going up is refused at once");
            while sim.economy.caravans[1].slots[v].making_road {
                sim.caravan_build_road(1, v);
            }
            while sim.units[u].orders.len() > 1 {
                sim.kill_current_order(u);
            }
        }
        let o = trade(&sim);
        assert_eq!((o.dest, o.far, o.started), (None, None, false), "{done}");
        assert_eq!(sim.units[u].orders.len(), 1, "think's own order");
        let van = &sim.economy.caravans[1].slots[v];
        assert!(!van.linked, "and no link");
        // A link once made leaves its number behind.
        assert_eq!(van.linked_at > 0, done, "only the finished one linked");
    }
}

/// **A person's `trade` to a building of the home's own city joins the city
/// to itself, and one standing route refuses it** (`do_trade@005ed270`
/// `5eda62`, `5eda82`, item 5646, `docs/RECGAME.md` §262).
/// `get_empty_trade_routes@007395c0` takes a van whose **either** end is the
/// city named, and every van of the city has the city for an end: it answers
/// one less the city's routes. One is 0 and the order is given again with no
/// far end, whatever `queued` said; none is 1 and two are -1, which both link.
/// Row 2042 of the forty-first on 11,959 is the first, `queued` 2.
#[test]
fn a_route_from_a_city_to_itself_is_refused_by_exactly_one_route() {
    use orders::QueuePos;
    for routes in 0..=3usize {
        for queue in [QueuePos::First, QueuePos::Last, QueuePos::New] {
            let case = format!("{routes} routes, {queue:?}");
            let mut w = World::new(60, 60);
            w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(59, 59));
            let mut sim = Sim::new(Tuning::RON, w, 2);
            for l in &mut sim.economy.ledgers {
                l.bucket = [10_000; economy::RESOURCES];
            }
            let t = install_types(&mut sim);
            sim.tech[1].epoch[tech::Line::Civic as usize] = 4;
            let (b, home) = city_at(&mut sim, &t, 1, 56, 56);
            let far = [(20, 56), (92, 56), (56, 20), (56, 92)]
                .map(|(x, y)| city_at(&mut sim, &t, 1, x, y).1);
            let market = sim
                .place_building(1, t.market, tile_pos(64, 48))
                .unwrap_or_else(|e| panic!("the market should place: {e:?}"));
            finish(&mut sim, market);
            assert_eq!(sim.buildings[market].city, Some(home), "the home's own");
            let ty = sim.add_unit_type(citizen_type(t.village));
            let caravan = crate::cities::nations::ty::CARAVAN;
            while sim.tables.tech_tree.types.len() <= caravan {
                sim.tables
                    .tech_tree
                    .add(tech::TypeDef::unit("Caravan", tech::UnitTraits::default()));
            }
            sim.tables.unit_types[ty].tree = Some(caravan);
            sim.tables.unit_types[ty].cols.unit_flags2 |=
                crate::ai::ai_load::uflags2::FLAG2_CARAVAN;
            let van = |sim: &mut Sim, x: i32, y: i32| {
                let u = spawn(sim, 1, ty, tile_pos(x, y));
                let v = sim.init_caravan(1, u).expect("a slot");
                sim.units[u].caravan = Some(v);
                sim.economy.caravans[1].slots[v].unit = Some(u);
                (u, v)
            };
            for &c in &far[..routes] {
                let (u, v) = van(&mut sim, 50, 50);
                sim.add_trade_order(u, home, (Some(c), None), QueuePos::New, true);
                sim.do_trade(u);
                assert!(sim.economy.caravans[1].slots[v].linked, "{case}: standing");
            }
            assert_eq!(sim.city_links(home).len(), routes, "{case}");

            let (u, v) = van(&mut sim, 50, 62);
            let mut g = crate::groups::group::Group::stack(1);
            sim.group_add(&mut g, u);
            assert!(sim.push_group(&mut g, true), "{case}: a group");
            sim.group_action_trade(&g, b, Some(market), queue);
            let o = trade_order_of(&sim, u);
            assert_eq!(
                (o.home, o.dest, o.far),
                (home, Some(home), Some(market)),
                "{case}: the handler lays what the package names"
            );
            sim.do_trade(u);
            let linked = sim.economy.caravans[1].slots[v].linked_at > 0;
            assert_eq!(linked, routes != 1, "{case}: only one refuses");
            if routes == 1 {
                assert_eq!(sim.units[u].orders.len(), 1, "{case}: think's own");
                let (o, act) = (trade_order_of(&sim, u), sim.units[u].orders[0].flags);
                assert_eq!((o.home, o.dest, o.far), (home, None, None), "{case}");
                assert!(!o.started, "{case}");
                assert_eq!(act & orders::flag::ACTION, 0, "{case}: think's flag");
                assert_eq!(sim.city_links(home).len(), 1, "{case}: no link taken");
            }
        }
    }
}

/// **A city joined to itself holds the link twice** (`do_trade:363` and
/// `:371` each add to an end's `vans`, `ArrayBase<CaravanLink>::add@0046e550`
/// asks nothing of what is there): so the next such order finds -1.
#[test]
fn a_city_joined_to_itself_lists_the_van_twice() {
    let (mut sim, u, v, (home, far)) =
        trade_first_call((1, 1), (10, 32), (50, 32), (46, 32), |_, _| ());
    assert_eq!(sim.city_links(home), [(v as i32, 1)]);
    assert_eq!(sim.empty_trade_routes(home, far), 0);
    assert_eq!(sim.empty_trade_routes(home, home), 0);
    let slot = &mut sim.economy.caravans[1].slots[v];
    (slot.city_a, slot.city_b) = (Some(home), Some(home));
    assert_eq!(sim.city_links(home), [(v as i32, 1); 2]);
    assert_eq!(sim.empty_trade_routes(home, home), -1);
    assert_eq!(sim.empty_trade_routes(home, far), 1);
    sim.end_trade_route(u);
    assert_eq!(sim.city_links(home), [], "both go with the route");
}

/// **A route an order is inserted over is lost** (item 5663, `docs/RECGAME.md`
/// §265): `copy_order@0072f900` has no case for a `TRADE_ROUTE`, so its copy is
/// null and `finish_insert` gives nothing for it. The route again leaves the
/// new one alone, on 11,208 of row 2050 and 11,173 of row 2051; a move, itself.
/// The null still counts, so a form is `QUEUE_FIRST` within and lays no move.
#[test]
fn a_route_an_order_is_inserted_over_is_not_given_again() {
    use orders::{QueuePos, index};
    let kinds = |give: &dyn Fn(&mut Sim, &crate::groups::group::Group, usize)| {
        let (mut sim, u, _, (home, _)) =
            trade_first_call((1, 1), (10, 32), (50, 32), (46, 32), |_, _| ());
        let caravan = crate::cities::nations::ty::CARAVAN;
        while sim.tables.tech_tree.types.len() <= caravan {
            sim.tables
                .tech_tree
                .add(tech::TypeDef::unit("Caravan", tech::UnitTraits::default()));
        }
        let ty = sim.units[u].ty.expect("typed");
        sim.tables.unit_types[ty].tree = Some(caravan);
        sim.tables.unit_types[ty].cols.unit_flags2 |= crate::ai::ai_load::uflags2::FLAG2_CARAVAN;
        let route = sim.units[u].orders.back().expect("the route");
        assert_eq!(route.index(), index::TRADE_ROUTE);
        assert!(route.has(orders::flag::ACTION), "a person's");
        let mut g = crate::groups::group::Group::stack(1);
        sim.group_add(&mut g, u);
        assert!(sim.push_group(&mut g, true));
        let b = sim.cities.cities[home].building;
        give(&mut sim, &g, b);
        let of = sim.units[u].orders.iter().map(|o| o.index());
        of.collect::<Vec<_>>()
    };
    let again = kinds(&|sim, g, b| sim.group_action_trade(g, b, None, QueuePos::First));
    assert_eq!(again, [index::TRADE_ROUTE], "the new route alone");
    let moved = kinds(&|sim, g, _| {
        let kind = orders::MoveKind::MoveTo;
        let to = tile_pos(40, 40);
        sim.group_action_move_to(
            g,
            to,
            QueuePos::First,
            false,
            movement::Angle(0),
            kind,
            true,
        );
    });
    assert_eq!(moved, [index::MOVE_TO], "the move alone");
    let formed = kinds(&|sim, g, _| {
        let mut v = crate::groups::form_view::SimActionForm::new(sim, g);
        crate::groups::form_view::action_form_steps(&mut v, 2, 0, 0, 0);
    });
    assert_eq!(formed, [], "neither the route nor a move");
}

/// **Each copy an insert gives back, and a follow and a guard inserted**
/// (item 5665, `docs/RECGAME.md` §267): `Group::finish_insert@0070e620`'s
/// cases 7, `0x1a` and `0xb` at `QUEUE_LAST`, and `QUEUE_FIRST` of
/// `Group::action_follow@006fd510` and `Group::action_guard@006fcd30`,
/// which halt the group, take the order alone and give the copies behind
/// it. A worker's own gather, with no action bit, is no copy.
#[test]
fn an_insert_gives_back_what_it_was_put_ahead_of() {
    use crate::groups::group::Group;
    use crate::orders::{QueuePos, index};
    type Give<'a> = &'a dyn Fn(&mut Sim, &Group, usize, usize);
    // `soldier`: who takes the orders; `first`, what it holds, and `insert`,
    // what is put ahead of it, each handed a building and another unit.
    let kinds = |soldier: bool, first: Give, insert: Give| {
        let (mut sim, t, ty) = if soldier {
            let mut sim = world_sim();
            let t = install_types(&mut sim);
            let foot = sim.add_unit_type(hoplite_type(t.barracks));
            (sim, t, foot)
        } else {
            let (sim, t, citizen, _) = alarm_sim();
            (sim, t, citizen)
        };
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let built = if soldier { t.barracks } else { t.farm };
        let at = sim.place_building(0, built, tile_pos(44, 32)).unwrap();
        finish(&mut sim, at);
        let u = sim.init_unit(0, ty, tile_pos(44, 44));
        let other = sim.init_unit(0, ty, tile_pos(50, 50));
        let mut g = Group::stack(0);
        sim.group_add(&mut g, u);
        assert!(sim.push_group(&mut g, true));
        first(&mut sim, &g, at, other);
        insert(&mut sim, &g, at, other);
        let of = sim.units[u].orders.iter().map(|o| o.index());
        of.collect::<Vec<_>>()
    };
    let walk = |sim: &mut Sim, g: &Group, queue: QueuePos| {
        let (kind, still) = (orders::MoveKind::MoveTo, movement::Angle(0));
        sim.group_action_move_to(g, tile_pos(40, 50), queue, false, still, kind, true);
    };
    let ahead: Give = &|s, g, _, _| walk(s, g, QueuePos::First);
    let walked: Give = &|s, g, _, _| walk(s, g, QueuePos::New);

    let gather: Give = &|s, g, b, _| s.group_gather(g, b, QueuePos::New);
    assert_eq!(kinds(false, gather, ahead), [index::MOVE_TO, index::GATHER]);
    let own: Give = &|s, g, b, _| s.add_gather_order(g.list[0], b, QueuePos::New, false);
    assert_eq!(
        kinds(false, own, ahead),
        [index::MOVE_TO],
        "its own search's"
    );
    let garrison: Give = &|s, g, b, _| s.group_action_garrison(g, b, QueuePos::New);
    let garrisoned = kinds(true, garrison, ahead);
    assert_eq!(garrisoned, [index::MOVE_TO, index::GARRISON]);
    let follow: Give = &|s, g, _, o| s.group_action_follow(g, Some(o), QueuePos::New);
    assert_eq!(kinds(true, follow, ahead), [index::MOVE_TO, index::FOLLOW]);
    let follow: Give = &|s, g, _, o| s.group_action_follow(g, Some(o), QueuePos::First);
    assert_eq!(kinds(true, walked, follow), [index::FOLLOW, index::MOVE_TO]);
    let guard: Give = &|s, g, _, o| s.group_action_guard(g, o, QueuePos::First, false);
    assert_eq!(kinds(true, walked, guard), [index::GUARD, index::MOVE_TO]);
}

/// A route's first call for a Caravan at `van`, its home a city of
/// `owners.0` at `home`, its far end a city of `owners.1` at `far`; the two
/// leaders are allied, and no table asks Trade of them. `between` runs
/// after the home stands and before the far city, whose number it moves.
/// Answers the simulation, the Caravan, its slot and the two cities.
fn trade_first_call(
    owners: (Player, Player),
    home: (i32, i32),
    far: (i32, i32),
    van: (i32, i32),
    between: impl FnOnce(&mut Sim, &Types),
) -> (Sim, usize, usize, (usize, usize)) {
    let (mut sim, u, v, ends) = trade_order_given(owners, home, far, van, between);
    sim.do_trade(u);
    let slot = &sim.economy.caravans[owners.0 as usize].slots[v];
    assert!(slot.linked_at > 0, "the pair is linked");
    assert!(!slot.making_road, "the road is laid in the one call");
    (sim, u, v, ends)
}

/// [`trade_first_call`] short of the call: the order given and not stepped.
fn trade_order_given(
    owners: (Player, Player),
    home: (i32, i32),
    far: (i32, i32),
    van: (i32, i32),
    between: impl FnOnce(&mut Sim, &Types),
) -> (Sim, usize, usize, (usize, usize)) {
    let mut w = World::new(40, 40);
    w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(39, 39));
    let mut sim = Sim::new(Tuning::RON, w, 2);
    for l in &mut sim.economy.ledgers {
        l.bucket = [10_000; economy::RESOURCES];
    }
    let t = install_types(&mut sim);
    sim.make_allies(0, 1);
    for tech in &mut sim.tech {
        tech.epoch[tech::Line::Civic as usize] = 2;
    }
    let (_, home) = city_at(&mut sim, &t, owners.0, home.0, home.1);
    between(&mut sim, &t);
    let (_, far) = city_at(&mut sim, &t, owners.1, far.0, far.1);
    let ty = sim.add_unit_type(citizen_type(t.village));
    let u = spawn(&mut sim, owners.0, ty, tile_pos(van.0, van.1));
    let v = sim.init_caravan(owners.0, u).expect("a slot");
    sim.units[u].caravan = Some(v);
    sim.economy.caravans[owners.0 as usize].slots[v].unit = Some(u);
    let end = (Some(far), None);
    sim.add_trade_order(u, home, end, orders::QueuePos::New, true);
    (sim, u, v, (home, far))
}

/// Every tile `off` tiles off `at`'s own shut (`tile::BLOCKED`).
fn wall_round(sim: &mut Sim, at: Pos, off: std::ops::RangeInclusive<i32>) {
    let (c, r) = (at.tile(), *off.end());
    for x in -r..=r {
        for y in -r..=r {
            if off.contains(&x.abs().max(y.abs())) {
                let t = Pos::new(c.x + x, c.y + y);
                let m = sim.world.tile_mask(t);
                sim.world.set_tile_mask(t, m | tile::BLOCKED);
            }
        }
    }
}

/// **A road refused is not asked again** (item 5692, `docs/CARAVAN.md`
/// §7.1): `astar_caravan_road@00685990` writes `making_road` (`+0x20`) 0 as
/// it takes a parked search up, so the answer 0 leaves it 0. The original's
/// own `build_road` on two cities cut apart (run2268's packet): -1 four
/// times, then 0, `making_road` 0. This crate left it 1 behind a search that
/// spanned frames, so `caravan_work` began the search again on every frame,
/// some 3,200 draws of the game's stream each, and `do_trade` never went on.
#[test]
fn a_refused_road_is_not_asked_again() {
    let begun = || {
        let (mut sim, u, v, (home, _)) =
            trade_order_given((1, 1), (60, 72), (100, 72), (66, 72), |_, _| ());
        // Room for a flood of a few frames round the home, and no way out.
        let at = sim.cities.cities[home].pos;
        wall_round(&mut sim, at, 20..=21);
        sim.do_trade(u);
        assert!(
            sim.economy.caravans[1].slots[v].making_road,
            "it spans frames"
        );
        (sim, u, v)
    };
    let (mut sim, _, v) = begun();
    let first = (0..40).position(|_| sim.caravan_build_road(1, v) == 0);
    let first = first.expect("an answer 0");
    assert!((1..20).contains(&first), "resumed, then answered: {first}");
    let (mut sim, u, v) = begun();
    for _ in 0..=first {
        sim.caravan_work(u);
    }
    let van = &sim.economy.caravans[1].slots[v];
    assert!(van.linked && van.road.is_empty() && van.search.is_none());
    assert!(!van.making_road, "nothing is parked behind the answer 0");
    let before = sim.rng;
    for _ in 0..5 {
        sim.caravan_work(u);
    }
    assert!(sim.rng == before, "no search, and no draw");
}

/// **A caravan with no road goes to the other city** (item 5692,
/// `docs/CARAVAN.md` §7.1), on the original's own numbers: the ten cells are
/// `Unit::do_trade@005ed270` run whole on run2230's packet, van `1/0`, its
/// home at (13920, 16224) and its far city at (10080, 23136), the road's
/// length 0 but in K. The arm the call entered names the city; the walk is
/// to `find_nearby_spot@0061de70`'s spot round it, and to its own point where
/// the search finds none (M1); a van half way has its order too (N3, N4).
/// The tiles shut round the two cities are the packet's own.
///
/// K is the control, the road standing: this test's three points between the
/// ends of the packet's road, walked pathed to the end the original walks to.
#[test]
fn a_van_with_no_road_goes_to_the_other_city() {
    let (home_at, far_at) = (Pos::new(13920, 16224), Pos::new(10080, 23136));
    // The packet's `tile::BLOCKED` 5 tiles round each city, north up: a city
    // shuts six by six of its seven, the last row and column its street.
    let home_shut = [
        "...........",
        ".........##",
        "..######.##",
        "..######.##",
        "..######...",
        "..######.##",
        "..######.##",
        "..######.##",
        "...........",
        ".....######",
        ".....######",
    ];
    let far_shut = [
        "...........",
        "#..........",
        "#.######...",
        "#.######...",
        "..######...",
        "#.######...",
        "#.######...",
        "#.######...",
        "#..........",
        ".....####..",
        ".....####..",
    ];
    let mid = Pos::new(12000, 19680);
    let beside = |p: Pos| Pos::new(p.x + 624, p.y);
    // The cell, the van's place, `loaded` before and after, a wall round
    // home, and the goal.
    let cells = [
        ("N1", beside(far_at), false, true, false, (13656, 16824)),
        ("N2", beside(home_at), true, false, false, (10632, 22776)),
        ("N3", mid, false, false, false, (13608, 16824)),
        ("N4", mid, true, true, false, (10584, 22728)),
        ("N5", beside(home_at), false, false, false, (14520, 16488)),
        ("N6", beside(far_at), true, true, false, (10776, 23160)),
        ("M1", mid, false, false, true, (13944, 16248)),
        ("M2", beside(far_at), false, true, true, (13944, 16248)),
    ];
    let set = || {
        let tiles = |p: Pos| (p.tile().x, p.tile().y);
        let (mut sim, u, v, (home, far)) =
            trade_order_given((1, 1), tiles(home_at), tiles(far_at), (77, 84), |_, _| ());
        assert_eq!(sim.cities.cities[home].pos, home_at);
        assert_eq!(sim.cities.cities[far].pos, far_at);
        for (at, shut) in [(home_at, home_shut), (far_at, far_shut)] {
            for (y, row) in (-5..).zip(shut) {
                for (x, c) in (-5..).zip(row.chars()) {
                    let t = Pos::new(at.tile().x + x, at.tile().y + y);
                    let m = sim.world.tile_mask(t) & !tile::BLOCKED;
                    let m = m | if c == '#' { tile::BLOCKED } else { 0 };
                    sim.world.set_tile_mask(t, m);
                }
            }
        }
        let slot = &mut sim.economy.caravans[1].slots[v];
        (slot.city_a, slot.city_b) = (Some(home), Some(far));
        (slot.linked, slot.linked_at) = (true, 1);
        (sim, u, v)
    };
    let step = |sim: &mut Sim, u: usize, at: Pos, loaded: bool| {
        sim.units[u].pos = at;
        sim.units[u].movement.body.pos = at;
        let last = sim.units[u].orders.len() - 1;
        let mut o = trade_order_of(sim, u);
        (o.started, o.loaded) = (true, loaded);
        sim.units[u].orders[last].body = Body::Trade(o);
        sim.do_trade(u);
        let front = sim.units[u].orders[0].clone();
        let Body::Move(m) = front.body else {
            panic!("a move: {front:?}")
        };
        let pathed = front.has(orders::flag::PATHED);
        ((m.dest.x, m.dest.y), pathed, trade_order_of(sim, u).loaded)
    };
    for (cell, at, loaded, after, wall, goal) in cells {
        let (mut sim, u, _) = set();
        if wall {
            wall_round(&mut sim, home_at, 2..=7);
        }
        assert_eq!(
            step(&mut sim, u, at, loaded),
            (goal, false, after),
            "{cell}"
        );
    }
    let end = |x: i32, y: i32| orders::PathData {
        to: Pos::new(x, y),
        tolerance: 0x60,
        flags: 0,
    };
    for (cell, at, loaded, goal) in [
        ("K1", beside(far_at), false, (13368, 16824)),
        ("K2", beside(home_at), true, (10680, 23160)),
    ] {
        let (mut sim, u, v) = set();
        let slot = &mut sim.economy.caravans[1].slots[v];
        slot.road = vec![end(10656, 23136), end(12000, 19680), end(13344, 16800)];
        slot.road_size = 4;
        let (to, pathed, after) = step(&mut sim, u, at, loaded);
        assert_eq!((to, pathed, after), (goal, true, !loaded), "{cell}");
    }
}

/// **A van listed twice pays twice** (item 5692, `docs/CARAVAN.md` §7.2):
/// `City::compute_trade@00739640` sums its `vans` entry by entry, run on
/// run2230's packet: the one route 256 once and 512 listed twice, 0 while it
/// has not delivered; a city joined to itself 192 once and 384 as
/// `do_trade`'s two `add`s leave it.
#[test]
fn a_van_listed_twice_pays_twice() {
    let (mut sim, _, v, (home, far)) =
        trade_first_call((1, 1), (10, 32), (50, 32), (46, 32), |_, _| ());
    let paid = |sim: &mut Sim, ends: (usize, usize), delivered: bool| {
        let slot = &mut sim.economy.caravans[1].slots[v];
        (slot.city_a, slot.city_b) = (Some(ends.0), Some(ends.1));
        slot.delivered = delivered;
        sim.compute_trade(home);
        sim.cities.cities[home].trade_val
    };
    let once = sim.trade_value(home, far) * 8;
    assert!(once > 0);
    assert_eq!(paid(&mut sim, (home, far), true), once, "listed once");
    let own = sim.trade_value(home, home) * 8;
    assert!(own > 0);
    assert_eq!(paid(&mut sim, (home, home), false), 0, "not delivered");
    assert_eq!(paid(&mut sim, (home, home), true), own * 2, "listed twice");
}

/// The trade order standing on `u`, under whatever walk.
fn trade_order_of(sim: &Sim, u: usize) -> orders::TradeOrder {
    match sim.units[u].orders.back().map(|o| o.body.clone()) {
        Some(orders::Body::Trade(o)) => o,
        o => panic!("a trade order: {o:?}"),
    }
}

/// **A route's first call, made from beside its far city, gives that city
/// its own index** (`do_trade@005ed270`, `5edafb`..`5edb10`, item 5626,
/// `docs/RECGAME.md` §251). The two ends change places when the far one is
/// strictly nearer, and the arrival test of the same call reads them so. The
/// next arrival reads the order again and gives the home's. Row 2036's
/// Caravan `0/29` on 19,881 is the first.
#[test]
fn a_route_begun_beside_its_far_city_marks_that_city_with_its_own_index() {
    let (mut sim, u, _, (home, far)) =
        trade_first_call((1, 1), (10, 32), (50, 32), (46, 32), |_, _| ());
    let wealth = economy::Resource::Wealth as usize;
    let marks = |sim: &Sim, c: usize| sim.cities.cities[c].traded_with;
    assert_eq!((home, far), (0, 1), "the far city is leader 1's second");
    assert!(trade_order_of(&sim, u).loaded, "it arrives in the call");
    assert_eq!(marks(&sim, far)[1], 1 << 1, "the far city's own index");
    assert_eq!(marks(&sim, home)[1], 0);

    // The next arrival at the far end, its order unloaded again.
    let paid = sim.economy.ledgers[1].bucket[wealth];
    while sim.units[u].orders.len() > 1 {
        sim.kill_current_order(u);
    }
    let Some(orders::Body::Trade(o)) = sim.units[u].orders.front_mut().map(|o| &mut o.body) else {
        panic!("the trade order");
    };
    o.loaded = false;
    sim.do_trade(u);
    assert_eq!(marks(&sim, far)[1], 0b11, "and now the home's");
    assert!(sim.economy.ledgers[1].bucket[wealth] > paid, "paid again");
}

/// **A tie leaves the home the near end** (`jge` at `5edaf9`): the ends
/// change places only when the far city is strictly nearer.
#[test]
fn a_caravan_midway_starts_its_road_at_the_home() {
    let (sim, _, v, (home, far)) =
        trade_first_call((1, 1), (10, 32), (50, 32), (30, 32), |_, _| ());
    let slot = &sim.economy.caravans[1].slots[v];
    assert_eq!((slot.city_a, slot.city_b), (Some(home), Some(far)));
}

/// **An ally's far city, nearer than the home, is not what the first call's
/// arrival test measures** (`5edef7`..`5edf00`): the ends' owners changed
/// places and the far end's number did not, so it measures the home owner's
/// building of that number. Here that is the home itself, across the map:
/// the Caravan has arrived nowhere.
#[test]
fn an_ally_s_near_city_is_read_in_the_home_owner_s_list() {
    let (sim, u, _, (home, far)) =
        trade_first_call((1, 0), (10, 32), (50, 32), (46, 32), |_, _| ());
    let o = |c: usize| sim.buildings[sim.cities.cities[c].building].index;
    assert_eq!(o(home), o(far), "one number, two leaders");
    assert!(!trade_order_of(&sim, u).loaded, "it has not arrived");
    assert_eq!(sim.cities.cities[far].traded_with, [0; 8]);
}

/// **And that building is asked whether it is a finished city**
/// (`5edec0`..`5edef1`): here the ally's far city is its leader's second
/// building, and the home owner's second is a Market, a city no
/// longer active, or a city that stands, which is then what is measured.
#[test]
fn the_home_owner_s_building_of_that_number_stands_for_the_ally_s_city() {
    for (market, active) in [(true, true), (false, false), (false, true)] {
        let van = (46, 32);
        let (sim, u, v, (_, far)) = trade_first_call((1, 0), (10, 32), (50, 32), van, |sim, t| {
            city_at(sim, t, 0, 72, 74);
            let (ty, at) = if market {
                (t.market, (18, 24))
            } else {
                (t.village, (28, 74))
            };
            let b = sim
                .place_building(1, ty, tile_pos(at.0, at.1))
                .unwrap_or_else(|e| panic!("the second building should place: {e:?}"));
            finish(sim, b);
            sim.buildings[b].active = active;
        });
        let number = sim.buildings[sim.cities.cities[far].building].index;
        let b = sim.building_by_o(1, number).expect("the same number");
        assert_eq!(sim.buildings[b].active, active);
        let stands = !market && active;
        let linked = sim.economy.caravans[1].slots[v].linked;
        assert_eq!(linked, stands, "market {market}, active {active}");
        if stands {
            assert!(!trade_order_of(&sim, u).loaded, "it is far from that one");
        }
        assert_eq!(sim.cities.cities[far].traded_with, [0; 8]);
    }
}

/// **A trader's right drag asks `Console::verify_trade@007c4fa0`** (item
/// 5373, `docs/CLIENT_INPUT.md` §74). From its own city alone it is
/// accepted when the city can still pair (`FILTER_CAN_TRADE`, here with an
/// ally's city under Trade) and refused when it cannot; a Market is
/// refused whatever its city (`+0x8 & 0x20` clear, run1164's 2018, §72.2);
/// an enemy's city is refused; an ally's wants Trade.
#[test]
fn a_trader_s_drag_is_verified_as_the_console_verifies_it() {
    let build = |held: bool| {
        let mut w = World::new(80, 80);
        w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(79, 79));
        let mut sim = Sim::new(Tuning::RON, w, 3);
        let t = install_types(&mut sim);
        sim.ai.lobby.reveal_map = 2;
        sim.make_allies(1, 2);
        sim.declare_war(0, 2);
        let n = sim.tables.tech_tree.types.len();
        sim.tables
            .tech_tree
            .add(tech::TypeDef::new("Trade", tech::Kind::Final));
        sim.tables.tech_tree.roles.ally_caravan_preq = Some(n);
        for p in 0..3 {
            sim.tech[p].tech.resize(n + 1, false);
        }
        sim.tech[1].tech[n] = held;
        sim.tech[2].tech[n] = held;
        let (theirs, _) = city_at(&mut sim, &t, 1, 20, 40);
        let (mine, _) = city_at(&mut sim, &t, 2, 60, 40);
        let (enemy, _) = city_at(&mut sim, &t, 0, 20, 10);
        let market = sim
            .place_building(2, t.market, tile_pos(68, 32))
            .unwrap_or_else(|e| panic!("the market should place: {e:?}"));
        finish(&mut sim, market);
        assert_eq!(
            sim.buildings[market].city, sim.buildings[mine].city,
            "the Market is a member of the city"
        );
        let id = |b: usize| (sim.buildings[b].owner, sim.buildings[b].index);
        let ids = [id(mine), id(theirs), id(enemy), id(market)];
        (sim, ids)
    };
    let (sim, [mine, theirs, enemy, market]) = build(true);
    assert!(
        sim.is_enemy(2, 0) && sim.is_ally(2, 1),
        "the diplomacy built"
    );
    assert!(
        !sim.verify_trade(2, mine, None),
        "its own city pairs with the ally's"
    );
    assert!(sim.verify_trade(2, market, None), "a Market is no city");
    assert!(sim.verify_trade(2, enemy, None), "an enemy's city");
    assert!(
        !sim.verify_trade(2, theirs, None),
        "an ally's city, Trade held"
    );
    assert!(
        sim.verify_trade(2, (2, 2999), None),
        "no live building there"
    );
    // The reason of each, and the first asked stands (item 5716).
    use crate::economy::caravan::NoTrade::{Enemy, Full, NoneMine, Unlearned};
    let why = |sim: &Sim, first, second| sim.trade_refusal(2, first, second);
    assert_eq!(why(&sim, theirs, None), None);
    assert_eq!(why(&sim, enemy, None), Some(Enemy));
    assert_eq!(why(&sim, market, None), Some(Full));
    assert_eq!(why(&sim, theirs, Some(theirs)), Some(NoneMine));
    let (sim, [mine, theirs, enemy, _]) = build(false);
    assert_eq!(why(&sim, enemy, None), Some(Enemy));
    assert_eq!(why(&sim, theirs, None), Some(Unlearned));
    assert_eq!(why(&sim, mine, None), Some(Full));
    assert!(
        sim.verify_trade(2, mine, None),
        "Trade unheld: its one city pairs with nothing"
    );
    assert!(
        sim.verify_trade(2, theirs, None),
        "Trade unheld: no ally's end"
    );
    assert!(
        sim.verify_trade(2, mine, Some(theirs)),
        "Trade unheld: no ally's second end either"
    );
}

/// **A city's `vans` stand in the order the links were made** (item 4592,
/// `docs/CHECKSUM.md` §12). `ArrayBase<CaravanLink>::add@0046e550` appends
/// and `do_trade` is its one caller, so the cities line walks a city's
/// links oldest first, whatever their owners. run1802, the sixth battery's
/// row 113 on 3995: who=1's city 0 held who=2's `2/3` before who=1's own
/// `1/3`, linked a frame later, and this crate walked them by owner.
#[test]
fn a_city_s_caravan_links_stand_in_the_order_they_were_made() {
    let mut w = World::new(60, 60);
    w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(59, 59));
    let mut sim = Sim::new(Tuning::RON, w, 3);
    let t = install_types(&mut sim);
    sim.ai.lobby.reveal_map = 2;
    sim.make_allies(1, 2);
    for p in [1, 2] {
        sim.tech[p].epoch[tech::Line::Civic as usize] = 1;
    }
    let n = sim.tables.tech_tree.types.len();
    sim.tables
        .tech_tree
        .add(tech::TypeDef::new("Trade", tech::Kind::Final));
    sim.tables.tech_tree.roles.ally_caravan_preq = Some(n);
    for p in 0..3 {
        sim.tech[p].tech.resize(n + 1, false);
        sim.tech[p].tech[n] = true;
    }
    let (_, home) = city_at(&mut sim, &t, 1, 20, 40);
    let (_, first) = city_at(&mut sim, &t, 2, 60, 40);
    let ty = sim.add_unit_type(citizen_type(t.village));
    let link = |sim: &mut Sim, who: Player, x: i32| {
        let u = spawn(sim, who, ty, tile_pos(x, 40));
        let v = sim.init_caravan(who, u).expect("a slot");
        sim.units[u].caravan = Some(v);
        sim.economy.caravans[who as usize].slots[v].unit = Some(u);
        sim.units[u].idle = 12;
        assert!(sim.think_caravan(u), "who={who}: the order is given");
        sim.units[u].idle = 0;
        sim.do_trade(u);
        let van = &sim.economy.caravans[who as usize].slots[v];
        assert!(van.linked, "who={who}: the route is taken");
        (v as i32, who as i32, [van.city_a, van.city_b])
    };
    // who=2's caravan first: its own city and its ally's.
    let (v2, w2, ends2) = link(&mut sim, 2, 26);
    assert!(ends2.contains(&Some(home)) && ends2.contains(&Some(first)));
    // Then who=1's, on the same home, to who=2's second city.
    let (_, second) = city_at(&mut sim, &t, 2, 85, 40);
    let (v1, w1, ends1) = link(&mut sim, 1, 22);
    assert!(
        ends1.contains(&Some(home)) && ends1.contains(&Some(second)),
        "who=1's route joins its city to who=2's second: {ends1:?}"
    );
    assert_eq!(
        sim.city_links(home),
        vec![(v2, w2), (v1, w1)],
        "who=2's link, made first, walks first"
    );
}

/// The untargeted crafts' fixture (item 1111, `docs/GOLDEN.md` §48): a
/// Citizen (`PEASANTS`, 40 hits, LOS 2), the Militia (50), a General
/// (`MANA 1000`) and an armed foot squad type, and the three rows as
/// `craftrules.xml` has them — To Arms and Civilian with no flags and job
/// 5, Create Decoys `lm`, job 100, `MANA 1000`. Returns the sim and the
/// four unit records, plus the Militia's tree id.
fn untargeted_sim() -> (Sim, [usize; 4], crate::tech::TypeId) {
    use crate::orders::spell;
    use crate::tech::{TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let mut tree = TechTree::new();
    let citizen_t = tree.add(TypeDef::unit("Citizen", Traits::default()));
    let militia_t = tree.add(TypeDef::unit("Militia", Traits::default()));
    let general_t = tree.add(TypeDef::unit("General", Traits::default()));
    let foot_t = tree.add(TypeDef::unit("Hoplites", Traits::default()));
    sim.set_tech_tree(tree);
    let ty = |sim: &mut Sim, ti: i32, hits: i32, los: i32, attack: i32, mana: i32, t| {
        let mut u = UnitType {
            hits,
            los,
            mana,
            tree: Some(t),
            type_index: ti,
            ..UnitType::default()
        };
        u.combat.attack = attack;
        sim.add_unit_type(u)
    };
    let citizen = ty(&mut sim, 0x32, 40, 2, 4, 0, citizen_t);
    let militia = ty(&mut sim, 0x42, 50, 6, 10, 0, militia_t);
    let general = ty(&mut sim, 0x36, 109, 8, 0, 1000, general_t);
    let foot = ty(&mut sim, 0x84, 120, 6, 13, 0, foot_t);
    for t in [citizen_t, foot_t, general_t] {
        sim.tech[0].tech[t] = true;
    }
    let mut rows = vec![crate::orders::SpellType::default(); 55];
    let row = |s: i32| (s - spell::FIRST) as usize;
    rows[row(spell::TO_ARMS)] = crate::orders::SpellType {
        job_time: 5,
        from: [Some(citizen_t), None],
        ..Default::default()
    };
    rows[row(spell::CAST_CIVILIAN)] = crate::orders::SpellType {
        job_time: 5,
        from: [Some(militia_t), None],
        ..Default::default()
    };
    rows[row(spell::CREATE_DECOY)] = crate::orders::SpellType {
        job_time: 100,
        flags: 0x1800,
        mana: 1000,
        from: [Some(general_t), None],
        ..Default::default()
    };
    sim.orders.spells = rows;
    (sim, [citizen, militia, general, foot], militia_t)
}

/// Press an untargeted craft on one unit, as the button does: `(ox, whom)`
/// `(−1, −1)` and the point `(0, 0)`.
fn press(sim: &mut Sim, u: usize, s: i32) -> usize {
    let mut g = crate::groups::group::Group::stack(sim.units[u].owner);
    sim.group_add(&mut g, u);
    assert!(sim.push_group(&mut g, true));
    sim.group_action_spell(&g, s, None, Pos::new(0, 0))
}

/// **To Arms keeps the damage's fraction, `rare` the former type, and
/// wants the Militia's own bit** (item 1111, `docs/GOLDEN.md` §48; the
/// listing of `cast_to_arms@00670880` and the emulator's sweep: a Citizen
/// at 7 of 40 is a Militia at 8 of 50). The press is refused while the
/// player holds no Militia line (run422's first take: `tech … militia`
/// without `on` changed nothing, and no order was laid), and a Citizen's
/// own hits and LOS are the Militia line's once it does (`Object::
/// update_hits`, `Unit::update_los`).
///
/// Made to fail with the damage carried whole (`set_type`'s rule: 7 of
/// 50), with `rare` left 0, and with the castability's Militia test
/// dropped.
#[test]
fn a_citizen_s_to_arms_keeps_its_damage_fraction_and_its_former_type() {
    use crate::orders::spell;
    let (mut sim, [citizen, militia, _, _], militia_t) = untargeted_sim();
    let c = sim.init_unit(0, citizen, tile_pos(20, 20));
    assert_eq!(press(&mut sim, c, spell::TO_ARMS), 0, "no Militia held");
    assert!(sim.units[c].orders.is_empty());
    assert_eq!((sim.units[c].max_health, sim.unit_los(c)), (40, 2));
    sim.gain_tech(0, militia_t);
    // The pool moves at the next leader pass's `calc_unit_stats`, not on
    // the gain itself (item 2997, `docs/AI.md` §244).
    sim.calc_unit_stats(0);
    assert_eq!(
        (sim.units[c].max_health, sim.unit_los(c)),
        (50, 4),
        "a Citizen's hits are the Militia's, and it sees two more"
    );
    sim.units[c].health = 50 - 9;
    assert_eq!(press(&mut sim, c, spell::TO_ARMS), 1);
    assert_eq!(sim.units[c].cavarch_who, -1, "an untargeted press");
    for _ in 0..5 {
        sim.tick();
    }
    let u = &sim.units[c];
    assert_eq!(u.ty, Some(militia));
    assert_eq!(u.rare, 0x32, "rare keeps the Citizen");
    assert_eq!(u.form, 0);
    // frac = (9 << 8) / 50 = 46; 50 × 46 / 256 = 8.
    assert_eq!((u.max_health, u.max_health - u.health), (50, 8));
    assert!(u.orders.is_empty(), "the cast is spent");
}

/// **A Citizen made a Militia fights by its own stance byte** (item 5670,
/// `docs/RECGAME.md` §268): `UnitData::get_combat_stance@00610a30` reads
/// `+0xb1` once the type has combat stances and answers
/// `COMBAT_STAND_GROUND` while it has none, and neither
/// `cast_to_arms@00670880` nor `cast_civilian@006704a0` writes the byte. Rows
/// 2048 and 2049's `0/1`, byte 0, searched AGGRESSIVE in theirs and
/// STAND_GROUND in ours. The cells are `to_arms.py`'s: 2, the byte, 2.
///
/// Made to fail with `unit_set_type`'s reading of the byte dropped, both
/// ways.
#[test]
fn a_citizen_made_a_militia_takes_its_stance_byte() {
    use crate::ai::ai_load::role::ROLE_MILITARY;
    use crate::combat::Stance;
    let (mut sim, [citizen, militia, _, foot], militia_t) = untargeted_sim();
    sim.tables.unit_types[militia].cols.role |= ROLE_MILITARY;
    sim.tables.unit_types[foot].cols.role |= ROLE_MILITARY;
    sim.gain_tech(0, militia_t);
    let c = sim.init_unit(0, citizen, tile_pos(20, 20));
    let read = |sim: &Sim| (sim.units[c].stance, sim.units[c].combat.stance);
    for (byte, armed) in [
        (0, Stance::Aggressive),
        (1, Stance::Defensive),
        (3, Stance::Raid),
    ] {
        sim.units[c].stance = byte;
        assert_eq!(read(&sim), (byte, Stance::StandGround), "a Citizen");
        sim.cast_to_arms(c);
        assert_eq!(sim.units[c].ty, Some(militia));
        assert_eq!(read(&sim), (byte, armed), "a Militia: its byte");
        // An upgrade inside the combat kinds keeps the byte, and its reading.
        sim.unit_set_type(c, foot);
        assert_eq!(read(&sim), (byte, armed), "upgraded: the same byte");
        sim.cast_civilian(c);
        assert_eq!(sim.units[c].ty, Some(citizen));
        assert_eq!(read(&sim), (byte, Stance::StandGround), "a Citizen again");
    }
}

/// **A press on a group with no caster of the craft leaves its `form`**
/// (item 5664, `docs/RECGAME.md` §266; run2988: To Arms on the Merchant
/// `0/1` keeps the 9 of pool slot 7's group before):
/// `GroupOut::validate_spell@007095e0` counts the members of the craft's
/// lineage and refuses at none, before `Group::action_spell` writes −1. It
/// asks the lineage alone: a Citizen whose leader holds no Militia, or one
/// inside a building, is counted and casts nothing, and the `form` goes.
#[test]
fn a_craft_no_member_casts_leaves_the_group_s_form() {
    use crate::orders::spell;
    let (mut sim, [citizen, _, _, foot], _) = untargeted_sim();
    let c = sim.init_unit(0, citizen, tile_pos(20, 20));
    let f = sim.init_unit(0, foot, tile_pos(22, 20));
    let form_after = |sim: &mut Sim, list: &[usize]| {
        let mut g = crate::groups::group::Group::stack(0);
        for &u in list {
            sim.group_add(&mut g, u);
        }
        assert!(sim.push_group(&mut g, true));
        sim.gstate_mut(&g).expect("the pushed group").form = 9;
        let laid = sim.group_action_spell(&g, spell::TO_ARMS, None, Pos::new(0, 0));
        assert_eq!(laid, 0, "no Militia held");
        sim.gstate_mut(&g).expect("the pushed group").form
    };
    assert_eq!(form_after(&mut sim, &[f]), 9, "no caster");
    assert_eq!(form_after(&mut sim, &[c]), -1, "a caster that cannot cast");
    assert_eq!(form_after(&mut sim, &[f, c]), -1, "one caster of two");
    sim.units[c].on_map = false;
    assert_eq!(form_after(&mut sim, &[c]), -1, "a caster off the map");

    // A craft on an enemy's unit alone, pressed on one's own: a caster, and
    // no valid target.
    let citizen_t = sim.tables.unit_types[citizen].tree;
    let enemy_only = crate::spells::cast::craft::UNIT | crate::spells::cast::craft::ENEMY;
    sim.orders.spells[(spell::INFORMER - spell::FIRST) as usize] = crate::orders::SpellType {
        flags: enemy_only,
        from: [citizen_t, None],
        ..Default::default()
    };
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, c);
    assert!(sim.push_group(&mut g, true));
    sim.gstate_mut(&g).expect("the pushed group").form = 9;
    let at = sim.units[f].pos;
    let target = Some(crate::combat::Obj::Unit(f));
    assert_eq!(sim.group_action_spell(&g, spell::INFORMER, target, at), 0);
    let form = sim.gstate_mut(&g).expect("the pushed group").form;
    assert_eq!(form, 9, "a target it is wrong for");
}

/// **An Entrench is refused whole where no General of the group stands on
/// the seat's or an ally's ground** (item 5687, `docs/RECGAME.md` §274;
/// `GroupOut::validate_spell@007095e0` :409 to :443, run in the original by
/// `entrench.py` on run1962's packet). On nobody's cell and on an enemy's the
/// group's `form` stays at 9 and the General keeps its march; on its own the
/// `form` goes and the cast is laid. Ambush, the control, is laid on all
/// three. The refusal is the group's: one General at home carries the one
/// abroad beside it, and soldiers at home carry nobody. An ally's cell, one
/// of a leader at peace and the Antipater (`0x169`), which no cell refuses,
/// are read.
#[test]
fn an_entrench_abroad_is_refused_whole() {
    use crate::orders::{Body, spell};
    use crate::world::Owner;
    let (mut sim, [_, _, general, foot], _) = untargeted_sim();
    let general_t = sim.tables.unit_types[general].tree;
    for s in [spell::ENTRENCH, spell::AMBUSH] {
        sim.orders.spells[(s - spell::FIRST) as usize] = crate::orders::SpellType {
            job_time: 5,
            mana: 1000,
            from: [general_t, None],
            ..Default::default()
        };
    }
    let (here, there) = (tile_pos(20, 20), tile_pos(40, 40));
    assert_ne!(here.cell(), there.cell());
    // The laid count, the group's `form` and each General's casts.
    let pressed = |sim: &mut Sim, list: &[(usize, Pos)], s: i32| {
        let mut g = crate::groups::group::Group::stack(0);
        let mut units = Vec::new();
        for &(ty, at) in list {
            let u = sim.init_unit(0, ty, at);
            sim.order_move(u, tile_pos(50, 20));
            sim.group_add(&mut g, u);
            units.push(u);
        }
        assert!(sim.push_group(&mut g, true));
        sim.gstate_mut(&g).expect("the pushed group").form = 9;
        let before: Vec<_> = units.iter().map(|&u| sim.units[u].orders.clone()).collect();
        let laid = sim.group_action_spell(&g, s, None, Pos::new(0, 0));
        let form = sim.gstate_mut(&g).expect("the pushed group").form;
        if laid == 0 {
            for (&u, b) in units.iter().zip(&before) {
                assert_eq!(&sim.units[u].orders, b, "a refusal writes no order");
            }
        }
        let cast = |o: &crate::orders::Order| matches!(o.body, Body::Cast(c) if c.spell == s);
        let casts = units
            .iter()
            .filter(|&&u| sim.units[u].orders.iter().any(cast))
            .count();
        assert_eq!(casts, laid);
        (laid, form)
    };
    let own = |sim: &mut Sim, at: Pos, who| sim.world.set_owner(at.cell(), who, Owner::None);
    let (refused, went) = ((0, 9), (1, -1));
    for (who, want) in [
        (Owner::Player(0), went),
        (Owner::None, refused),
        (Owner::Player(1), refused),
    ] {
        own(&mut sim, here, who);
        let one = [(general, here)];
        assert_eq!(pressed(&mut sim, &one, spell::ENTRENCH), want, "{who:?}");
        assert_eq!(pressed(&mut sim, &one, spell::AMBUSH), went, "{who:?}");
    }

    // The group's refusal: `here` is seat 1's, `there` the seat's own.
    own(&mut sim, there, Owner::Player(0));
    let pair = [(general, here), (general, there)];
    assert_eq!(pressed(&mut sim, &pair, spell::ENTRENCH), (2, -1));
    let led = [(general, here), (foot, there)];
    assert_eq!(pressed(&mut sim, &led, spell::ENTRENCH), refused);

    // The Antipater, on the enemy's; and a General there once it is an ally's.
    let kept = std::mem::replace(&mut sim.tables.unit_types[general].type_index, 0x169);
    assert_eq!(
        pressed(&mut sim, &[(general, here)], spell::ENTRENCH),
        went,
        "the Antipater"
    );
    sim.tables.unit_types[general].type_index = kept;
    sim.set_diplo(0, 1, 1);
    sim.set_diplo(1, 0, 1);
    assert!(!sim.is_enemy(0, 1) && !sim.is_ally(0, 1));
    assert_eq!(
        pressed(&mut sim, &[(general, here)], spell::ENTRENCH),
        refused,
        "a leader's at peace"
    );
    sim.set_diplo(0, 1, 2);
    sim.set_diplo(1, 0, 2);
    assert!(sim.is_ally(0, 1));
    assert_eq!(
        pressed(&mut sim, &[(general, here)], spell::ENTRENCH),
        went,
        "an ally's"
    );
}

/// **Civilian reads `rare`: a Militia never converted becomes the
/// Citizen and keeps `rare` at `PEASANTS`** (item 1111, `docs/GOLDEN.md`
/// §48; run422's C, `rare` 0 → 50 on 666, and A's, 50 kept on 706).
///
/// Made to fail with `rare` cleared by the cast.
#[test]
fn a_militia_s_civilian_turns_back_to_what_rare_holds() {
    use crate::orders::spell;
    let (mut sim, [citizen, militia, _, _], militia_t) = untargeted_sim();
    sim.gain_tech(0, militia_t);
    let m = sim.init_unit(0, militia, tile_pos(20, 20));
    assert_eq!(sim.units[m].rare, 0);
    sim.units[m].health = 50 - 13;
    assert_eq!(press(&mut sim, m, spell::CAST_CIVILIAN), 1);
    for _ in 0..5 {
        sim.tick();
    }
    let u = &sim.units[m];
    assert_eq!(u.ty, Some(citizen));
    assert_eq!((u.rare, u.form), (0x32, 9));
    // frac = (13 << 8) / 50 = 66; the Citizen's hits are the Militia's 50
    // now, so 50 × 66 / 256 = 12.
    assert_eq!((u.max_health, u.max_health - u.health), (50, 12));
}

/// **Create Decoys copies the armed land captains within the General's
/// radius, each figure a decoy of age 0 that sees one tile** (item 1111,
/// `docs/GOLDEN.md` §48; run422's block 821). A squad of the foot type
/// beside the General is copied; a Citizen beside it (a `PEASANTS`) and a
/// squad eleven tiles off (past `GENERAL_RADIUS` 6 × 3/2 = 9) are not. The
/// General pays its 1,000 once, and a decoy's `mana_burn` counts up.
///
/// Made to fail with the radius taken in tiles rather than × 0xc0, and
/// with the decoy's ageing dropped.
#[test]
fn a_general_s_decoys_copy_the_armed_land_captains_near_it() {
    use crate::orders::spell;
    let (mut sim, [citizen, _, general, foot], _) = untargeted_sim();
    let g = sim.init_unit(0, general, tile_pos(30, 30));
    let near = sim.init_unit(0, foot, tile_pos(33, 30));
    let _civ = sim.init_unit(0, citizen, tile_pos(30, 33));
    let far = sim.init_unit(0, foot, tile_pos(41, 30));
    let before = sim.units.len();
    assert_eq!(press(&mut sim, g, spell::CREATE_DECOY), 1);
    sim.tick();
    assert_eq!(
        sim.units[g].mana_burn, 1000,
        "paid once, on the first frame"
    );
    for _ in 0..99 {
        sim.tick();
    }
    let decoys: Vec<usize> = (before..sim.units.len()).collect();
    assert_eq!(decoys.len(), 1, "one copy, of the near squad");
    let d = decoys[0];
    assert_eq!(sim.units[d].ty, sim.units[near].ty);
    assert!(sim.units[d].decoy && !sim.units[near].decoy && !sim.units[far].decoy);
    assert_eq!(sim.unit_los(d), 1);
    let age = sim.units[d].mana_burn;
    sim.tick();
    assert_eq!(sim.units[d].mana_burn, age + 1, "a decoy ages a frame");
}

/// The President's decoy reach includes its extra tile, while the
/// ordinary General retains nine tiles. The boundary is strict (§60).
#[test]
fn a_patriot_s_decoy_cast_uses_its_own_radius() {
    for (caster_type, offset, expected) in [
        (0x36, 1727, 1),
        (0x36, 1728, 0),
        (0x163, 1888, 1),
        (0x163, 1919, 1),
        (0x163, 1920, 0),
    ] {
        let (mut sim, [_, _, general, foot], _) = untargeted_sim();
        sim.tables.unit_types[general].type_index = caster_type;
        let g = sim.init_unit(0, general, tile_pos(30, 30));
        let p = sim.units[g].pos;
        // `init_unit` snaps its birth point, so the distance under test is
        // set after it.
        let f = sim.init_unit(0, foot, Pos::new(p.x + offset, p.y));
        sim.units[f].pos = Pos::new(p.x + offset, p.y);
        let before = sim.units.len();
        sim.cast_create_decoy(g);
        assert_eq!(
            sim.units.len() - before,
            expected,
            "caster {caster_type}, distance {offset}"
        );
    }
}

/// **A decoy closes when its age reaches `(general_upgrade + 2) ×
/// DECOY_TIME / 2`, 2,500 frames, silently** (item 1351, `docs/GOLDEN.md`
/// §48; run535's `1/104`..`1/120` at `mana_burn` 2499 on block 14136 and
/// gone on 14137, `1/93` at 2498 a block later). The copy at 2499 closes on
/// its next frame, the one at 2498 a frame after; the close leaves no
/// death object, and the General and the squad it copied stand.
///
/// Made to fail with the close dropped, and with `<=` taken as `<`.
#[test]
fn a_decoy_closes_at_its_age_and_leaves_no_death() {
    use crate::orders::spell;
    let (mut sim, [_, _, general, foot], _) = untargeted_sim();
    let g = sim.init_unit(0, general, tile_pos(30, 30));
    let near = sim.init_unit(0, foot, tile_pos(33, 30));
    let before = sim.units.len();
    assert_eq!(press(&mut sim, g, spell::CREATE_DECOY), 1);
    for _ in 0..100 {
        sim.tick();
    }
    let copies: Vec<usize> = (before..sim.units.len())
        .filter(|&d| sim.units[d].decoy)
        .collect();
    assert!(!copies.is_empty(), "the near squad is copied");
    let (first, late) = (copies[0], *copies.last().unwrap());
    for &d in &copies {
        sim.units[d].mana_burn = if d == late && late != first {
            2498
        } else {
            2499
        };
    }
    let deaths = sim.combat.deaths.len();
    sim.tick();
    assert!(!sim.units[first].alive(), "2499 + 1 reaches the life");
    if late != first {
        assert!(sim.units[late].alive(), "2498 + 1 does not");
        assert_eq!(sim.units[late].mana_burn, 2499);
        sim.tick();
        assert!(!sim.units[late].alive(), "and a frame later it does");
    }
    assert_eq!(
        sim.combat.deaths.len(),
        deaths,
        "a close of 0 leaves no death"
    );
    assert!(copies.iter().all(|&d| sim.units[d].orders.is_empty()));
    assert!(sim.units[g].alive() && sim.units[near].alive());
}

/// **A decoy an enemy detector has in its disc bleeds a point a frame**
/// (item 3361; `Unit::process@00610bc0`'s decoy arm, `suffer_attrition`
/// every frame where `seen3` holds a bit outside the owner's ally mask).
/// run989d: who=1's Cataphract decoys `1/72` and `1/74` beside who=0's
/// Scout `0/0`, damage 28 → 29 → 30 on 17388.. with `mana_burn`. Its own
/// side's bit bleeds nothing, and the death a bleed ends in spends no
/// draw.
///
/// Made to fail with the arm dropped (no bleed), and with the mask's
/// complement dropped (its own side's bit bleeds).
#[test]
fn a_detected_decoy_bleeds_a_point_a_frame() {
    use crate::orders::spell;
    let (mut sim, [_, _, general, foot], _) = untargeted_sim();
    let g = sim.init_unit(0, general, tile_pos(30, 30));
    let _near = sim.init_unit(0, foot, tile_pos(33, 30));
    let before = sim.units.len();
    assert_eq!(press(&mut sim, g, spell::CREATE_DECOY), 1);
    for _ in 0..100 {
        sim.tick();
    }
    let d = (before..sim.units.len())
        .find(|&d| sim.units[d].decoy && sim.units[d].alive())
        .expect("a copy");
    let (w, h) = (sim.world.width(), sim.world.height());
    assert!(sim.world.set_fog(vec![0; (w * h * 4) as usize]));
    let fog = crate::vision::UNITS_PER_FOG;
    let (fx, fy) = (sim.units[d].pos.x / fog, sim.units[d].pos.y / fog);
    let frame = sim.frame;
    // Its own side's bit: no bleed.
    sim.world.clear_seen();
    sim.world.set_seen3(fx, fy, 1 << 0);
    let h = sim.units[d].health;
    sim.recover_mana(d, frame);
    assert_eq!(sim.units[d].health, h, "its own detector bleeds nothing");
    // An enemy's: a point a frame, to the death, with no draw.
    sim.world.set_seen3(fx, fy, 1 << 1);
    let worn = |s: &crate::Sim| (s.units[d].health, s.units[d].damage_frac);
    let w = worn(&sim);
    sim.recover_mana(d, frame);
    assert_ne!(worn(&sim), w, "a tick a frame");
    let (rng, deaths) = (sim.rng, sim.combat.deaths.len());
    let mut n = 1;
    while sim.units[d].alive() && n < 2000 {
        // Held young, so the bleed closes it and never its age.
        sim.units[d].mana_burn = 0;
        sim.recover_mana(d, frame + n);
        n += 1;
    }
    assert!(!sim.units[d].alive(), "the bleed closes it");
    assert_eq!(sim.rng, rng, "a decoy's death spends no draw");
    assert_eq!(
        sim.combat.deaths.len(),
        deaths,
        "and leaves no death object"
    );
}

/// **A computer's General standing in its army orders Create Decoys on
/// the army's spellcaster turn, and the copies join that army** (item
/// 1302; run346's `1/98`, `spell_time` 1 and `mana_burn` 1,000 on block
/// 11539, six squads in its group 70 on 11638). `think_spellcaster`'s hero
/// arm lays the cast at the General's own point, `QUEUE_FIRST`; it refuses
/// while any decoy captain of its player stands, and while the General is
/// moving. The army's standard line does not count a decoy.
///
/// Made to fail with the hero arm back at `return 0`, with the copies left
/// out of the army, and with `num_decoys` not counted.
#[test]
fn an_ai_general_standing_orders_create_decoys_and_its_copies_join_its_army() {
    use crate::orders::{Body, spell};
    let (mut sim, [_, _, general, foot], _) = untargeted_sim();
    sim.tables.unit_types[general].cols.unit_flags2 |=
        crate::ai::ai_load::uflags2::FLAG2_GENERAL | crate::ai::ai_load::uflags2::CASTER;
    sim.cities.nation[0].human = false;
    sim.ai.lobby.difficulty = 5;
    let g = sim.init_unit(0, general, tile_pos(30, 30));
    let near = sim.init_unit(0, foot, tile_pos(33, 30));
    let slot = sim.init_army(0, None);
    sim.army_add_unit(0, slot, near);
    sim.army_add_unit(0, slot, g);
    sim.army_normalize(0, slot);
    assert_eq!(sim.army_of(g), Some(slot));
    assert!(sim.think_spellcaster(g), "the hero arm casts");
    match sim.units[g].orders.front().map(|o| &o.body) {
        Some(Body::Cast(c)) => {
            assert_eq!(c.spell, spell::CREATE_DECOY);
            assert_eq!((c.target, c.at), (None, sim.units[g].pos));
        }
        other => panic!("not a cast: {other:?}"),
    }
    let before = sim.units.len();
    sim.cast_create_decoy(g);
    let copy = before;
    assert!(sim.units[copy].decoy);
    assert_eq!(sim.army_of(copy), Some(slot), "the copy joins the army");
    sim.army_normalize(0, slot);
    let a = &sim.ai.armies[0].list[slot];
    assert_eq!((a.num_captains, a.num_decoys), (3, 1));
    assert_eq!(a.num_standard, 1, "the Hoplites alone: the General casts");
    sim.units[g].orders.clear();
    assert!(!sim.think_spellcaster(g), "a decoy captain stands");
    sim.units[copy].health = 0;
    assert!(sim.think_spellcaster(g), "and none does");
    sim.units[g].orders.clear();
    sim.add_move_order(
        g,
        tile_pos(20, 20),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::New,
        true,
    );
    assert!(!sim.think_spellcaster(g), "a moving General: the seam");
}

/// **A copy is placed by its General's collision pair, not by the copied
/// type's radius** (item 1302, `docs/AI.md` §99.14): `cast_create_decoy`
/// asks `find_nearby_spot(type, …, FILTER_NOT_ME, the General, 0)`, whose
/// collision half is `find_collision`/`find_ordered_collision` against the
/// General. A type whose own block radius would refuse every spot beside
/// the General is still copied beside it; run346's fourth squad on 11637
/// stands at `k = −3`, where the radius query put it at `k = −2`.
///
/// Made to fail with the spot asked by the type alone.
#[test]
fn a_decoy_is_placed_by_its_general_s_collision_pair() {
    use crate::orders::spell;
    let (mut sim, [_, _, general, foot], _) = untargeted_sim();
    sim.tables.unit_types[foot].combat.block_radius = 0x200;
    let g = sim.init_unit(0, general, tile_pos(30, 30));
    let _near = sim.init_unit(0, foot, tile_pos(33, 30));
    let before = sim.units.len();
    sim.units[g].orders.clear();
    sim.cast_create_decoy(g);
    assert_eq!(sim.units.len(), before + 1, "one copy, beside the General");
    let d = crate::world::vector_dist(
        sim.units[before].pos.x - sim.units[g].pos.x,
        sim.units[before].pos.y - sim.units[g].pos.y,
    );
    assert!(
        (0x150..0x200).contains(&d),
        "on the first ring, snapped: {d}"
    );
    let _ = spell::CREATE_DECOY;
}

/// **A decoy's type change is no count of its leader's** (item 1302,
/// `docs/AI.md` §99.14; both of `Unit::set_type`'s `track_unit_type` calls
/// sit behind `(unit_masks & 1) == 0`). run346's decoy Peltasts took the
/// age's upgrade after 11637, and without the test `num_units` went to −2
/// on run508's block 12577.
///
/// Made to fail with the decoy test dropped.
#[test]
fn a_decoy_s_type_change_is_no_count_of_its_leader_s() {
    let (mut sim, [_, militia, _, foot], _) = untargeted_sim();
    let d = sim.init_unit(0, foot, tile_pos(30, 30));
    sim.track_unit_type(0, foot, -1);
    sim.units[d].decoy = true;
    let before = (
        sim.roster.muster[0].by_type[foot],
        sim.roster.muster[0].by_type[militia],
    );
    sim.unit_set_type(d, militia);
    assert_eq!(sim.units[d].ty, Some(militia));
    assert_eq!(
        (
            sim.roster.muster[0].by_type[foot],
            sim.roster.muster[0].by_type[militia]
        ),
        before
    );
}

/// **A type change of a population-0 unit is no count of its leader's**
/// (item 4159, residue 11): both of `Unit::set_type@00612fa0`'s
/// `track_unit_type` blocks sit behind the gate `Unit::close` and the birth
/// share — the type's `control_cost` (`+0x2f0`), or, at 0, `is(0x134)` or
/// `UnitData::is_gov_hero`. A Transport Barge (`POP` 0) is born uncounted,
/// and the age's upgrade to a Transport Galleon moved nothing in the
/// original; this crate took it off `num_units[270]` and put it on `[271]`,
/// so run600's who=1 held −2 and 2 from 11282 to the close, and the score's
/// units part read −2 as 65,534.
///
/// Made to fail with the adapter's `is(0x134)` answering yes again.
#[test]
fn a_population_0_unit_s_type_change_is_no_count_of_its_leader_s() {
    let (mut sim, [_, militia, general, foot], _) = untargeted_sim();
    for t in [militia, general, foot] {
        sim.tables.unit_types[t].price.pop = 0;
    }
    let barge = sim.init_unit(0, foot, tile_pos(30, 30));
    let counts = |sim: &Sim| {
        let m = &sim.roster.muster[0];
        (m.by_type[foot], m.by_type[militia], m.control)
    };
    assert_eq!(counts(&sim), (0, 0, 0), "born uncounted");
    sim.unit_set_type(barge, militia);
    assert_eq!(sim.units[barge].ty, Some(militia));
    assert_eq!(counts(&sim), (0, 0, 0), "the upgrade moves no count");
    // The control: a populated type moves one from the old to the new.
    sim.tables.unit_types[general].price.pop = 1;
    sim.tables.unit_types[militia].price.pop = 1;
    let g = sim.init_unit(0, general, tile_pos(32, 30));
    let before = sim.roster.muster[0].by_type[general];
    sim.unit_set_type(g, militia);
    assert_eq!(sim.roster.muster[0].by_type[general], before - 1);
}

/// **A type change to its own type re-initialises the guys** (item 3787,
/// `docs/GOLDEN.md` §150.2): `Unit::set_type@00612fa0` has no same-type
/// guard, so each figure's `Guy::init_real` spends its draw. The second
/// melee's who=1 finishes a second government on 828 and its Senate
/// `set_type`s the standing Despot `1/30` to The Despot: three draws.
///
/// Made to fail with the guard put back.
#[test]
fn a_set_type_to_its_own_type_reinitialises_its_guys() {
    let (mut sim, [_, _, _, foot], _) = untargeted_sim();
    let d = sim.init_unit(0, foot, tile_pos(30, 30));
    let before = sim.rng.seed;
    sim.unit_set_type(d, foot);
    assert_eq!(sim.units[d].ty, Some(foot));
    assert_ne!(sim.rng.seed, before, "init_real's draw");
}

/// **A type change clears the push's turn** (item 5167, `docs/RECGAME.md`
/// §54): `Guy::init_real@005db6b0:161` writes `guy_flags` 0 and rebuilds the
/// type's bits, never `2`, and `Unit::set_type@00612fa0` re-inits every
/// figure. Row 120 of the nineteenth: who=2's `2/113` and `2/122`, pushed by
/// `2/149` on 23929 and re-typed by `Leader::gain_tech` after it, read
/// `guy_flags` 16 in theirs on 23930 and 18 in ours.
///
/// Made to fail with `reinit_guys_begin`'s clear dropped.
#[test]
fn a_set_type_clears_the_push_s_turn() {
    let (mut sim, [_, militia, _, foot], _) = untargeted_sim();
    let u = sim.init_unit(0, militia, tile_pos(30, 30));
    sim.units[u].movement.turned = true;
    sim.unit_set_type(u, foot);
    assert!(
        !sim.units[u].movement.turned,
        "init_real's zero takes the bit"
    );
    // No same-type guard: a re-type to its own type clears it too.
    sim.units[u].movement.turned = true;
    sim.unit_set_type(u, foot);
    assert!(!sim.units[u].movement.turned, "the same type re-inits too");
}

/// **A type change into a supply type takes a supply slot, and one out of it
/// gives the slot back** (item 4818, `docs/RECGAME.md` §7.1):
/// `Unit::set_type@00612fa0`'s `NORMAL` tail, past `game.version >
/// xpack_rtm_version`, closes `+0x84` for a type that is not `is_supply` and
/// opens it by `Supplies::init_supply` for one that is. The 2017 sample's
/// who=3 finishes Monarchy on 16177 and its Senate `set_type`s The Senator
/// `3/27` (TI 353, land) to The Monarch (354, a supply type): theirs' leader
/// 3 `supply_mark` 1 and the unit's `supply` 0 on 16178, ours 0 and −1.
///
/// Made to fail with the adapter's `version_newer` answering false.
#[test]
fn a_set_type_into_a_supply_type_takes_a_supply_slot() {
    let (mut sim, [_, militia, _, foot], _) = untargeted_sim();
    sim.tables.unit_types[foot].kind.supply_unit = true;
    let wagon = sim.init_unit(0, foot, tile_pos(34, 30));
    let u = sim.init_unit(0, militia, tile_pos(30, 30));
    assert_eq!(sim.units[wagon].supply_slot, Some(0));
    assert_eq!(sim.units[u].supply_slot, None);
    sim.unit_set_type(u, foot);
    assert_eq!(sim.units[u].supply_slot, Some(1), "init_supply's slot");
    assert_eq!(sim.leader_supply_mark(0), 2);
    // Out of the flag: `close_supply` walks the mark down past the free top.
    sim.unit_set_type(u, militia);
    assert_eq!(sim.units[u].supply_slot, None);
    assert_eq!(sim.leader_supply_mark(0), 1);
    // A wagon that stays one keeps its slot.
    sim.unit_set_type(wagon, foot);
    assert_eq!(sim.units[wagon].supply_slot, Some(0));
}

/// **A type change writes each figure's `last` on its point** (item 4263,
/// `docs/CHECKSUM.md` §16): `Unit::set_type@00612fa0`'s `NORMAL` tail is
/// `Guy::set_new_location(guy i, x, y, 1)`, whose `param_3` copies the point
/// into `last_x`/`last_y` and leaves `last_angle`. run1597's Hoplites
/// `1/56..1/58` walked on 11884 and took the Phalanx upgrade there, so
/// theirs ended the frame with `last` on the point and ours one step behind.
///
/// Made to fail with the adapter's `last` write dropped.
#[test]
fn a_set_type_writes_each_figure_s_last_on_its_point() {
    let (mut sim, [_, militia, _, foot], _) = untargeted_sim();
    let d = sim.init_unit(0, foot, tile_pos(30, 30));
    let pos = sim.units[d].pos;
    let behind = crate::Pos::new(pos.x - 22, pos.y + 12);
    let was = crate::movement::Angle::NORTH;
    for g in &mut sim.units[d].guys {
        g.last = Some((behind, was));
    }
    sim.unit_set_type(d, militia);
    assert_eq!(sim.units[d].ty, Some(militia));
    assert_eq!(
        sim.units[d].guys[0].last,
        Some((pos, was)),
        "guy 0: the point, its own `last_angle` kept"
    );
}

/// **A newborn's figures seat `last` on their point at `INITIAL`** (item
/// 5155, `docs/RECGAME.md` §40.2): `Unit::init@00612100:549`'s
/// `set_new_location(x, y, 1, 1)` copies the point into `last_x`/`last_y`
/// and snaps `last_angle` with the unit's `0x55555555`. Row 40's
/// Trebuchets `1/35` and `1/95` (TI 266), born on 7285 and turned before
/// the dump, print 1431655765 on all four figures in run2325; ours printed
/// the turn.
///
/// Made to fail with the seat's `guys_last_on_point` dropped.
#[test]
fn a_newborn_s_figures_seat_their_last_angle_at_initial() {
    let (mut sim, [_, _, _, foot], _) = untargeted_sim();
    let d = sim.init_unit(0, foot, tile_pos(30, 30));
    let pos = sim.units[d].pos;
    assert!(!sim.units[d].guys.is_empty());
    for (g, guy) in sim.units[d].guys.iter().enumerate() {
        let at = guy
            .follow
            .map_or(sim.units[d].movement.body.pos, |f| f.body.pos);
        assert_eq!(
            guy.last,
            Some((at, crate::movement::Angle::INITIAL)),
            "guy {g}: the seat and the unit's 0x55555555"
        );
    }
    assert_eq!(sim.units[d].movement.body.pos, pos);
    // A turn no `Guy::move` head copies leaves the seat's angle.
    sim.units[d].movement.facing = crate::movement::Angle(1_372_003_669);
    assert_eq!(
        sim.units[d].guys[0].last.map(|(_, a)| a),
        Some(crate::movement::Angle::INITIAL)
    );
}

/// **A type change seats guy 0's body on the unit's point** (item 5149,
/// `docs/RECGAME.md` §42): `Guy::set_new_location@005d86f0` stores its
/// point into `x`/`y` (`+0xc`/`+0x10`) before the `param_3` copy into
/// `last_*`. A ship's guy 0 chases its point, so row 140's Galley `4/53`,
/// upgraded to a Carrack on 9055 mid-step, printed its body (2328, 43987)
/// in ours and the point (2349, 43985) in theirs (the Adler solve of the
/// units and guys lines: Δa 19, moment 410).
///
/// Made to fail with the adapter's body write dropped.
#[test]
fn a_set_type_seats_guy_0_s_body_on_the_unit_s_point() {
    let (mut sim, [_, militia, _, foot], _) = untargeted_sim();
    let d = sim.init_unit(0, foot, tile_pos(30, 30));
    let pos = sim.units[d].pos;
    let behind = crate::Pos::new(pos.x - 21, pos.y + 2);
    sim.units[d].movement.body.pos = behind;
    sim.unit_set_type(d, militia);
    assert_eq!(sim.units[d].ty, Some(militia));
    assert_eq!(
        sim.units[d].movement.body.pos, pos,
        "guy 0's x/y: the unit's point"
    );
    assert_eq!(
        sim.units[d].coll_at,
        Some(pos),
        "the occupancy disc follows guy 0 (CollCheck::move_unit)"
    );
}

/// **A type change puts each kept figure's turret at the new type's rest**
/// (item 4899, `docs/RECGAME.md` §7.1): `Guy::init_real@005db6b0(g, 1)`
/// zeroes `turret_angles` and `des_turret_angles` (`:140`–`147`) and its
/// `reset_pivots(this, 1)` (`:148`) writes each restricted node's rest into
/// both. The 2017 sample's unit 131 upgraded from TypeIndex 190 to 216 on
/// 20267: the Adler solve of the units and guys lines on 20268 reads
/// theirs' `turret_angles[0]` and `des_turret_angles[0]` 0, ours
/// `0xf7150000` both, the old type's.
///
/// Made to fail with the re-init's turret writes dropped.
#[test]
fn a_set_type_puts_each_kept_figure_s_turret_at_the_new_rest() {
    let (mut sim, [_, militia, _, foot], _) = untargeted_sim();
    let d = sim.init_unit(0, foot, tile_pos(30, 30));
    for g in &mut sim.units[d].guys {
        g.turret.angles = [0xf715_0000_u32 as i32, 7, 0, 0];
        g.turret.des = [0xf715_0000_u32 as i32, 0, 9, 0];
    }
    // A type with no restriction: every node at zero.
    sim.unit_set_type(d, militia);
    assert_eq!(
        (
            sim.units[d].guys[0].turret.angles,
            sim.units[d].guys[0].turret.des
        ),
        ([0; 4], [0; 4]),
        "init_real's zeroes"
    );
    // A wrapped arc rests half a turn round, in both arrays.
    sim.roster.art.pivots.insert(
        sim.tables.unit_types[foot].type_index,
        [(4, (90, -90))].into_iter().collect(),
    );
    sim.units[d].guys[0].turret.angles[1] = 5;
    sim.unit_set_type(d, foot);
    let rest = i32::MIN;
    assert_eq!(
        (
            sim.units[d].guys[0].turret.angles,
            sim.units[d].guys[0].turret.des
        ),
        ([rest, 0, 0, 0], [rest, 0, 0, 0]),
        "reset_pivots(1)'s rest"
    );
}

/// **A paid cast that dies before its craft hands the craft back; one
/// that ran its course does not, and the cast clock restarts under any
/// other order** (item 1302; run346's `1/98`: the army's `ATTACK_TO`
/// replaced its Create Decoys on 11508 at `spell_time` 98, and block 11509
/// has `mana_burn` 903 → 0 and `spell_time` 0 — `kill_current_order`'s
/// `unpay_cast_costs`, and `Unit::work`'s reset).
///
/// Made to fail with the refund dropped, with `paid` left set through the
/// closing kill, and with the clock's reset dropped.
#[test]
fn an_interrupted_cast_hands_its_craft_back_and_its_clock_restarts() {
    use crate::orders::spell;
    let (mut sim, [_, _, general, foot], _) = untargeted_sim();
    let g = sim.init_unit(0, general, tile_pos(30, 30));
    let _near = sim.init_unit(0, foot, tile_pos(33, 30));
    assert_eq!(press(&mut sim, g, spell::CREATE_DECOY), 1);
    for _ in 0..10 {
        sim.tick();
    }
    let (burn, clock) = (sim.units[g].mana_burn, sim.units[g].spell_time);
    assert!(burn > 900 && clock == 10, "{burn} {clock}");
    sim.add_move_order(
        g,
        tile_pos(30, 34),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::New,
        true,
    );
    assert_eq!(sim.units[g].mana_burn, 0, "the craft handed back");
    assert_eq!(sim.units[g].spell_time, clock, "until the unit works");
    sim.tick();
    assert_eq!(sim.units[g].spell_time, 0, "`Unit::work` restarts it");
    sim.units[g].orders.clear();
    assert_eq!(press(&mut sim, g, spell::CREATE_DECOY), 1);
    for _ in 0..101 {
        sim.tick();
    }
    assert!(sim.units[g].orders.is_empty(), "the cast is spent");
    assert!(
        sim.units[g].mana_burn > 800,
        "a cast that ran its course keeps its craft spent: {}",
        sim.units[g].mana_burn
    );
}

/// Chapter forty's fixture (item 1167, `docs/GOLDEN.md` §49):
/// [`untargeted_sim`]'s types with a city's buildings beside them, the
/// Citizen trained at the city (so it garrisons one) and the Militia a
/// fortifying type (so it does too). Returns the sim, the build types and
/// the Citizen's and the Militia's records.
fn alarm_sim() -> (Sim, Types, usize, usize) {
    let (mut sim, [citizen, militia, _, _], _) = untargeted_sim();
    let t = install_types(&mut sim);
    sim.tables.unit_types[citizen].garrison.trained_at = Some(t.village);
    sim.tables.unit_types[citizen].price.pop = 1;
    sim.tables.unit_types[militia].garrison.fortify = true;
    sim.tables.unit_types[militia].price.pop = 1;
    (sim, t, citizen, militia)
}

/// **A Militia in a repair swarm is a builder, and takes the Civilian
/// between its approach and the repair** (item 1167, `docs/GOLDEN.md`
/// §49; `Group::action_swarm_around@0070fbe0`'s member arm, run430's M1
/// on block 632: a `MOVEORDER`, a `CASTORDER` of 659 at its own point,
/// `ox` −1, then the `REPAIRORDER` on 2006).
///
/// Made to fail with the member filter back at Citizens alone, and with
/// the cast dropped.
#[test]
fn a_militia_in_a_repair_swarm_takes_the_civilian_between_its_approach_and_the_repair() {
    use crate::orders::{Body, QueuePos, index, spell};
    let (mut sim, t, _, militia) = alarm_sim();
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let m = sim.init_unit(0, militia, tile_pos(40, 52));
    let at = sim.units[m].pos;
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, m);
    assert!(sim.push_group(&mut g, true));
    assert!(sim.group_swarm_around(&g, b, QueuePos::New, index::REPAIR));
    let kinds: Vec<u8> = sim.units[m].orders.iter().map(|o| o.index()).collect();
    assert_eq!(
        kinds,
        vec![index::MOVE_TO, index::CAST_SPELL, index::REPAIR],
        "the approach, the Civilian, the repair"
    );
    match sim.units[m].orders[1].body.clone() {
        Body::Cast(c) => {
            assert_eq!(c.spell, spell::CAST_CIVILIAN);
            assert_eq!(c.target, None, "untargeted: (−1, −1)");
            assert_eq!(c.at, at, "on the point it stood on at the swarm");
        }
        other => panic!("not a cast: {other:?}"),
    }
}

/// **A Militia's gather puts the Civilian in front of the gather**
/// (item 1167, `docs/GOLDEN.md` §49; `Group::action_gather@00700b90` at
/// `QUEUE_NEW`: `add_gather_order(QUEUE_NEW)`, then `add_cast_order(0x293,
/// QUEUE_FIRST)` — run430's M3 on block 652, a `CASTORDER` at its own
/// point ahead of the `GATHERORDER` on 2001, a Citizen by 657).
///
/// Made to fail with the cast dropped, and with it laid behind the
/// gather.
#[test]
fn a_militia_s_gather_puts_the_civilian_in_front_of_the_gather() {
    use crate::orders::{Body, QueuePos, index, spell};
    let (mut sim, t, citizen, militia) = alarm_sim();
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let farm = sim.place_building(0, t.farm, tile_pos(44, 32)).unwrap();
    finish(&mut sim, farm);
    assert!(sim.is_gather_type(farm));
    let m = sim.init_unit(0, militia, tile_pos(44, 40));
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, m);
    assert!(sim.push_group(&mut g, true));
    sim.group_gather(&g, farm, QueuePos::New);
    let u = &sim.units[m];
    assert_eq!(u.orders.len(), 2);
    assert!(matches!(u.orders[0].body, Body::Cast(c) if c.spell == spell::CAST_CIVILIAN));
    assert_eq!(u.orders[1].index(), index::GATHER);
    for _ in 0..6 {
        sim.tick();
    }
    assert_eq!(sim.units[m].ty, Some(citizen), "a Citizen five frames on");
}

/// **A gather's member the spiral never places walks near the building**
/// (item 5071, `docs/RECGAME.md` §26.5; `Group::action_gather@00700b90`'s
/// tail): a Citizen gathered onto a Barracks with no gather building on
/// any of the spiral's 0x78 steps joins the scratch group at the 0x79th,
/// and the scratch group is sent `action_move_near(b's point, 0xc0,
/// QUEUE_NEW, MOVE_TO)`: one `MOVE_TO`, whose goal carries tolerance 0xc0
/// (run2061: row 94's Citizen `0/1` on 12003, its goal's 192).
///
/// Made to fail with the scratch group's walk dropped, and with its
/// tolerance at `action_move_to`'s 0.
#[test]
fn a_gather_s_unplaced_citizen_walks_near_the_building_with_tolerance_0xc0() {
    use crate::orders::{QueuePos, index};
    let (mut sim, t, citizen, _) = alarm_sim();
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(44, 32)).unwrap();
    finish(&mut sim, b);
    assert!(!sim.is_gather_type(b));
    let c = sim.init_unit(0, citizen, tile_pos(44, 44));
    assert!(matches!(sim.units[c].type_index, 0x32 | 0x33), "a gatherer");
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, c);
    assert!(sim.push_group(&mut g, true));
    sim.group_gather(&g, b, QueuePos::New);
    let kinds: Vec<u8> = sim.units[c].orders.iter().map(|o| o.index()).collect();
    assert_eq!(kinds, vec![index::MOVE_TO], "the scratch group's walk");
    let goal = sim.units[c]
        .path
        .iter()
        .find(|n| n.flags & crate::orders::path_flag::FINAL != 0)
        .copied()
        .expect("a goal near the building");
    assert_eq!(
        goal.tolerance, 0xc0,
        "action_gather's tolerance on the goal"
    );
}

/// **A gather's movers that sit in a pool record walk a group move**
/// (item 5291, `docs/RECGAME.md` §156): `Group::action_gather@00700b90`'s
/// scratch group is a stack `Group` (`local_a14`, `id` −1), and
/// `action_move_near@00704990`'s gate (`705f00`–`705f61`) asks no seat of
/// the group: a land group of two or more on `MOVE_TO` takes
/// `add_group_move_order`. `do_group_move` reads the member's **own**
/// `group`, so a member seated in a pool record keeps the order (run2483's
/// Slingers `0/1`, `0/21`, `0/50` on 12,003: `order.type` 19, the leader's
/// `new_speed` 28 on its record).
///
/// Made to fail with the gate back at the group's seat alone.
#[test]
fn a_gather_s_seated_movers_walk_a_group_move() {
    use crate::orders::{Body, QueuePos, index};
    let (mut sim, [_, _, _, foot], _) = untargeted_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(44, 32)).unwrap();
    finish(&mut sim, b);
    let a = sim.init_unit(0, foot, tile_pos(44, 44));
    let c = sim.init_unit(0, foot, tile_pos(45, 44));
    let mut seat = crate::groups::group::Group::stack(0);
    sim.group_add(&mut seat, a);
    sim.group_add(&mut seat, c);
    assert!(sim.push_group(&mut seat, true));
    assert!(
        sim.seat_of(a).is_some() && sim.seat_of(c).is_some(),
        "seated"
    );
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, a);
    sim.group_add(&mut g, c);
    assert!(sim.push_group(&mut g, true));
    sim.group_gather(&g, b, QueuePos::New);
    for u in [a, c] {
        let kinds: Vec<u8> = sim.units[u].orders.iter().map(|o| o.index()).collect();
        assert_eq!(
            kinds,
            vec![index::GROUP_MOVE],
            "unit {u}: the movers' group move"
        );
        let Body::Move(mo) = sim.units[u].orders[0].body else {
            panic!("a move");
        };
        assert!(mo.group.is_some(), "unit {u}: a GroupMoveOrder");
    }
}

/// **The alarm rings, then sounds the all-clear** (item 1167,
/// `docs/GOLDEN.md` §49; `Group::action_alarm@0070ec30`, run430's blocks
/// 882 and 902: `city_flags` 18449 → 18513 → 18449). The bell sends every
/// Citizen within the city's radius to garrison, a worker's order at
/// `QUEUE_FIRST` with `search` 1, and a Citizen past the radius nowhere;
/// the all-clear kills the walking Citizens' GARRISONs, makes the Militia
/// inside a Citizen (`cast_civilian`: `rare` `PEASANTS`) and puts it out
/// at once. Each press marks the economy dirty.
///
/// Made to fail with the bell's worker arm at `QUEUE_NEW`, with the
/// all-clear's `cast_civilian` dropped, with the dirty bit dropped, and
/// with the eject deferred.
#[test]
fn the_city_s_alarm_rings_then_sounds_the_all_clear() {
    use crate::orders::{Body, QueuePos, index};
    let (mut sim, t, citizen, militia) = alarm_sim();
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let near = sim.init_unit(0, citizen, tile_pos(38, 32));
    let far = sim.init_unit(0, citizen, tile_pos(60, 60));
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    sim.go_inside(m, b);
    assert_eq!(sim.units[m].inside, Some(b), "a Militia inside the city");
    // A walk already held: the GARRISON goes in front of it.
    sim.add_move_order(
        near,
        tile_pos(39, 33),
        crate::orders::MoveKind::MoveTo,
        QueuePos::New,
        true,
    );
    sim.economy.ledgers[0].dirty = false;

    sim.action_alarm(0, &[b]);
    assert!(sim.cities.cities[c].alarm, "city_flags | 0x40");
    assert!(
        sim.economy.ledgers[0].dirty,
        "the press marks the economy dirty"
    );
    let kinds: Vec<u8> = sim.units[near].orders.iter().map(|o| o.index()).collect();
    assert_eq!(kinds[0], index::GARRISON, "in front: {kinds:?}");
    assert!(
        kinds.contains(&index::MOVE_TO),
        "the walk kept behind: {kinds:?}"
    );
    assert!(
        sim.units[near]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Garrison { building, search: true } if building == b))
    );
    assert!(sim.units[far].orders.is_empty(), "past the radius");

    sim.economy.ledgers[0].dirty = false;
    sim.action_alarm(0, &[b]);
    assert!(!sim.cities.cities[c].alarm, "city_flags & ~0x40");
    assert!(sim.economy.ledgers[0].dirty);
    assert!(
        !sim.units[near]
            .orders
            .iter()
            .any(|o| o.index() == index::GARRISON),
        "the walking Citizen's GARRISON is killed"
    );
    let u = &sim.units[m];
    assert_eq!(u.ty, Some(citizen), "the Militia inside is a Citizen");
    assert_eq!((u.rare, u.form), (0x32, 9));
    assert_eq!(u.inside, None, "and out at once");
    assert!(sim.buildings[b].garrison.is_empty());
}

/// **A computer's city sounds its own all-clear when no stranger is in
/// sight** (item 4560, `docs/GOLDEN.md` §49; `Build::process@0061edf0`,
/// `620065`..`620167`): with the bell up and the city not under attack,
/// on `(frame + 100 + o) % 60 == 0` a computer's city building asks
/// `ObjectsData::find(SEARCH_NON_FRIENDLY, radius × 0xc0, FILTER_SEEN)`
/// and, finding nothing, rings `Group::action_alarm` on itself: the
/// garrison comes out and `city_flags & 0x40` clears. The 2017 sample's
/// Village `0/2000` on 7020 (run1786 on 7021).
///
/// Made to fail with the arm's call in `process_building_tail` off, with
/// the period at 200 for a computer, and with the stranger test answering
/// none.
#[test]
fn a_computer_s_city_sounds_its_own_all_clear_when_no_stranger_is_in_sight() {
    let (mut sim, t, citizen, _) = alarm_sim();
    sim.cities.nation[0].human = false;
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let inside = sim.init_unit(0, citizen, tile_pos(36, 36));
    sim.go_inside(inside, b);
    // The bell is up (it sets `0x40` only when it calls someone out, so
    // the test raises it by hand over the one already inside).
    sim.cities.cities[c].alarm = true;
    assert_eq!(sim.units[inside].inside, Some(b));
    let stranger = sim.init_unit(1, citizen, tile_pos(36, 32));
    let o = i64::from(sim.buildings[b].index);
    // The first frame of the city's phase past 1000.
    let due = (1000..1060).find(|f| (f + 100 + o) % 60 == 0).unwrap();

    sim.city_all_clear_due(b, c, due);
    assert!(
        sim.cities.cities[c].alarm,
        "a stranger in sight holds the bell"
    );

    // Past ten cells the search walks the leaders, `& 1` (`find@0065c6b0:84`):
    // a defeated leader's unit is a stranger still (item 5544).
    let mut wide = sim.clone();
    wide.cities.nation[0].indians = true;
    wide.tables.tuning.indians_city_radius = 40;
    assert!((wide.radius_of(c) * 0xc0 + 0x2ff) / 0x300 >= 10);
    for defeated in [false, true] {
        wide.leaders.defeated[1] = defeated;
        wide.city_all_clear_due(b, c, due);
        assert!(wide.cities.cities[c].alarm, "defeated {defeated}");
    }

    // The stranger walks off, far past the radius.
    assert!(sim.set_new_location(stranger, tile_pos(90, 90), true));
    sim.city_all_clear_due(b, c, due + 1);
    assert!(sim.cities.cities[c].alarm, "off the phase, nothing");
    sim.cities.cities[c].no_heal = true;
    sim.city_all_clear_due(b, c, due);
    assert!(sim.cities.cities[c].alarm, "city_flags & 2 vetoes the test");
    sim.cities.cities[c].no_heal = false;

    // Through the building's own process, the tail's city block.
    sim.process_building_whole(b, due + 60);
    assert!(
        !sim.cities.cities[c].alarm,
        "the all-clear: city_flags & ~0x40"
    );
    assert_eq!(sim.units[inside].inside, None, "the garrison out");
    assert!(sim.buildings[b].garrison.is_empty());
}

/// **A human's city sounds no all-clear of its own unless its leader
/// option `+0x1c & 0x20` is set, and then on a 200-frame phase**
/// (item 4560; `Build::process@0061edf0`, `62012b`..`62013c`).
///
/// Made to fail with the human's arm taking the computer's 60.
#[test]
fn a_human_s_city_sounds_its_own_all_clear_only_under_its_option() {
    let (mut sim, t, citizen, _) = alarm_sim();
    sim.cities.nation[0].human = true;
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let inside = sim.init_unit(0, citizen, tile_pos(36, 36));
    sim.go_inside(inside, b);
    sim.cities.cities[c].alarm = true;
    let o = i64::from(sim.buildings[b].index);
    let due200 = (1000..1200).find(|f| (f + 100 + o) % 200 == 0).unwrap();
    let due60 = (1000..1200)
        .find(|f| (f + 100 + o) % 60 == 0 && (f + 100 + o) % 200 != 0)
        .unwrap();
    sim.city_all_clear_due(b, c, due200);
    assert!(sim.cities.cities[c].alarm, "no option: no test");
    let mut opts = sim.leader_options(0);
    opts.flags |= 0x20;
    if sim.roster.leader_options.is_empty() {
        sim.roster.leader_options.resize(1, Default::default());
    }
    sim.roster.leader_options[0] = opts;
    sim.city_all_clear_due(b, c, due60);
    assert!(sim.cities.cities[c].alarm, "a human's phase is 200, not 60");
    sim.city_all_clear_due(b, c, due200);
    assert!(!sim.cities.cities[c].alarm, "the option's all-clear");
    assert_eq!(sim.units[inside].inside, None);
}

/// **The bell takes a gather building's Citizens however far they stand**
/// (item 4549, `docs/GOLDEN.md` §49; `Group::action_alarm@0070ec30`'s
/// building arm, whose chain walk returns from `member` at `70f78e`: a
/// `Build` on a circle cell's chain answers vslot `+8` 0 and `+0x1c` 1,
/// so the bell asks its type's `+0x90`, `is_gather_type`, and walks
/// `gather_down` from `+0x70` through each member's `+0x92`, no distance
/// test). The 2017 sample's 6113: computer
/// 2's bell takes `2/11` and `2/14`, gathering at `2/2001` 21 tiles out.
///
/// Made to fail with the building arm's chain off (`data_first_unit` −1),
/// and with `data_type_slot90` answering no.
#[test]
fn the_bell_takes_a_gather_building_s_citizens_however_far() {
    use crate::orders::{Body, index};
    let (mut sim, t, citizen, _) = alarm_sim();
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let farm = sim.place_building(0, t.farm, tile_pos(44, 32)).unwrap();
    finish(&mut sim, farm);
    assert!(sim.is_gather_type(farm));
    let far = sim.init_unit(0, citizen, tile_pos(60, 60));
    let alone = sim.init_unit(0, citizen, tile_pos(60, 62));
    // The chain's head, as `Build::add_gatherer@0062f640` writes it
    // (`docs/ORDERS.md` §6.1); the bell reads the chain and nothing else.
    sim.buildings[farm].gather_head = Some(far);
    let r = sim.radius_of(c);
    let (ft, ct) = (sim.units[far].pos.tile(), sim.cities.cities[c].pos.tile());
    assert!(
        crate::world::vector_dist((ft.x - ct.x).abs(), (ft.y - ct.y).abs()) > r,
        "past the radius"
    );

    sim.action_alarm(0, &[b]);
    assert!(sim.cities.cities[c].alarm, "city_flags | 0x40");
    let kinds: Vec<u8> = sim.units[far].orders.iter().map(|o| o.index()).collect();
    assert_eq!(kinds[0], index::GARRISON, "in front: {kinds:?}");
    assert!(
        sim.units[far]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Garrison { building, search: true } if building == b))
    );
    assert!(
        sim.units[alone].orders.is_empty(),
        "past the radius, on no chain"
    );
}

/// **A Citizen struck rings its city's bell, and only a computer's, once**
/// (item 3984, `docs/AI.md` §416; `Object::take_damage@00652020:176`-`:214`,
/// [`Sim::peasant_alarm`]): run1075's 2072, where the first of `1/2033`'s
/// four repairers to take the Battleship's spill sends every Citizen in the
/// city's radius to garrison. A human's Citizen, a computer under
/// difficulty 2, a Militia, a Citizen outside every city's radius and a
/// city whose bell is already rung ring nothing — the last does not sound
/// the all-clear, which a second `action_alarm` would.
///
/// Made to fail with the human gate dropped, with the difficulty gate at
/// `< 1`, and with the bell gate dropped.
#[test]
fn a_citizen_struck_rings_its_city_s_bell_and_only_a_computer_s_once() {
    use crate::orders::{Body, index};
    let fresh = || {
        let (mut sim, t, citizen, militia) = alarm_sim();
        // `ObjectData::is_peasant`: the type's `+0x4` is `0x32`.
        sim.tables.unit_types[citizen].worker = crate::orders::Worker::Citizen;
        let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
        sim.cities.nation[0].human = false;
        sim.ai.lobby.difficulty = 2;
        let near = sim.init_unit(0, citizen, tile_pos(38, 32));
        let other = sim.init_unit(0, citizen, tile_pos(34, 30));
        let far = sim.init_unit(0, citizen, tile_pos(60, 60));
        let m = sim.init_unit(0, militia, tile_pos(36, 36));
        (sim, b, c, near, other, far, m)
    };
    let garrisoning = |sim: &Sim, u: usize, b: usize| {
        matches!(sim.units[u].orders.front().map(|o| o.body.clone()),
            Some(Body::Garrison { building, search: true }) if building == b)
    };

    let (mut sim, b, c, near, other, _, _) = fresh();
    sim.peasant_alarm(near);
    assert!(sim.cities.cities[c].alarm, "the bell");
    assert!(bell_group_seated(&sim, 0, b), "the bell's group is pushed");
    assert!(garrisoning(&sim, near, b), "{:?}", sim.units[near].orders);
    assert!(garrisoning(&sim, other, b), "every Citizen in the radius");
    // A second blow: the bell is rung, nothing toggles.
    sim.peasant_alarm(other);
    assert!(sim.cities.cities[c].alarm, "no all-clear from a blow");
    assert!(garrisoning(&sim, other, b));

    let (mut sim, _, c, near, other, _, _) = fresh();
    sim.cities.nation[0].human = true;
    sim.peasant_alarm(near);
    assert!(
        !sim.cities.cities[c].alarm,
        "a human's Citizen rings nothing"
    );
    assert!(
        sim.units[other]
            .orders
            .iter()
            .all(|o| o.index() != index::GARRISON)
    );

    let (mut sim, _, c, near, _, _, _) = fresh();
    sim.ai.lobby.difficulty = 1;
    sim.peasant_alarm(near);
    assert!(!sim.cities.cities[c].alarm, "get_diff > 1");

    let (mut sim, _, c, _, _, far, m) = fresh();
    sim.peasant_alarm(m);
    assert!(!sim.cities.cities[c].alarm, "a Militia is no peasant");
    sim.peasant_alarm(far);
    assert!(!sim.cities.cities[c].alarm, "outside every city");
}

/// **An attrition blow rings a Citizen's city bell too** (item 4571,
/// `docs/RECGAME.md` §12.3): `Unit::suffer_attrition@005e1a10`'s hurt is
/// `Object::take_damage` with `param_5` 1, and the peasant arm
/// (`:176`–`:214`) reads no `param_5`. run1787's 4340: who=1's Citizen
/// `1/84` bleeds inside its own city 10, bell clear, and theirs seats the
/// city building alone, raises the bell and sends `1/84` to garrison. A
/// human's Citizen bleeding rings nothing.
///
/// Made to fail with the hurt's `peasant_alarm` call dropped.
#[test]
fn an_attrition_blow_on_a_computer_citizen_rings_its_city_s_bell() {
    use crate::orders::Body;
    let fresh = |human: bool| {
        let (mut sim, t, citizen, _) = alarm_sim();
        sim.tables.unit_types[citizen].worker = crate::orders::Worker::Citizen;
        let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
        sim.cities.nation[0].human = human;
        sim.ai.lobby.difficulty = 2;
        let near = sim.init_unit(0, citizen, tile_pos(38, 32));
        let other = sim.init_unit(0, citizen, tile_pos(34, 30));
        (sim, b, c, near, other)
    };
    let garrisoning = |sim: &Sim, u: usize, b: usize| {
        matches!(sim.units[u].orders.front().map(|o| o.body.clone()),
            Some(Body::Garrison { building, search: true }) if building == b)
    };

    let (mut sim, b, c, near, other) = fresh(false);
    let before = sim.units[near].health;
    let tick = sim.suffer_attrition(near, 4340);
    assert!(!tick.killed, "one tick, alive");
    assert!(
        sim.units[near].health < before || sim.units[near].damage_frac != 0,
        "the blow landed"
    );
    assert!(sim.cities.cities[c].alarm, "city_flags | 0x40");
    assert!(bell_group_seated(&sim, 0, b), "the bell's group is pushed");
    assert!(garrisoning(&sim, near, b), "{:?}", sim.units[near].orders);
    assert!(garrisoning(&sim, other, b), "every Citizen in the radius");

    let (mut sim, _, c, near, _) = fresh(true);
    let _ = sim.suffer_attrition(near, 4340);
    assert!(
        !sim.cities.cities[c].alarm,
        "a human's Citizen bleeding rings nothing"
    );
}

/// **A killing blow's Citizen takes its own place in the bell's ten**
/// (item 5213, `docs/RECGAME.md` §93): `Object::take_damage@00652020`
/// rings the bell (`:176`–`:214`) before its kill arm closes the victim,
/// and the bell's cell walk asks each object for vslot `+0x8`,
/// `SubObjectData::is_active@0046cda0`, `flags & 1`, not its hit points.
/// The dying Citizen therefore counts against the city's garrison limit.
/// Row 95's 4170 (run2403): the nuke kills who 7's `7/36` inside city 16,
/// theirs' bell fills its ten with `7/36` among them and never reaches
/// `7/7`. With `limit` other Citizens in the radius, the blow (and the
/// attrition tick, the same arm) sends `limit − 1` of them.
///
/// Made to fail with the health written before the bell, on each caller.
#[test]
fn a_killing_blow_s_citizen_takes_its_own_place_in_the_bell_s_ten() {
    use crate::combat::{Obj, Taken};
    use crate::orders::Body;
    let fresh = || {
        let (mut sim, t, citizen, _) = alarm_sim();
        sim.tables.unit_types[citizen].worker = crate::orders::Worker::Citizen;
        let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
        sim.cities.nation[0].human = false;
        sim.ai.lobby.difficulty = 2;
        // The victim on the city's own cell, the first the walk reads.
        let victim = sim.init_unit(0, citizen, tile_pos(35, 35));
        let limit = sim.garrison_limit(b);
        assert!(limit > 1, "a city that holds Citizens: {limit}");
        let others: Vec<usize> = (0..limit)
            .map(|k| sim.init_unit(0, citizen, tile_pos(44 + k % 4, 30 + k / 4)))
            .collect();
        let enemy = sim.init_unit(1, citizen, tile_pos(36, 36));
        (sim, b, c, victim, others, enemy, limit)
    };
    let sent = |sim: &Sim, others: &[usize], b: usize| {
        others
            .iter()
            .filter(|&&u| {
                matches!(sim.units[u].orders.front().map(|o| o.body.clone()),
                    Some(Body::Garrison { building, search: true }) if building == b)
            })
            .count() as i32
    };

    // The blow.
    let (mut sim, b, c, victim, others, enemy, limit) = fresh();
    sim.units[victim].health = 1;
    let taken = sim.do_damage(
        Obj::Unit(enemy),
        Obj::Unit(victim),
        crate::movement::Angle(0),
        false,
        0x1000,
        true,
        false,
        4170,
    );
    assert!(matches!(taken, Some(Taken::Died { .. })), "{taken:?}");
    assert!(sim.cities.cities[c].alarm, "the bell");
    assert_eq!(
        sent(&sim, &others, b),
        limit - 1,
        "the dying Citizen holds one of the {limit} places"
    );

    // The attrition tick that kills.
    let (mut sim, b, c, victim, others, _, limit) = fresh();
    sim.units[victim].health = 1;
    let tick = sim.suffer_attrition(victim, 4170);
    assert!(tick.killed, "the tick kills");
    assert!(sim.cities.cities[c].alarm, "the bell");
    assert_eq!(
        sent(&sim, &others, b),
        limit - 1,
        "the bleeding Citizen holds one of the {limit} places"
    );
}

/// The bell's group seated on `who`'s pool (`Groups::push_group(who, g,
/// 1)` in both of `Object::take_damage@00652020`'s arms, item 4440): the
/// slot `last_group` names holds `[b]` alone, a building group.
fn bell_group_seated(sim: &Sim, who: crate::Player, b: usize) -> bool {
    let s = sim.orders.last_group[who as usize];
    sim.orders
        .pushed
        .iter()
        .any(|x| x.who == who && x.state.pool == Some(s) && x.state.buildings && x.builds == [b])
}

/// **A Citizen or a Militia marks a struck building under attack only from
/// its own territory** (item 5294, `docs/RECGAME.md` §159;
/// `Object::take_damage@00652020:217`–`:243`): row 101 of the twenty-ninth,
/// where who 0's Citizen 0/83 strikes who 3's Large City 3/2000 on 19,583
/// in who 3's land and the original leaves `build_masks` at 0x1000. A
/// Citizen (type 0x32) or a unit that `is(MILITIA 0x42)` sets `+0x60 |=
/// 0x30` only when the cell under the building is its own player's; any
/// other attacker sets it wherever it stands. The city's `0xe` is written
/// either way.
///
/// Made to fail with the arm cut away: every foreign blow latched.
#[test]
fn a_citizen_or_militia_marks_a_struck_building_only_from_its_own_territory() {
    use crate::world::Owner;
    let blow = combat::Sixteenths { whole: 1, frac: 0 };
    let struck = |attacker: usize, land: Player| {
        let (mut sim, kinds, _) = untargeted_sim();
        let t = install_types(&mut sim);
        let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
        let cell = sim.buildings[b].pos.cell();
        sim.world.set_owner(cell, Owner::Player(land), Owner::None);
        let att = sim.init_unit(1, kinds[attacker], tile_pos(40, 40));
        sim.damage_building(b, blow, Some(Obj::Unit(att)), 100, false);
        let cd = &sim.cities.cities[c];
        assert!(
            cd.no_heal && cd.attacking && cd.ever_attacked,
            "the city's 0xe is written either way"
        );
        sim.buildings[b].under_attack
    };
    let (citizen, militia, foot) = (0, 1, 3);
    assert_eq!(struck(citizen, 0), 0, "a Citizen in the victim's land");
    assert_eq!(struck(militia, 0), 0, "a Militia in the victim's land");
    assert_eq!(struck(citizen, 1), 0x3, "a Citizen in its own land");
    assert_eq!(struck(militia, 1), 0x3, "a Militia in its own land");
    assert_eq!(struck(foot, 0), 0x3, "any other attacker, anywhere");
}

/// **A city struck rings its own bell, a computer's, once** (item 4359,
/// `Object::take_damage@00652020:255`-`:282`, [`Sim::city_struck_alarm`]):
/// the 2017 sample's 2887, where the person's units strike computer 4's
/// capital and its Citizens walk to garrison. A blow across owners on the
/// city's own building rings it and sends the Citizen in its radius to
/// garrison; a human's city, a computer under difficulty 2, attrition, a
/// blow from its own side and the city's other building (a Barracks, whose
/// `flags & 0x20` is clear) ring nothing; a rung bell is not toggled.
#[test]
fn a_city_struck_rings_its_own_bell_and_only_a_computer_s_once() {
    let fresh = || {
        let (mut sim, t, citizen, militia) = alarm_sim();
        sim.tables.unit_types[citizen].worker = crate::orders::Worker::Citizen;
        let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
        sim.cities.nation[0].human = false;
        sim.ai.lobby.difficulty = 2;
        let near = sim.init_unit(0, citizen, tile_pos(38, 32));
        let att = sim.init_unit(1, militia, tile_pos(40, 40));
        let mine = sim.init_unit(0, militia, tile_pos(40, 40));
        (sim, t, b, c, near, att, mine)
    };
    let blow = combat::Sixteenths { whole: 5, frac: 0 };
    let garrisoning = |sim: &Sim, u: usize| {
        sim.units[u]
            .orders
            .iter()
            .any(|o| o.index() == crate::orders::index::GARRISON)
    };

    let (mut sim, _, b, c, near, att, _) = fresh();
    assert!(!sim.cities.cities[c].alarm);
    sim.damage_building(b, blow, Some(Obj::Unit(att)), 100, false);
    assert!(sim.cities.cities[c].alarm, "the bell");
    assert!(garrisoning(&sim, near), "{:?}", sim.units[near].orders);
    assert!(bell_group_seated(&sim, 0, b), "the bell's group is pushed");
    sim.damage_building(b, blow, Some(Obj::Unit(att)), 101, false);
    assert!(sim.cities.cities[c].alarm, "no all-clear from a blow");

    let (mut sim, _, b, c, near, att, _) = fresh();
    sim.cities.nation[0].human = true;
    sim.damage_building(b, blow, Some(Obj::Unit(att)), 100, false);
    assert!(!sim.cities.cities[c].alarm, "a human's city rings nothing");
    assert!(!garrisoning(&sim, near));
    assert!(!bell_group_seated(&sim, 0, b), "nor pushes a group");

    let (mut sim, _, b, c, _, att, _) = fresh();
    sim.ai.lobby.difficulty = 1;
    sim.damage_building(b, blow, Some(Obj::Unit(att)), 100, false);
    assert!(!sim.cities.cities[c].alarm, "get_diff > 1");

    let (mut sim, _, b, c, _, att, mine) = fresh();
    sim.damage_building(b, blow, Some(Obj::Unit(att)), 100, true);
    assert!(!sim.cities.cities[c].alarm, "attrition rings nothing");
    sim.damage_building(b, blow, Some(Obj::Unit(mine)), 100, false);
    assert!(!sim.cities.cities[c].alarm, "nor its own side's blow");

    let (mut sim, t, _, c, _, att, _) = fresh();
    let other = sim
        .place_building(0, t.barracks, tile_pos(24, 40))
        .unwrap_or_else(|e| panic!("the barracks should place: {e:?}"));
    finish(&mut sim, other);
    assert_eq!(
        sim.buildings[other].city,
        Some(c),
        "the barracks is the city's"
    );
    sim.damage_building(other, blow, Some(Obj::Unit(att)), 100, false);
    assert!(
        !sim.cities.cities[c].alarm,
        "the city's other building: flags & 0x20 clear"
    );
}

/// **A city's gather building struck rings the city's bell** (item 4726,
/// `docs/RECGAME.md` §12.3; `Object::take_damage@00652020:266`-`:282`): the
/// arm asks the struck building's type vslot `+0x90`,
/// `Type::is_gather_type`, before its own `flags & 0x20`, so a Farm of the
/// city rings it, and the group seated is the city's building, not the
/// Farm. The press sets the economy's dirty bit (`0070ed27`) first.
/// run1784's 3753: `2/273` strikes `1/2044`, a gather building of who=1's
/// city `1/2043`; theirs seats `[1/2043]` in who=1's slot 3.
///
/// Made to fail with the arm asking `building_is_city` alone.
#[test]
fn a_city_s_gather_building_struck_rings_the_city_s_bell() {
    let (mut sim, t, citizen, militia) = alarm_sim();
    sim.tables.unit_types[citizen].worker = crate::orders::Worker::Citizen;
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    sim.cities.nation[0].human = false;
    sim.ai.lobby.difficulty = 2;
    let farm = sim.place_building(0, t.farm, tile_pos(44, 32)).unwrap();
    finish(&mut sim, farm);
    assert!(sim.is_gather_type(farm) && !sim.building_is_city(farm));
    assert_eq!(sim.buildings[farm].city, Some(c), "the farm is the city's");
    let near = sim.init_unit(0, citizen, tile_pos(38, 32));
    let att = sim.init_unit(1, militia, tile_pos(40, 40));
    sim.economy.ledgers[0].dirty = false;
    let blow = combat::Sixteenths { whole: 5, frac: 0 };
    sim.damage_building(farm, blow, Some(Obj::Unit(att)), 100, false);
    assert!(sim.cities.cities[c].alarm, "the city's bell");
    assert!(bell_group_seated(&sim, 0, b), "the city's building, alone");
    assert!(!bell_group_seated(&sim, 0, farm), "not the farm");
    assert!(sim.economy.ledgers[0].dirty, "the press's 0x2000000");
    assert!(
        sim.units[near]
            .orders
            .iter()
            .any(|o| o.index() == crate::orders::index::GARRISON),
        "{:?}",
        sim.units[near].orders
    );
}

/// **A peasant alarm sends each selected Citizen to the nearest building
/// it can garrison, however far** (item 3916, `docs/GOLDEN.md` §163;
/// `Group::action_alarm_peasant@006fd980`, run1510c): the search's range is
/// −1, so a Citizen thirty tiles off still takes a `GARRISONORDER`, at the
/// head, `search` 1, the action bit; a walk it holds stays behind; a
/// Militia is not a `0x32`/`0x33` and takes nothing; a second press drops
/// the garrison it already holds as its action (`0x1a`) and lays one; each
/// order marks the economy dirty.
///
/// Made to fail with the search bounded at `0x200`, with the drop loop on
/// `GATHER`, and with the order at `QUEUE_LAST`.
#[test]
fn a_peasant_alarm_sends_each_citizen_to_the_nearest_garrison_however_far() {
    use crate::orders::{Body, MoveKind, QueuePos, index};
    let (mut sim, t, citizen, militia) = alarm_sim();
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let far = sim.init_unit(0, citizen, tile_pos(62, 62));
    let walker = sim.init_unit(0, citizen, tile_pos(40, 32));
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    sim.add_move_order(
        walker,
        tile_pos(44, 36),
        MoveKind::MoveTo,
        QueuePos::New,
        true,
    );
    sim.economy.ledgers[0].dirty = false;
    let mut g = crate::groups::group::Group::stack(0);
    for u in [far, walker, m] {
        sim.group_add(&mut g, u);
    }
    assert!(sim.push_group(&mut g, true));
    sim.action_alarm_peasant(&g);
    for u in [far, walker] {
        assert!(
            matches!(
                sim.units[u].orders.front().map(|o| (o.flags & crate::orders::flag::ACTION != 0, o.body.clone())),
                Some((true, Body::Garrison { building, search: true })) if building == b
            ),
            "{u}: {:?}",
            sim.units[u].orders
        );
    }
    let kinds: Vec<u8> = sim.units[walker].orders.iter().map(|o| o.index()).collect();
    assert!(kinds.contains(&index::MOVE_TO), "the walk kept: {kinds:?}");
    assert!(sim.units[m].orders.is_empty(), "a Militia takes nothing");
    assert!(
        sim.economy.ledgers[0].dirty,
        "the order marks the economy dirty"
    );

    let mut again = crate::groups::group::Group::stack(0);
    sim.group_add(&mut again, far);
    assert!(sim.push_group(&mut again, true));
    sim.action_alarm_peasant(&again);
    let n = sim.units[far]
        .orders
        .iter()
        .filter(|o| o.index() == index::GARRISON)
        .count();
    assert_eq!(
        n, 1,
        "the held garrison dropped: {:?}",
        sim.units[far].orders
    );
}

/// **`come_out`'s tail, as `0x617c10` has it** (twenty-fourth pass, group
/// 15; A9 rows 24 and 29): a computer's captain runs the same wipe a member
/// does — its queued orders go — where a human's keeps them; and the city
/// flag after an exit is cleared for a human's city only, and not while a
/// unit of its owner holds a `GARRISON` on the container.
#[test]
fn a_computer_captain_comes_out_clean_and_the_city_flag_waits_for_a_human() {
    use crate::orders::{Body, MoveKind, QueuePos};
    for human in [false, true] {
        let (mut sim, t, _, militia) = alarm_sim();
        sim.cities.nation[0].human = human;
        let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
        let m = sim.init_unit(0, militia, tile_pos(36, 36));
        sim.go_inside(m, b);
        sim.add_move_order(m, tile_pos(50, 50), MoveKind::MoveTo, QueuePos::New, true);
        sim.cities.cities[c].alarm = true;
        assert!(sim.come_out(m));
        assert_eq!(
            sim.units[m].orders.is_empty(),
            !human,
            "human {human}: a computer's captain wipes its orders"
        );
        assert_eq!(
            sim.cities.cities[c].alarm, !human,
            "human {human}: only a human's city flag clears"
        );
    }
    // A human's city whose last garrison leaves while a citizen is on its
    // way in keeps the flag.
    let (mut sim, t, citizen, militia) = alarm_sim();
    sim.cities.nation[0].human = true;
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let walker = sim.init_unit(0, citizen, tile_pos(40, 32));
    sim.add_garrison_order(walker, b, false, QueuePos::New, true);
    assert!(
        sim.units[walker]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Garrison { building, .. } if building == b))
    );
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    sim.go_inside(m, b);
    sim.cities.cities[c].alarm = true;
    assert!(sim.come_out(m));
    assert!(
        sim.cities.cities[c].alarm,
        "an inbound GARRISON holds the flag"
    );
}

/// **`come_out`'s inbound walk counts workers alone** (item 5479, the
/// ledger's A-14; `Unit::come_out@00617c10:673`-`:680`): the walk over the
/// owner's units for a `GARRISON` action on the container asks each one
/// `field_0x8 & 1` and `ObjectData::is_worker` (`0x32`..`0x35`) before it
/// reads the action. A human's soldier walking in when the city's last
/// rider comes out does not hold the flag; a Citizen does.
///
/// Made to fail first on the base, which asked `alive()` and no kind: the
/// flag stayed up with the soldier inbound.
#[test]
fn the_alarm_clears_with_a_soldier_inbound_and_stays_with_a_citizen_inbound() {
    use crate::orders::QueuePos;
    for worker in [false, true] {
        let (mut sim, t, citizen, militia) = alarm_sim();
        sim.cities.nation[0].human = true;
        let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
        let walker = sim.init_unit(0, if worker { citizen } else { militia }, tile_pos(40, 32));
        assert_eq!(sim.is_worker(walker), worker);
        sim.add_garrison_order(walker, b, false, QueuePos::New, true);
        let m = sim.init_unit(0, militia, tile_pos(36, 36));
        sim.go_inside(m, b);
        sim.cities.cities[c].alarm = true;
        assert!(sim.come_out(m));
        assert_eq!(
            sim.cities.cities[c].alarm, worker,
            "worker {worker}: only a worker inbound holds the flag"
        );
    }
}

/// **A unit put on a point with `param_3` takes `last` there** (item
/// 4449): `Guy::set_new_location(…, 1)` (`005d86f0:66`–`70`) copies the
/// point into `last_x`/`last_y`, and `Unit::come_out@00617c10:518` places
/// with `set_new_location(spot, 1, 1)`. A unit that walked in comes out
/// with `last` on its exit, not on the door; a re-seat through
/// [`Sim::set_new_location`] with the guys moves it again, and one without
/// leaves it.
#[test]
fn a_unit_out_of_its_building_takes_last_on_its_exit() {
    let (mut sim, t, _, militia) = alarm_sim();
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let door = tile_pos(36, 36);
    let m = sim.init_unit(0, militia, door);
    let angle = sim.units[m].movement.facing;
    sim.units[m].guys[0].last = Some((door, angle));
    sim.go_inside(m, b);
    assert!(sim.come_out(m));
    let exit = sim.units[m].pos;
    assert_ne!(exit, door, "the exit is a ring spot, not the door");
    assert_eq!(
        sim.units[m].guys[0].last.map(|(at, _)| at),
        Some(exit),
        "come_out's set_new_location(spot, 1, 1) copies the spot into last"
    );
    let seat = tile_pos(40, 40);
    sim.set_new_location(m, seat, true);
    assert_eq!(sim.units[m].guys[0].last.map(|(at, _)| at), Some(seat));
    sim.set_new_location(m, tile_pos(44, 44), false);
    assert_eq!(
        sim.units[m].guys[0].last.map(|(at, _)| at),
        Some(seat),
        "without param_3 no figure is moved, and last stays"
    );
}

/// **A city takes its owner's first dead slot, not anyone's** (twenty-fourth
/// pass, group 20; A5 #11): `Cities::init_city` has one list per leader, so a
/// leader's cities sort the same after any capture. Another leader's dead
/// record is left where it is.
#[test]
fn a_new_city_reuses_only_its_owner_s_dead_slot() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, c0) = city_at(&mut sim, &t, 0, 20, 20);
    let (b1, c1) = city_at(&mut sim, &t, 1, 50, 50);
    assert_ne!(c0, c1);
    sim.close_building(b0, false);
    sim.close_building(b1, false);
    assert!(!sim.cities.cities[c0].alive && !sim.cities.cities[c1].alive);
    // A person who lost a city waits 75 frames for the next (`0x2d`).
    sim.frame += 75;
    let (_, again) = city_at(&mut sim, &t, 1, 50, 20);
    assert_eq!(again, c1, "player 1 takes its own dead slot, not the first");
    let (_, back) = city_at(&mut sim, &t, 0, 20, 50);
    assert_eq!(back, c0, "and player 0 its own");
}

/// **`Build::process`'s order, per building, in object-number order**
/// (twenty-fourth pass, group 18; A8 rows 20, 21, 22 and 27): head, the
/// tower, `do_queue`, the gather re-entries, then the city block and the road
/// replan — one building at a time, each leader's by object number and then
/// the walls, not the `Vec`'s creation order.
#[test]
fn the_building_walk_is_per_building_in_object_order() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    // Created high-numbered first, then a lower number of the same leader,
    // then another leader's.
    let (hi, _) = city_at(&mut sim, &t, 1, 50, 50);
    let (own, _) = city_at(&mut sim, &t, 0, 20, 20);
    let lo = sim.place_building(0, t.farm, tile_pos(28, 20)).unwrap();
    sim.buildings[own].index = 2000;
    sim.buildings[hi].index = 2007;
    sim.buildings[lo].index = 2001;
    sim.trace.building_log.clear();
    sim.tick();
    let steps: Vec<(usize, &str)> = sim
        .trace
        .building_log
        .iter()
        .copied()
        .filter(|(b, _)| *b == hi || *b == lo)
        .collect();
    // Leader 0's building first, whole, and only then leader 1's.
    let names: Vec<&str> = steps.iter().map(|s| s.1).collect();
    assert_eq!(steps.first().map(|s| s.0), Some(lo), "{steps:?}");
    let first_hi = steps.iter().position(|s| s.0 == hi).expect("walked");
    assert!(steps[..first_hi].iter().all(|s| s.0 == lo), "{steps:?}");
    let of = |b: usize| -> Vec<&str> { steps.iter().filter(|s| s.0 == b).map(|s| s.1).collect() };
    for b in [hi, lo] {
        let seq = of(b);
        let order = ["head", "tower", "queue", "gather", "tail"];
        let mut at = 0;
        for step in &seq {
            let k = order.iter().position(|o| o == step).unwrap();
            assert!(k >= at, "{step} out of order in {seq:?}");
            at = k;
        }
        assert!(seq.contains(&"queue"), "{seq:?}");
        // A site (the farm) goes no further than its queue and gather step;
        // a finished city reaches the tail.
        assert_eq!(seq.contains(&"tail"), b == hi, "{seq:?}");
    }
    let _ = names;
}

/// **A unit comes out with the body's speeds it froze at the door**
/// (item 1167, `docs/GOLDEN.md` §49; run430's `0/5` on 902, out of the
/// City at `avg_speed` 11 from the 15 it went in with). `set_new_location
/// (·, ·, 1, 1)` moves the guys and writes neither speed.
///
/// Made to fail with the body rebuilt at rest.
#[test]
fn a_unit_comes_out_with_the_speeds_it_went_in_with() {
    let (mut sim, t, _, militia) = alarm_sim();
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    sim.go_inside(m, b);
    sim.units[m].movement.body.avg_speed = 15;
    sim.units[m].movement.body.last_speed = 3;
    assert!(sim.come_out(m));
    let body = sim.units[m].movement.body;
    assert_eq!((body.avg_speed, body.last_speed), (15, 3));
    assert_eq!(
        body.pos, sim.units[m].pos,
        "and it stands where it came out"
    );
}

/// **A scholar is seated facing 0, set and not turned** (item 4253,
/// `docs/CHECKSUM.md` §25.4): `Unit::go_inside@0061a2e0`'s tail calls
/// `Unit::set_angle(0, _, 1)` (`61a547`..`61a54e`), whose third argument
/// is `Guy::set_angle@005d9010`'s snap — guy 0's `angle` and `last_angle`
/// are 0 on the seating's frame. run1597's `1/30` (a Scholar, TI 52) on
/// 7273: theirs 0 and 0, ours the newborn's 0x55555555 on both lines.
///
/// Made to fail with the seating's turn back at `unit_set_angle` (snap 0).
#[test]
fn a_scholar_is_seated_facing_north_on_its_frame() {
    use crate::movement::Angle;
    let (mut sim, t, _, militia) = alarm_sim();
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    sim.tables.unit_types[militia].worker = crate::orders::Worker::Scholar;
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    assert_eq!(sim.units[m].movement.facing, Angle::INITIAL);
    let at = sim.units[m].pos;
    sim.units[m].guys[0].last = Some((at, Angle::INITIAL));
    sim.go_inside(m, b);
    let mv = sim.units[m].movement;
    assert_eq!((mv.heading, mv.facing), (Angle(0), Angle(0)), "angle");
    assert_eq!(
        sim.units[m].guys[0].last.map(|(_, a)| a),
        Some(Angle(0)),
        "last_angle"
    );
}

/// **A scholar's seating paints its disc at its host** (item 4829,
/// `docs/COLLISION.md` §25.1): `Unit::go_inside@0061a2e0:84`'s
/// `set_new_location(host, 1, 1)` reaches `Guy::set_new_location@005d86f0`,
/// whose `CollCheck::move_unit(old, host)` asks no on-map test, so the bits
/// `remove_from_world` cleared at the old point stay clear and the host's
/// disc is set. Row 93's Scholar `1/109` (TI 52) into University `1/2050` on
/// run1799's 8180: theirs' world record 1416 holds the 3×3 round unit cell
/// (586, 378), ours held nothing. Any other unit going in paints nothing.
///
/// Made to fail with the seating's `coll_move` dropped from `Sim::go_inside`.
#[test]
fn a_scholar_seated_on_its_host_paints_its_disc_there() {
    use crate::movement::collide::ucell;
    let seat = |scholar: bool| {
        let (mut sim, t, _, militia) = alarm_sim();
        let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
        if scholar {
            sim.tables.unit_types[militia].worker = crate::orders::Worker::Scholar;
        }
        sim.tables.unit_types[militia].combat.block_radius = 48;
        let m = sim.init_unit(0, militia, tile_pos(36, 36));
        let size = sim.coll_size(m);
        assert!(size > 0, "the fixture's unit occupies the grid");
        let old = ucell(sim.units[m].pos);
        assert!(
            sim.movement.coll.get(old.x, old.y),
            "painted where it stands"
        );
        sim.go_inside(m, b);
        let host = ucell(sim.buildings[b].pos);
        let disc = |c: crate::Pos| {
            let mut n = 0;
            for dy in -size..=size {
                for dx in -size..=size {
                    n += i32::from(sim.movement.coll.get(c.x + dx, c.y + dy));
                }
            }
            n
        };
        (disc(old), disc(host), (2 * size + 1) * (2 * size + 1))
    };
    let (old, host, full) = seat(true);
    assert_eq!(old, 0, "the old disc is cleared");
    assert_eq!(host, full, "the scholar's disc stands whole at its host");
    let (old, host, _) = seat(false);
    assert_eq!((old, host), (0, 0), "a militia going in paints nothing");
}

/// **A figure that steps after its unit went inside moves the bits**
/// (item 5028, `docs/RECGAME.md` §20.5, `docs/COLLISION.md` §25.1):
/// `Guy::set_new_location@005d86f0`'s `move_unit` asks nothing of the map,
/// so a unit that garrisons in its own work with its figure a cell behind
/// it paints the new disc's far row when the figure catches up in the same
/// frame's `Guy::process`. Row 81's Supply Wagon `1/158` on 7683: theirs
/// holds unit cell (637, 436), ours held it clear.
///
/// Made to fail with [`Sim::coll_follow_off_map`] answering nothing.
#[test]
fn a_figure_catching_up_after_its_unit_went_inside_paints_its_new_row() {
    use crate::movement::collide::ucell;
    let (mut sim, t, _, militia) = alarm_sim();
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    sim.tables.unit_types[militia].combat.block_radius = 48;
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    let size = sim.coll_size(m);
    assert!(size > 0, "the fixture's unit occupies the grid");
    let old = ucell(sim.units[m].movement.body.pos);
    // The unit is a unit cell south of its figure, as `do_move` leaves a
    // walker the frame before the figure follows.
    sim.units[m].pos.y += 48;
    sim.go_inside(m, b);
    let disc = |sim: &Sim, c: crate::Pos| {
        let mut n = 0;
        for dy in -size..=size {
            for dx in -size..=size {
                n += i32::from(sim.movement.coll.get(c.x + dx, c.y + dy));
            }
        }
        n
    };
    assert_eq!(disc(&sim, old), 0, "going inside clears the disc");
    sim.process_movement(m);
    let new = ucell(sim.units[m].movement.body.pos);
    assert_eq!(
        new,
        crate::Pos::new(old.x, old.y + 1),
        "the figure caught up"
    );
    let row: i32 = (-size..=size)
        .map(|dx| i32::from(sim.movement.coll.get(new.x + dx, new.y + size)))
        .sum();
    assert_eq!(row, 2 * size + 1, "the new disc's far row is painted");
    assert_eq!(
        disc(&sim, new),
        2 * size + 1,
        "and nothing else: the clear pass found the old disc clear"
    );
}

/// **A unit comes out facing its heading** (item 4751, `docs/RECGAME.md`
/// §14.4): `Unit::come_out@00617c10:518`'s `set_new_location(spot, 1, 1)`
/// hands `param_4` to `Guy::set_angle(guy, +0x50, 1)@005d9010` on each
/// figure, which writes `angle`, `last_angle` and `des_angle` to the unit's
/// heading, and recurses into the crew. A unit that went in mid-turn
/// comes out facing its heading, its trackless crew too: run1846's General
/// `1/101` out of `1/2011` on 4384, ours facing 1757755093, theirs
/// 2110717952.
///
/// Made to fail with `come_out_place`'s no-angle arm keeping `facing`, and
/// with the tail's `last_angle` snap on guy 0 alone.
#[test]
fn a_unit_comes_out_of_its_host_facing_its_heading() {
    use crate::movement::Angle;
    let (mut sim, t, _, militia) = alarm_sim();
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    let mut crew = sim.units[m].guys[0];
    crew.follow = None;
    sim.units[m].guys.push(crew);
    sim.go_inside(m, b);
    let (heading, facing) = (Angle(2_110_717_952), Angle(1_757_755_093));
    let at = sim.units[m].pos;
    let mv = &mut sim.units[m].movement;
    mv.heading = heading;
    mv.facing = facing;
    mv.frame_facing = facing;
    for g in &mut sim.units[m].guys {
        g.last = Some((at, facing));
    }
    assert!(sim.come_out(m));
    let mv = sim.units[m].movement;
    assert_eq!(
        (mv.heading, mv.facing, mv.frame_facing),
        (heading, heading, heading),
        "the unit keeps its heading and its figure faces it"
    );
    for (k, g) in sim.units[m].guys.iter().enumerate() {
        assert_eq!(
            g.last.map(|(_, a)| a),
            Some(heading),
            "figure {k}'s last_angle"
        );
    }
}

/// **A scholar rises with its forced idle roll** (item 4500,
/// `Unit::come_out@00617c10:548`, `6187a1`..`6187b9`): a `SCHOLARS` or
/// `SCHOLARSKOREAN` unit leaving a building is given `set_anim(CHAR_DEFAULT,
/// 1, 1)`, one draw marked `Unit::come_out+0xbae`; any other unit leaves
/// without it. The 2017 sample's 5255: the captured University `1/2014`
/// ejects Scholar `1/21`, theirs' game draw 6.
///
/// Made to fail with the scholar arm dropped from `Sim::come_out`.
#[test]
fn a_scholar_rises_from_its_host_with_the_forced_idle_roll() {
    use crate::units::anim::SITE_COME_OUT_SCHOLAR;
    let rise = |scholar: bool| {
        let (mut sim, t, _, militia) = alarm_sim();
        let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
        if scholar {
            sim.tables.unit_types[militia].worker = crate::orders::Worker::Scholar;
        }
        let m = sim.init_unit(0, militia, tile_pos(36, 36));
        sim.go_inside(m, b);
        sim.trace.trace_phases = true;
        sim.trace.phase_marks.clear();
        let seed = sim.rng.seed;
        assert!(sim.come_out(m));
        let marked: Vec<u32> = sim
            .trace
            .phase_marks
            .iter()
            .filter(|(p, _)| p == SITE_COME_OUT_SCHOLAR)
            .map(|(_, w)| *w)
            .collect();
        (marked, seed, sim.rng.seed)
    };
    let (marked, before, after) = rise(true);
    assert_eq!(
        marked,
        vec![before],
        "one rising mark, on the word it drew from"
    );
    assert_ne!(before, after, "and the roll is spent");
    let (marked, before, after) = rise(false);
    assert!(marked.is_empty(), "no rising for a militia");
    assert_eq!(before, after, "and no draw");
}

/// **A captain leaving a University dirties its owner's economy** (item
/// 4817, `docs/RECGAME.md` §13.3): `Unit::come_out@00617c10` at
/// `617f0e`..`6180ea` ORs the unit's owner's `0x2000000` when the host it
/// leaves is a building (vslot `0x20`) and `is(0x1a4)` or `is(0x1a6)` —
/// whatever the unit is. Row 93's Scholar `1/109` (TI 52) leaves who=1's University `1/2010` on 7887, after who=1's reassembly
/// that frame, and theirs holds the bit to 7895.
///
/// Made to fail with `SimComeOut::set_leader_flag` empty again.
#[test]
fn a_captain_leaving_a_university_dirties_its_owner_s_economy() {
    let leave = |ident: Option<Ident>| {
        let (mut sim, t, _, militia) = alarm_sim();
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
        finish(&mut sim, b);
        let m = sim.init_unit(0, militia, tile_pos(40, 52));
        sim.go_inside(m, b);
        if let Some(ident) = ident {
            let ty = sim.add_build_type(bt(ident, None, "", 2, 2, 2000, 2000, 0));
            sim.buildings[b].ty = Some(ty);
        }
        sim.economy.ledgers[0].dirty = false;
        assert!(sim.come_out(m), "the militia comes out");
        sim.economy.ledgers[0].dirty
    };
    assert!(
        leave(Some(Ident::University)),
        "a University's leaver raises 0x2000000"
    );
    assert!(!leave(None), "a Barracks' does not");
}

/// **The garrison chain's words are the original's order** (item 4257,
/// `Object::insert_inside@00647e90`, which appends at the bottom, and
/// `Object::remove_from_inside@006480f0`, which unlinks in place):
/// the building's `inside_down` is the first captain in, each captain's
/// `inside_down` the one that entered after it (−1 at the tail) and its
/// `inside_up` the one before it (the building for the head). run1597's
/// 8281: the University 1/2018 holds 1/30 then 1/42, and the original
/// prints 2018 → 30 → 42.
///
/// Made to fail with the building's head at `garrison.last()`, and with
/// a captain's `inside_down` and `inside_up` off the building's chain.
#[test]
fn the_garrison_chain_s_words_name_the_order_of_entry() {
    let (mut sim, t, _, militia) = alarm_sim();
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let us: Vec<usize> = (0..3)
        .map(|k| sim.init_unit(0, militia, tile_pos(36 + 2 * k, 36)))
        .collect();
    for &u in &us {
        sim.go_inside(u, b);
    }
    let word = |v: &[u8], at: usize| i16::from_le_bytes([v[at], v[at + 1]]);
    let idx = |sim: &Sim, u: usize| sim.units[u].index;
    let words = |sim: &Sim, u: usize| {
        (
            word(&sim.unit_object_bytes(u, &sim.cargo_chains()), 0x28 - 0x20),
            word(&sim.unit_record_bytes(u), 0x82 - 0x48),
        )
    };
    let head = |sim: &Sim| word(&sim.object_bytes(b), 0x28 - 0x20);
    let bi = sim.buildings[b].index;
    assert_eq!(
        head(&sim),
        idx(&sim, us[0]),
        "the building names the first in"
    );
    assert_eq!(words(&sim, us[0]), (idx(&sim, us[1]), bi), "the head");
    assert_eq!(
        words(&sim, us[1]),
        (idx(&sim, us[2]), idx(&sim, us[0])),
        "the middle"
    );
    assert_eq!(words(&sim, us[2]), (-1, idx(&sim, us[1])), "the tail");
    // The middle leaves: its neighbours close over it.
    assert!(sim.come_out(us[1]));
    assert_eq!(head(&sim), idx(&sim, us[0]));
    assert_eq!(
        words(&sim, us[0]),
        (idx(&sim, us[2]), bi),
        "the head, after"
    );
    assert_eq!(
        words(&sim, us[2]),
        (-1, idx(&sim, us[0])),
        "the tail, after"
    );
    assert_eq!(words(&sim, us[1]), (-1, -1), "out of the chain");

    // A squad enters as a group between two single-figure garrisons.
    // Keep the order of its links distinct from unit allocation order.
    let squad: Vec<_> = (0..3)
        .map(|k| sim.init_unit(0, militia, tile_pos(42, 30 + 2 * k)))
        .collect();
    let (captain, wing, tail) = (squad[2], squad[0], squad[1]);
    let captain_number = i32::from(idx(&sim, captain));
    sim.units[wing].combat.captain = captain_number;
    sim.units[tail].combat.captain = captain_number;
    sim.units[captain].o_down = Some(wing);
    sim.units[wing].o_up = Some(captain);
    sim.units[wing].o_down = Some(tail);
    sim.units[tail].o_up = Some(wing);
    sim.go_inside(captain, b);
    let last = sim.init_unit(0, militia, tile_pos(46, 30));
    sim.go_inside(last, b);
    assert_eq!(words(&sim, wing), (idx(&sim, tail), idx(&sim, captain)));
    assert_eq!(words(&sim, tail), (idx(&sim, last), idx(&sim, wing)));
    assert_eq!(words(&sim, last), (-1, idx(&sim, tail)));
}

/// **A `come_out` at a unit already out moves its squad a step** (item 5744,
/// `docs/RECGAME.md` §115): `Unit::come_out@00617c10`'s first arm,
/// `get_inside` under 0 (`617d27`), sweeps the unit's own point from its
/// `block_radius` out and puts it there, then each live member the same round
/// its own. The original's own runs (`pass-1243/runner-2/{out,twice}.py`): on
/// open ground the spot is the unit cell 48 due south, its centre; a member asked hands on to its
/// captain; the unit asked has its orders closed, a person's members keep
/// theirs and a computer's do not; a member dead in the chain ends the walk
/// (`61876e`); and a second package moves the unit a second step.
///
/// Made to fail on the base, where nobody moved: 0 of 9 (rows 2084 and 2085 came after).
#[test]
fn a_come_out_ashore_moves_the_squad() {
    let (mut sim, _, citizen, militia) = alarm_sim();
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let ty = sim.tables.unit_types[militia].type_index;
    for t in [citizen, militia] {
        sim.tables.unit_types[t].combat.block_radius = 48;
    }
    let mut squad = |who: Player, y: i32| {
        let us: Vec<usize> = (0..3)
            .map(|k| sim.init_unit(who, militia, Pos::new(9624 + 960 * k, y)))
            .collect();
        let captain = i32::from(sim.units[us[0]].index);
        for w in us.windows(2) {
            sim.units[w[0]].o_down = Some(w[1]);
            sim.units[w[1]].o_up = Some(w[0]);
        }
        for &u in &us {
            sim.units[u].combat.captain = captain;
            sim.add_move_order(
                u,
                Pos::new(11880, y),
                crate::orders::MoveKind::MoveTo,
                crate::orders::QueuePos::New,
                true,
            );
        }
        us
    };
    let (mine, theirs, broken) = (squad(0, 2424), squad(1, 4824), squad(0, 7224));
    let lone = sim.init_unit(0, citizen, Pos::new(9624, 9624));
    // Rows 2084 and 2085 on 2,465, each place under this world's width: the
    // spot is the centre of the unit cell the candidate falls in.
    let row_2084 = sim.init_unit(0, militia, Pos::new(401, 9617));
    let row_2085 = sim.init_unit(0, citizen, Pos::new(2400, 9600));
    sim.units[broken[1]].health = 0;
    let at = |sim: &Sim, us: &[usize]| us.iter().map(|&u| sim.units[u].pos).collect::<Vec<_>>();
    let held = |sim: &Sim, us: &[usize]| {
        us.iter()
            .map(|&u| sim.units[u].orders.len())
            .collect::<Vec<_>>()
    };
    let mut moved = 0;
    let mut wrong = Vec::new();
    // Who is asked, whose places are read, their steps and the orders left.
    for (what, asked, us, steps, left) in [
        (
            "a person's captain",
            mine[0],
            &mine,
            [1, 1, 1],
            vec![0, 1, 1],
        ),
        (
            "a computer's member",
            theirs[1],
            &theirs,
            [1, 1, 1],
            vec![0, 0, 0],
        ),
        (
            "a dead member",
            broken[0],
            &broken,
            [1, 0, 0],
            vec![0, 1, 1],
        ),
        ("a Citizen", lone, &vec![lone], [1, 0, 0], vec![0]),
        ("the Citizen again", lone, &vec![lone], [1, 0, 0], vec![0]),
        (
            "row 2084's soldier",
            row_2084,
            &vec![row_2084],
            [1, 0, 0],
            vec![0],
        ),
        (
            "row 2085's Citizen",
            row_2085,
            &vec![row_2085],
            [1, 0, 0],
            vec![0],
        ),
    ] {
        let was = at(&sim, us);
        let want: Vec<Pos> = was
            .iter()
            .zip(steps)
            .map(|(p, k)| {
                if k == 0 {
                    return *p;
                }
                let cell = |v: i32| v.div_euclid(48) * 48 + 24;
                Pos::new(cell(p.x), cell(p.y + 48))
            })
            .collect();
        let (who, o, uid) = {
            let u = &sim.units[asked];
            (u.owner, u.index, u.uid)
        };
        assert!(sim.process_come_out(who, o, uid), "{what}: the uid holds");
        let got = (at(&sim, us), held(&sim, us));
        moved += got.0.iter().zip(&was).filter(|(a, b)| a != b).count();
        if got != (want.clone(), left.clone()) {
            wrong.push(format!("{what}: {got:?}, theirs {:?}", (want, left)));
        }
        for &u in us {
            // `set_new_location(·, ·, 1, 1)`: the figure stands with its unit.
            assert_eq!(sim.units[u].movement.body.pos, sim.units[u].pos, "{what}");
        }
    }
    assert!(
        wrong.is_empty(),
        "type {ty}, {moved} moved of 11:\n{}",
        wrong.join("\n")
    );
}

/// **The two inside `who` bytes are stored, and only a chain's next entry
/// or exit writes them** (item 5688, `docs/RECGAME.md` §276):
/// `Object::insert_inside@00647e90` gives the chain's bottom the newcomer's
/// `who` and the newcomer the bottom's; `Object::remove_from_inside@
/// 006480f0` hands the leaver's own two on and leaves them on it. Row
/// 2059's 3,218: slot 1's capital, six of slot 0's figures in it, trains
/// `1/82`; theirs reads `0/27` `inside_down_who` 1 and `1/82`
/// `inside_up_who` 0, where ours read each owner. The cells after the birth
/// are the original's own run (`train`, then the six out; the six out with
/// no train; a unit into its own capital and out).
///
/// Made to fail on the bytes derived off the live link, and with either
/// store of the two functions taken out.
#[test]
fn a_birth_behind_an_ally_keeps_his_who() {
    let stage = || {
        let (mut sim, t, _, militia) = alarm_sim();
        let (host, _) = city_at(&mut sim, &t, 1, 32, 32);
        let (own, _) = city_at(&mut sim, &t, 0, 50, 50);
        sim.leaders.allied[0][1] = true;
        sim.leaders.allied[1][0] = true;
        let us: Vec<usize> = (0..2)
            .map(|k| sim.init_unit(0, militia, tile_pos(36 + 2 * k, 36)))
            .collect();
        for &u in &us {
            sim.go_inside(u, host);
        }
        (sim, host, own, militia, us)
    };
    // `inside_down_who` (`+0x3e`) and `inside_up_who` (`+0xb4`).
    let down = |sim: &Sim, u: usize| sim.unit_object_bytes(u, &sim.cargo_chains())[0x3e - 0x20];
    let up = |sim: &Sim, u: usize| sim.unit_record_bytes(u)[0xb4 - 0x48];
    let head = |sim: &Sim, b: usize| sim.object_bytes(b)[0x3e - 0x20];

    let (mut sim, host, own, militia, us) = stage();
    assert_eq!(head(&sim, host), 0, "the capital names its guest's seat");
    assert_eq!((down(&sim, us[0]), up(&sim, us[0])), (0, 1), "the head");
    assert_eq!((down(&sim, us[1]), up(&sim, us[1])), (0, 0), "the tail");
    let born = sim.build_train(host, militia).unit;
    assert!(sim.units[born].on_map);
    assert_eq!(down(&sim, us[1]), 1, "the tail keeps the birth's who");
    assert_eq!((down(&sim, born), up(&sim, born)), (1, 0), "the birth");
    assert_eq!(head(&sim, host), 0, "the capital");

    // The guests out: the capital takes the 1 the tail was left with.
    assert!(sim.come_out(us[0]));
    assert_eq!(up(&sim, us[1]), 1, "the new head takes the leaver's");
    assert_eq!(head(&sim, host), 0);
    assert!(sim.come_out(us[1]));
    assert_eq!(head(&sim, host), 1);
    assert_eq!(down(&sim, us[1]), 1, "kept by the leaver");
    // Into its own capital: the entry writes the up, never the down, and
    // the exit hands the stale 1 to that capital.
    sim.go_inside(us[1], own);
    assert_eq!((down(&sim, us[1]), up(&sim, us[1])), (1, 0));
    assert_eq!(head(&sim, own), 0);
    assert!(sim.come_out(us[1]));
    assert_eq!(head(&sim, own), 1);

    // A death inside is an exit: the head takes the 1 its dead tail held,
    // and hands it on.
    let (mut sim, host, _, militia, us) = stage();
    sim.build_train(host, militia);
    sim.die_quietly(us[1]);
    assert_eq!((down(&sim, us[0]), head(&sim, host)), (1, 0));
    sim.die_quietly(us[0]);
    assert_eq!(head(&sim, host), 1);

    // With no birth, the emptied capital keeps its guests' seat.
    let (mut sim, host, _, _, us) = stage();
    for &u in &us {
        assert!(sim.come_out(u));
        assert_eq!(up(&sim, u), 1);
    }
    assert_eq!(head(&sim, host), 0, "empty, and still the guests'");
}

/// **Leaving an alliance puts each side's units out of the other's hosts**
/// (item 5688, `docs/RECGAME.md` §276): `Leader::set_diplo@006ec6a0` off
/// level 2 calls `Leader::eject_my_shit_from_his_ass@006d0220` both ways.
/// Each walks its leader's units by number, not by the chain, and gives
/// `Unit::come_out(0)` to one whose host is the other's; one with no room
/// outside dies (vslot `+0x158`, `Unit::die(0, −1, 0)`). Row 2058's 4,443:
/// slot 0's ten leave slot 4's capital, and ours kept them. The cells are
/// the original's own run (B1, B2, B4, B6, B8, B11).
///
/// Made to fail with the walk by the chain, with either call dropped, with
/// the host's owner not asked, with the other side's relation asked, and
/// with a refused unit left inside.
#[test]
fn a_broken_alliance_empties_the_hosts() {
    struct Stage {
        sim: Sim,
        /// Seat 1's city, holding seat 0's `guests` and one of its own.
        host: usize,
        guests: Vec<usize>,
        theirs: usize,
        /// Seat 0's city, holding seat 1's `lodger` and one of its own.
        home: usize,
        lodger: usize,
        mine: usize,
    }
    let stage = || {
        let (mut sim, t, _, militia) = alarm_sim();
        let (host, _) = city_at(&mut sim, &t, 1, 32, 32);
        let (home, _) = city_at(&mut sim, &t, 0, 60, 60);
        sim.set_diplo(0, 1, 2);
        let mut born = |who: Player, k: i32| sim.init_unit(who, militia, tile_pos(40 + 2 * k, 44));
        let guests: Vec<usize> = (0..3).map(|k| born(0, k)).collect();
        let mine = born(0, 3);
        let theirs = born(1, 4);
        let lodger = born(1, 5);
        // The chain's order is not the numbers'.
        for u in [guests[2], theirs, guests[0], guests[1]] {
            sim.go_inside(u, host);
        }
        for u in [mine, lodger] {
            sim.go_inside(u, home);
        }
        Stage {
            sim,
            host,
            guests,
            theirs,
            home,
            lodger,
            mine,
        }
    };
    let out = |s: &Stage| {
        for &u in s.guests.iter().chain([&s.lodger]) {
            assert!(
                s.sim.units[u].alive() && s.sim.units[u].on_map,
                "{u} is out"
            );
            assert_eq!(s.sim.units[u].inside, None);
        }
        assert_eq!(s.sim.buildings[s.host].garrison, vec![s.theirs]);
        assert_eq!(s.sim.buildings[s.home].garrison, vec![s.mine]);
    };
    // Peace, war, and the other side's word: the same walk.
    let mut spots = Vec::new();
    for (a, b, level) in [(0, 1, 1), (0, 1, 0), (1, 0, 1)] {
        let mut s = stage();
        s.sim.set_diplo(a, b, level);
        out(&s);
        spots.push(
            s.guests
                .iter()
                .map(|&u| s.sim.units[u].pos)
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(spots[0], spots[1]);
    // By number: the lowest takes the spot a lone leaver would.
    let mut lone = stage();
    assert!(lone.sim.come_out(lone.guests[0]));
    assert_eq!(spots[0][0], lone.sim.units[lone.guests[0]].pos);

    // No alliance to leave, and an alliance held by the other side alone.
    for other in [false, true] {
        let mut s = stage();
        s.sim.leaders.allied[0][1] = false;
        s.sim.leaders.allied[1][0] = other;
        s.sim.set_diplo(0, 1, 0);
        assert_eq!(s.sim.buildings[s.host].garrison.len(), 4, "nobody walks");
        assert_eq!(s.sim.buildings[s.home].garrison.len(), 2);
    }

    // No room outside: each dies where it is, and the hosts' own stay.
    let mut s = stage();
    let ty = s.sim.units[s.theirs].ty.unwrap();
    s.sim.tables.unit_types[ty].combat.block_radius = 48;
    for tx in 20..=45 {
        for ty in 20..=45 {
            s.sim.world.set_blocked_at(crate::Pos::new(tx, ty), true);
        }
    }
    s.sim.set_diplo(0, 1, 1);
    for &u in &s.guests {
        assert!(!s.sim.units[u].alive(), "{u} had no room");
    }
    assert!(s.sim.units[s.lodger].alive() && s.sim.units[s.lodger].on_map);
    assert_eq!(s.sim.buildings[s.host].garrison, vec![s.theirs]);
    assert!(s.sim.units[s.theirs].alive());

    // **A squad whose captain is already out** (the readings' ledger, A-25;
    // item 5744, `docs/RECGAME.md` §115): the member's `come_out` is the
    // captain's own, who steps to a free spot and brings the rest. Nobody dies.
    let mut s = stage();
    let ids = s.guests.clone();
    let militia = s.sim.units[ids[0]].ty.unwrap();
    s.sim.tables.unit_types[militia].combat.block_radius = 48;
    let captain = s.sim.init_unit(0, militia, Pos::new(9624, 2424));
    let number = i32::from(s.sim.units[captain].index);
    for w in [captain, ids[0], ids[1]].windows(2) {
        s.sim.units[w[0]].o_down = Some(w[1]);
        s.sim.units[w[1]].o_up = Some(w[0]);
        s.sim.units[w[1]].combat.captain = number;
    }
    s.sim.set_diplo(0, 1, 0);
    out(&s);
    assert_ne!(
        s.sim.units[captain].pos,
        Pos::new(9624, 2424),
        "the captain steps"
    );
}

/// **A type with no block comes out past a unit standing on the ring**
/// (item 3780, `docs/AI.md` §378.1): `come_out`'s `block_radius == 0` arm
/// asks `FILTER_ALL` with the unit's own `(o, who)`, and
/// `find_nearby_spot@0061de70` then takes the general test —
/// `find_unit_with_radius` at `0x180` (`61e334`) — so the spot another
/// player's unit stands on is refused, as run1446's Attack Sub `1/78` was
/// refused the Advanced Battleship `1/51`'s square on 2550.
///
/// Made to fail with the first sweep collision-off (both come out on the
/// same spot).
#[test]
fn a_type_with_no_block_comes_out_past_a_unit_on_the_ring() {
    let (mut sim, t, _, militia) = alarm_sim();
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    sim.tables.unit_types[militia].combat.block_radius = 0;
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    assert_eq!(sim.profile(Obj::Unit(m)).block_radius, 0);
    sim.go_inside(m, b);
    assert!(sim.come_out(m));
    let first = sim.units[m].pos;
    let n = sim.init_unit(0, militia, tile_pos(40, 40));
    sim.go_inside(n, b);
    // `m` stands idle on the first spot; `n` asks the same ring.
    assert!(sim.come_out(n));
    assert_ne!(sim.units[n].pos, first, "the held spot is refused");
}

/// **A builder that takes the gather of the site it finished drops its
/// group pointer** (item 1167, `docs/GOLDEN.md` §49; `Unit::do_build`'s
/// `LAB_005eed5f`, `+0x80 = −1` at `005eed9c`, and `Unit::build_done`'s
/// human gather at `00603cb5`: run430's `0/9` on 1075, `group` 3 → −1).
///
/// Made to fail with the pointer kept.
#[test]
fn a_builder_that_gathers_at_its_finished_site_drops_its_group_pointer() {
    use crate::orders::{Body, QueuePos, index};
    let (mut sim, t, citizen, _) = alarm_sim();
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    sim.cities.nation[0].human = true;
    let farm = sim.place_building(0, t.farm, tile_pos(44, 32)).unwrap();
    finish(&mut sim, farm);
    let u = sim.init_unit(0, citizen, tile_pos(44, 36));
    sim.add_build_order(u, farm, QueuePos::New, true);
    sim.units[u].group_ptr = Some(3);
    sim.tick();
    assert_eq!(
        sim.units[u].orders.front().map(|o| o.index()),
        Some(index::GATHER)
    );
    assert!(matches!(sim.units[u].orders[0].body, Body::Gather { .. }));
    assert_eq!(sim.units[u].group_ptr, None);
}

/// **To Arms is refused on another player's land and taken on no one's**
/// (item 1167, `docs/GOLDEN.md` §49; `is_castable`'s `0x294` case, the
/// cell under the caster no one's, its own or an ally's: run430's D,
/// refused on 612 at cell (46, 26), who=1's, and converted on 800 at
/// (43, 26), no one's).
///
/// Made to fail with the land test dropped.
#[test]
fn to_arms_is_refused_on_another_player_s_land() {
    use crate::orders::spell;
    let (mut sim, [citizen, militia, _, _], militia_t) = untargeted_sim();
    sim.gain_tech(0, militia_t);
    let c = sim.init_unit(0, citizen, tile_pos(20, 20));
    let cell = sim.units[c].pos.cell();
    sim.world.set_owner(cell, Owner::Player(1), Owner::None);
    assert_eq!(press(&mut sim, c, spell::TO_ARMS), 0, "who=1's land");
    assert!(sim.units[c].orders.is_empty());
    sim.world.set_owner(cell, Owner::None, Owner::None);
    assert_eq!(press(&mut sim, c, spell::TO_ARMS), 1, "no one's");
    for _ in 0..5 {
        sim.tick();
    }
    assert_eq!(sim.units[c].ty, Some(militia));
}

/// **A newborn's `form` is `Unit::init`'s** (item 1330, `docs/GROUPS.md`
/// §24.3): 9 for the four civilian ids (`PEASANTS`..`SCHOLARSKOREAN`) and
/// 0 for every other type, where this crate had −1 for both.
///
/// Made to fail with [`crate::init_form`]'s call removed from
/// `Sim::init_unit`.
#[test]
fn a_citizen_is_born_in_the_mob_and_a_soldier_in_the_line() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut ct = citizen_type(t.village);
    ct.type_index = 0x32;
    let citizen = sim.add_unit_type(ct);
    let mut ht = hoplite_type(t.barracks);
    ht.type_index = 0x52;
    let hoplite = sim.add_unit_type(ht);
    let c = sim.init_unit(0, citizen, tile_pos(40, 40));
    let h = sim.init_unit(0, hoplite, tile_pos(44, 40));
    assert_eq!(sim.units[c].form, 9, "a citizen is born in the mob");
    assert_eq!(sim.units[h].form, 0, "a soldier in the line");
    assert_eq!(sim.units[c].form_width, -1, "and the width twin is −1");
    for k in 0x32..=0x35 {
        assert_eq!(crate::init_form(k), 9, "type {k:#x}");
    }
    assert_eq!(crate::init_form(0x31), 0);
    assert_eq!(crate::init_form(0x36), 0);
}

/// **Three Citizens sent together walk three plain moves** (item 1330,
/// run514's `@move 0 3840 36864 9 10 11` on 678): born in form 9, their
/// group's `get_form` is 9, and form 9 is one of the arms that keep a
/// member off the `GroupMoveOrder` (`705f00`–`705f61`). The Mob lays them
/// out on its rings, so no two share a destination.
///
/// Made to fail with the citizens born −1: one group move, and all three
/// sent to the anchor.
#[test]
fn three_citizens_sent_together_walk_three_plain_moves_to_the_mob_s_rings() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mut ct = citizen_type(t.village);
    ct.type_index = 0x32;
    ct.combat.x_spacing = 144;
    ct.combat.y_spacing = 144;
    let citizen = sim.add_unit_type(ct);
    let us: Vec<usize> = (0..3)
        .map(|i| sim.init_unit(0, citizen, tile_pos(40 + 2 * i, 44)))
        .collect();
    for &u in &us {
        sim.units[u].on_map = true;
    }
    let mut g = crate::groups::group::Group::stack(0);
    for &u in &us {
        sim.group_add(&mut g, u);
    }
    assert!(sim.push_group(&mut g, true));
    sim.group_action_move_to(
        &g,
        tile_pos(24, 50),
        QueuePos::New,
        false,
        movement::Angle(0),
        MoveKind::MoveTo,
        false,
    );
    let mut dests = Vec::new();
    for &u in &us {
        match sim.units[u].orders.front().map(|o| &o.body) {
            Some(Body::Move(m)) => {
                assert_eq!(m.kind, MoveKind::MoveTo);
                assert!(m.group.is_none(), "a plain move, not a group move");
                dests.push(m.dest);
            }
            other => panic!("a move, not {other:?}"),
        }
    }
    dests.sort_by_key(|p| (p.x, p.y));
    dests.dedup();
    assert_eq!(dests.len(), 3, "three points on the Mob's rings: {dests:?}");
}

/// **A builder that leads its group turns the group's mirror as it faces
/// the site** (item 1330): `Unit::do_build@005eebf0:155` turns it through
/// `Unit::set_angle`, whose turn of 90° or more toggles `GroupData::facing`
/// of the group it leads. run514's builders' group reads `facing` 1 from
/// block 624, the frame `0/9` turned 122.5° to its Tower site, and the
/// flag is the mirror of the group's next move.
///
/// Made to fail with `do_build`'s turn through `Movement::set_heading`
/// again.
#[test]
fn a_builder_leading_its_group_turns_the_group_s_mirror_as_it_faces_the_site() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.cities.nation[0].human = true;
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let citizen = sim.add_unit_type(citizen_type(t.village));
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    let site = sim.place_building(0, t.farm, tile_pos(44, 20)).unwrap();
    assert!(!sim.buildings[site].active);
    let builder = spawn(&mut sim, 0, citizen, tile_pos(43, 20));
    sim.units[builder].on_map = true;
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, builder);
    assert!(sim.push_group(&mut g, true));
    let g = sim.group_of(builder).expect("the builder's group");
    let before = sim.gstate(&g).expect("a pushed record").facing;
    sim.units[builder].movement.heading = movement::Angle::WEST;
    sim.add_build_order(builder, site, QueuePos::New, true);
    let mut frames = 0;
    while sim.units[builder].movement.heading == movement::Angle::WEST {
        sim.tick();
        frames += 1;
        assert!(frames < 50, "the builder should face its site");
    }
    let g = sim.group_of(builder).expect("still grouped");
    assert_eq!(
        sim.gstate(&g).expect("a pushed record").facing,
        !before,
        "a turn of 90° or more toggles the leader's group's mirror"
    );
}

/// **The census's civilian counts move the frame a unit is born or
/// closed** (item 1398, `docs/AI.md` §103): `Leader::track_unit_type`
/// adds to `peasants` and `scholars` by the type's predicate, so a
/// citizen born between two sweeps is already in the count `create_units`
/// reads. run571's who=1 read 42 against 43 on 11345.
///
/// Made to fail with `track_civilian_type` dropped.
#[test]
fn a_birth_moves_the_census_s_civilian_counts_before_the_sweep() {
    use crate::orders::Worker;
    let (mut sim, [_, _, _, foot], _) = untargeted_sim();
    sim.tables.unit_types[foot].worker = Worker::Citizen;
    sim.track_unit_type(0, foot, 1);
    assert_eq!(sim.ai.ai[0].census.peasants, 1);
    sim.track_unit_type(0, foot, -1);
    assert_eq!(sim.ai.ai[0].census.peasants, 0);
    sim.tables.unit_types[foot].worker = Worker::Scholar;
    sim.track_unit_type(0, foot, 1);
    assert_eq!(
        (sim.ai.ai[0].census.scholars, sim.ai.ai[0].census.peasants),
        (1, 0)
    );
}

/// **A Citizen is ramped by the Militia line too** (item 1455,
/// `docs/COSTS.md`): `get_cost`'s unit ramp counts, for a Citizen,
/// `support(0x42) + support(0x43) − scholar_militia + support(0x44)` beside
/// its own, and for a Scholar `scholar_militia`. French East Indies' AI had
/// one Militia queued on 7782 and paid 52/53/54 for three Citizens where
/// the crate asked 51/52/53.
#[test]
fn a_citizen_is_ramped_by_the_militia_too() {
    let mut sim = world_sim();
    let ty = |sim: &mut Sim, ti: i32| {
        sim.add_unit_type(UnitType {
            hits: 40,
            type_index: ti,
            ..UnitType::default()
        })
    };
    let citizen = ty(&mut sim, 0x32);
    let scholar = ty(&mut sim, 0x34);
    let militia = ty(&mut sim, 0x42);
    let hoplite = ty(&mut sim, 0x52);
    sim.roster.muster[1].by_type[citizen] = 25;
    sim.roster.muster[1].queued_by_type[citizen] = 6;
    sim.roster.muster[1].queued_by_type[militia] = 1;
    assert_eq!(sim.worker_support(1, citizen), 1, "the queued Militia");
    assert_eq!(sim.worker_support(1, scholar), 0);
    assert_eq!(sim.worker_support(1, hoplite), 0, "no other line");
    assert_eq!(sim.worker_support(0, citizen), 0, "the leader's own");
    // A militia that was a scholar (`former_type`, `UnitData +0x54`) is
    // the Scholar's, and comes off the Citizen's.
    let mut u = Unit::new(1, 9, tile_pos(3, 3), 40);
    u.ty = Some(militia);
    u.type_index = 0x42;
    u.rare = 0x34;
    sim.add_unit(u);
    sim.roster.muster[1].by_type[militia] = 1;
    assert_eq!(sim.worker_support(1, citizen), 1, "1 + 1 − 1");
    assert_eq!(sim.worker_support(1, scholar), 1);
}

/// **A gained Militia raises a Citizen's pool at the next leader pass, not
/// on its own frame** (item 2997, `docs/AI.md` §244): `Leader::gain_tech
/// @006dcb60:661` raises `0x4000000` for a unit type and nothing calls
/// `update_hits` there; `Leader::process`'s `calc_unit_stats` does, on the
/// frame after. run912c: who=1's Tower finishes the Militia on block 12562
/// and the thirty Citizens are 40 on 12563 and 50 on 12564.
#[test]
fn a_gained_militia_reaches_a_citizen_s_hits_at_the_next_leader_pass() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};
    let mut sim = world_sim();
    let mut tree = TechTree::new().with_tuning(&Tuning::RON);
    let militia_id = tree.add(TypeDef::unit("Militia", UnitTraits::default()));
    sim.set_tech_tree(tree);
    let citizen = sim.add_unit_type(UnitType {
        hits: 40,
        type_index: 0x32,
        ..UnitType::default()
    });
    sim.add_unit_type(UnitType {
        hits: 50,
        type_index: 0x42,
        tree: Some(militia_id),
        ..UnitType::default()
    });
    let mut u = Unit::new(1, 0, tile_pos(3, 3), 40);
    u.ty = Some(citizen);
    u.type_index = 0x32;
    let u = sim.add_unit(u);
    sim.gain_tech(1, militia_id);
    assert_eq!(sim.units[u].max_health, 40, "not on the gain's own frame");
    assert!(sim.roster.unit_stats_dirty[1], "the tail raised 0x4000000");
    sim.tick();
    assert_eq!(sim.units[u].max_health, 50, "the next leader pass");
    assert_eq!(sim.units[u].health, 50);
}

/// **A French Siege Factory unit moves a fifth faster** (item 1455,
/// `Unit::update_speed@006055c0`, `docs/MOVEMENT.md`): a type whose
/// `WHERE` is `0x1ae` or `0x1af` takes `FRENCH_SIEGE_MOVE` for a French
/// leader. French East Indies' Supply Wagon `1/72` was born at 30 there,
/// 25 here.
#[test]
fn a_french_siege_factory_unit_moves_a_fifth_faster() {
    use crate::tech::{TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let mut tree = TechTree::new();
    while tree.types.len() < 0x1ae {
        tree.add(TypeDef::good("filler"));
    }
    let factory = tree.add(TypeDef::building("Siege Factory"));
    assert_eq!(factory, 0x1ae);
    tree.add(TypeDef::building("Factory"));
    let barracks = tree.add(TypeDef::building("Barracks"));
    let wagon_t = tree.add(TypeDef::unit("Supply Wagon", Traits::default()).at(factory));
    let foot_t = tree.add(TypeDef::unit("Hoplites", Traits::default()).at(barracks));
    sim.set_tech_tree(tree);
    let ty = |sim: &mut Sim, t| {
        sim.add_unit_type(UnitType {
            hits: 40,
            moves: 25,
            tree: Some(t),
            ..UnitType::default()
        })
    };
    let wagon = ty(&mut sim, wagon_t);
    let foot = ty(&mut sim, foot_t);
    assert_eq!(sim.type_speed(1, wagon), 25);
    sim.cities.nation[1].french = true;
    assert_eq!(sim.type_speed(1, wagon), 30, "25 × 120 / 100");
    assert_eq!(sim.type_speed(1, foot), 25, "not the factory line");
}

/// **A French siege unit costs `FRENCH_SIEGE_COST` less** (item 1460,
/// `docs/COSTS.md`, "A French siege unit costs less"): `get_cost`'s nation
/// tail takes 15% off a French leader's unit trained at `0x1ae`/`0x1af`,
/// right after `UNIT_COST_FACTOR`. French East Indies' Trebuchet research
/// is 79 there, 94 here before the arm.
#[test]
fn a_french_siege_factory_unit_costs_fifteen_percent_less() {
    use crate::tech::{TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let mut tree = TechTree::new();
    while tree.types.len() < 0x1ae {
        tree.add(TypeDef::good("filler"));
    }
    let factory = tree.add(TypeDef::building("Siege Factory"));
    tree.add(TypeDef::building("Factory"));
    let barracks = tree.add(TypeDef::building("Barracks"));
    let siege_t = tree.add(TypeDef::unit("Trebuchet", Traits::default()).at(factory));
    let foot_t = tree.add(TypeDef::unit("Hoplites", Traits::default()).at(barracks));
    sim.set_tech_tree(tree);
    // The train arm: the types' availability bits are set.
    sim.tech[1].tech[siege_t] = true;
    sim.tech[1].tech[foot_t] = true;
    let ty = |sim: &mut Sim, t| {
        sim.add_unit_type(UnitType {
            price: crate::economy::cost::Price::free().with_base(economy::Resource::Metal, 7),
            tree: Some(t),
            ..UnitType::default()
        })
    };
    let siege = ty(&mut sim, siege_t);
    let foot = ty(&mut sim, foot_t);
    let metal = economy::Resource::Metal.index();
    sim.economy.holdings[1].available[metal] = true;
    let scaled = 7 * sim.tables.tuning.unit_cost_factor;
    assert_eq!(sim.price_of(1, siege)[metal], scaled);
    sim.cities.nation[1].french = true;
    assert_eq!(sim.price_of(1, siege)[metal], scaled * 85 / 100);
    assert_eq!(sim.price_of(1, foot)[metal], scaled, "not the factory line");
}

/// **A French Siege Factory unit trains a quarter faster** (item 3347,
/// `train_time@006508c0:179`–`192`, `docs/AI.md` §278): a French leader's
/// unit whose trainer is, by equality, `0x1ae` or `0x1af` takes
/// `FRENCH_SIEGE_SPEED`, `t × 100 / 125`. The battery's French Siege
/// Factory `1/2026` read its Trebuchet's clock 24000 of 30000 there, on
/// the frame before it finished.
#[test]
fn a_french_siege_factory_unit_trains_a_quarter_faster() {
    use crate::tech::{TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let mut tree = TechTree::new();
    while tree.types.len() < 0x1ae {
        tree.add(TypeDef::good("filler"));
    }
    let siege_factory = tree.add(TypeDef::building("Siege Factory"));
    let factory = tree.add(TypeDef::building("Factory"));
    assert_eq!(factory, 0x1af);
    let barracks = tree.add(TypeDef::building("Barracks"));
    let siege_t = tree.add(TypeDef::unit("Trebuchet", Traits::default()).at(siege_factory));
    let tank_t = tree.add(TypeDef::unit("Tank", Traits::default()).at(factory));
    let foot_t = tree.add(TypeDef::unit("Hoplites", Traits::default()).at(barracks));
    sim.set_tech_tree(tree);
    let ty = |sim: &mut Sim, t| {
        sim.add_unit_type(UnitType {
            tree: Some(t),
            ..UnitType::default()
        })
    };
    let siege = ty(&mut sim, siege_t);
    let tank = ty(&mut sim, tank_t);
    let foot = ty(&mut sim, foot_t);
    let time = |s: &Sim, ty| crate::cities::production::adjusted(30000, &s.train_tail(1, ty));
    assert_eq!(time(&sim, siege), 30000, "not a French leader");
    sim.cities.nation[1].french = true;
    assert_eq!(time(&sim, siege), 24000, "30000 × 100 / 125");
    assert_eq!(time(&sim, tank), 24000, "the Factory too");
    assert_eq!(time(&sim, foot), 30000, "not the factory line");
}

/// **A German leader's Fire Raft line costs a quarter less and trains a
/// third faster** (item 2974, `docs/AI.md` §242): `get_cost`'s German arm
/// takes `GERMAN_SUBMARINE_COST` (25%) off a unit that `is(0x14e, 0)` — by
/// lineage, so the Heavy Fire Raft too — and `train_time`'s takes
/// `GERMAN_SUBMARINE_SPEED` (33%) off the same units and
/// `GERMAN_AIR_SPEED` (33%) off an aircraft. The battery's German who=1
/// priced its Fire Raft 20/41 here and 15/31 there on 6580.
#[test]
fn a_german_fire_raft_line_costs_a_quarter_less_and_trains_faster() {
    use crate::tech::{TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let mut tree = TechTree::new();
    while tree.types.len() < 0x14e {
        tree.add(TypeDef::good("filler"));
    }
    let raft_t = tree.add(TypeDef::unit("Fire Raft", Traits::default()));
    assert_eq!(raft_t, 0x14e);
    let heavy_t = tree.add(TypeDef::unit("Heavy Fire Raft", Traits::default()).from(raft_t));
    let trireme_t = tree.add(TypeDef::unit("Trireme", Traits::default()));
    sim.set_tech_tree(tree);
    for t in [raft_t, heavy_t, trireme_t] {
        sim.tech[1].tech[t] = true;
    }
    let ty = |sim: &mut Sim, t, air: bool| {
        let mut u = UnitType {
            price: crate::economy::cost::Price::free()
                .with_base(economy::Resource::Timber, 2)
                .with_base(economy::Resource::Wealth, 4),
            tree: Some(t),
            ..UnitType::default()
        };
        if air {
            u.combat.domain = crate::territory::attrition::Domain::Air;
        }
        sim.add_unit_type(u)
    };
    let raft = ty(&mut sim, raft_t, false);
    let heavy = ty(&mut sim, heavy_t, false);
    let trireme = ty(&mut sim, trireme_t, false);
    let plane = ty(&mut sim, trireme_t, true);
    let wealth = economy::Resource::Wealth.index();
    let timber = economy::Resource::Timber.index();
    sim.economy.holdings[1].available[wealth] = true;
    sim.economy.holdings[1].available[timber] = true;
    let w = 4 * sim.tables.tuning.unit_cost_factor;
    let faster = |s: &Sim, ty| {
        s.train_tail(1, ty)
            .iter()
            .filter(|a| matches!(a, crate::cities::production::Adjust::Faster(33)))
            .count()
    };
    assert_eq!(sim.price_of(1, raft)[wealth], w, "not a German");
    assert_eq!(faster(&sim, raft), 0, "not a German");
    sim.cities.nation[1].germans = true;
    assert_eq!(sim.price_of(1, raft)[wealth], w * 75 / 100);
    assert_eq!(
        sim.price_of(1, raft)[timber],
        2 * sim.tables.tuning.unit_cost_factor * 75 / 100
    );
    assert_eq!(sim.price_of(1, heavy)[wealth], w * 75 / 100, "by lineage");
    assert_eq!(sim.price_of(1, trireme)[wealth], w, "not the line");
    assert_eq!(faster(&sim, raft), 1);
    assert_eq!(faster(&sim, heavy), 1, "by lineage");
    assert_eq!(faster(&sim, trireme), 0, "not the line");
    assert_eq!(faster(&sim, plane), 1, "an aircraft");
}

/// **A Roman leader's Legion line costs a tenth less and trains a tenth
/// faster** (item 3137, `docs/NATIONS.md` §7): `get_cost:306`–`311` takes
/// `ROMAN_LEGION_CHEAP` off a unit that `is(0x84, 0)`, by lineage, and
/// `train_time@006508c0:208`–`213` divides by `ROMAN_LEGION_FAST + 100`.
#[test]
fn a_roman_legion_line_costs_a_tenth_less_and_trains_faster() {
    use crate::tech::{TechTree, TypeDef, UnitTraits as Traits};
    let mut sim = world_sim();
    let mut tree = TechTree::new();
    while tree.types.len() < 0x84 {
        tree.add(TypeDef::good("filler"));
    }
    let legion_t = tree.add(TypeDef::unit("Legion", Traits::default()));
    assert_eq!(legion_t, 0x84);
    let heavy_t = tree.add(TypeDef::unit("Heavy Legion", Traits::default()).from(legion_t));
    let other_t = tree.add(TypeDef::unit("Hoplite", Traits::default()));
    sim.set_tech_tree(tree);
    for t in [legion_t, heavy_t, other_t] {
        sim.tech[1].tech[t] = true;
    }
    let ty = |sim: &mut Sim, t| {
        sim.add_unit_type(UnitType {
            price: crate::economy::cost::Price::free().with_base(economy::Resource::Wealth, 4),
            tree: Some(t),
            ..UnitType::default()
        })
    };
    let legion = ty(&mut sim, legion_t);
    let heavy = ty(&mut sim, heavy_t);
    let other = ty(&mut sim, other_t);
    let wealth = economy::Resource::Wealth.index();
    sim.economy.holdings[1].available[wealth] = true;
    let w = 4 * sim.tables.tuning.unit_cost_factor;
    let faster = |s: &Sim, ty| {
        s.train_tail(1, ty)
            .iter()
            .filter(|a| matches!(a, crate::cities::production::Adjust::Faster(10)))
            .count()
    };
    assert_eq!(sim.price_of(1, legion)[wealth], w, "not a Roman");
    assert_eq!(faster(&sim, legion), 0, "not a Roman");
    sim.cities.nation[1].romans = true;
    assert_eq!(sim.price_of(1, legion)[wealth], w * 90 / 100);
    assert_eq!(sim.price_of(1, heavy)[wealth], w * 90 / 100, "by lineage");
    assert_eq!(sim.price_of(1, other)[wealth], w, "not the line");
    assert_eq!(faster(&sim, legion), 1);
    assert_eq!(faster(&sim, heavy), 1, "by lineage");
    assert_eq!(faster(&sim, other), 0, "not the line");
}

/// **A Turkish Citizen costs a third less, and Wool takes its fifteen first**
/// (item 3160, `docs/NATIONS.md` §7): `get_cost`'s `TURK_CITIZEN` and
/// `WOOL_CITIZENS_COST` arms, on `TypeIndex` 0 and 1 only.
#[test]
fn a_turkish_citizen_costs_a_third_less() {
    let mut sim = world_sim();
    let mut ty = |sim: &mut Sim| {
        sim.add_unit_type(UnitType {
            price: crate::economy::cost::Price::free().with_base(economy::Resource::Wealth, 4),
            ..UnitType::default()
        })
    };
    let citizen = 0;
    let mut other = ty(&mut sim);
    while other < 2 {
        other = ty(&mut sim);
    }
    let _ = &mut ty;
    let wealth = economy::Resource::Wealth.index();
    sim.economy.holdings[1].available[wealth] = true;
    let plain = sim.price_of(1, citizen)[wealth];
    let plain_other = sim.price_of(1, other)[wealth];
    assert!(plain > 0);
    sim.cities.nation[1].turks = true;
    assert_eq!(sim.price_of(1, citizen)[wealth], (100 - 33) * plain / 100);
    assert_eq!(sim.price_of(1, other)[wealth], plain_other, "not a citizen");
    sim.economy.ledgers[1].rare |= 1 << (economy::WOOL - economy::BASE_RARE);
    assert_eq!(
        sim.price_of(1, citizen)[wealth],
        (100 - 33) * ((100 - 15) * plain / 100) / 100
    );
}

/// **`path_recursion` survives a recycled object slot** (item 1458,
/// `docs/GROUPS.md` §37.2): `Unit::init` never writes `UnitData +0xaf`,
/// so a unit born into a dead unit's object number keeps its count. A
/// fresh number starts at 0.
#[test]
fn a_recycled_slot_keeps_its_path_recursion() {
    let mut sim = world_sim();
    let mut old = Unit::new(1, 9, tile_pos(3, 3), 40);
    old.path_recursion = 3;
    let o = sim.add_unit(old);
    sim.units[o].health = 0;
    let n = sim.add_unit(Unit::new(1, 9, tile_pos(4, 4), 40));
    assert_eq!(sim.units[n].path_recursion, 3, "the slot's last occupant's");
    let fresh = sim.add_unit(Unit::new(1, 10, tile_pos(5, 5), 40));
    assert_eq!(sim.units[fresh].path_recursion, 0);
}

/// **A city at its ceiling charges the shooter's army and is stamped**
/// (item 1528, `docs/AI.md` §142): `Object::do_damage@0064a480`'s tail.
/// After `Build::check_capture` has said no, a hit by another player's
/// object on an active city building whose `damage` has reached `hits(0)`
/// (1) drags a computer leader's **siege** shooter's army onto the city
/// (`Army::charge`: an `ATTACK_TO` laid at the front, the army's target the
/// city) and (2) writes the city's `reduce_stamp` — always on the hit that
/// brought it to the ceiling, and once in 300 frames after. The charge is
/// not behind the cooldown: run668's second siege shot on 15377 charged
/// again. A shooter that is not siege, or sits in no army, or is a human's,
/// stamps and charges nothing more.
///
/// Made to fail by taking the stamp's `fresh` arm out (the second
/// assertion), the `is_siege_unit` test out (the last) and the whole
/// `city_reduced` call out (the first).
#[test]
fn a_city_at_its_ceiling_charges_the_shooters_army_and_is_stamped() {
    let mut sim = world_sim();
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
    let (_, home) = city_at(&mut sim, &t, 1, 4, 4);
    let mut siege_t = hoplite_type(t.barracks);
    siege_t.combat.siege = true;
    let siege_ty = sim.add_unit_type(siege_t);
    let foot_ty = sim.add_unit_type(hoplite_type(t.barracks));
    let shooter = spawn(&mut sim, 1, siege_ty, tile_pos(36, 32));
    let mate = spawn(&mut sim, 1, foot_ty, tile_pos(37, 32));
    let foot = spawn(&mut sim, 1, foot_ty, tile_pos(36, 33));
    for u in [shooter, mate, foot] {
        sim.units[u].on_map = true;
    }
    let slot = sim.init_army(1, Some(home));
    sim.army_add_unit(1, slot, shooter);
    sim.army_add_unit(1, slot, mate);
    assert_eq!(sim.army_of(shooter), Some(slot), "the fixture's army");
    let hit = |s: &mut Sim, by: usize, f: i64| {
        s.frame = f;
        // A capture is never the answer in this test: the stamp holds it off.
        s.cities.cities[c].capture_stamp = f;
        s.do_damage(
            combat::Obj::Unit(by),
            combat::Obj::Building(b),
            movement::Angle(0),
            false,
            256,
            false,
            true,
            f,
        );
    };
    let charged = |s: &Sim| {
        matches!(
            s.order_type(mate),
            orders::index::ATTACK_TO | orders::index::GROUP_ATTACK_TO
        )
    };
    // Not at the ceiling yet: no stamp, no charge.
    sim.buildings[b].damage = 0;
    sim.buildings[b].sync_health();
    hit(&mut sim, shooter, 500);
    assert!(sim.buildings[b].damage < sim.buildings[b].hits_now());
    assert_eq!(
        (sim.cities.cities[c].reduce_stamp, charged(&sim)),
        (0, false)
    );
    // The hit that brings it to the ceiling.
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits_now() - 1;
    bd.sync_health();
    hit(&mut sim, shooter, 600);
    assert_eq!(sim.buildings[b].damage, sim.buildings[b].hits_now());
    assert_eq!(
        sim.cities.cities[c].reduce_stamp, 600,
        "stamped on the frame"
    );
    assert!(charged(&sim), "the army is charged onto the city");
    assert_eq!(
        sim.ai.armies[1].list[slot].target,
        Some(combat::Obj::Building(b)),
        "the army's target is the city"
    );
    // A second hit inside the 300 frames charges again and does not
    // re-stamp: run668's second shot on 15377.
    sim.clear_orders(mate);
    sim.ai.armies[1].list[slot].target = None;
    hit(&mut sim, shooter, 610);
    assert!(charged(&sim), "the charge is not behind the cooldown");
    assert_eq!(
        sim.cities.cities[c].reduce_stamp, 600,
        "the cooldown holds the stamp"
    );
    // And past it the stamp is written again.
    hit(&mut sim, shooter, 901);
    assert_eq!(sim.cities.cities[c].reduce_stamp, 901, "300 frames on");
    // A city healed back below its ceiling and struck to it again inside
    // the 300 frames is stamped at once: `fresh` (`local_70`) skips the
    // cooldown.
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits_now() - 1;
    bd.sync_health();
    hit(&mut sim, shooter, 910);
    assert_eq!(
        sim.cities.cities[c].reduce_stamp, 910,
        "a fresh blow ignores the 300"
    );
    // A shooter that is not siege stamps and charges nothing more.
    sim.clear_orders(mate);
    hit(&mut sim, foot, 1300);
    assert_eq!(
        sim.cities.cities[c].reduce_stamp, 1300,
        "any shooter stamps"
    );
    assert!(!charged(&sim), "a foot soldier charges no army");
}

/// **The Persians' second capital** (`Build::activate@00623e20`, lines
/// 463–475 and 513–518; `docs/AI.md` §149): a Persian leader's second city
/// is a capital too — `0x10` without the founding capital's `0x4000` —
/// while one own capital stands, and the third is not. Any other nation's
/// second city is none.
#[test]
fn a_persian_second_city_is_a_second_capital_and_the_third_is_not() {
    for (tribe, second) in [(11, false), (23, true)] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.set_tribe(0, tribe);
        // Three cities: past the limit a bare tree allows.
        sim.tech[0].epoch[tech::Line::Civic as usize] = 3;
        let (_, c0) = city_at(&mut sim, &t, 0, 8, 8);
        let (_, c1) = city_at(&mut sim, &t, 0, 33, 8);
        let (_, c2) = city_at(&mut sim, &t, 0, 33, 33);
        assert!(sim.cities.cities[c0].capital && sim.cities.cities[c0].founding_capital);
        assert_eq!(
            sim.cities.cities[c1].capital, second,
            "tribe {tribe}: the second city is a capital for the Persians alone"
        );
        assert!(
            !sim.cities.cities[c1].founding_capital,
            "and never the founding one"
        );
        assert!(
            !sim.cities.cities[c2].capital,
            "tribe {tribe}: the third city is none"
        );
    }
}

/// **The capital's territory bonus is the founding capital's** (item 1611,
/// `compute_reg_territory@006b0bb0:445`–`:464`): the border sum adds
/// `CAPITAL_TERRITORY_BONUS` for `city_flags & 0x4000` or a Forbidden City
/// and the level's own bonus for every other city — the Persians' second
/// capital (`0x10` alone, `Build::activate:518`) included. Great Sahara's
/// `1/2018` took the capital's bonus here, claimed eight more of the human
/// Napata's cells on 1089 and parted the whole territory table by 35 cells.
#[test]
fn a_second_capital_projects_its_level_s_border_not_the_capital_s() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.set_tribe(0, 23);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 3;
    let (_, c0) = city_at(&mut sim, &t, 0, 8, 8);
    let (_, c1) = city_at(&mut sim, &t, 0, 33, 8);
    assert!(sim.cities.cities[c1].capital && !sim.cities.cities[c1].founding_capital);
    let bonus = |sim: &Sim, c: usize| {
        sim.territory.sources[sim.cities.cities[c].source.expect("a source")].bonuses
    };
    assert_eq!(
        bonus(&sim, c0) - bonus(&sim, c1),
        sim.tables.tuning.capital_territory_bonus - sim.tables.tuning.city_upgrade_terr[0],
        "only the founding capital takes the capital's bonus"
    );
}

/// **A gather enhancer stays in the city it is placed for** (item 1565,
/// `docs/AI.md` §156). `Leader::produce_building`'s spiral, for a type
/// `is_gather_enhancer` answers, drops every candidate whose
/// `BuildTypeData::get_town` is not the city the order is for (`006e20eb`:
/// the covering city's building `o` against `near`) — so a Granary or a
/// Refinery for one city is never seated in the next one's catchment, where
/// the Persians' Refinery `1/2045` stood at y 22176, city 1, in ours and at
/// 19872, city 2, in the original.
///
/// Made to fail once with the `get_town` comparison removed: the Granary for
/// the first city stands in the second's.
#[test]
fn an_enhancer_is_seated_in_the_city_it_is_placed_for() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 2;
    let (b0, c0) = city_at(&mut sim, &t, 0, 8, 8);
    let (_, c1) = city_at(&mut sim, &t, 0, 33, 8);
    assert_ne!(c0, c1);
    for (near, city) in [(b0, c0), (sim.cities.cities[c1].building, c1)] {
        let before = sim.buildings.len();
        assert!(sim.produce_building(0, t.granary, near, Some(city), false));
        let g = sim.buildings.len() - 1;
        assert!(g >= before, "a Granary was placed");
        assert_eq!(
            sim.buildings[g].city,
            Some(city),
            "the Granary for city {city} at {:?} stands in its own city",
            sim.buildings[g].pos
        );
    }
}

/// **The spiral passes over a cell a building closed on only while an enemy
/// is near** (item 1602, `docs/AI.md` §168): `Build::close@00628980:183-187`
/// sets [`cell::CLOSED`] on the cell under the building, and
/// `Leader::produce_building`'s spiral (`006e23f0`–`006e2484`), for a
/// candidate that would win, refuses it when an enemy object stands within
/// `0xf00` of the cell's centre and otherwise clears the bit and takes it.
#[test]
fn a_closed_building_s_cell_refuses_the_spiral_only_with_an_enemy_near() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, c0) = city_at(&mut sim, &t, 0, 8, 8);
    let place = |sim: &mut Sim| {
        assert!(sim.produce_building(0, t.granary, b0, Some(c0), false));
        let g = sim
            .buildings
            .iter()
            .position(|b| b.alive && b.ty == Some(t.granary))
            .expect("a Granary");
        sim.buildings[g].pos
    };
    let at = place(&mut sim.clone());
    let c = at.cell();
    let centre = Pos::new(
        c.x * UNITS_PER_CELL + UNITS_PER_CELL / 2,
        c.y * UNITS_PER_CELL + UNITS_PER_CELL / 2,
    );
    // A building closes on the cell: an unbuilt one, so nothing else of
    // the close touches the spiral.
    let lost = sim.add_building(0, centre, 8);
    sim.close_building(lost, false);
    let flagged = |sim: &Sim| sim.world.cell_data(c).flags & cell::CLOSED != 0;
    assert!(flagged(&sim), "the close flags its cell");
    let mut near = sim.clone();
    let enemy = near.add_building(1, Pos::new(centre.x, centre.y + 0xe00), 8);
    let _ = enemy;
    near.declare_war(0, 1);
    assert_ne!(place(&mut near).cell(), c, "an enemy within 0xf00");
    assert!(flagged(&near), "and the bit stands");
    assert_eq!(place(&mut sim), at, "no enemy: the cell is the spiral's");
    assert!(!flagged(&sim), "and the bit is gone");
}

/// **The near-Tower eighth finds a built Tower-line building by its cell**
/// (item 4999, `docs/RECGAME.md` §19.7): `Leader::produce_building@006e1400`
/// asks `ObjectsData::find_building(cell·0x300 + 0x180, …, SEARCH 0, −1,
/// 0x600, 0, FILTER_TYPE, 0x1b7, 0)` at `006e226e`. A range of `0x600` takes
/// the search's circle arm, ring `(0x600 + 0x2ff) / 0x300` = 2: the object
/// chains of the cells within `vector_dist` 2 of the candidate's, every
/// player's, each object alive (vslot `0xc`) and **built** (`0x4c`), a Tower
/// itself (the strict `is(0x1b7, 1)`, never a Keep upgraded from one). Its
/// `0x600` is compared with a `vector_dist` of **tile**
/// deltas (`0065d46b`–`0065d4c8`), so inside the circle it never binds. The
/// tenth's row 136, who=2's Tower on 22560: theirs scored cell (12, 45)
/// 12753, an eighth of ours' 100253, and kept (7, 37).
#[test]
fn the_near_tower_eighth_finds_a_built_tower_two_cells_off() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let cell = Cell::new(8, 8);
    let at = |sim: &mut Sim, owner: Player, tx: i32, ty: i32, built: bool| {
        let b = sim.init_build(owner, t.tower, tile_pos(tx, ty), false);
        if built {
            sim.cheat_finish(b);
        }
        b
    };
    // Cell (10, 9): two cells across and one down, 1,596 units from the
    // candidate's centre, outside `0x600` in units and inside the circle.
    let mut s = sim.clone();
    let b = at(&mut s, 1, 41, 37, true);
    assert_eq!(s.buildings[b].pos.cell(), Cell::new(10, 9));
    let bd = &s.buildings[b];
    assert!(
        s.tower_near(cell),
        "another player's built Tower two cells off: alive {} active {} is_tower {}",
        bd.alive,
        bd.active,
        crate::cities::build::is_tower(&s.tables.build_types, bd.ty.unwrap())
    );
    // A site in the candidate's own cell is not built.
    let mut s = sim.clone();
    at(&mut s, 0, 33, 33, false);
    assert!(!s.tower_near(cell), "a Tower site counts for nothing");
    // A built Keep upgraded from the Tower, in the candidate's own cell: the
    // strict `is` answers its own type alone.
    let mut s = sim.clone();
    let keep = s.add_build_type(bt(Ident::Other, Some(t.tower), "ean", 2, 2, 1000, 750, 5));
    let b = s.init_build(0, keep, tile_pos(33, 33), false);
    s.cheat_finish(b);
    assert!(s.buildings[b].active);
    assert!(!s.tower_near(cell), "a Keep is not a Tower to the filter");
    // The corner (10, 10) is `vector_dist` 3: outside ring 2.
    let mut s = sim.clone();
    let b = at(&mut s, 0, 40, 40, true);
    assert_eq!(s.buildings[b].pos.cell(), Cell::new(10, 10));
    assert!(!s.tower_near(cell), "the circle's corner is ring 3");
}

/// **An attacked city builds away from the enemy** (item 4492,
/// `Leader::produce_building@006e1400`, `006e2484`–`006e2575`): when the
/// anchor's city carries `CITY_UNDER_ATTACK` (`city_flags & 2`), a winning
/// candidate whose cell or one of its eight compass neighbours holds an
/// object of a leader `who` is at war with is refused. The walk is nine
/// cells (`move_x/move_y[0..9]`, a byte index stepped by 4 to `0x24`), so
/// an enemy two cells off refuses nothing. The 2017 sample's computer 1
/// sited a Barracks at cell (49, 40) on 4182 in ours, beside the person's units, and elsewhere in the
/// original, two jitter draws against four.
#[test]
fn an_attacked_city_s_site_keeps_clear_of_the_enemy() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, c0) = city_at(&mut sim, &t, 0, 8, 8);
    let place = |sim: &mut Sim| {
        assert!(sim.produce_building(0, t.granary, b0, Some(c0), false));
        let g = sim
            .buildings
            .iter()
            .position(|b| b.alive && b.ty == Some(t.granary))
            .expect("a Granary");
        sim.buildings[g].pos
    };
    let at = place(&mut sim.clone());
    let c = at.cell();
    let centre = |dx: i32| {
        Pos::new(
            (c.x + dx) * UNITS_PER_CELL + UNITS_PER_CELL / 2,
            c.y * UNITS_PER_CELL + UNITS_PER_CELL / 2,
        )
    };
    // `world_sim` seats 0 and 1 at war; a unit of 0's own is no enemy.
    let with_unit = |owner: crate::Player, dx: i32, attacked: bool| {
        let mut s = sim.clone();
        s.add_unit(Unit::new(owner, 0, centre(dx), 40));
        s.cities.cities[c0].no_heal = attacked;
        place(&mut s).cell()
    };
    assert_eq!(with_unit(1, 0, false), c, "not under attack: no walk");
    assert_eq!(with_unit(0, 0, true), c, "its own unit is no enemy");
    assert_ne!(with_unit(1, 0, true), c, "an enemy in the cell");
    assert_ne!(with_unit(1, 1, true), c, "an enemy one cell over");
    assert_eq!(with_unit(1, 2, true), c, "two cells over is past the nine");
}

/// **A dead enemy still on the map refuses an attacked city's site** (item
/// 5184, `docs/RECGAME.md` §66): the walk reads each chain link's owner and
/// `is_enemy` and nothing else (`006e2504`–`006e254e`), so a body still on
/// its cell's chain refuses the cell, and one taken off it does not. Run2365's
/// packet at 4957 refuses who 2's Air Defense Gun at (10, 53) on who 4's
/// body `4/29` (flags 0) in (11, 52); ours read health and passed it.
///
/// Made to fail with a liveness test in the walk: the body refuses nothing.
#[test]
fn an_attacked_city_s_site_keeps_clear_of_an_enemy_body() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, c0) = city_at(&mut sim, &t, 0, 8, 8);
    sim.cities.cities[c0].no_heal = true;
    let place = |sim: &mut Sim| {
        assert!(sim.produce_building(0, t.granary, b0, Some(c0), false));
        let g = sim
            .buildings
            .iter()
            .position(|b| b.alive && b.ty == Some(t.granary))
            .expect("a Granary");
        sim.buildings[g].pos.cell()
    };
    let c = place(&mut sim.clone());
    let centre = Pos::new(
        (c.x + 1) * UNITS_PER_CELL + UNITS_PER_CELL / 2,
        c.y * UNITS_PER_CELL + UNITS_PER_CELL / 2,
    );
    let with_body = |on_chain: bool| {
        let mut s = sim.clone();
        let u = s.add_unit(Unit::new(1, 0, centre, 40));
        s.units[u].health = 0;
        assert!(!s.units[u].alive());
        if !on_chain {
            s.chain_remove(u);
        }
        place(&mut s)
    };
    assert_ne!(with_body(true), c, "a body on the chain one cell over");
    assert_eq!(with_body(false), c, "a body off the chain is not met");
}

/// **A Fort's site is scored with the danger of its cell** (item 1716,
/// `docs/AI.md` §187). `Leader::produce_building`'s Fort arm adds
/// `danger[who][cell / 2] / 4` (`006e2131`–`006e216b`) ahead of the
/// owner-of-the-border test, so a leader's Redoubt goes where the danger
/// map is high: Great Sahara's Persians placed theirs on 2782 at
/// (36576, 26784) in the original and at (37344, 21408) in ours, where the
/// term was missing.
///
/// Made to fail once with the term removed: the danger a cell carries
/// changes nothing and the Fort stands where it did without it.
#[test]
fn a_fort_is_placed_where_the_danger_is() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, c0) = city_at(&mut sim, &t, 0, 8, 8);
    let place = |sim: &mut Sim| {
        assert!(sim.produce_building(0, t.fort, b0, Some(c0), false));
        let g = sim
            .buildings
            .iter()
            .position(|b| b.alive && b.ty == Some(t.fort))
            .expect("a Fort");
        sim.buildings[g].pos
    };
    let plain = place(&mut sim.clone());
    let moved = [(2, 2), (3, 0), (0, 3), (4, 4), (-2, 2), (2, -2)]
        .iter()
        .any(|&(dx, dy)| {
            let mut hot = sim.clone();
            let at = Cell::new(plain.cell().x + dx, plain.cell().y + dy);
            hot.world.set_danger_at(0, at, 400_000);
            place(&mut hot).cell() != plain.cell()
        });
    assert!(moved, "the danger a cell carries draws the Fort to it");
}

/// **A wide Fort's city-radius halving reads the cell's centre tile** (item
/// 5010, `docs/RECGAME.md` §22.1). The no-city arm scores `d × 1000` and
/// halves it when the tile word at `(4x + 2, 4y + 2)` carries
/// `CITY_RADIUS` (`006e1ef9`–`006e1f24`), whatever the type's size. An 8×8
/// type's padded site sits on `(4x + 4, 4y + 4)`, the next cell's corner:
/// run1967's Red Fort scored every city's site twice or half theirs there.
///
/// Made to fail with the site's tile read again: the two worlds swap.
#[test]
fn a_wide_fort_s_city_radius_is_read_at_the_cell_s_centre() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let red = sim.add_build_type(bt(Ident::Other, Some(t.fort), "ean", 8, 8, 2000, 2000, 10));
    let (b0, c0) = city_at(&mut sim, &t, 0, 32, 32);
    sim.frame = 100;
    let list = |sim: &mut Sim| {
        crate::ai::ai_place::compares::start();
        sim.produce_building(0, red, b0, Some(c0), false);
        crate::ai::ai_place::compares::take().expect("armed")
    };
    let first = list(&mut sim.clone());
    let &(x, y, _) = first.first().expect("the spiral compares a cell");
    let centre = Cell::new(x, y).centre_tile();
    let site = Pos::new(x * 4 + 4, y * 4 + 4);
    let with = |on: Pos, off: Pos| {
        let mut s = sim.clone();
        let m = s.world.tile_mask(on);
        s.world.set_tile_mask(on, m | tile::CITY_RADIUS);
        let m = s.world.tile_mask(off);
        s.world.set_tile_mask(off, m & !tile::CITY_RADIUS);
        let l = list(&mut s);
        assert_eq!((l[0].0, l[0].1), (x, y), "the same first cell");
        l[0].2
    };
    let centre_marked = with(centre, site);
    let site_marked = with(site, centre);
    assert!(
        centre_marked < site_marked,
        "the centre's mark halves ({centre_marked}), the site's does not ({site_marked})"
    );
}

/// **Under the assassin's rule a Fort's cell weighs 16 for the target's
/// runner-up claim and 4 for another's** (`Leader::produce_building@006e1400:553`,
/// `006e21fb`-`006e222e`; item 5607, `docs/RECGAME.md` §244.3). The original
/// run on run2906's packet (`tools/recomp/assassin_readers.py`): 16 where the
/// byte `+0x10` is the leader's target, 4 for every other rival's and for a
/// −2, 8 for all of them under style 1.
#[test]
fn a_fort_s_cell_weighs_sixteen_for_the_target_s_claim() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, c0) = city_at(&mut sim, &t, 0, 32, 32);
    sim.frame = 100;
    sim.territory.players.resize_with(3, Default::default);
    sim.leaders.defeated.resize(3, false);
    let list = |sim: &mut Sim| {
        crate::ai::ai_place::compares::start();
        sim.produce_building(0, t.fort, b0, Some(c0), false);
        crate::ai::ai_place::compares::take().expect("armed")
    };
    let &(x, y, _) = list(&mut sim.clone()).first().expect("a cell");
    let at = Cell::new(x, y);
    let mut d = sim.world.cell_data(at);
    // The value's own term, `0xff - val`, is out of the way.
    d.val = 0xff;
    sim.world.set_cell_data(at, d);
    let scored = |style: i32, target: usize, second: Owner| {
        let mut s = sim.clone();
        let first = s.world.owner(at);
        s.world.set_owner(at, first, second);
        s.ai.lobby.team_style = style;
        s.ai.lobby.start_list = [0, target, 3 - target, 3, 4, 5, 6, 7];
        assert_eq!(s.leader_target(0) as usize, target);
        let l = list(&mut s);
        assert_eq!((l[0].0, l[0].1), (x, y), "the same first cell");
        l[0].2
    };
    let one = scored(1, 1, Owner::Player(1)) / 8;
    assert!(one > 0);
    for target in [1, 2] {
        let (hunted, other) = (target as Player, 3 - target as Player);
        assert_eq!(scored(2, target, Owner::Player(hunted)), one * 16);
        assert_eq!(scored(2, target, Owner::Player(other)), one * 4);
        assert_eq!(scored(2, target, Owner::Ambiguous), one * 4, "a -2");
        assert_eq!(scored(1, target, Owner::Player(hunted)), one * 8);
        assert_eq!(scored(1, target, Owner::Player(other)), one * 8);
    }
}

/// **A runner-up claim of −2 is a foreign one to a Fort** (item 4987,
/// `docs/RECGAME.md` §17.4). The Fort arm halves a cell whose `+0x10` byte
/// is the leader's own or −1 and asks `LeaderData::is_ally` otherwise
/// (`006e2177`–`006e21a7`); `is_ally(−2)` reads `diplos[−2]`, which is
/// `chat_status[6]`, never 2, so −2 takes the `× 8`. Run1959's packet on
/// row 98: who=1's Redoubt scores (18, 12) at 560168 = (7000 − 1) × 8 × 10 +
/// 248, where ours halved it to 35238 and kept (16, 8).
///
/// Made to fail with [`Owner::Ambiguous`] halved again: the claim draws
/// nothing and the Fort stands where it did.
#[test]
fn a_fort_counts_a_minus_two_runner_up_as_a_foreign_claim() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b0, c0) = city_at(&mut sim, &t, 0, 8, 8);
    let place = |sim: &mut Sim| {
        assert!(sim.produce_building(0, t.fort, b0, Some(c0), false));
        let g = sim
            .buildings
            .iter()
            .position(|b| b.alive && b.ty == Some(t.fort))
            .expect("a Fort");
        sim.buildings[g].pos.cell()
    };
    let plain = place(&mut sim.clone());
    let mut drawn = 0;
    for &(dx, dy) in &[(2, 2), (3, 0), (0, 3), (4, 4), (-2, 2), (2, -2)] {
        let at = Cell::new(plain.x + dx, plain.y + dy);
        let first = sim.world.owner(at);
        let mut unowned = sim.clone();
        unowned.world.set_owner(at, first, Owner::None);
        assert_eq!(place(&mut unowned), plain, "an unclaimed runner-up halves");
        let mut amb = sim.clone();
        amb.world.set_owner(at, first, Owner::Ambiguous);
        if place(&mut amb) == at {
            drawn += 1;
        }
    }
    assert!(drawn > 0, "a −2 runner-up draws the Fort to its cell");
}

/// **The city alarm: a light hit raids, a heavy one attacks, and the
/// capital keeps its own clock** (item 2235, `docs/GOLDEN.md` §81;
/// `Object::do_damage@0064a480`'s building branch, [`Sim::city_alarm`]).
/// Heavy is a siege shooter or `damage + dealt` at the ceiling — `hits / 10`
/// for a city or a fort or tower, `hits / 4` for anything else. A
/// non-capital city takes `attack_stamp` and `raid_stamp` on a heavy hit and
/// raises the alarm once in 300 frames; the capital takes neither, and its
/// leader's `capital_stamp[attacker]` keeps the 300 frames instead.
///
/// Made to fail with the ceiling's `/ 10` taken to `/ 4` (the second
/// assertion), with the siege term dropped (the fifth), and with the
/// capital arm writing the city's stamps (the last block).
#[test]
fn the_city_alarm_raids_light_attacks_heavy_and_spares_the_capital_s_stamps() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 1, 8, 8);
    let barracks = sim
        .place_building(1, t.barracks, tile_pos(15, 8))
        .unwrap_or_else(|e| panic!("the barracks should place: {e:?}"));
    finish(&mut sim, barracks);
    assert_eq!(
        sim.buildings[barracks].city,
        Some(c),
        "the fixture's member"
    );
    let foot = sim.add_unit_type(hoplite_type(t.barracks));
    let shooter = spawn(&mut sim, 0, foot, tile_pos(4, 4));
    sim.cities.cities[c].capital = false;
    let hits = sim.buildings[b].hits_now();
    let alarm = |s: &mut Sim, at: usize, siege: bool, whole: i32, f: i64| {
        s.city_alarm(
            combat::Obj::Unit(shooter),
            combat::Obj::Building(at),
            siege,
            whole,
            f,
        )
    };
    // A city's ceiling is a tenth: one short is a raid.
    sim.buildings[b].damage = hits / 10 - 6;
    assert!(!alarm(&mut sim, b, false, 5, 700));
    assert_eq!(
        (
            sim.cities.cities[c].raid_stamp,
            sim.cities.cities[c].attack_stamp
        ),
        (700, 0),
        "a light hit raids"
    );
    // At the ceiling: an attack, and the alarm.
    assert!(alarm(&mut sim, b, false, 6, 710));
    assert_eq!(
        (
            sim.cities.cities[c].raid_stamp,
            sim.cities.cities[c].attack_stamp
        ),
        (710, 710)
    );
    // Inside 300 frames the stamps move and the alarm does not.
    assert!(!alarm(&mut sim, b, false, 6, 900));
    assert_eq!(sim.cities.cities[c].attack_stamp, 900);
    // A siege shooter is heavy on an undamaged Barracks.
    let bh = sim.buildings[barracks].hits_now();
    assert!(alarm(&mut sim, barracks, true, 1, 1300));
    assert_eq!(sim.cities.cities[c].attack_stamp, 1300);
    // Anything else's ceiling is a quarter: a tenth is still a raid.
    sim.buildings[barracks].damage = bh / 10;
    assert!(!alarm(&mut sim, barracks, false, 1, 1400));
    assert_eq!(
        (
            sim.cities.cities[c].raid_stamp,
            sim.cities.cities[c].attack_stamp
        ),
        (1400, 1300)
    );
    // The capital: a heavy hit writes neither city stamp, and raises the
    // alarm on the leader's clock.
    sim.cities.cities[c].capital = true;
    assert!(alarm(&mut sim, barracks, true, 1, 1500));
    assert_eq!(
        (
            sim.cities.cities[c].raid_stamp,
            sim.cities.cities[c].attack_stamp
        ),
        (1400, 1300),
        "the capital's heavy arm writes no city stamp"
    );
    assert_eq!(sim.ai.ai[1].capital_stamp[0], 1500);
    assert!(!alarm(&mut sim, barracks, true, 1, 1700));
    assert_eq!(sim.ai.ai[1].capital_stamp[0], 1500, "stamped only past 300");
    assert!(!alarm(&mut sim, barracks, false, 1, 1710));
    assert_eq!(
        sim.cities.cities[c].raid_stamp, 1710,
        "a light hit on the capital raids"
    );
}

/// Item 2474 (`docs/GOLDEN.md` §90): the console's `finish` on a selected
/// unfinished building (`Console::hurry_action@007c3810`, `this != 0`).
/// `BuildData::is_active` clear → vslot `0x1a8`, `Build::activate(0, 1, 1)`;
/// then `job_counter += 10000`, then `do_queue(0)`. A site a builder left
/// unfinished is a finished building in the city, and a finished one is
/// only paid the 10000.
#[test]
fn finish_activates_a_site_and_pays_the_counter() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 32)).unwrap();
    assert!(!sim.buildings[b].active, "a placed site is unfinished");
    let before = sim.buildings[b].job_counter;
    sim.cheat_finish(b);
    assert!(sim.buildings[b].active);
    assert_eq!(sim.buildings[b].job_counter, before + 10_000);
    sim.cheat_finish(b);
    assert_eq!(
        sim.buildings[b].job_counter,
        before + 20_000,
        "a finished building is only paid"
    );
}

/// Item 2500 (`docs/GOLDEN.md` §91): the console's `finish` on a finished
/// building with a queue — `Console::hurry_action@007c3810`'s queue arm,
/// listing `7c3a33`..`7c3a4b`: `cmpl $0, this; movl $10000; cmovne
/// train_time` — the console's own form (`this != 0`, `run_cmd` case 0x51)
/// adds the head's **train time**, and only the keymap's `this == 0` form
/// adds 10000. The added slot is the head, or — when the head's counter
/// already equals its train time — the first non-unit entry behind it.
#[test]
fn finish_pays_the_queue_head_its_train_time() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.init_build(0, t.barracks, tile_pos(40, 32), false);
    finish(&mut sim, b);
    let ty = sim.add_unit_type(UnitType {
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free()
        },
        hits: 40,
        ..UnitType::default()
    });
    sim.roster.muster[0].researched[ty] = true;
    sim.roster.muster[0].cap = 1000;
    let c = [0; crate::economy::RESOURCES];
    sim.buildings[b]
        .queue
        .items
        .push(crate::cities::production::Item::queued(ty, &c));
    let target = sim.queue_target(b, 0);
    assert!(
        target > 0 && target != 10_000,
        "a train time to tell from 10000"
    );
    let site = sim.buildings[b].job_counter;
    sim.cheat_finish(b);
    assert_eq!(
        sim.buildings[b].job_counter,
        site + 10_000,
        "the building's own +0x48"
    );
    let head = &sim.buildings[b].queue.items;
    assert!(
        head.is_empty() || head[0].job_counter == target,
        "the head was paid its train time (or has trained)"
    );
}

/// Item 2543 (`docs/GOLDEN.md` §94): the console's `finish` is `run_cmd` case
/// `0x4f`, not `hurry`'s `0x51` — it pays the held entry **500000** where
/// `hurry` pays a train time, and the building's own counter 500000 where
/// `hurry` pays 10000. Run868's Special Forces entry (5700, target 36000)
/// completes on the `finish` frame, and run870b's (600) with it.
#[test]
fn finish_pays_the_entry_and_the_building_500000() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.init_build(0, t.barracks, tile_pos(40, 32), false);
    finish(&mut sim, b);
    let ty = sim.add_unit_type(UnitType {
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free()
        },
        hits: 40,
        ..UnitType::default()
    });
    sim.roster.muster[0].researched[ty] = true;
    sim.roster.muster[0].cap = 1000;
    let c = [0; crate::economy::RESOURCES];
    sim.buildings[b]
        .queue
        .items
        .push(crate::cities::production::Item::queued(ty, &c));
    let site = sim.buildings[b].job_counter;
    sim.cheat_finish_all(b);
    assert_eq!(
        sim.buildings[b].job_counter,
        site + 500_000,
        "the building's own counter takes 500000, not hurry's 10000"
    );
    assert!(
        sim.buildings[b].queue.items.is_empty(),
        "500000 completes any entry in one pass, as a train time does the head"
    );
}

/// **A city at its ceiling keeps its fraction** (item 2677, `docs/AI.md`
/// §230): `Object::take_damage@00652020`'s city arm sets `damage` to
/// `hits(0)` and leaves `+0x3b` as the blow left it — run866's capital
/// `0/2000` steps `damage_frac` 10, 15, 4, 9 … at 1560 of 1560 from 5161.
/// Made to fail by zeroing the fraction at the clamp.
#[test]
fn a_city_at_its_ceiling_keeps_its_damage_fraction() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let foot_ty = sim.add_unit_type(hoplite_type(t.barracks));
    let by = spawn(&mut sim, 1, foot_ty, tile_pos(36, 32));
    sim.units[by].on_map = true;
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits_now();
    bd.damage_frac = 10;
    bd.sync_health();
    for want in [15, 4, 9] {
        sim.damage_building(
            b,
            combat::Sixteenths { whole: 46, frac: 5 },
            Some(combat::Obj::Unit(by)),
            5161,
            false,
        );
        let bd = &sim.buildings[b];
        assert_eq!((bd.damage, bd.damage_frac), (bd.hits_now(), want));
    }
}

/// **The site-abandon disband** (item 4914, `docs/RECGAME.md` §17.2):
/// `Object::take_damage@00652020:345`–`:361`, the alive arm, disbands a
/// computer's unfinished site marked `build_masks & 0x2000` once the blow
/// leaves `hits(0) <= 2 * damage`, and the call answers as a kill. Row 58's
/// `1/2040` (run1903) is marked on 4176 and its next blow, 410 against 473,
/// takes it off theirs' builds line on 4177. Unmarked, a person's, or under
/// half: the site stands.
#[test]
fn a_computer_s_abandoned_site_is_disbanded_by_the_blow_past_half() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let site = |s: &mut Sim, who: Player, x: i32, marked: bool| {
        let b = s.init_build(who, t.barracks, tile_pos(x, 14), false);
        let bd = &mut s.buildings[b];
        assert!(!bd.active, "a site");
        bd.job_counter = 5000;
        bd.construct_hits = 100;
        bd.damage = 0;
        bd.no_builder = marked;
        bd.sync_health();
        b
    };
    let blow = |whole| combat::Sixteenths { whole, frac: 0 };
    // Unmarked: past half and standing.
    let b = site(&mut sim, 1, 6, false);
    let taken = sim.damage_building(b, blow(60), None, 100, false);
    assert!(
        matches!(taken, combat::Taken::Alive { .. }) && sim.buildings[b].alive,
        "unmarked"
    );
    // A person's marked site stands too.
    let b = site(&mut sim, 0, 12, true);
    let taken = sim.damage_building(b, blow(60), None, 100, false);
    assert!(
        matches!(taken, combat::Taken::Alive { .. }) && sim.buildings[b].alive,
        "a person's"
    );
    // A computer's: 49 leaves 98 under 100, and the next point disbands it.
    let b = site(&mut sim, 1, 18, true);
    let taken = sim.damage_building(b, blow(49), None, 100, false);
    assert!(
        matches!(taken, combat::Taken::Alive { .. }) && sim.buildings[b].alive,
        "under half"
    );
    assert_eq!(sim.buildings[b].hits_now(), 100);
    let taken = sim.damage_building(b, blow(1), None, 101, false);
    assert!(
        matches!(
            taken,
            combat::Taken::Died {
                lost: 1,
                overflow: 0
            }
        ),
        "{taken:?}"
    );
    assert!(!sim.buildings[b].alive, "disbanded");
}

/// **A building's blow on a site is quadrupled once, upstream** (item
/// 5085, `docs/COMBAT.md` §7.2): `ObjectData::get_damage@00644130`'s
/// `iVar8 << 2` is the only quadrupling (`combat::damage` step 6), and
/// `Object::take_damage@00652020` takes the blow as it comes. Row 97's
/// who=1 site `1/2128` (TI 446, run2088) took a building's 70 on 23580 with
/// `construct_hits` 177: theirs' `damage` 70 and the site standing, where
/// ours quadrupled it again to 280 and closed it.
#[test]
fn a_building_s_blow_on_a_site_is_taken_as_it_comes() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let site = sim.init_build(1, t.barracks, tile_pos(6, 14), false);
    let by = sim.init_build(0, t.barracks, tile_pos(18, 14), false);
    sim.buildings[by].active = true;
    let bd = &mut sim.buildings[site];
    assert!(!bd.active, "a site");
    bd.job_counter = 5000;
    bd.construct_hits = 177;
    bd.damage = 0;
    bd.sync_health();
    let taken = sim.damage_building(
        site,
        combat::Sixteenths { whole: 70, frac: 0 },
        Some(combat::Obj::Building(by)),
        23579,
        false,
    );
    assert!(
        matches!(taken, combat::Taken::Alive { lost: 70 }),
        "{taken:?}"
    );
    let bd = &sim.buildings[site];
    assert!(bd.alive, "the site stands");
    assert_eq!((bd.damage, bd.health), (70, 107));
    assert_eq!(
        bd.job_counter,
        5000 - 70 * 50,
        "its progress loses the blow's 70"
    );
}

/// **Relics take a third off a research job, read live** (item 3318,
/// `docs/AI.md` §264): `train_time@006508c0`'s research block scales the
/// time by `100 − RELICS_RESEARCH_SPEED` while the leader holds Relics, so a
/// job already running finishes sooner the frame the rare arrives — run896b's
/// Spanish Chemistry at the Library `1/2005`. Another rare does nothing.
#[test]
fn relics_take_a_third_off_a_research_job() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let senate_t = tree.add(tech::TypeDef::building("Senate"));
    let monarchy = tree.add(tech::TypeDef::gov("Monarchy", 0, 0).at(senate_t));
    tree.types[monarchy].job_time = 350;
    sim.set_tech_tree(tree);
    let plain = sim.tech_time(0, monarchy);
    sim.economy.ledgers[0].rare |= 1 << (economy::SALT - economy::BASE_RARE);
    assert_eq!(sim.tech_time(0, monarchy), plain, "Salt is not Relics");
    sim.economy.ledgers[0].rare |= 1 << (economy::RELICS - economy::BASE_RARE);
    assert_eq!(sim.tech_time(0, monarchy), 67 * plain / 100);
    assert_eq!(sim.tech_time(1, monarchy), plain, "and only its holder's");
}

/// **The lobby's Tech Cost moves a research's time** (item 5403,
/// `docs/RECGAME.md` §196.3): `ObjectData::train_time@006508c0`'s research
/// block, past the handicap and ahead of the science speedup, reads
/// `info.tech_cost` and takes `t × 2 / 3` at 0 or 2 and `t × 3 / 2` at 4, 6
/// or 8; 1, 3, 5 and 7 leave it alone. The term follows Relics, so a leader
/// holding both truncates twice in that order. run2793's capital
/// (`builds` 2005) finishes its head at 13,333 under value 0 where ours ran
/// to 20,000; run2794's runs past 20,100 under value 4.
#[test]
fn the_lobby_s_tech_cost_moves_a_research_s_time() {
    use crate::cities::production::Adjust;
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let senate_t = tree.add(tech::TypeDef::building("Senate"));
    let monarchy = tree.add(tech::TypeDef::gov("Monarchy", 0, 0).at(senate_t));
    let classical = tree.add(tech::TypeDef::age("Classical Age", 1));
    for t in [monarchy, classical] {
        tree.types[t].job_time = 301;
    }
    sim.set_tech_tree(tree);
    assert_eq!(sim.ai.lobby.tech_cost, 3);
    let plain = [monarchy, classical].map(|t| sim.tech_time(0, t));
    for (tc, want) in [
        (0, [plain[0] * 2 / 3, plain[1] * 2 / 3]),
        (1, plain),
        (2, [plain[0] * 2 / 3, plain[1] * 2 / 3]),
        (4, [plain[0] * 3 / 2, plain[1] * 3 / 2]),
        (5, plain),
        (6, [plain[0] * 3 / 2, plain[1] * 3 / 2]),
        (7, plain),
        (8, [plain[0] * 3 / 2, plain[1] * 3 / 2]),
    ] {
        sim.ai.lobby.tech_cost = tc;
        assert_eq!(
            [monarchy, classical].map(|t| sim.tech_time(0, t)),
            want,
            "tech_cost {tc}"
        );
    }
    // After Relics, in that order: each step truncates.
    sim.ai.lobby.tech_cost = 0;
    sim.economy.ledgers[0].rare |= 1 << (economy::RELICS - economy::BASE_RARE);
    assert_eq!(sim.tech_time(0, monarchy), 67 * plain[0] / 100 * 2 / 3);
    // A unit's or a building's research job takes the same block.
    assert_eq!(
        sim.research_tail(0, None),
        vec![Adjust::Scale(67), Adjust::Ratio(2, 3)]
    );
    sim.ai.lobby.tech_cost = 8;
    assert_eq!(
        sim.research_tail(1, None),
        vec![Adjust::Ratio(3, 2)],
        "who 1 holds no Relics"
    );
    // **And ahead of the science speedup** (the pass's reader A, F16): with
    // a Science epoch past the type's level the speedup closes the block,
    // so the term's place against it is seen; moving the term after the
    // speedup turns this red.
    sim.ai.lobby.tech_cost = 0;
    sim.tech[0].epoch[tech::Line::Science.index()] = 1;
    let off = sim.tables.tuning.tech_science_speedup;
    assert!(off > 0, "a speedup to order against");
    assert_eq!(
        sim.research_tail(0, None),
        vec![Adjust::Scale(67), Adjust::Ratio(2, 3), Adjust::Off(off)]
    );
    // **And in `tech_time` too** (item 5449, with reader A's F16 above): with a Science epoch the speedup fires (a government's raw
    // `AGE` is −1, a level behind), and the term truncates before it. The
    // base is the type's own time, 30,100; `plain` above already carries
    // the epoch-0 speedup. 30,100 → 20,167 → 30,250 → 24,200, where the
    // term past the speedup reads 24,201. Red with the term moved past the
    // speedup in either tail.
    sim.ai.lobby.tech_cost = 8;
    sim.tech[0].epoch[tech::Line::Science.index()] = 1;
    let base = crate::cities::production::research_tick(
        301 * crate::cities::production::TIME_SCALE,
        sim.tables.tuning.research_tick_premium,
    );
    let speedup = |level| {
        crate::cities::production::science_speedup(&sim.tables.tuning, 1, level)
            .expect("the speedup fires below the epoch")
    };
    let (gov, plain_tech) = (
        speedup(sim.tables.tech_tree.types[monarchy].age),
        speedup(0),
    );
    assert_eq!(
        sim.research_tail(0, None),
        vec![Adjust::Scale(67), Adjust::Ratio(3, 2), plain_tech]
    );
    let at = |tail: &[Adjust]| crate::cities::production::adjusted(base, tail);
    let ours = at(&[Adjust::Scale(67), Adjust::Ratio(3, 2), gov]);
    assert_ne!(
        ours,
        at(&[Adjust::Scale(67), gov, Adjust::Ratio(3, 2)]),
        "the two orders part on this time"
    );
    assert_eq!(
        sim.tech_time(0, monarchy),
        ours,
        "the term, then the speedup"
    );
}

/// **The Greeks research an age or a library epoch in half the time**
/// (item 3326, `docs/AI.md` §266): `ObjectData::train_time@006508c0`'s
/// `has_tribe_bonus(5)` arm, `t × 100 / (GREEK_RESEARCH_SPEED + 100)`, is
/// reached from the age and epoch branches only — a government divides
/// past it. run957b's Greeks hold City State on 176, where ours was still
/// researching it.
#[test]
fn the_greeks_halve_an_age_or_an_epoch_and_nothing_else() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let senate_t = tree.add(tech::TypeDef::building("Senate"));
    let city_state = tree.add(tech::TypeDef::epoch("City State", tech::Line::Civic, 0));
    let classical = tree.add(tech::TypeDef::age("Classical Age", 1));
    let monarchy = tree.add(tech::TypeDef::gov("Monarchy", 0, 0).at(senate_t));
    for t in [city_state, classical, monarchy] {
        tree.types[t].job_time = 350;
    }
    sim.set_tech_tree(tree);
    let plain = [city_state, classical, monarchy].map(|t| sim.tech_time(0, t));
    sim.tech[0].has_city = true;
    sim.tech[0].power = Some(crate::cities::nations::power::GREEKS);
    assert_eq!(sim.tech_time(0, city_state), plain[0] * 100 / 200);
    assert_eq!(sim.tech_time(0, classical), plain[1] * 100 / 200);
    assert_eq!(
        sim.tech_time(0, monarchy),
        plain[2],
        "a government is past the arm"
    );
    assert_eq!(
        sim.tech_time(1, city_state),
        plain[0],
        "and only the Greeks'"
    );
}

/// **A plain tech another seat holds is researched faster, read live**
/// (item 3783, `docs/GOLDEN.md` §149.9): `train_time@006508c0`'s
/// `LAB_006513c0` takes a final, a building tech or a government that `n`
/// leaders hold (`TypeData::count_discovered`) to
/// `t × (num_players − n + 1) / (num_players + 1)`. An age is past the
/// term. The first melee's
/// who=1 Despotism finishes on 958, the frame after who=2's, where ours ran
/// on to 982.
#[test]
fn a_plain_tech_another_seat_holds_is_researched_faster() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let senate_t = tree.add(tech::TypeDef::building("Senate"));
    let classical = tree.add(tech::TypeDef::age("Classical Age", 1));
    let despotism = tree.add(tech::TypeDef::gov("Despotism", 0, 1).at(senate_t));
    for t in [classical, despotism] {
        tree.types[t].job_time = 400;
    }
    sim.set_tech_tree(tree);
    let n = sim.territory.players.len() as i32;
    assert!(n >= 2, "two seats at least");
    let plain = [classical, despotism].map(|t| sim.tech_time(0, t));
    sim.tech[1].tech[despotism] = true;
    sim.tech[1].tech[classical] = true;
    assert_eq!(sim.tech_time(0, despotism), plain[1] * n / (n + 1));
    assert_eq!(
        sim.tech_time(0, classical),
        plain[0],
        "an age is past the term"
    );
    sim.tech[0].tech[despotism] = true;
    assert_eq!(
        sim.tech_time(1, despotism),
        plain[1] * (n - 1) / (n + 1),
        "two holders, the researcher's own bit among them"
    );
}

/// **A decoy counts for neither side of the capture tally** (item 3318,
/// `docs/AI.md` §264): `check_capture@006276a0`'s object loop skips a unit
/// whose `unit_masks & 1` is set. Two hoplites against the base of 2 do not
/// take a city at zero, and a third that is a decoy does not tip it —
/// Great Sahara's capital fell eight frames early to who=1's decoy `1/104`.
#[test]
fn a_decoy_does_not_count_in_the_capture_tally() {
    let setup = |decoy: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        let bd = &mut sim.buildings[b];
        bd.damage = bd.hits;
        bd.sync_health();
        sim.frame = 1000;
        let hs: Vec<usize> = (0..3)
            .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
            .collect();
        sim.units[hs[0]].decoy = decoy;
        (sim, b, hs[2])
    };
    let (mut sim, b, h) = setup(false);
    assert!(
        sim.check_capture(b, h),
        "three hoplites against the base of 2"
    );
    let (mut sim, b, h) = setup(true);
    assert!(
        !sim.check_capture(b, h),
        "a decoy among them: two against two holds"
    );
}

/// **A Maya building costs a quarter less timber** (item 3338, `docs/AI.md`
/// §273): `TypeData::get_cost@00664090:973`–`987` takes
/// `MAYA_BUILDING_TIMBER` off the timber of every building but a wonder and
/// the listed military, naval, tower and fort types, for a leader with tribe
/// bonus 1. run966b's 776 has theirs' who=1 place a building with 21 timber
/// in hand where ours could not pay.
///
/// Made to fail with the arm's application dropped, and with the Barracks
/// taken out of the list.
#[test]
fn a_maya_building_costs_a_quarter_less_timber() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let timber = economy::Resource::Timber.index();
    // The arm reads the tree's `TypeIndex`; the fallback for a type outside
    // the tree is checked last.
    sim.tables.build_types[t.senate].tree = Some(0x1b6);
    sim.tables.build_types[t.barracks].tree = Some(crate::cities::nations::ty::BARRACKS);
    let senate = sim.building_price(0, t.senate);
    let barracks = sim.building_price(0, t.barracks);
    assert_ne!(senate[timber], 0, "a Senate costs timber");
    assert_ne!(barracks[timber], 0, "a Barracks costs timber");
    sim.cities.nation[0].maya = true;
    assert_eq!(sim.tables.tuning.maya_building_timber, 25);
    let off = sim.building_price(0, t.senate);
    assert_eq!(off[timber], 75 * senate[timber] / 100, "timber");
    for r in (0..economy::RESOURCES).filter(|&r| r != timber) {
        assert_eq!(off[r], senate[r], "only timber: {r}");
    }
    assert_eq!(
        sim.building_price(0, t.barracks),
        barracks,
        "a Barracks is listed"
    );
    assert_eq!(sim.building_price(1, t.senate), senate, "another nation's");
    sim.tables.build_types[t.barracks].tree = None;
    assert_eq!(
        sim.building_price(0, t.barracks),
        barracks,
        "outside the tree, by its ident"
    );
}

/// **A British building of the anti-air line costs a quarter less** (item 4941, `docs/RECGAME.md` §17.4):
/// `TypeData::get_cost@00664090:988`–`995` takes `BRITISH_AA_COST` off every good of a type that
/// `is(AIRDEFENSE 0x20b, 0)`, a lineage test, for a leader with tribe bonus `0xb`. Row 98's British Radar
/// `2/2004` (0x20c), placed on 6558, leaves who=2 30 more of two goods in theirs' leaders line than here
/// without it.
///
/// Made to fail with the arm's application dropped, and with the lineage put back on the ident alone.
#[test]
fn a_british_anti_air_building_costs_a_quarter_less_through_its_lineage() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let mk = |ident, from| BuildType {
        ident,
        from,
        job_time: 300,
        x_size: 2,
        y_size: 2,
        price: sim.tables.build_types[t.senate].price.clone(),
        ..BuildType::default()
    };
    let (gun, radar) = (mk(Ident::AirDefense, None), mk(Ident::Other, None));
    let gun = sim.add_build_type(gun);
    let mut radar = radar;
    radar.from = Some(gun);
    let radar = sim.add_build_type(radar);
    let plain = sim.building_price(0, radar);
    let senate = sim.building_price(0, t.senate);
    assert!(plain.iter().any(|&c| c != 0), "the radar costs something");
    sim.cities.nation[0].british = true;
    assert_eq!(sim.tables.tuning.british_aa_cost, 25);
    let off = sim.building_price(0, radar);
    for r in 0..economy::RESOURCES {
        assert_eq!(off[r], 75 * plain[r] / 100, "the radar, good {r}");
    }
    assert_eq!(sim.building_price(1, radar), plain, "another nation's");
    assert_eq!(
        sim.building_price(0, t.senate),
        senate,
        "a Senate is not the line"
    );
}

/// **A script that asks for a tech already in research is refused**
/// (`ScenarioFuncSet::research_tech_with_cost@009ee700` →
/// `BuildData::can_queue@004d2030` → `could_queue@0062da50` →
/// `BuildData::can_make@0062db10`, whose tech arm returns 0 on
/// `LeaderData::researching`). `economic.bhs` asks for The Art of War in its
/// population preamble and again in its step 24 in the same run; the
/// original answers the second with 0 and the script stays on 24 (item
/// 3343, the Bantu word 4376).
#[test]
fn a_script_s_second_ask_for_a_tech_in_research_is_refused() {
    use crate::ai::ai_host::ScriptHost;
    use crate::ai::bhs::{Host, Value};
    use crate::tech::{Line, TechTree, TypeDef};
    let food = economy::Resource::Food.index();
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let library_t = tree.add(TypeDef::building("Library"));
    let written_word = tree.add(TypeDef::epoch("Written Word", Line::Science, 0).at(library_t));
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.library].tree = Some(library_t);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let lib = sim.init_build(0, t.library, tile_pos(36, 32), false);
    finish(&mut sim, lib);
    sim.economy.ledgers[0].bucket[food] = 1_000;
    let ask = |sim: &mut Sim| {
        ScriptHost { sim, who: 0 }
            .call(
                "research_tech_with_cost",
                &[Value::Int(1), Value::Str("Written Word".into())],
            )
            .unwrap()
            .as_int()
    };
    assert!(ask(&mut sim) > 0, "the first ask queues it");
    assert!(sim.researching(0, written_word));
    assert_eq!(ask(&mut sim), 0, "the second is `could_queue`'s refusal");
    assert_eq!(sim.buildings[lib].queue.items.len(), 1);
}

/// **A script's ask for a tech whose prerequisite is still in research
/// pushes no group** (item 5217, `docs/RECGAME.md` §97).
/// `ScenarioFuncSet::research_tech_with_cost@009ee700` calls
/// `Groups::push_group` only when `BuildData::can_queue@0062da00` passes.
/// That runs `could_queue@0062da50` → vslot `+0x198`, which is
/// `BuildData::can_make@0062db10`, and `can_make` refuses on
/// `LeaderData::type_avail(t, 1)` before its tech arm. Run2411's who=4
/// asks 558 twice on 2501 while 557 researches. Theirs leaves
/// `last_group` on the slot its train pushed. Ours pushed the library
/// again and `queue_tech_with` refused after the push.
#[test]
fn a_script_s_ask_for_a_tech_past_one_in_research_pushes_no_group() {
    use crate::ai::ai_host::ScriptHost;
    use crate::ai::bhs::{Host, Value};
    use crate::tech::{Line, TechTree, TypeDef};
    let food = economy::Resource::Food.index();
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let library_t = tree.add(TypeDef::building("Library"));
    let written_word = tree.add(TypeDef::epoch("Written Word", Line::Science, 0).at(library_t));
    let literacy = tree.add(
        TypeDef::plain("Literacy", 0)
            .needs(0, written_word)
            .at(library_t),
    );
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.library].tree = Some(library_t);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let lib = sim.init_build(0, t.library, tile_pos(36, 32), false);
    finish(&mut sim, lib);
    sim.economy.ledgers[0].bucket[food] = 1_000;
    let ask = |sim: &mut Sim, name: &str| {
        ScriptHost { sim, who: 0 }
            .call(
                "research_tech_with_cost",
                &[Value::Int(1), Value::Str(name.into())],
            )
            .unwrap()
            .as_int()
    };
    assert!(ask(&mut sim, "Written Word") > 0, "the first ask queues it");
    assert!(sim.researching(0, written_word));
    let pushed = sim.orders.pushed.len();
    let last = sim.orders.last_group[0];
    // Another slot is the last pushed, as run2411's train left it.
    sim.orders.last_group[0] = last + 1;
    assert_eq!(
        ask(&mut sim, "Literacy"),
        0,
        "`can_make`'s `type_avail` refuses it"
    );
    assert_eq!(
        sim.orders.last_group[0],
        last + 1,
        "no push moved `last_group`"
    );
    assert_eq!(sim.orders.pushed.len(), pushed, "no group was seated");
    assert!(!sim.researching(0, literacy));
    // The control: with its prerequisite held, the same ask queues and pushes.
    sim.tech[0].tech[written_word] = true;
    assert!(ask(&mut sim, "Literacy") > 0, "available, it queues");
    assert!(sim.researching(0, literacy));
    assert_ne!(
        sim.orders.last_group[0],
        last + 1,
        "and its push moves `last_group`"
    );
}

/// **`find_nearby_target`'s siege-city arm** (item 3744, `docs/AI.md`
/// §368.1; `00649912`–`00649b40`): a computer's siege unit, an active
/// member of its army's group, that adds a find which is a city centre
/// adds it **mandatory** and points its army there — the target, the
/// muster cell at the unit's own cell and the muster angle the bearing
/// to the city. Every other find, and the same find by a human's unit, a
/// non-siege type or a unit in no group, adds it with `mandatory` 0 and
/// leaves the army alone. East Indies' MLRS `1/99` on 5887 (run1423b).
///
/// **An unbuilt city's site is a city to the arm** (item 4718): the
/// predicate is `ObjectData +0x8 & 0x20`, which `SubObject::init@00662300`
/// sets on the `VILLAGE` lineage at placement, before any city record.
/// Row 93's who=1 Howitzer `1/41` finds who=2's unbuilt Small City
/// `2/2027` on 4130 (run1799): theirs' `mandatory` 1, where this crate
/// asked for the city record and added 0.
///
/// **The computer's bit is the unit's** (item 5257, `docs/RECGAME.md`
/// §136): `6499e6` tests `unit_masks & 0x40000`, which `Leader::defeat`
/// clears on the units live at the defeat. Row 103's Howitzer `5/31` on
/// 16937, who 5 defeated since 15897: theirs adds the city with
/// `mandatory` 0 and leaves the army, where the leader's `ai_driven`
/// added 1 ("bit cleared").
#[test]
fn a_computer_siege_unit_s_find_of_a_city_is_mandatory_and_moves_its_muster() {
    for case in [
        "city",
        "unbuilt site",
        "human",
        "bit cleared",
        "not siege",
        "no army",
        "a unit",
    ] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let city = if case == "unbuilt site" {
            let b = sim
                .place_building(0, t.village, tile_pos(32, 32))
                .expect("the site places");
            assert!(!sim.buildings[b].active, "{case}: unbuilt");
            assert_eq!(sim.buildings[b].city, None, "{case}: no city record");
            b
        } else {
            city_at(&mut sim, &t, 0, 32, 32).0
        };
        while sim.cities.nation.len() < 2 {
            sim.cities.nation.push(Default::default());
        }
        sim.cities.nation[1].human = case == "human";
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            cols: crate::ai::ai_load::UnitCols {
                unit_flags: if case == "not siege" {
                    0
                } else {
                    crate::ai::ai_load::uflags::FLAG_SIEGE
                },
                ..crate::ai::ai_load::UnitCols::default()
            },
            combat: combat::Profile {
                attack: 40,
                max_range: 20,
                uber_size: 1,
                ..combat::Profile::default()
            },
            ..crate::UnitType::default()
        });
        let at = Pos::new(tile_pos(32, 32).x + 1097, tile_pos(32, 32).y + 5527);
        let me = spawn(&mut sim, 1, ty, at);
        sim.units[me].ai_bit_cleared = case == "bit cleared";
        let foe = spawn(&mut sim, 0, ty, tile_pos(36, 36));
        let army = (case != "no army").then(|| {
            let a = sim.init_army(1, None);
            sim.army_add_unit(1, a, me);
            sim.ai.armies[1].list[a].muster = crate::world::Cell { x: 8, y: 8 };
            a
        });
        let find = if case == "a unit" {
            Obj::Unit(foe)
        } else {
            Obj::Building(city)
        };
        sim.nearby_add(me, find);
        assert_eq!(sim.units[me].combat.target, Some(find), "{case}");
        assert!(
            matches!(
                sim.units[me].orders.front().map(|o| &o.body),
                Some(crate::orders::Body::Attack(_))
            ),
            "{case}: the find is added"
        );
        let taken = matches!(case, "city" | "unbuilt site");
        assert_eq!(sim.units[me].combat.mandatory, taken, "{case}");
        if let Some(a) = army {
            let a = &sim.ai.armies[1].list[a];
            let to = sim.buildings[city].pos;
            if taken {
                assert_eq!(a.target, Some(find), "{case}");
                assert_eq!(a.muster, at.cell(), "{case}: the unit's own cell");
                assert_eq!(
                    a.muster_angle,
                    crate::movement::find_angle(to.x - at.x, to.y - at.y),
                    "{case}: the bearing to the city"
                );
            } else {
                assert_eq!(a.target, None, "{case}");
                assert_eq!(a.muster, crate::world::Cell { x: 8, y: 8 }, "{case}");
            }
        }
    }
}

/// **A City's gather-all points the City at its own Farms, Woodcutters and
/// Mines** (item 3915, `Group::action_city_gather@00701780`, `docs/GOLDEN.md`
/// §162): the list cleared, then one point per chain member that `is` one
/// of the three, at that building's position, action 1, in chain order; the
/// Library on the chain takes none, and a member that is not a city centre
/// is no member.
#[test]
fn a_city_s_gather_all_points_it_at_its_own_resource_buildings() {
    use crate::cities::rally::GatherPoint;
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, c) = city_at(&mut sim, &t, 0, 32, 32);
    let mut farms = Vec::new();
    for pos in [tile_pos(24, 40), tile_pos(30, 40)] {
        let f = sim.place_building(0, t.farm, pos).expect("a farm places");
        finish(&mut sim, f);
        farms.push(f);
    }
    let lib = sim
        .place_building(0, t.library, tile_pos(40, 26))
        .expect("a library places");
    finish(&mut sim, lib);
    assert!(
        sim.cities.cities[c].members.contains(&lib),
        "the Library is on the chain"
    );
    let stale = GatherPoint {
        pos: tile_pos(10, 10),
        action: 0,
    };
    sim.add_gather_point(city, stale, true);
    sim.group_action_city_gather(&[city, lib], -1);
    let want: Vec<GatherPoint> = farms
        .iter()
        .map(|&f| GatherPoint {
            pos: sim.buildings[f].pos,
            action: 1,
        })
        .collect();
    assert_eq!(sim.buildings[city].gather, want);
    assert!(
        sim.buildings[lib].gather.is_empty(),
        "a Library is no member"
    );
    sim.group_action_city_gather(&[city], crate::groups::gather_view::WOODCUTTER);
    assert!(
        sim.buildings[city].gather.is_empty(),
        "the Woodcutter button with no Woodcutter clears and lays nothing"
    );
}

// ----------------------------------------------------------------------
// The armed building family (item 3970, `docs/GOLDEN.md` §176)
// ----------------------------------------------------------------------

/// **`BuildTypeData::get_building_range@00639990`'s tower arm and
/// `BuildData::max_range@0062e470`'s temple term** (item 3970): a Tower
/// adds `TOWER_FORT_RANGE[get_tower_fort_los − 1]` — 0 with none of the
/// three unit bits, 1 on Militia — and a city centre whose city holds a
/// finished Temple adds `TEMPLE_UPGRADE_RANGE[0]`, 1 with no
/// `TEMPLERANGE2..4`. Chapter 126's Tower reaches 11 tiles of its 10 on the
/// Militia bit, and its City 1 past its type.
#[test]
fn a_militia_tower_and_a_templed_city_reach_a_tile_further() {
    use crate::tech::{TechTree, TypeDef, UnitTraits as TechUnit};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new().with_tuning(&Tuning::RON);
    let bits = ["Militia", "Minuteman", "Partisan"]
        .map(|n| tree.add(TypeDef::unit(n, TechUnit::default())));
    tree.roles.tower_fort_los_units = bits.map(Some);
    sim.set_tech_tree(tree);
    let mut v = sim.tables.build_types[t.village].clone();
    v.combat = Some(combat::Profile {
        attack: 12,
        max_range: 8,
        ..combat::Profile::default()
    });
    sim.tables.build_types[t.village] = v;
    let (centre, _) = city_at(&mut sim, &t, 0, 32, 32);
    let tower = sim.place_building(0, t.tower, tile_pos(40, 40)).unwrap();
    finish(&mut sim, tower);
    assert_eq!(
        sim.max_range_of(Obj::Building(tower)),
        10,
        "no unit bit: entry 0"
    );
    sim.tech[0].tech[bits[0]] = true;
    assert_eq!(
        sim.max_range_of(Obj::Building(tower)),
        11,
        "Militia: entry 1"
    );
    assert_eq!(sim.max_range_of(Obj::Building(centre)), 8, "no Temple");
    let temple = sim.place_building(0, t.temple, tile_pos(24, 24)).unwrap();
    assert_eq!(sim.max_range_of(Obj::Building(centre)), 8, "a Temple site");
    finish(&mut sim, temple);
    assert_eq!(
        sim.max_range_of(Obj::Building(centre)),
        9,
        "TEMPLE_UPGRADE_RANGE[0]"
    );
    assert_eq!(
        sim.max_range_of(Obj::Building(tower)),
        11,
        "a Temple is the city's"
    );
}

/// **A city's own race takes the recapture bonus on it, whoever owns it**
/// (item 4655, `docs/RECGAME.md` §13.5): `get_damage@00644130`'s last step
/// (`:477`–`:494`) scales a blow on an active city building whose city's
/// `race` (`CityData +0x5f`) is the attacker's player by
/// `RECAPTURE_CITY_MODIFIER` (512, ×2) and asks nothing about the
/// building's owner. Row 133's SAM `2/2027`, its rocket's target dead,
/// strikes who=2's own capital `2/2000` on 2450 for 44 where step 20 makes
/// 22. A city of another race, or a building that is not the city
/// centre, takes the blow unscaled.
///
/// Made to fail by dropping the race test in `target_side`'s building arm.
#[test]
fn a_city_s_own_race_takes_the_recapture_bonus_on_it() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (centre, c) = city_at(&mut sim, &t, 0, 32, 32);
    let tower = sim.place_building(0, t.tower, tile_pos(40, 40)).unwrap();
    finish(&mut sim, tower);
    let barracks = sim.place_building(0, t.barracks, tile_pos(26, 38)).unwrap();
    finish(&mut sim, barracks);
    sim.buildings[tower].combat = Some(combat::Profile {
        attack: 220,
        ammo_per_att: 1,
        ..combat::Profile::default()
    });
    assert_eq!(sim.cities.cities[c].race, Some(0), "founded by its owner");
    let blow = |sim: &Sim, target: usize| {
        let mut s = sim.clone();
        let before = s.buildings[target].damage;
        s.do_damage(
            Obj::Building(tower),
            Obj::Building(target),
            crate::movement::Angle(0),
            true,
            0x100,
            false,
            true,
            2450,
        );
        s.buildings[target].damage - before
    };
    assert_eq!(blow(&sim, centre), 44, "its own race: 22 doubled");
    assert_eq!(blow(&sim, barracks), 22, "not the city centre");
    sim.cities.cities[c].race = Some(1);
    assert_eq!(blow(&sim, centre), 22, "a city of another race");
}

/// **A building's scene says whether its city's race is its owner**
/// (item 5320, `docs/CLIENT_INPUT.md` §47): `city_race_own` is
/// `CityData +0x5f` against the owner, the field
/// `Options::do_cycle_buildtype@0071f440` reads of a Library, Market or
/// Temple in a city. A Library in its owner's founded city: yes; the same
/// city's race another player's (captured, not yet assimilated): no; a
/// building in no city: no.
#[test]
fn a_building_s_scene_carries_its_city_s_race() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    let library = sim.place_building(0, t.library, tile_pos(40, 32)).unwrap();
    finish(&mut sim, library);
    assert_eq!(
        sim.buildings[library].city,
        Some(c),
        "the Library is the city's"
    );
    let own = |sim: &Sim, b: usize| {
        let o = sim.buildings[b].index;
        let scene = sim.observe(None);
        let s = scene
            .buildings
            .iter()
            .find(|s| s.id.o == o)
            .expect("in the scene");
        (s.in_city, s.city_race_own)
    };
    assert_eq!(own(&sim, library), (true, true), "its own race");
    sim.cities.cities[c].race = Some(1);
    assert_eq!(own(&sim, library), (true, false), "a city of another race");
    sim.buildings[library].city = None;
    assert_eq!(own(&sim, library), (false, false), "in no city");
}

/// **A Redoubt's kill is `dtype` 3** (item 4659, `docs/RECGAME.md` §13.5):
/// `get_damage@00644130`'s building arm writes 3 when
/// `BuildData::get_shot@0062dd90` answers 4, which it does for the
/// `REDOUBT` (`0x1be`) alone, and 2 for any other building. `Unit::close`
/// then rolls `2 × dtype + 0xd + roll % 2`: 17 or 18 for a Tower's kill, 19
/// or 20 for a Redoubt's (run1797's `2/0` on 2456, `cur_anim` 19).
#[test]
fn a_redoubt_s_kill_rolls_the_explosive_death() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    city_at(&mut sim, &t, 0, 32, 32);
    let tower = sim.place_building(0, t.tower, tile_pos(40, 40)).unwrap();
    finish(&mut sim, tower);
    sim.buildings[tower].combat = Some(combat::Profile {
        attack: 220,
        ammo_per_att: 1,
        ..combat::Profile::default()
    });
    let citizen = sim.add_unit_type(citizen_type(t.village));
    let kill = |sim: &Sim| {
        let mut s = sim.clone();
        let u = spawn(&mut s, 1, citizen, tile_pos(42, 42));
        s.units[u].health = 1;
        s.do_damage(
            Obj::Building(tower),
            Obj::Unit(u),
            crate::movement::Angle(0),
            true,
            0x100,
            false,
            true,
            2456,
        );
        assert!(!s.units[u].alive(), "the blow kills");
        s.combat.deaths.last().map(|d| d.cur_anim)
    };
    let anim = kill(&sim);
    assert!(matches!(anim, Some(17 | 18)), "a Tower's: {anim:?}");
    sim.tables.build_types[t.tower].shot = Some(4);
    let anim = kill(&sim);
    assert!(matches!(anim, Some(19 | 20)), "a Redoubt's: {anim:?}");
}

/// **`BuildData::get_base_garrison_arrows@0062e340`** (item 3970): a Mayan
/// building adds `MAYA_GARRISON_ARROWS` to its type's `BASE_ARROWS`, so an
/// ungarrisoned Tower of `BASE_ARROWS 0` shoots — chapter 126's City
/// `1/2000` names `0/7` on 753 — unless it is a finished city centre whose
/// city's race is not its owner.
#[test]
fn a_mayan_building_has_an_arrow_its_type_does_not() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (centre, c) = city_at(&mut sim, &t, 0, 32, 32);
    let tower = sim.place_building(0, t.tower, tile_pos(40, 40)).unwrap();
    finish(&mut sim, tower);
    assert_eq!(sim.base_garrison_arrows(tower), 0);
    sim.cities.nation[0].maya = true;
    assert_eq!(sim.base_garrison_arrows(tower), 1, "the Maya's arrow");
    assert_eq!(sim.base_garrison_arrows(centre), 1, "its own city");
    sim.cities.cities[c].race = Some(1);
    assert_eq!(
        sim.base_garrison_arrows(centre),
        0,
        "a city of another race"
    );
    assert_eq!(sim.base_garrison_arrows(tower), 1, "only the centre asks");
}

/// **`BuildData::attack@0062e610`'s Obsidian term** (item 3970): a
/// garrison-class building of a holder of good 32 (`+0x6da7 & 4`) adds
/// `OBSIDIAN_ARCHERS_ATTACK × 10`; a Barracks is not garrison-class.
#[test]
fn an_obsidian_holder_s_tower_hits_harder() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    city_at(&mut sim, &t, 0, 32, 32);
    let tower = sim.place_building(0, t.tower, tile_pos(40, 40)).unwrap();
    finish(&mut sim, tower);
    let base = sim.attack_of(Obj::Building(tower));
    assert_ne!(base, 0);
    sim.economy.ledgers[0].rare |= 1 << (economy::OBSIDIAN - economy::BASE_RARE);
    assert_eq!(sim.attack_of(Obj::Building(tower)), base + 10);
    assert_eq!(sim.build_attack_terms(tower), 10);
    let barracks = sim.place_building(0, t.barracks, tile_pos(24, 40)).unwrap();
    finish(&mut sim, barracks);
    assert_eq!(sim.build_attack_terms(barracks), 0, "not garrison-class");
}

/// **A General inside counts as the owner's General, grafted** (item 5153,
/// `docs/RECGAME.md` §40): `BuildData::attack@0062e610` asks
/// `count_inside(COUNT_TYPE, g)` with `g` the General (`0x36`) when the
/// tribe can make it and the type's vslot `+0x68`, `type_graft(who)`,
/// when it cannot. run2319's packet: the Goths' capital `4/2000` counts
/// `0x39` and holds a TI 353 of the `0x36` line, and its attack is 90, not
/// 100. Here the tribe refuses the General and grafts it to `0x39`: a unit
/// of the `0x36` line inside adds nothing, one of the graft's adds
/// `GENERAL_BUILDING_ATTACK × 10`, and with the tribe let in the `0x36`
/// line's adds it again.
///
/// Made to fail by the old seam (`tribe_can_type` answered yes): the first
/// assertion reads 10.
#[test]
fn a_general_inside_is_the_owner_s_grafted_general() {
    use crate::tech::{TechTree, TypeDef, UnitTraits};
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    city_at(&mut sim, &t, 0, 32, 32);
    let tower = sim.place_building(0, t.tower, tile_pos(40, 40)).unwrap();
    finish(&mut sim, tower);
    let traits = UnitTraits::default();
    let mut tree = TechTree::new();
    while tree.types.len() < 0x36 {
        tree.add(TypeDef::unit("filler", traits));
    }
    let general = tree.add(TypeDef::unit("General", traits).tribes(!1));
    let marshal = tree.add(TypeDef::unit("Marshal", traits).from(general));
    tree.add(TypeDef::unit("filler", traits));
    let graft = tree.add(TypeDef::unit("Nation's General", traits));
    assert_eq!((general, graft), (0x36, 0x39));
    tree.tribes[0].graft = vec![None; 0x3a];
    tree.tribes[0].graft[general] = Some(graft);
    tree.finalize();
    sim.set_tech_tree(tree);
    assert_eq!(sim.general_type_of(0), 0x39, "the tribe refuses 0x36");
    let typed = |sim: &mut Sim, tree_t| {
        let mut ty = citizen_type(t.village);
        ty.tree = Some(tree_t);
        sim.add_unit_type(ty)
    };
    let marshal_rec = typed(&mut sim, marshal);
    let graft_rec = typed(&mut sim, graft);
    let u = spawn(&mut sim, 0, marshal_rec, tile_pos(44, 44));
    sim.buildings[tower].garrison.push(u);
    sim.units[u].on_map = false;
    sim.units[u].inside = Some(tower);
    let bonus = sim.tables.tuning.general_building_attack * 10;
    assert_ne!(bonus, 0);
    assert_eq!(sim.build_attack_terms(tower), 0, "0x36's line is not 0x39");
    sim.units[u].ty = Some(graft_rec);
    assert_eq!(sim.build_attack_terms(tower), bonus, "the graft counts");
    sim.units[u].ty = Some(marshal_rec);
    sim.tables.tech_tree.types[general].tribe_mask = u32::MAX;
    assert_eq!(sim.general_type_of(0), 0x36, "the tribe makes 0x36");
    assert_eq!(sim.build_attack_terms(tower), bonus, "0x36's line counts");
}

/// **A second library's own Disband is cancelled where it stands** (item
/// 3989, `docs/GOLDEN.md` §182; adjudication 2 row 31).
/// `Build::action_unqueue@00620280` and `Build::unqueue@006207c0` forward a
/// library's cancel to `get_first_library` unless the slot named, at the
/// building pressed, holds `DISBAND` (0x29a); `Build::queue_up` never
/// forwards a Disband, so the second library's is its own. The cancel
/// takes the entry off the second library and leaves the first's
/// technology queued.
///
/// Made to fail by [`Sim::unqueue_home`]'s Disband test removed from
/// `action_unqueue` (the first library's technology goes, the Disband
/// stays), and by [`Sim::cancel`] taking a Disband's `ty` 0 off as a unit's
/// count (the fixture holds no unit type, so the take panics).
#[test]
fn a_second_library_s_own_disband_is_cancelled_where_it_stands() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    let first = sim.add_library(0, tile_pos(40, 32), 8);
    let second = sim.add_library(0, tile_pos(24, 32), 8);
    for l in [first, second] {
        sim.buildings[l].city = Some(c);
    }
    assert_eq!(sim.first_library(0), Some(first));
    let tech = sim.tech[0].queued.len().max(9);
    sim.tech[0].queued.resize(tech + 1, 0);
    let item = crate::cities::production::Item::tech_queued(tech, &[0; economy::RESOURCES]);
    sim.buildings[first].queue.items.push(item);
    sim.tech[0].queued[tech] = 1;
    assert!(sim.queue_disband(second), "a library takes its own Disband");
    assert_eq!(sim.buildings[first].queue.items.len(), 1);
    assert_eq!(sim.buildings[second].queue.count_disband(), 1);

    assert_eq!(sim.action_unqueue(second, 0), 1);
    assert!(
        sim.buildings[second].queue.items.is_empty(),
        "the Disband came off the library pressed"
    );
    let q = &sim.buildings[first].queue.items;
    assert_eq!(q.len(), 1, "the first library's technology stands");
    assert_eq!(q[0].tech, Some(tech));
    assert_eq!(sim.tech[0].queued[tech], 1);

    // Any other cancel at the second library is the first's.
    assert_eq!(sim.action_unqueue(second, 0), 1);
    assert!(sim.buildings[first].queue.items.is_empty());
    assert_eq!(sim.tech[0].queued[tech], 0);
}

/// `LeaderData::num_queued[ty]` as the leaders line folds it.
fn num_queued_leaf(sim: &Sim, who: Player, ty: usize) -> i64 {
    sim.leader_image(who)
        .iter()
        .flat_map(|r| &r.leaves)
        .find(|l| l.name == "num_queued")
        .and_then(|l| l.values.as_ref().map(|v| v[ty]))
        .expect("the leaf")
}

/// **A queued Disband is counted in its leader's `num_queued[0x29a]`**
/// (item 5689, `docs/RECGAME.md` §277). Run in the original on run3007's own
/// state: `Build::queue_up@00620f40` takes the word 0 → 1 at a city and at a
/// Barracks alike; `unqueue`, `clean_queue` and the whole finish 1 → 0; a
/// Raze (`0x29b`) is refused by `could_queue` and counted nowhere.
///
/// The last cell is the listing's alone (`Build::close@00628980:488`–`:521`):
/// a first library that closes with the Disband at its head hands the rest
/// on and keeps that entry, and no count moves.
#[test]
fn a_queued_disband_is_counted() {
    const DISBAND: usize = crate::cities::queue_disband::DISBAND as usize;
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, c) = city_at(&mut sim, &t, 0, 32, 32);
    let b = sim.place_building(0, t.barracks, tile_pos(40, 40)).unwrap();
    finish(&mut sim, b);
    let count = |sim: &Sim| {
        let n = |ty| num_queued_leaf(sim, 0, ty);
        assert_eq!(n(DISBAND + 1), 0, "no Raze is ever counted");
        assert_eq!(num_queued_leaf(sim, 1, DISBAND), 0, "another's is not");
        n(DISBAND)
    };
    assert_eq!(count(&sim), 0);
    for at in [city, b] {
        assert!(sim.queue_disband(at));
        assert_eq!(count(&sim), 1, "laid at {at}");
        assert_eq!(sim.action_unqueue(at, 0), 1);
        assert_eq!(count(&sim), 0, "cancelled at {at}");
        assert!(sim.queue_disband(at));
        sim.clean_queue(at, true);
        assert_eq!(count(&sim), 0, "cleaned at {at}");
    }
    // The whole finish: the entry's clock past its time, and the building goes.
    assert_eq!(sim.action_queue_disband(&[b]), 1);
    assert_eq!(count(&sim), 1);
    sim.buildings[b].queue.items[0].job_counter = 1_000_000;
    sim.tick();
    assert!(!sim.buildings[b].alive, "the Barracks is disbanded");
    assert_eq!(count(&sim), 0, "finished");

    let first = sim.add_library(0, tile_pos(40, 32), 8);
    let next = sim.add_library(0, tile_pos(24, 32), 8);
    for l in [first, next] {
        sim.buildings[l].city = Some(c);
    }
    assert!(sim.queue_disband(first));
    sim.close_building(first, false);
    assert_eq!(sim.buildings[first].queue.count_disband(), 1);
    assert_eq!(count(&sim), 1, "the closed first library keeps its own");
}

/// **A Library's own Disband leaves its count** (item 5725,
/// `docs/RECGAME.md` §288): `Build::do_queue@0061e410:357`, in the Library
/// arm, returns on the building `finished` has closed, ahead of the unqueue.
/// Run in the original on the takes of rows 2066, 2070 and 2071: 1 → 1 for a
/// Library that is not the seat's first (`get_first_library`), 1 → 0
/// (`Build::close`'s `clean_queue`) for the first one with no next. Two such
/// Disbands leave 2, by the reading.
#[test]
fn a_library_s_own_disband_leaves_its_count() {
    const DISBAND: usize = crate::cities::queue_disband::DISBAND as usize;
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    let [first, second, last] = [(40, 32), (24, 32), (32, 40)].map(|(x, y)| {
        let l = sim.add_library(0, tile_pos(x, y), 8);
        sim.buildings[l].city = Some(c);
        l
    });
    assert_eq!(sim.first_library(0), Some(first));
    let raze = |sim: &mut Sim, at: usize| {
        assert_eq!(sim.action_queue_disband(&[at]), 1);
        sim.buildings[at].queue.items[0].job_counter = 1_000_000;
        sim.tick();
        assert!(!sim.buildings[at].alive, "{at} is disbanded");
        num_queued_leaf(sim, 0, DISBAND)
    };
    assert_eq!(raze(&mut sim, second), 1, "not the first");
    assert_eq!(raze(&mut sim, first), 2, "the first, another standing");
    sim.tick();
    assert_eq!(num_queued_leaf(&sim, 0, DISBAND), 2, "and for good");
    // The control: an only Library's goes with the close's `clean_queue`.
    assert_eq!(raze(&mut sim, last), 2, "an only Library adds none");
}

/// **Both clocks out on one call** (item 5738, `docs/RECGAME.md` §288): the
/// closed Library's technology is `finished` all the same and not unqueued,
/// so it is gained here, its count stands, and the next Library finishes it
/// again. Run in the original on the same state, the technology's clock out
/// too: the bit 1 and `num_queued[0x23b]` 1, then 0.
#[test]
fn a_technology_done_under_a_disband_is_gained_at_both_libraries() {
    let (mut sim, a, b, tech) = two_library_cities();
    let item = crate::cities::production::Item::tech_queued(tech, &[0; economy::RESOURCES]);
    sim.buildings[a].queue.items.push(item);
    sim.tech[0].queued[tech] = 1;
    assert_eq!(sim.action_queue_disband(&[a]), 1);
    const OUT: i32 = 9_999_999;
    for i in &mut sim.buildings[a].queue.items {
        i.job_counter = OUT;
    }
    let state = |sim: &Sim| {
        let q = &sim.buildings[b].queue.items;
        let clocks: Vec<_> = q.iter().map(|i| (i.disband, i.job_counter)).collect();
        (clocks, sim.tech[0].tech[tech], sim.tech[0].queued[tech])
    };
    let discovered = sim.tech[0].discovered;
    sim.process_queue(a, &mut Vec::new());
    assert!(!sim.buildings[a].alive);
    assert_eq!(state(&sim), (vec![(false, OUT), (true, OUT)], true, 1));
    sim.process_queue(b, &mut Vec::new());
    assert_eq!(state(&sim), (vec![(true, OUT)], true, 0));
    assert_eq!(sim.tech[0].discovered, discovered + 1, "counted once");
    sim.process_queue(b, &mut Vec::new());
    assert!(!sim.buildings[b].alive);
    assert_eq!(num_queued_leaf(&sim, 0, 0x29a), 0);
}

/// **Whose the Disband is, by the seat's first Library** (item 5738,
/// `docs/RECGAME.md` §288; run in the original, `first.py`): a second Library
/// razed with every city taken, so that none is first, keeps its entry, 1 → 1;
/// the first razed with the other in a taken city, none next, 1 → 0.
#[test]
fn a_razed_library_s_disband_asks_the_seat_s_first_library() {
    const DISBAND: usize = crate::cities::queue_disband::DISBAND as usize;
    let word = |taken: [bool; 2], raze: usize| {
        let (mut sim, a, b, _) = two_library_cities();
        let at = [a, b];
        assert_eq!(sim.action_queue_disband(&[at[raze]]), 1);
        for (l, taken) in at.into_iter().zip(taken) {
            let c = sim.buildings[l].city.unwrap();
            sim.cities.cities[c].race = Some(u8::from(taken));
        }
        sim.buildings[at[raze]].queue.items[0].job_counter = 9_999_999;
        sim.process_queue(at[raze], &mut Vec::new());
        assert!(!sim.buildings[at[raze]].alive);
        assert!(sim.buildings[at[1 - raze]].alive, "the other stands");
        num_queued_leaf(&sim, 0, DISBAND)
    };
    assert_eq!(word([true, true], 1), 1, "no first Library at all");
    assert_eq!(word([false, true], 0), 0, "the first, and none next");
    assert_eq!(word([false, false], 0), 1, "the first, and one next");
}

/// Two assimilated cities of player 0, a finished Library in each, and a
/// technology of the tree's own: `(sim, first Library, second, technology)`.
fn two_library_cities() -> (Sim, usize, usize, tech::TypeId) {
    let mut tree = tech::TechTree::new();
    let mut def = tech::TypeDef::plain("WRITTEN_WORD", 0);
    def.job_time = 432;
    let tech = tree.add(def);
    let (sim, a, b) = two_library_cities_of(tree);
    (sim, a, b, tech)
}

/// [`two_library_cities`] under a tree of the caller's.
fn two_library_cities_of(tree: tech::TechTree) -> (Sim, usize, usize) {
    let mut sim = world_sim();
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 2;
    let [a, b] = [(6, 6), (32, 32)].map(|(x, y)| {
        let (_, c) = city_at(&mut sim, &t, 0, x, y);
        let l = sim
            .place_building(0, t.library, tile_pos(x + 8, y))
            .unwrap();
        finish(&mut sim, l);
        assert_eq!(sim.buildings[l].city, Some(c));
        assert_eq!(sim.cities.cities[c].race, Some(0));
        l
    });
    assert_eq!(sim.first_library(0), Some(a));
    assert_eq!(sim.building_cities_library(0), 2, "two slots run");
    (sim, a, b)
}

/// A clock past any time, the rig's own (`moved.py`'s `OUT`).
const CLOCK_OUT: i32 = 9_999_999;
/// `DISBAND` in [`MovedQueue`]'s lists, where a technology is its tree id.
const RAZE: usize = usize::MAX;

/// The stage of `pass-1244/reader-d/moved.py`: two Libraries of one seat, `a`
/// of the lower object number, and a tree of three technologies.
struct MovedQueue {
    sim: Sim,
    a: usize,
    b: usize,
    /// World Government: its gain assimilates every taken city.
    world: tech::TypeId,
    /// A Civic level: its gain sweeps every city's radius.
    civic: tech::TypeId,
    /// One that moves nothing.
    plain: tech::TypeId,
}

impl MovedQueue {
    fn new() -> MovedQueue {
        let mut tree = tech::TechTree::new();
        let mut add = |name: &str, kind| {
            let mut def = tech::TypeDef::new(name, kind);
            def.job_time = 432;
            tree.add(def)
        };
        let world = add("WORLD_GOVERNMENT", tech::Kind::Plain);
        let line = tech::Line::Civic;
        let civic = add("CIVIC3", tech::Kind::Epoch { line, level: 3 });
        let plain = add("WRITTEN_WORD", tech::Kind::Plain);
        let (mut sim, a, b) = two_library_cities_of(tree);
        sim.tables.tech_tree.roles.global_government_preq = Some(world);
        assert!(sim.buildings[a].index < sim.buildings[b].index);
        MovedQueue {
            sim,
            a,
            b,
            world,
            civic,
            plain,
        }
    }

    fn city(&self, l: usize) -> usize {
        self.sim.buildings[l].city.expect("a Library in a city")
    }

    /// `l`'s city taken and not yet assimilated.
    fn take(&mut self, l: usize) {
        let c = self.city(l);
        self.sim.cities.cities[c].race = Some(1);
    }

    /// `l`'s queue as `(type, clock)`, each entry paid 5 food and 7 metal
    /// and counted.
    fn lay(&mut self, l: usize, list: &[(usize, i32)]) {
        let mut paid = [0; economy::RESOURCES];
        paid[economy::Resource::Food.index()] = 5;
        paid[economy::Resource::Metal.index()] = 7;
        for &(t, clock) in list {
            let q = &mut self.sim.buildings[l].queue;
            let slot = if t == RAZE {
                q.push_disband()
            } else {
                self.sim.tech[0].queued[t] += 1;
                q.push_tech(t, &paid)
            };
            q.items[slot].job_counter = clock;
        }
    }

    fn run(&mut self, l: usize) {
        self.sim.process_queue(l, &mut Vec::new());
    }

    fn pairs<'i>(
        items: impl Iterator<Item = &'i crate::cities::production::Item>,
    ) -> Vec<(usize, i32)> {
        items
            .map(|i| {
                let ty = i.tech.filter(|_| !i.disband).unwrap_or(RAZE);
                (ty, i.job_counter)
            })
            .collect()
    }

    /// The live entries, `queued` of them.
    fn queue(&self, l: usize) -> Vec<(usize, i32)> {
        Self::pairs(self.sim.buildings[l].queue.items.iter())
    }

    /// The array's first two slots, live or not: `moved.out`'s `raw2`.
    fn raw(&self, l: usize) -> Vec<(usize, i32)> {
        let q = &self.sim.buildings[l].queue;
        Self::pairs(q.items.iter().chain(&q.vacated).take(2))
    }

    /// A technology's bit and its `num_queued`.
    fn held(&self, t: tech::TypeId) -> (bool, i32) {
        (self.sim.tech[0].tech[t], self.sim.tech[0].queued[t])
    }

    fn disbands(&self) -> i64 {
        num_queued_leaf(&self.sim, 0, 0x29a)
    }
}

/// **A technology whose gain moves the queue is unqueued where the queue
/// went** (item 5747, `docs/RECGAME.md` §291). `Build::do_queue@0061e410`
/// gains it (`:348`) and only then unqueues it (`:357`), and
/// `Build::new_library@00627fe0` has moved the queue between the two: a taken
/// city's, assimilated by World Government, or one's that a Civic level's
/// sweep joins. `Build::unqueue@006207c0:32`-`:38` forwards to the Library
/// that took it. Run in the original (`pass-1244/reader-d/moved.out`, G0 to
/// G4 and C1); each cell's numbers are its own.
#[test]
fn a_gain_that_moves_the_queue_is_unqueued_where_it_went() {
    let stage = |slots: usize, list: &dyn Fn(&MovedQueue) -> Vec<(usize, i32)>| {
        let mut m = MovedQueue::new();
        m.take(m.a);
        m.sim.roster.muster[0].library_cities = slots;
        let (b, list) = (m.b, list(&m));
        assert_eq!(m.sim.first_library(0), Some(b), "the taken one is not");
        m.lay(b, &list);
        m.run(b);
        m
    };
    // G0, the control: a gain that moves nothing.
    let m = stage(1, &|m| vec![(m.plain, CLOCK_OUT), (m.world, 5_000)]);
    assert_eq!(
        (m.queue(m.a), m.queue(m.b)),
        (vec![], vec![(m.world, 5_000)])
    );
    assert_eq!((m.held(m.plain), m.held(m.world)), ((true, 0), (false, 1)));

    // G1: World Government at slot 0, a technology behind it.
    let mut m = stage(1, &|m| vec![(m.world, CLOCK_OUT), (m.plain, 5_000)]);
    let (a, b, plain) = (m.a, m.b, m.plain);
    assert_eq!(m.sim.first_library(0), Some(a), "assimilated");
    assert_eq!(m.held(m.world), (true, 0), "G1: gained and off, once");
    assert_eq!(m.held(plain), (false, 1));
    assert_eq!((m.queue(a), m.queue(b)), (vec![(plain, 5_000)], vec![]));
    assert_eq!(m.raw(b), [(m.world, CLOCK_OUT), (plain, 5_000)]);
    m.run(a);
    m.run(b);
    assert_eq!((m.queue(a), m.queue(b)), (vec![(plain, 5_100)], vec![]));

    // G2: World Government alone.
    let m = stage(1, &|m| vec![(m.world, CLOCK_OUT)]);
    assert_eq!(m.held(m.world), (true, 0), "G2");
    assert_eq!((m.queue(m.a), m.queue(m.b)), (vec![], vec![]));
    assert_eq!(m.raw(m.a)[0], (m.world, 0));

    // G3: at slot 1, a technology running at slot 0. The running one writes
    // its clock into the array that was left, and the live copy waits.
    let m = stage(2, &|m| vec![(m.plain, 5_000), (m.world, CLOCK_OUT)]);
    assert_eq!((m.held(m.world), m.held(m.plain)), ((true, 0), (false, 1)));
    assert_eq!(
        (m.queue(m.a), m.queue(m.b)),
        (vec![(m.plain, 5_000)], vec![])
    );
    assert_eq!(m.raw(m.a), [(m.plain, 5_000), (m.world, 0)]);
    assert_eq!(m.raw(m.b), [(m.plain, 5_100), (m.world, CLOCK_OUT)]);

    // G4: both done on one call.
    let m = stage(2, &|m| vec![(m.plain, CLOCK_OUT), (m.world, CLOCK_OUT)]);
    assert_eq!((m.held(m.world), m.held(m.plain)), ((true, 0), (true, 0)));
    assert_eq!((m.queue(m.a), m.queue(m.b)), (vec![], vec![]));
    assert_eq!(m.raw(m.a), [(m.plain, 0), (m.world, 0)]);
    assert_eq!(m.raw(m.b), [(m.plain, CLOCK_OUT), (m.world, CLOCK_OUT)]);

    // G5 and G6, this item's own cells (`gates/item-5747/more.out`): a
    // Disband at slot 0, running, then done. It razes the Library it was
    // read on, and the copy goes on to raze the other.
    let m = stage(2, &|m| vec![(RAZE, 300), (m.world, CLOCK_OUT)]);
    assert_eq!((m.queue(m.a), m.queue(m.b)), (vec![(RAZE, 300)], vec![]));
    assert_eq!(m.raw(m.b), [(RAZE, 400), (m.world, CLOCK_OUT)]);
    assert_eq!((m.held(m.world), m.disbands()), ((true, 0), 1));
    let m = stage(2, &|m| vec![(RAZE, CLOCK_OUT), (m.world, CLOCK_OUT)]);
    assert!(m.sim.buildings[m.a].alive && !m.sim.buildings[m.b].alive);
    assert_eq!(
        (m.queue(m.a), m.queue(m.b)),
        (vec![(RAZE, CLOCK_OUT)], vec![])
    );
    assert_eq!((m.held(m.world), m.disbands()), ((true, 0), 1));

    // G7: the taken Library's own Disband is written over, and its 1 stays.
    let mut m = MovedQueue::new();
    let (a, b, plain) = (m.a, m.b, m.plain);
    m.take(a);
    m.lay(a, &[(RAZE, 300)]);
    m.lay(b, &[(m.world, CLOCK_OUT), (plain, 5_000)]);
    m.run(b);
    assert_eq!((m.queue(a), m.queue(b)), (vec![(plain, 5_000)], vec![]));
    assert_eq!((m.held(m.world), m.disbands()), ((true, 0), 1));

    // C1: a Civic level, whose sweep joins a Library that stood in no city.
    let mut m = MovedQueue::new();
    let (a, b, c) = (m.a, m.b, m.city(m.a));
    m.sim.buildings[a].city = None;
    m.sim.cities.cities[c].members.retain(|&x| x != a);
    assert_eq!(m.sim.first_library(0), Some(b));
    m.lay(b, &[(m.civic, CLOCK_OUT), (m.plain, 5_000)]);
    m.run(b);
    assert_eq!(m.sim.buildings[a].city, Some(c), "C1: joined");
    assert_eq!(m.held(m.civic), (true, 0));
    assert_eq!((m.queue(a), m.queue(b)), (vec![(m.plain, 5_000)], vec![]));
}

/// **A Disband behind a unit the cap refuses runs** (item 5747,
/// `docs/RECGAME.md` §291): `BuildQueueData::get_next_non_unit@00630b10`
/// answers the first slot behind the head whose type is no unit's
/// (`0x32..0x19d`), and 0x29a is none. Run in the original (`moved.out`, N1):
/// 300 → 400 with the head held at its time, then razed, the head refunded.
#[test]
fn a_disband_behind_a_refused_unit_runs() {
    for cap in [0, 1_000] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        let b = sim.place_building(0, t.barracks, tile_pos(40, 32)).unwrap();
        finish(&mut sim, b);
        let ty = sim.add_unit_type(hoplite_type(t.barracks));
        sim.roster.muster[0].researched[ty] = true;
        sim.queue_up(b, ty).expect("the cap is not asked here");
        assert!(sim.queue_disband(b));
        let time = sim.queue_target(b, 0);
        sim.buildings[b].queue.items[0].job_counter = CLOCK_OUT;
        sim.buildings[b].queue.items[1].job_counter = 300;
        sim.roster.muster[0].cap = cap;
        let clocks = |sim: &Sim| -> Vec<(bool, i32)> {
            let q = &sim.buildings[b].queue.items;
            q.iter().map(|i| (i.disband, i.job_counter)).collect()
        };
        sim.process_queue(b, &mut Vec::new());
        if cap != 0 {
            assert_eq!(clocks(&sim), [(true, 300)], "N0: room, and he is out");
            continue;
        }
        assert_eq!(clocks(&sim), [(false, time), (true, 400)], "N1");
        assert_eq!(num_queued_leaf(&sim, 0, 0x29a), 1);
        sim.buildings[b].queue.items[1].job_counter = CLOCK_OUT;
        sim.process_queue(b, &mut Vec::new());
        assert!(!sim.buildings[b].alive, "razed with the unit waiting");
        assert!(sim.buildings[b].queue.items.is_empty());
        assert_eq!(num_queued_leaf(&sim, 0, 0x29a), 0);
        assert_eq!(sim.roster.muster[0].queued_by_type[ty], 0);
    }
}

/// **A city that closes hands its Library's queue on** (item 5747,
/// `docs/RECGAME.md` §291, `docs/CITIES.md` §8.4): `City::close@00737550:106`
/// -`:158` asks each member Library with a queue for the seat's first one,
/// the member itself already out of the city, and copies the queue **over**
/// that one's from slot 0; with none, `Build::clean_queue(1)`. Run in the
/// original (`moved.out`, K1 to K3).
#[test]
fn a_closing_city_hands_on_its_library_s_queue() {
    let goods = |m: &MovedQueue| {
        let g = &m.sim.economy.ledgers[0].bucket;
        [economy::Resource::Food, economy::Resource::Metal].map(|r| g[r.index()])
    };
    let close = |m: &mut MovedQueue, l: usize| {
        let (c, was) = (m.city(l), goods(m));
        let centre = m.sim.cities.cities[c].building;
        m.sim.close_building(centre, false);
        assert!(m.sim.buildings[l].alive, "the Library stands");
        assert_eq!(m.sim.buildings[l].city, None);
        let now = goods(m);
        [now[0] - was[0], now[1] - was[1]]
    };
    // K1: another Library city stands.
    let mut m = MovedQueue::new();
    let (a, b, plain) = (m.a, m.b, m.plain);
    m.lay(a, &[(plain, 5_000)]);
    assert_eq!(close(&mut m, a), [0, 0], "K1: no refund");
    assert_eq!((m.queue(a), m.queue(b)), (vec![], vec![(plain, 5_000)]));
    assert_eq!(m.raw(a), [(plain, 5_000)], "its slots keep their bytes");
    assert_eq!(m.held(plain), (false, 1), "no count moves");

    // K2: that Library holds its own Disband, which is written over. Its
    // count stands, for good.
    let mut m = MovedQueue::new();
    m.lay(a, &[(plain, 5_000)]);
    m.lay(b, &[(RAZE, 300)]);
    assert_eq!(close(&mut m, a), [0, 0]);
    assert_eq!((m.queue(a), m.queue(b)), (vec![], vec![(plain, 5_000)]));
    assert_eq!((m.held(plain), m.disbands()), ((false, 1), 1), "K2");
    assert_eq!(m.raw(b), [(plain, 5_000)], "slot 0 is written over");

    // K3: the other Library is in a city not assimilated, so none is first.
    let mut m = MovedQueue::new();
    m.lay(a, &[(plain, 5_000)]);
    m.take(b);
    assert_eq!(close(&mut m, a), [5, 7], "K3: the price comes back");
    assert_eq!((m.queue(a), m.queue(b)), (vec![], vec![]));
    assert_eq!(m.held(plain), (false, 0));

    // K4 and K5, this item's own cells (`gates/item-5747/more.out`): the
    // second city closes over its Library's own Disband, which is laid over
    // the first Library's technologies, or over its Disband. The counts of
    // what was there stand.
    let mut m = MovedQueue::new();
    m.lay(a, &[(plain, 5_000), (m.civic, 100)]);
    m.lay(b, &[(RAZE, 300)]);
    assert_eq!(close(&mut m, b), [0, 0], "K4");
    assert_eq!((m.queue(a), m.queue(b)), (vec![(RAZE, 300)], vec![]));
    assert_eq!((m.held(plain), m.held(m.civic)), ((false, 1), (false, 1)));
    assert_eq!(m.disbands(), 1);
    let mut m = MovedQueue::new();
    m.lay(a, &[(RAZE, 900)]);
    m.lay(b, &[(RAZE, 300)]);
    assert_eq!(close(&mut m, b), [0, 0], "K5");
    assert_eq!((m.queue(a), m.queue(b)), (vec![(RAZE, 300)], vec![]));
    assert_eq!(m.disbands(), 2);
}

/// **A Disband behind a technology on the first of two Libraries moves to
/// the next one** (item 5738, `docs/RECGAME.md` §288): `Build::do_queue@
/// 0061e410` runs slot 1 first, comes back to a closed building and returns;
/// `Build::close@00628980` has copied both entries to the next Library, the
/// Disband with its clock run out, and it razes that one too once the
/// technology ahead of it is done. Run in the original on row 2070's 14,842
/// over run2906's packet (`pass-1243/reader-c/slot1b.py`), step for step.
#[test]
fn a_disband_behind_a_technology_moves_to_the_next_library() {
    const DISBAND: usize = crate::cities::queue_disband::DISBAND as usize;
    let (mut sim, a, b, tech) = two_library_cities();
    let item = crate::cities::production::Item::tech_queued(tech, &[0; economy::RESOURCES]);
    sim.buildings[a].queue.items.push(item);
    sim.tech[0].queued[tech] = 1;
    assert_eq!(sim.action_queue_disband(&[a]), 1);
    let entries = |sim: &Sim, l: usize| {
        let q = &sim.buildings[l].queue.items;
        q.iter()
            .map(|i| (i.disband, i.job_counter))
            .collect::<Vec<_>>()
    };
    let word = |sim: &Sim| num_queued_leaf(sim, 0, DISBAND);
    // 1: the package.
    assert_eq!(entries(&sim, a), [(false, 0), (true, 0)]);
    assert_eq!((entries(&sim, b).len(), word(&sim)), (0, 1));
    // 2: slot 1 done, slot 0 not.
    const OUT: i32 = 9_999_999;
    sim.buildings[a].queue.items[1].job_counter = OUT;
    sim.process_queue(a, &mut Vec::new());
    assert!(!sim.buildings[a].alive, "the first Library is razed");
    assert_eq!(entries(&sim, a), []);
    assert_eq!(entries(&sim, b), [(false, 0), (true, OUT)]);
    assert_eq!((word(&sim), sim.tech[0].queued[tech]), (1, 1));
    assert!(!sim.tech[0].tech[tech], "a technology still running waits");
    // The next Library runs its technology, one slot of it.
    sim.process_queue(b, &mut Vec::new());
    assert_eq!(entries(&sim, b), [(false, 100), (true, OUT)]);
    // 3: the technology done.
    sim.buildings[b].queue.items[0].job_counter = OUT;
    sim.process_queue(b, &mut Vec::new());
    assert!(sim.tech[0].tech[tech], "gained");
    assert_eq!(sim.tech[0].queued[tech], 0);
    assert_eq!(entries(&sim, b), [(true, OUT)]);
    assert_eq!(word(&sim), 1);
    // 4: the Disband's own turn, and no next Library: `clean_queue`.
    sim.process_queue(b, &mut Vec::new());
    assert!(!sim.buildings[b].alive, "and the next one after it");
    assert_eq!((entries(&sim, b), word(&sim)), (vec![], 0));

    // 5: the control, the Disband alone at slot 0, which stays behind.
    let (mut sim, a, b, _) = two_library_cities();
    assert_eq!(sim.action_queue_disband(&[a]), 1);
    sim.buildings[a].queue.items[0].job_counter = OUT;
    sim.process_queue(a, &mut Vec::new());
    assert!(!sim.buildings[a].alive && sim.buildings[b].alive);
    assert_eq!(entries(&sim, a), [(true, OUT)], "`queued` 1");
    assert_eq!((entries(&sim, b), word(&sim)), (vec![], 1));
    // Its array is freed: another call of the closed building moves nothing.
    sim.buildings[a].queue.items[0].job_counter = 0;
    sim.process_queue(a, &mut Vec::new());
    assert_eq!((entries(&sim, a), word(&sim)), (vec![(true, 0)], 1));
}

/// **A Disband in a taken city is 25/16 as long** (item 5725,
/// `docs/RECGAME.md` §288): `ObjectData::train_time@006508c0:603`–`:615`
/// takes 5/4 where the city's `race` is not the building's owner, on the
/// inner call for the building's own type and on the outer, each truncated.
/// Run in the original on row 2070's 14,842: a Farm 11,718 for 7,500 and 119
/// calls for 76, a City 187,500 for 120,000, and a Woodcutter (`NO_CITY`) in
/// the same city its own 7,500. The control is the city assimilated.
#[test]
fn a_disband_in_a_taken_city_is_longer() {
    use crate::cities::build::flags::NO_CITY;
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    assert!(sim.tables.build_types[t.barracks].has(NO_CITY));
    let (city, c) = city_at(&mut sim, &t, 0, 32, 32);
    let farm = sim.place_building(0, t.farm, tile_pos(40, 32)).unwrap();
    let barracks = sim.place_building(0, t.barracks, tile_pos(32, 40)).unwrap();
    for b in [farm, barracks] {
        finish(&mut sim, b);
        assert_eq!(sim.buildings[b].city, Some(c));
    }
    let times = |sim: &Sim| [farm, barracks, city].map(|b| sim.disband_time(b));
    let own = times(&sim);
    assert_eq!(own[0], 7_500, "a Farm of the capital");
    sim.cities.cities[c].race = Some(1);
    let taken = times(&sim);
    assert_eq!(taken[0], 11_718, "a Farm of a taken city");
    assert_eq!(taken[1], own[1], "a `NO_CITY` type's is its own");
    assert_eq!(taken[2], own[2] * 25 / 16, "the city's own");

    // The calls to the close, both ways.
    assert_eq!(sim.action_queue_disband(&[farm]), 1);
    assert_eq!(sim.disband_calls_left(farm), Some(119));
    sim.cities.cities[c].race = Some(0);
    assert_eq!(
        sim.disband_calls_left(farm),
        Some(76),
        "assimilated under it"
    );
}

/// **A disbanded Farm's gatherers lose every order as it goes** (item 5725,
/// `docs/RECGAME.md` §288): `Object::disband@006455c0`'s head, for an active
/// building of a gather type (type vslot `+0x90`), calls
/// `Unit::clear_orders` on each of the owner's Citizens and Scholars whose
/// action (`UnitData::get_action`, past the walk in front) is a gather at it.
/// run3053's Citizen `0/27`, on the road to the Farm `0/2017`, has two orders
/// on 10,869 and none on 10,870, the state it closes on. A Citizen of another
/// Farm keeps his.
#[test]
fn a_disbanded_farm_s_gatherers_lose_their_orders_with_it() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let [gone, kept] = [(40, 32), (24, 32)].map(|(x, y)| {
        let f = sim.place_building(0, t.farm, tile_pos(x, y)).unwrap();
        finish(&mut sim, f);
        f
    });
    let citizen = sim.add_unit_type(citizen_type(t.village));
    sim.tables.unit_types[citizen].worker = Worker::Citizen;
    let [walker, other] = [(48, 32, gone), (16, 32, kept)].map(|(x, y, f)| {
        let u = spawn(&mut sim, 0, citizen, tile_pos(x, y));
        sim.add_gather_order(u, f, QueuePos::New, false);
        u
    });
    sim.tick();
    sim.tick();
    assert!(
        sim.units[walker].orders.len() > 1,
        "a walk before the gather"
    );
    assert!(sim.is_gathering_at(walker, gone, false));
    let from = sim.units[walker].pos;
    sim.disband_building(gone, false);
    assert!(!sim.buildings[gone].alive);
    assert!(sim.units[walker].orders.is_empty(), "every order, at once");
    assert!(sim.units[walker].path.is_empty());
    assert_eq!(sim.units[walker].orders_pos, from);
    assert!(sim.is_gathering_at(other, kept, false), "another Farm's");
}

/// Two cities of player 0 out of each other's reach, and a Farm's and a
/// Barracks' site placed in the first: `(sim, types, first city building,
/// second city building, farm, barracks)`.
fn a_site_in_a_city() -> (Sim, Types, usize, usize, usize, usize) {
    use crate::cities::build::flags::NO_CITY;
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tables.build_types[t.barracks].flags |= NO_CITY;
    assert!(!sim.tables.build_types[t.farm].has(NO_CITY));
    let (first, c) = city_at(&mut sim, &t, 0, 16, 16);
    let second = sim.init_build(0, t.village, tile_pos(48, 48), false);
    sim.activate(second, false, true);
    assert!(sim.buildings[second].city.is_some_and(|x| x != c));
    let farm = sim.init_build(0, t.farm, tile_pos(24, 16), false);
    let barracks = sim.init_build(0, t.barracks, tile_pos(16, 24), false);
    assert_eq!(sim.buildings[farm].city, Some(c));
    (sim, t, first, second, farm, barracks)
}

/// `num_queued` of a building record in the leaders line, which the computer's
/// rules and the score must read as one word.
fn sites_counted(sim: &Sim, rec: usize) -> i64 {
    let n = num_queued_leaf(sim, 0, 0x19e + rec);
    let others = [sim.num_sites_of(0, rec), sim.building_counts(0).1[rec]];
    assert_eq!(others.map(i64::from), [n; 2], "one word, three readers");
    n
}

/// **A city's close takes its unfinished member out of `num_queued`** (item
/// 5708, `docs/RECGAME.md` §283). Run in the original on row 2062's state
/// (`pass-1241/runner-6`, C1 and C3; item 5691's K1 to K5):
/// `City::close@00737550` calls `Wall::decrement_stats` on each member that
/// is not `NO_CITY`, the Farm's word goes 1 → 0, the site stands and is not
/// counted again; a Barracks' site (`NO_CITY`) stays counted.
#[test]
fn a_city_s_close_takes_its_site_out_of_num_queued() {
    let (mut sim, t, first, _, farm, barracks) = a_site_in_a_city();
    assert_eq!(sites_counted(&sim, t.farm), 1);
    assert_eq!(sites_counted(&sim, t.barracks), 1);
    sim.close_building(first, false);
    assert!(sim.buildings[farm].alive && !sim.buildings[farm].active);
    assert!(sim.buildings[barracks].alive);
    assert_eq!(sites_counted(&sim, t.farm), 0, "taken, and the site stands");
    assert_eq!(sites_counted(&sim, t.barracks), 1, "NO_CITY: not taken");
    assert_eq!(sim.ramp_count(0, t.farm), 0, "the price reads the word");
    // The site's own close finds the word at 0 and leaves it there, and the
    // next site is counted from there.
    sim.close_building(farm, false);
    assert_eq!(sites_counted(&sim, t.farm), 0, "guarded at 0");
    sim.init_build(0, t.farm, tile_pos(40, 48), false);
    assert_eq!(sites_counted(&sim, t.farm), 1);
}

/// **The orphan's own close takes another site's count** (item 5708; F1,
/// run): the word is a stored counter guarded at 0, so with a second Farm
/// site counted, the uncounted one's close is 1 → 0 with the second
/// standing. **Its finish is the same guarded decrement** (`Wall::activate
/// @0063e4b0:67`, read and not run).
#[test]
fn an_orphan_s_close_takes_another_site_s_count() {
    for finished in [false, true] {
        let (mut sim, t, first, _, orphan, _) = a_site_in_a_city();
        sim.close_building(first, false);
        let other = sim.init_build(0, t.farm, tile_pos(40, 48), false);
        assert_eq!(sites_counted(&sim, t.farm), 1, "the second site's");
        if finished {
            sim.activate(orphan, false, true);
        } else {
            sim.close_building(orphan, false);
        }
        assert_eq!(sites_counted(&sim, t.farm), 0, "finished: {finished}");
        assert!(sim.buildings[other].alive && !sim.buildings[other].active);
        // The second's own finish has nothing left to take.
        sim.activate(other, false, true);
        assert_eq!(sites_counted(&sim, t.farm), 0);
        sim.init_build(0, t.farm, tile_pos(48, 40), false);
        assert_eq!(sites_counted(&sim, t.farm), 1);
    }
}

/// The two other roads of the word (item 5708). **A second city closed over the
/// orphan takes nothing more**: the word is at 0. **An orphan made another type**
/// (`Wall::set_type@00640da0`, read) is a site again, of the new type.
#[test]
fn an_orphan_is_taken_once_and_a_new_type_counts_it() {
    let (mut sim, t, first, second, orphan, _) = a_site_in_a_city();
    sim.close_building(first, false);
    let c = sim.buildings[second].city.expect("the second city");
    sim.add_to_city(orphan, c);
    sim.close_building(second, false);
    assert_eq!(sites_counted(&sim, t.farm), 0);
    let next = sim.init_build(0, t.farm, tile_pos(48, 40), false);
    assert_eq!(sites_counted(&sim, t.farm), 1, "taken once");
    sim.close_building(next, false);
    assert_eq!(sites_counted(&sim, t.farm), 0);
    sim.mil_trainer_set_type(orphan, t.granary);
    assert_eq!(sites_counted(&sim, t.granary), 1);
    assert_eq!(sites_counted(&sim, t.farm), 0, "the old type's, guarded");
}

/// **A city with a Disband in its queue takes no new site** (item 5689,
/// `docs/RECGAME.md` §277): `BuildTypeData::blocked_location@006375b0`
/// answers `RAZING_TOWN` (0x21) for a type that belongs to a town, wherever
/// in the queue the Disband stands. Run in the original on run3007's state
/// 11,026: a Farm and a Granary are refused, a Barracks (`NO_CITY`) is not,
/// a Citizen alone refuses nothing and one ahead of the Disband changes
/// nothing.
#[test]
fn a_disband_s_city_takes_no_farm() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (city, _) = city_at(&mut sim, &t, 0, 32, 32);
    let at = tile_pos(40, 32);
    let verdicts = |sim: &Sim| {
        [t.farm, t.granary, t.barracks].map(|ty| sim.blocked_site(Some(0), ty, at, None))
    };
    let clear = [Blocked::Clear; 3];
    let razing = [Blocked::RazingTown, Blocked::RazingTown, Blocked::Clear];
    assert_eq!(verdicts(&sim), clear);
    assert!(sim.queue_disband(city));
    assert_eq!(verdicts(&sim), razing, "the Disband alone");
    let citizen = crate::cities::production::Item::queued(0, &[0; economy::RESOURCES]);
    sim.buildings[city].queue.items.insert(0, citizen);
    assert_eq!(verdicts(&sim), razing, "a Citizen ahead of it");
    sim.buildings[city].queue.items.pop();
    assert_eq!(verdicts(&sim), clear, "the Citizen alone");
}

/// **A closing first library hands its queue to the next, and a closed
/// building's technology comes off its own count** (item 3969,
/// `docs/GOLDEN.md` §175; parked T71-7). `Build::close@00628980:468`–`:521`
/// appends the first library's queue to the owner's next library
/// (`get_first_library`, which asks alive, active, in a city and not
/// unassimilated) with no refund and no count moved; with no library left,
/// `clean_queue(1)` refunds it and takes each entry off by its type
/// (`Build::clean_queue@00620b60:75`–`:77`). The close loops took a
/// technology off record 0's unit count instead, so
/// `PlayerTech::queued` stood at 1 and `queue_tech_with` refused that
/// technology for good; and a closed library stayed the first, so the
/// next order was forwarded to a dead building.
///
/// Made to fail by the hand-off removed (the second library's queue stays
/// empty), by `untrack_item`'s technology arm removed (the count stays 1
/// after the last close), and by `first_library`'s `active` or city term
/// removed (an unbuilt or a cityless library at a lower index is taken
/// for the first). Its `alive` term is the original's and no test holds
/// it: a closed building has left its city before anything asks.
#[test]
fn a_closing_first_library_hands_its_queue_to_the_next() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    let ghost = sim.add_library(0, tile_pos(32, 40), 8);
    let stray = sim.add_library(0, tile_pos(32, 24), 8);
    let first = sim.add_library(0, tile_pos(40, 32), 8);
    let next = sim.add_library(0, tile_pos(24, 32), 8);
    for l in [ghost, first, next] {
        sim.buildings[l].city = Some(c);
    }
    sim.buildings[ghost].active = false;
    assert_eq!(
        sim.buildings[stray].city, None,
        "the stray stands in no city"
    );
    assert_eq!(
        sim.first_library(0),
        Some(first),
        "not the unbuilt, not the cityless"
    );
    // One technology on the first library's queue, part done, and a unit
    // count at record 0 that the old close took it off instead.
    // The fixture carries no tree, so the count gets a slot of its own.
    let tech = sim.tech[0].queued.len().max(9);
    sim.tech[0].queued.resize(tech + 1, 0);
    let mut item = crate::cities::production::Item::tech_queued(tech, &[0; economy::RESOURCES]);
    item.job_counter = 700;
    sim.buildings[first].queue.items.push(item);
    sim.tech[0].queued[tech] = 1;
    let units = sim.tables.unit_types.len();
    sim.roster.muster[0].queued_by_type.resize(units.max(1), 0);
    sim.roster.muster[0].queued_by_type[0] = 1;

    sim.close_building(first, false);
    assert_eq!(
        sim.first_library(0),
        Some(next),
        "the closed one is not first"
    );
    assert!(sim.buildings[first].queue.items.is_empty());
    let q = &sim.buildings[next].queue.items;
    assert_eq!(q.len(), 1, "the queue went to the next library");
    assert_eq!((q[0].tech, q[0].job_counter), (Some(tech), 700));
    assert_eq!(sim.tech[0].queued[tech], 1, "a hand-off moves no count");
    assert_eq!(sim.roster.muster[0].queued_by_type[0], 1);

    // The last library closes: a refund, and the count comes off the
    // technology, never record 0.
    sim.close_building(next, false);
    assert_eq!(sim.first_library(0), None);
    assert_eq!(sim.tech[0].queued[tech], 0);
    assert_eq!(sim.roster.muster[0].queued_by_type[0], 1);
}

/// **A library that finishes earlier in the table than the first takes
/// its research queue** (`Build::new_library@00627fe0` at
/// `Build::activate`'s head; item 4814, `docs/RECGAME.md` §13.3). Row 93's
/// who=2 Library `2/2041` finishes on 7443 below `2/2045`: theirs' `queued`
/// moves 0 -> 2 on 2041 and 2 -> 0 on 2045, the slots carried with their
/// progress, and the source's slots left as they stood.
#[test]
fn a_library_finished_below_the_first_takes_its_queue() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 2;
    let (_, c0) = city_at(&mut sim, &t, 0, 6, 6);
    let (_, c1) = city_at(&mut sim, &t, 0, 32, 32);
    let early = sim.place_building(0, t.library, tile_pos(14, 6)).unwrap();
    let late = sim.place_building(0, t.library, tile_pos(40, 32)).unwrap();
    assert!(early < late, "placed in table order");
    assert_eq!(sim.buildings[early].city, Some(c0));
    assert_eq!(sim.buildings[late].city, Some(c1));
    finish(&mut sim, late);
    assert_eq!(
        sim.first_library(0),
        Some(late),
        "the unbuilt one is not first"
    );
    let tech = sim.tech[0].queued.len().max(9);
    sim.tech[0].queued.resize(tech + 2, 0);
    let mut a = crate::cities::production::Item::tech_queued(tech, &[0; economy::RESOURCES]);
    a.job_counter = 5900;
    let b = crate::cities::production::Item::tech_queued(tech + 1, &[0; economy::RESOURCES]);
    sim.buildings[late].queue.items.push(a);
    sim.buildings[late].queue.items.push(b);
    sim.tech[0].queued[tech] = 1;
    sim.tech[0].queued[tech + 1] = 1;

    finish(&mut sim, early);
    assert_eq!(
        sim.first_library(0),
        Some(early),
        "the earlier one is first now"
    );
    let q = &sim.buildings[early].queue.items;
    assert_eq!(q.len(), 2, "the queue came to the new first library");
    assert_eq!(
        (q[0].tech, q[0].job_counter, q[1].tech),
        (Some(tech), 5900, Some(tech + 1)),
        "in order, progress kept"
    );
    let src = &sim.buildings[late].queue;
    assert!(src.items.is_empty(), "the old first's count cleared");
    assert_eq!(
        src.vacated.iter().map(|i| i.tech).collect::<Vec<_>>()[..2],
        [Some(tech), Some(tech + 1)],
        "its slots keep their bytes"
    );
    assert_eq!(sim.tech[0].queued[tech], 1, "a hand-down moves no count");
}

/// **An unassimilated city's library adds no slot** (item 4489,
/// `docs/AI.md` §102.2): `LeaderData::get_building_cities@006e06f0` counts
/// a city only when it is live **and** `race == who`, then asks for an
/// active library on its chain. The sample's Library `3/2005` ran one slot
/// on 4026 while its owner's second library stood in a city taken from
/// player 4 and still race 4; ours ran two (slot 1's `job_counter` 100
/// against theirs' 0).
///
/// Made to fail by the `race` term removed: the second city counts on the
/// second assertion.
#[test]
fn an_unassimilated_city_s_library_adds_no_slot() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
    let (_, a) = city_at(&mut sim, &t, 0, 32, 32);
    let (_, b) = city_at(&mut sim, &t, 0, 57, 32);
    for (tx, c) in [(32, a), (57, b)] {
        let l = sim
            .place_building(0, t.library, tile_pos(tx, 42))
            .unwrap_or_else(|e| panic!("the library should place: {e:?}"));
        assert_eq!(sim.buildings[l].city, Some(c));
        finish(&mut sim, l);
    }
    assert_eq!(sim.building_cities_library(0), 2, "two assimilated cities");
    // The second city taken and not yet assimilated: its race is the
    // loser's.
    sim.cities.cities[b].race = Some(1);
    assert_eq!(
        sim.building_cities_library(0),
        1,
        "an unassimilated city adds no slot"
    );
    // A city whose library is not built adds none either.
    sim.cities.cities[b].race = Some(0);
    let lib_b = *sim.cities.cities[b]
        .members
        .iter()
        .find(|&&m| sim.buildings[m].is_library || sim.building_is(m, Ident::Library))
        .expect("the second library is a member");
    sim.buildings[lib_b].active = false;
    assert_eq!(
        sim.building_cities_library(0),
        1,
        "an unbuilt library adds none"
    );
}

/// **`ages_queued` and `epochs_queued` follow the queue** (item 3982,
/// `docs/AI.md` §414): `Build::queue_up@00620f40:518`–`:541` raises the
/// leader's byte for an age or an epoch, `Build::unqueue@006207c0` takes it
/// down on a cancel and on a finished research, and `Build::clean_queue
/// @00620b60:132`–`:158` on a close. run1540's `epochs_queued` reads 1 on
/// 622 with the Written Word queued and 0 on 681 when the last Library
/// closes with it (`docs/GOLDEN.md` §175).
///
/// Made to fail by any one of the four writers removed.
#[test]
fn ages_and_epochs_queued_follow_the_queue() {
    use crate::tech::{Line, TechTree, TypeDef};
    let food = economy::Resource::Food.index();
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = TechTree::new();
    let library_t = tree.add(TypeDef::building("Library"));
    let mut ww = TypeDef::epoch("Written Word", Line::Science, 0).at(library_t);
    ww.job_time = 200;
    let written_word = tree.add(ww);
    let mut age = TypeDef::age("Classical Age", 1).at(library_t);
    age.job_time = 20;
    let classical = tree.add(age);
    sim.set_tech_tree(tree);
    sim.tables.build_types[t.library].tree = Some(library_t);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let lib = sim.init_build(0, t.library, tile_pos(36, 32), false);
    finish(&mut sim, lib);
    sim.economy.ledgers[0].bucket[food] = 1_000;
    // The age quota (`techs_per_age`) met without researching a thing.
    sim.tech[0].epochs = 8;
    let counts = |sim: &Sim| (sim.tech[0].ages_queued, sim.tech[0].epochs_queued);

    assert_eq!(sim.queue_tech(lib, classical), Ok(0));
    assert_eq!(sim.queue_tech(lib, written_word), Ok(1));
    assert_eq!(counts(&sim), (1, 1), "queue_up raises each");
    assert!(sim.cancel(lib, 1).is_some());
    assert_eq!(counts(&sim), (1, 0), "a cancel takes the epoch's down");
    assert_eq!(sim.queue_tech(lib, written_word), Ok(1));
    let mut frames = 0;
    while !sim.tech[0].tech[classical] {
        sim.tick();
        frames += 1;
        assert!(frames < 600);
    }
    assert_eq!(
        counts(&sim),
        (0, 1),
        "a finished research takes the age's down"
    );
    sim.close_building(lib, false);
    assert!(sim.buildings[lib].queue.items.is_empty());
    assert_eq!(
        counts(&sim),
        (0, 0),
        "the close's clean_queue takes the epoch's down"
    );
}

/// **The age's catch-up reads the queued ages on both sides** (item 3982,
/// `docs/AI.md` §414): `ObjectData::train_time@006508c0`'s `LAB_00651454`
/// counts the leaders whose `ages + ages_queued` exceed this leader's
/// `ages + ages_queued + 1` — 1 an ally, 2 anyone else — and takes
/// `t × (2N − n + 2) / (2N + 2)`. An epoch is past the term.
///
/// Made to fail by the term removed, or by either side's `ages_queued` left
/// out of the test.
#[test]
fn the_age_catch_up_reads_the_queued_ages() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let classical = tree.add(tech::TypeDef::age("Classical Age", 1));
    let city_state = tree.add(tech::TypeDef::epoch("City State", tech::Line::Civic, 0));
    for t in [classical, city_state] {
        tree.types[t].job_time = 400;
    }
    sim.set_tech_tree(tree);
    let plain = [classical, city_state].map(|t| sim.tech_time(0, t));
    let nations = 2 * sim.territory.players.len() as i32;
    let n = if sim.is_ally(1, 0) { 1 } else { 2 };
    let caught = plain[0] * (nations - n + 2) / (nations + 2);
    sim.tech[1].ages = 1;
    sim.tech[1].ages_queued = 1;
    assert_eq!(
        sim.tech_time(0, classical),
        caught,
        "two ahead with its queued age"
    );
    assert_eq!(
        sim.tech_time(0, city_state),
        plain[1],
        "an epoch is past the term"
    );
    sim.tech[1].ages_queued = 0;
    assert_eq!(
        sim.tech_time(0, classical),
        plain[0],
        "one ahead is not more than one"
    );
    sim.tech[1].ages_queued = 1;
    sim.tech[0].ages_queued = 1;
    assert_eq!(
        sim.tech_time(0, classical),
        plain[0],
        "and its own queued age counts"
    );
}

/// **The catch-up terms ask `is_team`, not `is_ally`** (item 5484;
/// `ObjectData::train_time@006508c0:396` and `:439`, `is_team(who, 0)`):
/// under team style 7 a seat on team 8 is nobody's teammate, so an ally
/// ahead counts 2 as a rival does; under another style it counts 1.
#[test]
fn the_catch_up_terms_count_a_teamless_ally_as_a_rival_under_team_style_seven() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let classical = tree.add(tech::TypeDef::age("Classical Age", 1));
    let city_state = tree.add(tech::TypeDef::epoch("City State", tech::Line::Civic, 0));
    for t in [classical, city_state] {
        tree.types[t].job_time = 4000;
    }
    sim.set_tech_tree(tree);
    sim.frame = 100;
    let plain = [classical, city_state].map(|t| sim.tech_time(0, t));
    let nations = 2 * sim.territory.players.len() as i32;
    let caught = |n: i32| plain.map(|t| t * (nations - n + 2) / (nations + 2));
    assert_ne!(caught(1), caught(2));
    sim.tech[1].ages = 4;
    sim.leaders.allied[0][1] = true;
    sim.leaders.allied[1][0] = true;
    sim.leaders.team[1] = 8;
    let times = |sim: &Sim| [classical, city_state].map(|t| sim.tech_time(0, t));
    sim.ai.lobby.team_style = 0;
    assert_eq!(times(&sim), caught(1), "an ally");
    sim.ai.lobby.team_style = 7;
    assert_eq!(times(&sim), caught(2), "nobody's teammate");
}

/// **A dock asks its ring, not its own cell** (item 3992, `docs/GOLDEN.md`
/// §185): `Wall::process@00640450:209`–`:219` takes
/// `BuildTypeData::check_enemy_adjacent@00638d70`'s owner for a dock. The
/// ring is one tile round the footprint, corners and ocean skipped; the
/// first land tile that is nobody's, the dock's own player's or an ally's
/// ends the walk with no hit, and only a ring of rival land bleeds. run1550's
/// `1/2006` stands on who=0's water with one unowned shore tile beside it and
/// takes no hit to the end; its control `1/2007` bleeds 8 every 32 frames.
#[test]
fn a_dock_bleeds_only_when_every_shore_tile_of_its_ring_is_a_rival_s() {
    let mut sim = world_sim();
    let dock = sim.add_build_type(bt(Ident::Dock, None, "", 4, 4, 2000, 2000, 0));
    // The sea from tile column 16 east; the shore is column 15.
    for y in 0..64 {
        for x in 16..64 {
            let p = Pos::new(x, y);
            let m = sim.world.tile_mask(p);
            sim.world
                .set_tile_mask(p, (m & !tile::SURFACE) | tile::SURFACE_OCEAN);
        }
    }
    let own =
        |sim: &mut Sim, cx: i32, cy: i32, o: Owner| sim.world.set_owner(Cell::new(cx, cy), o, o);
    for cy in 0..16 {
        for cx in 0..16 {
            own(&mut sim, cx, cy, Owner::Player(0));
        }
    }
    // who=1's dock centred on tile (18, 32): corner (16, 30), its ring's
    // only land the column x = 15, rows 30..33 — cells (3, 7) and (3, 8).
    let b = sim.init_build(1, dock, tile_pos(18, 32), false);
    sim.activate(b, false, false);
    assert_eq!(sim.check_enemy_adjacent(b), 0, "a ring of who=0's land");
    assert!(
        sim.bleeds_in_enemy_land(b),
        "the control: every shore tile a rival's"
    );

    // One unowned shore cell: the ring answers −1 though the dock's own cell
    // is still who=0's — the own-cell reading would bleed it.
    own(&mut sim, 3, 8, Owner::None);
    assert!(sim.in_unfriendly_territory(b), "its own cell is a rival's");
    assert_eq!(sim.check_enemy_adjacent(b), -1);
    assert!(
        !sim.bleeds_in_enemy_land(b),
        "one unowned shore tile refuses the bleed"
    );
    let f = (1000..)
        .find(|f| sim.buildings[b].phase(*f) % 32 == 0)
        .unwrap();
    sim.process_building(b, f);
    assert_eq!(sim.buildings[b].damage, 0, "no hit on the 32-frame step");

    // The other way: the dock's own cell nobody's, its ring all who=0's.
    own(&mut sim, 3, 8, Owner::Player(0));
    own(&mut sim, 4, 7, Owner::None);
    own(&mut sim, 4, 8, Owner::None);
    assert!(!sim.in_unfriendly_territory(b), "its own cell is nobody's");
    assert!(
        sim.bleeds_in_enemy_land(b),
        "the ring is the owner the bleed asks"
    );
    sim.process_building(b, f + 32);
    assert_eq!(sim.buildings[b].damage, 8, "eight on the step");

    // A shore tile of its own player's ends the walk too.
    own(&mut sim, 3, 7, Owner::Player(1));
    assert_eq!(sim.check_enemy_adjacent(b), 1);
    assert!(!sim.bleeds_in_enemy_land(b));
}

/// **A rename writes the name of the city the building belongs to**
/// (item 4268, `CommandPackage::process_rename_city@00944090`): through the
/// command door, on the city's own centre; a unit's `o`, or one the
/// simulation does not hold, writes nothing.
#[test]
fn a_rename_names_the_city_its_building_belongs_to() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 0, 10, 10);
    let o = sim.buildings[b].index;
    assert_eq!(sim.city_name(c), None);
    assert!(!sim.command().process_rename_city(1, o, "Elsewhere"));
    assert!(!sim.command().process_rename_city(0, o + 1, "Elsewhere"));
    assert_eq!(sim.city_name(c), None);
    assert!(sim.command().process_rename_city(0, o, "Attrition"));
    assert_eq!(sim.city_name(c), Some("Attrition"));
    assert!(sim.command().process_rename_city(0, o, "Norwich"));
    assert_eq!(sim.city_name(c), Some("Norwich"));
}

/// **The start samples every building's `z` again once it stands**
/// (`Setup::reinit_game_units@005abf90`, item 4397): a building keeps the
/// height it was placed on while a later terraform moves its tile, until
/// the start's resample takes the ground as it is; a dead one is left.
#[test]
fn the_start_s_resample_takes_each_live_building_s_ground() {
    let mut sim = world_sim();
    let (t, u) = ((10, 10), (20, 20));
    let a = sim.add_building(0, tile_pos(t.0, t.1), 1);
    let b = sim.add_building(1, tile_pos(u.0, u.1), 1);
    let (za, zb) = (sim.buildings[a].z, sim.buildings[b].z);
    sim.world.set_tile_z(Pos::new(t.0, t.1), za + 3);
    sim.world.set_tile_z(Pos::new(u.0, u.1), zb + 14);
    sim.buildings[b].alive = false;
    assert_eq!(sim.buildings[a].z, za, "placed, and never rewritten after");
    sim.reinit_game_units();
    assert_eq!(sim.buildings[a].z, za + 3, "the ground the start leaves");
    assert_eq!(sim.buildings[b].z, zb, "a dead building is not sampled");
}

/// **A trained captain's exit lights no disc, gather point or none** (item
/// 4424, `docs/VISION.md` §6): `Unit::come_out@00617c10` stores the exit spot
/// into `+0x10`/`+0x14` before `set_new_location(spot, 1, 1)`, so the
/// half-cell test that gates `update_seen` sees no change. A captain with a
/// gather point is no exception; only the re-seat's own `set_new_location`
/// lights, when it moves the half-cell. The sample's person's type-107
/// captain lit nine fog cells round (74, 39) on 1715 in ours alone.
///
/// Made to fail with the exit's light back for a gathered captain.
#[test]
fn a_captain_out_toward_a_gather_point_lights_no_disc_at_its_exit() {
    use crate::cities::rally::GatherPoint;
    let (mut sim, t, _, militia) = alarm_sim();
    sim.tables.unit_types[militia].los = 6;
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    sim.go_inside(m, b);
    assert!(sim.world.set_fog(vec![0; 16 * 16 * 4]));
    sim.add_gather_point(
        b,
        GatherPoint {
            pos: tile_pos(32, 56),
            action: 0,
        },
        true,
    );
    // A human's captain keeps a held order, so the routing (and its
    // re-seat) never runs: what lights is the exit alone.
    sim.cities.nation[0].human = true;
    sim.add_move_order(
        m,
        tile_pos(50, 50),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::New,
        true,
    );
    sim.world.clear_seen();
    let heading = sim.units[m].movement.heading;
    assert!(sim.come_out(m));
    assert_ne!(
        sim.units[m].movement.heading, heading,
        "the gather point turned the exit"
    );
    let lit = (0..sim.world.fog_ys())
        .flat_map(|y| (0..sim.world.fog_xs()).map(move |x| (x, y)))
        .filter(|&(x, y)| sim.world.seen(x, y).is_some_and(|s| s & 1 != 0))
        .count();
    assert_eq!(lit, 0, "the exit lit {lit} fog cells");
}

/// **The lone captain's re-seat lights its own disc** (item 4424,
/// `come_out`'s lone move arm, `619ea2`..`619f86`): `set_new_location(·, spot,
/// 1, 1)` off the exit spot, and `Unit::set_new_location@005f8d20`'s
/// half-cell test then calls `update_seen(param_3 == 0)`, the whole disc. A
/// computer's Militia with no order comes out toward a gather point; the
/// re-seat leaves the exit's half-cell, and the disc is lit round where it
/// stands. Reading-backed: no capture on disk holds a lone re-seat that
/// moves the half-cell.
///
/// Made to fail with the re-seat's `moved_to` dropped.
#[test]
fn a_lone_captain_s_gather_re_seat_lights_the_disc_where_it_stands() {
    use crate::cities::rally::GatherPoint;
    let (mut sim, t, _, militia) = alarm_sim();
    sim.tables.unit_types[militia].los = 6;
    let (b, _) = city_at(&mut sim, &t, 0, 32, 32);
    let m = sim.init_unit(0, militia, tile_pos(36, 36));
    sim.go_inside(m, b);
    assert!(sim.world.set_fog(vec![0; 16 * 16 * 4]));
    sim.add_gather_point(
        b,
        GatherPoint {
            pos: tile_pos(32, 56),
            action: 0,
        },
        true,
    );
    sim.world.clear_seen();
    assert!(sim.come_out(m));
    let lit: Vec<(i32, i32)> = (0..sim.world.fog_ys())
        .flat_map(|y| (0..sim.world.fog_xs()).map(move |x| (x, y)))
        .filter(|&(x, y)| sim.world.seen(x, y).is_some_and(|s| s & 1 != 0))
        .collect();
    let want = sim.seen_sweep(m, false).expect("a militia sees");
    assert_eq!(lit.len(), want.end, "the re-seat's whole disc");
    let (cx, cy) = want.centre;
    assert!(
        lit.iter()
            .all(|&(x, y)| (x - cx).abs() <= want.radius && (y - cy).abs() <= want.radius),
        "lit round {:?}: {lit:?}",
        want.centre
    );
}

/// **An empty building at its ceiling ejects** (item 4447, run1722):
/// `Object::take_damage@00652020`'s building arm calls `eject_contents(1,
/// -1, 0, 1)` whenever `hits(0) <= damage` and the building cannot carry
/// aircraft, attrition's blow included, and on a building
/// `Object::eject_contents@0064cd20` only sets `build_masks |= 0x4000` and
/// returns. It reads no garrison. `Build::process_ejection@006201e0` clears
/// the bit on the building's next `process`, because the chain is empty.
/// Row 60's city `0/2000`, 1200 of 1200 with no garrison, held `0x5030` on
/// 4019 where ours held `0x1030`.
///
/// Made to fail by restoring the garrison test at the eject in
/// `damage_building`.
#[test]
fn an_empty_city_at_its_ceiling_ejects_until_its_next_process() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    assert!(sim.buildings[b].garrison.is_empty());
    let eight = combat::Sixteenths { whole: 8, frac: 0 };
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits - 20;
    bd.sync_health();
    sim.damage_building(b, eight, None, 100, true);
    assert!(
        !sim.buildings[b].eject_pending,
        "short of its ceiling: no ejection"
    );
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits - 4;
    bd.sync_health();
    sim.damage_building(b, eight, None, 101, true);
    let bd = &sim.buildings[b];
    assert_eq!(bd.damage, bd.hits, "the clamp");
    assert!(bd.eject_pending, "at its ceiling, empty: 0x4000");
    sim.process_building_whole(b, 102);
    assert!(
        !sim.buildings[b].eject_pending,
        "the next process finds the chain empty and clears it"
    );
}

/// **A Flamethrower's blow on a garrisoned building burns stand-in
/// citizens** (item 4784, `docs/COMBAT.md` §7.4; `Object::do_damage@0064a480:953`
/// –`:1050`). A non-Flamethrower's blow does nothing here. A Flamethrower's
/// on an empty city ejects (`build_masks |= 0x4000`) and burns no one. On
/// a garrisoned one it ejects and makes `x_size >> 1` of the owner's
/// Citizens, three for a 7-wide village, on the city's point, sends each
/// in and out, and closes each with `dtype` 4. A second blow finds three
/// scorched bodies in the pool, no fewer than three, and burns no more.
///
/// Made to fail by dropping the `flame_garrison` call in `do_damage`'s
/// alive arm (the strike below goes through it) and, separately, by
/// dropping the `scorched_bodies` cap.
#[test]
fn a_flamethrower_burns_stand_in_citizens_out_of_a_garrisoned_city() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let citizen = sim.add_unit_type(UnitType {
        type_index: 0x32,
        ..citizen_type(t.village)
    });
    let hop = sim.add_unit_type(hoplite_type(t.barracks));
    let mut flame_ty = hoplite_type(t.barracks);
    flame_ty.combat.roles |= combat::role::IS_FLAMETHROWER;
    let flame = sim.add_unit_type(flame_ty);
    let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
    let soldier = spawn(&mut sim, 0, hop, tile_pos(40, 32));
    let flamer = spawn(&mut sim, 0, flame, tile_pos(40, 33));
    let blow = |sim: &mut Sim, by: usize, f: i64| {
        sim.buildings[b].eject_pending = false;
        sim.flame_garrison(Obj::Unit(by), b);
        let _ = f;
    };
    let alive = |sim: &Sim| sim.units.iter().filter(|u| u.alive()).count();
    // Not a Flamethrower: nothing.
    blow(&mut sim, soldier, 100);
    assert!(!sim.buildings[b].eject_pending, "a Hoplite ejects no one");
    // An empty city: the eject, and no citizens.
    let before = sim.units.len();
    blow(&mut sim, flamer, 101);
    assert!(sim.buildings[b].eject_pending, "0x4000 on an empty city");
    assert_eq!(sim.units.len(), before, "no one inside: no one burns");
    // A garrisoned city.
    let guest = spawn(&mut sim, 1, citizen, tile_pos(31, 32));
    sim.go_inside(guest, b);
    // The citizens' own piece burns to a scorched body above
    // `first_build_piece`.
    let probe = sim.init_unit(1, citizen, tile_pos(20, 20));
    let own = sim.units[probe].guys.first().map_or(-1, |g| g.gpiece);
    sim.die_quietly(probe);
    sim.roster
        .art
        .piece_scorches
        .insert(own, crate::units::anim::TOTAL_UNIT_PIECES + 0x1ed9);
    let (before, live) = (sim.units.len(), alive(&sim));
    sim.frame = 102;
    blow(&mut sim, flamer, 102);
    assert!(sim.buildings[b].eject_pending, "0x4000");
    assert_eq!(sim.units.len(), before + 3, "x_size 7: three citizens");
    for u in &sim.units[before..] {
        assert_eq!((u.owner, u.ty), (1, Some(citizen)), "the owner's Citizen");
        assert!(!u.alive(), "each one closed");
    }
    assert_eq!(alive(&sim), live, "the guest stays");
    assert_eq!(
        sim.buildings[b].garrison,
        vec![guest],
        "inside until the eject runs"
    );
    // The pool now holds three scorched bodies: the cap.
    let before = sim.units.len();
    sim.frame = 103;
    blow(&mut sim, flamer, 103);
    assert!(sim.buildings[b].eject_pending, "0x4000 again");
    assert_eq!(sim.units.len(), before, "three scorched bodies: no more");
}

/// **A Sunkawakan's blow on a Farm pays its owner food** (item 5045,
/// `docs/RECGAME.md` §20.5.1; `Object::do_damage@0064a480:1068`–`:1131`).
/// A blow of `w` whole hits adds `85 × 7200 × w / 256` to the attacker's
/// food `leftover` and carries each whole 7200 into `bucket`, leaving
/// `collected` alone. A Hoplite's blow on the same Farm pays nothing, and
/// a Sunkawakan's on a Barracks (no good) pays nothing.
///
/// Made to fail by dropping the `sunkawakan_pay` call in `do_damage`.
#[test]
fn a_sunkawakan_blow_on_a_farm_pays_its_owner_the_food() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tables.build_types[t.farm].flags |= flags::GATHERER;
    let _ = city_at(&mut sim, &t, 1, 32, 32);
    let farm = sim.place_building(1, t.farm, tile_pos(44, 20)).unwrap();
    let barracks = sim.place_building(1, t.barracks, tile_pos(44, 30)).unwrap();
    for b in [farm, barracks] {
        finish(&mut sim, b);
        // A building is struck only with a profile (`Sim::struck`).
        sim.buildings[b].combat = Some(combat::Profile::default());
    }
    let hop = sim.add_unit_type(hoplite_type(t.barracks));
    let cav = sim.add_unit_type(hoplite_type(t.barracks));
    let rider = spawn(&mut sim, 0, cav, tile_pos(40, 20));
    let soldier = spawn(&mut sim, 0, hop, tile_pos(40, 21));
    // The lineage `unit_is` asks, written after the birth (the fixture has
    // no tech tree for a birth to read it from).
    sim.tables.unit_types[cav].tree = Some(crate::ids::ty::SUNKAWAKAN);
    let food = crate::economy::Resource::Food.index();
    let hit = |s: &mut Sim, by: usize, b: usize, f: i64| {
        s.frame = f;
        let bd = &mut s.buildings[b];
        bd.damage = 0;
        bd.sync_health();
        s.do_damage(
            combat::Obj::Unit(by),
            combat::Obj::Building(b),
            movement::Angle(0),
            false,
            256,
            false,
            true,
            f,
        );
        s.combat.hits.last().map_or(0, |h| h.dealt.whole)
    };
    let ledger = |s: &Sim| {
        let l = &s.economy.ledgers[0];
        (l.bucket[food], l.leftover[food], l.collected[food])
    };
    let start = ledger(&sim);
    hit(&mut sim, soldier, farm, 100);
    assert_eq!(ledger(&sim), start, "a Hoplite's blow pays nothing");
    hit(&mut sim, rider, barracks, 101);
    assert_eq!(ledger(&sim), start, "a Barracks has no good");
    let n = sim.combat.hits.len();
    let w = hit(&mut sim, rider, farm, 102);
    assert_eq!(sim.combat.hits.len(), n + 1, "the blow lands");
    assert!(w > 0, "for whole hits");
    let d = sim.tables.tuning.gather_rate * crate::economy::RATE_SCALE;
    let add = combat::shr8(85 * d * w);
    let total = start.1 + add;
    assert_eq!(
        ledger(&sim),
        (start.0 + total / d, total % d, start.2),
        "leftover takes the share, bucket the whole units, collected nothing"
    );
}

/// **A terraform rewrites only the heights `Wall::init` refreshes** (item
/// 4660, `crate::units::stored_z`; run1832's Phalanxes `2/76` and `2/91`
/// under Smelter `2/2040`). A Barracks flattens a slope under two standing
/// land units beside it: the one on its cell's chain is refreshed
/// (`Unit::update_z`, the unit's `z` and its figure's) and reads the new
/// ground; the one on no chain keeps the heights it stood at, figure and
/// `last_z` too, until `Unit::set_new_location` writes them again.
#[test]
fn a_terraform_leaves_an_unchained_unit_s_height_where_it_stood() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let hop = sim.add_unit_type(hoplite_type(t.barracks));
    let side = (16 * world::TILES_PER_CELL + 1) as i64;
    // A slope rising east, 9 a corner.
    let grid = (0..side * side).map(|i| (i % side) * 9_000_000).collect();
    assert!(sim.world.set_corner_grid(grid));
    // Player 0's territory: a city, before the units stand.
    city_at(&mut sim, &t, 0, 32, 32);
    let at = tile_pos(41, 33);
    let corner = sim.tile_corner(t.barracks, at);
    // Both on the box's west border, a row apart: one tile west of the
    // footprint's corner, where the blend moves the ground.
    let chained = spawn(&mut sim, 0, hop, tile_pos(corner.x - 1, corner.y + 1));
    let loose = spawn(&mut sim, 0, hop, tile_pos(corner.x - 1, corner.y + 2));
    sim.chain_remove(loose);
    for u in [chained, loose] {
        sim.units[u].guys = vec![crate::units::anim::Guy::fresh(0)];
    }
    let ground = |sim: &Sim, u: usize| sim.world.object_z(sim.units[u].pos.tile());
    let (was_c, was_l) = (ground(&sim, chained), ground(&sim, loose));
    let was_guy = sim.guy_stored_z(loose, 0);
    assert_eq!(sim.unit_stored_z(loose), was_l, "the ground, before");
    sim.place_building(0, t.barracks, at).expect("placed");
    assert_ne!(ground(&sim, loose), was_l, "the terraform moved the ground");
    assert_ne!(ground(&sim, chained), was_c, "and under the chained one");
    assert_eq!(
        sim.unit_stored_z(chained),
        ground(&sim, chained),
        "refreshed"
    );
    assert_eq!(sim.unit_stored_z(loose), was_l, "kept");
    assert_eq!(
        sim.guy_stored_z(loose, 0),
        was_guy,
        "its figure's z and last_z kept"
    );
    let (gz, glast) = sim.guy_stored_z(chained, 0);
    assert_ne!(gz, glast, "a refreshed figure's last_z is not update_z's");
    // `Unit::set_new_location` writes `z` on every call, moved or not.
    let pos = sim.units[loose].pos;
    sim.set_new_location(loose, pos, false);
    assert_eq!(
        sim.unit_stored_z(loose),
        ground(&sim, loose),
        "written again"
    );
    // `Guy::set_new_location(…, 1)` writes the figure's.
    sim.set_new_location(loose, pos, true);
    let (z, last) = sim.guy_stored_z(loose, 0);
    assert_eq!((z, last), (sim.guy_z(loose, 0, pos, false), z), "seated");
}

/// **A tower's and a fort's garrison limit read the owner's
/// `FORTGARRISON2..4`** (item 4756, `docs/CITIES.md` §6.3):
/// `BuildTypeData::get_garrison_limit@00633f50` adds `(level − 1)` steps of
/// `TOWER_GARRISON_UPGRADE` (2) to a tower and of `FORT_GARRISON_UPGRADE`
/// (5) to a fort, the level `1` plus the highest held, and nothing to
/// another type. run1846's who=2 seats a sixth Citizen in its tower
/// `2/2014` on 4567, where the bare five refused it.
#[test]
fn a_towers_garrison_limit_takes_its_owners_fort_garrison_level() {
    use crate::tech::{TechTree, TypeDef};
    let mut world = crate::world::World::new(40, 40);
    world.fill_region(
        crate::world::Terrain::Land,
        crate::world::Cell::new(0, 0),
        crate::world::Cell::new(39, 39),
    );
    let mut s = crate::Sim::new(crate::Tuning::RON, world, 2);
    let t = s.add_build_type(BuildType {
        ident: Ident::Tower,
        garrison_max: 5,
        x_size: 1,
        y_size: 1,
        ..BuildType::default()
    });
    let at = Pos::new(20 * 0x300 + 0x180, 20 * 0x300 + 0x180);
    let b = s.add_building(1, at, 0);
    s.buildings[b].ty = Some(t);
    let mut tree = TechTree::new().with_tuning(&crate::Tuning::RON);
    let levels = ["Fort Garrison 2", "Fort Garrison 3", "Fort Garrison 4"]
        .map(|n| tree.add(TypeDef::plain(n, 0)));
    tree.roles.fort_garrison_preq = levels.map(Some);
    s.set_tech_tree(tree);
    assert_eq!(s.garrison_limit(b), 5, "level 1: the column");
    for (k, want) in [(0, 7), (1, 9), (2, 11)] {
        s.tech[1].tech[levels[k]] = true;
        assert_eq!(s.garrison_limit(b), want, "level {}", k + 2);
    }
    s.tech[1].tech[levels[2]] = false;
    s.tech[1].tech[levels[1]] = false;
    assert_eq!(
        s.garrison_limit(b),
        7,
        "run1846's who=2: a sixth Citizen fits"
    );
    s.tech[0].tech[levels[2]] = true;
    assert_eq!(
        s.garrison_limit(b),
        7,
        "another player's level is not the owner's"
    );
    s.tables.build_types[t].ident = Ident::Fort;
    assert_eq!(s.garrison_limit(b), 10, "a fort steps by five");
    s.tables.build_types[t].ident = Ident::Barracks;
    assert_eq!(s.garrison_limit(b), 5, "a barracks takes no step");
}

/// **The first library is the lowest object number, not this crate's slot**
/// (item 4959, `docs/RECGAME.md` §17.4). `LeaderData::get_first_library@006db6c0`
/// walks `objects[who]` from 2000 up, by number, so a library born into a
/// freed lower number is first wherever this crate's array put it. Row 98's
/// who=2 on 9357 (run1948's packet): `2/2029` is slot 157 here and `2/2051`
/// slot 105; theirs answers 2029, and `Build::queue_up`'s redirect sends
/// research 555 there where the slot walk sent it to 2051.
///
/// Made to fail by `first_library` walking slots (it answers `early`).
#[test]
fn the_first_library_is_the_lowest_object_number_not_the_lowest_slot() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (_, c) = city_at(&mut sim, &t, 0, 32, 32);
    let early = sim.add_library(0, tile_pos(40, 32), 8);
    let late = sim.add_library(0, tile_pos(24, 32), 8);
    for l in [early, late] {
        sim.buildings[l].city = Some(c);
    }
    assert!(early < late);
    sim.buildings[early].index = 2051;
    sim.buildings[late].index = 2029;
    assert_eq!(sim.first_library(0), Some(late));
    assert_eq!(sim.queue_home(early), late);
}

/// **`Build::new_library@00627fe0` compares object numbers** (item 4959):
/// `own_index() >= first` reads the short at `+0xa` on both sides, so a
/// library in a later slot with a lower number than the first takes its
/// queue, and one in an earlier slot with a higher number does not.
///
/// Made to fail by `new_library` comparing slots (the queue stays put).
#[test]
fn a_new_library_with_a_lower_number_in_a_later_slot_takes_the_queue() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.tech[0].epoch[tech::Line::Civic as usize] = 2;
    let (_, c0) = city_at(&mut sim, &t, 0, 6, 6);
    let (_, c1) = city_at(&mut sim, &t, 0, 32, 32);
    let first = sim.place_building(0, t.library, tile_pos(14, 6)).unwrap();
    let newer = sim.place_building(0, t.library, tile_pos(40, 32)).unwrap();
    assert!(first < newer, "placed in table order");
    assert_eq!(sim.buildings[first].city, Some(c0));
    assert_eq!(sim.buildings[newer].city, Some(c1));
    sim.buildings[first].index = 2051;
    sim.buildings[newer].index = 2029;
    finish(&mut sim, first);
    assert_eq!(sim.first_library(0), Some(first));
    let tech = sim.tech[0].queued.len().max(9);
    sim.tech[0].queued.resize(tech + 1, 0);
    let item = crate::cities::production::Item::tech_queued(tech, &[0; economy::RESOURCES]);
    sim.buildings[first].queue.items.push(item);
    sim.tech[0].queued[tech] = 1;
    finish(&mut sim, newer);
    assert_eq!(sim.first_library(0), Some(newer));
    assert_eq!(sim.buildings[newer].queue.items.len(), 1);
    assert!(sim.buildings[first].queue.items.is_empty());
}

/// **A finished Red Fort takes the Fortification and Tactics lines, and its
/// own sight the fort level that buys** (item 5021, `docs/RECGAME.md` §20.3):
/// `Build::activate@00623e20`'s wonder arm, lines 1890–1931, walks
/// `FORTIFICATION` and `END_FINALTYPES` and gains each candidate whose
/// prerequisites the owner holds; vslot `+0x160` (`Wall::update_los`) runs
/// after it, at line 2025, so the Red Fort's own `mylos` reads
/// `FORT_UPGRADE_LOS` at level 2. run1979's `0/2019` (TypeIndex `0x216`):
/// `mylos` 22 on 18685, where ours read 20 (16 + 4). A candidate whose
/// prerequisite is not held stays unowned.
#[test]
fn a_finished_red_fort_takes_its_free_techs_before_its_sight() {
    let mut sim = world_sim();
    let mut tree = tech::TechTree::new();
    let line: Vec<tech::TypeId> = (0..17)
        .map(|i| {
            tree.add(tech::TypeDef::new(
                &format!("WONDER{i}"),
                tech::Kind::Building {
                    auto: false,
                    wonder: true,
                },
            ))
        })
        .collect();
    let fortification = tree.add(tech::TypeDef::plain("FORTIFICATION", 0));
    let tactics = tree.add(tech::TypeDef::plain("TACTICS", 0));
    let unheld = tree.add(tech::TypeDef::plain("UNHELD", 0));
    let later = tree.add(tech::TypeDef::plain("LATER", 0).needs(0, unheld));
    tree.roles.wonder_line = line.clone();
    tree.roles.fort_los_preq = [Some(fortification), None, None];
    for candidates in [vec![fortification, later], vec![tactics]] {
        tree.free_rules.push(tech::FreeRule {
            gate: tech::Gate::Wonder(line[tech::wonder::RED_FORT]),
            enabled: 1,
            candidates,
            shape: tech::Shape::PreqMatch,
        });
    }
    sim.set_tech_tree(tree);
    let t = install_types(&mut sim);
    let mut red = bt(Ident::Wonder, Some(t.fort), "ean", 4, 4, 420, 1200, 0);
    red.wonder = true;
    red.los = 16;
    red.tree = Some(line[tech::wonder::RED_FORT]);
    let red = sim.add_build_type(red);
    let _ = city_at(&mut sim, &t, 0, 32, 32);
    let w = sim.place_building(0, red, tile_pos(44, 32)).unwrap();
    finish(&mut sim, w);
    assert!(
        sim.tech[0].tech[fortification] && sim.tech[0].tech[tactics],
        "the Red Fort's two lines, gained on its finish"
    );
    assert!(
        !sim.tech[0].tech[later],
        "a candidate whose prerequisite is unheld stays unowned"
    );
    assert_eq!(
        sim.buildings[w].mylos,
        16 + sim.tables.tuning.fort_upgrade_los[1] + 2,
        "the Red Fort's own sight at the level its grant raised (run1979: 22, not 20)"
    );
}

/// **A finished Statue of Liberty takes every land upgrade its owner's
/// prerequisites open** (item 5633, `docs/RECGAME.md` §257):
/// `Build::activate@00623e20`, lines 1863–1882 (`626b2b`–`626c14`). A
/// candidate is gained where `has_preq`, not `has_tech` and
/// `type_eligible(c, 0)`: the loose question, which the Red Fort's arm does
/// not ask, so a type already marked obsolete is gained too. No tech gained
/// on the frame opens it, which is what the `gain_tech` block of the same
/// wonder asks. Row 2045, who 3 on 22,363: the Light Tank and the Commando.
#[test]
fn a_finished_statue_of_liberty_takes_the_upgrades_its_owner_s_techs_open() {
    let run = |held: usize, enabled: i32| {
        let mut sim = world_sim();
        let mut tree = tech::TechTree::new();
        let line: Vec<tech::TypeId> = (0..17)
            .map(|i| {
                tree.add(tech::TypeDef::new(
                    &format!("WONDER{i}"),
                    tech::Kind::Building {
                        auto: false,
                        wonder: true,
                    },
                ))
            })
            .collect();
        let plain = tech::UnitTraits::default();
        let known = tree.add(tech::TypeDef::plain("KNOWN", 0));
        let unheld = tree.add(tech::TypeDef::plain("UNHELD", 0));
        let tank = tree.add(tech::TypeDef::unit("Light Tank", plain).needs(0, known));
        let stale = tree.add(tech::TypeDef::unit("Obsolete", plain).needs(0, known));
        let later = tree.add(tech::TypeDef::unit("Later", plain).needs(0, unheld));
        let ship = tree.add(tech::TypeDef::unit("Ship", plain).needs(0, known));
        tree.roles.wonder_line = line.clone();
        tree.free_rules.push(tech::FreeRule {
            gate: tech::Gate::Wonder(line[tech::wonder::STATUE_OF_LIBERTY]),
            enabled,
            candidates: vec![tank, stale, later],
            shape: tech::Shape::Liberty,
        });
        sim.set_tech_tree(tree);
        let t = install_types(&mut sim);
        let mut wonder = bt(Ident::Wonder, Some(t.fort), "ean", 4, 4, 420, 1200, 0);
        wonder.wonder = true;
        wonder.tree = Some(line[held]);
        let wonder = sim.add_build_type(wonder);
        let _ = city_at(&mut sim, &t, 0, 32, 32);
        sim.tech[0].tech[known] = true;
        sim.tech[0].obs[stale] = true;
        let w = sim.place_building(0, wonder, tile_pos(44, 32)).unwrap();
        assert!(!sim.tech[0].tech[tank], "nothing before the finish");
        finish(&mut sim, w);
        [tank, stale, later, ship].map(|u| sim.tech[0].tech[u])
    };
    let statue = tech::wonder::STATUE_OF_LIBERTY;
    assert_eq!(
        run(statue, 1),
        [true, true, false, false],
        "the open upgrade and the obsolete one; not the unheld nor the ship"
    );
    assert_eq!(run(statue, 0), [false; 4], "LIBERTY_FREE_UPGRADES 0");
    assert_eq!(run(tech::wonder::RED_FORT, 1), [false; 4], "another wonder");
}

/// **A building made mid-walk is reached only ahead of the cursor** (item
/// 5169, `docs/RECGAME.md` §56). `Objects::process_all@0065dce0` walks the
/// buildings leader by leader and reads each leader's count as it goes, so
/// a city taken inside its owner's band by a *lower* leader is handed over
/// behind the cursor and not processed until the next frame: the swap's
/// `eject_contents(1, −1, 0, 1)` leaves `0x4000` on the empty new record
/// through the frame's print (row 40, run2336: who=5's `5/2073` handed to
/// who=1 as `1/2042` on 8039, theirs `0x5100` on 8040). Taken by a *higher*
/// leader, the new record is ahead and its `process_ejection` clears the
/// bit the same frame. Red on the base, which walked every new building.
#[test]
fn a_city_taken_behind_the_walk_keeps_its_eject_bit_to_the_next_frame() {
    let taken = |owner: Player, captor: Player| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (b, _) = city_at(&mut sim, &t, owner, 32, 32);
        sim.tech[owner as usize].epoch[tech::Line::Civic as usize] = 1;
        let _ = city_at(&mut sim, &t, owner, 8, 8);
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        let bd = &mut sim.buildings[b];
        bd.damage = bd.hits;
        bd.sync_health();
        // The re-test runs where `frame + o` is a multiple of 64.
        let o = i64::from(sim.buildings[b].index);
        sim.frame = 1024 - o.rem_euclid(64);
        // Held fire, so the units' band takes nothing: the hand-over is the
        // city's own re-test, inside the building walk, as on row 40.
        for i in 0..4 {
            let u = spawn(&mut sim, captor, hoplite, tile_pos(36, 32 + i));
            sim.units[u].combat.stance = combat::Stance::HoldFire;
        }
        let pos = sim.buildings[b].pos;
        sim.tick();
        let n = (0..sim.buildings.len())
            .find(|&n| {
                let bd = &sim.buildings[n];
                bd.alive && bd.owner == captor && bd.pos == pos
            })
            .expect("the city changed hands on the tick");
        assert!(sim.buildings[n].garrison.is_empty());
        sim.buildings[n].eject_pending
    };
    assert!(
        taken(1, 0),
        "taken by a lower leader: behind the cursor, 0x4000 kept"
    );
    assert!(
        !taken(0, 1),
        "taken by a higher leader: reached, process_ejection clears it"
    );
}

/// Three players' sites of one Village type stacked at one point, placed
/// in the order given (the last placed heads the cell's chain), on a world
/// with three seats.
fn stacked_sites(order: [Player; 3]) -> (Sim, [usize; 3]) {
    let mut w = World::new(16, 16);
    w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(15, 15));
    let mut sim = Sim::new(Tuning::RON, w, 3);
    let t = install_types(&mut sim);
    let at = tile_pos(32, 32);
    let sites = order.map(|who| sim.init_build(who, t.village, at, false));
    let ty = sim.buildings[sites[0]].ty.unwrap();
    let corner = sim.tile_corner(ty, at);
    let both = tile::PLACED | tile::PLACED_TWICE;
    for p in sim.footprint(ty, corner) {
        assert_eq!(sim.world.tile_mask(p) & both, both, "{p:?} is placed twice");
    }
    (sim, sites)
}

/// **A double-placed tile's sites go in the chain's order** (item 5170,
/// `Wall::kill_at_tile@0063d440`): `find_building_placed_at` is asked
/// again after each disband and answers the chain's head first. run2209's
/// 21791: who=4's Village `4/2044` under `3/2002` under `2/2002` starts,
/// the head goes, then `3/2002`, and `4/2044` keeps the `up_who` 3 the
/// last one above it left. Made to fail by taking the sites in slot
/// order, which takes the middle one first and leaves the head's owner.
#[test]
fn a_started_site_kills_the_sites_over_it_head_first() {
    // Slots 0, 1, 2 for who=0, 1, 2: who=2's heads the chain, who=0's is
    // at the bottom and starts.
    let (mut sim, [bottom, middle, head]) = stacked_sites([0, 1, 2]);
    assert_eq!(sim.chain_words(Obj::Building(bottom)).up_who, 1);
    sim.start_building(bottom);
    assert!(!sim.buildings[middle].alive && !sim.buildings[head].alive);
    let w = sim.chain_words(Obj::Building(bottom));
    assert_eq!(
        (w.up, w.up_who),
        (-1, 1),
        "the middle site's owner, left last"
    );
}

/// **A started site over the tile ends that tile's search** (item 5170,
/// `Wall::kill_at_tile@0063d440`, vslot `+0x50` `WallData::is_started`):
/// the head of the chain is started, so the unstarted site below it is
/// never reached and stays. Made to fail by skipping a started site.
#[test]
fn a_started_site_at_the_head_spares_the_sites_below_it() {
    let (mut sim, [below, starter, head]) = stacked_sites([2, 0, 1]);
    sim.buildings[head].started = true;
    sim.start_building(starter);
    assert!(
        sim.buildings[below].alive,
        "the site under the started one stays"
    );
    assert!(sim.buildings[head].alive);
}

/// **A dead captor still captures** (item 5249, `docs/RECGAME.md` §128;
/// run2439's 6157, row 88): `Build::check_capture@006276a0`'s captor gate
/// reads the attacker's slot by its data and asks no liveness, so a round
/// landing after its shooter died takes a city at zero that its live
/// fellows outweigh. The dead shooter is out of the cell chain, so it
/// counts for nothing in the weighing.
#[test]
fn a_round_whose_shooter_died_captures_a_city_at_zero() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 1, 32, 32);
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let bd = &mut sim.buildings[b];
    bd.damage = bd.hits;
    bd.sync_health();
    sim.frame = 1000;
    let _h1 = spawn(&mut sim, 0, hoplite, tile_pos(36, 32));
    let _h2 = spawn(&mut sim, 0, hoplite, tile_pos(36, 33));
    let _h3 = spawn(&mut sim, 0, hoplite, tile_pos(36, 34));
    let dead = spawn(&mut sim, 0, hoplite, tile_pos(36, 35));
    sim.units[dead].health = 0;
    assert!(!sim.units[dead].alive());
    assert!(
        sim.check_capture(b, dead),
        "three live against two, the dead shooter's round"
    );
    assert!(!sim.cities.cities[c].alive);
}

/// **A repairer struck by a capturing blow asks for its city before the
/// capture** (item 5346, `docs/RECGAME.md` §182–§183): `Object::do_damage
/// @0064a480` spills a blow on a city building onto its repairers
/// (`:1155`–`:1300`) ahead of `Build::check_capture` (`:1322`), so the
/// struck Citizen's `take_damage` peasant arm finds its own city, whose
/// bell is already up, and rings nothing. Row 111 of the thirtieth on
/// 16,310: `1/79`'s round captures who 6's city 13 and spills onto its
/// repairer `6/42`, four tiles off city 13 and at 28 against city 16's
/// radius 28; ours, capturing first, found city 16 and rang its bell
/// (fourteen GARRISONs, a group more, `city_flags` 0x40).
///
/// Made to fail with the spill moved back after the capture.
#[test]
fn a_repairer_struck_by_a_capturing_blow_asks_for_its_city_before_the_capture() {
    use crate::orders::{Body, Order};
    let (mut sim, t, citizen, _) = alarm_sim();
    sim.tables.unit_types[citizen].worker = crate::orders::Worker::Citizen;
    sim.cities.nation[0].human = false;
    sim.ai.lobby.difficulty = 2;
    sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
    let (a, ca) = city_at(&mut sim, &t, 0, 32, 32);
    let (_, cb) = city_at(&mut sim, &t, 0, 45, 45);
    // City 13: its bell up, at its ceiling.
    sim.cities.cities[ca].alarm = true;
    let bd = &mut sim.buildings[a];
    bd.damage = bd.hits;
    bd.sync_health();
    // The spill's reach is the footprint's (`x_size × 0xc0`), which the
    // fixture's village leaves at 0.
    let p = bd.combat.as_mut().expect("a city's combat columns");
    (p.x_size, p.y_size) = (4, 4);
    sim.frame = 1000;
    // The repairer, a tile off A's centre toward B: inside both radii.
    let hand = sim.init_unit(0, citizen, tile_pos(33, 33));
    sim.units[hand].orders.push_back(Order {
        flags: 0,
        body: Body::Repair(a),
    });
    let (ht, at, bt_) = (
        sim.units[hand].pos.tile(),
        sim.cities.cities[ca].pos.tile(),
        sim.cities.cities[cb].pos.tile(),
    );
    assert!(
        crate::world::vector_dist(ht.x - bt_.x, ht.y - bt_.y) <= sim.radius_of(cb),
        "the repairer stands in B's radius"
    );
    assert!(crate::world::vector_dist(ht.x - at.x, ht.y - at.y) <= sim.radius_of(ca));
    let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
    let hs: Vec<usize> = (0..3)
        .map(|i| spawn(&mut sim, 1, hoplite, tile_pos(36, 32 + i)))
        .collect();
    let groups = sim.orders.last_group[0];
    let frame = sim.frame;
    sim.do_damage(
        Obj::Unit(hs[2]),
        Obj::Building(a),
        movement::Angle(0),
        false,
        0x800,
        false,
        false,
        frame,
    );
    assert!(!sim.cities.cities[ca].alive, "the blow captures A");
    assert!(
        sim.combat.hits.iter().any(|h| h.target == Obj::Unit(hand)),
        "the blow spills onto A's repairer"
    );
    assert!(
        !sim.cities.cities[cb].alarm,
        "B's bell stays down: the repairer found A, bell up"
    );
    assert_eq!(sim.orders.last_group[0], groups, "no bell group is pushed");
    assert!(
        sim.units[hand]
            .orders
            .iter()
            .all(|o| !matches!(o.body, Body::Garrison { .. })),
        "{:?}",
        sim.units[hand].orders
    );
}

/// **`validate_disband`'s arms on a city, the presser's** (item 5506,
/// `docs/CLIENT_INPUT.md` §113.4): the capital refuses; a city with a
/// member that is not `NO_CITY` refuses, and one whose members all are does
/// not; a city another leader still in the game once held as its capital
/// refuses, until that leader falls. The pump's `disband_refused` answers
/// none of them.
#[test]
fn a_city_refuses_the_presser_s_disband() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let (b, c) = city_at(&mut sim, &t, 0, 20, 20);
    let other = sim.add_building(0, tile_pos(24, 20), 20);
    sim.buildings[other].ty = Some(t.farm);
    sim.cities.cities[c].members.clear();
    sim.cities.cities[c].was_capital = 0;
    sim.cities.cities[c].capital = true;
    assert!(sim.city_disband_refused(b), "the capital");
    assert!(!sim.disband_refused(&[b]), "the pump asks no such arm");
    sim.cities.cities[c].capital = false;
    assert!(!sim.city_disband_refused(b), "a bare city goes");
    sim.cities.cities[c].members.push(other);
    assert!(sim.city_disband_refused(b), "a Farm stands in it");
    sim.tables.build_types[t.farm].flags |= flags::NO_CITY;
    assert!(!sim.city_disband_refused(b), "no city's building counts");
    sim.cities.cities[c].was_capital = 1;
    assert!(!sim.city_disband_refused(b), "its own old capital");
    sim.cities.cities[c].was_capital = 2;
    assert!(sim.city_disband_refused(b), "slot 1's old capital");
    sim.leaders.defeated[1] = true;
    assert!(!sim.city_disband_refused(b), "slot 1 is out");
    assert!(!sim.city_disband_refused(other), "a Farm is no city");
}

/// **`Leader::lost_a_city@006dc6d0` by `ELIMINATION`** (item 5510): under 2
/// a capital's loss is the defeat, type 2, whatever stands, and any other
/// city falls to the no-city arm; under 3 a city assimilated to the loser is,
/// type 3, and one that is not is nothing, its last one too; under 0 and 1 the last
/// city's loss is, type 0.
#[test]
fn a_lost_city_defeats_by_the_elimination_setting() {
    let fate = |mode: i32, cities: i32, capital: bool, own: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.ai.lobby.elimination = mode;
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        for k in 0..cities {
            let _ = city_at(&mut sim, &t, 1, 8 + 24 * k, 8);
        }
        sim.lost_a_city(1, capital, own, Some(0));
        let e = sim.leader_endgame(1);
        sim.leaders.defeated[1].then_some((e.defeat_type, e.defeated_by))
    };
    for mode in [0, 1] {
        assert_eq!(fate(mode, 1, true, true), None, "mode {mode}: one stands");
        assert_eq!(fate(mode, 0, false, false), Some((0, 0)), "mode {mode}");
    }
    assert_eq!(fate(2, 1, true, false), Some((2, 0)), "the capital");
    assert_eq!(fate(2, 1, false, true), None, "no capital, one stands");
    assert_eq!(fate(2, 0, false, true), Some((0, 0)), "no capital, none");
    assert_eq!(fate(3, 1, false, true), Some((3, 0)), "its own city");
    assert_eq!(fate(3, 1, true, false), None, "a taken one");
    assert_eq!(fate(3, 0, true, false), None, "a taken one, and none stand");
}

/// Under `ELIMINATION` 2 the Persians' other capital keeps them in
/// (`has_tribe_bonus(0x17)` and `find_capital` answering the loser).
#[test]
fn a_persian_s_other_capital_keeps_it_in_the_sudden_death() {
    let fate = |persians: bool, other: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.ai.lobby.elimination = 2;
        sim.set_tribe(1, if persians { 23 } else { 11 });
        let (_, c) = city_at(&mut sim, &t, 1, 8, 8);
        sim.cities.cities[c].capital = other;
        sim.lost_a_city(1, true, true, Some(0));
        sim.leaders.defeated[1]
    };
    assert!(!fate(true, true));
    assert!(fate(true, false), "no other capital");
    assert!(fate(false, true), "another nation");
}

/// **A captured city under Sudden Death closes the loser**: the race and the
/// owner are read off the record `City::close` closes, not off the
/// caller's word.
#[test]
fn a_capture_under_sudden_death_defeats_an_assimilated_owner_alone() {
    let fate = |mode: i32, race: Player| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (b, c) = city_at(&mut sim, &t, 1, 32, 32);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let _ = city_at(&mut sim, &t, 1, 8, 8);
        sim.cities.cities[c].race = Some(race);
        sim.ai.lobby.elimination = mode;
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        let bd = &mut sim.buildings[b];
        bd.damage = bd.hits;
        bd.sync_health();
        sim.frame = 1000;
        let hs: Vec<usize> = (0..3)
            .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
            .collect();
        assert!(sim.check_capture(b, hs[2]));
        sim.leaders.defeated[1].then(|| sim.leader_endgame(1).defeat_type)
    };
    assert_eq!(fate(1, 1), None);
    assert_eq!(fate(3, 1), Some(3));
    assert_eq!(fate(3, 0), None);
}

/// **`Unit::close@0060ee50:246`**: the last counted unit of a leader with no
/// city takes the leader with it, type 0 and no captor. A city, another
/// unit, or a slot past the leaders keeps it in.
#[test]
fn the_last_unit_of_a_leader_with_no_city_defeats_it() {
    let fate = |cities: i32, units: i32| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        for k in 0..cities {
            let _ = city_at(&mut sim, &t, 1, 8 + 24 * k, 8);
        }
        let ty = sim.add_unit_type(hoplite_type(t.barracks));
        sim.tables.unit_types[ty].price.pop = 1;
        let us: Vec<usize> = (0..units)
            .map(|i| {
                sim.track_unit_type(1, ty, 1);
                spawn(&mut sim, 1, ty, tile_pos(36, 32 + i))
            })
            .collect();
        sim.frame = 700;
        sim.die_with(us[0], 0);
        let e = sim.leader_endgame(1);
        sim.leaders.defeated[1].then_some((e.defeat_type, e.defeated_by, e.defeat_stamp))
    };
    assert_eq!(fate(0, 1), Some((0, -1, 700)));
    assert_eq!(fate(0, 2), None, "a unit stands");
    assert_eq!(fate(1, 1), None, "a city stands");
}

/// **A spent missile is a unit there too** (item 5528;
/// `tools/emu/missile_close.py`, the original's `Unit::close` run whole): the
/// V2 that was the last counted unit of a leader with no city takes the
/// leader with it as it fires. A city, another unit or a type of no
/// population keeps it in.
#[test]
fn the_last_missile_of_a_leader_with_no_city_defeats_it() {
    let fate = |cities: i32, units: i32, pop: i32| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        for k in 0..cities {
            let _ = city_at(&mut sim, &t, 1, 8 + 24 * k, 8);
        }
        let ty = sim.add_unit_type(hoplite_type(t.barracks));
        sim.tables.unit_types[ty].price.pop = pop;
        sim.tables.unit_types[ty].combat.obj_masks |= crate::combat::mask::MISSILE;
        let us: Vec<usize> = (0..units)
            .map(|i| {
                sim.track_unit_type(1, ty, 1);
                spawn(&mut sim, 1, ty, tile_pos(36, 32 + i))
            })
            .collect();
        sim.frame = 700;
        sim.missile_dies(us[0]);
        let e = sim.leader_endgame(1);
        sim.leaders.defeated[1].then_some((e.defeat_type, e.defeated_by, e.defeat_stamp))
    };
    assert_eq!(fate(0, 1, 1), Some((0, -1, 700)));
    assert_eq!(fate(0, 2, 1), None, "a unit stands");
    assert_eq!(fate(1, 1, 1), None, "a city stands");
    assert_eq!(fate(0, 1, 0), None, "a type of no population");
}

/// **The Tech Race's win** (`Leader::gain_tech@006dcb60:1246`): the gain of
/// the ending age under `VICTORY` 9 ends the game for its owner, type 3, and
/// the rest fall by the cascade; the age before it and another `VICTORY` do
/// not. In peace the ending age is gained as it is queued, unpaid
/// (`Build::queue_up@00620f40:168`).
#[test]
fn the_ending_age_wins_the_tech_race() {
    let open = |victory: i32, ending: i32| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let mut tree = sim.tables.tech_tree.clone();
        tree.add(tech::TypeDef::age("Classical", 0));
        sim.set_tech_tree(tree);
        sim.ai.lobby.victory = victory;
        sim.ai.lobby.ending_technology = ending;
        sim.sync_setup_from_lobby();
        let (b, _) = city_at(&mut sim, &t, 0, 8, 8);
        (sim, b)
    };
    let fate = |victory: i32, ending: i32| {
        let (mut sim, _) = open(victory, ending);
        let age = sim.tables.tech_tree.ages[0].expect("an age");
        sim.gain_tech(0, age);
        let (a, b) = (sim.leader_endgame(0), sim.leader_endgame(1));
        (
            a.won,
            a.victory_type,
            sim.leaders.defeated[1],
            b.defeat_type,
        )
    };
    assert_eq!(fate(9, 1), (true, 3, true, 5));
    assert_eq!(fate(9, 2), (false, 0, false, 0), "an age short");
    assert_eq!(fate(0, 1), (false, 0, false, 0), "no race");

    let queued = |rush: i32| {
        let (mut sim, b) = open(9, 1);
        sim.ai.lobby.rush_rules = rush;
        let age = sim.tables.tech_tree.ages[0].expect("an age");
        for l in &mut sim.economy.ledgers {
            l.bucket = [0; economy::RESOURCES];
        }
        let _ = sim.queue_tech(b, age);
        (sim.tech[0].ages, sim.leader_endgame(0).won)
    };
    assert_eq!(queued(3), (1, true), "peace grants it, unpaid");
    assert_eq!(queued(0), (0, false), "war does not");
}

/// **A Forbidden City closed under Sudden Death** (`Build::close@00628980`
/// `:395`-`:424`, item 5510): its owner loses every live city it founded, so
/// it falls, type 3, by the city's holder. One that founded none stays in,
/// and under Sudden Death Capital an owner that holds its capital does too.
#[test]
fn a_forbidden_city_closed_under_sudden_death_defeats_a_founder() {
    let fate = |mode: i32, holder: Player, founder: Player| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.ai.lobby.elimination = mode;
        let (_, c) = city_at(&mut sim, &t, holder, 8, 8);
        sim.cities.cities[c].founder = founder;
        let b = sim.add_building(1, tile_pos(40, 40), 20);
        sim.buildings[b].ty = Some(t.farm);
        sim.buildings[b].active = true;
        sim.tables.build_types[t.farm].tree = Some(0x213);
        sim.forbidden_city_close(b);
        let e = sim.leader_endgame(1);
        sim.leaders.defeated[1].then_some((e.defeat_type, e.defeated_by))
    };
    assert_eq!(fate(3, 0, 1), Some((3, 0)), "a founded city, taken");
    assert_eq!(fate(3, 0, 0), None, "it founded none");
    assert_eq!(fate(2, 1, 1), None, "Sudden Death Capital");
}

/// **The walk stops at the holder's city count, not at its last slot** (item
/// 5528, `Build::close@00628980:414` and `:425`, `[edx]` = `city_num`
/// `+0x3f8` at `62903b` and `629079`): a dead low slot hides the high ones.
/// The original's own run (`pass-1232/ra_arms.py`): slot 0 dead and slot 1
/// `who`'s founding asks `lost_a_city` never; both live, once. A slot is the
/// holder's own, so another leader's records between them move nothing, and a
/// dead slot taken again (`Cities::init_city@007352c0`) brings the high one
/// back.
#[test]
fn a_dead_low_slot_hides_a_holder_s_high_city_from_the_forbidden_city_s_close() {
    let fate = |dead: bool, refounded: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        sim.ai.lobby.elimination = 3;
        for l in &mut sim.tech {
            l.epoch[tech::Line::Civic as usize] = 1;
        }
        // Another leader's record first, and one between the holder's two; neither its own founding,
        // which the walk would ask of it as a holder.
        let (_, o0) = city_at(&mut sim, &t, 1, 8, 40);
        let (b0, c0) = city_at(&mut sim, &t, 0, 8, 8);
        let (_, o1) = city_at(&mut sim, &t, 1, 40, 40);
        let (_, c1) = city_at(&mut sim, &t, 0, 40, 8);
        sim.cities.cities[c1].founder = 1;
        for o in [o0, o1] {
            sim.cities.cities[o].founder = 0;
        }
        if dead {
            sim.cities.cities[c0].alive = false;
        }
        if refounded {
            let c = sim.init_city(0, b0, false, false);
            assert_eq!(c, c0, "the owner's first dead slot");
        }
        let b = sim.add_building(1, tile_pos(56, 56), 20);
        sim.buildings[b].ty = Some(t.farm);
        sim.buildings[b].active = true;
        sim.tables.build_types[t.farm].tree = Some(0x213);
        sim.forbidden_city_close(b);
        let e = sim.leader_endgame(1);
        sim.leaders.defeated[1].then_some((e.defeat_type, e.defeated_by))
    };
    assert_eq!(fate(false, false), Some((3, 0)), "both live");
    assert_eq!(fate(true, false), None, "slot 0 dead: slot 1 is not asked");
    assert_eq!(fate(true, true), Some((3, 0)), "slot 0 taken again");
}

/// **A defeated leader's standing city still keeps a Fort and a city their
/// distance** (item 5544, `docs/CITIES.md` §2.6.2, §2.6.3): both spacing walks
/// ask `leader_flags & 1` (`blocked_location@006375b0:180`, `:283`), the seat,
/// which `Leader::defeat` keeps. Row 2020's 17,957: leader 7 is defeated, its
/// city at tile (32, 216) stands, and three of the four centres of who 2's
/// Fortress lie within 32 tiles of it.
#[test]
fn a_defeated_leader_s_city_still_spaces_a_fort_and_a_city() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    city_at(&mut sim, &t, 0, 8, 32);
    city_at(&mut sim, &t, 1, 54, 32);
    for defeated in [false, true] {
        sim.leaders.defeated[1] = defeated;
        let at = |ty, x| sim.blocked_site(Some(0), ty, tile_pos(x, 32), None);
        assert_eq!(
            [at(t.fort, 22), at(t.fort, 21)],
            [Blocked::FortCityDistance, Blocked::Clear],
            "32 tiles from the enemy's city and 33, defeated {defeated}"
        );
    }
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    city_at(&mut sim, &t, 0, 5, 32);
    city_at(&mut sim, &t, 1, 54, 32);
    for c in (0..16).flat_map(|x| (0..16).map(move |y| Cell::new(x, y))) {
        sim.world.set_owner(c, Owner::Player(0), Owner::None);
    }
    for defeated in [false, true] {
        sim.leaders.defeated[1] = defeated;
        assert_eq!(
            sim.blocked_site(Some(0), t.village, tile_pos(30, 32), None),
            Blocked::CityDistance,
            "24 tiles from the enemy's city, defeated {defeated}"
        );
    }
    let c = sim.cities.cities.iter().position(|c| c.owner == 1).unwrap();
    sim.cities.cities[c].alive = false;
    assert_eq!(
        sim.blocked_site(Some(0), t.village, tile_pos(30, 32), None),
        Blocked::Clear,
        "the city alone refused it"
    );
}

/// **A person whose defeated ally lost a city in the last 75 frames places no
/// city** (item 5544): `blocked_site@00636a50:57` asks the seat,
/// `leader_flags & 1`, and not the defeat.
#[test]
fn a_defeated_ally_s_lost_city_still_holds_a_person_s_city() {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    sim.make_allies(0, 1);
    sim.cities.nation[0].human = true;
    sim.frame = 100;
    sim.cities.lost_city_stamp[1] = Some(50);
    for defeated in [false, true] {
        sim.leaders.defeated[1] = defeated;
        let at = |sim: &Sim| sim.blocked_site(Some(0), t.village, tile_pos(32, 32), None);
        assert_eq!(at(&sim), Blocked::LostCity, "defeated {defeated}");
        let mut late = sim.clone();
        late.frame = 125;
        assert_eq!(at(&late), Blocked::Clear, "75 frames on");
    }
}

/// **World Government on a taken capital** (item 5600): under `ELIMINATION`
/// 1 a capital lost to a captor who holds the bonus is the defeat, type 1,
/// though a city stands. Without the bonus, by another city, or under another
/// setting it is not, and a loser with the Forbidden City stays in. The mark
/// `leader_flags2 & 0x200` stands where the capital was the last city.
#[test]
fn a_capital_lost_to_world_government_is_the_defeat() {
    let fate = |mode: i32, held: bool, capital: bool, forbidden: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let gg = sim.lay_world_government();
        sim.ai.lobby.elimination = mode;
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let (b, _) = city_at(&mut sim, &t, 1, 8, 8);
        sim.tech[0].tech[gg] = held;
        if forbidden {
            let ty = sim.buildings[b].ty.expect("a type");
            sim.tables.build_types[ty].tree = Some(crate::leaders::capital::FORBIDDEN_CITY);
            assert!(sim.holds_forbidden_city(1));
        }
        sim.lost_a_city(1, capital, true, Some(0));
        sim.leaders.defeated[1].then_some(sim.leader_endgame(1).defeat_type)
    };
    assert_eq!(fate(1, true, true, false), Some(1));
    assert_eq!(fate(1, false, true, false), None, "no bonus");
    assert_eq!(fate(1, true, false, false), None, "another city");
    assert_eq!(fate(0, true, true, false), None, "ELIMINATION 0");
    assert_eq!(fate(1, true, true, true), None, "the Forbidden City");

    // **The mark** (item 5615; the original run, `defeat_at_once.py` on run2883): the capital taken by a holder leaves
    // `leader_flags2` 0x202 and type 1 where it was the loser's last city. With another left, the captor arm takes that
    // one too and its inner `defeat(0, by, 0)` is the call past the guard: 2 and type 0.
    let taken = |held: bool, another: bool| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let gg = sim.lay_world_government();
        sim.ai.lobby.elimination = 1;
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let (_, c) = city_at(&mut sim, &t, 1, 8, 8);
        assert!(sim.cities.cities[c].capital);
        if another {
            let _ = city_at(&mut sim, &t, 1, 32, 32);
        }
        sim.tech[0].tech[gg] = held;
        assert!(sim.capture_city(0, c, 1).is_some());
        let word = |s: &Sim| {
            let (one, two) = s.leader_flag_words(1);
            (
                one.unwrap() & 0x42,
                two.unwrap(),
                s.leader_endgame(1).defeat_type,
            )
        };
        let first = word(&sim);
        assert_eq!(sim.leader_flag_words(0).1, Some(0), "the captor's word");
        // A later defeat stops at the guard, whatever it is given.
        if sim.leaders.defeated[1] {
            sim.defeat(1, crate::leaders::endgame::DEFEAT_ELIMINATION, None, !held);
            assert_eq!(word(&sim), first, "held {held}, another {another}");
        }
        first
    };
    assert_eq!(taken(true, false), (0x40, 0x202, 1), "the last city");
    assert_eq!(taken(false, false), (0x40, 2, 0), "the last city, no bonus");
    assert_eq!(taken(true, true), (0x40, 2, 0), "another city left");
    assert_eq!(taken(false, true), (2, 0, 0), "another left, no bonus");
}

/// **World Government gained** (item 5600): every city of the gainer's that
/// is another race's assimilates, and under `ELIMINATION` 1 the leader whose
/// capital it holds is defeated; under 0 it is not.
#[test]
fn world_government_gained_assimilates_and_defeats() {
    for (mode, another) in [(0, true), (1, true), (1, false)] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let gg = sim.lay_world_government();
        sim.ai.lobby.elimination = mode;
        sim.tech[0].epoch[tech::Line::Civic as usize] = 1;
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let (_, taken) = city_at(&mut sim, &t, 0, 8, 8);
        if another {
            let (_, own) = city_at(&mut sim, &t, 1, 32, 32);
            sim.cities.cities[own].capital = false;
        }
        let c = &mut sim.cities.cities[taken];
        (c.race, c.capital, c.was_capital) = (Some(1), false, 1 << 1);
        sim.gain_tech(0, gg);
        assert_eq!(sim.cities.cities[taken].race, Some(0), "mode {mode}");
        assert_eq!(sim.leaders.defeated[1], mode == 1, "mode {mode}");
        if mode == 1 {
            // Asked as type 1 and marked; the captor arm hands the loser's own
            // city over first, and the last one's loss writes 0 and no mark
            // (items 5518 and 5615; run2230 and run2906). A loser with no city
            // is posed, for no leader in play has none: it holds the argument.
            let e = sim.leader_endgame(1);
            let f2 = sim.leader_flag_words(1).1.unwrap();
            let want = if another { (0, 2) } else { (1, 0x202) };
            assert_eq!((e.defeat_type, f2), want, "another {another}");
            assert_eq!(e.defeated_by, 0);
        }
    }
}

/// **A captor with World Government assimilates what it takes** (item 5600,
/// `City::capture@00736c40:67`): the taken city's `race` is the captor's at
/// once, and the loser's without the bonus.
#[test]
fn a_captor_with_world_government_takes_the_city_s_race_too() {
    for held in [false, true] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let gg = sim.lay_world_government();
        let (b, _) = city_at(&mut sim, &t, 1, 32, 32);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let _ = city_at(&mut sim, &t, 1, 8, 8);
        sim.tech[0].tech[gg] = held;
        let hoplite = sim.add_unit_type(hoplite_type(t.barracks));
        let bd = &mut sim.buildings[b];
        bd.damage = bd.hits;
        bd.sync_health();
        sim.frame = 1000;
        let hs: Vec<usize> = (0..3)
            .map(|i| spawn(&mut sim, 0, hoplite, tile_pos(36, 32 + i)))
            .collect();
        assert!(sim.check_capture(b, hs[2]));
        let mut taken = sim.cities.cities.iter().filter(|c| c.alive && c.owner == 0);
        let race = taken.next().expect("player 0 has the city now").race;
        assert_eq!(race, Some(if held { 0 } else { 1 }), "held {held}");
    }
}

/// **World Government wins the wonder race at once** (item 5600): under
/// `VICTORY` 0 the side ahead starts a clock, and holding the bonus it wins
/// on the frame.
#[test]
fn world_government_ends_the_wonder_race_at_once() {
    for (victory, held) in [(0, false), (0, true), (1, false), (1, true)] {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let gg = sim.lay_world_government();
        let (b, _) = city_at(&mut sim, &t, 1, 8, 8);
        let rec = sim.buildings[b].ty.expect("a type");
        sim.tables.build_types[rec].wonder = true;
        sim.tables.build_types[rec].wonder_val = 8;
        sim.ai.ai[1].census.wonder_mark = 1;
        sim.ai.ai[1].census.wonder_slots = vec![Some(b)];
        sim.ai.lobby.victory = victory;
        sim.ai.lobby.wonder_win_points = 1;
        sim.tech[1].tech[gg] = held;
        sim.process_victory_wonder();
        let e = sim.leader_endgame(1);
        let won = held || victory == 1;
        assert_eq!((e.won, e.wonderwin_timer), (won, i32::from(!won)));
        // The winner's mark is the bonus and not the setting (item 5615; the original run on run2906): `VICTORY` 1 wins
        // at once unmarked. The loser's is 2 alone.
        let f2 = |s: &Sim, who| s.leader_flag_words(who).1.unwrap();
        assert_eq!(f2(&sim, 1), if held { 0x100 } else { 0 });
        assert_eq!(f2(&sim, 0), if won { 2 } else { 0 });
        if won {
            sim.victory(1, crate::leaders::endgame::VICTORY_WONDER, !held);
            assert_eq!(f2(&sim, 1), if held { 0x100 } else { 0 }, "the guard");
        }
    }
}

/// **A city's fall withdraws what its owner had committed to the captor**
/// (item 5600, `Cities::capture_city@00733380:142`): both records clear and
/// the goods set aside go back. An offer not committed to stands, and so does
/// the captor's own commitment to the loser.
#[test]
fn a_city_s_fall_withdraws_the_loser_s_committed_deal() {
    let after = |loser: i32, captor: i32| {
        let mut sim = world_sim();
        let t = install_types(&mut sim);
        let (_, c) = city_at(&mut sim, &t, 1, 32, 32);
        sim.tech[1].epoch[tech::Line::Civic as usize] = 1;
        let _ = city_at(&mut sim, &t, 1, 8, 8);
        let l = &mut sim.leaders.tribute;
        l[1].dip[0].treaty = 1;
        l[1].dip[0].offers[0] = 800;
        l[1].dip[0].agree = loser;
        l[1].tributes[0] = 800;
        l[0].dip[1].treaty = 1;
        l[0].dip[1].offers[0] = -800;
        l[0].dip[1].agree = captor;
        assert!(sim.capture_city(0, c, 1).is_some());
        let l = &sim.leaders.tribute;
        (
            (l[1].dip[0].agree, l[1].dip[0].treaty, l[1].dip[0].offers[0]),
            (l[0].dip[1].treaty, l[0].dip[1].offers[0]),
            l[1].tributes[0],
        )
    };
    assert_eq!(after(1, 0), ((0, -1, 0), (-1, 0), 0));
    assert_eq!(after(0, 0), ((0, 1, 800), (1, -800), 800), "not committed");
    assert_eq!(
        after(0, 1),
        ((0, 1, 800), (1, -800), 800),
        "the captor's own"
    );
}
