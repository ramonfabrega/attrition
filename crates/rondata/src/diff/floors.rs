//! The scored floors, and the handoff's `Scoreboard:` line against them.

/// One map's headline floors: ticks and orders before divergence on its
/// score run, and its word — the frame its draw stream parts — beside
/// them. The pair is the score and the word is the instrument
/// (`docs/DECISIONS.md` 26). The scoring tests assert against these
/// fields rather than their own literals, and the queue's handoff states
/// the same six numbers on a `Scoreboard:` line that
/// `the_handoff_s_scoreboard_is_the_floors` parses — so a floor that
/// moves without the handoff, or a handoff written off a run that is not
/// the score run (item 69: two numbers describing two different
/// simulations shared one file for a week), fails somewhere instead of
/// waiting for a steering pass to notice.
pub struct MapFloors {
    pub map: &'static str,
    pub ticks: i64,
    pub orders: i64,
    pub word: i64,
}

/// East Indies first — the lower pair leads and is the headline. Great
/// Sahara is the third scored map (DECISIONS 54 §3, item 1066), in the first
/// pair's lobby with the map moved; `diff::third` scores it.
pub const FLOORS: [MapFloors; 3] = [
    MapFloors {
        map: "EastIndies",
        ticks: 1851,
        orders: 1850,
        word: 1850,
    },
    MapFloors {
        map: "GreatLakes",
        ticks: 1772,
        orders: 1772,
        word: 1850,
    },
    MapFloors {
        map: "GreatSahara",
        ticks: 1850,
        orders: 1850,
        word: 1850,
    },
];

/// One style's map-generation port: the `docs/MAPGEN.md` §15 phases its
/// checks reach, of the chain's eight.
pub struct MapgenStyle {
    pub map: &'static str,
    pub ported: i64,
    pub phases: i64,
}

/// **Map generation's score** (item 3776, `docs/MAPGEN.md` §3, §15): the
/// kept files on which §3's packed start grid is the setup trace's part 5,
/// of the files that carry both; and per style, the §15 phases checked at
/// their own checkpoint. `rondata::mapgen`'s tests assert against these, and
/// the handoff's `Mapgen:` line states them
/// (`the_handoff_s_mapgen_is_the_pins`).
pub struct Mapgen {
    pub checksum: usize,
    pub checksum_of: usize,
    pub styles: &'static [MapgenStyle],
}

pub const MAPGEN: Mapgen = Mapgen {
    // 496 of 496 on 2026-11-03: the archive's traced files with a start
    // grid, 337 when item 3734 counted them on 2026-10-28.
    checksum: 496,
    checksum_of: 496,
    styles: &[
        MapgenStyle {
            map: "GreatSahara",
            // 1 → 2 by item 3798: the zero-draw passes, 7835..7854; 2 → 3 by
            // item 3803: `place_all`, draw for draw on 280 traces and at 7859;
            // 3 → 4 by item 3805: the groups' tail (7861..7870) and
            // `place_resources`, draw for draw on 280 traces through the last
            // draw before `compute_all_vals`, and at 7927 on 105 files; 4 → 5
            // by item 3807: `adjust_for_blocking` (7937) and `compute_all_vals`,
            // draw for draw on 280 traces through the last value draw, and at
            // 7937 and 7945 on 105 files; 5 → 6 by item 3809: `Terrain::init`
            // without heights — `Map::make`'s `sea_map` (part 4 at 734 on every
            // traced file), and no cell opening the half-land gate — at every
            // record from 734 to 5012 on 105 files; 6 → 7 by item 3811: the
            // rivers before the heights — `make_rivers`' sources and clears,
            // `SAHARA.xml`'s list empty, no draw — at every record from 5012 to
            // 5118 on 105 files; 7 → 8 by item 3812: the heights —
            // `generate_land`'s two fractals, `create_doobers`' oil terraform
            // and `adjust_for_mountains` — on every vertex of the 47 Great
            // Sahara start grids, through each file's own roster.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "GreatLakes",
            // 0 → 1 by item 3815: `MapGreatLakes::make_continents`, draw for
            // draw on 222 traces (the 5,568) and at 7807 on 185 files, one
            // generator run (2 nations, 60×60), first try. 1 → 2 by item
            // 3819: the zero-draw passes, seed, part 2 and part 5 at 7835,
            // 7843, 7846 and 7854 on all 185 files, first try — the first
            // diff of `fix_diag_land`, `make_coastlines` and the sea labels.
            // 2 → 3 by item 3822: `place_all` and its tail, draw for draw on
            // all 222 traces at 2 nations (1,016, then 2,843 through the
            // tail) and the team lobby's 3 (1,319, 3,247), and at 7859, 7861,
            // 7865 and 7870 on all 185 files — the sea-oil disc and
            // `change_coast_base`'s first run. 3 → 4 by item 3826:
            // `place_resources`, the 231 draws, draw for draw on all 222
            // traces, both lobbies (3,074 and 3,469 through it), and seed,
            // parts 2, 5 and 6 at 7877, 7880 and 7927 on all 185 files, first
            // try — the first run of the water arms (the `world` Fish over
            // six lakes, `find_avail_regions`' draw, the shore test). 4 → 5
            // by item 3830: `adjust_for_blocking` and `compute_all_vals`,
            // draw for draw on all 222 traces, both lobbies (2,920 value
            // draws at 2 nations, 2,908 at 3), and seed, parts 2, 5 and 6 at
            // 7937 and 7945 on all 185 files, first try with no sim change —
            // open water drawing nothing and the water count's two factors
            // held by mutants; the border edge, `SANDY`, the coast record
            // and the region-size factors have nothing to part here. 5 → 6
            // by item 3843: `Terrain::init`'s half-land on the 706 heights —
            // `_wcoord`'s body, `mark_halfwater`, `verify_land`,
            // `move_ocean_goody`'s goodies and oil, the relabel — then
            // `create_doobers`' rock clear and the beach, seed and parts 5, 6
            // and 10–13 at every record from 720 to 5012 on all 185 files
            // (1,295 records; 692 half-land cells listed). 720's part 5 was
            // the oil cells' `down_who` 0 → −1 (`Good::close`'s `clear_down`):
            // +1020 low, 7729 high in the Adler difference, both oil cells.
            // 6 → 7 by item 3845: the rivers — `make_riverlist` and
            // `astar_river` — draw for draw on all 222 traces, both lobbies
            // (173 river draws at 2 nations on 209, 62 at 3 on 13), and seed
            // and parts 2, 5, 6 and 10–13 at every record from 5012 to 5118
            // on all 185 files (925 records), first run: 59 path and 707
            // bank cells at 5076, the banks gone again at 5116. 7 → 8 by
            // item 3850: the troughs (`sim::mapgen::map_troughs`) and
            // `adjust_for_mountains`, seed and parts 2, 5, 6 and 10–13 at
            // 894 on all 185 files and every vertex of the 45 start grids,
            // first run; the slope arm inert (no 0x40 cell).
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "EastIndies",
            // 0 → 1 by item 3820: `MapEastIndies::make_continents`, draw for
            // draw on 418 traces (the 49,611 and the fuzz lobby's 55,533, no
            // restart on either) and at 7807 on 202 files, two generator runs
            // (2 nations, 60×60), first try. 1 → 2 by item 3825: the zero-draw
            // passes, seed, part 2 and part 5 at 7835, 7843, 7846 and 7854 on
            // all 202 files, first try — twelve islands, so the land record
            // search is held by a mutant Great Lakes' one land cannot part.
            // 2 → 3 by item 3828: `place_all` and its tail, draw for draw on
            // all 418 traces (2,119 and 3,395 draws) and seed, part 2 and
            // part 5 at 7859, 7861, 7865 and 7870 on all 202 files — with
            // `Map::check_player_forest`'s first port: the fuzz lobby's
            // island start holds under three forest cells, and its 3-cell
            // patch is 7861's part 5. 3 → 4 by item 3831: `place_resources`,
            // draw for draw on all 418 traces (3,484 and the fuzz lobby's
            // 3,315) and seed and parts 2, 5 and 6 at 7877, 7880 and 7927
            // on all 202 files, first try with no sim change — the first
            // map with Whales and `nonplayer` rows, twelve of thirteen
            // water and region mutants held. 4 → 5 by item 3840:
            // `adjust_for_blocking` and `compute_all_vals`, draw for draw on
            // all 418 traces through the last value draw (1,479 and the fuzz
            // lobby's 1,403) and seed and parts 2, 5 and 6 at 7937 and 7945
            // on all 202 files, first try with no sim change — open sea on
            // the border and a dozen islands: the border water edge, its
            // `bad` count and band, the coast record, the rough coast's
            // exemption and the size / 16 factor held by mutants Great
            // Lakes could not part (3830a). 5 → 6 by item 3844:
            // `Terrain::init` and its half-land, seed and parts 2, 5, 6
            // and 10–13 at every record from 734 to 5012 on all 202 files
            // (4,646 records), first try with no sim change — the gate open
            // round every island (1,921 and 1,932 cells), the 706 heights on
            // every vertex of 56 start dumps and `HALFLAND` cell-exact on
            // 202 (81,086 cells), and 3843's `sim::mapgen::halfland` from 720 on
            // (1,558 and 1,560 half-land entries). 6 → 7 by item 3846: the
            // rivers, seed and parts 2, 5, 6 and 10–13 at every record from
            // 5012 to 5118 on all 202 files (1,010 records), first try with
            // no sim change — `EASTINDIES.xml`'s `RIVERLIST` empty, so no
            // draw; 21 and 23 sources, their 0x2000 the only cell write.
            // 7 → 8 by item 3851: step 7's tail — the oil terraform,
            // `make_rivers`, the troughs (none: no river) and
            // `adjust_for_mountains` — seed and parts 2, 5, 6 and 10–13 at
            // 894 on all 205 files and every vertex of the 57 start grids
            // (3,310,617), first try with no sim change; no start dump
            // carries a 0x1000 or 0x40 cell, so the troughs and the slope
            // arm are inert.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "SouthwestMesa",
            // 0 → 1 by item 3869: `MapSouthwestMesa::make_continents`, Great
            // Sahara's listing at another address, draw for draw on run1493's
            // trace (four draws) and at 7807 on its one file (2 nations,
            // 60×60, seed 12345), first try. 1 → 2 by item 3872: the
            // zero-draw passes, shared code, seed 2355140353 held and parts
            // 2/5 at 7835, 7843, 7846 and 7854 on the one file, first try
            // (part 5 1267075849 → 2334202137 → 969480808; one land
            // region, no sea). 2 → 3 by item 3875: `place_all` with the
            // cliff chain (`position_cliff`, `verify_placement`, `add_cliff`,
            // `Data/Cliffs.xml`'s 124 templates), run1493's 1,645 draws
            // whole and 7859's seed 2248721384, part 2 292424319 and part 5
            // 1583465931 on the one file, first try (eleven cliffs, 292
            // cells 0x40). 3 → 4 by item 3878: the tail and the resources,
            // shared code on the first grid with cliffs — run1493's 916
            // draws from the tail to the first `compute_val` (864 and 52)
            // whole, and the seed and parts 2/5/6 at 7861, 7865, 7870, 7877,
            // 7880 and 7927 on the one file, first try (7927: 3871037036 /
            // 292424319 / 2072961574 / 724224914; 29 objects). 4 → 5 by
            // item 3882: the values, shared code over the first cliff cells
            // — run1493's 6,161 draws from `place_all` through the last
            // `compute_val` (3,600 value draws) whole, and the seed and parts
            // 2/5/6 at 7937 (3871037036 / 292424319 / 253482500 / 644716173)
            // and 7945 (718896060 / 292424319 / 3822669751 / 644716173) on
            // the one file, first try. 5 → 6 by item 3885: `Terrain::init`
            // without heights, Great Sahara's port unchanged on the first
            // all-land grid with cliffs — no cell gated, no 0x20, no wet,
            // relabelled or beach cell — and run1493's 23 records from 734
            // to 5012 on the one file, first try: part 4 1205406169 →
            // 519308765 at 734 (`SEA_MAP` 0), then seed and parts 2/5/6/10–13
            // unmoved to 5012 (718896060 / 292424319 / 3822669751 /
            // 644716173 / 262145 ×4). 6 → 7 by item 3888: the rivers,
            // Great Sahara's height-free phase (`SOUTHWESTMESA.xml`'s
            // `RIVERLIST` empty, no draw) on the 5012 grid — 40 sources,
            // none with a cliff cell in its eight — and seed and parts
            // 2/5/6/10–13 at run1493's five records 5012..5118, first try
            // with no sim change: part 5 3822669751 → 2939507895 at 5014
            // and 5076, back to 3822669751 at 5116 and 5118. 7 → 8 by item
            // 3890: `Cliffs::init` (`sim::mapgen::cliffs`) after the heights —
            // `place_cliff`'s offsets off the templates' red byte, all 4,672
            // cliff-cell tiles handed to the slope test and 1,827 passed, 39
            // cells 0x40 cleared, one oil and three goods moved, 1,435 tiles
            // 0x8000 — and at 894 part 5 3822669751 → 2024178071 and part 6
            // 644716173 → 680126530 on the one file (seed and parts 2,
            // 10–13 held), with all 58,081 start-dump vertices.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "OldWorld",
            // 0 → 8 by item 3944 (MAPGEN §25), on run1527's one file (2
            // nations, 60×60, seed 12345, `jungle` drawn from
            // `default.xml`): the mask is Great Sahara's listing at
            // 0x69c0e0, and the shared passes hold 7807..5012 first try
            // (5,552 draws `place_all` through the values). Two arms were
            // built: `make_riverlist`'s nearest start reads
            // `start_x`/`start_y`, not the footprint — 5076 parted on it
            // (seed 3320652424 against 422556960, 1,758 river draws against
            // 2,070) — and the troughs move a good under the types'
            // footprints, (44, 20) → (43, 18). Then 5076..5118 and 894
            // (seed 422556960, part 5 1499455944, part 6 1423377562) agree.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "EastMeetsWest",
            // The held-out style (item 3941, DECISIONS 54, 61): ported from
            // the reading (`004dbbab7`, pushed before run1524 was launched)
            // and scored on run1524's first comparison, never debugged
            // against (`docs/MAPGEN.md` §24). 8 of 8 phases on the first
            // comparison: the mask's 6,788 draws and every checkpoint from
            // 7807 to 894; phases 3–8 by seed and parts, no stream check.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "AmazonBasin",
            // 0 → 8 by item 3945 (MAPGEN §26), on run1528's one file (2
            // nations, 60×60, seed 12345, `tropical` drawn from
            // `AMAZON.xml`'s own three `TILECHANCE`s): the mask is Great
            // Sahara's listing at 0x69be00, and every phase holds on the
            // first run with no `sim` change — 21,411 draws `place_all`
            // through the values, 8,290 river draws (78 sources), and at
            // 894 the troughs move four oils and six goods (one good walked
            // four times, (41, 36) → (40, 28)).
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "Himalayas",
            // 0 → 8 by item 3946 (MAPGEN §27), on run1529 and the AI
            // track's run348, run464 and run465 (one lobby: 2 nations,
            // 60×60, seed 12345, `Snowy` drawn from `HIMALAYAS.xml`'s own
            // `TILESET`): the mask is Great Sahara's listing at 0x69bc90,
            // and every checkpoint 7807..894 agrees on the first walk with
            // no `sim` change — 90,970 draws `place_all` through the
            // values, an empty `RIVERLIST` (no river, no trough), and at
            // 894 seed and parts as the file's. No fix was taken.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "AfricanWateringHole",
            // 0 → 8 by item 3947 (MAPGEN §28), on run1530's one file (2
            // nations, 60×60, seed 12345, `african_savannah`, `AFRICA.xml`'s
            // one `TILECHANCE`, no draw): the mask is its own
            // (`sim::mapgen::map_watering_hole`, 0x69b650: a lake of 180 cells
            // grown and inverted, Great Sahara's ring about it), 7807 and
            // its 91-draw stream (one generation) whole on the first run;
            // 6,044 draws `place_all` through the values; the lake opens
            // Great Lakes' half-land path (734..706, 720 at
            // `check_and_set_halfland`'s return); no river and no trough;
            // the start dump's 58,081 vertices once `mesh_pixels` reads the
            // texel's red (h4's 15 parted on blue).
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "AustralianOutback",
            // 0 → 8 by item 3949 (MAPGEN §30), on run1532's one file (2
            // nations, 60×60, seed 12345, `autumn` drawn from
            // `OUTBACK.xml`'s four `TILECHANCE`s): the mask is its own
            // (`sim::mapgen::map_outback`, 0x69a650: an island grown from the two
            // ring spots and the middle until both join record 9, then
            // grown to `size·5/9`), 7807 and its 17,262-draw stream (one
            // generation, 10,116 of them `grow_valid`'s edges) whole on the
            // first walk, once the growers keep flag bit 1 and the
            // adjacency masks; 4,678 draws `place_all` through the values;
            // the sea opens the half-land path (720 agrees); 21 sources and
            // no river draw on either side; at 894 and the start dump's
            // 58,081 vertices as the file's.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "Mediterranean",
            // 0 → 8 by item 3948 (MAPGEN §29), on run1531's one file (2
            // nations, 60×60, seed 12345, `jungle` drawn from `default.xml`):
            // the mask is its own body at 0x69add0, ported
            // (`sim::mapgen::map_mediterranean`), and every phase holds on the port's
            // first walk — 9,926 mask draws, 6,229 `place_all` through the
            // values, East Indies' half-land order on `SEA_MAP` 1 (720's
            // lists as the file's), no river, and at 894 part 5 1780631313.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "NewWorld",
            // 0 → 8 by item 3950 (MAPGEN §31), on run1533's one file (2
            // nations, 66×66, seed 12345, `early_autumn` drawn from
            // `NEWWORLD.xml`'s own `TILESET`): the mask is its own
            // (`sim::mapgen::map_new_world`, 0x6984d0: an island a player on a
            // ring of radius 28, a centre continent of 2,570 cells, no
            // inversion), 7807 and its 102,324-draw stream (one generation)
            // whole on the first walk; every later checkpoint 7835..894
            // agrees with no shared-phase change, and no trough reaches a
            // good.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "SeaPower",
            // 0 → 8 by item 3952 (MAPGEN §33), on run1535's one file (2
            // nations, 60×60, seed 12345, `dirty` drawn from `SEAPOWER.xml`'s
            // five `TILECHANCE`s): the mask is its own body at 0x696080,
            // ported (`sim::mapgen::map_sea_power`: an island a player on a ring,
            // East Meets West's guarded `check_player_land`, `EDGES_ONLY`,
            // `eliminate_edge_canals`), 7807 at seed 119778082 and its 6,363
            // draws whole on the first walk; 5,183 draws `place_all` through
            // the values; 720's half-land lists as the file's; 20 sources and
            // no river draw; 894 at seed 2387569999; and the start dump's
            // 58,081 vertices once the harness installs the goods before the
            // roster (four corners of player 1's type-418 box had taken the
            // border blend over the Wine `terraform_for_building` holds back).
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "NileDelta",
            // 0 → 8 by item 3953 (MAPGEN §34), on run1536's one file (2
            // nations, seed 12345, `gs_desert`): the mask is its own
            // (`sim::mapgen::map_nile_delta`, 0x695bf0: a continent a player on a
            // ring of radius 22, grown in four passes to 1,350 cells, the
            // edge canals widened, no inversion), 7807 and its stream (one
            // generation) whole on the first walk; every later checkpoint
            // 7835..894 agrees with no shared-phase change. No river (an
            // empty `RIVERLIST`), so no trough and no good moved.
            ported: 8,
            phases: 8,
        },
        MapgenStyle {
            map: "ColonialPowers",
            // 0 → 8 by item 3951 (MAPGEN §32), on run1534's one file (2
            // nations, 60×60, seed 12345, `dirty` drawn from
            // `COLONIALPOWERS.xml`'s four `TILECHANCE`s): the mask is its
            // own (`sim::mapgen::map_colonial`, 0x697dd0: two continents of
            // `size/3` grown half a turn apart on the ring `3·(m/2)/4`, the
            // second with `avoid_center` at `7r/9`, then
            // `check_player_land` and `eliminate_pools(EDGES_ONLY)`), 7807
            // and its stream (one generation) whole on the first walk; every
            // shared phase agreed with no fix; no river on either side.
            ported: 8,
            phases: 8,
        },
    ],
};

/// **The structure track's six counts** (`docs/STRUCTURE.md` §2, item
/// 4008), as `tools/shape.py --exact` measures them on the tree, in the
/// queue's order: `flat · test-tails · sweep-lines · names · fields ·
/// largest`. Each may only fall, and a structure landing that moves one
/// re-pins it here with its delta; the queue's `Structure:` line is
/// [`structure_line`] of these, which rounds the two line counts to
/// thousands so the line stays short while the pin stays exact.
///
/// At `4f5dde2aa`: `flat 203 · test-tails 64958 · sweep-lines 148079 ·
/// names 130 · fields 92 · largest 14222`. The inventory's reading
/// (`149.5k`, `14223`) counted one line more per newline-terminated file
/// (`split('\n')`); these are `wc -l`'s. Its `65k` counted the guards'
/// own tails (214 lines) as production; §2 says production files, and a
/// guard's test is not one.
///
/// Item 4009: `sweep-lines` 148079 → 17255 (−130824). The 1,305
/// standalone sweeps and their four partitions left `src/` for
/// `crates/sim/tests/sweep/` (−127,140 under `src/`), the three `.rs-E`
/// backups went, and 787 `obj with windows` sweeps' generated parsing and
/// asserts folded into `sweep::support::obj_rows` (the 102 of them under
/// `src/` −3,684 lines there; 29,171 net across both homes).
///
/// Item 4010: `test-tails` 64958 → 0 (−64,958): the 112 inline
/// `#[cfg(test)] mod … { … }` blocks of 100 production files became
/// `foo/<name>.rs` behind `#[cfg(test)] mod <name>;` at the same place,
/// every test name kept. `largest` 14222 → 13437 (−785): `orders.rs`'s
/// seven test modules left it, its production untouched.
///
/// Item 4011: `flat` 203 → 128 (−75): the first ten directories of
/// `docs/STRUCTURE.md` §3 — `core/`, `num/`, `world/`, `mapgen/`,
/// `territory/`, `vision/`, `units/`, `units/think/`, `movement/`,
/// `data/` — took 75 root files, each by `git mv`.
///
/// Item 4012: `flat` 128 → 7 (−121): the other fourteen — `orders/`,
/// `groups/`, `combat/`, `spells/`, `air/`, `cities/`, `economy/`,
/// `leaders/`, `tech/`, `ai/`, `ai/army/`, `ai/transport/`, `gaia/`
/// took 121 root files (`trace/` has none until `lib.rs` is split); the
/// seven left are `lib.rs` and its six test and guard modules.
/// `largest` 13437 → 13442 (+5), the one count that rose: `orders.rs`
/// became `orders/mod.rs` and must declare its five siblings, and the
/// module tree has no other place to say them; 4015's cut takes it down.
///
/// Item 4013: `names` 130 → 15 (−115): every id family defined once in
/// `sim::ids` (nations, spells, order kinds, army status, the walks'
/// enums, the terrain bits, the type ids, the scales) with the old homes
/// re-exporting, and every collision renamed per family (`LINE_`, `IS_`,
/// `ROLE_`, `UNIT_CAT_`, `FORM_CAT_`, and the members the inventory's rows
/// name); the fifteen left are the per-module draw sites, trace labels
/// and associated constants of `docs/STRUCTURE.md` §2's target.
/// `largest` 13442 → 13336 (−106): `orders/mod.rs` gave its `spell` and
/// `index` constants to `sim::ids` (rustfmt rewrapped five renamed lines).
/// `largest` 13336 → 5437 (−7,899), item 4015's cuts: `orders/mod.rs` six
/// ways (the largest piece `orders/jobs.rs`, 3,268), `combat/fight.rs` six
/// and `groups/group.rs` four, every chunk moved whole. The leader is now
/// `data/launch.rs`, a constant table (`BAYS` alone is 4,695 lines), then
/// `data/pivot.rs` (4,517, `RELEASES`) and `cities/city.rs` (4,113), the
/// one production file left above `docs/STRUCTURE.md` §2's 4,000.
///
/// Item 4016: `fields` 92 → 21 (−71), the `Sim` split. Five load-time
/// fields became `core::Tables` (`tuning`, `unit_types`, `build_types`,
/// `tech_tree`, `setup`); §3's sixth, `nation`, is rewritten when a city
/// is gained or lost and went to `cities/`'s state. Eighty-two more became
/// twelve per-directory states (`terrain`, `territory`, `roster`,
/// `movement`, `orders`, `combat`, `cities`, `economy`, `leaders`, `ai`,
/// `gaia`, `trace`). The object store (`world`, `units`, `buildings`),
/// `rng`, `frame`, `in_play`, `game_seed` and the one-field `tech`
/// stayed. Every read was rewritten by path, so no statement moved. The
/// per-player record was not built (§5 move 8, optional).
///
/// Item 4017: `sweep-lines` 17255 → 17286 (+31), a named rise. Deleting
/// `lib.rs`'s `pub use` shim rewrote every old flat path in the sweeps to
/// its full one (`crate::garrison_view` → `crate::groups::garrison_view`),
/// and rustfmt wrapped the lines that grew. No sweep changed what it
/// asserts.
///
/// The seventy-fifth pass's rulings (2026-11-09): `largest` 5437 → 4179
/// counts lines of code — the rows strictly inside an item-level
/// `const`/`static` array literal are left out (`data/launch.rs`'s `BAYS`
/// is one 4,695-line table; `shape.py --json` prints the rows as
/// `tables`), so the largest is `cities/city.rs`; and `flat` does not count
/// a `foo.rs` that is a sibling `foo/`'s module file (7, unmoved).
///
/// Item 4031: `largest` 4179 → 3721 (−458), §2's last target met.
/// `cities/city.rs` gave its walk views and their steps, from
/// `BuildStartView` on, to `cities/city_views.rs` (4179 → 3600). The file
/// behind it, `ai/army/mod.rs` at 4007, gave `find_besieged_city`'s view and
/// steps to `ai/army/besieged_view.rs` (4007 → 3721), which is now the
/// largest.
///
/// Item 4035: `largest` unmoved at 3721. Its +5 (`init_build` takes
/// `Building::z` at the push and after the building's own terraform) sits
/// in `cities/city.rs`, 3600 → 3605, which is not the largest.
///
/// Item 4032: the 29 `mod.rs` files became `foo.rs` beside `foo/`
/// (§5.11), which `flat` does not count as loose — but four were a
/// directory's only file (`command`, `ids`, `setup`, `trace`), so their
/// `foo.rs` stands alone and `flat` 7 → 11 (+4), a named rise under §2's
/// ≤ 12, re-pinned at the booking: the lane read 7 off the four emptied
/// directories its `git mv` left on disk, which `shape.py` now ignores;
/// `sweep-lines` held at 17286 once `tools/shape.py` read `sweep.rs`, the
/// directory's module file, as the sweep's (it read 17.1k before).
///
/// Item 4159's sixth residue: `largest` 3721 → 3709 (−12). Its muster fix
/// grew `ai/army.rs` 3721 → 3738; the booking moved `nearest_enemy_attacker`
/// and its domain-filtered form to `ai/army/muster.rs`, beside their new
/// caller (3738 → 3698), and `movement/collide.rs` at 3709 is now the largest.
#[cfg(test)]
// Item 4159r12: `largest` 3,709 -> 3,710 (+1), a named rise: the CEO's tile step needs one call at
// `set_new_location`'s crossing in `movement/collide.rs`; its check and comment moved to
// `economy/holdings.rs` (`Sim::ceo_tile_step`) at the booking, from the builder's +6.
// Item 4291: `sweep-lines` 17,286 -> 17,287 (+1), a named rise: `City::scouted` (`CityData +0x4c`)
// needs its `scouted: 0` in `sweep/city_get_empty_trade_routes.rs`'s city literal.
// Item 4415: `largest` 3,710 -> 3,709 (-1): `set_new_location`'s `param_4` costs `movement/collide.rs`
// five lines, and `probe_relocate` and the new `set_new_location_turning` moved to `groups/group/query.rs`.
// Item 4448: `largest` 3,709 -> 3,710 (+1), a named rise: `detect_unit_collision`'s guard arm
// calls `update_action` on the blocker, one line in `movement/collide.rs`'s `guard_targets_me`;
// its comment is on the trait's method in `movement/detect_collision_view.rs`.
// Item 4420: `sweep-lines` 17,287 -> 17,288 (+1), a named rise: `Turret::inc` (`GuyData +0x40`,
// `turret_inc`) needs its `inc: 0` in `sweep/guy_set_all_pivots.rs`'s turret literal.
// Item 4450: `largest` 3,709 -> 3,710 (+1), a named rise: `Build::activate`'s enhancer byte needs one
// call in `cities/city.rs`'s `activate`; its body is `economy/holdings.rs`' `activate_enhancer_byte`.
// Item 4455: `largest` 3,710 -> 3,711 (+1), a named rise: `build_masks & 0x2000`
// (`Building::no_builder`) needs its `no_builder: false` in `cities/city.rs`'s building literal.
// Item 4483: `largest` 3,710 -> 3,711 (+1), a named rise: `Wall::activate`'s AIRDEFENSE counter needs
// one call in `cities/city.rs`'s `activate`; its body is `economy/holdings.rs`' `activate_air_defense_counter`.
// Item 4533: `largest` 3,711 -> 3,710 (-1): `plunder_on_capture` moved whole to `cities/capture.rs`
// (`cities/city.rs` 3,729 -> 3,642), and item 4532 took `movement/collide.rs` 3,711 -> 3,701.
// Item 4541: `largest` 3,710 -> 3,702 (-8): `air.rs`' never-jammed `is_jammed` stub is gone for
// `combat/jam.rs`' `Sim::is_jammed`, and its two SEAM paragraphs say so in fewer lines.
// Item 4556: `largest` 3,702 -> 3,707 (+5), a named rise: `air.rs`' `walls_inc_time` carries
// `Wall::inc_time`'s site refresh (three lines) and says so (two); `cities/city.rs`' end-of-frame
// `refresh_site_hits` is gone.
// Item 4562: `largest` 3,707 -> 3,756 (+49), a named rise: `air.rs`' `computer_sortie` carries
// `Object::do_launch`'s forts' and wonders' loops (`64fa71`..`64fda4`), its SEAM gone.
// Item 4570: `sweep-lines` 17,288 -> 17,287 (-1): `City::has_citizen`, which nothing wrote, is gone
// with its literal in `sweep/city_get_empty_trade_routes.rs`.
// Item 4605: `fields` 21 -> 22 (+1), a named rise: `Sim.alerts`, the write-only alert stream the
// minimap's pings read (`observe/alerts.rs`); `largest` 3,756 -> 3,774 (+18), a named rise: `air.rs`'
// nuke launch and circle alerts (`do_missile_launch:74`, `Ammo::init:652`).
// Item 4740: `largest` 3,774 -> 3,760 (-14): `air.rs`' plane bank (`bank_plane`, `bank_plane_as`)
// moves whole to `air/bank.rs` beside its new turn sign, `close_air_target` (`local_20`).
// Item 4778: `largest` 3,760 -> 3,755 (-5): `cities/city.rs`' `start_me(0)` loop moves whole to
// `cities/place.rs`' `start_me_release`, beside `other_building_placed_at`.
// Item 4783: `largest` 3,755 -> 3,741 (-14): `cities/city.rs`' `korean_tower_discount` moves whole
// to `economy/pricing.rs`, beside the new `liberty_air_defense_discount` and `liberty_discount`.
// Item 4756: `largest` 3,741 -> 3,738 (-3): `cities/city.rs`' `Nation::fort_garrison_level`, which
// nothing wrote, is gone; `garrison_limit` reads `Roles::fort_garrison_preq`.
// Item 4837: `sweep-lines` 17,287 -> 17,310 (+23), a named rise: `sweep/group_target_opportunity.rs`
// replays first and skips a row whose hand-off (`Group::action_attack`) ordered a later visit's member.
// Item 4941: `largest` 3,738 -> 3,739 (+1), a named rise: `get_cost`'s British anti-air building arm
// needs its `british_aa_building` in `cities/city.rs`' `building_price` literal; its body is
// `economy/pricing.rs`' `british_aa_building_discount`.
// Item 5026: `largest` 3,739 -> 3,741 (+2), a named rise, the file now `ai/army.rs`:
// `Army::normalize`'s `prune` arm (the recount after `push_group`'s `Group::kill` keeps the list
// whole); its `army_normalize` wrapper moved to `groups/group/pool.rs` beside that recount.
// Item 5072: `largest` 3,741 -> 3,740 (-1), the file now `movement/collide.rs`: `ai/army.rs`'
// `close_army` and `army_init`'s takeover share `seat_closed_group`, in `groups/group/pool.rs`.
// Item 5123: `largest` 3,740 -> 3,739 (-1), `movement/collide.rs`: the collision scan's
// `chain_from` walks the whole chain, where `wreck_from` walked the death list after the units.
// Item 5133: `largest` 3,739 -> 3,736 (-3), `ai/army.rs`: `Army::add_unit`'s seated arm is
// `groups/group/pool.rs`' `army_join_record`, beside the `pool_army` it reads.
// Item 5259: `largest` 3,736 -> 3,738 (+2), a named rise, `ai/army.rs`: `Army::engagement`'s
// re-issue to a dead unit's slot, two doc lines (the story is `docs/RECGAME.md` §138).
// Item 5260: `largest` 3,738 -> 3,744 (+6), a named rise, `ai/army.rs`: `Army::normalize` runs
// `Group::normalize` on the record another seat keeps (`record_seat`'s arm); `army_members`, which
// `count` and the `use_*` walks read, sits in `groups/group/pool.rs` beside `army_counted`.
// Item 5328: `largest` 3,744 -> 3,750 (+6), a named rise, `ai/army.rs`: `Object::get_army`'s
// `army_of` takes `pool_army`'s linked army first, two doc lines (`docs/RECGAME.md` §176).
// Item 5315: `largest` 3,750 -> 3,749 (-1), `ai/army.rs`: `march_to_target`'s city bit is the
// type's `is_city`, its doc one line (`docs/RECGAME.md` §168).
// Item 5337: `largest` 3,749 -> 3,754 (+5), a named rise, `ai/army.rs`: `Army::add_unit`'s push
// clears the army byte `copy_group` now keeps, `add_group` writing its own (`docs/RECGAME.md` §180).
// Item 5431: `sweep-lines` 17,310 -> 17,311 (+1), a named rise: `sweep/groups_push_group.rs` answers
// `push_group_steps`' `num_after`, the member walk's `+0xc` re-read after `equals_group`'s prune.
// Item 5453: `largest` 3,754 -> 3,758 (+4), a named rise, `ai/army.rs`: `Army::process`'s merge
// walks the record at the army's index, its slot bit per step (`docs/RECGAME.md` §198).
// Item 5488: `sweep-lines` 17,311 -> 17,404 (+93), a named rise: `sweep/guy_move_trackless.rs`, a new
// sweep that needs the crate's own `process_movement_on` and `guy_record` (`docs/RECGAME.md` §212).
// Item 5549: `sweep-lines` 17,404 -> 17,471 (+67), a named rise: `sweep/leader_set_diplo.rs`, a new
// sweep that seats the crate's own leaders and reads their `endgame` (`docs/RECGAME.md` §218.1).
// Item 5559: `largest` 3,758 -> 3,757 (-1), a fall, `ai/army.rs`: `find_target_probe` calls
// `Group::stack` where it spelled the record out (`docs/RECGAME.md` §220).
// The pass of 2026-12-24, evening: `flat` 11 -> 12 (+1), a named rise: `sweep_guard.rs`, a guard that
// reads the sweeps' source, beside `docs_guard.rs` and `no_float.rs`; and `sweep-lines` 17,471 ->
// 17,685 (+214), a named rise: the port's function named in a comment beside each run of a sweep's
// own writes, 163 runs, and `UNREAD`'s 22 marked (`docs/DECISIONS.md` entry 214).
// Item 5623: `sweep-lines` 17,685 -> 17,778 (+93), a named rise: `sweep/leader_ally_mask.rs`, a new sweep that
// seats the crate's own leaders and reads their `ally_mask` (`docs/LEADERS.md` §10.2).
// Item 5646: `sweep-lines` 17,778 -> 17,797 (+19), a named rise: `sweep/city_get_empty_trade_routes.rs`
// compares the value, a city asked of itself too, and not only free or taken (`docs/RECGAME.md` §262).
// Item 5653: `sweep-lines` 17,797 -> 17,799 (+2), a named rise: the port's function named beside the mark
// each of `action_attack`'s two sweeps writes (`docs/GROUPS.md` §10.1).
// Item 5673: `sweep-lines` 17,799 -> 17,801 (+2), a named rise: the port's function named beside the
// strafe each of the same two sweeps writes, `UNREAD`'s two rows (`docs/RECGAME.md` §271).
// Item 5635: `sweep-lines` 17,801 -> 17,841 (+40), a named rise: the port's function, or the reason it
// has none, named beside the last 18 runs of `UNREAD` (`docs/RECGAME.md` §259).
pub const STRUCTURE: [(&str, u64); 6] = [
    ("flat", 12),
    ("test-tails", 0),
    ("sweep-lines", 17_841),
    ("names", 15),
    ("fields", 22),
    ("largest", 3_757),
];

/// **The queue's line as the seventy-fourth pass wrote it, before
/// `tools/shape.py` existed** — the inventory's reading, which
/// [`structure_line`] of [`STRUCTURE`] does not reproduce (`65k`, `149.5k`
/// and `14223` against `65k`, `148.1k` and `14222`). The handoff guard
/// accepts it in place of the measured line until the commander writes
/// the measured line into `docs/QUEUE.md` at the booking and sets this to
/// `None`; once `None`, only the measured line passes.
#[cfg(test)]
pub const STRUCTURE_LINE_BEFORE_SHAPE: Option<&str> = None;

/// The queue's `Structure:` line for `counts`, exactly as `tools/shape.py`
/// prints it: the counts in order, parted by a middle dot, `test-tails` and
/// `sweep-lines` in thousands to one decimal, half up, a whole thousand
/// without its `.0`.
#[cfg(test)]
pub fn structure_line(counts: &[(&str, u64)]) -> String {
    let parts: Vec<String> = counts
        .iter()
        .map(|(key, n)| {
            if matches!(*key, "test-tails" | "sweep-lines") {
                let tenths = (n + 50) / 100;
                if tenths % 10 == 0 {
                    format!("{key} {}k", tenths / 10)
                } else {
                    format!("{key} {}.{}k", tenths / 10, tenths % 10)
                }
            } else {
                format!("{key} {n}")
            }
        })
        .collect();
    format!("Structure: {}", parts.join(" \u{b7} "))
}

/// The queue's `Renderer:` line (the seventy-fifth pass, `docs/RENDERER.md`
/// §5.4): K of M from [`crate::free::tests::RENDER_K`]'s K and
/// [`crate::free::tests::RENDER_M`], the frames in register
/// ([`crate::free::tests::FRAMES_IN_REGISTER`]) and the pieces decoding
/// ([`crate::artdata::PIECES_DECODING`]), and since item 4166 the draw
/// list across the ages ([`crate::free::ages::AGES_RESOLVED`], `resolved X
/// of Y objects over L lobbies`, thousands grouped), parted by a middle
/// dot. The camera sweep's 240 of 240 is pinned only inside `render`'s
/// `tests/camera_sweep.rs`, a test binary this crate cannot reach, so it is
/// not on the line.
#[cfg(test)]
pub fn renderer_line() -> String {
    use crate::free::tests::{FRAMES_IN_REGISTER, RENDER_K, RENDER_M};
    let (frames, of_frames) = FRAMES_IN_REGISTER;
    let (pieces, of_pieces) = crate::artdata::PIECES_DECODING;
    let (resolved, objects, lobbies) = crate::free::ages::AGES_RESOLVED;
    let group = |n: usize| {
        let s = n.to_string();
        let mut out = String::new();
        for (i, c) in s.chars().enumerate() {
            if i > 0 && (s.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        out
    };
    format!(
        "Renderer: K {} of M {RENDER_M} \u{b7} frames {frames} of {of_frames} \u{b7} pieces {pieces} of {of_pieces} \
         \u{b7} resolved {} of {} objects over {lobbies} lobbies",
        RENDER_K,
        group(resolved),
        group(objects)
    )
}

/// The queue's `Clock:` line (item 4161, `docs/RENDERER.md` §3.11): the
/// ceilings of [`render::clock::CLOCK`] — the session they bound, then
/// seconds to frame zero, the 99th-percentile and the slowest frame in
/// milliseconds with the slowest named and its cause, and the sampled
/// peak resident set — parted by a middle dot. A time prints in tenths,
/// with no `.0`.
#[cfg(test)]
pub fn clock_line() -> String {
    let c = render::clock::CLOCK;
    let tenths = |thousandths: u32| {
        let t = (thousandths + 50) / 100;
        if t.is_multiple_of(10) {
            format!("{}", t / 10)
        } else {
            format!("{}.{}", t / 10, t % 10)
        }
    };
    format!(
        "Clock: ceilings on {}, {} frames off-screen from frame {} \u{b7} frame zero {} s \u{b7} \
         p99 {} ms \u{b7} slowest {} ms (frame {}, {}) \u{b7} peak {} MiB",
        c.game,
        c.frames,
        c.from_frame,
        tenths(c.frame_zero_ms),
        tenths(c.p99_frame_us),
        tenths(c.slowest_frame_us),
        c.slowest_at,
        c.slowest_cause,
        c.peak_rss_mib,
    )
}

/// The queue's `Start:` line (item 4033, `docs/START.md` §5): the lobbies
/// whose start block is built from their choices alone
/// ([`crate::diff::START_BUILT`]) of those on disk with a `[Start Game]`
/// dump ([`crate::diff::START_LOBBIES`]), and the lobby walked from its
/// built start ([`crate::diff::START_WALKED`], item 4057): `<map> walked
/// w<word> of <length>`.
#[cfg(test)]
pub fn start_line() -> String {
    let (map, word, length) = crate::diff::START_WALKED;
    let length = format!("{},{:03}", length / 1000, length % 1000);
    format!(
        "Start: {} of {} lobbies \u{b7} {map} walked w{word} of {length}",
        crate::diff::START_BUILT,
        crate::diff::START_LOBBIES,
    )
}

/// The queue's `Lobby:` line (item 4184, `docs/LOBBY.md` §5): the lobbies
/// on disk whose `GAMEINFO` block the lobby page's events reproduce field
/// for field ([`crate::lobby::LOBBY_PAGE`]) of those with a `[Start Game]`
/// dump ([`crate::diff::START_LOBBIES`]), and the lobbies whose start the
/// page's choices build whole, on frame 0 and after
/// [`crate::lobby::LOBBY_WALK`] frames ([`crate::lobby::LOBBY_STARTS`],
/// item 4215), and those the client starts and walks as far with its logs
/// directory empty ([`crate::lobby::LOBBY_FROM_INSTALL`], item 4780); and
/// the maps whose page start walks a whole game
/// ([`crate::lobby::LOBBY_WHOLE_GAMES`], item 4799).
#[cfg(test)]
pub fn lobby_line() -> String {
    format!(
        "Lobby: the page sets {} of {} lobbies \u{b7} starts {} of {}, walked {} frames \u{b7} \
         from the install alone {} of {} \u{b7} a whole game on {} of {} maps",
        crate::lobby::LOBBY_PAGE,
        crate::diff::START_LOBBIES,
        crate::lobby::LOBBY_STARTS,
        crate::diff::START_LOBBIES,
        crate::lobby::LOBBY_WALK,
        crate::lobby::LOBBY_FROM_INSTALL,
        crate::diff::START_LOBBIES,
        crate::lobby::LOBBY_WHOLE_GAMES,
        crate::lobby::WHOLE_GAME_STYLES.len(),
    )
}

/// The queue's `Hud:` line's clauses (item 4197, `docs/HUD.md` §5), each
/// `(its prefix, the clause)`: the clicked file minted from button presses
/// ([`crate::script::HUD_BUTTONS`]) and the panel's numbers against
/// run1568's dump ([`crate::script::HUD_PANEL`]); and the bar's values
/// against the level-9 `LEADERDATA` record ([`crate::script::HUD_BAR`],
/// item 4198). The line joins them on ` · `; the handoff test matches each
/// clause by its prefix, so a later item's clause is one more row here and
/// no new parser.
#[cfg(test)]
pub fn hud_clauses() -> Vec<(&'static str, String)> {
    let (b, bn) = crate::script::HUD_BUTTONS;
    let (p, pn) = crate::script::HUD_PANEL;
    let (r, rn) = crate::script::HUD_BAR;
    let (c, cn) = crate::script::HUD_CLOCK_PHOTOS;
    let (k, kn) = crate::script::HUD_CLOCK_PACKETS;
    let (w, wn) = crate::script::HUD_WOUNDED;
    let n = |v: usize| {
        let s = v.to_string();
        let mut out = String::new();
        for (k, c) in s.chars().enumerate() {
            if k > 0 && (s.len() - k).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        out
    };
    vec![
        (
            "buttons mint the clicked file",
            format!("buttons mint the clicked file byte for byte, {b} of {bn} keyed orders"),
        ),
        (
            "the panel equals",
            format!(
                "the panel equals run1568's dump, {} of {} values",
                n(p),
                n(pn)
            ),
        ),
        (
            "the bar equals",
            format!(
                "the bar equals the LEADERDATA record, {} of {} values",
                n(r),
                n(rn)
            ),
        ),
        (
            "the clock reads",
            format!(
                "the clock reads the photographs' time, {c} of {cn}, and Game::tick on {k} of {kn} packets"
            ),
        ),
        (
            "a wounded unit's panel equals",
            format!(
                "a wounded unit's panel equals run1571's dump, {} of {} values",
                n(w),
                n(wn)
            ),
        ),
    ]
}

/// The queue's `Hud:` line, its clauses joined (item 4197).
#[cfg(test)]
pub fn hud_line() -> String {
    let clauses: Vec<String> = hud_clauses().into_iter().map(|(_, c)| c).collect();
    format!("Hud: {}", clauses.join(" \u{b7} "))
}

/// The queue's `Checksum:` line (item 4060, `docs/CHECKSUM.md` §5): the
/// lines of the original's fifteen that the instrument reproduces from
/// its packet ([`crate::checksum::CHECKSUM_REPRODUCED`], on
/// [`crate::checksum::CHECKSUM_PACKET`]'s run and frame), and the twelve
/// state lines our simulation emits equal to the original's, with the
/// bytes of the twelve walks ours reproduces ([`crate::checksum::CHECKSUM_STATE`]).
#[cfg(test)]
pub fn checksum_line() -> String {
    let (lines, of_lines) = crate::checksum::CHECKSUM_REPRODUCED;
    let (run, frame, _) = crate::checksum::CHECKSUM_PACKET;
    let (state, of_state, bytes, of_bytes) = crate::checksum::CHECKSUM_STATE;
    let grouped = |n: u64| {
        let s = n.to_string();
        let mut out = String::new();
        for (i, c) in s.chars().enumerate() {
            if i > 0 && (s.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        out
    };
    // Step P (item 4188): the packets compared on their own game's frame
    // and the lines agreeing of those counted there.
    let (packets, agree, counted) = super::checksum_lines::packets::PACKETS_SCORE;
    let on_disk = super::checksum_lines::packets::PACKETS_ON_DISK;
    format!(
        "Checksum: instrument {lines} of {of_lines} lines ({run} f{frame}) \u{b7} state {state} of {of_state} lines, {} of {} bytes \u{b7} packets {packets} of {on_disk} \u{b7} lines {} of {}",
        grouped(bytes),
        grouped(of_bytes),
        grouped(agree as u64),
        grouped(counted as u64),
    )
}

/// One of the AI track's handoff lines read part by part: `<map> w<word>
/// of <length>`, the length with or without its comma. The one parser of
/// those lines — the floors guards read it against `AI_WORDS`, and the
/// correction audit's guard (`audit::every_whole_scoreboard_word_is_audited`)
/// reads it for the whole words. The closing suffix is
/// [`ai_line_closes`]', dropped here.
///
/// **A line may instead take the closed form** (the pass of 2026-11-14, R1
/// of `docs/audit/2026-11-14-docs-compaction.md`), which this parser does
/// not read: [`ai_line_whole`] recognises it, and every reader asks that
/// first.
#[cfg(test)]
pub(crate) fn ai_line_parts(line: &str, prefix: &str) -> Result<Vec<(String, i64, i64)>, String> {
    Ok(ai_line_closes(line, prefix)?
        .into_iter()
        .map(|(m, w, l, _)| (m, w, l))
        .collect())
}

/// One part of an AI track line: map, word, length and closing suffix.
#[cfg(test)]
pub(crate) type AiPart = (String, i64, i64, Option<usize>);

/// [`ai_line_parts`] with each part's closing suffix (Loop 3842): `<map>
/// w<word> of <length> <n> off`, `Some(n)` where the part carries one and
/// `None` where it does not. Every line is read the same way; which parts
/// owe a suffix is the rows' (`testkit::CLOSING_LINES`, `AI_CLOSINGS`), so
/// a suffix on any other line, or none on a closed melee's part, fails the
/// verdict rather than the parse.
#[cfg(test)]
pub(crate) fn ai_line_closes(line: &str, prefix: &str) -> Result<Vec<AiPart>, String> {
    let mut said = Vec::new();
    let body = line
        .strip_prefix(prefix)
        .and_then(|l| l.strip_prefix(':'))
        .ok_or_else(|| format!("not a `{prefix}:` line: {line:?}"))?;
    for part in body.split('\u{b7}') {
        let t: Vec<&str> = part.split_whitespace().collect();
        let word = t
            .get(1)
            .and_then(|w| w.strip_prefix('w'))
            .and_then(|w| w.parse::<i64>().ok())
            .ok_or_else(|| format!("unreadable part {part:?} on the `{prefix}:` line"))?;
        let length = (t.get(2) == Some(&"of"))
            .then(|| t.get(3))
            .flatten()
            .and_then(|n| n.replace(',', "").parse::<i64>().ok())
            .ok_or_else(|| {
                format!("part {part:?} on the `{prefix}:` line names no `of <length>`")
            })?;
        let close = (t.get(5) == Some(&"off"))
            .then(|| t.get(4).and_then(|n| n.parse::<usize>().ok()))
            .flatten();
        said.push((t[0].to_string(), word, length, close));
    }
    Ok(said)
}

/// One pinned row of an AI track line: map, word, length and closing pin.
#[cfg(test)]
pub(crate) type AiRow = (&'static str, i64, i64, Option<usize>);

/// The rows `prefix`'s handoff line is read against, in order:
/// `testkit::AI_WORDS` and, for `Long captures`, `testkit::LONG_CAPTURES`.
#[cfg(test)]
pub(crate) fn ai_line_rows(prefix: &str) -> Vec<AiRow> {
    use crate::diff::testkit::{AI_WORDS, LONG_CAPTURES};
    AI_WORDS
        .iter()
        .chain(LONG_CAPTURES)
        .filter(|w| w.line == prefix)
        .map(|w| (w.map, w.word, w.length, w.closing_off()))
        .collect()
}

/// The words that open the closed form of an AI track line.
#[cfg(test)]
pub(crate) const EVERY_WORD_WHOLE: &str = "every word whole";

/// **The closed form of an AI track line** (the pass of 2026-11-14, R1 of
/// `docs/audit/2026-11-14-docs-compaction.md`), as the `Golden:` line has
/// `every chapter closed`: `<prefix>: every word whole · <n>`, and
/// `<prefix>: every word whole · <n>, 0 off` on a line whose rows carry
/// their close. The rule, held by the floors guards' verdict: the form is
/// accepted only when `<n>` is the number of the line's pinned rows
/// ([`ai_line_rows`]), every one of them has word equal to length, and
/// `, 0 off` is said exactly when every row carries a close and each close
/// is 0 (and never when none carries one). Any other state is the per-row
/// form's error with "write the rows out" added, so the per-row form
/// returns by itself on a named regression. A line may be written either
/// way.
///
/// `None` where the line is not `prefix`'s or its body does not lead with
/// `every word whole` — the per-row form, read by [`ai_line_closes`] (a
/// part's second token is `w<word>`, never `word`, so the two cannot be
/// confused). `Some(Err)` where it leads so and the rest is not `· <n>`
/// with an optional `, <k> off`; `Some(Ok((n, k)))` is the line's claim,
/// which the verdict holds to the rows.
#[cfg(test)]
pub(crate) fn ai_line_whole(
    line: &str,
    prefix: &str,
) -> Option<Result<(usize, Option<usize>), String>> {
    let body = line.strip_prefix(prefix)?.strip_prefix(':')?.trim();
    let rest = body.strip_prefix(EVERY_WORD_WHOLE)?;
    let bad = || {
        format!(
            "the `{prefix}:` line's closed form reads `{prefix}: {EVERY_WORD_WHOLE} \u{b7} \
             <rows>` (`, 0 off` after it on a closing line): {line:?}"
        )
    };
    let Some(rest) = rest.trim_start().strip_prefix('\u{b7}').map(str::trim) else {
        return Some(Err(bad()));
    };
    let (count, close) = match rest.strip_suffix("off") {
        Some(r) => match r.trim_end().rsplit_once(',') {
            Some((n, k)) => (n, Some(k.trim())),
            None => return Some(Err(bad())),
        },
        None => (rest, None),
    };
    let n = count.trim().replace(',', "").parse::<usize>().ok();
    let k = close.map(|k| k.parse::<usize>().ok());
    Some(match (n, k) {
        (Some(n), None) => Ok((n, None)),
        (Some(n), Some(Some(k))) => Ok((n, Some(k))),
        _ => Err(bad()),
    })
}

/// `prefix`'s line in the closed form, where `rows` allow it: every row's
/// word its length, and every row's close 0 or none of them carrying one.
#[cfg(test)]
pub(crate) fn ai_line_closed_form(prefix: &str, rows: &[AiRow]) -> Option<String> {
    let whole = !rows.is_empty() && rows.iter().all(|(_, w, l, _)| w == l);
    let off = if rows.iter().all(|r| r.3 == Some(0)) {
        ", 0 off"
    } else if rows.iter().all(|r| r.3.is_none()) {
        ""
    } else {
        return None;
    };
    whole.then(|| format!("{prefix}: {EVERY_WORD_WHOLE} \u{b7} {}{off}", rows.len()))
}

/// The handoff's AI track lines, each read against [`ai_line_rows`].
#[cfg(test)]
pub(crate) const AI_LINES: &[&str] = &[
    "Long captures",
    "Second pair",
    "Third pair",
    "Coverage pair",
    "Successor pair",
    "Peace pair",
    "Late ages",
    "Battery word",
    "Melee",
    "Third map",
];

/// The queue text `q` with every line of [`AI_LINES`] whose rows are all
/// whole in the closed form — the handoff as a pass may write it, read by
/// the floors guards and the correction audit in its own tests.
#[cfg(test)]
pub(crate) fn closed_form_queue(q: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for l in q.lines() {
        let closed = AI_LINES.iter().find_map(|p| {
            l.starts_with(&format!("{p}:"))
                .then(|| ai_line_closed_form(p, &ai_line_rows(p)))
                .flatten()
        });
        out.push(closed.unwrap_or_else(|| l.to_string()));
    }
    out.join("\n") + "\n"
}

/// Whether `closed` ([`closed_form_queue`]'s) carries a line in the
/// closed form, or no line's rows are all whole so none could — the queue
/// may already be written in it.
#[cfg(test)]
pub(crate) fn closed_form_took(closed: &str) -> bool {
    let any_whole = AI_LINES
        .iter()
        .any(|p| ai_line_closed_form(p, &ai_line_rows(p)).is_some());
    !any_whole
        || closed.lines().any(|l| {
            AI_LINES
                .iter()
                .any(|p| matches!(ai_line_whole(l, p), Some(Ok(_))))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::diff::testkit::*;

    /// Two threads unmonitored; three or four under a cap of at most 20
    /// GiB (a lane's gate, three of which may run at once); six or eight
    /// under a cap of 21 to 40 (the booking gate's, which runs alone on a
    /// 128 GiB box — the thirty-fifth steer, DECISIONS 72; the suite at
    /// eight threads peaked at 14.2 GiB on 2026-10-15).
    fn permitted_test_width(threads: usize, cap: Option<&str>) -> bool {
        let gib = cap.and_then(|value| value.parse::<u32>().ok());
        (1..=2).contains(&threads)
            || (3..=4).contains(&threads) && gib.is_some_and(|g| (1..=20).contains(&g))
            || [6, 8].contains(&threads) && gib.is_some_and(|g| (21..=40).contains(&g))
    }

    #[test]
    fn wider_test_width_requires_a_bounded_monitor_contract() {
        for threads in [1, 2] {
            assert!(permitted_test_width(threads, None));
        }
        for threads in [3, 4] {
            for cap in [None, Some(""), Some("0"), Some("21"), Some("invalid")] {
                assert!(!permitted_test_width(threads, cap));
            }
            for cap in ["1", "20"] {
                assert!(permitted_test_width(threads, Some(cap)));
            }
        }
        for threads in [6, 8] {
            for cap in [None, Some(""), Some("20"), Some("41"), Some("invalid")] {
                assert!(!permitted_test_width(threads, cap));
            }
            for cap in ["21", "40"] {
                assert!(permitted_test_width(threads, Some(cap)));
            }
        }
        for threads in [0, 5, 7, 16, usize::MAX] {
            assert!(!permitted_test_width(threads, Some("20")));
            assert!(!permitted_test_width(threads, Some("40")));
        }
    }

    /// Unmonitored runs retain the conservative two-thread policy from
    /// DECISIONS 34. Three/four threads require memcap's child-only marker
    /// for a positive cap no greater than 20 GiB; the monitor owns that
    /// environment contract, not a cryptographic attestation. Measurements:
    /// docs/lab/2026-09-10-test-concurrency.md.
    #[test]
    fn the_gate_has_a_bounded_test_width() {
        if crate::testenv::install().is_none() {
            return;
        }
        let env = std::env::var("RUST_TEST_THREADS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok());
        let args: Vec<String> = std::env::args().collect();
        let flag = args.iter().enumerate().find_map(|(i, a)| {
            a.strip_prefix("--test-threads=")
                .map(str::to_string)
                .or_else(|| {
                    (a == "--test-threads")
                        .then(|| args.get(i + 1).cloned())
                        .flatten()
                })
                .and_then(|n| n.parse::<usize>().ok())
        });
        let threads = match (env, flag) {
            (_, Some(f)) => f,
            (Some(e), None) => e,
            (None, None) => panic!(
                "the diff suite is running unpinned: neither RUST_TEST_THREADS \
                 (.cargo/config.toml) nor --test-threads is set, and at this \
                 machine's default it reaches 33 GiB and is killed by memcap"
            ),
        };
        let cap = std::env::var("RON_TEST_MEMCAP_GIB").ok();
        assert!(
            permitted_test_width(threads, cap.as_deref()),
            "the diff suite is running at {threads} test threads; use at most two \
             directly, at most four under tools/memcap.sh with a cap <= 20 GiB, or \
             six or eight under a cap of 21..=40 GiB (the booking gate's, alone)"
        );
    }

    #[test]
    fn the_handoff_s_scoreboard_is_the_floors() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let line = q.lines().find(|l| l.starts_with("Scoreboard:")).expect(
            "docs/QUEUE.md has no `Scoreboard:` line in the handoff; write \
             `Scoreboard: <map> <ticks>/<orders> w<word> · <map> …`, one part \
             per row of rondata::diff::FLOORS, in order",
        );
        let mut stated = Vec::new();
        for part in line.trim_start_matches("Scoreboard:").split('·') {
            let t: Vec<&str> = part.split_whitespace().collect();
            let (ticks, orders) = t
                .get(1)
                .and_then(|p| p.split_once('/'))
                .unwrap_or_else(|| panic!("unreadable scoreboard part {part:?}"));
            let word = t
                .get(2)
                .and_then(|w| w.strip_prefix('w'))
                .unwrap_or_else(|| panic!("unreadable scoreboard part {part:?}"));
            stated.push((
                t[0].to_string(),
                ticks.parse::<i64>().expect("ticks"),
                orders.parse::<i64>().expect("orders"),
                word.parse::<i64>().expect("word"),
            ));
        }
        let pinned: Vec<_> = FLOORS
            .iter()
            .map(|f| (f.map.to_string(), f.ticks, f.orders, f.word))
            .collect();
        assert_eq!(
            stated, pinned,
            "the handoff's scoreboard is not the pinned floors: left is the \
             queue's line, right is rondata::diff::FLOORS"
        );

        // **And the line below it, which is the headline.** East Indies'
        // scored capture is closed, so the number a session is judged by
        // lives on the `Long captures:` line — and nothing checked it. Same
        // shape, one word a map, against the two long tests' own floors.
        // Since the pass of 2026-11-14 (R1) it is read as the other AI
        // track lines are, against `LONG_CAPTURES` — LONG_WORD_EAST_INDIES
        // and LONG_WORD_GREAT_LAKES, each of its trace's length — so it
        // may take the closed form too, and its length is read.
        the_handoff_carries("Long captures");
    }

    /// **The second pair's line is its pinned words** (DECISIONS 53 §2,
    /// item 971). The first pair closed at 24,000 on both maps and its
    /// `Long captures:` line stays as the closed floor; the AI track's word
    /// is now the second pair's — the same two games at the lobby's top
    /// difficulty — and the handoff carries it on a `Second pair:` line of
    /// the same shape, `<map> w<word> of <length>`, East Indies first. **The
    /// constants are the worker's to re-pin; the line is the commander's**
    /// (`tools/release_gate.py`'s `COMMANDERS_LINES` names this test).
    /// Made to fail first on the queue with no such line, and on a line
    /// whose word is not the pin ([`ai_line_verdict`]'s own test). **The
    /// length is read too** (the nineteenth pass): the rows are
    /// [`AI_WORDS`]', and a word of its game's length is a closed game.
    #[test]
    fn the_handoff_s_second_pair_is_the_pinned_words() {
        the_handoff_carries("Second pair");
    }

    #[test]
    fn the_handoff_s_third_pair_is_the_pinned_words() {
        the_handoff_carries("Third pair");
    }

    /// **The coverage pair's line is its pinned word** (DECISIONS 62 §3,
    /// parked 1498): the French pair closed at 17,379 on item 1519, and
    /// the coverage pair is the successor — one game, East Indies with
    /// the Persians at All Technologies — so the handoff carries its word
    /// on a `Coverage pair:` line of the same shape. Made to fail first on
    /// the line with its word moved by one. **Read against `AI_WORDS` since
    /// item 1511**, which gave the pair its row and window; before it, the
    /// pair's own pins.
    #[test]
    fn the_handoff_s_coverage_pair_is_the_pinned_word() {
        the_handoff_carries("Coverage pair");
    }

    /// **The successor pair's line is its pinned word** (item 1728).
    #[test]
    fn the_handoff_s_successor_pair_is_the_pinned_word() {
        the_handoff_carries("Successor pair");
    }

    /// **The peace pair's line is its pinned word** (item 2320).
    #[test]
    fn the_handoff_s_peace_pair_is_the_pinned_word() {
        the_handoff_carries("Peace pair");
    }

    /// **The melee's line is its pinned word** (item 3733, `docs/GOLDEN.md`
    /// §149): the first melee, a staged Gunpowder game on Great Sahara.
    /// **And its close** since Loop 3842: a closed melee's part reads
    /// `<map> w<word> of <length> <n> off`, the `<n>` its module's
    /// `*_MELEE_CLOSING_OFF` (`AI_CLOSINGS`), which its closing-state test
    /// pins — so a draw stream whole to the last frame beside a close that
    /// is not cannot read as the closed melees' line. Made to fail first on
    /// the line with no suffix, then with the third part's `1 off`.
    #[test]
    fn the_handoff_s_melee_is_the_pinned_word() {
        the_handoff_carries("Melee");
    }

    /// **Every closed row of a closing line has its close, and no other
    /// row has one** (Loop 3842): a fourth melee that closes without its
    /// `AI_CLOSINGS` pin, or a pin on a row whose line carries no close,
    /// fails here rather than reading as a line with no suffix.
    #[test]
    fn every_closing_line_row_has_its_close() {
        let mut wrong = Vec::new();
        for w in AI_WORDS {
            let owed = CLOSING_LINES.contains(&w.line) && w.endpoint.is_some();
            if owed != w.closing_off().is_some() {
                wrong.push((w.line, w.map, owed));
            }
        }
        for (m, _) in AI_CLOSINGS {
            if !AI_WORDS.iter().any(|w| w.map == *m) {
                wrong.push(("AI_CLOSINGS", m, false));
            }
        }
        assert!(
            wrong.is_empty(),
            "(line, map, owes a close) where AI_CLOSINGS disagrees with the \
             rows of CLOSING_LINES that carry an endpoint: {wrong:?}"
        );
    }

    /// **The map generator's line is its pins** (item 3776,
    /// `docs/MAPGEN.md` §15): `Mapgen: checksum <n> of <m> · <map> <k> of
    /// <p> phases`, one part per [`MAPGEN`] style, in order.
    #[test]
    fn the_handoff_s_mapgen_is_the_pins() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let line = q
            .lines()
            .find(|l| l.starts_with("Mapgen:"))
            .unwrap_or_else(|| {
                panic!(
                    "docs/QUEUE.md has no `Mapgen:` line in the handoff; write `{}`",
                    mapgen_line(&MAPGEN)
                )
            });
        if let Err(e) = mapgen_verdict(line, &MAPGEN) {
            panic!("{e}");
        }
    }

    /// The line [`MAPGEN`] says, the middle dot between parts.
    fn mapgen_line(m: &Mapgen) -> String {
        let mut parts = vec![format!("checksum {} of {}", m.checksum, m.checksum_of)];
        for s in m.styles {
            parts.push(format!("{} {} of {} phases", s.map, s.ported, s.phases));
        }
        format!("Mapgen: {}", parts.join(" \u{b7} "))
    }

    /// A `Mapgen:` line read part by part against the pins; numbers with or
    /// without their commas.
    fn mapgen_verdict(line: &str, m: &Mapgen) -> Result<(), String> {
        let body = line
            .strip_prefix("Mapgen:")
            .ok_or_else(|| format!("not a `Mapgen:` line: {line:?}"))?;
        let num = |t: Option<&&str>| t.and_then(|n| n.replace(',', "").parse::<i64>().ok());
        let mut said = Vec::new();
        for part in body.split('\u{b7}') {
            let t: Vec<&str> = part.split_whitespace().collect();
            let (Some(a), Some(b)) = (num(t.get(1)), num(t.get(3))) else {
                return Err(format!("unreadable part {part:?} on the `Mapgen:` line"));
            };
            if t.get(2) != Some(&"of") {
                return Err(format!("part {part:?} on the `Mapgen:` line names no `of`"));
            }
            said.push((t[0].to_string(), a, b));
        }
        let mut pinned = vec![(
            "checksum".to_string(),
            m.checksum as i64,
            m.checksum_of as i64,
        )];
        pinned.extend(
            m.styles
                .iter()
                .map(|s| (s.map.to_string(), s.ported, s.phases)),
        );
        if said == pinned {
            Ok(())
        } else {
            Err(format!(
                "the handoff's `Mapgen:` line is not the pins: the queue's line \
                 says {said:?}, `MAPGEN` says {pinned:?}"
            ))
        }
    }

    #[test]
    fn a_mapgen_line_is_read_against_its_pins() {
        let line = mapgen_line(&MAPGEN);
        assert_eq!(
            line,
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 8 of 8 phases \u{b7} GreatLakes 8 of 8 phases \u{b7} EastIndies 8 of 8 phases \u{b7} SouthwestMesa 8 of 8 phases \u{b7} OldWorld 8 of 8 phases \u{b7} EastMeetsWest 8 of 8 phases \u{b7} AmazonBasin 8 of 8 phases \u{b7} Himalayas 8 of 8 phases \u{b7} AfricanWateringHole 8 of 8 phases \u{b7} AustralianOutback 8 of 8 phases \u{b7} Mediterranean 8 of 8 phases \u{b7} NewWorld 8 of 8 phases \u{b7} SeaPower 8 of 8 phases \u{b7} NileDelta 8 of 8 phases \u{b7} ColonialPowers 8 of 8 phases"
        );
        assert_eq!(mapgen_verdict(&line, &MAPGEN), Ok(()));
        for wrong in [
            "Mapgen: checksum 495 of 496 \u{b7} GreatSahara 8 of 8 phases \u{b7} GreatLakes 8 of 8 phases \u{b7} EastIndies 8 of 8 phases \u{b7} SouthwestMesa 8 of 8 phases \u{b7} EastMeetsWest 8 of 8 phases",
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 7 of 8 phases \u{b7} GreatLakes 8 of 8 phases \u{b7} EastIndies 8 of 8 phases \u{b7} SouthwestMesa 8 of 8 phases \u{b7} EastMeetsWest 8 of 8 phases",
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 8 of 8 phases \u{b7} GreatLakes 7 of 8 phases \u{b7} EastIndies 8 of 8 phases \u{b7} SouthwestMesa 8 of 8 phases \u{b7} EastMeetsWest 8 of 8 phases",
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 8 of 8 phases \u{b7} GreatLakes 8 of 8 phases \u{b7} EastIndies 8 of 8 phases \u{b7} SouthwestMesa 7 of 8 phases",
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 8 of 8 phases \u{b7} GreatLakes 8 of 8 phases \u{b7} EastIndies 7 of 8 phases \u{b7} SouthwestMesa 5 of 8 phases",
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 8 of 8 phases \u{b7} GreatLakes 8 of 8 phases \u{b7} EastIndies 8 of 8 phases \u{b7} SouthwestMesa 6 of 8 phases",
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 8 of 8 phases \u{b7} GreatLakes 8 of 8 phases \u{b7} EastIndies 8 of 8 phases",
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 8 of 8 phases \u{b7} GreatLakes 2 of 8 phases",
            "Mapgen: checksum 496 of 496 \u{b7} GreatSahara 8 of 8 phases",
            "Mapgen: checksum 496 of 496",
            "Mapgen: checksum 496 496 \u{b7} GreatSahara 8 of 8 phases",
        ] {
            assert!(mapgen_verdict(wrong, &MAPGEN).is_err(), "{wrong:?} passed");
        }
    }

    /// **The battery word's line is its pinned word** (item 2904,
    /// DECISIONS 72): the battery's lowest lobby, promoted when every pair
    /// had closed.
    #[test]
    fn the_handoff_s_battery_word_is_the_pinned_word() {
        the_handoff_carries("Battery word");
    }

    /// **The late-age pairs' line is their pinned words** (item 3507,
    /// DECISIONS 90): one row per late-age pair, in `AI_WORDS`' order.
    #[test]
    fn the_handoff_s_late_ages_are_the_pinned_words() {
        the_handoff_carries("Late ages");
    }

    /// **The third map's line is its pinned word** (parked 1080, the
    /// nineteenth pass): item 1066 pinned `LONG_WORD_GREAT_SAHARA` and the
    /// commander wrote a `Third map:` line that no guard read. Made to
    /// fail first on the line with its word moved by one.
    #[test]
    fn the_handoff_s_third_map_is_the_pinned_word() {
        the_handoff_carries("Third map");
    }

    /// **The census line is the pinned share** (item 1467): the board's
    /// number for the sweep lane, `Census: simulation backed <B> of <N> ·
    /// port <P> · layout <B−P>`, read against `census::SIMULATION_BACKED`,
    /// `SIMULATION_PORT_BACKED` and `SIMULATION_FUNCTIONS`
    /// — the line a commander writes beside the words. Made to fail first
    /// on a handoff with no such line.
    #[test]
    fn the_handoff_s_census_is_the_pinned_share() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        // Loop 3093: the total first, as every reader of `<N> of <M>`
        // expects, then the split the sweep lane is judged on.
        let want = format!(
            "Census: simulation backed {} of {} \u{b7} port {} \u{b7} layout {}",
            crate::census::SIMULATION_BACKED,
            crate::census::SIMULATION_FUNCTIONS,
            crate::census::SIMULATION_PORT_BACKED,
            crate::census::SIMULATION_BACKED - crate::census::SIMULATION_PORT_BACKED
        );
        let line = q.lines().find(|l| l.starts_with("Census:"));
        assert_eq!(
            line.map(str::trim_end),
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries `{want}` (the census's simulation share, \
             `tools/census.py --layers`), beside the Scoreboard"
        );
    }

    /// **The blind line is the pinned list** (Loop 3416, the forty-eighth
    /// pass): the board's number for the coverage track, `Blind: never <N>
    /// · residue <R> · open <N−R>`, read against `blind::NEVER` and
    /// `blind::RESIDUE` — a reading tranche climbed 337 → 345 open with no
    /// line to say what it had proposed, and the ratification that moved it
    /// 345 → 300 moved a number no guard read. Made to fail first on a
    /// handoff with no such line.
    #[test]
    fn the_handoff_s_blind_list_is_the_pinned_count() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let never = crate::blind::NEVER.len();
        let residue = crate::blind::RESIDUE.len();
        let want = format!(
            "Blind: never {never} \u{b7} residue {residue} \u{b7} open {}",
            never - residue
        );
        let line = q.lines().find(|l| l.starts_with("Blind:"));
        assert_eq!(
            line.map(str::trim_end),
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries `{want}` (the blind list, `blind::NEVER` net of \
             `blind::RESIDUE`), beside the Census line"
        );
    }

    /// **The handoff's rubric line is the pinned scorecard** (the forty-ninth
    /// pass, Ramon's word: the rubric is the table a pass presents, not a
    /// number a pass runs for itself). `Rubric: mechanics <F> of <G> at 100 %
    /// · lockstep bytes <P> % · ages held <A> of 8 · unit types seen <U> of
    /// <T>`, read against `census::RUBRIC_*`, which the steering pass re-pins
    /// from `tools/rubric.py --record` (never a booking: Ramon, no minutes
    /// added to a landing). **Lockstep since the fifty-first pass** (Ramon,
    /// 2026-10-22: how close the port is to a 1:1 sim): the ages and the
    /// types are read from the dumps of games whose word stands at the
    /// game's length, `<P>` is the share of simulation bytes their traces
    /// entered, in tenths, and `<T>` is the skirmish types,
    /// `unitrules.xml`'s records less those no nation's `TRIBE_MASK` names.
    /// Made to fail first on a handoff with no such line, and again on the
    /// line without `lockstep bytes`.
    #[test]
    fn the_handoff_s_rubric_is_the_pinned_scorecard() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let tenths = crate::census::RUBRIC_LOCKSTEP_BYTES_TENTHS;
        // Loop 3727: the territory's three numbers lead the line; table
        // 1's mechanics summary stays in the table and the ledger.
        let want = format!(
            "Rubric: ported {} \u{b7} replaced by design {} \u{b7} open {} of {} \u{b7} lockstep bytes {}.{} % \
             \u{b7} ages held {} of 8 \u{b7} unit types seen {} of {}",
            crate::census::RUBRIC_TERRITORY_PORTED,
            crate::census::RUBRIC_TERRITORY_REPLACED,
            crate::census::RUBRIC_TERRITORY_OPEN,
            crate::census::SIMULATION_FUNCTIONS,
            tenths / 10,
            tenths % 10,
            crate::census::RUBRIC_AGES_HELD,
            crate::census::RUBRIC_UNIT_TYPES_SEEN,
            crate::census::RUBRIC_UNIT_TYPES - crate::census::RUBRIC_UNIT_TYPES_EXCLUDED
        );
        let line = q.lines().find(|l| l.starts_with("Rubric:"));
        assert_eq!(
            line.map(str::trim_end),
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries `{want}` (the rubric, `tools/rubric.py --record`'s row), \
             beside the Blind line"
        );
    }

    /// **The handoff's held-out line is the pinned battery** (the forty-eighth
    /// pass, Ramon's word: the median measured game length, not fidelity, once
    /// the games ran whole). `Held-out: <W> of <N> whole · shortest <S>`: a
    /// lobby is whole when its pinned count reaches its game's last frame, and
    /// the shortest is the shortest whole game — a sample of eight whole says
    /// less than sixteen would, and the line says how many. Made to fail first
    /// on a handoff with no such line.
    #[test]
    fn the_handoff_s_held_out_line_is_the_pinned_battery() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let whole: Vec<&crate::diff::battery::Lobby> = crate::diff::battery::BATTERY
            .iter()
            .filter(|l| l.count >= l.length)
            .collect();
        let shortest = whole.iter().map(|l| l.length).min().unwrap_or(0);
        let want = format!(
            "Held-out: {} of {} whole \u{b7} shortest {shortest}",
            whole.len(),
            crate::diff::battery::BATTERY.len()
        );
        let line = q.lines().find(|l| l.starts_with("Held-out:"));
        assert_eq!(
            line.map(str::trim_end),
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries `{want}` (the held-out battery, `BATTERY`'s pinned \
             counts against each game's length), beside the Blind line"
        );
    }

    /// **The handoff's structure line is the pinned shape** (item 4008,
    /// `docs/STRUCTURE.md` §2): the queue's `Structure:` line is
    /// [`structure_line`] of [`STRUCTURE`] — or, until the booking writes
    /// the measured line, the pass's own reading,
    /// [`STRUCTURE_LINE_BEFORE_SHAPE`]. A commander's line
    /// (`release_gate.py`'s `COMMANDERS_LINES`); the pin's other half,
    /// that [`STRUCTURE`] is the tree's, is a worker's and is
    /// [`the_pinned_shape_is_the_tree_s`]. Made to fail first on a handoff
    /// with no such line.
    #[test]
    fn the_handoff_s_structure_line_is_the_pinned_shape() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let q = std::fs::read_to_string(format!("{root}/docs/QUEUE.md")).expect("docs/QUEUE.md");
        let want = structure_line(&STRUCTURE);
        let line = q
            .lines()
            .find(|l| l.starts_with("Structure:"))
            .map(str::trim_end);
        assert!(
            line == Some(want.as_str()) || (line.is_some() && line == STRUCTURE_LINE_BEFORE_SHAPE),
            "docs/QUEUE.md's handoff carries `{want}` (`tools/shape.py`'s line, \
             `rondata::diff::floors::STRUCTURE`); it says {line:?}"
        );
        if let Some(before) = STRUCTURE_LINE_BEFORE_SHAPE {
            assert_ne!(
                before, want,
                "STRUCTURE_LINE_BEFORE_SHAPE is the measured line now; set it to None"
            );
        }
    }

    /// **The handoff's renderer line is the pinned counter** (the
    /// seventy-fifth pass, `docs/RENDERER.md` §5.4): the queue's
    /// `Renderer:` line is [`renderer_line`] of the renderer's pins. A
    /// commander's line (`release_gate.py`'s `COMMANDERS_LINES`): a worker
    /// re-pins K, the frames or the pieces and the commander writes the
    /// line at the booking. Made to fail first on a handoff with no such
    /// line.
    #[test]
    fn the_handoff_s_renderer_line_is_the_pinned_counter() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let q = std::fs::read_to_string(format!("{root}/docs/QUEUE.md")).expect("docs/QUEUE.md");
        let want = renderer_line();
        let line = q
            .lines()
            .find(|l| l.starts_with("Renderer:"))
            .map(str::trim_end);
        assert_eq!(
            line,
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries\n{want}\n(`rondata::diff::floors::renderer_line`: \
             `free::tests::RENDER_K`'s K, `RENDER_M`, `FRAMES_IN_REGISTER`, \
             `artdata::PIECES_DECODING`, `free::ages::AGES_RESOLVED`); it says {line:?}"
        );
    }

    /// **The handoff's clock line is the pinned ceilings** (item 4161,
    /// `docs/RENDERER.md` §3.11): the queue's `Clock:` line is
    /// [`clock_line`] of `render::clock::CLOCK`, which
    /// `crates/client/tests/clock.rs` plays a session under. A driver's
    /// line (`release_gate.py`'s `COMMANDERS_LINES`): the worker re-pins
    /// the ceilings and the driver writes the line at the merge. Made to
    /// fail first on the handoff before 4161's merge, which had none.
    #[test]
    fn the_handoff_s_clock_line_is_the_pinned_ceilings() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let q = std::fs::read_to_string(format!("{root}/docs/QUEUE.md")).expect("docs/QUEUE.md");
        let want = clock_line();
        let line = q
            .lines()
            .find(|l| l.starts_with("Clock:"))
            .map(str::trim_end);
        assert_eq!(
            line,
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries\n{want}\n(`rondata::diff::floors::clock_line`: \
             `render::clock::CLOCK`); it says {line:?}"
        );
    }

    #[test]
    fn the_clock_line_prints_its_times_in_tenths() {
        assert_eq!(
            clock_line(),
            "Clock: ceilings on GreatLakes lobby, 600 frames off-screen from frame 0 \u{b7} \
             frame zero 1.5 s \u{b7} p99 22 ms \u{b7} slowest 400 ms (frame 1, first sight) \
             \u{b7} peak 352 MiB"
        );
    }

    /// **The handoff's start line is the pinned counter** (item 4033,
    /// `docs/START.md` §5): the queue's `Start:` line is [`start_line`] of
    /// `START_BUILT` and `START_LOBBIES`. A commander's line
    /// (`release_gate.py`'s `COMMANDERS_LINES`): the worker re-pins the
    /// counter and the commander writes the line at the booking. Made to
    /// fail first on the handoff before 4033's booking, which had none.
    #[test]
    fn the_handoff_s_start_line_is_the_pinned_counter() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let q = std::fs::read_to_string(format!("{root}/docs/QUEUE.md")).expect("docs/QUEUE.md");
        let want = start_line();
        let line = q
            .lines()
            .find(|l| l.starts_with("Start:"))
            .map(str::trim_end);
        assert_eq!(
            line,
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries\n{want}\n(`rondata::diff::floors::start_line`: \
             `diff::START_BUILT`, `diff::START_LOBBIES`); it says {line:?}"
        );
    }

    /// **The handoff's lobby line is the pinned counter** (item 4184,
    /// `docs/LOBBY.md` §5): the queue's `Lobby:` line is [`lobby_line`] of
    /// `lobby::LOBBY_PAGE`, `lobby::LOBBY_STARTS` (item 4215) and
    /// `diff::START_LOBBIES`. A driver's line
    /// (`release_gate.py`'s `COMMANDERS_LINES`): the worker re-pins the
    /// counter and the driver writes the line at the merge. Made to fail
    /// first on the handoff before 4184's merge, which had none.
    #[test]
    fn the_handoff_s_lobby_line_is_the_pinned_counter() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let q = std::fs::read_to_string(format!("{root}/docs/QUEUE.md")).expect("docs/QUEUE.md");
        let want = lobby_line();
        let line = q
            .lines()
            .find(|l| l.starts_with("Lobby:"))
            .map(str::trim_end);
        assert_eq!(
            line,
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries\n{want}\n(`rondata::diff::floors::lobby_line`: \
             `lobby::LOBBY_PAGE`, `lobby::LOBBY_STARTS`, `diff::START_LOBBIES`); it says {line:?}"
        );
    }

    /// **The handoff's HUD line is the pinned counter** (item 4197,
    /// `docs/HUD.md` §5): the queue's `Hud:` line holds each of
    /// [`hud_clauses`], found by its prefix among the line's ` · ` clauses,
    /// so a clause another item adds is read by its own row. A driver's
    /// line (`release_gate.py`'s `COMMANDERS_LINES`): the worker re-pins
    /// the counters and the driver writes the line at the merge. Made to
    /// fail first on the handoff before 4197's merge, which had none.
    #[test]
    fn the_handoff_s_hud_line_is_the_pinned_counter() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let q = std::fs::read_to_string(format!("{root}/docs/QUEUE.md")).expect("docs/QUEUE.md");
        let line = q.lines().find_map(|l| l.trim_end().strip_prefix("Hud: "));
        let clauses: Vec<&str> = line.map_or_else(Vec::new, |l| l.split(" \u{b7} ").collect());
        for (prefix, want) in hud_clauses() {
            let found = clauses.iter().find(|c| c.starts_with(prefix)).copied();
            assert_eq!(
                found,
                Some(want.as_str()),
                "docs/QUEUE.md's handoff carries\n{}\n(`rondata::diff::floors::hud_clauses`: \
                 `script::HUD_BUTTONS`, `script::HUD_PANEL`); its `Hud:` line says {line:?}",
                hud_line()
            );
        }
    }

    /// **The handoff's checksum line is the pinned counter** (item 4060,
    /// `docs/CHECKSUM.md` §5): the queue's `Checksum:` line is
    /// [`checksum_line`] of `checksum::CHECKSUM_REPRODUCED`,
    /// `CHECKSUM_PACKET` and `CHECKSUM_STATE`. A driver's line
    /// (`release_gate.py`'s `COMMANDERS_LINES`): the worker re-pins the
    /// counters and the driver writes the line at the merge. Made to fail
    /// first on the handoff before 4060's merge, which had none.
    #[test]
    fn the_handoff_s_checksum_line_is_the_pinned_counter() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let q = std::fs::read_to_string(format!("{root}/docs/QUEUE.md")).expect("docs/QUEUE.md");
        let want = checksum_line();
        let line = q
            .lines()
            .find(|l| l.starts_with("Checksum:"))
            .map(str::trim_end);
        assert_eq!(
            line,
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries\n{want}\n(`rondata::diff::floors::checksum_line`: \
             `checksum::CHECKSUM_REPRODUCED`, `CHECKSUM_PACKET`, `CHECKSUM_STATE`); it says {line:?}"
        );
    }

    /// The numbers in `line` written without their thousands' commas: each
    /// run of four or more digits that is not part of a name (a digit run
    /// right after a letter — `run1562`, `f1090` — is a name's).
    fn ungrouped_numbers(line: &str) -> Vec<&str> {
        let b = line.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < b.len() {
            if !b[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let named = start > 0 && b[start - 1].is_ascii_alphabetic();
            if !named && i - start >= 4 {
                out.push(&line[start..i]);
            }
        }
        out
    }

    /// **The checksum line groups its numbers** — and carries at least one
    /// grouped (its bytes are past a thousand). No pinned value is written
    /// here, so a re-pin of `PACKETS_SCORE` or `CHECKSUM_STATE` cannot turn
    /// it red: a builder who re-pinned the score missed the literal this
    /// test used to carry, and a 20-minute gate went red on it alone.
    #[test]
    fn the_checksum_line_groups_its_bytes() {
        let line = checksum_line();
        assert!(ungrouped_numbers(&line).is_empty(), "{line}");
        assert!(
            line.as_bytes().windows(5).any(|w| w[0].is_ascii_digit()
                && w[1] == b','
                && w[2..].iter().all(u8::is_ascii_digit)),
            "no grouped number in {line}"
        );
    }

    /// The grouping check, seen to fail: an ungrouped line is caught, a
    /// name's digits are not.
    #[test]
    fn an_ungrouped_number_is_caught() {
        assert_eq!(
            ungrouped_numbers("state 3 of 9 lines, 425499 of 1058 bytes (run1562 f1090)"),
            ["425499", "1058"]
        );
        assert!(
            ungrouped_numbers("state 3 of 9 lines, 425,499 of 1,058 bytes (run1562 f1090)")
                .is_empty()
        );
    }

    /// **The pinned shape is the tree's** (item 4008): `tools/shape.py
    /// --json` measures [`STRUCTURE`] on the tree, so a move that changes
    /// a count re-pins it in the same landing, with its delta — the
    /// worker's half, never forgiven. Made to fail first on the pin as
    /// first written, which counted the guards' own test tails (`65172`
    /// against the tree's `65186`, once this item's tests were in them).
    #[test]
    fn the_pinned_shape_is_the_tree_s() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let out = std::process::Command::new("python3")
            .arg(format!("{root}/tools/shape.py"))
            .arg("--json")
            .output()
            .expect("python3 runs");
        assert!(
            out.status.success(),
            "tools/shape.py failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8_lossy(&out.stdout);
        let measured: Vec<(&str, u64)> = STRUCTURE
            .iter()
            .map(|(key, _)| {
                let at = text
                    .find(&format!("\"{key}\": "))
                    .unwrap_or_else(|| panic!("shape.py printed no {key}: {text}"));
                let rest = &text[at + key.len() + 4..];
                let end = rest
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(rest.len());
                (*key, rest[..end].parse().expect("a count"))
            })
            .collect();
        assert_eq!(
            measured,
            STRUCTURE.to_vec(),
            "the tree's shape (left, `tools/shape.py --exact`) is not the pin \
             (right, `rondata::diff::floors::STRUCTURE`): re-pin the count a \
             move changed, with its delta, and the queue's line is the \
             commander's to write"
        );
    }

    #[test]
    fn the_structure_line_rounds_as_shape_py_does() {
        let line = structure_line(&[
            ("flat", 12),
            ("test-tails", 65_172),
            ("sweep-lines", 65_000),
            ("names", 15),
            ("fields", 24),
            ("largest", 149),
        ]);
        assert_eq!(
            line,
            "Structure: flat 12 \u{b7} test-tails 65.2k \u{b7} sweep-lines 65k \u{b7} names 15 \u{b7} fields 24 \u{b7} largest 149"
        );
        assert_eq!(
            structure_line(&[("test-tails", 149_950), ("sweep-lines", 49)]),
            "Structure: test-tails 150k \u{b7} sweep-lines 0k"
        );
    }

    fn the_handoff_carries(prefix: &str) {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        if let Err(e) = handoff_line_verdict(&q, prefix, &ai_line_rows(prefix)) {
            panic!("{e}");
        }
    }

    /// `prefix`'s line of the queue text `q` against `rows`.
    fn handoff_line_verdict(
        q: &str,
        prefix: &str,
        rows: &[(&str, i64, i64, Option<usize>)],
    ) -> Result<(), String> {
        let head = format!("{prefix}:");
        let line = q.lines().find(|l| l.starts_with(&head)).ok_or_else(|| {
            format!(
                "docs/QUEUE.md has no `{head}` line in the handoff; write \
                 `{head} <map> w<word> of <length>`, one part per row of \
                 `AI_WORDS` on that line, in order, parted by a middle dot \
                 (and ` <n> off` after a closed row's length on a closing line), \
                 or `{head} {EVERY_WORD_WHOLE} \u{b7} <rows>` (`, 0 off` after it \
                 on a closing line) where every row is whole"
            )
        })?;
        ai_line_verdict(line, prefix, rows)
    }

    /// One of the AI track's lines read part by part against its rows:
    /// `<map> w<word> of <length>`, the length with or without its comma,
    /// and ` <n> off` after it where the row carries its close — or, in the
    /// closed form ([`ai_line_whole`], whose doc states the rule), every
    /// row whole.
    fn ai_line_verdict(
        line: &str,
        prefix: &str,
        rows: &[(&str, i64, i64, Option<usize>)],
    ) -> Result<(), String> {
        if let Some(whole) = ai_line_whole(line, prefix) {
            let (n, close) = whole?;
            return ai_line_whole_verdict(prefix, n, close, rows);
        }
        let said = ai_line_closes(line, prefix)?;
        let pinned: Vec<AiPart> = rows
            .iter()
            .map(|(m, w, l, c)| (m.to_string(), *w, *l, *c))
            .collect();
        if said == pinned {
            Ok(())
        } else {
            Err(format!(
                "the handoff's `{prefix}:` line is not the pins: the queue's \
                 line says {said:?}, `AI_WORDS` and `AI_CLOSINGS` say {pinned:?} \
                 (map, word, length, closing records off)"
            ))
        }
    }

    /// The closed form's claim — `n` rows, every one whole, and `close`
    /// the line's `, <k> off` — against the pinned rows.
    fn ai_line_whole_verdict(
        prefix: &str,
        n: usize,
        close: Option<usize>,
        rows: &[(&str, i64, i64, Option<usize>)],
    ) -> Result<(), String> {
        let mut wrong = Vec::new();
        if rows.is_empty() {
            wrong.push("no row is pinned on it".to_string());
        }
        if n != rows.len() {
            wrong.push(format!("it counts {n} rows and {} are pinned", rows.len()));
        }
        let short: Vec<_> = rows.iter().filter(|(_, w, l, _)| w != l).collect();
        if !short.is_empty() {
            wrong.push(format!("rows not whole (map, word, length): {short:?}"));
        }
        if close.is_some_and(|k| k != 0) {
            wrong.push("its close is not 0".to_string());
        }
        let off: Vec<_> = rows
            .iter()
            .filter(|r| r.3 != close.map(|_| 0))
            .map(|(m, _, _, c)| (m, c))
            .collect();
        if !off.is_empty() {
            wrong.push(format!(
                "it says {}, and these rows' closes disagree (map, close): {off:?}",
                if close.is_some() {
                    "`, 0 off`"
                } else {
                    "no close"
                }
            ));
        }
        if wrong.is_empty() {
            return Ok(());
        }
        let group = |v: i64| {
            let s = v.to_string();
            let mut out = String::new();
            for (i, ch) in s.chars().enumerate() {
                if i > 0 && (s.len() - i).is_multiple_of(3) {
                    out.push(',');
                }
                out.push(ch);
            }
            out
        };
        let parts: Vec<String> = rows
            .iter()
            .map(|(m, w, l, c)| {
                let off = c.map(|k| format!(" {k} off")).unwrap_or_default();
                format!("{m} w{w} of {}{off}", group(*l))
            })
            .collect();
        Err(format!(
            "the handoff's `{prefix}:` line says `{EVERY_WORD_WHOLE}` and the pins are not: \
             {}; write the rows out: `{prefix}: {}`",
            wrong.join("; "),
            parts.join(" \u{b7} ")
        ))
    }

    #[test]
    fn an_ai_line_is_read_against_its_rows() {
        let rows = [
            ("EastIndies", 612, 18_140, None),
            ("GreatLakes", 700, 5_930, None),
        ];
        let ok = "Second pair: EastIndies w612 of 18,140 \u{b7} GreatLakes w700 of 5,930";
        assert_eq!(ai_line_verdict(ok, "Second pair", &rows), Ok(()));
        let stale = [
            ("EastIndies", 613, 18_140, None),
            ("GreatLakes", 700, 5_930, None),
        ];
        assert!(
            ai_line_verdict(ok, "Second pair", &stale).is_err(),
            "a stale East Indies word"
        );
        let stale = [
            ("EastIndies", 612, 18_140, None),
            ("GreatLakes", 699, 5_930, None),
        ];
        assert!(
            ai_line_verdict(ok, "Second pair", &stale).is_err(),
            "a stale Great Lakes word"
        );
        // The length: entry 53 wrote 24,000 for a game that ends on 5,930.
        let long = "Second pair: EastIndies w612 of 18,140 \u{b7} GreatLakes w700 of 24,000";
        assert!(
            ai_line_verdict(long, "Second pair", &rows).is_err(),
            "a length that is not the game's"
        );
        let bare = "Second pair: EastIndies w612 \u{b7} GreatLakes w700";
        assert!(
            ai_line_verdict(bare, "Second pair", &rows).is_err(),
            "no length"
        );
        let swapped = "Second pair: GreatLakes w700 of 5,930 \u{b7} EastIndies w612 of 18,140";
        assert!(
            ai_line_verdict(swapped, "Second pair", &rows).is_err(),
            "East Indies first"
        );
        assert!(ai_line_verdict("Second pair: none pinned", "Second pair", &rows).is_err());
        let third = "Third map: GreatSahara w8 of 24,000";
        assert_eq!(
            ai_line_verdict(third, "Third map", &[("GreatSahara", 8, 24_000, None)]),
            Ok(())
        );
        assert!(ai_line_verdict(third, "Third map", &[("GreatSahara", 9, 24_000, None)]).is_err());
        // A closing line (Loop 3842): the close is the row's, and a part
        // that drops it, or says another, is not the pins.
        let closes = [
            ("GreatSaharaGunpowderMelee", 2600, 2_600, Some(0)),
            ("GreatSaharaInformationMelee", 2600, 2_600, Some(0)),
        ];
        let ok = "Melee: GreatSaharaGunpowderMelee w2600 of 2,600 0 off \u{b7} \
                  GreatSaharaInformationMelee w2600 of 2,600 0 off";
        assert_eq!(ai_line_verdict(ok, "Melee", &closes), Ok(()));
        let comma = "Melee: GreatSaharaGunpowderMelee w2600 of 2,600, 0 off \u{b7} \
                     GreatSaharaInformationMelee w2600 of 2,600, 0 off";
        assert_eq!(ai_line_verdict(comma, "Melee", &closes), Ok(()));
        let open = "Melee: GreatSaharaGunpowderMelee w2600 of 2,600 0 off \u{b7} \
                    GreatSaharaInformationMelee w2600 of 2,600 1 off";
        assert!(
            ai_line_verdict(open, "Melee", &closes).is_err(),
            "a close the pin does not say"
        );
        let bare = "Melee: GreatSaharaGunpowderMelee w2600 of 2,600 0 off \u{b7} \
                    GreatSaharaInformationMelee w2600 of 2,600";
        assert!(
            ai_line_verdict(bare, "Melee", &closes).is_err(),
            "a closed melee's part with no close"
        );
        let stray = "Third map: GreatSahara w8 of 24,000 0 off";
        assert!(
            ai_line_verdict(stray, "Third map", &[("GreatSahara", 8, 24_000, None)]).is_err(),
            "a close on a line whose rows carry none"
        );
        assert_eq!(
            ai_line_parts(ok, "Melee").map(|p| p.len()),
            Ok(2),
            "the three-part reading drops the close"
        );
    }

    /// **The closed form is every pinned row whole** (the pass of
    /// 2026-11-14, R1): `<prefix>: every word whole · <n>`, and `, 0 off`
    /// after it exactly where the rows carry their close. Any other row
    /// state is refused and asks for the rows written out.
    #[test]
    fn the_closed_form_is_every_row_whole() {
        let pair = [
            ("EastIndies", 18_140, 18_140, None),
            ("GreatLakes", 5_930, 5_930, None),
        ];
        let line = "Second pair: every word whole \u{b7} 2";
        assert_eq!(ai_line_verdict(line, "Second pair", &pair), Ok(()));
        assert_eq!(
            ai_line_closed_form("Second pair", &pair).as_deref(),
            Some(line)
        );
        // The count is the number of rows.
        for wrong in [
            "Second pair: every word whole \u{b7} 1",
            "Second pair: every word whole \u{b7} 3",
            "Second pair: every word whole",
            "Second pair: every word whole \u{b7}",
            "Second pair: every word whole \u{b7} two",
        ] {
            assert!(
                ai_line_verdict(wrong, "Second pair", &pair).is_err(),
                "{wrong:?} passed"
            );
        }
        // One row a frame short of its length.
        let short = [
            ("EastIndies", 18_140, 18_140, None),
            ("GreatLakes", 5_929, 5_930, None),
        ];
        let e = ai_line_verdict(line, "Second pair", &short).unwrap_err();
        assert!(e.contains("write the rows out"), "{e}");
        assert!(e.contains("GreatLakes w5929 of 5,930"), "{e}");
        assert_eq!(ai_line_closed_form("Second pair", &short), None);
        // No rows pinned on the line: nothing is whole.
        assert!(
            ai_line_verdict("Second pair: every word whole \u{b7} 0", "Second pair", &[]).is_err()
        );
        // A closing line: `, 0 off` where every row's close is 0.
        let melee = [
            ("GreatSaharaGunpowderMelee", 2_600, 2_600, Some(0)),
            ("GreatSaharaInformationMelee", 2_600, 2_600, Some(0)),
        ];
        let closed = "Melee: every word whole \u{b7} 2, 0 off";
        assert_eq!(ai_line_verdict(closed, "Melee", &melee), Ok(()));
        assert_eq!(
            ai_line_closed_form("Melee", &melee).as_deref(),
            Some(closed)
        );
        let one_off = [
            ("GreatSaharaGunpowderMelee", 2_600, 2_600, Some(0)),
            ("GreatSaharaInformationMelee", 2_600, 2_600, Some(1)),
        ];
        let e = ai_line_verdict(closed, "Melee", &one_off).unwrap_err();
        assert!(e.contains("write the rows out"), "{e}");
        assert_eq!(ai_line_closed_form("Melee", &one_off), None);
        assert!(
            ai_line_verdict("Melee: every word whole \u{b7} 2, 1 off", "Melee", &one_off).is_err(),
            "the closed form's close is 0"
        );
        // The close is said exactly where the rows carry one.
        assert!(
            ai_line_verdict("Melee: every word whole \u{b7} 2", "Melee", &melee).is_err(),
            "a closing line's closed form with no close"
        );
        assert!(
            ai_line_verdict(
                "Second pair: every word whole \u{b7} 2, 0 off",
                "Second pair",
                &pair
            )
            .is_err(),
            "a close on a line whose rows carry none"
        );
        // A count with its comma, as a length is written.
        let many: Vec<(&str, i64, i64, Option<usize>)> =
            (0..1_200).map(|_| ("M", 9, 9, None)).collect();
        assert_eq!(
            ai_line_verdict(
                "Late ages: every word whole \u{b7} 1,200",
                "Late ages",
                &many
            ),
            Ok(())
        );
        // The per-row form is still read, and the closed form is not a part.
        assert!(ai_line_parts(line, "Second pair").is_err());
        let rows = "Second pair: EastIndies w18140 of 18,140 \u{b7} GreatLakes w5930 of 5,930";
        assert_eq!(ai_line_verdict(rows, "Second pair", &pair), Ok(()));
    }

    /// **A lowered row turns the closed line red** (the pass of 2026-11-14,
    /// R1): a queue text whose `Late ages:` line is in the closed form,
    /// read against the pinned rows made whole, then with one of them a
    /// frame short — the named regression the per-row form returns on.
    #[test]
    fn a_lowered_row_turns_the_closed_line_red() {
        let mut rows: Vec<(&str, i64, i64, Option<usize>)> = ai_line_rows("Late ages")
            .into_iter()
            .map(|(m, _, l, c)| (m, l, l, c))
            .collect();
        assert!(rows.len() > 1, "the late ages pin their rows");
        let line = ai_line_closed_form("Late ages", &rows).expect("whole rows");
        let q = format!("## Where things stand\n\n{line}\nGolden: every chapter closed\n");
        assert_eq!(handoff_line_verdict(&q, "Late ages", &rows), Ok(()));
        rows[1].1 -= 1;
        let e = handoff_line_verdict(&q, "Late ages", &rows).unwrap_err();
        assert!(e.contains("write the rows out"), "{e}");
    }

    /// **The handoff reads in the closed form** (the pass of 2026-11-14,
    /// R1): the queue as it stands with every AI track line whose rows are
    /// all whole rewritten in the closed form, read by the same verdict.
    #[test]
    fn the_handoff_reads_in_the_closed_form() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let closed = closed_form_queue(&q);
        assert!(
            closed_form_took(&closed),
            "a line's rows are all whole and no line took the closed form"
        );
        for prefix in AI_LINES {
            assert_eq!(
                handoff_line_verdict(&closed, prefix, &ai_line_rows(prefix)),
                Ok(()),
                "{prefix}"
            );
        }
    }

    /// **The rules track's headline has the guard the AI track's has** —
    /// the handoff's `Golden:` line against the pinned chapters.
    /// `docs_guard::the_handoff_carries_the_golden_line` only checks the
    /// line names *a* word; on 2026-09-19 it read `w624` over a pin of 621
    /// for a whole item (parked 406, the sixth pass). Same shape as the
    /// two above. **The constant is the worker's to re-pin; the line is the
    /// commander's** — a worker that lands with this red has done its half.
    ///
    /// With two chapters pinned the line **composes lowest chapter first**
    /// (parked 417, ruled by the seventh pass; `docs/GOLDEN.md` §1's own
    /// recommendation and the AI track's lower-map rule one level across):
    /// the first `w<frame>` is the lowest pinned word, and every pinned
    /// chapter's word appears on the line.
    ///
    /// **A closed chapter is named closed, and the line leads with the
    /// lowest *open* word** (parked 528, the eleventh pass). A chapter
    /// closes when its word is its trace's last block — 900 in a window
    /// `[606, 901)` — and by 2026-09-23 three of four were closed, so
    /// "lowest word" read a closed chapter's 900 ahead of the live
    /// headline's 1277 and the rules track's item stood last on its own
    /// line. So the line is parsed part by part: a closed chapter is
    /// `chN closed` and never a `w`; an open one is `chN w<word> of
    /// <length>`; the first `w` is the lowest open word, which is the
    /// rules headline. A chapter that reopens — a pin under its end —
    /// fails here until the line says so as a word.
    ///
    /// **Every pinned golden word is on the list, not only `ch1`–`ch8`**
    /// (parked 638, the thirteenth pass). The first version parsed `chN`
    /// parts alone and skipped the restage and seven-b, so it passed with
    /// the queue at `restage w792` over a constant of 865 — the two words
    /// the rules lane was actually on were the two it could not see. The
    /// list below is every `GOLDEN_WORD_*` with a widening; a new one is
    /// added here in the landing that pins it. And when nothing is open
    /// the line **leads with `every chapter closed`** rather than
    /// borrowing `none pinned`, which means the opposite.
    #[test]
    fn the_handoff_s_golden_line_is_the_pinned_word() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let line = q.lines().find(|l| l.starts_with("Golden:")).expect(
            "docs/QUEUE.md has no `Golden:` line in the handoff; write \
             `Golden: chN closed · chM w<frame> of <length> · …`",
        );
        if let Err(why) = golden_line_verdict(line, GOLDEN_WORDS) {
            panic!("{why}");
        }
    }

    /// **Every `GOLDEN_WORD_*` pinned in `testkit.rs` is on `GOLDEN_WORDS`**
    /// (parked 846, the sixteenth pass). The rule above was prose: 836
    /// pinned chapter twenty-two's word and widening and not this row, and
    /// its gate passed with the chapter open and the line reading `every
    /// chapter closed`; the commander added the row in the booking. Made to
    /// fail first by removing `ch22`.
    #[test]
    fn every_pinned_golden_word_is_on_the_line_s_list() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/diff/");
        let testkit = std::fs::read_to_string(format!("{dir}testkit.rs")).expect("testkit.rs");
        let floors = std::fs::read_to_string(format!("{dir}floors.rs")).expect("floors.rs");
        let tokens = |text: &str| -> Vec<String> {
            text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .filter(|t| t.starts_with("GOLDEN_WORD_"))
                .map(str::to_string)
                .collect()
        };
        let pinned: std::collections::BTreeSet<String> = testkit
            .lines()
            .filter(|l| l.contains("const GOLDEN_WORD_"))
            .flat_map(&tokens)
            .collect();
        // The array's own declaration, not this test's mention of it.
        // A slice, not an array: the length was hand-counted and wrong
        // once (Loop 2914's third reach, the thirty-ninth pass).
        let needle = format!("const {}: &[", "GOLDEN_WORDS");
        let list = floors
            .split_once(needle.as_str())
            .and_then(|(_, rest)| rest.split_once("\n    ];"))
            .map(|(block, _)| block)
            .expect("floors.rs holds the GOLDEN_WORDS array");
        let listed: std::collections::BTreeSet<String> = tokens(list).into_iter().collect();
        let missing: Vec<&String> = pinned.difference(&listed).collect();
        assert!(
            missing.is_empty(),
            "pinned in testkit.rs and not on floors.rs's GOLDEN_WORDS, so the `Golden:` \
             line guard cannot see them — add the row in the landing that pins the word: \
             {missing:?}"
        );
        let stale: Vec<&String> = listed.difference(&pinned).collect();
        assert!(
            stale.is_empty(),
            "on GOLDEN_WORDS and pinned nowhere: {stale:?}"
        );
    }

    /// **A golden widening's window reaches its trace's end** (parked 2105,
    /// item 2099). [`golden_line_verdict`] reads a chapter closed when its
    /// word is its window's last block, so a window cut at the word reads
    /// an open chapter closed: chapters sixty-one and sixty-two pinned
    /// `(605, 781)` and `(605, 901)` on run814 and run818, which run to
    /// 1000, and the `Golden:` line called both closed. The trace's end is
    /// the `length` its `walk_script` (or `walk_chapter`) call gives; every
    /// chapter is held to `hi - 1 >= length`. Made to fail first on `ch61`
    /// and `ch62`. Both chapters have since closed (items 2099 and 2117)
    /// and their widenings are their runs whole.
    ///
    /// **And it reads every file the walks live in, and no row may go
    /// unread** (Loop 4029, the seventy-fifth pass). e8404b99e moved every
    /// chapter's walk out of `golden.rs` into `golden/cases_*.rs`, and this
    /// guard, reading `golden.rs` alone, skipped all 130 rows in silence
    /// for three weeks; chapter 136 then pinned `(599, 900)` on run1553,
    /// whose walk is 900 long, and passed here. A row whose walk is not
    /// found is now a failure, not a skip. Made to fail first on that
    /// `(599, 900)`.
    #[test]
    fn a_golden_widening_s_window_reaches_its_trace_s_end() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/diff/");
        let mut sources = vec![format!("{dir}golden.rs")];
        let mut cases: Vec<String> = std::fs::read_dir(format!("{dir}golden"))
            .expect("src/diff/golden/")
            .filter_map(|e| e.ok().map(|e| e.path().display().to_string()))
            .filter(|p| p.ends_with(".rs"))
            .collect();
        cases.sort();
        sources.extend(cases);
        let golden: String = sources
            .iter()
            .map(|p| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}")))
            .collect::<Vec<_>>()
            .join("\n");
        let windows: Vec<(&str, (i64, i64))> = GOLDEN_WORDS
            .iter()
            .map(|(name, _, window)| (*name, *window))
            .collect();
        let (short, unread) = short_golden_windows(&golden, &windows);
        assert!(
            unread.is_empty(),
            "no `walk_script`/`walk_chapter` call in golden.rs or golden/*.rs names these \
             rows' runs, so this guard cannot see their traces' ends (Loop 4029); a line \
             name walked under another run goes on GOLDEN_WALK_RUNS: {unread:?}"
        );
        assert!(
            short.is_empty(),
            "a golden widening's window ends before its trace, so the `Golden:` line \
             reads its open word closed (or its closed word open); widen it to the \
             trace: {short:?}"
        );
    }

    /// **A golden widening holds its own word** (Loop 4029, the
    /// seventy-fifth pass). A word is pinned with its widening, so the
    /// widening's half-open window `[lo, hi)` holds the word's frame; for a
    /// closed chapter that is `hi == word + 1`, which is how
    /// [`golden_line_verdict`] counts it closed. Chapter 136 pinned word 900
    /// over `(599, 900)`, one short of run1553's `last_frame` 900: its word
    /// was never widened, the count read it open, and the lane passed on a
    /// queue line that said `129 closed`. Needs no dump. Made to fail first
    /// on that `(599, 900)`.
    #[test]
    fn a_golden_widening_holds_its_word() {
        let outside: Vec<String> = GOLDEN_WORDS
            .iter()
            .filter(|(_, word, (lo, hi))| !(*lo <= *word && *word < *hi))
            .map(|(name, word, (lo, hi))| {
                format!(
                    "{name}: word {word}, widening ({lo}, {hi}) ends on {}",
                    hi - 1
                )
            })
            .collect();
        assert!(
            outside.is_empty(),
            "a golden word lies outside its widening's window, so its own frame was never \
             widened and the `Golden:` count misreads it; a closed chapter's widening is \
             `(lo, word + 1)`: {outside:?}"
        );
    }

    /// The four `GOLDEN_WORDS` names whose walk runs under another
    /// directory: `(name on the line, the run its walk names)`.
    const GOLDEN_WALK_RUNS: &[(&str, &str)] = &[
        ("ch1", "g4"),
        ("ch4", "ch4u"),
        ("restage", "ch3b"),
        ("ch7b-control", "ch7bc"),
    ];

    /// Each `(name, window, trace length)` whose window ends before the
    /// trace's last block — the name's `walk_script("<run>", …, <length>)`
    /// or `walk_chapter("<run>", …, <length>)` — and each name no walk
    /// names.
    #[allow(clippy::type_complexity)]
    fn short_golden_windows(
        golden: &str,
        windows: &[(&str, (i64, i64))],
    ) -> (Vec<(String, (i64, i64), i64)>, Vec<String>) {
        let flat: String = golden.split_whitespace().collect();
        let mut short = Vec::new();
        let mut unread = Vec::new();
        for (name, (lo, hi)) in windows {
            let run = GOLDEN_WALK_RUNS
                .iter()
                .find(|(n, _)| n == name)
                .map_or(*name, |(_, r)| *r);
            let length = ["walk_script", "walk_chapter"].iter().find_map(|f| {
                let needle = format!("{f}(\"{run}\",");
                let (_, rest) = flat.split_once(needle.as_str())?;
                rest.split(')')
                    .next()?
                    .split(',')
                    .rfind(|a| !a.is_empty())
                    .and_then(|a| a.replace('_', "").parse::<i64>().ok())
            });
            match length {
                Some(length) if hi - 1 < length => {
                    short.push((name.to_string(), (*lo, *hi), length));
                }
                Some(_) => {}
                None => unread.push(name.to_string()),
            }
        }
        (short, unread)
    }

    #[test]
    fn a_window_cut_at_its_word_is_short() {
        let golden = "walk_script(\"ch61\", \"chapter61\", 61, 13, 1000)\n\
                      walk_script(\"ch9\", \"chapter9\", 9, 4, 1_100)\n\
                      walk_chapter(\"ch136\", 136, 6, 900)";
        assert_eq!(
            short_golden_windows(golden, &[("ch61", (605, 781)), ("ch9", (605, 1101))]),
            (vec![("ch61".to_string(), (605, 781), 1000)], vec![])
        );
        assert_eq!(
            short_golden_windows(golden, &[("ch61", (605, 1001))]),
            (vec![], vec![])
        );
        // Loop 4029: the shape chapter 136 pinned, through `walk_chapter`,
        // and a row no walk names is unread rather than skipped.
        assert_eq!(
            short_golden_windows(golden, &[("ch136", (599, 900)), ("ch7", (605, 1201))]),
            (
                vec![("ch136".to_string(), (599, 900), 900)],
                vec!["ch7".to_string()]
            )
        );
    }

    /// `(name on the line, word, the trace's window)` — closed when the
    /// word is the window's last block. The window is the chapter's
    /// widening's wherever that widening is its trace whole; a widening cut
    /// at its word names its trace here instead
    /// ([`a_golden_widening_s_window_reaches_its_trace_s_end`]).
    const GOLDEN_WORDS: &[(&str, i64, (i64, i64))] = &[
        ("ch1", GOLDEN_WORD_CHAPTER_ONE, WIDENING_CHAPTER_ONE),
        ("ch2", GOLDEN_WORD_CHAPTER_TWO, WIDENING_CHAPTER_TWO),
        ("ch3", GOLDEN_WORD_CHAPTER_THREE, WIDENING_CHAPTER_THREE),
        ("ch4", GOLDEN_WORD_CHAPTER_FOUR, WIDENING_CHAPTER_FOUR),
        ("ch5", GOLDEN_WORD_CHAPTER_FIVE, WIDENING_CHAPTER_FIVE),
        ("ch6", GOLDEN_WORD_CHAPTER_SIX, WIDENING_CHAPTER_SIX),
        ("ch6b", GOLDEN_WORD_CHAPTER_SIX_B, WIDENING_CHAPTER_SIX_B),
        ("ch7", GOLDEN_WORD_CHAPTER_SEVEN, WIDENING_CHAPTER_SEVEN),
        ("ch8", GOLDEN_WORD_CHAPTER_EIGHT, WIDENING_CHAPTER_EIGHT),
        ("ch9", GOLDEN_WORD_CHAPTER_NINE, WIDENING_CHAPTER_NINE),
        ("ch10", GOLDEN_WORD_CHAPTER_TEN, WIDENING_CHAPTER_TEN),
        ("ch11", GOLDEN_WORD_CHAPTER_ELEVEN, WIDENING_CHAPTER_ELEVEN),
        ("ch12", GOLDEN_WORD_CHAPTER_TWELVE, WIDENING_CHAPTER_TWELVE),
        (
            "ch13",
            GOLDEN_WORD_CHAPTER_THIRTEEN,
            WIDENING_CHAPTER_THIRTEEN,
        ),
        (
            "ch14",
            GOLDEN_WORD_CHAPTER_FOURTEEN,
            WIDENING_CHAPTER_FOURTEEN,
        ),
        (
            "ch15",
            GOLDEN_WORD_CHAPTER_FIFTEEN,
            WIDENING_CHAPTER_FIFTEEN,
        ),
        (
            "ch16",
            GOLDEN_WORD_CHAPTER_SIXTEEN,
            WIDENING_CHAPTER_SIXTEEN,
        ),
        (
            "ch17",
            GOLDEN_WORD_CHAPTER_SEVENTEEN,
            WIDENING_CHAPTER_SEVENTEEN,
        ),
        (
            "ch18",
            GOLDEN_WORD_CHAPTER_EIGHTEEN,
            WIDENING_CHAPTER_EIGHTEEN,
        ),
        (
            "ch19",
            GOLDEN_WORD_CHAPTER_NINETEEN,
            WIDENING_CHAPTER_NINETEEN,
        ),
        ("ch20", GOLDEN_WORD_CHAPTER_TWENTY, WIDENING_CHAPTER_TWENTY),
        (
            "ch21",
            GOLDEN_WORD_CHAPTER_TWENTY_ONE,
            WIDENING_CHAPTER_TWENTY_ONE,
        ),
        (
            "ch22",
            GOLDEN_WORD_CHAPTER_TWENTY_TWO,
            WIDENING_CHAPTER_TWENTY_TWO,
        ),
        (
            "ch23",
            GOLDEN_WORD_CHAPTER_TWENTY_THREE,
            WIDENING_CHAPTER_TWENTY_THREE,
        ),
        (
            "ch24",
            GOLDEN_WORD_CHAPTER_TWENTY_FOUR,
            WIDENING_CHAPTER_TWENTY_FOUR,
        ),
        (
            "ch25",
            GOLDEN_WORD_CHAPTER_TWENTY_FIVE,
            WIDENING_CHAPTER_TWENTY_FIVE,
        ),
        (
            "ch26",
            GOLDEN_WORD_CHAPTER_TWENTY_SIX,
            WIDENING_CHAPTER_TWENTY_SIX,
        ),
        (
            "ch27",
            GOLDEN_WORD_CHAPTER_TWENTY_SEVEN,
            WIDENING_CHAPTER_TWENTY_SEVEN,
        ),
        (
            "ch28",
            GOLDEN_WORD_CHAPTER_TWENTY_EIGHT,
            WIDENING_CHAPTER_TWENTY_EIGHT,
        ),
        (
            "ch29",
            GOLDEN_WORD_CHAPTER_TWENTY_NINE,
            WIDENING_CHAPTER_TWENTY_NINE,
        ),
        ("ch30", GOLDEN_WORD_CHAPTER_THIRTY, WIDENING_CHAPTER_THIRTY),
        (
            "ch31",
            GOLDEN_WORD_CHAPTER_THIRTY_ONE,
            WIDENING_CHAPTER_THIRTY_ONE,
        ),
        (
            "ch32",
            GOLDEN_WORD_CHAPTER_THIRTY_TWO,
            WIDENING_CHAPTER_THIRTY_TWO,
        ),
        (
            "ch33",
            GOLDEN_WORD_CHAPTER_THIRTY_THREE,
            WIDENING_CHAPTER_THIRTY_THREE,
        ),
        (
            "ch34",
            GOLDEN_WORD_CHAPTER_THIRTY_FOUR,
            WIDENING_CHAPTER_THIRTY_FOUR,
        ),
        (
            "ch35",
            GOLDEN_WORD_CHAPTER_THIRTY_FIVE,
            WIDENING_CHAPTER_THIRTY_FIVE,
        ),
        (
            "ch36",
            GOLDEN_WORD_CHAPTER_THIRTY_SIX,
            WIDENING_CHAPTER_THIRTY_SIX,
        ),
        (
            "ch37",
            GOLDEN_WORD_CHAPTER_THIRTY_SEVEN,
            WIDENING_CHAPTER_THIRTY_SEVEN,
        ),
        (
            "ch38",
            GOLDEN_WORD_CHAPTER_THIRTY_EIGHT,
            WIDENING_CHAPTER_THIRTY_EIGHT,
        ),
        (
            "ch39",
            GOLDEN_WORD_CHAPTER_THIRTY_NINE,
            WIDENING_CHAPTER_THIRTY_NINE,
        ),
        ("ch40", GOLDEN_WORD_CHAPTER_FORTY, WIDENING_CHAPTER_FORTY),
        (
            "ch41",
            GOLDEN_WORD_CHAPTER_FORTY_ONE,
            WIDENING_CHAPTER_FORTY_ONE,
        ),
        (
            "ch42",
            GOLDEN_WORD_CHAPTER_FORTY_TWO,
            WIDENING_CHAPTER_FORTY_TWO,
        ),
        (
            "ch43",
            GOLDEN_WORD_CHAPTER_FORTY_THREE,
            WIDENING_CHAPTER_FORTY_THREE,
        ),
        (
            "ch44",
            GOLDEN_WORD_CHAPTER_FORTY_FOUR,
            WIDENING_CHAPTER_FORTY_FOUR,
        ),
        (
            "ch45",
            GOLDEN_WORD_CHAPTER_FORTY_FIVE,
            WIDENING_CHAPTER_FORTY_FIVE,
        ),
        (
            "ch46",
            GOLDEN_WORD_CHAPTER_FORTY_SIX,
            WIDENING_CHAPTER_FORTY_SIX,
        ),
        (
            "ch47",
            GOLDEN_WORD_CHAPTER_FORTY_SEVEN,
            WIDENING_CHAPTER_FORTY_SEVEN,
        ),
        (
            "ch48",
            GOLDEN_WORD_CHAPTER_FORTY_EIGHT,
            WIDENING_CHAPTER_FORTY_EIGHT,
        ),
        (
            "ch49",
            GOLDEN_WORD_CHAPTER_FORTY_NINE,
            WIDENING_CHAPTER_FORTY_NINE,
        ),
        ("ch50", GOLDEN_WORD_CHAPTER_FIFTY, WIDENING_CHAPTER_FIFTY),
        (
            "ch51",
            GOLDEN_WORD_CHAPTER_FIFTY_ONE,
            WIDENING_CHAPTER_FIFTY_ONE,
        ),
        (
            "ch53",
            GOLDEN_WORD_CHAPTER_FIFTY_THREE,
            WIDENING_CHAPTER_FIFTY_THREE,
        ),
        (
            "ch55",
            GOLDEN_WORD_CHAPTER_FIFTY_FIVE,
            WIDENING_CHAPTER_FIFTY_FIVE,
        ),
        (
            "ch56",
            GOLDEN_WORD_CHAPTER_FIFTY_SIX,
            WIDENING_CHAPTER_FIFTY_SIX,
        ),
        (
            "ch57",
            GOLDEN_WORD_CHAPTER_FIFTY_SEVEN,
            WIDENING_CHAPTER_FIFTY_SEVEN,
        ),
        (
            "ch59",
            GOLDEN_WORD_CHAPTER_FIFTY_NINE,
            WIDENING_CHAPTER_FIFTY_NINE,
        ),
        (
            "ch61",
            GOLDEN_WORD_CHAPTER_SIXTY_ONE,
            WIDENING_CHAPTER_SIXTY_ONE,
        ),
        (
            "ch62",
            GOLDEN_WORD_CHAPTER_SIXTY_TWO,
            WIDENING_CHAPTER_SIXTY_TWO,
        ),
        (
            "ch63",
            GOLDEN_WORD_CHAPTER_SIXTY_THREE,
            WIDENING_CHAPTER_SIXTY_THREE,
        ),
        (
            "ch64",
            GOLDEN_WORD_CHAPTER_SIXTY_FOUR,
            WIDENING_CHAPTER_SIXTY_FOUR,
        ),
        (
            "ch65",
            GOLDEN_WORD_CHAPTER_SIXTY_FIVE,
            WIDENING_CHAPTER_SIXTY_FIVE,
        ),
        (
            "ch67",
            GOLDEN_WORD_CHAPTER_SIXTY_SEVEN,
            WIDENING_CHAPTER_SIXTY_SEVEN,
        ),
        (
            "ch68",
            GOLDEN_WORD_CHAPTER_SIXTY_EIGHT,
            WIDENING_CHAPTER_SIXTY_EIGHT,
        ),
        (
            "ch71",
            GOLDEN_WORD_CHAPTER_SEVENTY_ONE,
            WIDENING_CHAPTER_SEVENTY_ONE,
        ),
        (
            "ch72",
            GOLDEN_WORD_CHAPTER_SEVENTY_TWO,
            WIDENING_CHAPTER_SEVENTY_TWO,
        ),
        (
            "ch73",
            GOLDEN_WORD_CHAPTER_SEVENTY_THREE,
            WIDENING_CHAPTER_SEVENTY_THREE,
        ),
        (
            "ch74",
            GOLDEN_WORD_CHAPTER_SEVENTY_FOUR,
            WIDENING_CHAPTER_SEVENTY_FOUR,
        ),
        (
            "ch75",
            GOLDEN_WORD_CHAPTER_SEVENTY_FIVE,
            WIDENING_CHAPTER_SEVENTY_FIVE,
        ),
        (
            "ch76",
            GOLDEN_WORD_CHAPTER_SEVENTY_SIX,
            WIDENING_CHAPTER_SEVENTY_SIX,
        ),
        (
            "ch77",
            GOLDEN_WORD_CHAPTER_SEVENTY_SEVEN,
            WIDENING_CHAPTER_SEVENTY_SEVEN,
        ),
        (
            "ch78",
            GOLDEN_WORD_CHAPTER_SEVENTY_EIGHT,
            WIDENING_CHAPTER_SEVENTY_EIGHT,
        ),
        (
            "ch79",
            GOLDEN_WORD_CHAPTER_SEVENTY_NINE,
            WIDENING_CHAPTER_SEVENTY_NINE,
        ),
        ("ch80", GOLDEN_WORD_CHAPTER_EIGHTY, WIDENING_CHAPTER_EIGHTY),
        (
            "ch85",
            GOLDEN_WORD_CHAPTER_EIGHTY_FIVE,
            WIDENING_CHAPTER_EIGHTY_FIVE,
        ),
        (
            "ch86",
            GOLDEN_WORD_CHAPTER_EIGHTY_SIX,
            WIDENING_CHAPTER_EIGHTY_SIX,
        ),
        (
            "ch87",
            GOLDEN_WORD_CHAPTER_EIGHTY_SEVEN,
            WIDENING_CHAPTER_EIGHTY_SEVEN,
        ),
        (
            "ch88",
            GOLDEN_WORD_CHAPTER_EIGHTY_EIGHT,
            WIDENING_CHAPTER_EIGHTY_EIGHT,
        ),
        (
            "ch89",
            GOLDEN_WORD_CHAPTER_EIGHTY_NINE,
            WIDENING_CHAPTER_EIGHTY_NINE,
        ),
        ("ch90", GOLDEN_WORD_CHAPTER_NINETY, WIDENING_CHAPTER_NINETY),
        (
            "ch91",
            GOLDEN_WORD_CHAPTER_NINETY_ONE,
            WIDENING_CHAPTER_NINETY_ONE,
        ),
        (
            "ch92",
            GOLDEN_WORD_CHAPTER_NINETY_TWO,
            WIDENING_CHAPTER_NINETY_TWO,
        ),
        (
            "ch93",
            GOLDEN_WORD_CHAPTER_NINETY_THREE,
            WIDENING_CHAPTER_NINETY_THREE,
        ),
        (
            "ch94",
            GOLDEN_WORD_CHAPTER_NINETY_FOUR,
            WIDENING_CHAPTER_NINETY_FOUR,
        ),
        (
            "ch95",
            GOLDEN_WORD_CHAPTER_NINETY_FIVE,
            WIDENING_CHAPTER_NINETY_FIVE,
        ),
        (
            "ch96",
            GOLDEN_WORD_CHAPTER_NINETY_SIX,
            WIDENING_CHAPTER_NINETY_SIX,
        ),
        (
            "ch97",
            GOLDEN_WORD_CHAPTER_NINETY_SEVEN,
            WIDENING_CHAPTER_NINETY_SEVEN,
        ),
        (
            "ch98",
            GOLDEN_WORD_CHAPTER_NINETY_EIGHT,
            WIDENING_CHAPTER_NINETY_EIGHT,
        ),
        (
            "ch99",
            GOLDEN_WORD_CHAPTER_NINETY_NINE,
            WIDENING_CHAPTER_NINETY_NINE,
        ),
        (
            "ch100",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED,
            WIDENING_CHAPTER_ONE_HUNDRED,
        ),
        (
            "ch101",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_ONE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_ONE,
        ),
        (
            "ch102",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWO,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWO,
        ),
        (
            "ch103",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THREE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THREE,
        ),
        (
            "ch104",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_FOUR,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_FOUR,
        ),
        (
            "ch105",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_FIVE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_FIVE,
        ),
        (
            "ch106",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_SIX,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_SIX,
        ),
        (
            "ch107",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_SEVEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_SEVEN,
        ),
        (
            "ch17air",
            GOLDEN_WORD_CHAPTER_SEVENTEEN_AIR,
            WIDENING_CHAPTER_SEVENTEEN_AIR,
        ),
        (
            "ch17ag",
            GOLDEN_WORD_CHAPTER_SEVENTEEN_AIRGROUND,
            WIDENING_CHAPTER_SEVENTEEN_AIRGROUND,
        ),
        (
            "ch109",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_NINE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_NINE,
        ),
        (
            "ch110",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TEN,
        ),
        (
            "ch111",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_ELEVEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_ELEVEN,
        ),
        (
            "ch112",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWELVE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWELVE,
        ),
        (
            "ch113c",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTEEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTEEN,
        ),
        (
            "ch114",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_FOURTEEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_FOURTEEN,
        ),
        (
            "ch115",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_FIFTEEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_FIFTEEN,
        ),
        (
            "ch116",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_SIXTEEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_SIXTEEN,
        ),
        (
            "ch117c",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_SEVENTEEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_SEVENTEEN,
        ),
        (
            "ch118",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_EIGHTEEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_EIGHTEEN,
        ),
        (
            "ch119",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_NINETEEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_NINETEEN,
        ),
        (
            "ch120",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY,
        ),
        (
            "ch121",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_ONE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_ONE,
        ),
        (
            "ch122",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_TWO,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_TWO,
        ),
        (
            "ch125",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_FIVE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_FIVE,
        ),
        (
            "ch123",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_THREE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_THREE,
        ),
        (
            "ch124",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_FOUR,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_FOUR,
        ),
        (
            "ch126",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_SIX,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_SIX,
        ),
        (
            "ch127",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_SEVEN,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_SEVEN,
        ),
        (
            "ch128",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_EIGHT,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_EIGHT,
        ),
        (
            "ch129",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_TWENTY_NINE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_TWENTY_NINE,
        ),
        (
            "ch130",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY,
        ),
        (
            "ch131",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_ONE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_ONE,
        ),
        (
            "ch132",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_TWO,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_TWO,
        ),
        (
            "ch133",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_THREE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_THREE,
        ),
        (
            "ch134",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_FOUR,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_FOUR,
        ),
        (
            "ch135",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_FIVE,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_FIVE,
        ),
        (
            "ch136",
            GOLDEN_WORD_CHAPTER_ONE_HUNDRED_AND_THIRTY_SIX,
            WIDENING_CHAPTER_ONE_HUNDRED_AND_THIRTY_SIX,
        ),
        (
            "restage",
            GOLDEN_WORD_CHAPTER_THREE_RESTAGE,
            WIDENING_CHAPTER_THREE_RESTAGE,
        ),
        (
            "ch7b",
            GOLDEN_WORD_CHAPTER_SEVEN_B,
            WIDENING_CHAPTER_SEVEN_B,
        ),
        (
            "ch7b-control",
            GOLDEN_WORD_CHAPTER_SEVEN_B_CONTROL,
            WIDENING_CHAPTER_SEVEN_B_CONTROL,
        ),
    ];

    /// The `Golden:` line against the pinned words, as a value so the
    /// fixtures below can fail it on purpose. A part is `<name> closed`
    /// or `<name> w<word> of <length>`; a part whose first token is not a
    /// pinned name — `every chapter closed`, `651 next` — is skipped.
    fn golden_line_verdict(line: &str, words: &[(&str, i64, (i64, i64))]) -> Result<(), String> {
        let mut said_closed: Vec<&str> = Vec::new();
        let mut said_open: Vec<(&str, i64)> = Vec::new();
        // Loop 3125 (Ramon, the forty-first tranche): `<N> closed` is the
        // count form — one part for every closed chapter, read against
        // the pinned words, in place of ninety `chN closed` parts.
        let mut said_count: Option<usize> = None;
        for part in line.trim_start_matches("Golden:").split('\u{b7}') {
            let t: Vec<&str> = part.split_whitespace().collect();
            let Some(name) = t.first().copied() else {
                continue;
            };
            if let (Ok(n), Some(&"closed")) = (name.parse::<usize>(), t.get(1)) {
                said_count = Some(n);
                continue;
            }
            let Some((name, _, _)) = words.iter().find(|(n, _, _)| *n == name) else {
                continue;
            };
            match t.get(1) {
                Some(&"closed") => said_closed.push(name),
                Some(w) => {
                    let word = w
                        .strip_prefix('w')
                        .and_then(|d| d.parse::<i64>().ok())
                        .ok_or_else(|| format!("unreadable golden part {part:?}"))?;
                    said_open.push((name, word));
                }
                None => return Err(format!("unreadable golden part {part:?}")),
            }
        }
        let mut open_words: Vec<i64> = Vec::new();
        let closed = words.iter().filter(|(_, w, (_, hi))| *w == hi - 1).count();
        if let Some(n) = said_count.filter(|n| *n != closed) {
            return Err(format!(
                "the `Golden:` line says `{n} closed` and {closed} pinned words are at \
                 their trace's end: {line:?}"
            ));
        }
        for (name, w, (_, hi)) in words {
            if *w == hi - 1 {
                if said_count.is_none() && !said_closed.contains(name) {
                    return Err(format!(
                        "{name} is closed (its word {w} is its trace's end) and the \
                         `Golden:` line does not say `{name} closed`: {line:?}"
                    ));
                }
                if said_open.iter().any(|(c, _)| c == name) {
                    return Err(format!(
                        "{name} is closed and the `Golden:` line still carries it as a \
                         word: {line:?}"
                    ));
                }
            } else {
                if !said_open.contains(&(name, *w)) {
                    return Err(format!(
                        "the `Golden:` line does not carry `{name} w{w}`; every open \
                         chapter's word is on it: {line:?}. The constant and its comment \
                         are the worker's to re-pin; the queue's line is the commander's \
                         to write"
                    ));
                }
                if said_closed.contains(name) {
                    return Err(format!(
                        "{name} is open at {w} and the `Golden:` line calls it closed: \
                         {line:?}"
                    ));
                }
                open_words.push(*w);
            }
        }
        let rest = line.trim_start_matches("Golden:").trim();
        match open_words.iter().min() {
            Some(lowest) => {
                let first = said_open
                    .first()
                    .map(|(_, w)| *w)
                    .ok_or_else(|| format!("the `Golden:` line names no open word: {line:?}"))?;
                if first != *lowest {
                    return Err(format!(
                        "the `Golden:` line's first word is w{first}; the lowest open \
                         chapter is {lowest}, and that is the rules headline"
                    ));
                }
            }
            None => {
                if !rest.starts_with("every chapter closed") {
                    return Err(format!(
                        "no golden word is open, and the `Golden:` line does not lead \
                         with `every chapter closed`: {line:?}"
                    ));
                }
            }
        }
        Ok(())
    }

    /// The verdict, made to fail first on the lines that fooled the old
    /// guard: the restage carried as a word under a closed constant, a
    /// seven-b part missing altogether, and an all-closed line that
    /// borrows `none pinned`.
    #[test]
    fn the_golden_line_guard_reads_the_restage_and_seven_b() {
        let words: [(&str, i64, (i64, i64)); 3] = [
            ("ch1", 900, (605, 901)),
            ("restage", 1000, (605, 1001)),
            ("ch7b", 1148, (605, 1201)),
        ];
        let sep = " \u{b7} ";
        let good =
            format!("Golden: ch7b w1148 of 1200{sep}ch1 closed{sep}restage closed{sep}651 next");
        assert_eq!(golden_line_verdict(&good, &words), Ok(()));
        // 638's case: the restage is closed at 1000 and the line still
        // says `restage w792` — the old guard skipped the part.
        let stale = format!("Golden: ch7b w1148 of 1200{sep}ch1 closed{sep}restage w792 of 1000");
        assert!(golden_line_verdict(&stale, &words).is_err(), "{stale}");
        // Loop 3125: the count form. Two words are closed; `2 closed` stands
        // for both, `1 closed` is a closed chapter left off, and a closed
        // word still carried as open is caught under the count too.
        let counted = format!("Golden: ch7b w1148 of 1200{sep}2 closed");
        assert_eq!(golden_line_verdict(&counted, &words), Ok(()));
        let short = format!("Golden: ch7b w1148 of 1200{sep}1 closed");
        assert!(golden_line_verdict(&short, &words).is_err(), "{short}");
        let stale_counted =
            format!("Golden: ch7b w1148 of 1200{sep}2 closed{sep}restage w792 of 1000");
        assert!(
            golden_line_verdict(&stale_counted, &words).is_err(),
            "{stale_counted}"
        );
        // A pinned word missing from the line altogether.
        let missing = format!("Golden: ch1 closed{sep}restage closed");
        assert!(golden_line_verdict(&missing, &words).is_err(), "{missing}");
        // Everything closed: `none pinned` is the wrong phrase for it.
        let all: [(&str, i64, (i64, i64)); 2] =
            [("ch1", 900, (605, 901)), ("restage", 1000, (605, 1001))];
        let borrowed =
            format!("Golden: none pinned, every chapter closed{sep}ch1 closed{sep}restage closed");
        assert!(golden_line_verdict(&borrowed, &all).is_err(), "{borrowed}");
        let led =
            format!("Golden: every chapter closed{sep}ch1 closed{sep}restage closed{sep}651 next");
        assert_eq!(golden_line_verdict(&led, &all), Ok(()));
    }

    /// **The AI track's default map is the lower word's** (`docs/DECISIONS.md`
    /// 41 §1, made a guard by the eleventh pass). The queue's own preamble
    /// names the map — "lower map first — Great Lakes" — and a commander
    /// reads that line, never the constants: Great Lakes passed East
    /// Indies' 9,711 on 2026-09-21 and the line still named it through
    /// three steering passes and some forty landings, while parked 444
    /// said what the day should have brought. The phrase and the map stay
    /// on one line, so this can read them.
    #[test]
    fn the_handoff_s_default_map_is_the_lower_word() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let phrase = "lower map first \u{2014}";
        // The maintenance section quotes the template (`<map>`); the
        // preamble carries the map, on one line — its first gate run found
        // the phrase wrapped and read the template instead.
        let line = q
            .lines()
            .find(|l| l.contains(phrase) && !l.contains('<'))
            .expect("docs/QUEUE.md names no `lower map first — <map>` line, unwrapped");
        let named = line.split(phrase).nth(1).unwrap().trim_start();
        // **The newest pair's lower word** (DECISIONS 53 §2, item 971): the
        // first pair closed at 24,000 on both maps, so its words no longer
        // choose a map; the second pair's do.
        //
        // **And a closed game chooses nothing** (parked 1121, the
        // nineteenth pass): Great Lakes' 5,930 is its game's end, and when
        // East Indies passed it on 5975 this guard asked the queue to name
        // the map no item can move. The lower word is the lower *open* one.
        let pair: Vec<(&str, i64, i64)> = AI_WORDS
            .iter()
            .filter(|w| w.line == NEWEST_PAIR)
            .map(|w| (w.named, w.word, w.length))
            .collect();
        let lower = default_map(&pair);
        assert!(
            named.starts_with(lower),
            "docs/QUEUE.md says `lower map first — {named}` and the newest pair's lower \
             open word is {lower}'s ({pair:?}, as map, word, length). \
             Rewrite the line, and book that map's widening first — WIDENINGS names the \
             item that owes it"
        );
    }

    /// The lower open word's map, the first row winning a tie; `closed`
    /// when every game of the pair has reached its end, which is the day
    /// the next pair is owed (`docs/DECISIONS.md` 53 §2).
    fn default_map<'a>(pair: &[(&'a str, i64, i64)]) -> &'a str {
        pair.iter()
            .filter(|(_, word, length)| word < length)
            .min_by_key(|(_, word, _)| *word)
            .map_or("closed", |(map, _, _)| *map)
    }

    #[test]
    fn the_default_map_is_the_lower_open_word() {
        let open = [
            ("East Indies", 5_606, 18_140),
            ("Great Lakes", 4_924, 5_930),
        ];
        assert_eq!(default_map(&open), "Great Lakes");
        let tie = [("East Indies", 10, 18_140), ("Great Lakes", 10, 5_930)];
        assert_eq!(default_map(&tie), "East Indies");
        // 1121's day: the lower word is a closed game's.
        let passed = [
            ("East Indies", 5_975, 18_140),
            ("Great Lakes", 5_930, 5_930),
        ];
        assert_eq!(default_map(&passed), "East Indies");
        let done = [
            ("East Indies", 18_140, 18_140),
            ("Great Lakes", 5_930, 5_930),
        ];
        assert_eq!(default_map(&done), "closed");
    }

    /// **A closed game names the test that scored its end** (parked 1108,
    /// the nineteenth pass): the city's capture spends no draw, and
    /// run347's last event was wrong under a stream that agreed to the
    /// game's last frame; a closing whole-map state was on disk and
    /// nothing scored it until item 1099 did. And an open game names the
    /// function that walks its word's window, which the compared pin is
    /// held to below. Made to fail first with Great Lakes' endpoint taken
    /// out of its row.
    #[test]
    fn a_closed_ai_word_names_its_endpoint_and_an_open_one_its_window() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src/diff");
        let mut source = String::new();
        for entry in std::fs::read_dir(root).expect("src/diff") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "rs") {
                source.push_str(&std::fs::read_to_string(&path).expect("read"));
            }
        }
        let mut wrong = Vec::new();
        for w in AI_WORDS {
            let (owed, what) = if w.closed() {
                (w.endpoint, "is closed and names no endpoint test")
            } else {
                (w.window, "is open and names no window")
            };
            match owed {
                None => wrong.push(format!("{} w{} of {} {what}", w.map, w.word, w.length)),
                Some(f) if !source.contains(&format!("fn {f}(")) => wrong.push(format!(
                    "{} names `{f}`, and no `fn {f}(` exists under src/diff/",
                    w.map
                )),
                Some(_) => {}
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The compared pin walks every open word's window** (parked 1067
    /// and 1080, the nineteenth pass). The pin held ninety-four fields as
    /// uncompared on a window closed since item 899 while the second
    /// pair's word stood on a group's order (DECISIONS 54), and what moved
    /// it to the word was an item, held there by a comment. The pin's test
    /// calls each open row's window function and no other. Made to fail
    /// first on the third map's window, which the pin did not walk.
    #[test]
    fn the_compared_pin_walks_every_open_ai_word() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/diff/coverage.rs");
        let source = std::fs::read_to_string(path).expect("coverage.rs");
        let lines: Vec<&str> = source.lines().collect();
        let head = "fn every_parsed_field_is_compared_by_the_instrument_or_pinned() {";
        let at = lines
            .iter()
            .position(|l| l.trim_start() == head)
            .expect("the compared pin's test");
        let body: Vec<&str> = lines[at + 1..]
            .iter()
            .take_while(|l| **l != "}")
            .map(|l| l.split("//").next().unwrap_or(""))
            .collect();
        let walked: Vec<&str> = AI_WORDS
            .iter()
            .filter(|w| !w.closed())
            .filter_map(|w| w.window)
            .collect();
        let mut wrong = Vec::new();
        for f in &walked {
            if !body.iter().any(|l| l.contains(&format!("{f}()"))) {
                wrong.push(format!(
                    "`{f}` is an open word's window and the compared pin does not walk it"
                ));
            }
        }
        for l in &body {
            if let Some(i) = l.find("_word_window()") {
                let name = l[..i + "_word_window".len()]
                    .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap_or("");
                if !walked.contains(&name) {
                    wrong.push(format!(
                        "the compared pin walks `{name}()`, which no open row of AI_WORDS names"
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **A word is pinned with its widening** (`docs/DECISIONS.md` 43):
    /// [`WIDENINGS`] names, for every pinned word, the test that compared
    /// every dumped record on the word's own frame — or the open item that
    /// owes it. A named test must exist as a `fn` under `src/diff/`; an
    /// owed one must be an item the queue books or the parked file holds.
    /// Made to fail first on a misspelt test name and on an item number
    /// nothing carries.
    ///
    /// **And the word sits inside the test's own window** (parked 449,
    /// the eighth pass): a named test declares the block window it walks
    /// and the word must be strictly inside it, because a widening whose
    /// window the word has walked out of passes by saying nothing — which
    /// is how run100's 9382 test read as Great Lakes' widening for 651
    /// frames. Made to fail first with chapter two's window moved to
    /// `(630, 640)` over a word of 624.
    #[test]
    fn the_widening_behind_each_pinned_word_exists() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src/diff");
        let mut source = String::new();
        for entry in std::fs::read_dir(root).expect("src/diff") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "rs") {
                source.push_str(&std::fs::read_to_string(&path).expect("read"));
            }
        }
        let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");
        let queue = std::fs::read_to_string(format!("{docs}/QUEUE.md")).expect("QUEUE.md");
        // The parked file is archived (`docs/DECISIONS.md` entry 125): its
        // index holds one row per entry, the identifier and the opening
        // words, and a row there is frozen, so it cannot be renumbered.
        let archive = std::fs::read_to_string(format!("{docs}/audit/parked-archive.md"))
            .expect("docs/audit/parked-archive.md");
        for (name, word, test, item, window) in WIDENINGS {
            match test {
                Some(t) => {
                    assert!(
                        source.contains(&format!("fn {t}(")),
                        "{name} = {word} names widening test `{t}`, and no `fn {t}(` exists \
                         under crates/rondata/src/diff/"
                    );
                    let (lo, hi) = window.unwrap_or_else(|| {
                        panic!("{name} = {word} names widening test `{t}` and no window; declare the block window the test walks")
                    });
                    assert!(
                        lo < *word && *word < hi,
                        "{name} = {word} is not inside its widening's window [{lo}, {hi}) — \
                         `{t}` widens a frame the word has left. Move the window with the \
                         word (item 456's lesson) rather than leaving the row reading as pinned"
                    );
                }
                None => {
                    // The item must be about this word (Loop 3264, the
                    // forty-third pass): a renumbered parked row left the
                    // pin on 3253, which was then chapter 101's queue item,
                    // and the guard passed four gates on the wrong item.
                    // The item's own text names the word's value.
                    let about = |text: &str, head: &str| {
                        text.find(head).is_some_and(|a| {
                            let body = &text[a..];
                            let end = body[1..].find("\n\n").map_or(body.len(), |e| e + 1);
                            body[..end].contains(&word.to_string())
                        })
                    };
                    let booked = about(&queue, &format!("\n{item}. "));
                    let archived = archive.contains(&format!("\n- ({item}) "));
                    assert!(
                        booked || archived,
                        "{name} = {word} has no widening on file and names item {item}, which \
                         docs/QUEUE.md does not book (`{item}. `) as an item whose text names {word} and \
                         docs/audit/parked-archive.md does not hold as a row (`- ({item}) `). Widen the word's \
                         frame whole, or book it — and if the row was renumbered, re-pin the item"
                    );
                }
            }
        }
    }

    /// **A widening's test holds its pins under the guard** (parked 973,
    /// the nineteenth pass): every test [`WIDENINGS`] names takes
    /// `Pins::hold()` and pins with `pin_eq!`, `pin_ne!` and `pin!`, so one
    /// failing run prints every pin that moved. A bare `assert` in such a
    /// test stops it on the first, and the pins behind it cost a second
    /// gate (items 882, 904, 989, 1034, 1072). The test's body is read to
    /// the closing brace at its own indentation, as `rustfmt` leaves it.
    /// Made to fail first on all forty-six, before any was converted.
    #[test]
    fn a_widening_s_test_holds_its_pins_under_the_guard() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src/diff");
        let mut bare = Vec::new();
        let mut found = 0;
        for entry in std::fs::read_dir(root).expect("src/diff") {
            let path = entry.expect("entry").path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let source = if path.file_name().is_some_and(|n| n == "golden.rs") {
                crate::testenv::source::golden().0
            } else if path.file_name().is_some_and(|n| n == "harness.rs") {
                crate::testenv::source::harness().0
            } else {
                std::fs::read_to_string(&path).expect("read")
            };
            let lines: Vec<&str> = source.lines().collect();
            for (_, _, test, _, _) in WIDENINGS {
                let Some(t) = test else { continue };
                let head = format!("fn {t}() {{");
                let Some(at) = lines.iter().position(|l| l.trim_start() == head) else {
                    continue;
                };
                found += 1;
                let indent = lines[at].len() - lines[at].trim_start().len();
                let close = format!("{}}}", " ".repeat(indent));
                let body: Vec<&str> = lines[at + 1..]
                    .iter()
                    .take_while(|l| **l != close)
                    .copied()
                    .collect();
                if !body.iter().any(|l| l.contains("Pins::hold()")) {
                    bare.push(format!("{t}: takes no `Pins::hold()`"));
                }
                for (n, l) in body.iter().enumerate() {
                    let code = l.split("//").next().unwrap_or("");
                    for mac in ["assert!(", "assert_eq!(", "assert_ne!("] {
                        let stands = code.match_indices(mac).any(|(i, _)| {
                            !code[..i]
                                .chars()
                                .next_back()
                                .is_some_and(|c| c.is_alphanumeric() || c == '_')
                        });
                        if stands {
                            bare.push(format!("{t}, line {}: a bare `{mac}`", at + 2 + n));
                        }
                    }
                }
            }
        }
        let named = WIDENINGS.iter().filter(|w| w.2.is_some()).count();
        assert_eq!(
            found, named,
            "a test WIDENINGS names was not found by its head"
        );
        assert!(
            bare.is_empty(),
            "{} of a widening's pins stand outside the guard — take `let _pins = \
             Pins::hold();` first and pin with `pin_eq!`, `pin_ne!`, `pin!` \
             (`diff::testkit::pins`):\n  {}",
            bare.len(),
            bare.join("\n  ")
        );
    }
}
