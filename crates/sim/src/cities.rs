//! `cities/` — the files `docs/STRUCTURE.md` §3 maps here (item 4012).

pub mod activate;
pub mod build;
pub mod build_unqueue_view;
pub mod building;
pub mod capture;
pub mod capture_view;
pub mod city;
pub mod city_views;
pub(crate) mod construct;
pub mod farms;
pub mod find_builds_view;
pub mod friends;
pub mod location;
pub mod nations;
pub mod place;
pub mod production;
pub mod queue;
pub mod queue_disband;
pub mod rally;
pub mod random_age;
pub mod random_team;
pub mod random_tribe;
pub mod rename;
pub mod site_count;
pub mod site_recruit;
pub mod starting_resources;
pub mod tcoord;
pub mod unit_unqueue_view;

/// The `cities/` subsystem's fields of [`crate::Sim`] (`docs/STRUCTURE.md`
/// §3, item 4016): moved whole, each with its doc, in `Sim`'s order.
#[derive(Clone, Debug)]
pub struct CitiesState {
    /// Whether this frame 0 is the setup walk itself (`docs/START.md` §2
    /// step 7, item 4034): set while a builder runs `Setup::build_empire`
    /// on the stream, so what the original spends there — a starting
    /// pasture's `Farms::add_animals` — is spent here too. An installed
    /// start stands those up from the capture instead and leaves this
    /// false.
    pub walks_setup: bool,
    /// `Farms`' list: every farm in the order it was activated
    /// (`Farms::add` runs from `Build::activate`), which is the order
    /// `Farms::inc_time` walks and so the order the farm draws are spent in
    /// (`docs/SYNC.md` §3.3, §4.1). It is not the buildings' order: the
    /// starting positions are built from the higher start slot down, so
    /// the AI's farms come before the human's in every `DUMP_ALL` dump.
    pub farm_order: Vec<usize>,
    /// The city records — `docs/CITIES.md` §5.
    pub cities: Vec<crate::cities::city::City>,
    /// One per player: the nation, wonder and tech inputs this mechanic reads.
    pub nation: Vec<crate::cities::city::Nation>,
    /// `LeaderData::lost_city_stamp`: the frame each player last lost a city.
    pub lost_city_stamp: Vec<Option<i64>>,
    /// The taker while `Sim::capture_city` closes the old city's buildings:
    /// the captor `Leader::lost_a_city` hands to `Leader::defeat` when the
    /// old city building's close is the loser's last city
    /// (`docs/LEADERS.md` §10.2). `None` outside a capture.
    pub capturing: Option<crate::Player>,
    /// `LeaderData::cities_built`, `cities_captured`, `cities_lost`.
    pub city_tally: Vec<crate::cities::city::Tally>,
    /// `LeaderData::high_buildings` (`+0x5660`): per player, the most
    /// buildings of a lineage this player has ever held finished at once,
    /// indexed by the lineage's **root** record. Only `Build::activate`
    /// raises it, and what it gates is the nation's free units
    /// (`crate::cities::nations`). Grown on demand, because the build types are
    /// loaded after the simulation is stood up.
    pub building_high: Vec<Vec<i32>>,
    /// `leader_flags & 0x8000000` per player: the wall stats are stale.
    /// `Leader::process` answers it with `calc_wall_stats` — every unfinished
    /// building's clock re-baked and every building's hit points refreshed —
    /// before any object is processed. `docs/CITIES.md` §3.2.
    pub wall_stats_dirty: Vec<bool>,
    /// `Game::wonders` (`Game +0x618`, `int[17]`), a bit per
    /// [`tech::wonder`] offset: a wonder type some player has activated.
    /// `Wonders::init_wonder@0073c860` sets it (`Wonder::init@0073c5e0` has no caller),
    /// nothing clears it, and `BuildTypeData::already_built@0063ce10` reads
    /// it for [`Sim::type_avail`] (`docs/TECH.md`, "A built wonder is
    /// built for everyone").
    pub wonders_built: u32,
    /// `unbuilt_wonders.lists`, by player, the building's index: a wonder's
    /// site from its placement to its activation or its close, in the order
    /// the original keeps (item 5624, `docs/CLIENT_INPUT.md` §137.7).
    /// **An observer's list**: `CheckSums::check_all@00936560` does not walk
    /// it, and the rules that read the original's count it, sum it or look
    /// for a type. The score list's page 8 and the queue's column show its
    /// order, which no field of a building gives back.
    pub unbuilt_wonders: Vec<Vec<usize>>,
    /// The live sites a leader's `num_queued` leaves out, by player and
    /// building record: what `City::close@00737550` took ([`site_count`], item
    /// 5708). No entry is none.
    pub sites_taken: std::collections::BTreeMap<(crate::Player, usize), i32>,
    /// What a leader's `num_queued[0x29a]` counts past the Disbands on his
    /// buildings' queues: those another Library's queue was written over
    /// ([`crate::Sim::copy_queue_over`], item 5747). No entry is none.
    pub disbands_lost: std::collections::BTreeMap<crate::Player, i32>,
    /// `CityData +0x56..=+0x58`, the granary, lumber mill and smelter bytes
    /// as `City::calc_gather@00737c60` last wrote them, by city index (item
    /// 4450). The original writes them only inside `Leader::calc_gather`'s
    /// cadence ([`crate::economy::should_recompute`]), so between two
    /// reassemblies they keep the levels of the last one: on row 60's 2253
    /// (run1722) city 0's granary reads 20 on theirs, level 1, where the
    /// owner's level was already 2. Written by [`Sim::assemble_holdings_with`],
    /// read by the cities line; grown on demand. A city with no entry was
    /// never reassembled here (a start stood up from a packet or a dump
    /// carries no bytes), and the line reads its live levels instead.
    pub enhancers: Vec<Option<[u8; 3]>>,
    /// `City +0x90` where a `rename_city` wrote it, by city index
    /// (`CommandPackage::process_rename_city@00944090`; item 4268,
    /// `crate::cities::rename`). A city absent here keeps the founding name,
    /// which the crate does not carry.
    pub names: std::collections::BTreeMap<usize, String>,
    /// Incremental wonder-building slot index accelerating `Sim::wonders_held`.
    pub(crate) wonder_index: crate::units::slots::UnitIndex,
}
