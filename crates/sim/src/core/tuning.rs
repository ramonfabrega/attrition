//! The tuned numbers the simulation depends on.
//!
//! These are inputs, not constants of the universe. The simulation takes a
//! [`Tuning`] and never reaches for a global, so a scenario, a mod, or a test
//! can hand it a different one.
//!
//! [`Tuning::RON`] holds the values Rise of Nations ships. They are here for
//! the same reason they are quoted in `docs/ATTRITION.md`: a formula nobody can
//! evaluate is not a specification. Nothing is copied out of the user's install
//! — `cargo run -p rondata -- <install>` re-reads the install's own
//! `rules.xml` and fails if any of these has drifted from it. See
//! [`Tuning::slots`].

/// One named entry of a [`Tuning`], for cross-checking against a game install.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// A `<NAME value="..."/>` constant.
    Value(i32),
    /// A `<NAME entry0="..." entry1="..."/>` array.
    Entries(&'static [i32]),
    /// A constant the engine loads as 8.8 fixed point, held here already
    /// scaled: `3/2` in the file is 384 here, and a plain `10` is 2560.
    ///
    /// The scale is not something the file states. It is fixed by how the
    /// original consumes the value — a multiply followed by a shift right by
    /// eight — so the check has to reconstruct it rather than compare digits.
    /// Nor is it a property of the *syntax*: `PEASANT_RATE` is written as the
    /// plain integer `10 resources` and still arrives at 2560, because
    /// `Constants::init` happens to read that one with `get_fraction(name,
    /// 0x100)` while reading its neighbours plain. Which constants are scaled
    /// is a fact about the loader, one constant at a time.
    Ratio256(i32),
    /// An `entryN` array whose elements are each loaded as 8.8 fixed point.
    Entries256(&'static [i32]),
    /// A constant the engine loads scaled by a *hundred*, held here already
    /// scaled: `6/5` in the file is 120 here and `1/1` is 100.
    ///
    /// The same rule as [`Slot::Ratio256`] with a different denominator, and
    /// the reason that rule is stated as "one constant at a time" rather than
    /// "fixed point or not". `Constants::init` reads the production
    /// accelerators and the unit rate pair with `get_fraction(name, 100)`
    /// while reading `RESEARCH_TICK_PREMIUM`, three lines of the same file
    /// away, with `get_fraction(name, 0x100)`. Nothing in the written value
    /// distinguishes them; only the loader does. See `docs/PRODUCTION.md`.
    Ratio100(i32),
    /// A constant the engine loads through `get_fraction(name, 0xc0)` — a
    /// length in position units, 192 to the tile — held here already scaled:
    /// `1/2 tile` in the file is 96 here. Combat's `TARGET_RADIUS` is the one
    /// so far; see `docs/COMBAT.md`.
    Ratio192(i32),
    /// A constant the engine loads times ten, held here already scaled: an
    /// attack value (the tenths every `ATTACK` column is stored in). `2
    /// attack` in the file is 20 here; `CARAVAN_ATTACK_BONUS` is the one
    /// (`Constants::init`, `rondata::dump::Loaded::Scaled10`).
    Scaled10(i32),
}

/// Everything the attrition, territory and supply passes read.
///
/// Field names match the shipped constant names, lowercased, so that a reader
/// with `rules.xml` open can follow along. Where the original's own struct
/// layout let a lookup run off the end of one array into the next — the
/// engine's `ATTRITION_UPGRADE[n + 3]` reaching into `ATTRITION_IMPROVED`, and
/// `FORT_UPGRADE_TERR[n + 3]` into `TEMPLE_UPGRADE_TERR` — the arrays are
/// separate here and the indices are written the way the designers meant them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuning {
    // ---- the rate ----
    /// Baseline tick period in frames, before resistance and strength.
    pub attrition: i32,
    /// Period applied for a border violation while at peace.
    pub peace_attrition: i32,
    /// Period applied by an assassin.
    pub assassin_attrition: i32,
    /// Indexed by how many steps of the attrition tech chain the owner holds.
    pub attrition_improved: [i32; 4],
    /// Percentage resistance from Foraging tiers 1, 2, 3. The fourth is unused.
    pub attrition_upgrade: [i32; 4],
    /// Percentage reduction for siege units.
    pub siege_attrition: i32,
    /// Percentage increase for militia.
    pub militia_attrition: i32,
    /// Percentage strength increase per age the owner is ahead of the victim.
    pub attrition_aged_up: i32,
    /// Percentage strength increase from the Colosseum.
    pub colosseum_attrition: i32,
    /// Percentage strength increase for the Russians.
    pub russian_attrition: i32,
    /// Percentage strength increase from a Conquer the World bonus.
    pub ctw_attrition: i32,
    /// `CTW_WONDER_MIN_CIVICS` (`constants +0xad4`, ships 4): the Civic
    /// level `Leader::gain_tech@006dcb60`'s eager arm (`6dd3a7`–`6dd3c4`)
    /// compares the gained epoch's line against, in every game, CtW or not
    /// (item 4990, `docs/LEADERS.md` §5.2).
    pub ctw_wonder_min_civics: i32,
    /// Percentage strength increase from the Kremlin.
    pub kremlin_attrition: i32,
    /// Percentage resistance from the Statue of Liberty. 100 means immune.
    pub liberty_attrition: i32,
    /// Percentage resistance for the Mongols.
    pub mongol_attrition: i32,
    /// Percentage resistance from titanium.
    pub titanium_attrition: i32,

    // ---- the territory ----
    /// Cost cap, in tiles, before the `<< 8` fixed-point scale is applied.
    pub territory_base: i32,
    /// Numerator of the designers' radius expression.
    pub territory_num: i32,
    /// Denominator of the designers' radius expression.
    pub territory_den: i32,
    /// Furthest a city may reach, in tiles, before bonuses.
    pub territory_limit_base: i32,
    /// Added to that limit per civic tech level.
    pub territory_limit_civic: i32,
    /// Added to that limit per city level, temple level, and fort level.
    pub territory_limit_city: i32,
    /// Weight applied to a city's border bonuses.
    pub city_territory_multiplier: i32,
    /// Weight applied to a fort's border bonuses.
    pub fort_territory_multiplier: i32,
    /// Border bonus for a capital, in place of its city-level bonus.
    pub capital_territory_bonus: i32,
    /// Border bonus by city level: city, town, metropolis.
    pub city_upgrade_terr: [i32; 3],
    /// Border bonus by fort border tech level.
    pub fort_upgrade_terr: [i32; 4],
    /// Border bonus by temple border tech level. The fifth is unused.
    pub temple_upgrade_terr: [i32; 5],
    /// Border bonus by civic tech level.
    pub civic_upgrade_terr: [i32; 8],
    /// Flat border bonus from the Colosseum.
    pub colosseum_territory_bonus: i32,
    /// Border bonus the Colosseum adds to forts specifically.
    pub colosseum_fort_borders: i32,
    /// Flat border bonus from the Eiffel Tower.
    pub eiffel_tower_territory_bonus: i32,
    /// Flat border bonus from a gem resource.
    pub gems_territory_bonus: i32,
    /// Border bonus Roman forts carry.
    pub roman_fort_borders: i32,
    /// Flat border bonus for the Russians.
    pub russian_borders: i32,
    /// Added to the Russian bonus per age.
    pub russian_borders_per_age: i32,
    /// Percentage increase to a temple's border bonus from Tikal.
    pub tikal_temple_borders: i32,
    /// Flat border bonus the Red Fort adds to the fort it stands in.
    pub red_fort_borders: i32,

    // ---- supply ----
    /// A supply source's reach, in tiles, before upgrades.
    pub supply_radius: i32,
    /// Added to that reach per step of the supply upgrade chain.
    pub supply_radius_upgrade: i32,
    /// Hit points a supply unit adds at supply-upgrade level 0..3
    /// (`Constants +0xcb4`, read by `Unit::update_hits`).
    pub supply_hp_upgrade: [i32; 4],
    /// A Spy's hit points at spy-upgrade level 0..3 (`SPY_UPGRADE_HP`,
    /// `Unit::update_hits@0060e930`: the table's entry **replaces** the
    /// type's hits).
    pub spy_upgrade_hp: [i32; 4],
    /// Sight a Spy gains per spy-upgrade level (`SPY_UPGRADE_LOS`).
    pub spy_upgrade_los: i32,
    /// Tiles a Bribe or Counterintelligence reaches further per
    /// spy-upgrade level (`SPY_BRIBE_UPGRADE_RANGE`,
    /// `SpellTypeData::get_range@00676a80`).
    pub spy_bribe_upgrade_range: i32,
    /// Tiles an Informer reaches further per spy-upgrade level
    /// (`SPY_INFORMER_UPGRADE_RANGE`, the same function).
    pub spy_informer_upgrade_range: i32,
    /// Sight a hero gains per General upgrade (`GENERAL_UPGRADE_LOS`).
    pub general_upgrade_los: i32,
    /// Added to a supply or general radius by the Terra Cotta Army. Ships as
    /// zero: the wonder is wired in and contributes nothing.
    pub terra_cotta_range: i32,
    /// `TERRA_COTTA_FREE`, seconds: the Terra Cotta Army's soldier clock,
    /// `× 15` frames on activation and as the base of every rewind
    /// (`Build::process@0061edf0:384`, `crate::cities::nations`).
    pub terra_cotta_free: i32,
    /// `TERRA_COTTA_DELAY`, frames a Barracks soldier adds to that rewind;
    /// the file's own `7` means half a second (`× 15 / 2`).
    pub terra_cotta_delay: i32,
    /// `KREMLIN_SPY`: the Kremlin's spy clock, in fifteen-frame steps
    /// (`Build::process@0061edf0:306`); the file's `30 (0 = disable; ...)`
    /// loads as 30.
    pub kremlin_spy: i32,
    /// `GOV_HERO_RESPAWN`: a dead government hero's respawn delay, in
    /// fifteen-frame steps (`Unit::close@0060ee50:105`); the file's `30
    /// seconds` loads as 30.
    pub gov_hero_respawn: i32,
    /// Base of a general's aura radius, in tiles.
    pub general_radius: i32,
    /// `GENERAL_RALLY_ARMOR`: the armour `UnitData::armor@00610160` adds,
    /// times `general_upgrade + 1`, to a unit inside one of its owner's
    /// heroes' radii (`docs/COMBAT.md` §4.2). The file's `2 armor`.
    pub general_rally_armor: i32,
    /// Parmenio's scale on that radius, as 8.8 fixed point. The shipped file
    /// writes `3/2`; the original multiplies and shifts right by eight, which
    /// is what fixes the scale.
    pub parmenio_radius_adjust: i32,
    /// `PARMENIO_AMBUSH_TIME`: the scale on Parmenio's Ambush length, 8.8
    /// (the file's `3/1`; `SpellType::cast_ambush@00671610`).
    pub parmenio_ambush_time: i32,
    /// Wellington's percentage scale on it.
    pub wellington_radius: i32,
    /// Kutosov's percentage scale on it.
    pub kutosov_radius: i32,
    /// Added to it for a military patriot.
    pub mil_patriot_radius_bonus: i32,
    /// Added to it for an economic patriot.
    pub econ_patriot_radius_bonus: i32,
    /// `THECEO_UNIT_RANGE`, written `2 tile bonus`: the tiles a non-siege
    /// unit near its owner's `0x165` hero adds to its reach
    /// (`UnitData::max_range@0060fe90`, `docs/AI.md` §236).
    pub theceo_unit_range: i32,
    /// `THECEO_UNIT_LOS`, written `2 tile bonus`: the tiles a non-siege
    /// unit near its owner's `0x165` hero adds to its sight
    /// (`UnitData::los@006100c0`, item 3524).
    pub theceo_unit_los: i32,
    /// `THECEO_PRODUCTION_BONUS`, written `50% better in one city`: the
    /// percentage `LeaderData::calc_city_resources@006d5530` lays on all six
    /// goods of the city its owner's first on-map `0x165` hero stands in
    /// ([`crate::economy::city_rates`], item 3516).
    pub theceo_production_bonus: i32,
    /// `FORCED_MARCH_SPEED`, written `42m`: the speed, in `MOVES` points,
    /// a Forced March lifts every unit near a marching hero to
    /// (`UnitData::speed@0060aae0`, `0060add1`–`0060ae10`).
    pub forced_march_speed: i32,
    /// `ALEXANDER_FORCED_MARCH_SPEED`, `3/2` loaded as 8.8: the same
    /// march under Alexander (`0060ade2`–`0060ae04`); no capture has him.
    pub alexander_forced_march_speed: i32,
    /// `IROQUOIS_SPEAR_SPEED`, four `entryN` of `1`: the `MOVES` points a
    /// unit of the Spearmen line (`is(0xa6, 0)`) adds on ground its leader
    /// is allied to, indexed by the strict `is(0xa6..0xa9, 1)` it answers
    /// (`UnitData::speed@0060aae0`, item 3211).
    pub iroquois_spear_speed: [i32; 4],
    /// Period, in frames, at which supply repairs damage. Zero means never,
    /// which is what ships.
    pub supply_heal_rate: i32,
    /// Period granted instead by the supply-heal nation bonus.
    pub french_supply_heal_rate: i32,
    /// `FRENCH_SPECIAL_CRAFT`, a percentage read plain (`get_item`): a
    /// French General's pool is `(this + 100) × MANA / 100`
    /// (`UnitData::mana@00609a50`). It ships as `0% bonus`.
    pub french_special_craft: i32,
    /// `FRENCH_ENTRENCH`, a percentage read plain: a French caster's
    /// Entrench job time is `time × this / 100`
    /// (`SpellTypeData::get_job_time@00675800`). It ships as `100% of usual
    /// time.`
    pub french_entrench: i32,
    /// `ANTIPATER_ENTRENCH_RATE`, `1/2` loaded as 8.8: every live caster's
    /// Entrench job time is `rate × time >> 8`, toward zero — the listing
    /// drops the `is(0x169)` answer it asks first (`006758b9`, item 3919).
    pub antipater_entrench_rate: i32,
    /// `MEMNON_REGEN_RATE`, `2/1` loaded as 8.8 (`get_fraction(…, 0x100)`):
    /// Memnon's craft rate is `rate × r >> 8`, rounded toward zero
    /// (`Unit::process@00610bc0`, `611006`). No capture has him.
    pub memnon_regen_rate: i32,
    /// `PORUS_DECOYS`, `2/1` loaded as 8.8: the Create Decoys limit a Porus
    /// casts is `rate × limit >> 8` (`SpellType::cast_create_decoy@00674370`,
    /// `6743f3`).
    pub porus_decoys: i32,
    /// `KUTOSOV_DECOYS`, `300% of normal`: his limit is `rate × limit / 100`
    /// (`674439`..`674459`).
    pub kutosov_decoys: i32,
    /// Period granted instead by Versailles.
    pub versailles_supply_heal_rate: i32,
    /// Non-zero if a siege unit under attack reloads as though out of supply.
    pub artillery_under_attack_fires_slowly: i32,

    // ---- movement ----
    /// Master scale on every unit's turn rate, as 8.8 fixed point. The file
    /// writes `1/1 rate` and `Constants::init` reads it with
    /// `get_fraction(name, 0x100)`, so it is 256 here — which is what makes
    /// `(type.turn_speed >> 8) * UNIT_TURN_SPEED` the type's angle with its
    /// low byte cleared, and `UNIT_TURN_SPEED * 0xb60b` one degree.
    pub unit_turn_speed: i32,
    /// Multiplier on the turn rate of a packed unit.
    pub unit_pack_turn_bonus: i32,

    // ---- economy ----
    /// Frames a gather rate is quoted over. 450 is thirty seconds.
    pub gather_rate: i32,
    /// What each player starts with, per good — before the lobby's
    /// `STARTING_RESOURCES` row scales it. See `docs/COSTS.md`, "The
    /// starting grant arrives with the good".
    pub starting_goods: [i32; 6],
    /// Persians: percent added to the starting **food** grant. The file
    /// writes `50%` and the engine reads the face value, so the grant is
    /// `(50 + 100) x food / 100`.
    pub persians_bonus_food: i32,
    /// A free trickle per resource, before anything is built. Ships as zero.
    pub basic_gather: [i32; 6],
    /// What a city is worth per period before anybody works in it.
    pub city_gather: [i32; 6],
    /// `FORBIDDEN_CITY_GATHER`, written `25% bonus`: the percentage
    /// `LeaderData::calc_city_resources@006d5530` lays on all six goods of a
    /// city whose centre is the Forbidden City (`0x213`), after the trade and
    /// the building walk and before the CEO's (item 5016).
    pub forbidden_city_gather: i32,
    /// `FORBIDDEN_CITY_BASE_GATHER`, written `50 resources`: what such a city
    /// pays in place of `CITY_GATHER[t]`, for each `t` whose `CITY_GATHER` is
    /// not zero, and only while it is not zero itself (item 5016).
    pub forbidden_city_base_gather: i32,
    /// Wealth a Roman city adds per period, flat
    /// (`LeaderData::calc_city_resources@006d5530`, `has_tribe_bonus(6)`).
    pub roman_city_gather: i32,
    /// Food and timber — and metal, once metal is available — a German city
    /// adds per period, flat (`calc_city_resources`, `has_tribe_bonus(0xc)`).
    pub german_city_gather: i32,
    /// One gatherer's rate, as 8.8 fixed point. The file writes `10 resources`
    /// and the engine loads 2560; see [`Slot::Ratio256`].
    pub peasant_rate: i32,
    /// One oil well gatherer's rate, as 8.8 fixed point.
    pub oil_rate: i32,
    /// One scholar's rate by university level, as 8.8 fixed point.
    pub scholar_rate: [i32; 6],
    /// Percentage a **fisherman** adds to the food half of the rare it
    /// stands on, by Fishermen upgrade level — `LeaderData::calc_rare`'s
    /// one addition, and the reason a level-0 fisherman on a fish pays the
    /// raw `BONUS_NUM0` (`docs/ECONOMY.md`, step 6). Level 0 ships as 0%.
    pub fishermen_bonus: [i32; 5],
    /// Percentage a **merchant** scales its rare's payout by, by Merchants
    /// upgrade level. It *replaces* the 100 rather than adding to it, and
    /// it reaches the non-food half of a fish or a whale as well as
    /// everything a merchant stands on in friendly ground. Level 0 ships as
    /// 100%, so it is inert until Taxation.
    pub merchants_bonus: [i32; 5],
    /// Percentage the **Whales** rare adds to every naval type's cached
    /// speed — `Unit::update_speed@006055c0`'s one rare arm
    /// (`docs/ECONOMY.md`, "What an owned rare does").
    pub whales_ships_move: i32,
    /// Percentage bonus to a city's food by granary level.
    ///
    /// The original reaches this array, and the two below it, by indexing
    /// `level + 4` off the *preceding* array — `FISHERMEN_BONUS` for this one.
    /// Written the way the designers meant it that is `[level - 1]`, and the
    /// levels are one-based. Same shape as `ATTRITION_UPGRADE` reaching into
    /// `ATTRITION_IMPROVED`; see the note on this struct.
    pub granary_bonus: [i32; 5],
    /// Percentage bonus to a city's timber by lumber mill level.
    pub lumbermill_bonus: [i32; 5],
    /// Percentage bonus to a city's metal by smelter level.
    pub smelter_bonus: [i32; 5],
    /// Percentage bonus to oil per refinery, applied at the player level
    /// rather than per city — the only enhancer written that way.
    pub refinery_bonus: i32,
    /// `CAPITALISM_OIL_PROD` (100 income): the oil `Leader::calc_gather`
    /// adds, `× 16`, after the refinery multiply while `has_preq
    /// (CAPITALISM_1)` holds (`006cf454`–`006cf47f`; `docs/ECONOMY.md` step 8).
    pub capitalism_oil_prod: i32,
    /// `CAPITALISM_OIL_GIFT` (500 oil gift): `Leader::gain_tech`'s
    /// `bucket_add(5, ·)` on gaining Capitalism after frame 0 (`006de2ac`
    /// –`006de2e4`; `docs/TECH.md` step 9).
    pub capitalism_oil_gift: i32,
    /// Wealth per city per period, unconditionally. Ships as zero.
    pub village_taxes: i32,
    /// Wealth per building in a city. Ships as zero.
    pub building_taxes: i32,
    /// Wealth for a city with a market. The only non-zero term in the line.
    pub market_taxes: i32,
    /// The market's price cycle (`GameDaemon::calc_markets`, `docs/SYNC.md`
    /// §3.1): the floor a price steps up past two at a time, the price
    /// every good drifts toward, the least half-variance of a flux, the
    /// least and the spread of a trend's length in ticks, and how many
    /// frames make a tick.
    pub market_basement: i32,
    pub market_equilibrium: i32,
    /// What one trade moves a good's own price by — `do_sell` walks it
    /// down, `do_buy` up (`docs/ECONOMY.md` §12). The file's value carries
    /// its own gloss, "3 +/- to sell price (double to buy price)", which is
    /// the `price * 2` in `calc_market_prices` rather than a second
    /// constant.
    pub market_supply_demand: i32,
    /// The three constants `LeaderData::calc_market_prices` reads beyond
    /// the price itself: the Nubians' spread bonus, Amber's, and the
    /// Supercollider's buy ceiling and sell floor.
    pub nubian_market_prices: i32,
    pub amber_market: i32,
    /// `NUBIAN_MERCHANTS` (10%): what `TypeData::get_cost` takes off a
    /// Nubian leader's merchant line before the ramp and off its Market
    /// after it (`cost::Modifiers::nubian_merchants`, `nubian_market`;
    /// item 4865).
    pub nubian_merchants: i32,
    /// `INCENSE_TEMPLE_RESEARCH` (25%): what `TypeData::get_cost` takes off
    /// a technology researched at the Temple for a leader holding Incense
    /// (`cost::Modifiers::incense`; ledger A-3, item 4865).
    pub incense_temple_research: i32,
    pub super_buy: i32,
    pub super_sell: i32,
    /// Ships as **0**, which switches off the arm that would pin both
    /// market prices at a flat 100 for a Russian past the fifth age.
    pub russian_communism: i32,
    /// Percentage added to a Russian leader's oil rate (`calc_resource_bonuses`).
    pub russian_oil: i32,
    /// Percentage off a Russian leader's Spy (`get_cost`).
    pub russian_spy_cost: i32,
    pub market_min_variance: i32,
    pub market_min_trend: i32,
    pub market_trend_range: i32,
    pub market_cycle_rate: i32,
    /// `NUKE_EMBARGO_BASE`, `_NATION` and `_WORLD` (frames, `900 900 0`): what
    /// `LeaderData::get_my_nuke_embargo` adds to a nuke's stamp, per nuke the
    /// nation has used, and per nuke the world has (`Game::armageddon`).
    pub nuke_embargo_base: i32,
    pub nuke_embargo_nation: i32,
    pub nuke_embargo_world: i32,
    /// `ARMAGEDDON`, `_PER_NATION` and `_PER_TEAM` (nukes, `4 1 2`): the
    /// Armageddon count's terms (`Game::get_armageddon@00594020`,
    /// [`crate::Sim::get_armageddon`]).
    pub armageddon: i32,
    pub armageddon_per_nation: i32,
    pub armageddon_per_team: i32,
    /// Wealth for a city with a temple. Ships as zero.
    pub temple_taxes: i32,
    /// Knowledge per city, unconditionally. Ships as zero.
    pub village_literacy: i32,
    /// Knowledge for a city with a university.
    pub university_literacy: i32,
    /// Knowledge for a city with a library. Ships as zero.
    pub library_literacy: i32,
    /// Wealth per period for the whole map, shared out by territory, indexed
    /// by taxation level.
    pub territory_taxes: [i32; 5],
    /// The ceiling on every capped resource's rate, by commerce level.
    pub commerce_cap: [i32; 8],
    /// Percentage the British add to every commerce cap.
    pub british_commerce: i32,
    /// Percentage the British add to the territory tax's rate —
    /// `Leader::calc_gather@006ceee0`'s `has_tribe_bonus(0xb)` arm,
    /// `(BRITISH_TAXATION + 100) × TERRITORY_TAXES[level] / 100`
    /// (`docs/ECONOMY.md` §16). Ships as 100: the tax doubled.
    pub british_taxation: i32,
    /// `MONGOL_NOMADIC_FOOD` — the divisor of the Mongol food term in
    /// `Leader::calc_gather@006ceee0` (`num_nations × territory × 800 /
    /// land_size / x`, in sixteenths; 0 turns it off). Ships as 1.
    pub mongol_nomadic_food: i32,
    /// `LAKOTA_FOOD` — the Lakota's food per citizen, scout and Stable
    /// unit outside a building, in whole units a second:
    /// `Leader::calc_gather@006ceee0:116`'s `has_tribe_bonus(0x13)` arm
    /// multiplies the count by it and by 16. Ships as 4 (`docs/AI.md` §219).
    pub lakota_food: i32,
    /// `AMERICANS_BARRACKS_GATHER` — an American leader's food, timber,
    /// wealth and metal per Barracks unit outside a building, in whole units
    /// a second: `Leader::calc_gather@006ceee0:124`'s `has_tribe_bonus(0x14)`
    /// arm multiplies `barracks_units − barracks_garr` by it and by 16, onto
    /// each of the four that is available. The file writes "2 each of food,
    /// timber, metal, and gold", which loads as 2 (`docs/AI.md` §292).
    pub americans_barracks_gather: i32,
    /// Percent faster creation of a Mongol attacker trained at the Stable
    /// line — `ObjectData::train_time@006508c0`'s Mongol arm. Ships as 20.
    pub mongol_stable_speed: i32,
    /// Percentage off the scaled base of a Mongol unit trained at the Stable
    /// line — `TypeData::get_cost@00664090`'s Mongol arm (`:216`–`222`), the
    /// pre-ramp tail right after Salt. Ships as 10 (item 4159r14).
    pub mongol_stable_cost: i32,
    /// Percentage off the British price of the four taxation techs,
    /// Taxation through Income Tax — `get_cost`'s `TVar21 − TAXATION < 4`
    /// with `has_tribe_bonus(0xb)` (`docs/AI.md` §74).
    pub british_taxation_discount: i32,
    /// Democracy's non-library research discount, highest held tier only.
    /// `DEMOCRACY_TECH_BONUS` and `DEMOCRACY_TECH_BONUS2` (`docs/AI.md` §109).
    pub democracy_tech_bonus: [i32; 2],
    /// `get_cost`'s **library-line tail** (`00666b7d`, the jump table at
    /// `006673a0` keyed on the epoch's line, `docs/AI.md` §99.8): each a
    /// percentage off a library epoch's price, applied one at a time as
    /// `(100 − x) × cost / 100` after [`Tuning::british_taxation_discount`].
    /// The military line: Furs held (`has_rare(0x15)`), then the highest
    /// `DESPOTISM_n` held, then the Turks (`has_tribe_bonus(8)`).
    pub furs_military: i32,
    /// `DESPOTISM_MILITARY_CHEAPER`, `…2` and `…3`, by the highest
    /// `DESPOTISM_n` held — the military line's second step.
    pub despotism_military_cheaper: [i32; 3],
    /// `TURK_MILITARY_CHEAP` — the military line's third step.
    pub turk_military_cheap: i32,
    /// `DYE_CIVIC_COMMERCE` — the civic line: Dye held (`has_rare(10)`).
    /// The name says commerce too; the listing's civic case alone reads it.
    pub dye_civic_commerce: i32,
    /// `PERSIANS_CIVIC_DISCOUNT` — the civic line's second step,
    /// `has_tribe_bonus(0x17)`.
    pub persians_civic_discount: i32,
    /// `SILK_COMMERCE` — the commerce line: Silk held (`has_rare(11)`).
    pub silk_commerce: i32,
    /// `DUTCH_COMMERCE_DISCOUNT` — the commerce line's second step,
    /// `has_tribe_bonus(0x16)`.
    pub dutch_commerce_discount: i32,
    /// `PAPYRUS_SCIENCE_MILITARY` — the science line: Papyrus held
    /// (`has_rare(9)`). The name says military too; the listing's science
    /// case alone reads it.
    pub papyrus_science_military: i32,
    /// `CHINESE_SCIENCE_DISCOUNT` — the science line's second step,
    /// `has_tribe_bonus(0xe)`.
    pub chinese_science_discount: i32,
    /// `AMERICANS_SCIENCE_DISCOUNT` — the science line's third step,
    /// `has_tribe_bonus(0x14)`. Ships as 0.
    pub americans_science_discount: i32,
    /// `SILVER_AGE_COST` — percentage off an **age**'s price for a leader
    /// holding Silver: `get_cost`'s `00666b13`..`00666b51`, `rare` or
    /// `rare_conquest` bit 12 (`SILVER` 18 − `BASE_RARE` 6), then
    /// `(100 − x) × cost / 100`, after Versailles and before the
    /// library-line tail (`docs/COSTS.md`, "The discounts").
    pub silver_age_cost: i32,
    /// Percent off research at a Granary while the player holds Bison.
    pub bison_granary_cost: i32,
    /// `SUGAR_FOOD_COST`, `COAL_TIMBER_COST`, `GOLD_WEALTH_COST`,
    /// `IRON_METAL_COST` and `GYPSUM_COST` — `get_cost`'s shared tail
    /// (Sugar `+0x928`, Gold `+0x974`, Iron `+0x988`, Gypsum `+0x96c`;
    /// [`crate::economy::SUGAR`]).
    pub sugar_food_cost: i32,
    /// See [`Tuning::sugar_food_cost`].
    pub coal_timber_cost: i32,
    /// See [`Tuning::sugar_food_cost`].
    pub gold_wealth_cost: i32,
    /// See [`Tuning::sugar_food_cost`].
    pub iron_metal_cost: i32,
    /// See [`Tuning::sugar_food_cost`].
    pub gypsum_cost: i32,
    /// The same, for the Egyptians on food.
    pub egyptian_food_commerce: i32,
    /// The same, for the French on timber.
    pub french_timber_commerce: i32,
    /// Percentage faster for a French leader's units trained at the Siege
    /// Factory or Factory line (`Unit::update_speed`).
    pub french_siege_move: i32,
    /// Percentage off a French leader's unit trained at the Siege Factory
    /// or Factory line (`TypeData::get_cost`'s nation tail).
    pub french_siege_cost: i32,
    /// `FRENCH_SIEGE_SPEED` — percentage faster for a French leader's unit
    /// trained at the Siege Factory or Factory line (`UnitTypeData +0x40`
    /// `0x1ae`/`0x1af`), `ObjectData::train_time`'s French arm, `t × 100 /
    /// (k + 100)`.
    pub french_siege_speed: i32,
    /// Percentage off a Spy or General while the leader holds
    /// `SPIES_GENERALS_CHEAPER` (`TypeData::get_cost`'s nation tail).
    pub spy_general_cost: i32,
    /// Percentage off a German leader's unit of the Fire Raft line
    /// (`is(0x14e, 0)`, the Submarine's) — `TypeData::get_cost`'s nation
    /// tail, after the Japanese arm.
    pub german_submarine_cost: i32,
    /// Percentage faster for the same units under Versailles.
    pub versailles_units_move: i32,
    /// Percentage faster for a Bantu leader's citizens, Barracks units and
    /// Militia line (`Unit::update_speed`'s Bantu arm).
    pub bantu_units_move: i32,
    /// Hit points an American marines' transport adds (`update_hits`'s
    /// `unit_masks2 & 0x200` term, `constants +0x870`).
    pub americans_marine_hp_bonus: i32,
    /// Speed an American marines' transport adds per Military library
    /// level (`update_speed`'s `unit_masks2 & 0x200` term).
    pub americans_marine_speed_bonus: i32,
    /// Idle counts before a marine digs in, as the file writes it
    /// (seconds); `Constants::init@00569a90` stores `x − x / 15 + 2`
    /// ([`Tuning::marine_entrench_idle`]).
    pub americans_marine_entrench: i32,
    /// Extra timber-worker capacity before the gather-access cap.
    pub french_woodies: i32,
    /// `RIVER_RESOURCE_VALUE` (`constants +0xc40`, a plain `get_item`):
    /// what a river tile of a flat building's footprint multiplies its
    /// land's `num_make` by (`calc_gather@00639e40`'s flat arm; item 5079).
    /// The file writes "2 times basic rate (does this do anything
    /// anymore?)", which reads 2.
    pub river_resource_value: i32,
    /// The same, for the Inca on wealth.
    pub inca_wealth_cap: i32,
    /// Percentage increase from Diamonds, before flat commerce-cap bonuses.
    pub diamonds_commerce: i32,
    /// `INCA_REFUND`: the percent of a dead Inca unit's price its leader
    /// gets back, in every good — `Object::take_damage@00652020`'s
    /// `LAB_00653354` arm into `Unit::plunder@00605b00`'s refund (item
    /// 3788, `docs/GOLDEN.md` §149.12).
    pub inca_refund: i32,
    /// `REPUBLIC_COMMERCE_BONUS`, `…2` and `…3`: the flat addition to every
    /// capped good's commerce cap by the highest `REPUBLIC_n` bonus held —
    /// `calc_resource_caps@006ce900` tests 3, then 2, then 1, and adds one
    /// (`docs/ECONOMY.md`, "The commerce cap").
    pub republic_commerce_bonus: [i32; 3],
    /// The wonders' flat additions to the commerce cap, in whole units
    /// before the `<< 4` — `calc_resource_caps@006ce900`'s wonder arm,
    /// after the nation percentages and Diamonds and before the republic
    /// term (`docs/ECONOMY.md` §15). `PYRAMIDS_COMMERCE` on food and
    /// wealth, `COLOSSUS_COMMERCE` on timber and wealth,
    /// `TAJ_WEALTH_COMMERCE` on wealth, `EIFFEL_OIL_COMMERCE` on oil,
    /// `KREMLIN_COMMERCE` on food, timber, metal and oil, never wealth,
    /// `TIKAL_TIMBER_COMMERCE` on timber, and `ANGKOR_METAL_COMMERCE` on
    /// metal through `LeaderData::resource_cap_add`.
    pub pyramids_commerce: i32,
    pub colossus_commerce: i32,
    pub taj_wealth_commerce: i32,
    pub eiffel_oil_commerce: i32,
    pub kremlin_commerce: i32,
    pub tikal_timber_commerce: i32,
    pub angkor_metal_commerce: i32,
    /// The wonders' income terms, `LeaderData::calc_resource_bonuses@006db030`
    /// at the end of every rate reassembly (`docs/ECONOMY.md` §15): the
    /// percentages on one good each — `PYRAMIDS_FOOD`, `COLOSSUS_WEALTH`,
    /// `ANGKOR_METAL`, `TAJ_WEALTH`, `EIFFEL_OIL`, `TIKAL_TIMBER` — and
    /// `HANGING_GARDENS_KNOWLEDGE`, a flat addition in whole units.
    pub pyramids_food: i32,
    pub colossus_wealth: i32,
    pub hanging_gardens_knowledge: i32,
    pub angkor_metal: i32,
    pub taj_wealth: i32,
    pub eiffel_oil: i32,
    pub tikal_timber: i32,
    /// `GLOBAL_PROSPERITY` (`Constants +0x424`), 25 %: what
    /// `calc_resource_bonuses@006db030` scales every good but knowledge by
    /// while `has_preq(VIRTUAL_REALITY_BONUS)` holds (item 5172).
    pub global_prosperity: i32,
    /// What finishing a farm pays, once per gather slot the player has never
    /// held before — `Build::activate`'s tail through `Build::do_bonus`.
    /// A flat amount, not per slot.
    pub food_bonus_for_farm: i32,
    /// The same for a woodcutter's camp, and this one *is* per new slot.
    pub timber_bonus_per_wood_slot: i32,
    /// The same for a university. Flat.
    pub knowledge_bonus_for_university: i32,
    /// The same for a mine, per new slot.
    pub metal_bonus_per_mine_slot: i32,
    /// The same for an oil well or platform. Flat.
    pub oil_bonus_for_well: i32,
    /// Percentage the Germans add to a completion bonus.
    pub german_completion_bonus: i32,

    // ---- costs ----
    /// What a unit's written `COST` is multiplied by.
    pub unit_cost_factor: i32,
    /// The same, for buildings.
    pub build_cost_factor: i32,
    /// The same, for techs and for anything that is not a unit, building or
    /// spell.
    pub tech_cost_factor: i32,
    /// The same, for spells.
    pub spell_cost_factor: i32,
    /// What a *building's* `SUPPORT` ramp is multiplied by. Ships as one, and
    /// there is no unit equivalent: a unit's ramp is not scaled at all.
    pub build_support_factor: i32,
    /// Ceiling on a scholar's ramp, as a percentage of its base price.
    pub unit_scholar_ramp_max: i32,
    /// Ceiling on a citizen's or merchant's ramp.
    pub unit_worker_ramp_max: i32,
    /// Ceiling on the ramp of a civilian that is neither. Generals, spies,
    /// supply wagons, caravans.
    pub unit_other_civilian_ramp_max: i32,
    /// Ceiling on a fighting unit's ramp. The lowest of the four, which is why
    /// an army's price plateaus.
    pub unit_military_ramp_max: i32,
    /// Percentage the maize rare resource takes off a ramp term.
    pub maize_ramping_bonus: i32,
    /// Largest per-resource price difference a refit may be charged for.
    pub unit_refit_max_cost: i32,
    /// Global multiplier on the price of researching an upgrade, as 8.8 fixed
    /// point. Ships as `1/1` and is the identity; the per-unit
    /// `RESEARCH_PREMIUM_COST` is where the doubling actually lives.
    pub research_premium: i32,
    /// Percentage a final tech's price rises per final tech already held.
    pub ramp_final: i32,
    /// Percentage off a tech per age the player is behind the leader.
    pub tech_age_behind_discount: i32,
    /// The same, for the knowledge component. Twice the size.
    pub tech_age_behind_knowledge_discount: i32,
    /// Percentage off a tech per library colour the player is behind in.
    pub tech_color_behind_discount: i32,
    /// The same, for the knowledge component.
    pub tech_color_behind_knowledge_discount: i32,
    /// Percentage off a unit per Military library level the player holds above
    /// the unit's own `MILITARY_LEVEL` — how obsolete units get cheap. The
    /// player's side of the comparison is `epoch[0]`, the Military tech line,
    /// and not the age.
    pub military_unit_discount: i32,
    /// The same, when researching the upgrade rather than building the unit.
    pub military_upgrade_discount: i32,
    /// Percentage off a Stable or Auto Plant unit when the player holds
    /// Horses, and the same when it holds Rubber — `get_cost`'s pre-ramp
    /// tail tests both on **both** kinds, whatever the names say
    /// (`docs/AI.md` §62).
    pub horses_stable_cost: i32,
    pub rubber_autoplant_cost: i32,
    /// `SULPHUR_SIEGE_COST` — a Siege Factory unit's percentage off for a
    /// player holding Sulphur (`get_cost:333`–`335`, the third stable rare).
    pub sulphur_siege_cost: i32,
    /// `TROOPS_UPGRADE_LOS` — tiles of line of sight per `TROOPS_LOS_n`
    /// level held, for a unit the Barracks, the Stable or the Auto Plant
    /// trains (`Unit::update_los@0060e4d0`'s term 6, `docs/VISION.md` §2).
    pub troops_upgrade_los: i32,
    /// Percentage off a unit's **research** when the player holds Wine —
    /// `get_cost`'s research arm, before `RESEARCH_PREMIUM` (`00664eef`;
    /// `docs/AI.md` §94). Ships as `20%`.
    pub wine_unit_upgrades: i32,
    /// Percentage off a Nuclear Missile line type's price when the player
    /// holds Uranium — `get_cost`'s pre-ramp tail (`:416`–`420`;
    /// `docs/AI.md` §167). Ships as `5%`.
    pub uranium_nuke_cost: i32,
    /// Percentage off a sea unit's price while the player holds Angkor
    /// Wat — `get_cost`'s domain arm (`+0x218 == 1`, the pre-ramp tail
    /// after the Citizen arms; `docs/AI.md` §301). Ships as `25%`. Read a
    /// second time by the trainer arm (`get_cost:313`–`319`), on a Barracks,
    /// Stable or Auto Plant unit (item 4857, `docs/RECGAME.md` §13.5).
    pub angkor_ships: i32,
    /// Percentage off a Barracks, Stable or Auto Plant unit's price —
    /// `get_cost:313`–`314`'s trainer arm, applied with **no** wonder test
    /// (`0x664a18`..`0x664a48`, `constants +0x460`). Ships as `0%
    /// reduction` (item 4857, `docs/COSTS.md` "Wonders").
    pub terra_cotta_cost: i32,
    /// Percentage off an air unit's price when the player holds Aluminium
    /// — the same arm's air branch (`+0x218 == 2`), ahead of the Space
    /// Program's. Ships as `15%`.
    pub aluminum_air_cost: i32,
    /// Percentage an air type's cached speed gains while the player holds
    /// Aluminium — `Unit::update_speed@006055c0`'s air arm (`+0x218 ==
    /// 2`, the `rare` byte the Whales arm reads; `docs/AI.md` §366.3).
    /// Ships as `25%`.
    pub aluminum_air_speed: i32,
    /// Percentage off an air unit's price while the player holds the
    /// Space Program — the air branch's second step (`has_wonder(0x21e)`;
    /// `docs/AI.md` §301). Ships as `50%`.
    pub space_air_cost: i32,
    /// Percentage off a Bomber-line type's price while the player holds
    /// the Statue of Liberty — `get_cost`'s pre-ramp tail (`00664dfc`;
    /// `docs/AI.md` §204). Ships as `33% cheaper`.
    pub liberty_bombers: i32,
    /// The same arm's percentage for a missile type (`00664dd2`). Ships as
    /// `0% cheaper`.
    pub liberty_missiles: i32,
    /// Percentage off a building of the Lookout's lineage (`is(0x209, 0)`:
    /// Lookout, Observation Post, Air Defense, Radar, SAM Installation) while
    /// the player holds the Statue of Liberty — the building arm's last step
    /// (`get_cost` listing `006661d6`..`0066622b`; item 4783, `docs/COSTS.md`,
    /// "The Statue of Liberty takes a third off an air defence"). Ships as
    /// `33% cheaper`.
    pub liberty_air_defense: i32,
    /// The unit wonders' arm of `ObjectData::train_time@006508c0:316`–`340`,
    /// by the type's domain (`UnitTypeData +0x218`): percent faster for a
    /// land unit under the Statue of Liberty (ships as `0%`), a ship under
    /// the Porcelain Tower (`50%`) and an aircraft under the Space Program
    /// (`100%`; `docs/AI.md` §226).
    pub liberty_units: i32,
    pub porcelain_ships: i32,
    /// Percent more wealth from a market's taxes under the Porcelain Tower
    /// (`CityData::get_taxes@00737b50`; ships as `300% bonus wealth`).
    pub porcelain_market: i32,
    /// Percent more of every slot a merchant's land rare pays on friendly
    /// ground under the Porcelain Tower (`LeaderData::calc_rare@006e08d0`,
    /// `Constants +0x4b0`; ships as `200% income`).
    pub porcelain_rare: i32,
    pub space_air_speed: i32,
    /// Percent faster Nuclear Missile-line creation with the Uranium rare —
    /// `ObjectData::train_time@006508c0:79`–`85`. Ships as 10.
    pub uranium_nuke_speed: i32,
    /// Percent off a research job's time with the Relics rare —
    /// `ObjectData::train_time@006508c0:521`–`524`, `(100 − x) × t / 100`
    /// after Angkor Wat's and before the science speedup. Ships as 33.
    pub relics_research_speed: i32,
    /// Percent faster an age or a library epoch researches for the Greeks
    /// (`has_tribe_bonus(5)`) — `ObjectData::train_time@006508c0:453`–`458`,
    /// `t × 100 / (x + 100)` after the age and epoch catch-up terms and
    /// ahead of `RESEARCH_FASTER`. Ships as `100% bonus`.
    pub greek_research_speed: i32,
    /// Percent off an age's or a library epoch's price in every good but
    /// knowledge for the Greeks — `TypeData::get_cost@00664090:1250`–`1255`.
    /// Ships as `10% cost reduction`.
    pub greek_research_cost: i32,
    /// Percent off a Library or a University for the Greeks —
    /// `TypeData::get_cost@00664090:966`–`972`. Ships as `66% discount`.
    pub greek_library_cost: i32,
    /// Percent off a Farm for the Japanese — `TypeData::get_cost@00664090`'s
    /// building arm, `:1003`–`1008` (type `0x1a1` by equality). Ships as
    /// `50% cheaper`.
    pub japanese_farms_cheaper: i32,
    /// Percent off an elephant for the Indians — `TypeData::get_cost@00664090`'s
    /// last arm, `:1556`–`1576`: a unit that `is` one of `0x105..=0x108` (the
    /// War Elephant line and the Mahouts). Ships as `15`.
    pub indians_elephant_cost: i32,
    /// Percent more food per gatherer from a flat building (a Farm) for the
    /// Japanese — `BuildTypeData::calc_gather@00639e40:978`–`985`, and the
    /// fishermen's term in `LeaderData::calc_rare@006e08d0:65`. Ships as
    /// `25% more food`.
    pub japanese_fishing_boats: i32,
    /// The Japanese Barracks units' price, `TypeData::get_cost@00664090:238`
    /// –`253`: a unit whose trainer is the Barracks (`0x1ab`) by equality.
    /// Negative means per tier, `(100 + tier × k) × cost / 100` with the
    /// tier `min(ages, epoch[0])`; ships as `-7`.
    pub japanese_barracks_cost: i32,
    /// The same arm of `ObjectData::train_time@006508c0:120`–`133`: `t × 100
    /// / (k' + 100)`, `k' = −k × tier` when negative; ships as `-10`.
    pub japanese_barracks_speed: i32,
    /// `get_cost:254`–`257`: a unit trained at a Dock, Anchorage or
    /// Shipyard (`0x1b0`..`0x1b2`) by equality, `(100 − k) × cost / 100`;
    /// ships as `10`.
    pub japanese_ship_cost: i32,
    /// `train_time:134`–`138`: a unit of the Aircraft Carrier's lineage
    /// (`is(0x15f, 0)`) trains `t × 100 / (k + 100)`; ships as `33`.
    pub japanese_carrier_speed: i32,
    /// Wealth per thirty seconds from each worked Farm for the Egyptians —
    /// `BuildTypeData::calc_gather@00639e40:997`–`1005`: a building of type
    /// `0x1a1` with any gatherer, for a leader with tribe bonus 7, adds
    /// `EGYPTIAN_FARM_WEALTH × 16` to wealth, flat per farm (item 3332).
    /// Ships as `2`.
    pub egyptian_farm_wealth: i32,
    /// `INCA_WEALTH_PER_MINER` (`BuildTypeData::calc_gather@00639e40:850`–
    /// `856`): a mine's gatherers, after the cap, for a leader with tribe
    /// bonus 2, each add `INCA_WEALTH_PER_MINER × 16` to wealth, beside the
    /// metal they gather and outside the enhancer (item 3360). Ships as `10`;
    /// a negative value is `Leader::calc_gather`'s other arm (the whole
    /// metal rate copied to wealth), dead in a stock game and not modelled.
    pub inca_wealth_per_miner: i32,

    // ---- production ----
    /// Hundredths of a frame a training job advances per call. Ships as `1/1`,
    /// loads as 100, so one call is one frame. A debug knob, and the designers
    /// say so in the file.
    pub accel_train: i32,
    /// The same, for putting a building up.
    pub accel_construct: i32,
    /// The same, for research — and for the first one of a unit type, which is
    /// a research job.
    pub accel_research: i32,
    /// Percentage scale on every unit's base build time, before the ramp.
    /// Ships as `6/5`, so units take twenty percent longer than `JOB_TIME`.
    pub unit_rate_base: i32,
    /// Percentage scale on the per-unit build-time ramp term. Ships as `3/4`.
    pub unit_rate_progression: i32,
    /// Global multiplier on research *time*, as 8.8 fixed point, and the twin
    /// of `research_premium` on the cost side. Ships as `1/1` and is the
    /// identity; the per-unit `RESEARCH_PREMIUM_TIME` is where the doubling
    /// lives.
    pub research_tick_premium: i32,
    /// Percentage a queued item's price falls per science level, refunded in
    /// place while it waits.
    pub tech_science_discount: i32,
    /// Percentage a research job's time falls per science level above the
    /// tech's own.
    pub tech_science_speedup: i32,

    // ---- population ----
    /// The population cap by age, before the lobby's ceiling.
    pub pop_cap: [i32; 8],
    /// What one city adds to the cap. Ships as zero, so cities add nothing.
    pub village_pop: i32,
    /// Flat addition from the Colossus.
    pub colossus_pop_cap: i32,
    /// Percentage the Bantu add to their cap.
    pub bantu_pop_cap: i32,
    /// Percentage the Bantu add to the ceiling their cap is clamped by.
    pub bantu_final_pop_cap: i32,
    /// Percentage the peacock rare resource adds, after the clamp.
    pub peacocks_pop: i32,

    // ---- the tech tree ----
    // The nation and wonder powers the prerequisite predicates and the free-tech
    // cascades are gated on. Each is the `rules.xml` constant as loaded: non-zero
    // is on, and 2 means "and start with one" where the file says so. See
    // `docs/TECH.md`.
    /// Greeks: Knowledge without the Classical age.
    pub greek_knowledge_early: i32,
    /// Greeks: the University without its age (2: and start with one).
    pub greek_university_early: i32,
    /// Romans: towers and forts without their age, and the fort line without its non-age prerequisites.
    pub roman_fort_early: i32,
    /// Egyptians: the Granary early (2: and start with one).
    pub egyptian_granary_early: i32,
    /// French: the Lumber Mill early (2: and start with one).
    pub french_lumbermill_early: i32,
    /// Germans: Metal, the Mine and the Smelter without the Classical age.
    pub german_metal_early: i32,
    /// Germans: the Granary, Lumber Mill and Smelter early.
    pub german_buildings_early: i32,
    /// Koreans: the Temple early, and its techs free (2: and start with one).
    pub korean_temple_upgrades: i32,
    /// Egyptians: a wonder one age before its prerequisite.
    pub egyptian_wonders_early: i32,
    /// Germans: the agriculture, carpentry and metal lines one Science level early.
    pub german_industry_early: i32,
    /// Iroquois: governments one age early. Ships off.
    pub iroquois_govs_early: i32,
    /// Greeks: the starting knowledge stock arrives with the Classical age.
    pub greek_delay_knowledge: i32,
    /// Chinese: Herbal Lore and Medicine free with their prerequisite.
    pub chinese_herbal_lore: i32,
    /// Red Fort: the Fortification line free.
    pub red_fort_fortification: i32,
    /// Red Fort: the Tactics line free.
    pub red_fort_tactics: i32,
    /// Lakota: cavalry and armoured-car upgrades free.
    pub lakota_cav_upgrades: i32,
    /// `LAKOTA_CAV_DMG_BONUS`, 8.8: the share of a Sunkawakan's blow on a
    /// food, timber or metal building its owner takes as that good
    /// (`Object::do_damage@0064a480`, item 5045). The file's `1/3`,
    /// truncated to 85.
    pub lakota_cav_dmg_bonus: i32,
    /// Iroquois: scout upgrades free.
    pub iroquois_scout_upgrades: i32,
    /// Indians: elephant upgrades free.
    pub indians_elephant_upgrades: i32,
    /// Koreans: militia upgrades free.
    pub korean_militia_upgrades: i32,
    /// Koreans: the Taxation line free. Ships off.
    pub korean_temple_tax_upgrades: i32,
    /// Persians: the Taxation line free.
    pub persians_taxation: i32,
    /// Mongols: the Forage line free.
    pub mongol_free_forage: i32,
    /// Russians: the Allegiance line free.
    pub russian_attrition_upgrades: i32,
    /// Egyptians: the Agriculture line free.
    pub egyptian_granary_upgrades: i32,
    /// Romans: every Fort tech free.
    pub roman_fort_upgrades: i32,
    /// Hanging Gardens: the enhancer lines free. Ships off.
    pub hanging_gardens_upgrades: i32,
    /// French: the Carpentry line free.
    pub french_lumbermill_upgrades: i32,
    /// Chinese: the Literacy line free. Ships off.
    pub chinese_knowledge_upgrades: i32,
    /// Germans: the Metal line free. Ships off.
    pub german_metal_upgrades: i32,
    /// Germans: the industry lines free. Ships off.
    pub german_industry_upgrades: i32,
    /// Germans: heavy infantry upgrades free. Ships off.
    pub german_heavy_infantry: i32,
    /// British: archer upgrades free.
    pub british_archer_upgrades: i32,
    /// Spanish: scout upgrades free.
    pub spanish_scout_upgrades: i32,
    /// `GOODY_BOX`: the flat half of a goody box's pile (`docs/GOODY.md`
    /// §3). Written `25 resources` and read by `Constants::get_item`, so it
    /// arrives plain — not one of the `get_fraction` neighbours.
    pub goody_box: i32,
    /// `GOODY_BOX_AGE`: the per-level half, multiplied by the finder's
    /// **Science** library level and not by their age.
    pub goody_box_age: i32,
    /// `SPANISH_RUINS_BASE`: [`Tuning::goody_box`]'s replacement for a
    /// player with `has_tribe_bonus(9)`.
    pub spanish_ruins_base: i32,
    /// `SPANISH_RUINS`: [`Tuning::goody_box_age`]'s replacement, likewise.
    pub spanish_ruins: i32,
    /// Turks: siege upgrades free.
    pub turk_free_siege_upgrades: i32,
    /// Statue of Liberty: unit upgrades free.
    pub liberty_free_upgrades: i32,
    /// Colosseum: the Fortification line free. Ships off.
    pub colosseum_fort_upgrades: i32,
    /// Tikal: the Religion line free. Ships off.
    pub tikal_temple_upgrades: i32,
    /// Dutch: start one Commerce level up.
    pub dutch_free_commerce: i32,
    /// Russians: start one Civic level up.
    pub russian_free_civic: i32,
    /// Aztecs: start one Military level up.
    pub aztec_free_military: i32,
    /// Romans: start one Military level up.
    pub roman_free_military: i32,
    /// Americans: start one Science level up. Ships off.
    pub americans_free_science: i32,
    /// Persians: start with Despotism. Ships off.
    pub persians_despotism: i32,

    // ---- combat (`docs/COMBAT.md`) ----
    /// Percent per level of flank; the rear is one level, the sides two.
    pub flank_bonus: i32,
    /// A mounted attacker's flank bonus as a fraction of the base — consumed
    /// `>> 8`, so the shipped `40` is 40/256 of it.
    pub cavalry_flank_bonus: i32,
    /// The same for a VEHICLE attacker.
    pub vehicle_flank_bonus: i32,
    /// 8.8: damage to light, modern and musket infantry on rocky ground.
    pub rocky_modifier: i32,
    /// The focus-fire window, in frames.
    pub overkill_frames: i32,
    /// 8.8: a second ranged squad's damage inside the window.
    pub overkill_damage: i32,
    /// 8.8: damage to an entrenched unit from its front, or from splash.
    pub entrenchment_modifier: i32,
    /// 8.8: damage to a unit standing in a river.
    pub river_modifier: i32,
    /// 8.8: damage to a city by its original owner.
    pub recapture_city_modifier: i32,
    /// Height units per increment of the height bonus.
    pub height_increment: i32,
    /// Percent per increment.
    pub height_bonus: i32,
    /// The combat table's age bonus, percent, by age difference.
    pub one_age_down: i32,
    pub two_ages_down: i32,
    pub three_ages_down: i32,
    pub four_ages_down: i32,
    pub five_ages_down: i32,
    /// The calibration of target sizes for projectile scatter, position units.
    pub target_radius: i32,
    /// Percent less damage to the Red Fort from aircraft.
    pub red_fort_air_defense: i32,
    /// The Japanese barracks bonus; negative means "per age".
    pub japanese_damage: i32,
    /// Percent bonus for stable units against siege and supply.
    pub russian_cossack_damage: i32,
    /// Added to the damage of units under Wellington against factory units.
    pub wellington_siege_attack: i32,
    /// 8.8: entrenchment under Antipater.
    pub antipater_entrench_bonus: i32,
    /// Whether the Supercollider is immune to aircraft.
    pub super_immune: i32,
    /// How far, in tiles, an idle unit looks for something to attack.
    pub unit_respond_range: i32,
    /// The same in the DEFENSIVE stance.
    pub unit_defensive_respond_range: i32,
    /// The same for a guard.
    pub unit_guard_respond_range: i32,
    /// How far, in tiles, an idle citizen looks for a site to build (`find_build_spot`).
    pub unit_build_respond_range: i32,
    /// How far, in tiles, an idle citizen looks for a building to gather at (`find_gather_spot`).
    pub unit_gather_respond_range: i32,
    /// `AIRCRAFT_RESPOND_RANGE`, 10: a strike's leash is this × `0x100`
    /// from its patrol's point (`Unit::do_strafe`, `docs/ORDERS.md` §34.3).
    pub aircraft_respond_range: i32,
    /// `MAX_AIRCRAFT_PER_CARRIER`, 7: `ObjectData::num_aircraft_limit@
    /// 006454a0` on a unit of the Aircraft Carrier's lineage (`is(0x15f)`).
    pub max_aircraft_per_carrier: i32,
    /// `BOMBER_RESPOND_RANGE`, 12: `find_new_bomber_target`'s circle is
    /// this × `0xc0` round the point, and this × `0x3c0` its reach from
    /// the plane (`docs/ORDERS.md` §34.5).
    pub bomber_respond_range: i32,
    /// Percent of the base construction time for a player with no city yet — a nomad's first city. Ships as 300.
    pub capital_build_time: i32,
    /// Percent more hit points per `BUILDINGS_HP_n` tech held.
    pub building_hp_upgrade: i32,
    /// Percent more hit points for a non-defensive building per city level above the first.
    pub senate_hp_bonus: i32,
    /// Percent more hit points for a city with a temple, by temple level.
    pub temple_upgrade_hp: [i32; 5],
    /// Percent by which Tikal raises the temple hit-point bonus.
    pub tikal_temple_hp: i32,
    /// A city's radius in tiles at level one.
    pub city_center_radius: i32,
    /// Added to the radius per city level above one.
    pub city_center_pop_radius: i32,
    /// Added to the radius for the Indians.
    pub indians_city_radius: i32,
    /// Distinct completed building kinds a city needs, besides itself, to become a Large City.
    pub city_buildings: i32,
    /// `COMMANDO_MIN_DAMAGE`: the floor of a Sabotage blow on a building (`SpellType::cast_sabotage@006720e0`).
    pub commando_min_damage: i32,
    /// The same for a Major City.
    pub metro_buildings: i32,
    /// Minimum distance between cities, in tiles; a city at exactly this distance is refused.
    pub city_spacing: i32,
    /// Taken off the spacing once the placer holds ninety percent of the region.
    pub relax_city_spacing: i32,
    /// Tiles (read in cells, divided by four) within which a colonising city or fort must find open sea; zero disables the rule.
    pub first_city_near_coast: i32,
    /// Minimum distance from a fort to a friendly fort or city, in tiles.
    pub fort_spacing: i32,
    /// Minimum distance from a fort to an enemy city, in tiles.
    pub fort_to_enemy_city_spacing: i32,
    /// Farms a city may hold.
    pub farms_per_city_base: i32,
    /// Added per city level above one. Ships as zero.
    pub farms_per_city_level: i32,
    /// The Egyptian base instead.
    pub egyptian_farms_per_city_base: i32,
    /// Added to the Bantu city limit when the Civic level is non-zero.
    pub bantu_city_limit: i32,
    /// Added to the city limit by the Pyramids.
    pub pyramids_city_limit: i32,
    /// Percentage off a city's price for a Bantu leader (`get_cost`).
    pub bantu_city_cost: i32,
    /// Percentage off a city's price for a leader holding the Pyramids
    /// (`get_cost`).
    pub pyramids_city_discount: i32,
    /// Percentage off a wonder's price for an Egyptian leader (`get_cost`).
    pub egyptian_wonders: i32,
    /// `MARBLE_WONDER_COST` — percentage off a wonder's price for a leader
    /// holding Marble: `get_cost`'s wonder tail (`00665ced`), `rare` or
    /// `rare_conquest` bit 14, one `(100 − x) × cost / 100` before the
    /// Egyptian term (item 4849).
    pub marble_wonder_cost: i32,
    /// `VERSAILLES_KNOWLEDGE_COSTS` — percentage off every good but
    /// knowledge of an age, an epoch or a final for a leader holding
    /// Versailles: `get_cost`'s Versailles term (`0x666a2b`..`0x666aee`,
    /// `Constants +0x4dc`), one `(100 − x) × cost / 100` after the British
    /// taxation term and before Silver (item 4854). Ships as 50.
    pub versailles_knowledge_costs: i32,
    /// `VERSAILLES_AFFECTS_UNIVERSITY_UPGRADES` (`Constants +0x4f0`): a
    /// nonzero value lets the Versailles term reach the University line
    /// (`t − 0x267 <= 4`, Literacy through Supercomputers). Ships as 0.
    pub versailles_affects_university_upgrades: i32,
    /// `VERSAILLES_AFFECTS_MISC_UPGRADES` (`Constants +0x4f4`): a nonzero
    /// value lets the Versailles term reach any other type that is not an
    /// age, an epoch or a final. Ships as 0.
    pub versailles_affects_misc_upgrades: i32,
    /// Whether a Dutch fort may stand on unowned ground anywhere. Ships off.
    pub dutch_fort_placement: i32,
    /// Radius in tiles within which units and buildings are counted for a city capture.
    pub city_capture_radius: i32,
    /// Plunder on capture per city level above one.
    pub city_plunder_per_level: i32,
    /// Plunder floor for a first capital capture, paid in every usable good.
    pub capital_plunder: i32,
    /// Percent of a building's plunder value an enemy collects on its kill.
    pub plunder: i32,
    /// Percent bonus on plunder for an Aztec attacker.
    pub aztec_plunder: i32,
    /// Whole units of a good an Aztec kill pays per age (`ages + 1`):
    /// `Unit::plunder@00605b00`'s `aztec_slay_bonus` (`constants +0x56c`).
    pub aztec_slay_bonus: i32,
    /// The ceiling on that pay: `aztec_slay_cap` (`constants +0x570`).
    pub aztec_slay_cap: i32,
    /// Percent of plunder the Despot (or Spitamenes) adds as the hero cut.
    pub thedespot_plunder: i32,
    /// Whole units of a good The Despot (or Spitamenes) adds to a unit kill
    /// near him: `Unit::plunder@00605b00`'s `thedespot_unit_plunder`.
    pub thedespot_unit_plunder: i32,
    /// `GENERAL_PLUNDER` and `CARAVAN_PLUNDER`: the wealth a hero's, and a
    /// caravan's or supply wagon's, killer takes — `Unit::plunder@00605b00`'s
    /// base for `take_damage`'s `is(GENERAL)`/`is(CARA)`/`is(SUPPLYWAGON)`
    /// victims (item 3788, `docs/GOLDEN.md` §149.12).
    pub general_plunder: i32,
    pub caravan_plunder: i32,
    /// Whether a Russian victim receives the plunder of its own building.
    pub russian_plunder_steal: i32,
    /// Percent off a German mine's plunder value.
    pub german_mine_cost: i32,
    /// Percent off a Tikal owner's own temple's plunder value.
    pub tikal_temple_cost: i32,
    /// Frames a captured city takes to assimilate.
    pub assimilation_timer: i32,
    /// Percent bonus on a Turkish owner's elapsed assimilation time.
    pub turk_assimilate: i32,
    /// Percent bonus on the elapsed time when the founder retakes their own city.
    pub reassimilation: i32,
    /// How many frames of assimilation pass per frame with the Citizen in the city.
    pub thecitizen_assimilation_speed: i32,
    /// `THECITIZEN_ATTACK_BONUS`: the attack, in tenths of the stat's unit,
    /// a unit within one of its owner's Citizens' radii adds (`UnitData::
    /// attack@006103c0`, ×10 there).
    pub thecitizen_attack_bonus: i32,
    /// `THEMONARCH_CAV_ATTACK`: the attack, in tenths of the stat's unit, a
    /// Stable-trained unit within one of its owner's Monarchs' radii adds
    /// (`UnitData::attack@006103c0`, ×10 there).
    pub themonarch_cav_attack: i32,
    /// `THECITIZEN_ARMOR_BONUS`: the armour a unit with one of its owner's
    /// `THECITIZEN` (`0x164`, shipped as The Comrade) in reach adds, inside
    /// `UnitData::armor@00610160`'s rally arm.
    pub thecitizen_armor_bonus: i32,
    /// `THEMONARCH_CAV_ARMOR`: the armour a Stable-trained unit with one of
    /// its owner's Monarchs in reach adds, inside the same arm.
    pub themonarch_cav_armor: i32,
    /// `THESENATOR_BUILD_ARMOR`: the armour a building within one of its
    /// owner's Senators' reach adds, before `WallData::armor@0063fa60`'s
    /// unfinished halving.
    pub thesenator_build_armor: i32,
    /// Frames between a city's self-repair steps.
    pub city_heal_rate: i32,
    /// Whether Chinese cities are founded as Large Cities.
    pub chinese_large_cities: i32,
    /// `CHINESE_LARGE_CITY` (constants `+0x784`, beside the plural's
    /// `+0x788`): read by `Setup::build_cities@005ab910` alone, which
    /// converts the start's Small City to a Large City before its start
    /// when either flag is set (item 4436).
    pub chinese_large_city: i32,
    /// Percent faster Mayan construction.
    pub maya_building_speed: i32,
    /// Percent faster construction with Versailles. Ships as zero.
    pub versailles_building_speed: i32,
    /// Percent faster construction with the Tobacco rare.
    pub tobacco_building_speed: i32,
    /// Percent more a trade route is worth with the Spice rare —
    /// `Caravan::trade_value@0073d9d0`'s tail (`docs/CARAVAN.md` §4).
    /// Ships as `20%`.
    pub spice_caravan_income: i32,
    /// Percent more a trade route is worth to the nation whose power is
    /// the caravans' (`has_tribe_bonus(0x15)`), in the same function.
    pub indians_caravan: i32,
    /// Percent faster British ship creation — `ObjectData::train_time`'s
    /// British arm, on any type whose domain is the sea
    /// (`docs/PRODUCTION.md`, "The tail").
    pub british_ship_speed: i32,
    /// Percentage faster for a German leader's aircraft (`+0x218 == 2`) —
    /// `ObjectData::train_time`'s German arm, after the French.
    pub german_air_speed: i32,
    /// `ROMAN_LEGION_CHEAP` — percentage off a Roman leader's unit of the
    /// Legion's lineage (`is(0x84, 0)`), `TypeData::get_cost:306`–`311`.
    pub roman_legion_cheap: i32,
    /// `ROMAN_LEGION_FAST` — percentage faster for the same unit,
    /// `ObjectData::train_time@006508c0:208`–`213`, after the German arms.
    pub roman_legion_fast: i32,
    /// `DUTCH_SHIP_DISCOUNT` — percentage off a Dutch leader's sea-unit
    /// upgrade, `TypeData::get_cost@00664090:530`–`533` (the research arm,
    /// inside the Military-level discount's block).
    pub dutch_ship_discount: i32,
    /// `AMERICANS_UPGRADE_DISCOUNT` — percentage off an American leader's
    /// land-unit upgrade (`UnitTypeData +0x218 == 0`),
    /// `TypeData::get_cost@00664090:528`–`531`: the Dutch arm's twin, the
    /// step before it (item 3374).
    pub americans_upgrade_discount: i32,
    /// `WOOL_CITIZENS_COST` — percentage off a Citizen for a player holding
    /// Wool, `TypeData::get_cost@00664090` (the Citizen arms of the pre-ramp tail, both arms).
    pub wool_citizens_cost: i32,
    /// `TURK_CITIZEN` — percentage off a Turkish leader's Citizen,
    /// `get_cost`, the line after the wool one.
    pub turk_citizen: i32,
    /// `CHINESE_CITIZEN_CREATION` — percentage faster for a Chinese
    /// leader's citizen, merchant or caravan (`train_time@006508c0`, arm
    /// `0xe`, between the Japanese arms and the British).
    pub chinese_citizen_creation: i32,
    /// `CHINESE_CITIZEN_INSTANT` — nonzero makes that arm `return 1`.
    pub chinese_citizen_instant: i32,
    /// Percentage faster for a German leader's unit of the Fire Raft line
    /// (`is(0x14e, 0)`), the same arm's second test.
    pub german_submarine_speed: i32,
    /// Tiles added to the range of a British Tower-line or Fort-line
    /// building (`BuildTypeData::get_building_range@00639990`'s first
    /// block, `docs/GOLDEN.md` §59). Ships as `2 range increase`.
    pub british_tower_range: i32,
    /// `TOWER_FORT_LOS`: the tiles a finished Tower-line building's sight
    /// gains. `Wall::update_los@0063eeb0` reads it as `tower_fort_range[i +
    /// 3]` (`movb 0x1b4(%ecx,%eax,4)`), and `i` is 1..4, so the read runs
    /// off `TOWER_FORT_RANGE`'s four entries into this array's first four:
    /// indexed here by `i − 1` (`docs/VISION.md` §2.1, item 3543).
    pub tower_fort_los: [i32; 4],
    /// `FORT_UPGRADE_LOS`: the tiles a finished Fort-line building's sight
    /// gains. `Wall::update_los@0063eeb0` reads it as
    /// `fort_upgrade_range[get_fort_los + 4]`, and `get_fort_los` is 1..4,
    /// so the read runs off `FORT_UPGRADE_RANGE`'s five entries (`+0x180`)
    /// into this array's (`+0x194`): indexed here by the level − 1 (item
    /// 3631, `docs/AI.md` §330).
    pub fort_upgrade_los: [i32; 5],
    /// `TOWER_FORT_RANGE`: the tiles a Tower-line building's reach gains at
    /// `get_tower_fort_los`' level − 1 (`BuildTypeData::get_building_range@
    /// 00639990`'s tower arm, the leader's tech byte 8; item 3970,
    /// `docs/GOLDEN.md` §176).
    pub tower_fort_range: [i32; 4],
    /// `FORT_UPGRADE_RANGE`: the tiles a Fort-line building's reach gains at
    /// the highest `FORTRANGE2..4` held (the same function's fort arm).
    pub fort_upgrade_range: [i32; 5],
    /// `TEMPLE_UPGRADE_RANGE`: the tiles a templed city centre's reach gains
    /// at the highest `TEMPLERANGE2..4` held (`LeaderData::get_temple_range@
    /// 006db4a0`, read by `BuildData::max_range@0062e470`). Entry 0 is 1.
    pub temple_upgrade_range: [i32; 5],
    /// `COLOSSEUM_FORT_RANGE`: a Tower- or Fort-line building of a Colosseum
    /// holder (`get_building_range`'s first block). Ships as 0.
    pub colosseum_fort_range: i32,
    /// `ROMAN_FORT_RANGE`: a Roman Tower- or Fort-line building (both arms of
    /// `get_building_range`). Ships as 0.
    pub roman_fort_range: i32,
    /// `GENERAL_BUILDING_RANGE`: tiles a garrison building holding one of
    /// its owner's Generals adds (`BuildData::max_range`, both blocks).
    pub general_building_range: i32,
    /// `GENERAL_BUILDING_ATTACK`: the same building's attack term, times ten
    /// where it is read (`BuildData::attack@0062e610`).
    pub general_building_attack: i32,
    /// `OBSIDIAN_ARCHERS_ATTACK`: a garrison building of an Obsidian holder,
    /// times ten (`BuildData::attack`).
    pub obsidian_archers_attack: i32,
    /// `ANTIPATER_GARRISON_ATTACK_BONUS`: a garrison building holding
    /// Antipater (`0x169`, strict), times ten (`BuildData::attack`).
    pub antipater_garrison_attack_bonus: i32,
    /// `MAYA_GARRISON_ARROWS`: arrows a Mayan building adds to its type's
    /// `BASE_ARROWS` (`BuildData::get_base_garrison_arrows@0062e340`).
    pub maya_garrison_arrows: i32,
    /// Percent faster British creation of the Archers line. Ships as zero,
    /// so the arm is live and inert at once.
    pub british_archer_speed: i32,
    /// Percent faster British anti-air — the *unit* in
    /// `ObjectData::train_time` and the tower in `Wall::update_construct_time`
    /// read the same constant.
    pub british_aa_speed: i32,
    /// Percentage off a British leader's unit of the Anti-Aircraft Gun's
    /// lineage (`get_cost:283`–`289`, `is(0x119, 0)`).
    pub british_aa_cost: i32,
    /// `AMERICANS_AIRCRAFT` — percentage off an American leader's unit
    /// trained at the Airbase (`0x1bf`), then again off one of the Aircraft
    /// Carrier's or the Fighter Bomber's lineage (`get_cost:268`–`282`).
    pub americans_aircraft: i32,
    /// Percent faster Citizen creation with the Wool rare —
    /// `ObjectData::train_time@006508c0`'s tail, on a type whose `TypeIndex`
    /// is a Citizen (0x32, 0x33). Ships as 33 (`docs/AI.md` §184).
    pub wool_citizens_speed: i32,
    /// Percent faster training of a Barracks', Stable's or Dock's unit with
    /// the Cotton rare — `ObjectData::train_time@006508c0:268`–`273`, the
    /// trainer (`TypeData +0x40`) by equality against 0x1ab, 0x1ac and
    /// 0x1b0. Ships as 25 (`docs/AI.md` §256).
    pub cotton_creation_speed: i32,
    /// Percent faster training of a Stable's unit under `MONARCHY_1` and
    /// `MONARCHY_2` — `train_time`'s Monarchy arm. Both ship as 25
    /// (`docs/AI.md` §217).
    pub monarchy_unit_prod: [i32; 2],
    /// Percent faster training of a Siege Factory's, an Airbase's or a
    /// Dock's unit under `SOCIALISM_1`. Ships as 25 (`docs/AI.md` §217).
    pub socialism_unit_bonus: i32,
    /// Percent off a sea unit's price for a player holding Salmon
    /// (`TypeData::get_cost@00664090:673`–`677`). Ships as 20.
    pub salmon_naval_cost: i32,
    /// Percent faster Dutch fort construction. Ships as zero.
    pub dutch_fort_speed: i32,
    /// Percent faster Roman fort construction.
    pub roman_fort_speed: i32,
    /// Percent off a fort's or a Tower-line building's price for a Roman
    /// leader (`TypeData::get_cost@00664090`'s fort arm, `00665e55`..;
    /// `docs/AI.md` §263). Ships as 25.
    pub roman_fort_cost: i32,
    /// Percent off a fort's or a Tower-line building's price with the
    /// Colosseum held (`has_wonder(0x212)`, the same arm's first step).
    /// Ships as 20.
    pub colosseum_fort_cost: i32,
    /// Percent off a Tower-line building's price (`is(0x1b7, 0)`) for a
    /// Korean leader (`TypeData::get_cost@00664090:916`–`922`, between the
    /// wonder tail and the fort arm; `docs/AI.md` §283). Ships as 33.
    pub korean_tower_cost: i32,
    /// Percent off construction time in the Hanging Gardens' city. Ships as zero.
    pub hanging_gardens_build_time: i32,
    /// Percent off an industry technology's price — the food, timber and
    /// metal gathering lines — with the Hanging Gardens held
    /// (`get_cost@00664090:1270`–`1276`). Ships as 66.
    pub hanging_gardens_industry_discount: i32,
    /// Percent off an industry technology's price for a German leader, on
    /// the Hanging Gardens' predicate and after it
    /// (`get_cost@00664090:1277`–`1281`). Ships as 50.
    pub german_industry_discount: i32,
    /// Percent faster construction with the President nearby.
    pub thepresident_building_speed: i32,
    /// Percent faster unit training at a building with the President nearby
    /// (`ObjectData::train_time@006508c0:103`–`107`). Ships as 100.
    pub thepresident_unit_build_speed: i32,
    /// Whether the Iroquois' first senate is instant.
    pub iroquois_quick_senate: i32,

    // ---- `Build::activate`'s free units (`crate::cities::nations`) ----
    /// Whether a Nubian Market delivers a free caravan. Ships as zero, so
    /// the arm is live and inert at once.
    pub nubian_free_caravan: i32,

    // ---- `LeaderData::get_caravan_limit@006dca50`'s bonuses ----
    /// Caravans the Colossus adds to the limit (`has_wonder(0x20f)`).
    pub colossus_caravan: i32,
    /// Caravans Silk adds (`rare.ptr[0] & 0x20`, either mask).
    pub silk_caravan: i32,
    /// Caravans the Nubians add (`has_tribe_bonus(4)`).
    pub nubian_caravan_limit: i32,
    /// Scouts an Iroquois Barracks delivers.
    pub iroquois_free_scout: i32,
    /// Legions a Roman Barracks delivers per tier of the age ladder, and the
    /// cap on their product.
    pub roman_barracks_legion: i32,
    pub roman_max_legion: i32,
    /// The ladder the legion count is scaled by: the ages at which it
    /// reaches one, two and three.
    pub roman_age_for_1_legion: i32,
    pub roman_age_for_2_legions: i32,
    pub roman_age_for_3_legions: i32,
    /// The same ladder for a British Barracks' archers — but the tier **is**
    /// the count here, with neither multiplier nor cap.
    pub british_age_for_1_archer: i32,
    pub british_age_for_2_archers: i32,
    pub british_age_for_3_archers: i32,
    /// Light infantry an Aztec Barracks delivers per tier, and their cap.
    pub aztec_barracks_light: i32,
    pub aztec_max_light: i32,
    /// Siege engines a Turkish Siege Factory delivers.
    pub turk_free_siege: i32,
    /// `TURK_SIEGE_RANGE` — tiles a Turkish leader's siege unit adds to its
    /// range (`UnitData::max_range@0060fe90`'s siege arm, item 3380).
    pub turk_siege_range: i32,
    /// `TURK_SIEGE_LOS` — tiles a Turkish leader's siege unit adds to its
    /// sight (`Unit::update_los@0060e4d0`'s siege arm, item 3380).
    pub turk_siege_los: i32,
    /// Whether a French Siege Factory delivers a supply wagon, and a French
    /// fort a general.
    pub french_free_supply: i32,
    pub french_free_general: i32,
    /// Triremes a Spanish Dock delivers, before the Gunpowder age.
    pub spanish_free_trireme: i32,
    /// Light ships a Dutch Dock delivers.
    pub dutch_free_light_ship: i32,
    /// Fishermen a British Dock delivers. Ships as zero.
    pub british_free_fishermen: i32,
    /// Scholars an American University delivers, and bombers an American
    /// Airbase delivers once the Modern age is owned.
    pub americans_free_scholar: i32,
    pub americans_free_bomber: i32,
    /// Fighters a German Airbase delivers.
    pub german_free_fighter: i32,
    /// Cavalry a Mongol Stable delivers: `start` below Military level two,
    /// `free` at or above it, and `three_mil` as a floor past level two.
    pub mongol_start_cavalry: i32,
    pub mongol_free_cavalry: i32,
    pub mongol_three_mil_cavalry: i32,
    /// Citizens a Korean city delivers, indexed by the city count less one.
    pub korean_citizens: [i32; 9],
    /// Whether Korean builders and repairers ignore the under-attack penalty.
    pub korean_build_under_fire: i32,
    /// Percent off the Korean repair period.
    pub korean_repair: i32,
    /// `Setup::build_units@005aafc0`'s nation arms at the start (item
    /// 4186, `docs/START.md` §2 step 7): the Spaniards' extra scouts, the
    /// Greek scholars sent into the university (0 as shipped: the arm is
    /// inert), and the Americans' farms (`n − 3 + farms` on a Small Town,
    /// only past 3; 3 as shipped).
    pub spanish_extra_scout: i32,
    pub greek_start_scholars: i32,
    pub americans_starting_farms: i32,
    /// `Setup::build_civ_specific@005ab760`'s Iroquois arm (item 5388, arm
    /// b; `docs/START.md` §2 step 7): a Senate beside the starting city
    /// when it is not 0. 0 as shipped: the arm is inert.
    pub iroquois_senate: i32,
    /// Percent more hit points on every Mayan building.
    pub maya_building_hp: i32,
    /// Percent off a Mayan building's timber —
    /// `TypeData::get_cost@00664090:973`–`987`. Ships as `25% less wood`.
    pub maya_building_timber: i32,
    /// Percent more on Roman forts and towers. Ships as zero.
    pub roman_fort_hp: i32,
    /// Percent more on every building with the Taj Mahal.
    pub taj_building_hp: i32,
    /// Percent more on the other forts with the Red Fort.
    pub red_fort_fort_hps: i32,
    /// Percent more on a Nubian market.
    pub nubian_hit_points: i32,
    /// Percent more on a sea unit (`UnitTypeData +0x218 == 1`) or a Siege
    /// Factory's (`+0x40` 0x1ae or 0x1af) of a leader holding Copper —
    /// `Unit::update_hits@0060e930`'s first rare arm. Ships as 20 (item
    /// 4538: run1781's Fishermen `2/15`, 170 → 204 on 5695).
    pub copper_factory_hp: i32,
    /// Percent more on every unit of a leader holding Bananas —
    /// `Unit::update_hits@0060e930`'s second rare arm. Ships as 10.
    pub bananas_hp_bonus: i32,
    /// Percent more on an Iroquois Barracks unit that is armed or a Scout
    /// (`Unit::update_hits@0060e930`'s `has_tribe_bonus(0x12)` arm).
    pub iroquois_extra_hits: i32,
    /// Food a gatherer at an Iroquois timber site pays beside its timber,
    /// in whole units (`BuildTypeData::calc_gather@00639e40`'s
    /// `has_tribe_bonus(0x12)` food arm, [`crate::economy::iroquois_food`]).
    pub iroquois_food: i32,
    /// **The Dutch** (`has_tribe_bonus(0x16)`), item 3329. Hit points a
    /// Dutch merchant, fur trapper, caravan or supply unit gains per age
    /// (`Unit::update_hits@0060e930`'s `0060eab4` arm).
    pub dutch_hp_bonus: i32,
    /// Attack (× 10) and armour the same kinds gain per age
    /// (`ObjectData::attack@006469f0`, `ObjectData::armor@00647db0`).
    pub dutch_attack_bonus: i32,
    /// An attack (x 10) that **replaces** a caravan's own when its owner
    /// holds `CARAVAN_ATTACK_BONUS` (`ObjectData::attack@006469f0`, item
    /// 3387). `2 attack` in the file.
    pub caravan_attack_bonus: i32,
    /// Percent of a stockpile past its starting grant that a Dutch leader
    /// earns as interest each rate period, every good but knowledge
    /// (`Leader::do_gather@006ce450:117`–`147`).
    pub dutch_interest: i32,
    /// How far past the commerce cap the interest may carry the rate, in
    /// whole resources (`"50 over econ cap"`).
    pub dutch_interest_cap: i32,
    /// Percent added to a Nubian merchant's rare on friendly ground
    /// (`LeaderData::calc_rare@006e08d0`'s `Constants +0x5bc`, `NUBIAN_RARE`).
    pub nubian_rare: i32,
    /// Garrison slots a tower gains per fort-garrison tech level.
    pub tower_garrison_upgrade: i32,
    /// The same for a fort.
    pub fort_garrison_upgrade: i32,
    /// Frames between garrison heal steps, by heal tech level.
    pub unit_heal_rate: [i32; 4],
    /// Frames between an aircraft's heal steps inside its base, by heal
    /// tech level (`constants +0xc00`; `Unit::process`'s air arm, item 3961).
    pub aircraft_heal_rate: [i32; 4],
    /// Frames between the Iroquois heal's steps — a standing land unit on
    /// an ally's ground (`Unit::process_healing@005e0670:118-147`,
    /// [`crate::Sim::iroquois_heal`]), by heal tech level.
    pub iroquois_heal_rate: [i32; 4],
    /// Frames between the civilian heal's steps — a citizen, caravan,
    /// merchant or fisherman on an ally's ground (`crate::units::heal`). Zero
    /// means never.
    pub civilian_heal_rate: i32,
    /// Percent faster the garrison heal runs in, or with, the Red Fort.
    pub red_fort_heal: i32,
    /// Position units: the near edge of the exit ring a unit leaving a building lands on, beyond the footprint. `3/2 tile`.
    pub unit_train_distance: i32,
    /// Position units: the far edge of that ring. `5/2 tile`.
    pub unit_train_max_distance: i32,
    /// Position units: the same pair for a unit whose **domain is the
    /// sea** — `Unit::come_out@00617c10`'s other arm (`6183dd`), which
    /// also adds the type's own `big_radius`. `3/2 tile`.
    pub boat_train_distance: i32,
    /// Position units: the far edge of a boat's exit ring. `8 tiles`, more
    /// than three times a land unit's, because a dock's water may be.
    pub boat_train_max_distance: i32,
    /// Position units: how near a sea unit that is no transport stands to
    /// be adjacent to a building (`Object::adjacent_to@00651f40`, the
    /// constants' `+0x94`; `0x180` more for a `coll_size` under 4).
    /// `3 tile`.
    pub boat_garrison_max_distance: i32,
    /// Position units: how far from a boarding unit `cast_transport` looks
    /// for the water its transport is born on (`docs/TRANSPORT.md` §6).
    /// `3/1 tile`.
    pub unit_board_distance: i32,
    /// Position units: how far past its own `block_radius` a passenger put
    /// ashore looks for its spot, swept from the boat's own heading
    /// (`docs/TRANSPORT.md` §6.4). `3/1 tile`, the same as the boarding
    /// distance and a different constant.
    pub unit_disembark_distance: i32,
    /// An aircraft's refill inside its base, `mana_burn` down this much a
    /// frame (`Unit::process@00610bc0`'s air arm, `docs/ORDERS.md` §38).
    /// `2 craft per frame`.
    pub air_unit_mana_recharge: i32,
    /// A decoy's life: `Unit::process@00610bc0` closes a copy whose
    /// `mana_burn`, its age, reaches `(general_upgrade + 2) × DECOY_TIME
    /// / 2` (`docs/GOLDEN.md` §48). `2500 frames`.
    pub decoy_time: i32,
    /// Whether Lakota razing is charged — when non-zero, a Lakota disband refunds in full and a Lakota kill of its own building plunders nothing.
    pub lakota_raze_price: i32,
    /// `DISBAND_CITY_RATE`: a city's disband takes this percent of its own
    /// train time (`ObjectData::train_time@006508c0:51`). `400%`.
    pub disband_city_rate: i32,
    /// `DISBAND_SENATE_RATE`: the same for a Senate. `1600%`.
    pub disband_senate_rate: i32,
    /// `LAKOTA_RAZE_SPEED`: the same for any Lakota disband. `100%`.
    pub lakota_raze_speed: i32,
    /// `TIMER_REFRESH_RATIO`: every this many frames a stopped victory
    /// timer's negative stamp gains one (`Leader::process@006b88b0`). The
    /// file writes `5 seconds with timer off removes 1 second from clock`
    /// and `Constants::get_item` reads the leading number.
    pub timer_refresh_ratio: i32,
    /// `POPWIN_TIMER`: the territory victory's clock, in frames before the
    /// map-size scaling of `Game::popwin_timer@005944b0`. `3600 frames`.
    pub popwin_timer: i32,
    /// `RETAKE_CAPITAL`: the lost capital's countdown, in frames before the
    /// map-size scaling of `Game::retake_capital@00594530` and the loss's
    /// 8.8 modifier (`docs/LEADERS.md` §11). `3600 frames`.
    pub retake_capital: i32,
    /// `WONDER_TIMER`: the wonder victory's clock, in frames before the
    /// map-size scaling of `Game::wonder_timer@005944f0`
    /// (`docs/LEADERS.md` §10.2). `4500 frames`.
    pub wonder_timer: i32,
    /// `BASE_TRIBUTE`: the percentage of a gift that gets through,
    /// `LeaderData::scale_tribute@006d5240`'s constant term, loaded whole
    /// by `Constants::init@00569a90`'s `get_item` (`docs/LEADERS.md` §8.2).
    /// `51% of gift gets through`.
    pub base_tribute: i32,
    /// `COMMERCE_TRIBUTE`: the percentage more per Commerce level, the
    /// giver's `epoch[2]` its multiplier in `scale_tribute`. `7% additional
    /// gift gets through`.
    pub commerce_tribute: i32,
}

impl Tuning {
    /// `AMERICANS_MARINE_ENTRENCH` as `Constants::init@00569a90:1825`
    /// stores it, `x − x / 15 + 2`: the shipped 5 is an idle count of 7.
    pub const fn marine_entrench_idle(&self) -> i32 {
        let x = self.americans_marine_entrench;
        x - x / 15 + 2
    }

    /// The values Rise of Nations ships.
    ///
    /// Two of these are not read straight off a constant. `red_fort_borders`
    /// is a literal `4` in the original's territory pass with no constant
    /// behind it. `tikal_temple_borders` is the field the symbols resolve as
    /// `tikal_temple_hp`; by position in the shipped file the designers' name
    /// for that slot is `TIKAL_TEMPLE_BORDERS`, and since both are 50 the
    /// shipped behaviour is the same under either reading.
    pub const RON: Tuning = Tuning {
        attrition: 48,
        peace_attrition: 8,
        assassin_attrition: 8,
        attrition_improved: [1, 2, 4, 8],
        attrition_upgrade: [25, 50, 75, 100],
        siege_attrition: 50,
        militia_attrition: 300,
        attrition_aged_up: 25,
        colosseum_attrition: 50,
        russian_attrition: 100,
        ctw_attrition: 50,
        ctw_wonder_min_civics: 4,
        kremlin_attrition: 100,
        liberty_attrition: 100,
        mongol_attrition: 50,
        titanium_attrition: 50,

        territory_base: 24,
        territory_num: 11,
        territory_den: 5,
        territory_limit_base: 44,
        territory_limit_civic: 4,
        territory_limit_city: 4,
        city_territory_multiplier: 4,
        fort_territory_multiplier: 4,
        capital_territory_bonus: 6,
        city_upgrade_terr: [0, 3, 6],
        fort_upgrade_terr: [2, 4, 6, 9],
        temple_upgrade_terr: [2, 4, 6, 9, 12],
        civic_upgrade_terr: [0, 1, 2, 4, 6, 8, 11, 14],
        colosseum_territory_bonus: 3,
        colosseum_fort_borders: 0,
        eiffel_tower_territory_bonus: 6,
        gems_territory_bonus: 2,
        roman_fort_borders: 3,
        russian_borders: 0,
        russian_borders_per_age: 1,
        tikal_temple_borders: 50,
        red_fort_borders: 4,

        supply_radius: 14,
        supply_radius_upgrade: 2,
        supply_hp_upgrade: [0, 20, 40, 60],
        spy_upgrade_hp: [15, 45, 90, 150],
        spy_upgrade_los: 2,
        spy_bribe_upgrade_range: 2,
        spy_informer_upgrade_range: 3,
        general_upgrade_los: 2,
        terra_cotta_range: 0,
        terra_cotta_free: 30,
        terra_cotta_delay: 7,
        kremlin_spy: 30,
        gov_hero_respawn: 30,
        general_radius: 6,
        general_rally_armor: 2,
        parmenio_radius_adjust: 384,
        parmenio_ambush_time: 768,
        wellington_radius: 200,
        kutosov_radius: 300,
        mil_patriot_radius_bonus: 3,
        econ_patriot_radius_bonus: 1,
        theceo_unit_range: 2,
        theceo_unit_los: 2,
        theceo_production_bonus: 50,
        forced_march_speed: 42,
        alexander_forced_march_speed: 384,
        iroquois_spear_speed: [1, 1, 1, 1],
        supply_heal_rate: 0,
        french_supply_heal_rate: 20,
        french_special_craft: 0,
        french_entrench: 100,
        antipater_entrench_rate: 128,
        memnon_regen_rate: 512,
        porus_decoys: 512,
        kutosov_decoys: 300,
        versailles_supply_heal_rate: 20,
        artillery_under_attack_fires_slowly: 1,

        unit_turn_speed: 256,
        unit_pack_turn_bonus: 2,

        gather_rate: 450,
        starting_goods: [200, 200, 100, 100, 100, 100],
        persians_bonus_food: 50,
        basic_gather: [0, 0, 0, 0, 0, 0],
        city_gather: [10, 10, 0, 0, 0, 0],
        forbidden_city_gather: 25,
        forbidden_city_base_gather: 50,
        roman_city_gather: 10,
        german_city_gather: 5,
        peasant_rate: 2560,
        oil_rate: 8960,
        scholar_rate: [1280, 1792, 2560, 3840, 5120, 6400],
        fishermen_bonus: [0, 50, 100, 200, 200],
        merchants_bonus: [100, 120, 150, 200, 300],
        whales_ships_move: 20,
        granary_bonus: [20, 50, 100, 200, 250],
        lumbermill_bonus: [20, 50, 100, 200, 250],
        smelter_bonus: [50, 100, 150, 200, 250],
        refinery_bonus: 33,
        capitalism_oil_prod: 100,
        capitalism_oil_gift: 500,
        village_taxes: 0,
        building_taxes: 0,
        market_taxes: 10,
        market_basement: 10,
        market_equilibrium: 65,
        market_supply_demand: 3,
        nubian_market_prices: 20,
        amber_market: 10,
        nubian_merchants: 10,
        incense_temple_research: 25,
        super_buy: 125,
        super_sell: 50,
        russian_communism: 0,
        russian_oil: 20,
        russian_spy_cost: 50,
        market_min_variance: 2,
        market_min_trend: 8,
        market_trend_range: 16,
        market_cycle_rate: 1,
        nuke_embargo_base: 900,
        nuke_embargo_nation: 900,
        nuke_embargo_world: 0,
        armageddon: 4,
        armageddon_per_nation: 1,
        armageddon_per_team: 2,
        temple_taxes: 0,
        village_literacy: 0,
        university_literacy: 10,
        library_literacy: 0,
        territory_taxes: [0, 50, 100, 200, 300],
        commerce_cap: [70, 100, 150, 200, 260, 320, 400, 500],
        british_commerce: 25,
        british_taxation: 100,
        mongol_nomadic_food: 1,
        lakota_food: 4,
        americans_barracks_gather: 2,
        mongol_stable_speed: 20,
        mongol_stable_cost: 10,
        british_taxation_discount: 50,
        democracy_tech_bonus: [20, 20],
        furs_military: 25,
        despotism_military_cheaper: [15, 15, 15],
        turk_military_cheap: 33,
        dye_civic_commerce: 25,
        persians_civic_discount: 30,
        silk_commerce: 25,
        dutch_commerce_discount: 10,
        papyrus_science_military: 25,
        chinese_science_discount: 20,
        americans_science_discount: 0,
        silver_age_cost: 15,
        bison_granary_cost: 33,
        sugar_food_cost: 10,
        coal_timber_cost: 25,
        gold_wealth_cost: 10,
        iron_metal_cost: 10,
        gypsum_cost: 10,
        egyptian_food_commerce: 10,
        french_timber_commerce: 10,
        french_siege_move: 20,
        french_siege_cost: 15,
        french_siege_speed: 25,
        spy_general_cost: 50,
        german_submarine_cost: 25,
        versailles_units_move: 25,
        bantu_units_move: 25,
        americans_marine_hp_bonus: 70,
        americans_marine_speed_bonus: 2,
        americans_marine_entrench: 5,
        french_woodies: 1,
        river_resource_value: 2,
        inca_wealth_cap: 33,
        diamonds_commerce: 10,
        inca_refund: 25,
        republic_commerce_bonus: [50, 50, 50],
        pyramids_commerce: 50,
        colossus_commerce: 50,
        taj_wealth_commerce: 300,
        eiffel_oil_commerce: 200,
        kremlin_commerce: 200,
        tikal_timber_commerce: 100,
        angkor_metal_commerce: 100,
        pyramids_food: 20,
        colossus_wealth: 30,
        hanging_gardens_knowledge: 50,
        angkor_metal: 50,
        taj_wealth: 100,
        eiffel_oil: 100,
        tikal_timber: 50,
        global_prosperity: 25,
        food_bonus_for_farm: 20,
        timber_bonus_per_wood_slot: 5,
        knowledge_bonus_for_university: 25,
        metal_bonus_per_mine_slot: 5,
        oil_bonus_for_well: 50,
        german_completion_bonus: 50,

        unit_cost_factor: 10,
        build_cost_factor: 10,
        tech_cost_factor: 10,
        spell_cost_factor: 10,
        build_support_factor: 1,
        unit_scholar_ramp_max: 2000,
        unit_worker_ramp_max: 500,
        unit_other_civilian_ramp_max: 200,
        unit_military_ramp_max: 125,
        maize_ramping_bonus: 50,
        unit_refit_max_cost: 40,
        research_premium: 256,
        ramp_final: 50,
        tech_age_behind_discount: 10,
        tech_age_behind_knowledge_discount: 20,
        tech_color_behind_discount: 10,
        tech_color_behind_knowledge_discount: 20,
        military_unit_discount: 5,
        military_upgrade_discount: 10,
        horses_stable_cost: 15,
        troops_upgrade_los: 2,
        rubber_autoplant_cost: 15,
        sulphur_siege_cost: 20,
        wine_unit_upgrades: 20,
        uranium_nuke_cost: 5,
        angkor_ships: 25,
        terra_cotta_cost: 0,
        aluminum_air_cost: 15,
        aluminum_air_speed: 25,
        space_air_cost: 50,
        liberty_bombers: 33,
        liberty_missiles: 0,
        liberty_air_defense: 33,
        liberty_units: 0,
        porcelain_ships: 50,
        porcelain_market: 300,
        porcelain_rare: 200,
        space_air_speed: 100,
        uranium_nuke_speed: 10,
        relics_research_speed: 33,
        greek_research_speed: 100,
        greek_research_cost: 10,
        greek_library_cost: 66,
        japanese_farms_cheaper: 50,
        indians_elephant_cost: 15,
        japanese_fishing_boats: 25,
        japanese_barracks_cost: -7,
        japanese_barracks_speed: -10,
        japanese_ship_cost: 10,
        japanese_carrier_speed: 33,
        egyptian_farm_wealth: 2,
        inca_wealth_per_miner: 10,

        accel_train: 100,
        accel_construct: 100,
        accel_research: 100,
        unit_rate_base: 120,
        unit_rate_progression: 75,
        research_tick_premium: 256,
        tech_science_discount: 10,
        tech_science_speedup: 10,

        pop_cap: [25, 50, 75, 100, 125, 150, 175, 200],
        village_pop: 0,
        colossus_pop_cap: 50,
        bantu_pop_cap: 100,
        bantu_final_pop_cap: 25,
        peacocks_pop: 10,

        greek_knowledge_early: 1,
        greek_university_early: 2,
        roman_fort_early: 1,
        egyptian_granary_early: 2,
        french_lumbermill_early: 2,
        german_metal_early: 0,
        german_buildings_early: 1,
        korean_temple_upgrades: 2,
        egyptian_wonders_early: 1,
        german_industry_early: 1,
        iroquois_govs_early: 0,
        greek_delay_knowledge: 1,
        chinese_herbal_lore: 1,
        red_fort_fortification: 1,
        red_fort_tactics: 1,
        lakota_cav_upgrades: 1,
        lakota_cav_dmg_bonus: 85,
        iroquois_scout_upgrades: 1,
        indians_elephant_upgrades: 1,
        korean_militia_upgrades: 1,
        korean_temple_tax_upgrades: 0,
        persians_taxation: 1,
        mongol_free_forage: 1,
        russian_attrition_upgrades: 1,
        egyptian_granary_upgrades: 1,
        roman_fort_upgrades: 1,
        hanging_gardens_upgrades: 0,
        french_lumbermill_upgrades: 1,
        chinese_knowledge_upgrades: 0,
        german_metal_upgrades: 0,
        german_industry_upgrades: 0,
        german_heavy_infantry: 0,
        british_archer_upgrades: 1,
        spanish_scout_upgrades: 1,
        goody_box: 25,
        goody_box_age: 25,
        spanish_ruins_base: 30,
        spanish_ruins: 26,
        turk_free_siege_upgrades: 1,
        liberty_free_upgrades: 1,
        colosseum_fort_upgrades: 0,
        tikal_temple_upgrades: 0,
        dutch_free_commerce: 1,
        russian_free_civic: 1,
        aztec_free_military: 1,
        roman_free_military: 1,
        americans_free_science: 0,
        persians_despotism: 0,
        flank_bonus: 50,
        cavalry_flank_bonus: 40,
        vehicle_flank_bonus: 33,
        rocky_modifier: 170,
        overkill_frames: 30,
        overkill_damage: 85,
        entrenchment_modifier: 170,
        river_modifier: 512,
        recapture_city_modifier: 512,
        height_increment: 200,
        height_bonus: 10,
        one_age_down: 15,
        two_ages_down: 20,
        three_ages_down: 50,
        four_ages_down: 60,
        five_ages_down: 70,
        target_radius: 96,
        red_fort_air_defense: 33,
        japanese_damage: -5,
        russian_cossack_damage: 25,
        wellington_siege_attack: 1,
        antipater_entrench_bonus: 204,
        super_immune: 0,
        unit_respond_range: 12,
        unit_defensive_respond_range: 4,
        unit_guard_respond_range: 8,
        unit_build_respond_range: 12,
        unit_gather_respond_range: 32,
        aircraft_respond_range: 10,
        max_aircraft_per_carrier: 7,
        bomber_respond_range: 12,
        capital_build_time: 300,
        building_hp_upgrade: 10,
        senate_hp_bonus: 35,
        temple_upgrade_hp: [25, 50, 100, 150, 200],
        tikal_temple_hp: 50,
        city_center_radius: 20,
        city_center_pop_radius: 4,
        indians_city_radius: 4,
        city_buildings: 5,
        commando_min_damage: 200,
        metro_buildings: 9,
        city_spacing: 24,
        relax_city_spacing: 6,
        first_city_near_coast: 16,
        fort_spacing: 12,
        fort_to_enemy_city_spacing: 32,
        farms_per_city_base: 5,
        farms_per_city_level: 0,
        egyptian_farms_per_city_base: 7,
        bantu_city_limit: 1,
        pyramids_city_limit: 1,
        bantu_city_cost: 75,
        pyramids_city_discount: 33,
        egyptian_wonders: 25,
        marble_wonder_cost: 10,
        versailles_knowledge_costs: 50,
        versailles_affects_university_upgrades: 0,
        versailles_affects_misc_upgrades: 0,
        dutch_fort_placement: 0,
        city_capture_radius: 10,
        city_plunder_per_level: 100,
        capital_plunder: 500,
        plunder: 100,
        aztec_plunder: 100,
        aztec_slay_bonus: 15,
        aztec_slay_cap: 60,
        thedespot_plunder: 100,
        thedespot_unit_plunder: 15,
        general_plunder: 100,
        caravan_plunder: 50,
        russian_plunder_steal: 1,
        german_mine_cost: 0,
        tikal_temple_cost: 0,
        assimilation_timer: 2000,
        turk_assimilate: 200,
        reassimilation: 300,
        thecitizen_assimilation_speed: 4,
        thecitizen_attack_bonus: 2,
        themonarch_cav_attack: 2,
        thecitizen_armor_bonus: 2,
        themonarch_cav_armor: 2,
        thesenator_build_armor: 5,
        city_heal_rate: 4,
        chinese_large_cities: 1,
        chinese_large_city: 1,
        maya_building_speed: 20,
        versailles_building_speed: 0,
        tobacco_building_speed: 10,
        spice_caravan_income: 20,
        indians_caravan: 15,
        british_ship_speed: 33,
        german_air_speed: 33,
        roman_legion_cheap: 10,
        roman_legion_fast: 10,
        dutch_ship_discount: 10,
        americans_upgrade_discount: 25,
        wool_citizens_cost: 15,
        turk_citizen: 33,
        chinese_citizen_creation: 100,
        chinese_citizen_instant: 1,
        german_submarine_speed: 33,
        british_tower_range: 2,
        tower_fort_los: [0, 2, 4, 6],
        fort_upgrade_los: [0, 2, 4, 6, 8],
        tower_fort_range: [0, 1, 2, 3],
        fort_upgrade_range: [0, 1, 2, 3, 4],
        temple_upgrade_range: [1, 2, 3, 4, 5],
        colosseum_fort_range: 0,
        roman_fort_range: 0,
        general_building_range: 1,
        general_building_attack: 1,
        obsidian_archers_attack: 1,
        antipater_garrison_attack_bonus: 3,
        maya_garrison_arrows: 1,
        british_archer_speed: 0,
        british_aa_speed: 33,
        british_aa_cost: 25,
        americans_aircraft: 20,
        wool_citizens_speed: 33,
        cotton_creation_speed: 25,
        monarchy_unit_prod: [25, 25],
        socialism_unit_bonus: 25,
        salmon_naval_cost: 20,
        dutch_fort_speed: 0,
        roman_fort_speed: 50,
        roman_fort_cost: 25,
        colosseum_fort_cost: 20,
        korean_tower_cost: 33,
        hanging_gardens_build_time: 0,
        hanging_gardens_industry_discount: 66,
        german_industry_discount: 50,
        thepresident_building_speed: 33,
        thepresident_unit_build_speed: 100,
        iroquois_quick_senate: 1,
        nubian_free_caravan: 0,
        colossus_caravan: 0,
        silk_caravan: 0,
        nubian_caravan_limit: 1,
        iroquois_free_scout: 1,
        roman_barracks_legion: 1,
        roman_max_legion: 3,
        roman_age_for_1_legion: 1,
        roman_age_for_2_legions: 3,
        roman_age_for_3_legions: 5,
        british_age_for_1_archer: 0,
        british_age_for_2_archers: 2,
        british_age_for_3_archers: 3,
        aztec_barracks_light: 1,
        aztec_max_light: 3,
        turk_free_siege: 2,
        turk_siege_range: 3,
        turk_siege_los: 3,
        french_free_supply: 1,
        french_free_general: 1,
        spanish_free_trireme: 1,
        dutch_free_light_ship: 1,
        british_free_fishermen: 0,
        americans_free_scholar: 1,
        americans_free_bomber: 1,
        german_free_fighter: 2,
        mongol_start_cavalry: 1,
        mongol_free_cavalry: 2,
        mongol_three_mil_cavalry: 3,
        korean_citizens: [1, 3, 5, 5, 5, 5, 5, 5, 5],
        korean_build_under_fire: 1,
        korean_repair: 50,
        spanish_extra_scout: 1,
        greek_start_scholars: 0,
        americans_starting_farms: 3,
        iroquois_senate: 0,
        maya_building_hp: 25,
        maya_building_timber: 25,
        roman_fort_hp: 0,
        taj_building_hp: 100,
        red_fort_fort_hps: 33,
        nubian_hit_points: 50,
        copper_factory_hp: 20,
        bananas_hp_bonus: 10,
        iroquois_extra_hits: 5,
        iroquois_food: 2,
        dutch_hp_bonus: 10,
        dutch_attack_bonus: 1,
        caravan_attack_bonus: 20,
        dutch_interest: 5,
        dutch_interest_cap: 50,
        nubian_rare: 50,
        tower_garrison_upgrade: 2,
        fort_garrison_upgrade: 5,
        unit_heal_rate: [20, 15, 10, 5],
        aircraft_heal_rate: [20, 16, 12, 8],
        iroquois_heal_rate: [20, 15, 10, 5],
        civilian_heal_rate: 45,
        red_fort_heal: 500,
        unit_train_distance: 288,
        unit_train_max_distance: 480,
        boat_train_distance: 288,
        boat_train_max_distance: 1536,
        boat_garrison_max_distance: 576,
        unit_board_distance: 576,
        unit_disembark_distance: 576,
        air_unit_mana_recharge: 2,
        decoy_time: 2500,
        lakota_raze_price: 0,
        disband_city_rate: 400,
        disband_senate_rate: 1600,
        lakota_raze_speed: 100,
        timer_refresh_ratio: 5,
        popwin_timer: 3600,
        retake_capital: 3600,
        wonder_timer: 4500,
        base_tribute: 51,
        commerce_tribute: 7,
    };

    /// Every value in [`Tuning::RON`] that comes from a named constant in
    /// `rules.xml`, paired with the name the shipped file gives it.
    ///
    /// This is what lets a tool re-derive [`Tuning::RON`] from a real install
    /// and report a drift, rather than us asserting numbers into the void. The
    /// two entries with no constant behind them are absent by design.
    pub const fn ron_slots() -> &'static [(&'static str, Slot)] {
        const T: Tuning = Tuning::RON;
        &[
            ("ATTRITION", Slot::Value(T.attrition)),
            ("PEACE_ATTRITION", Slot::Value(T.peace_attrition)),
            ("ASSASSIN_ATTRITION", Slot::Value(T.assassin_attrition)),
            ("SIEGE_ATTRITION", Slot::Value(T.siege_attrition)),
            ("MILITIA_ATTRITION", Slot::Value(T.militia_attrition)),
            ("ATTRITION_AGED_UP", Slot::Value(T.attrition_aged_up)),
            ("COLOSSEUM_ATTRITION", Slot::Value(T.colosseum_attrition)),
            ("RUSSIAN_ATTRITION", Slot::Value(T.russian_attrition)),
            ("CTW_ATTRITION", Slot::Value(T.ctw_attrition)),
            (
                "CTW_WONDER_MIN_CIVICS",
                Slot::Value(T.ctw_wonder_min_civics),
            ),
            ("KREMLIN_ATTRITION", Slot::Value(T.kremlin_attrition)),
            ("LIBERTY_ATTRITION", Slot::Value(T.liberty_attrition)),
            ("MONGOL_ATTRITION", Slot::Value(T.mongol_attrition)),
            ("TITANIUM_ATTRITION", Slot::Value(T.titanium_attrition)),
            ("TERRITORY_BASE", Slot::Value(T.territory_base)),
            ("TERRITORY_NUM", Slot::Value(T.territory_num)),
            ("TERRITORY_DEN", Slot::Value(T.territory_den)),
            ("TERRITORY_LIMIT_BASE", Slot::Value(T.territory_limit_base)),
            (
                "TERRITORY_LIMIT_CIVIC",
                Slot::Value(T.territory_limit_civic),
            ),
            ("TERRITORY_LIMIT_CITY", Slot::Value(T.territory_limit_city)),
            (
                "CITY_TERRITORY_MULTIPLIER",
                Slot::Value(T.city_territory_multiplier),
            ),
            (
                "FORT_TERRITORY_MULTIPLIER",
                Slot::Value(T.fort_territory_multiplier),
            ),
            (
                "CAPITAL_TERRITORY_BONUS",
                Slot::Value(T.capital_territory_bonus),
            ),
            (
                "COLOSSEUM_TERRITORY_BONUS",
                Slot::Value(T.colosseum_territory_bonus),
            ),
            (
                "COLOSSEUM_FORT_BORDERS",
                Slot::Value(T.colosseum_fort_borders),
            ),
            (
                "EIFFEL_TOWER_TERRITORY_BONUS",
                Slot::Value(T.eiffel_tower_territory_bonus),
            ),
            ("GEMS_TERRITORY_BONUS", Slot::Value(T.gems_territory_bonus)),
            ("ROMAN_FORT_BORDERS", Slot::Value(T.roman_fort_borders)),
            ("RUSSIAN_BORDERS", Slot::Value(T.russian_borders)),
            (
                "RUSSIAN_BORDERS_PER_AGE",
                Slot::Value(T.russian_borders_per_age),
            ),
            ("TIKAL_TEMPLE_BORDERS", Slot::Value(T.tikal_temple_borders)),
            ("ATTRITION_IMPROVED", Slot::Entries(&T.attrition_improved)),
            ("TOWER_FORT_LOS", Slot::Entries(&T.tower_fort_los)),
            ("FORT_UPGRADE_LOS", Slot::Entries(&T.fort_upgrade_los)),
            ("TOWER_FORT_RANGE", Slot::Entries(&T.tower_fort_range)),
            ("FORT_UPGRADE_RANGE", Slot::Entries(&T.fort_upgrade_range)),
            (
                "TEMPLE_UPGRADE_RANGE",
                Slot::Entries(&T.temple_upgrade_range),
            ),
            ("COLOSSEUM_FORT_RANGE", Slot::Value(T.colosseum_fort_range)),
            ("ROMAN_FORT_RANGE", Slot::Value(T.roman_fort_range)),
            (
                "GENERAL_BUILDING_RANGE",
                Slot::Value(T.general_building_range),
            ),
            (
                "GENERAL_BUILDING_ATTACK",
                Slot::Value(T.general_building_attack),
            ),
            (
                "OBSIDIAN_ARCHERS_ATTACK",
                Slot::Value(T.obsidian_archers_attack),
            ),
            (
                "ANTIPATER_GARRISON_ATTACK_BONUS",
                Slot::Value(T.antipater_garrison_attack_bonus),
            ),
            ("MAYA_GARRISON_ARROWS", Slot::Value(T.maya_garrison_arrows)),
            ("ATTRITION_UPGRADE", Slot::Entries(&T.attrition_upgrade)),
            ("CITY_UPGRADE_TERR", Slot::Entries(&T.city_upgrade_terr)),
            ("FORT_UPGRADE_TERR", Slot::Entries(&T.fort_upgrade_terr)),
            ("TEMPLE_UPGRADE_TERR", Slot::Entries(&T.temple_upgrade_terr)),
            ("CIVIC_UPGRADE_TERR", Slot::Entries(&T.civic_upgrade_terr)),
            ("SUPPLY_RADIUS", Slot::Value(T.supply_radius)),
            (
                "SUPPLY_RADIUS_UPGRADE",
                Slot::Value(T.supply_radius_upgrade),
            ),
            ("SUPPLY_HP_UPGRADE", Slot::Entries(&T.supply_hp_upgrade)),
            ("SPY_UPGRADE_HP", Slot::Entries(&T.spy_upgrade_hp)),
            ("SPY_UPGRADE_LOS", Slot::Value(T.spy_upgrade_los)),
            (
                "SPY_BRIBE_UPGRADE_RANGE",
                Slot::Value(T.spy_bribe_upgrade_range),
            ),
            (
                "SPY_INFORMER_UPGRADE_RANGE",
                Slot::Value(T.spy_informer_upgrade_range),
            ),
            ("GENERAL_UPGRADE_LOS", Slot::Value(T.general_upgrade_los)),
            ("TERRA_COTTA_RANGE", Slot::Value(T.terra_cotta_range)),
            ("TERRA_COTTA_FREE", Slot::Value(T.terra_cotta_free)),
            ("TERRA_COTTA_DELAY", Slot::Value(T.terra_cotta_delay)),
            ("KREMLIN_SPY", Slot::Value(T.kremlin_spy)),
            ("GOV_HERO_RESPAWN", Slot::Value(T.gov_hero_respawn)),
            ("GENERAL_RADIUS", Slot::Value(T.general_radius)),
            ("GENERAL_RALLY_ARMOR", Slot::Value(T.general_rally_armor)),
            (
                "PARMENIO_RADIUS_ADJUST",
                Slot::Ratio256(T.parmenio_radius_adjust),
            ),
            (
                "PARMENIO_AMBUSH_TIME",
                Slot::Ratio256(T.parmenio_ambush_time),
            ),
            ("WELLINGTON_RADIUS", Slot::Value(T.wellington_radius)),
            ("KUTOSOV_RADIUS", Slot::Value(T.kutosov_radius)),
            (
                "MIL_PATRIOT_RADIUS_BONUS",
                Slot::Value(T.mil_patriot_radius_bonus),
            ),
            (
                "ECON_PATRIOT_RADIUS_BONUS",
                Slot::Value(T.econ_patriot_radius_bonus),
            ),
            ("THECEO_UNIT_RANGE", Slot::Value(T.theceo_unit_range)),
            ("THECEO_UNIT_LOS", Slot::Value(T.theceo_unit_los)),
            (
                "THECEO_PRODUCTION_BONUS",
                Slot::Value(T.theceo_production_bonus),
            ),
            ("FORCED_MARCH_SPEED", Slot::Value(T.forced_march_speed)),
            (
                "IROQUOIS_SPEAR_SPEED",
                Slot::Entries(&T.iroquois_spear_speed),
            ),
            (
                "ALEXANDER_FORCED_MARCH_SPEED",
                Slot::Ratio256(T.alexander_forced_march_speed),
            ),
            ("SUPPLY_HEAL_RATE", Slot::Value(T.supply_heal_rate)),
            (
                "FRENCH_SUPPLY_HEAL_RATE",
                Slot::Value(T.french_supply_heal_rate),
            ),
            ("FRENCH_SPECIAL_CRAFT", Slot::Value(T.french_special_craft)),
            ("FRENCH_ENTRENCH", Slot::Value(T.french_entrench)),
            (
                "ANTIPATER_ENTRENCH_RATE",
                Slot::Ratio256(T.antipater_entrench_rate),
            ),
            ("MEMNON_REGEN_RATE", Slot::Ratio256(T.memnon_regen_rate)),
            ("PORUS_DECOYS", Slot::Ratio256(T.porus_decoys)),
            ("KUTOSOV_DECOYS", Slot::Value(T.kutosov_decoys)),
            (
                "VERSAILLES_SUPPLY_HEAL_RATE",
                Slot::Value(T.versailles_supply_heal_rate),
            ),
            (
                "ARTILLERY_UNDER_ATTACK_FIRES_SLOWLY",
                Slot::Value(T.artillery_under_attack_fires_slowly),
            ),
            ("UNIT_TURN_SPEED", Slot::Ratio256(T.unit_turn_speed)),
            ("UNIT_PACK_TURN_BONUS", Slot::Value(T.unit_pack_turn_bonus)),
            ("GATHER_RATE", Slot::Value(T.gather_rate)),
            ("FRENCH_WOODIES", Slot::Value(T.french_woodies)),
            ("RIVER_RESOURCE_VALUE", Slot::Value(T.river_resource_value)),
            ("BRITISH_COMMERCE", Slot::Value(T.british_commerce)),
            ("BRITISH_TAXATION", Slot::Value(T.british_taxation)),
            ("MONGOL_NOMADIC_FOOD", Slot::Value(T.mongol_nomadic_food)),
            ("LAKOTA_FOOD", Slot::Value(T.lakota_food)),
            (
                "AMERICANS_BARRACKS_GATHER",
                Slot::Value(T.americans_barracks_gather),
            ),
            ("MONGOL_STABLE_SPEED", Slot::Value(T.mongol_stable_speed)),
            ("MONGOL_STABLE_COST", Slot::Value(T.mongol_stable_cost)),
            (
                "BRITISH_TAXATION_DISCOUNT",
                Slot::Value(T.british_taxation_discount),
            ),
            (
                "DEMOCRACY_TECH_BONUS",
                Slot::Value(T.democracy_tech_bonus[0]),
            ),
            (
                "DEMOCRACY_TECH_BONUS2",
                Slot::Value(T.democracy_tech_bonus[1]),
            ),
            ("FURS_MILITARY", Slot::Value(T.furs_military)),
            (
                "DESPOTISM_MILITARY_CHEAPER",
                Slot::Value(T.despotism_military_cheaper[0]),
            ),
            (
                "DESPOTISM_MILITARY_CHEAPER2",
                Slot::Value(T.despotism_military_cheaper[1]),
            ),
            (
                "DESPOTISM_MILITARY_CHEAPER3",
                Slot::Value(T.despotism_military_cheaper[2]),
            ),
            ("TURK_MILITARY_CHEAP", Slot::Value(T.turk_military_cheap)),
            ("DYE_CIVIC_COMMERCE", Slot::Value(T.dye_civic_commerce)),
            (
                "PERSIANS_CIVIC_DISCOUNT",
                Slot::Value(T.persians_civic_discount),
            ),
            ("SILK_COMMERCE", Slot::Value(T.silk_commerce)),
            (
                "DUTCH_COMMERCE_DISCOUNT",
                Slot::Value(T.dutch_commerce_discount),
            ),
            (
                "PAPYRUS_SCIENCE_MILITARY",
                Slot::Value(T.papyrus_science_military),
            ),
            (
                "CHINESE_SCIENCE_DISCOUNT",
                Slot::Value(T.chinese_science_discount),
            ),
            (
                "AMERICANS_SCIENCE_DISCOUNT",
                Slot::Value(T.americans_science_discount),
            ),
            ("SILVER_AGE_COST", Slot::Value(T.silver_age_cost)),
            ("BISON_GRANARY_COST", Slot::Value(T.bison_granary_cost)),
            ("SUGAR_FOOD_COST", Slot::Value(T.sugar_food_cost)),
            ("COAL_TIMBER_COST", Slot::Value(T.coal_timber_cost)),
            ("GOLD_WEALTH_COST", Slot::Value(T.gold_wealth_cost)),
            ("IRON_METAL_COST", Slot::Value(T.iron_metal_cost)),
            ("GYPSUM_COST", Slot::Value(T.gypsum_cost)),
            (
                "EGYPTIAN_FOOD_COMMERCE",
                Slot::Value(T.egyptian_food_commerce),
            ),
            (
                "FRENCH_TIMBER_COMMERCE",
                Slot::Value(T.french_timber_commerce),
            ),
            ("FRENCH_SIEGE_MOVE", Slot::Value(T.french_siege_move)),
            ("FRENCH_SIEGE_COST", Slot::Value(T.french_siege_cost)),
            ("FRENCH_SIEGE_SPEED", Slot::Value(T.french_siege_speed)),
            ("SPY_GENERAL_COST", Slot::Value(T.spy_general_cost)),
            (
                "GERMAN_SUBMARINE_COST",
                Slot::Value(T.german_submarine_cost),
            ),
            (
                "VERSAILLES_UNITS_MOVE",
                Slot::Value(T.versailles_units_move),
            ),
            ("BANTU_UNITS_MOVE", Slot::Value(T.bantu_units_move)),
            (
                "AMERICANS_MARINE_HP_BONUS",
                Slot::Value(T.americans_marine_hp_bonus),
            ),
            (
                "AMERICANS_MARINE_SPEED_BONUS",
                Slot::Value(T.americans_marine_speed_bonus),
            ),
            (
                "AMERICANS_MARINE_ENTRENCH",
                Slot::Value(T.americans_marine_entrench),
            ),
            ("INCA_WEALTH_CAP", Slot::Value(T.inca_wealth_cap)),
            ("DIAMONDS_COMMERCE", Slot::Value(T.diamonds_commerce)),
            ("INCA_REFUND", Slot::Value(T.inca_refund)),
            (
                "REPUBLIC_COMMERCE_BONUS",
                Slot::Value(T.republic_commerce_bonus[0]),
            ),
            (
                "REPUBLIC_COMMERCE_BONUS2",
                Slot::Value(T.republic_commerce_bonus[1]),
            ),
            (
                "REPUBLIC_COMMERCE_BONUS3",
                Slot::Value(T.republic_commerce_bonus[2]),
            ),
            ("PYRAMIDS_COMMERCE", Slot::Value(T.pyramids_commerce)),
            ("COLOSSUS_COMMERCE", Slot::Value(T.colossus_commerce)),
            ("TAJ_WEALTH_COMMERCE", Slot::Value(T.taj_wealth_commerce)),
            ("EIFFEL_OIL_COMMERCE", Slot::Value(T.eiffel_oil_commerce)),
            ("KREMLIN_COMMERCE", Slot::Value(T.kremlin_commerce)),
            (
                "TIKAL_TIMBER_COMMERCE",
                Slot::Value(T.tikal_timber_commerce),
            ),
            (
                "ANGKOR_METAL_COMMERCE",
                Slot::Value(T.angkor_metal_commerce),
            ),
            ("PYRAMIDS_FOOD", Slot::Value(T.pyramids_food)),
            ("COLOSSUS_WEALTH", Slot::Value(T.colossus_wealth)),
            (
                "HANGING_GARDENS_KNOWLEDGE",
                Slot::Value(T.hanging_gardens_knowledge),
            ),
            ("ANGKOR_METAL", Slot::Value(T.angkor_metal)),
            ("TAJ_WEALTH", Slot::Value(T.taj_wealth)),
            ("EIFFEL_OIL", Slot::Value(T.eiffel_oil)),
            ("TIKAL_TIMBER", Slot::Value(T.tikal_timber)),
            ("GLOBAL_PROSPERITY", Slot::Value(T.global_prosperity)),
            ("FOOD_BONUS_FOR_FARM", Slot::Value(T.food_bonus_for_farm)),
            (
                "TIMBER_BONUS_PER_WOOD_SLOT",
                Slot::Value(T.timber_bonus_per_wood_slot),
            ),
            (
                "KNOWLEDGE_BONUS_FOR_UNIVERSITY",
                Slot::Value(T.knowledge_bonus_for_university),
            ),
            (
                "METAL_BONUS_PER_MINE_SLOT",
                Slot::Value(T.metal_bonus_per_mine_slot),
            ),
            ("OIL_BONUS_FOR_WELL", Slot::Value(T.oil_bonus_for_well)),
            (
                "GERMAN_COMPLETION_BONUS",
                Slot::Value(T.german_completion_bonus),
            ),
            ("REFINERY_BONUS", Slot::Value(T.refinery_bonus)),
            ("CAPITALISM_OIL_PROD", Slot::Value(T.capitalism_oil_prod)),
            ("CAPITALISM_OIL_GIFT", Slot::Value(T.capitalism_oil_gift)),
            ("VILLAGE_TAXES", Slot::Value(T.village_taxes)),
            ("BUILDING_TAXES", Slot::Value(T.building_taxes)),
            ("MARKET_TAXES", Slot::Value(T.market_taxes)),
            ("MARKET_BASEMENT", Slot::Value(T.market_basement)),
            ("MARKET_EQUILIBRIUM", Slot::Value(T.market_equilibrium)),
            ("MARKET_SUPPLY_DEMAND", Slot::Value(T.market_supply_demand)),
            ("NUBIAN_MARKET_PRICES", Slot::Value(T.nubian_market_prices)),
            ("AMBER_MARKET", Slot::Value(T.amber_market)),
            ("NUBIAN_MERCHANTS", Slot::Value(T.nubian_merchants)),
            (
                "INCENSE_TEMPLE_RESEARCH",
                Slot::Value(T.incense_temple_research),
            ),
            ("SUPER_BUY", Slot::Value(T.super_buy)),
            ("SUPER_SELL", Slot::Value(T.super_sell)),
            ("RUSSIAN_COMMUNISM", Slot::Value(T.russian_communism)),
            ("RUSSIAN_OIL", Slot::Value(T.russian_oil)),
            ("RUSSIAN_SPY_COST", Slot::Value(T.russian_spy_cost)),
            ("MARKET_MIN_VARIANCE", Slot::Value(T.market_min_variance)),
            ("MARKET_MIN_TREND", Slot::Value(T.market_min_trend)),
            ("MARKET_TREND_RANGE", Slot::Value(T.market_trend_range)),
            ("MARKET_CYCLE_RATE", Slot::Value(T.market_cycle_rate)),
            ("NUKE_EMBARGO_BASE", Slot::Value(T.nuke_embargo_base)),
            ("NUKE_EMBARGO_NATION", Slot::Value(T.nuke_embargo_nation)),
            ("NUKE_EMBARGO_WORLD", Slot::Value(T.nuke_embargo_world)),
            ("ARMAGEDDON", Slot::Value(T.armageddon)),
            (
                "ARMAGEDDON_PER_NATION",
                Slot::Value(T.armageddon_per_nation),
            ),
            ("ARMAGEDDON_PER_TEAM", Slot::Value(T.armageddon_per_team)),
            ("TEMPLE_TAXES", Slot::Value(T.temple_taxes)),
            ("VILLAGE_LITERACY", Slot::Value(T.village_literacy)),
            ("UNIVERSITY_LITERACY", Slot::Value(T.university_literacy)),
            ("LIBRARY_LITERACY", Slot::Value(T.library_literacy)),
            ("STARTING_GOODS", Slot::Entries(&T.starting_goods)),
            ("PERSIANS_BONUS_FOOD", Slot::Value(T.persians_bonus_food)),
            ("BASIC_GATHER", Slot::Entries(&T.basic_gather)),
            ("CITY_GATHER", Slot::Entries(&T.city_gather)),
            (
                "FORBIDDEN_CITY_GATHER",
                Slot::Value(T.forbidden_city_gather),
            ),
            (
                "FORBIDDEN_CITY_BASE_GATHER",
                Slot::Value(T.forbidden_city_base_gather),
            ),
            ("ROMAN_CITY_GATHER", Slot::Value(T.roman_city_gather)),
            ("GERMAN_CITY_GATHER", Slot::Value(T.german_city_gather)),
            ("FISHERMEN_BONUS", Slot::Entries(&T.fishermen_bonus)),
            ("MERCHANTS_BONUS", Slot::Entries(&T.merchants_bonus)),
            ("WHALES_SHIPS_MOVE", Slot::Value(T.whales_ships_move)),
            ("GRANARY_BONUS", Slot::Entries(&T.granary_bonus)),
            ("LUMBERMILL_BONUS", Slot::Entries(&T.lumbermill_bonus)),
            ("SMELTER_BONUS", Slot::Entries(&T.smelter_bonus)),
            ("TERRITORY_TAXES", Slot::Entries(&T.territory_taxes)),
            ("COMMERCE_CAP", Slot::Entries(&T.commerce_cap)),
            ("PEASANT_RATE", Slot::Ratio256(T.peasant_rate)),
            ("OIL_RATE", Slot::Ratio256(T.oil_rate)),
            ("SCHOLAR_RATE", Slot::Entries256(&T.scholar_rate)),
            ("UNIT_COST_FACTOR", Slot::Value(T.unit_cost_factor)),
            ("BUILD_COST_FACTOR", Slot::Value(T.build_cost_factor)),
            ("TECH_COST_FACTOR", Slot::Value(T.tech_cost_factor)),
            ("SPELL_COST_FACTOR", Slot::Value(T.spell_cost_factor)),
            ("BUILD_SUPPORT_FACTOR", Slot::Value(T.build_support_factor)),
            (
                "UNIT_SCHOLAR_RAMP_MAX",
                Slot::Value(T.unit_scholar_ramp_max),
            ),
            ("UNIT_WORKER_RAMP_MAX", Slot::Value(T.unit_worker_ramp_max)),
            (
                "UNIT_OTHER_CIVILIAN_RAMP_MAX",
                Slot::Value(T.unit_other_civilian_ramp_max),
            ),
            (
                "UNIT_MILITARY_RAMP_MAX",
                Slot::Value(T.unit_military_ramp_max),
            ),
            ("MAIZE_RAMPING_BONUS", Slot::Value(T.maize_ramping_bonus)),
            ("UNIT_REFIT_MAX_COST", Slot::Value(T.unit_refit_max_cost)),
            ("RESEARCH_PREMIUM", Slot::Ratio256(T.research_premium)),
            ("ACCEL_TRAIN", Slot::Ratio100(T.accel_train)),
            ("ACCEL_CONSTRUCT", Slot::Ratio100(T.accel_construct)),
            ("ACCEL_RESEARCH", Slot::Ratio100(T.accel_research)),
            ("UNIT_RATE_BASE", Slot::Ratio100(T.unit_rate_base)),
            (
                "UNIT_RATE_PROGRESSION",
                Slot::Ratio100(T.unit_rate_progression),
            ),
            (
                "RESEARCH_TICK_PREMIUM",
                Slot::Ratio256(T.research_tick_premium),
            ),
            (
                "TECH_SCIENCE_DISCOUNT",
                Slot::Value(T.tech_science_discount),
            ),
            ("TECH_SCIENCE_SPEEDUP", Slot::Value(T.tech_science_speedup)),
            ("RAMP_FINAL", Slot::Value(T.ramp_final)),
            (
                "TECH_AGE_BEHIND_DISCOUNT",
                Slot::Value(T.tech_age_behind_discount),
            ),
            (
                "TECH_AGE_BEHIND_KNOWLEDGE_DISCOUNT",
                Slot::Value(T.tech_age_behind_knowledge_discount),
            ),
            (
                "TECH_COLOR_BEHIND_DISCOUNT",
                Slot::Value(T.tech_color_behind_discount),
            ),
            (
                "TECH_COLOR_BEHIND_KNOWLEDGE_DISCOUNT",
                Slot::Value(T.tech_color_behind_knowledge_discount),
            ),
            (
                "MILITARY_UNIT_DISCOUNT",
                Slot::Value(T.military_unit_discount),
            ),
            (
                "MILITARY_UPGRADE_DISCOUNT",
                Slot::Value(T.military_upgrade_discount),
            ),
            ("HORSES_STABLE_COST", Slot::Value(T.horses_stable_cost)),
            ("TROOPS_UPGRADE_LOS", Slot::Value(T.troops_upgrade_los)),
            (
                "RUBBER_AUTOPLANT_COST",
                Slot::Value(T.rubber_autoplant_cost),
            ),
            ("SULPHUR_SIEGE_COST", Slot::Value(T.sulphur_siege_cost)),
            ("WINE_UNIT_UPGRADES", Slot::Value(T.wine_unit_upgrades)),
            ("URANIUM_NUKE_COST", Slot::Value(T.uranium_nuke_cost)),
            ("ANGKOR_SHIPS", Slot::Value(T.angkor_ships)),
            ("TERRA_COTTA_COST", Slot::Value(T.terra_cotta_cost)),
            ("ALUMINUM_AIR_COST", Slot::Value(T.aluminum_air_cost)),
            ("ALUMINUM_AIR_SPEED", Slot::Value(T.aluminum_air_speed)),
            ("SPACE_AIR_COST", Slot::Value(T.space_air_cost)),
            ("LIBERTY_BOMBERS", Slot::Value(T.liberty_bombers)),
            ("LIBERTY_MISSILES", Slot::Value(T.liberty_missiles)),
            ("LIBERTY_AIR_DEFENSE", Slot::Value(T.liberty_air_defense)),
            ("LIBERTY_UNITS", Slot::Value(T.liberty_units)),
            ("PORCELAIN_SHIPS", Slot::Value(T.porcelain_ships)),
            ("PORCELAIN_MARKET", Slot::Value(T.porcelain_market)),
            ("PORCELAIN_RARE", Slot::Value(T.porcelain_rare)),
            ("SPACE_AIR_SPEED", Slot::Value(T.space_air_speed)),
            ("URANIUM_NUKE_SPEED", Slot::Value(T.uranium_nuke_speed)),
            (
                "RELICS_RESEARCH_SPEED",
                Slot::Value(T.relics_research_speed),
            ),
            ("GREEK_RESEARCH_SPEED", Slot::Value(T.greek_research_speed)),
            ("GREEK_RESEARCH_COST", Slot::Value(T.greek_research_cost)),
            ("GREEK_LIBRARY_COST", Slot::Value(T.greek_library_cost)),
            (
                "JAPANESE_FISHING_BOATS",
                Slot::Value(T.japanese_fishing_boats),
            ),
            (
                "JAPANESE_FARMS_CHEAPER",
                Slot::Value(T.japanese_farms_cheaper),
            ),
            (
                "JAPANESE_BARRACKS_COST",
                Slot::Value(T.japanese_barracks_cost),
            ),
            (
                "JAPANESE_BARRACKS_SPEED",
                Slot::Value(T.japanese_barracks_speed),
            ),
            ("JAPANESE_SHIP_COST", Slot::Value(T.japanese_ship_cost)),
            (
                "JAPANESE_CARRIER_SPEED",
                Slot::Value(T.japanese_carrier_speed),
            ),
            (
                "INDIANS_ELEPHANT_COST",
                Slot::Value(T.indians_elephant_cost),
            ),
            ("EGYPTIAN_FARM_WEALTH", Slot::Value(T.egyptian_farm_wealth)),
            (
                "INCA_WEALTH_PER_MINER",
                Slot::Value(T.inca_wealth_per_miner),
            ),
            ("POP_CAP", Slot::Entries(&T.pop_cap)),
            ("VILLAGE_POP", Slot::Value(T.village_pop)),
            ("COLOSSUS_POP_CAP", Slot::Value(T.colossus_pop_cap)),
            ("BANTU_POP_CAP", Slot::Value(T.bantu_pop_cap)),
            ("BANTU_FINAL_POP_CAP", Slot::Value(T.bantu_final_pop_cap)),
            ("PEACOCKS_POP", Slot::Value(T.peacocks_pop)),
            (
                "GREEK_KNOWLEDGE_EARLY",
                Slot::Value(T.greek_knowledge_early),
            ),
            (
                "GREEK_UNIVERSITY_EARLY",
                Slot::Value(T.greek_university_early),
            ),
            ("ROMAN_FORT_EARLY", Slot::Value(T.roman_fort_early)),
            (
                "EGYPTIAN_GRANARY_EARLY",
                Slot::Value(T.egyptian_granary_early),
            ),
            (
                "FRENCH_LUMBERMILL_EARLY",
                Slot::Value(T.french_lumbermill_early),
            ),
            ("GERMAN_METAL_EARLY", Slot::Value(T.german_metal_early)),
            (
                "GERMAN_BUILDINGS_EARLY",
                Slot::Value(T.german_buildings_early),
            ),
            (
                "KOREAN_TEMPLE_UPGRADES",
                Slot::Value(T.korean_temple_upgrades),
            ),
            (
                "EGYPTIAN_WONDERS_EARLY",
                Slot::Value(T.egyptian_wonders_early),
            ),
            (
                "GERMAN_INDUSTRY_EARLY",
                Slot::Value(T.german_industry_early),
            ),
            ("IROQUOIS_GOVS_EARLY", Slot::Value(T.iroquois_govs_early)),
            (
                "GREEK_DELAY_KNOWLEDGE",
                Slot::Value(T.greek_delay_knowledge),
            ),
            ("CHINESE_HERBAL_LORE", Slot::Value(T.chinese_herbal_lore)),
            (
                "RED_FORT_FORTIFICATION",
                Slot::Value(T.red_fort_fortification),
            ),
            ("RED_FORT_TACTICS", Slot::Value(T.red_fort_tactics)),
            ("LAKOTA_CAV_UPGRADES", Slot::Value(T.lakota_cav_upgrades)),
            (
                "LAKOTA_CAV_DMG_BONUS",
                Slot::Ratio256(T.lakota_cav_dmg_bonus),
            ),
            (
                "IROQUOIS_SCOUT_UPGRADES",
                Slot::Value(T.iroquois_scout_upgrades),
            ),
            (
                "INDIANS_ELEPHANT_UPGRADES",
                Slot::Value(T.indians_elephant_upgrades),
            ),
            (
                "KOREAN_MILITIA_UPGRADES",
                Slot::Value(T.korean_militia_upgrades),
            ),
            (
                "KOREAN_TEMPLE_TAX_UPGRADES",
                Slot::Value(T.korean_temple_tax_upgrades),
            ),
            ("PERSIANS_TAXATION", Slot::Value(T.persians_taxation)),
            ("MONGOL_FREE_FORAGE", Slot::Value(T.mongol_free_forage)),
            (
                "RUSSIAN_ATTRITION_UPGRADES",
                Slot::Value(T.russian_attrition_upgrades),
            ),
            (
                "EGYPTIAN_GRANARY_UPGRADES",
                Slot::Value(T.egyptian_granary_upgrades),
            ),
            ("ROMAN_FORT_UPGRADES", Slot::Value(T.roman_fort_upgrades)),
            (
                "HANGING_GARDENS_UPGRADES",
                Slot::Value(T.hanging_gardens_upgrades),
            ),
            (
                "FRENCH_LUMBERMILL_UPGRADES",
                Slot::Value(T.french_lumbermill_upgrades),
            ),
            (
                "CHINESE_KNOWLEDGE_UPGRADES",
                Slot::Value(T.chinese_knowledge_upgrades),
            ),
            (
                "GERMAN_METAL_UPGRADES",
                Slot::Value(T.german_metal_upgrades),
            ),
            (
                "GERMAN_INDUSTRY_UPGRADES",
                Slot::Value(T.german_industry_upgrades),
            ),
            (
                "GERMAN_HEAVY_INFANTRY",
                Slot::Value(T.german_heavy_infantry),
            ),
            (
                "BRITISH_ARCHER_UPGRADES",
                Slot::Value(T.british_archer_upgrades),
            ),
            (
                "SPANISH_SCOUT_UPGRADES",
                Slot::Value(T.spanish_scout_upgrades),
            ),
            ("GOODY_BOX", Slot::Value(T.goody_box)),
            ("GOODY_BOX_AGE", Slot::Value(T.goody_box_age)),
            ("SPANISH_RUINS_BASE", Slot::Value(T.spanish_ruins_base)),
            ("SPANISH_RUINS", Slot::Value(T.spanish_ruins)),
            (
                "TURK_FREE_SIEGE_UPGRADES",
                Slot::Value(T.turk_free_siege_upgrades),
            ),
            (
                "LIBERTY_FREE_UPGRADES",
                Slot::Value(T.liberty_free_upgrades),
            ),
            (
                "COLOSSEUM_FORT_UPGRADES",
                Slot::Value(T.colosseum_fort_upgrades),
            ),
            (
                "TIKAL_TEMPLE_UPGRADES",
                Slot::Value(T.tikal_temple_upgrades),
            ),
            ("DUTCH_FREE_COMMERCE", Slot::Value(T.dutch_free_commerce)),
            ("RUSSIAN_FREE_CIVIC", Slot::Value(T.russian_free_civic)),
            ("AZTEC_FREE_MILITARY", Slot::Value(T.aztec_free_military)),
            ("ROMAN_FREE_MILITARY", Slot::Value(T.roman_free_military)),
            (
                "AMERICANS_FREE_SCIENCE",
                Slot::Value(T.americans_free_science),
            ),
            ("PERSIANS_DESPOTISM", Slot::Value(T.persians_despotism)),
            ("FLANK_BONUS", Slot::Value(T.flank_bonus)),
            ("CAVALRY_FLANK_BONUS", Slot::Value(T.cavalry_flank_bonus)),
            ("VEHICLE_FLANK_BONUS", Slot::Value(T.vehicle_flank_bonus)),
            ("ROCKY_MODIFIER", Slot::Ratio256(T.rocky_modifier)),
            ("OVERKILL_FRAMES", Slot::Value(T.overkill_frames)),
            ("OVERKILL_DAMAGE", Slot::Ratio256(T.overkill_damage)),
            (
                "ENTRENCHMENT_MODIFIER",
                Slot::Ratio256(T.entrenchment_modifier),
            ),
            ("RIVER_MODIFIER", Slot::Ratio256(T.river_modifier)),
            (
                "RECAPTURE_CITY_MODIFIER",
                Slot::Ratio256(T.recapture_city_modifier),
            ),
            ("HEIGHT_INCREMENT", Slot::Value(T.height_increment)),
            ("HEIGHT_BONUS", Slot::Value(T.height_bonus)),
            ("ONE_AGE_DOWN", Slot::Value(T.one_age_down)),
            ("TWO_AGES_DOWN", Slot::Value(T.two_ages_down)),
            ("THREE_AGES_DOWN", Slot::Value(T.three_ages_down)),
            ("FOUR_AGES_DOWN", Slot::Value(T.four_ages_down)),
            ("FIVE_AGES_DOWN", Slot::Value(T.five_ages_down)),
            ("TARGET_RADIUS", Slot::Ratio192(T.target_radius)),
            ("RED_FORT_AIR_DEFENSE", Slot::Value(T.red_fort_air_defense)),
            ("JAPANESE_DAMAGE", Slot::Value(T.japanese_damage)),
            (
                "RUSSIAN_COSSACK_DAMAGE",
                Slot::Value(T.russian_cossack_damage),
            ),
            (
                "WELLINGTON_SIEGE_ATTACK",
                Slot::Value(T.wellington_siege_attack),
            ),
            (
                "ANTIPATER_ENTRENCH_BONUS",
                Slot::Ratio256(T.antipater_entrench_bonus),
            ),
            ("SUPER_IMMUNE", Slot::Value(T.super_immune)),
            ("UNIT_RESPOND_RANGE", Slot::Value(T.unit_respond_range)),
            (
                "UNIT_DEFENSIVE_RESPOND_RANGE",
                Slot::Value(T.unit_defensive_respond_range),
            ),
            (
                "UNIT_GUARD_RESPOND_RANGE",
                Slot::Value(T.unit_guard_respond_range),
            ),
            (
                "UNIT_BUILD_RESPOND_RANGE",
                Slot::Value(T.unit_build_respond_range),
            ),
            (
                "UNIT_GATHER_RESPOND_RANGE",
                Slot::Value(T.unit_gather_respond_range),
            ),
            (
                "AIRCRAFT_RESPOND_RANGE",
                Slot::Value(T.aircraft_respond_range),
            ),
            (
                "MAX_AIRCRAFT_PER_CARRIER",
                Slot::Value(T.max_aircraft_per_carrier),
            ),
            ("BOMBER_RESPOND_RANGE", Slot::Value(T.bomber_respond_range)),
            ("CAPITAL_BUILD_TIME", Slot::Value(T.capital_build_time)),
            ("BUILDING_HP_UPGRADE", Slot::Value(T.building_hp_upgrade)),
            ("SENATE_HP_BONUS", Slot::Value(T.senate_hp_bonus)),
            ("TEMPLE_UPGRADE_HP", Slot::Entries(&T.temple_upgrade_hp)),
            ("TIKAL_TEMPLE_HP", Slot::Value(T.tikal_temple_hp)),
            ("CITY_CENTER_RADIUS", Slot::Value(T.city_center_radius)),
            (
                "CITY_CENTER_POP_RADIUS",
                Slot::Value(T.city_center_pop_radius),
            ),
            ("INDIANS_CITY_RADIUS", Slot::Value(T.indians_city_radius)),
            ("CITY_BUILDINGS", Slot::Value(T.city_buildings)),
            ("COMMANDO_MIN_DAMAGE", Slot::Value(T.commando_min_damage)),
            ("METRO_BUILDINGS", Slot::Value(T.metro_buildings)),
            ("CITY_SPACING", Slot::Value(T.city_spacing)),
            ("RELAX_CITY_SPACING", Slot::Value(T.relax_city_spacing)),
            (
                "FIRST_CITY_NEAR_COAST",
                Slot::Value(T.first_city_near_coast),
            ),
            ("FORT_SPACING", Slot::Value(T.fort_spacing)),
            (
                "FORT_TO_ENEMY_CITY_SPACING",
                Slot::Value(T.fort_to_enemy_city_spacing),
            ),
            ("FARMS_PER_CITY_BASE", Slot::Value(T.farms_per_city_base)),
            ("FARMS_PER_CITY_LEVEL", Slot::Value(T.farms_per_city_level)),
            (
                "EGYPTIAN_FARMS_PER_CITY_BASE",
                Slot::Value(T.egyptian_farms_per_city_base),
            ),
            ("BANTU_CITY_LIMIT", Slot::Value(T.bantu_city_limit)),
            ("PYRAMIDS_CITY_LIMIT", Slot::Value(T.pyramids_city_limit)),
            ("BANTU_CITY_COST", Slot::Value(T.bantu_city_cost)),
            ("EGYPTIAN_WONDERS", Slot::Value(T.egyptian_wonders)),
            ("MARBLE_WONDER_COST", Slot::Value(T.marble_wonder_cost)),
            (
                "VERSAILLES_KNOWLEDGE_COSTS",
                Slot::Value(T.versailles_knowledge_costs),
            ),
            (
                "VERSAILLES_AFFECTS_UNIVERSITY_UPGRADES",
                Slot::Value(T.versailles_affects_university_upgrades),
            ),
            (
                "VERSAILLES_AFFECTS_MISC_UPGRADES",
                Slot::Value(T.versailles_affects_misc_upgrades),
            ),
            (
                "PYRAMIDS_CITY_DISCOUNT",
                Slot::Value(T.pyramids_city_discount),
            ),
            ("DUTCH_FORT_PLACEMENT", Slot::Value(T.dutch_fort_placement)),
            ("CITY_CAPTURE_RADIUS", Slot::Value(T.city_capture_radius)),
            (
                "CITY_PLUNDER_PER_LEVEL",
                Slot::Value(T.city_plunder_per_level),
            ),
            ("CAPITAL_PLUNDER", Slot::Value(T.capital_plunder)),
            ("PLUNDER", Slot::Value(T.plunder)),
            ("AZTEC_PLUNDER", Slot::Value(T.aztec_plunder)),
            ("AZTEC_SLAY_BONUS", Slot::Value(T.aztec_slay_bonus)),
            ("AZTEC_SLAY_CAP", Slot::Value(T.aztec_slay_cap)),
            ("THEDESPOT_PLUNDER", Slot::Value(T.thedespot_plunder)),
            (
                "THEDESPOT_UNIT_PLUNDER",
                Slot::Value(T.thedespot_unit_plunder),
            ),
            ("GENERAL_PLUNDER", Slot::Value(T.general_plunder)),
            ("CARAVAN_PLUNDER", Slot::Value(T.caravan_plunder)),
            (
                "RUSSIAN_PLUNDER_STEAL",
                Slot::Value(T.russian_plunder_steal),
            ),
            ("GERMAN_MINE_COST", Slot::Value(T.german_mine_cost)),
            ("TIKAL_TEMPLE_COST", Slot::Value(T.tikal_temple_cost)),
            ("ASSIMILATION_TIMER", Slot::Value(T.assimilation_timer)),
            ("TURK_ASSIMILATE", Slot::Value(T.turk_assimilate)),
            ("REASSIMILATION", Slot::Value(T.reassimilation)),
            (
                "THECITIZEN_ASSIMILATION_SPEED",
                Slot::Value(T.thecitizen_assimilation_speed),
            ),
            (
                "THECITIZEN_ATTACK_BONUS",
                Slot::Value(T.thecitizen_attack_bonus),
            ),
            (
                "THEMONARCH_CAV_ATTACK",
                Slot::Value(T.themonarch_cav_attack),
            ),
            (
                "THECITIZEN_ARMOR_BONUS",
                Slot::Value(T.thecitizen_armor_bonus),
            ),
            ("THEMONARCH_CAV_ARMOR", Slot::Value(T.themonarch_cav_armor)),
            (
                "THESENATOR_BUILD_ARMOR",
                Slot::Value(T.thesenator_build_armor),
            ),
            ("CITY_HEAL_RATE", Slot::Value(T.city_heal_rate)),
            ("CHINESE_LARGE_CITIES", Slot::Value(T.chinese_large_cities)),
            ("CHINESE_LARGE_CITY", Slot::Value(T.chinese_large_city)),
            ("MAYA_BUILDING_SPEED", Slot::Value(T.maya_building_speed)),
            (
                "VERSAILLES_BUILDING_SPEED",
                Slot::Value(T.versailles_building_speed),
            ),
            (
                "TOBACCO_BUILDING_SPEED",
                Slot::Value(T.tobacco_building_speed),
            ),
            ("SPICE_CARAVAN_INCOME", Slot::Value(T.spice_caravan_income)),
            ("INDIANS_CARAVAN", Slot::Value(T.indians_caravan)),
            ("BRITISH_SHIP_SPEED", Slot::Value(T.british_ship_speed)),
            ("GERMAN_AIR_SPEED", Slot::Value(T.german_air_speed)),
            ("ROMAN_LEGION_CHEAP", Slot::Value(T.roman_legion_cheap)),
            ("ROMAN_LEGION_FAST", Slot::Value(T.roman_legion_fast)),
            ("DUTCH_SHIP_DISCOUNT", Slot::Value(T.dutch_ship_discount)),
            (
                "AMERICANS_UPGRADE_DISCOUNT",
                Slot::Value(T.americans_upgrade_discount),
            ),
            ("WOOL_CITIZENS_COST", Slot::Value(T.wool_citizens_cost)),
            ("TURK_CITIZEN", Slot::Value(T.turk_citizen)),
            (
                "CHINESE_CITIZEN_CREATION",
                Slot::Value(T.chinese_citizen_creation),
            ),
            (
                "CHINESE_CITIZEN_INSTANT",
                Slot::Value(T.chinese_citizen_instant),
            ),
            (
                "GERMAN_SUBMARINE_SPEED",
                Slot::Value(T.german_submarine_speed),
            ),
            ("BRITISH_TOWER_RANGE", Slot::Value(T.british_tower_range)),
            ("BRITISH_ARCHER_SPEED", Slot::Value(T.british_archer_speed)),
            ("BRITISH_AA_SPEED", Slot::Value(T.british_aa_speed)),
            ("BRITISH_AA_COST", Slot::Value(T.british_aa_cost)),
            ("AMERICANS_AIRCRAFT", Slot::Value(T.americans_aircraft)),
            ("WOOL_CITIZENS_SPEED", Slot::Value(T.wool_citizens_speed)),
            (
                "COTTON_CREATION_SPEED",
                Slot::Value(T.cotton_creation_speed),
            ),
            ("MONARCHY_UNIT_PROD", Slot::Value(T.monarchy_unit_prod[0])),
            ("MONARCHY_UNIT_PROD2", Slot::Value(T.monarchy_unit_prod[1])),
            ("SOCIALISM_UNIT_BONUS", Slot::Value(T.socialism_unit_bonus)),
            ("SALMON_NAVAL_COST", Slot::Value(T.salmon_naval_cost)),
            ("DUTCH_FORT_SPEED", Slot::Value(T.dutch_fort_speed)),
            ("ROMAN_FORT_SPEED", Slot::Value(T.roman_fort_speed)),
            ("ROMAN_FORT_COST", Slot::Value(T.roman_fort_cost)),
            ("COLOSSEUM_FORT_COST", Slot::Value(T.colosseum_fort_cost)),
            ("KOREAN_TOWER_COST", Slot::Value(T.korean_tower_cost)),
            (
                "HANGING_GARDENS_BUILD_TIME",
                Slot::Value(T.hanging_gardens_build_time),
            ),
            (
                "HANGING_GARDENS_INDUSTRY_DISCOUNT",
                Slot::Value(T.hanging_gardens_industry_discount),
            ),
            (
                "GERMAN_INDUSTRY_DISCOUNT",
                Slot::Value(T.german_industry_discount),
            ),
            (
                "THEPRESIDENT_BUILDING_SPEED",
                Slot::Value(T.thepresident_building_speed),
            ),
            (
                "THEPRESIDENT_UNIT_BUILD_SPEED",
                Slot::Value(T.thepresident_unit_build_speed),
            ),
            (
                "IROQUOIS_QUICK_SENATE",
                Slot::Value(T.iroquois_quick_senate),
            ),
            ("NUBIAN_FREE_CARAVAN", Slot::Value(T.nubian_free_caravan)),
            ("COLOSSUS_CARAVAN", Slot::Value(T.colossus_caravan)),
            ("SILK_CARAVAN", Slot::Value(T.silk_caravan)),
            ("NUBIAN_CARAVAN_LIMIT", Slot::Value(T.nubian_caravan_limit)),
            ("IROQUOIS_FREE_SCOUT", Slot::Value(T.iroquois_free_scout)),
            (
                "ROMAN_BARRACKS_LEGION",
                Slot::Value(T.roman_barracks_legion),
            ),
            ("ROMAN_MAX_LEGION", Slot::Value(T.roman_max_legion)),
            (
                "ROMAN_AGE_FOR_1_LEGION",
                Slot::Value(T.roman_age_for_1_legion),
            ),
            (
                "ROMAN_AGE_FOR_2_LEGIONS",
                Slot::Value(T.roman_age_for_2_legions),
            ),
            (
                "ROMAN_AGE_FOR_3_LEGIONS",
                Slot::Value(T.roman_age_for_3_legions),
            ),
            (
                "BRITISH_AGE_FOR_1_ARCHER",
                Slot::Value(T.british_age_for_1_archer),
            ),
            (
                "BRITISH_AGE_FOR_2_ARCHERS",
                Slot::Value(T.british_age_for_2_archers),
            ),
            (
                "BRITISH_AGE_FOR_3_ARCHERS",
                Slot::Value(T.british_age_for_3_archers),
            ),
            ("AZTEC_BARRACKS_LIGHT", Slot::Value(T.aztec_barracks_light)),
            ("AZTEC_MAX_LIGHT", Slot::Value(T.aztec_max_light)),
            ("TURK_FREE_SIEGE", Slot::Value(T.turk_free_siege)),
            ("TURK_SIEGE_RANGE", Slot::Value(T.turk_siege_range)),
            ("TURK_SIEGE_LOS", Slot::Value(T.turk_siege_los)),
            ("FRENCH_FREE_SUPPLY", Slot::Value(T.french_free_supply)),
            ("FRENCH_FREE_GENERAL", Slot::Value(T.french_free_general)),
            ("SPANISH_FREE_TRIREME", Slot::Value(T.spanish_free_trireme)),
            (
                "DUTCH_FREE_LIGHT_SHIP",
                Slot::Value(T.dutch_free_light_ship),
            ),
            (
                "BRITISH_FREE_FISHERMEN",
                Slot::Value(T.british_free_fishermen),
            ),
            (
                "AMERICANS_FREE_SCHOLAR",
                Slot::Value(T.americans_free_scholar),
            ),
            (
                "AMERICANS_FREE_BOMBER",
                Slot::Value(T.americans_free_bomber),
            ),
            ("GERMAN_FREE_FIGHTER", Slot::Value(T.german_free_fighter)),
            ("MONGOL_START_CAVALRY", Slot::Value(T.mongol_start_cavalry)),
            ("MONGOL_FREE_CAVALRY", Slot::Value(T.mongol_free_cavalry)),
            (
                "MONGOL_THREE_MIL_CAVALRY",
                Slot::Value(T.mongol_three_mil_cavalry),
            ),
            ("KOREAN_CITIZENS", Slot::Entries(&T.korean_citizens)),
            (
                "KOREAN_BUILD_UNDER_FIRE",
                Slot::Value(T.korean_build_under_fire),
            ),
            ("KOREAN_REPAIR", Slot::Value(T.korean_repair)),
            ("SPANISH_EXTRA_SCOUT", Slot::Value(T.spanish_extra_scout)),
            ("GREEK_START_SCHOLARS", Slot::Value(T.greek_start_scholars)),
            (
                "AMERICANS_STARTING_FARMS",
                Slot::Value(T.americans_starting_farms),
            ),
            ("IROQUOIS_SENATE", Slot::Value(T.iroquois_senate)),
            ("MAYA_BUILDING_HP", Slot::Value(T.maya_building_hp)),
            ("MAYA_BUILDING_TIMBER", Slot::Value(T.maya_building_timber)),
            ("ROMAN_FORT_HP", Slot::Value(T.roman_fort_hp)),
            ("TAJ_BUILDING_HP", Slot::Value(T.taj_building_hp)),
            ("RED_FORT_FORT_HPS", Slot::Value(T.red_fort_fort_hps)),
            ("NUBIAN_HIT_POINTS", Slot::Value(T.nubian_hit_points)),
            ("COPPER_FACTORY_HP", Slot::Value(T.copper_factory_hp)),
            ("BANANAS_HP_BONUS", Slot::Value(T.bananas_hp_bonus)),
            ("IROQUOIS_EXTRA_HITS", Slot::Value(T.iroquois_extra_hits)),
            ("IROQUOIS_FOOD", Slot::Value(T.iroquois_food)),
            ("DUTCH_HP_BONUS", Slot::Value(T.dutch_hp_bonus)),
            ("DUTCH_ATTACK_BONUS", Slot::Value(T.dutch_attack_bonus)),
            (
                "CARAVAN_ATTACK_BONUS",
                Slot::Scaled10(T.caravan_attack_bonus),
            ),
            ("DUTCH_INTEREST", Slot::Value(T.dutch_interest)),
            ("DUTCH_INTEREST_CAP", Slot::Value(T.dutch_interest_cap)),
            ("NUBIAN_RARE", Slot::Value(T.nubian_rare)),
            (
                "TOWER_GARRISON_UPGRADE",
                Slot::Value(T.tower_garrison_upgrade),
            ),
            (
                "FORT_GARRISON_UPGRADE",
                Slot::Value(T.fort_garrison_upgrade),
            ),
            ("UNIT_HEAL_RATE", Slot::Entries(&T.unit_heal_rate)),
            ("AIRCRAFT_HEAL_RATE", Slot::Entries(&T.aircraft_heal_rate)),
            ("IROQUOIS_HEAL_RATE", Slot::Entries(&T.iroquois_heal_rate)),
            ("CIVILIAN_HEAL_RATE", Slot::Value(T.civilian_heal_rate)),
            ("RED_FORT_HEAL", Slot::Value(T.red_fort_heal)),
            ("UNIT_TRAIN_DISTANCE", Slot::Ratio192(T.unit_train_distance)),
            (
                "UNIT_TRAIN_MAX_DISTANCE",
                Slot::Ratio192(T.unit_train_max_distance),
            ),
            ("BOAT_TRAIN_DISTANCE", Slot::Ratio192(T.boat_train_distance)),
            (
                "BOAT_TRAIN_MAX_DISTANCE",
                Slot::Ratio192(T.boat_train_max_distance),
            ),
            (
                "BOAT_GARRISON_MAX_DISTANCE",
                Slot::Ratio192(T.boat_garrison_max_distance),
            ),
            ("UNIT_BOARD_DISTANCE", Slot::Ratio192(T.unit_board_distance)),
            (
                "UNIT_DISEMBARK_DISTANCE",
                Slot::Ratio192(T.unit_disembark_distance),
            ),
            (
                "AIR_UNIT_MANA_RECHARGE",
                Slot::Value(T.air_unit_mana_recharge),
            ),
            ("DECOY_TIME", Slot::Value(T.decoy_time)),
            ("LAKOTA_RAZE_PRICE", Slot::Value(T.lakota_raze_price)),
            ("DISBAND_CITY_RATE", Slot::Value(T.disband_city_rate)),
            ("DISBAND_SENATE_RATE", Slot::Value(T.disband_senate_rate)),
            ("LAKOTA_RAZE_SPEED", Slot::Value(T.lakota_raze_speed)),
            ("TIMER_REFRESH_RATIO", Slot::Value(T.timer_refresh_ratio)),
            ("POPWIN_TIMER", Slot::Value(T.popwin_timer)),
            ("RETAKE_CAPITAL", Slot::Value(T.retake_capital)),
            ("WONDER_TIMER", Slot::Value(T.wonder_timer)),
            ("BASE_TRIBUTE", Slot::Value(T.base_tribute)),
            ("COMMERCE_TRIBUTE", Slot::Value(T.commerce_tribute)),
        ]
    }
}
