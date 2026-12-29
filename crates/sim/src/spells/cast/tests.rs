use crate::tech::{TypeDef, UnitTraits};

/// **Parmenio's Ambush** (item 3320; `SpellType::cast_ambush@00671610`):
/// his `ActiveSpell` runs `PARMENIO_AMBUSH_TIME` (the file's `3/1`, 768
/// at 8.8) times the usual extent, shifted right by eight and rounded
/// toward zero. Made to fail with the tuning at 256.
#[test]
fn parmenio_s_ambush_is_three_times_as_long() {
    struct V(i32, bool, Option<(i32, i32)>);
    impl super::AmbushView for V {
        fn frame(&self) -> i32 {
            1000
        }
        fn spell_extent(&self) -> (i32, i32) {
            (300, 100)
        }
        fn general_upgrade(&mut self) -> i32 {
            2
        }
        fn is_parmenio(&mut self) -> bool {
            self.1
        }
        fn parmenio_ambush_time(&self) -> i32 {
            self.0
        }
        fn push_active_spell(&mut self, start: i32, end: i32) {
            self.2 = Some((start, end));
        }
        fn set_flags(&mut self) {}
        fn console_sound(&mut self) {}
    }
    assert_eq!(Tuning::RON.parmenio_ambush_time, 768);
    let run = |t: i32, parmenio: bool| {
        let mut v = V(t, parmenio, None);
        super::cast_ambush_steps(&mut v);
        v.2.expect("pushed")
    };
    assert_eq!(run(Tuning::RON.parmenio_ambush_time, false), (1000, 1500));
    assert_eq!(run(Tuning::RON.parmenio_ambush_time, true), (1000, 2500));
    // Toward zero: 500 × -255 / 256 is -498.05.
    assert_eq!(run(-255, true), (1000, 1000 - 498));
}
use crate::world::{Cell, Terrain, World};
use crate::{Pos, Sim, Tuning, Unit, UnitType};

/// **The Iroquois spear** (item 3211; `UnitData::speed@0060aae0`): a
/// unit of the line `is(0xa6, 0)` on a cell its leader is allied to
/// steps `IROQUOIS_SPEAR_SPEED[k]` more, `k` its strict `is(0xa6 +
/// k, 1)`; off allied ground, or off the line, nothing. run932's
/// `1/28`..`1/30` (TI 166). Made to fail with the term dropped and
/// with the ally test dropped.
#[test]
fn an_iroquois_spearman_steps_faster_on_allied_ground() {
    use crate::world::Owner;
    let mut world = World::new(8, 8);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(7, 7));
    let mut tuning = Tuning::RON;
    tuning.iroquois_spear_speed = [1, 2, 3, 4];
    let mut s = Sim::new(tuning, world, 2);
    let mut t = crate::tech::TechTree::new();
    while t.types.len() <= 0xaa {
        t.add(TypeDef::unit("filler", UnitTraits::default()));
    }
    t.types[0xa7].from = Some(0xa6);
    s.set_tech_tree(t);
    let unit = |s: &mut Sim, row: usize| {
        let ty = s.add_unit_type(UnitType {
            tree: Some(row),
            type_index: i32::try_from(row).unwrap(),
            ..UnitType::default()
        });
        let mut u = Unit::new(1, 0, Pos::new(3 * 768 + 10, 3 * 768 + 10), 20);
        u.ty = Some(ty);
        u.movement.speed = 25;
        s.add_unit(u)
    };
    let spear = unit(&mut s, 0xa6);
    let pike = unit(&mut s, 0xa7);
    let other = unit(&mut s, 0xaa);
    let cell = Cell::new(3, 3);
    assert_eq!(s.unit_speed(spear), 25, "unowned ground");
    s.world.set_owner(cell, Owner::Player(1), Owner::None);
    assert_eq!(s.unit_speed(spear), 26, "its own ground, entry0");
    assert_eq!(s.unit_speed(pike), 27, "of the line from 0xa6, entry1");
    assert_eq!(s.unit_speed(other), 25, "off the line");
    s.world.set_owner(cell, Owner::Player(0), Owner::None);
    assert_eq!(s.unit_speed(spear), 25, "another leader's, not allied");
}

/// A tree whose rows are `TypeIndex`'s, up to Memnon, and one unit of
/// player 1 for each of the General, the Spy, Memnon and a filler row,
/// each holding a full pool (`MANA` 1000).
fn casters(tuning: Tuning) -> (Sim, [usize; 4]) {
    let mut world = World::new(8, 8);
    world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(7, 7));
    let mut s = Sim::new(tuning, world, 2);
    let mut t = crate::tech::TechTree::new();
    while t.types.len() <= super::MEMNON {
        let name = match t.types.len() {
            super::GENERAL => "General",
            super::SPY => "Spy",
            super::MEMNON => "Memnon",
            _ => "filler",
        };
        t.add(TypeDef::unit(name, UnitTraits::default()));
    }
    s.set_tech_tree(t);
    let units = [super::GENERAL, super::SPY, super::MEMNON, 0x40].map(|row| {
        let ty = s.add_unit_type(UnitType {
            mana: 1000,
            tree: Some(row),
            type_index: i32::try_from(row).unwrap(),
            ..UnitType::default()
        });
        let mut u = Unit::new(1, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = Some(ty);
        s.add_unit(u)
    });
    (s, units)
}

/// **`get_range` whole** (`SpellTypeData::get_range@00676a80`, item
/// 3985, `docs/GOLDEN.md` §178). With every spy upgrade held, a Bribe
/// and Counterintelligence reach `3 × 2 × 192` further and an Informer
/// `3 × 3 × 192`; the Informer's halving on a building is of that sum;
/// a siege unit, a supply unit or a building takes one tile for Bribe
/// whatever the upgrades; the Sniper takes one tile on a vehicle; and
/// another leader's upgrades count nothing. Made to fail with the
/// upgrade terms dropped, with the halving taken before them, and with
/// the one-tile collapse dropped.
#[test]
fn get_range_adds_the_spy_upgrades_and_collapses_on_siege_and_buildings() {
    use crate::orders::{SpellType, spell};
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let at = |c: i32| usize::try_from(c - spell::FIRST).unwrap();
    s.orders.spells[at(spell::BRIBE)].range = 6 * 192;
    s.orders.spells[at(spell::COUNTERINTEL)].range = 10 * 192;
    s.orders.spells[at(spell::INFORMER)].range = 10 * 192;
    s.orders.spells[at(0x281)].range = 12 * 192;
    let mut tree = s.tables.tech_tree.clone();
    let steps = ["one", "two", "three"].map(|n| tree.add(crate::tech::TypeDef::plain(n, 0)));
    tree.roles.spy_upgrade_preq = steps.map(Some);
    s.set_tech_tree(tree);
    let who = s.units[spy].owner;
    let b = s.add_building(0, Pos::new(768, 768), 0);
    let (u, bld) = (
        crate::combat::Obj::Unit(filler),
        crate::combat::Obj::Building(b),
    );
    let row = |s: &Sim| {
        [
            s.spell_range(spell::BRIBE, who, u),
            s.spell_range(spell::COUNTERINTEL, who, u),
            s.spell_range(spell::INFORMER, who, u),
            s.spell_range(spell::INFORMER, who, bld),
            s.spell_range(spell::BRIBE, who, bld),
        ]
    };
    assert_eq!(row(&s), [1152, 1920, 1920, 960, 192], "no upgrade");
    for t in steps {
        s.gain_tech(who, t);
    }
    assert_eq!(
        row(&s),
        [2304, 3072, 3648, 1824, 192],
        "three upgrades: the Informer halved after its term"
    );
    assert_eq!(
        s.spell_range(spell::BRIBE, 1 - who, u),
        1152,
        "another leader"
    );
    let t = s.units[filler].ty.unwrap();
    s.tables.unit_types[t].combat.siege = true;
    assert_eq!(s.spell_range(spell::BRIBE, who, u), 192, "a siege unit");
    assert_eq!(
        s.spell_range(spell::INFORMER, who, u),
        3648,
        "not the Informer's"
    );
    s.tables.unit_types[t].combat.siege = false;
    s.tables.unit_types[t].cols.unit_flags2 |= crate::ai::ai_load::uflags2::SUPPLY_OR_HERO;
    assert_eq!(
        s.spell_range(spell::COUNTERINTEL, who, u),
        192,
        "a supply unit"
    );
    assert_eq!(
        s.spell_range(0x281, who, u),
        12 * 192,
        "the Sniper, no vehicle"
    );
    s.tables.unit_types[t].combat.obj_masks |= crate::combat::mask::VEHICLE;
    assert_eq!(s.spell_range(0x281, who, u), 192, "the Sniper on a vehicle");
}

/// **`get_job_time`'s spy arm** (`00675800`, item 3985, `docs/GOLDEN.md`
/// §178): with `SPIES_CRAFT_FASTER`'s prerequisite held, Bribe's and
/// the Informer's hold is halved for the caster's leader and no other,
/// and Counterintelligence's is not. Made to fail with the arm dropped
/// and with Counterintelligence let in.
#[test]
fn strategy_halves_bribe_and_the_informer_s_hold() {
    use crate::orders::{SpellType, spell};
    let (mut s, [_, spy, _, _]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let at = |c: i32| usize::try_from(c - spell::FIRST).unwrap();
    s.orders.spells[at(spell::BRIBE)].job_time = 100;
    s.orders.spells[at(spell::INFORMER)].job_time = 40;
    s.orders.spells[at(spell::COUNTERINTEL)].job_time = 40;
    let mut tree = s.tables.tech_tree.clone();
    let strategy = tree.add(crate::tech::TypeDef::plain("strategy", 0));
    tree.roles.spies_craft_faster_preq = Some(strategy);
    s.set_tech_tree(tree);
    let row = |s: &Sim| {
        [spell::BRIBE, spell::INFORMER, spell::COUNTERINTEL].map(|c| s.cast_job_time(spy, c))
    };
    assert_eq!(row(&s), [100, 40, 40]);
    let who = s.units[spy].owner;
    s.gain_tech(1 - who, strategy);
    assert_eq!(row(&s), [100, 40, 40], "another leader's");
    s.gain_tech(who, strategy);
    assert_eq!(row(&s), [50, 20, 40]);
}

/// **`get_job_time`'s Sabotage and Sniper arm** (`00675b16`–`00675b8a`,
/// item 5303, `docs/RECGAME.md` §164): the caster's leader's Spanish
/// bonus (`has_tribe_bonus(9)`) halves both crafts' hold, toward zero,
/// another nation's does not, and a caster that is Paoli
/// (`is(0x177, 1)`) takes 10 under any nation. Row 111's Spanish Elite
/// Special Forces shoots on its thirtieth frame, the row's 60 halved.
/// Made to fail with the halving dropped, with it keyed on the French,
/// and with Paoli's 10 dropped.
#[test]
fn spain_halves_sabotage_and_the_sniper_and_paoli_takes_ten() {
    use crate::cities::nations::power::{FRENCH, SPANISH};
    use crate::orders::{SpellType, spell};
    let (mut s, [_, _, _, filler]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let at = |c: i32| usize::try_from(c - spell::FIRST).unwrap();
    s.orders.spells[at(spell::SABOTAGE)].job_time = 45;
    s.orders.spells[at(spell::SNIPER)].job_time = 60;
    s.orders.spells[at(spell::BRIBE)].job_time = 100;
    let mut tree = s.tables.tech_tree.clone();
    while tree.types.len() <= 0x177 {
        tree.add(TypeDef::unit("filler", UnitTraits::default()));
    }
    s.set_tech_tree(tree);
    let paoli_ty = s.add_unit_type(UnitType {
        tree: Some(0x177),
        type_index: 0x177,
        ..UnitType::default()
    });
    let mut p = Unit::new(1, 0, Pos::new(4 * 768, 4 * 768), 20);
    p.ty = Some(paoli_ty);
    let paoli = s.add_unit(p);
    let row = |s: &Sim, u: usize| {
        [spell::SABOTAGE, spell::SNIPER, spell::BRIBE].map(|c| s.cast_job_time(u, c))
    };
    assert_eq!(row(&s, filler), [45, 60, 100], "no nation power");
    assert_eq!(row(&s, paoli), [10, 10, 100], "Paoli, no nation power");
    s.tech[1].power = Some(FRENCH);
    assert_eq!(row(&s, filler), [45, 60, 100], "the French");
    s.tech[1].power = Some(SPANISH);
    assert_eq!(row(&s, filler), [22, 30, 100], "the Spanish, toward zero");
    assert_eq!(row(&s, paoli), [10, 10, 100], "a Spanish Paoli");
}

/// **`cast_bribe`'s refusal refunds** (`00672d00`, item 3985,
/// `docs/GOLDEN.md` §178): a Bribe landing on a target of the caster's
/// own, or on one inside its owner's CEO's reach (`has_general(0,
/// 0x165)`), hands the craft's `MANA` back through `unpay_cast_costs`'
/// mana half, floored at 0, and copies no unit. Dead from a unit's
/// cast — `do_cast` asks `is_valid_target` on the land frame first —
/// and held here so the arm stays faithful. Made to fail with the
/// refund dropped and with the CEO test dropped.
#[test]
fn a_refused_bribe_hands_its_mana_back() {
    use crate::ai::ai_load::{UnitCols, uflags2};
    use crate::orders::{SpellType, spell};
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let at = |c: i32| usize::try_from(c - spell::FIRST).unwrap();
    s.orders.spells[at(spell::BRIBE)].mana = 200;
    s.orders.spells[at(spell::BRIBE)].from = [Some(super::SPY), None];
    let units = s.units.len();
    let t = crate::combat::Obj::Unit(filler);
    s.units[spy].mana_burn = 500;
    s.cast_on(spy, spell::BRIBE, t);
    assert_eq!(s.units[spy].mana_burn, 300, "its own target");
    s.units[spy].mana_burn = 150;
    s.cast_on(spy, spell::BRIBE, t);
    assert_eq!(s.units[spy].mana_burn, 0, "floored at 0");
    s.units[filler].owner = 0;
    s.units[filler].type_index = 0x165;
    let ty = s.units[filler].ty.unwrap();
    s.tables.unit_types[ty].cols = UnitCols {
        unit_flags2: uflags2::FLAG2_GENERAL,
        ..UnitCols::default()
    };
    s.units[spy].mana_burn = 500;
    s.cast_on(spy, spell::BRIBE, t);
    assert_eq!(s.units[spy].mana_burn, 300, "the CEO's reach");
    assert_eq!(s.units.len(), units, "no copy");
    assert_eq!(s.units[filler].owner, 0, "not taken");
}

/// **`do_cast`'s two `0x11000` writes** (`005ec932`, `005ec9a7`; item
/// 2804, `docs/GOLDEN.md` §105): a cloaked caster of a craft without
/// `l` is blown and fought — on the first, every-frame site not a Spy
/// and not the Sniper, on the cast frame's a Spy too. A craft with `l`
/// keeps the cloak, and a stealth-only unit holds its cast order, so
/// it is not cloaked at all. Made to fail with the cloak test dropped,
/// with the `l` test dropped, and with the Spy exemption dropped.
#[test]
fn a_cloaked_caster_of_a_craft_without_l_is_blown() {
    use crate::ai::ai_load::{UnitCols, uflags};
    use crate::orders::{SpellType, spell};
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let at = |c: i32| usize::try_from(c - spell::FIRST).unwrap();
    s.orders.spells[at(spell::BRIBE)].flags = 0;
    s.orders.spells[at(spell::INFORMER)].flags = super::craft::KEEP_CLOAK;
    s.orders.spells[at(0x281)].flags = 0;
    let cloak = |s: &mut Sim, u: usize, flags: u32| {
        let t = s.units[u].ty.unwrap();
        s.tables.unit_types[t].cols = UnitCols {
            unit_flags: flags,
            ..UnitCols::default()
        };
    };
    cloak(&mut s, spy, uflags::CLOAKED);
    cloak(&mut s, filler, uflags::CLOAKED);
    let reset = |s: &mut Sim, u: usize| {
        s.units[u].blown = false;
        s.units[u].fought = false;
    };
    let bits = |s: &Sim, u: usize| (s.units[u].blown, s.units[u].fought);
    // The first site: a cloaked non-Spy, the craft without `l`.
    s.cast_blow(filler, spell::BRIBE, true);
    assert_eq!(bits(&s, filler), (true, true));
    reset(&mut s, filler);
    s.cast_blow(filler, spell::INFORMER, true);
    s.cast_blow(filler, 0x281, true);
    assert_eq!(bits(&s, filler), (false, false), "`l`, and the Sniper");
    // A Spy is exempt at the first site and not at the second.
    s.cast_blow(spy, spell::BRIBE, true);
    assert_eq!(bits(&s, spy), (false, false));
    s.cast_blow(spy, spell::INFORMER, false);
    assert_eq!(bits(&s, spy), (false, false), "the Informer keeps it");
    s.cast_blow(spy, spell::BRIBE, false);
    assert_eq!(bits(&s, spy), (true, true));
    // Not cloaked: a stealth-only unit with its cast order held.
    cloak(&mut s, filler, uflags::STEALTH);
    reset(&mut s, filler);
    s.add_cast_order(filler, spell::BRIBE);
    s.cast_blow(filler, spell::BRIBE, false);
    assert_eq!(bits(&s, filler), (false, false));
    s.units[filler].orders.clear();
    assert!(s.unit_is_cloaked(filler), "idle, it is");
}

/// **A stop takes a held cast and nothing else** (item 3913,
/// `Group::action_stop_spell@006fd7a0`, `docs/GOLDEN.md` §160): a
/// member whose action is a `CASTORDER` loses its orders and its
/// `spell_time`; one whose action is a move keeps both, as run1507's
/// Spy would during its walk to the ring. Made to fail with the cast
/// test dropped, and with the `spell_time` write dropped.
#[test]
fn a_stop_takes_a_held_cast_and_nothing_else() {
    use crate::orders::{MoveKind, QueuePos, spell};
    let (mut s, [general, spy, _, _]) = casters(Tuning::RON);
    s.add_cast_order(spy, spell::INFORMER);
    s.units[spy].spell_time = 15;
    s.add_move_order(
        general,
        Pos::new(768, 768),
        MoveKind::MoveTo,
        QueuePos::New,
        true,
    );
    s.units[general].spell_time = 7;
    let mut g = crate::groups::group::Group::stack(1);
    s.group_add(&mut g, spy);
    s.group_add(&mut g, general);
    assert_eq!(s.group_action_stop_spell(&g), 1);
    assert!(s.units[spy].orders.is_empty(), "the cast is closed");
    assert_eq!(s.units[spy].spell_time, 0);
    assert_eq!(s.units[general].orders.len(), 1, "a move is not a cast");
    assert_eq!(s.units[general].spell_time, 7);
}

/// **Bribe's target arm** (`SpellTypeData::is_valid_target@006763c0`,
/// item 2812): an enemy's armed, land, non-spy, non-worker unit; a
/// building, an unarmed unit, a Spy, a worker, an ally and a peace
/// partner are refused. Made to fail with the war test and with the
/// armed test dropped.
#[test]
fn bribe_takes_only_an_enemy_s_armed_land_unit() {
    use crate::combat::Obj;
    use crate::orders::{SpellType, spell};
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    s.orders.spells[usize::try_from(spell::BRIBE - spell::FIRST).unwrap()].flags =
        0x2 | 0x20 | 0x80;
    let target = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = s.units[filler].ty;
        u
    });
    s.units[target].owner = 0;
    let t = Obj::Unit(target);
    s.units[spy].owner = 1;
    assert!(!s.spell_valid_target(spell::BRIBE, 1, t), "at peace");
    s.declare_war(0, 1);
    assert!(!s.spell_valid_target(spell::BRIBE, 1, t), "unarmed");
    let ty = s.units[target].ty.unwrap();
    s.tables.unit_types[ty].combat.attack = 5;
    assert!(
        s.spell_valid_target(spell::BRIBE, 1, t),
        "an enemy's soldier"
    );
    assert!(
        !s.spell_valid_target(spell::BRIBE, 1, Obj::Unit(spy)),
        "its own"
    );
}

/// **The Sniper's target arm** (`SpellTypeData::is_valid_target@006763c0`'s
/// `0x281`, item 2971): an enemy's armed land unit; refused unarmed, a
/// worker's line aside, and in the air. Made to fail with the armed
/// test dropped.
#[test]
fn sniper_takes_only_an_enemy_s_armed_land_unit() {
    use crate::combat::Obj;
    use crate::orders::{SpellType, spell};
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    s.orders.spells[usize::try_from(0x281 - spell::FIRST).unwrap()].flags = 0x2 | 0x20;
    let target = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = s.units[filler].ty;
        u
    });
    let t = Obj::Unit(target);
    s.declare_war(0, 1);
    assert!(!s.spell_valid_target(0x281, 1, t), "unarmed");
    let ty = s.units[target].ty.unwrap();
    s.tables.unit_types[ty].combat.attack = 5;
    assert!(s.spell_valid_target(0x281, 1, t), "an enemy's soldier");
    assert!(
        !s.spell_valid_target(0x281, 0, Obj::Unit(spy)),
        "no war arm for its own side"
    );
}

/// **Counterintelligence's target arm** (`0x277`, item 2971): one's own
/// is a target only once infiltrated; an enemy's only if it is a Spy.
/// Made to fail with the infiltrated test dropped and with the Spy
/// test dropped.
#[test]
fn counterintelligence_takes_an_infiltrated_friend_or_an_enemy_spy() {
    use crate::combat::Obj;
    use crate::orders::{SpellType, spell};
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    s.orders.spells[usize::try_from(spell::COUNTERINTEL - spell::FIRST).unwrap()].flags =
        0x2 | 0x10 | 0x20;
    let friend = Obj::Unit(filler);
    assert!(
        !s.spell_valid_target(spell::COUNTERINTEL, 1, friend),
        "not infiltrated"
    );
    s.units[filler].infiltrated = 1;
    assert!(
        s.spell_valid_target(spell::COUNTERINTEL, 1, friend),
        "infiltrated"
    );
    let foe_filler = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = s.units[filler].ty;
        u
    });
    let foe_spy = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = s.units[spy].ty;
        u
    });
    s.declare_war(0, 1);
    assert!(
        !s.spell_valid_target(spell::COUNTERINTEL, 1, Obj::Unit(foe_filler)),
        "an enemy soldier"
    );
    assert!(
        s.spell_valid_target(spell::COUNTERINTEL, 1, Obj::Unit(foe_spy)),
        "an enemy Spy"
    );
}

/// **Counterintelligence's body** (`SpellType::cast_counterintel@00673740`,
/// item 3920, `docs/GOLDEN.md` §167): an enemy's Spy dies with `dtype`
/// 2 and leaves a death object; one's own infiltrated unit only loses
/// its `infiltrated`. Made to fail with the kill dropped, with `dtype`
/// 0, and with the alliance test inverted.
#[test]
fn counterintelligence_kills_an_enemy_spy_and_clears_a_friend() {
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let foe_spy = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = s.units[spy].ty;
        u
    });
    s.units[foe_spy].on_map = true;
    s.declare_war(0, 1);
    let deaths = s.combat.deaths.len();
    s.cast_counterintel(1, foe_spy);
    assert!(!s.units[foe_spy].alive(), "the enemy Spy is dead");
    assert_eq!(s.combat.deaths.len(), deaths + 1, "a death object, dtype 2");
    s.units[filler].infiltrated = 1;
    let owner = s.units[filler].owner;
    s.cast_counterintel(owner, filler);
    assert!(s.units[filler].alive(), "one's own unit lives");
    assert_eq!(s.units[filler].infiltrated, 0, "and is cleared");
}

/// **Bribe's conversion** (`SpellType::cast_bribe@00672d00`'s unit arm,
/// `Unit::swap_team@006118d0`, item 2823): a copy is born under the
/// caster's owner carrying the damage and the facing, the old unit is
/// closed without a death and held thirty frames, and the caster's
/// leader counts one. **The two angles are copied each from its own**
/// (item 3999, run1554's `1/7` → `0/10`): the figure's `angle`
/// (`facing`) and the unit's (`heading`), so a copy of a figure still
/// turning is born still turning — and with `guy_flags & 2` clear
/// (`frame_facing` on its `facing`), so its first `Guy::move` turns it.
/// Made to fail with the counter dropped, with the old unit left
/// standing, with the damage not carried, with `heading` copied into
/// both (item 3985's reading), with `facing` copied into both, and with
/// `frame_facing` left at the birth's (the seeded facing is not
/// [`crate::movement::Angle::INITIAL`], or that one passes).
#[test]
fn bribe_swaps_a_unit_s_team_and_closes_the_old_one() {
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let target = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = s.units[filler].ty;
        u
    });
    s.units[spy].owner = 1;
    s.units[target].health = 15;
    s.units[target].max_health = 20;
    s.units[target].movement.heading = crate::movement::Angle(0x1200_0000);
    s.units[target].movement.facing = crate::movement::Angle(0x6600_0000);
    let bribes = s.tech[1].bribes;
    let before = s.units.len();
    let n = s.cast_bribe_unit(spy, target).expect("a copy is born");
    assert!(s.units.len() > before || n < before, "a unit is made");
    assert_eq!(s.units[n].owner, 1, "under the caster's owner");
    assert_eq!(
        s.units[n].max_health - s.units[n].health,
        5,
        "damage carried"
    );
    assert_eq!(
        s.units[n].movement.facing,
        crate::movement::Angle(0x6600_0000),
        "the figure's angle (`GuyData +0x18`)"
    );
    assert_eq!(
        s.units[n].movement.heading,
        crate::movement::Angle(0x1200_0000),
        "the unit's angle (`UnitData +0x50`)"
    );
    assert_eq!(
        s.units[n].movement.frame_facing, s.units[n].movement.facing,
        "the copy is no turn: `guy_flags & 2` clear"
    );
    assert!(!s.units[target].alive(), "the old one is closed");
    assert_eq!(s.units[target].hold_frames, Sim::CLOSE_HOLD);
    assert_eq!(s.tech[1].bribes, bribes + 1, "the leader's +0x8f4");
    assert!(s.cast_bribe_unit(spy, n).is_none(), "its own: nothing");
}

/// **Bribe's copy takes the old unit's `unit_masks` and `flags` whole**
/// (`Unit::swap_team@006118d0`, item 4735, `docs/COMBAT.md` §91):
/// `unit_masks = new & 0x40000 | old & !0x40000` and `flags = new & 0x40 |
/// old & 0xbf`. run1797's bribed Iroquois Assault Infantry print the
/// attrition mark with no period, `blown`, `fought` and `cant_reach` on
/// their birth frame. Made to fail with the mark carried as the period,
/// with `blown` not copied and with the `flags` byte not copied.
#[test]
fn bribe_s_copy_takes_the_old_unit_s_masks_and_flags() {
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let target = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = s.units[filler].ty;
        u
    });
    s.units[spy].owner = 1;
    let t = &mut s.units[target];
    (t.attrition, t.attrition_mark) = (48, true);
    (t.blown, t.fought, t.cant_reach) = (true, true, true);
    let n = s.cast_bribe_unit(spy, target).expect("a copy is born");
    let c = &s.units[n];
    assert!(c.attrition_mark, "unit_masks & 0x80 carried");
    assert_eq!(c.attrition, 0, "and not the period (`+0x9e`)");
    assert!(c.blown && c.fought, "unit_masks & 0x11000 carried");
    assert!(c.cant_reach, "flags & 0x10 carried");
}

/// **A bribed squad's dead figure leaves the world, and a live one turns**
/// (`Unit::swap_team@006118d0:72`, item 4769, `docs/RECGAME.md` §12.3).
/// The copy's `flags & 1`, just taken from the old figure, picks the arm:
/// clear, `Object::remove_from_world@00647970` unthreads the copy from
/// its birth cell's chain and leaves its unit point where `init_unit`
/// put it; set, `set_new_location(…, 1, 1)` moves it with the turn,
/// whose snap writes guy 0's `last_angle` from the unit's `angle`, and
/// the per-guy loop then puts the old figure's `angle` back. run1784's
/// 4469: who=2 bribes a Riflemen squad whose third figure is dead.
///
/// Made to fail with the dead arm taking `set_new_location` (the copy
/// stays its birth cell's head), and with the live arm's turn dropped.
#[test]
fn a_bribed_squad_s_dead_figure_leaves_the_world_and_a_live_one_turns() {
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let ty = s.units[filler].ty.expect("a type");
    s.tables.unit_types[ty].combat.uber_size = 2;
    s.tables.unit_types[ty].hits = 20;
    let at = Pos::new(3 * 768 + 24, 3 * 768 + 24);
    let captain = s.init_unit(0, ty, at);
    let tail = s.units[captain].o_down.expect("the squad's second figure");
    // The tail dies away from the captain, still on the squad's links.
    let far = Pos::new(6 * 768 + 24, 6 * 768 + 24);
    s.set_new_location(tail, far, true);
    s.units[tail].health = 0;
    s.units[spy].owner = 1;
    let heading = crate::movement::Angle(0x1200_0000);
    let facing = crate::movement::Angle(0x6600_0000);
    s.units[captain].movement.heading = heading;
    s.units[captain].movement.facing = facing;
    let n = s.cast_bribe_unit(spy, captain).expect("a copy is born");
    let m = s.units[n].o_down.expect("the copy's second figure");
    assert!(
        s.units[n].alive() && !s.units[m].alive(),
        "the dead one copied dead"
    );
    // The dead copy: off the chain, its point `init_unit`'s.
    let born = s.units[n].pos;
    assert_eq!(s.units[m].pos, born, "the dead copy's unit point stays");
    assert_ne!(s.units[m].pos.cell(), far.cell());
    let (up, down, ..) = s.unit_chain_words(m);
    assert_eq!((up, down), (-1, -1), "the dead copy is unthreaded");
    let cell = s.object_chain(born.cell());
    assert!(
        !cell.contains(&crate::combat::Obj::Unit(m)),
        "the dead copy is not on its birth cell's chain: {cell:?}"
    );
    assert_eq!(s.unit_chain_words(n).0, -1, "the live copy heads its cell");
    // The live copy: the figure keeps the old angle, `last_angle` the turn's.
    assert_eq!(s.units[n].movement.facing, facing, "`+0x18` copied back");
    let last = s.units[n].guys.first().and_then(|g| g.last).map(|l| l.1);
    assert_eq!(last, Some(heading), "`+0x1c` snapped to the unit's angle");
}

/// **A bribe's copy of a closed figure stays closed, whatever its hits**
/// (item 5464, `docs/RECGAME.md` §202, §204; `Unit::swap_team@006118d0`):
/// the copy takes the old figure's `damage` (`:54`) and `flags` byte (`:63`),
/// so a copy whose `flags & 1` is clear is a closed slot, and takes
/// `Object::remove_from_world` (`:73`), even where the new owner's type has
/// hits enough to leave it some. Row 1169's 18,410 (run2835): who 5 bribes
/// who 2's Elite Javelineers `2/42` (110 hits), two of whose three figures
/// are closed, into Arquebusiers of 132; the copies `5/111` and `5/112`
/// read 22 hits, and theirs never writes them to the units line.
///
/// Made to fail with `copy_figure` leaving the copy's slot bit set (ours'
/// copies open at 22 hits and walked by the units line).
#[test]
fn a_bribed_squad_s_closed_figure_stays_closed_in_a_type_of_more_hits() {
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let ty = s.units[filler].ty.expect("a type");
    s.tables.unit_types[ty].combat.uber_size = 2;
    s.tables.unit_types[ty].hits = 20;
    let at = Pos::new(3 * 768 + 24, 3 * 768 + 24);
    let captain = s.init_unit(0, ty, at);
    let tail = s.units[captain].o_down.expect("the squad's second figure");
    // The old owner's hits are 15 where the copy's are 20: the tail closes
    // at 15 damage, and its copy reads 20 − 15 = 5 hits.
    s.units[tail].max_health = 15;
    s.units[tail].health = 0;
    assert!(!s.units[tail].open(), "the old figure is closed");
    s.units[spy].owner = 1;
    let n = s.cast_bribe_unit(spy, captain).expect("a copy is born");
    let m = s.units[n].o_down.expect("the copy's second figure");
    assert_eq!(s.units[m].health, 5, "the copy holds hits");
    assert!(s.units[n].open(), "the live figure's copy is open");
    assert!(!s.units[m].open(), "the closed figure's copy is closed");
    assert!(!s.units[m].alive(), "and so not alive");
    let (up, down, ..) = s.unit_chain_words(m);
    assert_eq!((up, down), (-1, -1), "the closed copy is unthreaded");
    // The units line walks the copy squad's captain and not its closed tail.
    let mut walked = s.clone();
    walked.units[m].owner = 7;
    assert_eq!(
        walked.checksum_units_adler(),
        s.checksum_units_adler(),
        "the closed copy is not on the units line"
    );
}

/// **A bribed figure's copy stands where the old figure stood** (item 5316,
/// `docs/RECGAME.md` §166; `Unit::swap_team@006118d0:84`–`:105`): the
/// per-guy loop copies `+0xc`, `+0x10` and `+0x14` after
/// `set_new_location(…, 1, 1)` put the unit on the old unit's point, so a
/// victim that stepped earlier in the frame, its figure ten behind, hands
/// the copy a figure ten behind as well, and the occupancy's next
/// `move_unit` clears round that point. Row 57's `1/95` on 9309: unit at
/// (48890, 37147), figure at (48900, 37157); the copy `5/134` reads
/// `last_x` 48900 and `last_speed` 40 on 9310.
///
/// Made to fail with the copy's point written in the dead arm alone (the
/// figure on the unit's point), and with `coll_at` left on the unit's.
#[test]
fn a_bribed_figure_s_copy_stands_where_the_old_figure_stood() {
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let ty = s.units[filler].ty.expect("a type");
    s.tables.unit_types[ty].hits = 20;
    let at = Pos::new(3 * 768 + 24, 3 * 768 + 24);
    let target = s.add_unit({
        let mut u = Unit::new(0, 0, at, 20);
        u.ty = s.units[filler].ty;
        u
    });
    let behind = Pos::new(at.x + 10, at.y + 10);
    s.units[target].movement.body.pos = behind;
    s.units[spy].owner = 1;
    let n = s.cast_bribe_unit(spy, target).expect("a copy is born");
    assert_eq!(s.units[n].pos, at, "the unit on the old unit's point");
    assert_eq!(
        s.units[n].movement.body.pos, behind,
        "guy 0's `+0xc`/`+0x10` copied from the old figure"
    );
    assert_eq!(
        s.units[n].coll_at,
        Some(behind),
        "the next `move_unit` clears round the figure's point"
    );
}

/// **A bribed packer's crew keep the packed pieces they were born on**
/// (`Unit::swap_team@006118d0:81`–`105`, item 5049, `docs/RECGAME.md`
/// §20.5.2). A type that packs is born packed (`Unit::init@00612100:376`),
/// so `init_unit` pieces all four figures of the copy on the packed piece
/// (`get_unit_gpiece`'s gender slot, `+0x18c0`). The masks copied from an
/// unpacked old unit clear the bit, and `swap_team` re-pieces `0 ..
/// guy_mark` alone: guy 0 goes back to the plain piece and the crew stay.
/// Row 81's `2/26` on 11116: 218, 19226, 31898, 44570.
///
/// Made to fail with `copy_figure`'s re-piece put back as
/// `Unit::update_gpiece` (the crew re-pieced plain).
#[test]
fn a_bribed_packer_s_crew_keep_their_packed_pieces() {
    use crate::units::anim::{PIECES_PER_CREW, PIECES_PER_GENDER};
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let ty = s.units[filler].ty.expect("a type");
    let t = 0x32 + 20;
    s.tables.unit_types[ty].type_index = t;
    s.tables.unit_types[ty].combat.crew_size = 3;
    s.tables.unit_types[ty].combat.packs = true;
    let plain = |n: i32| t - 0x32 + PIECES_PER_CREW * n;
    for n in 0..4 {
        for p in [plain(n), plain(n) + PIECES_PER_GENDER] {
            s.roster.art.insert_piece_lengths(
                p,
                [(crate::units::anim::DEFAULT, 31u32)].into_iter().collect(),
            );
        }
    }
    let target = s.init_unit(0, ty, Pos::new(3 * 768 + 24, 3 * 768 + 24));
    assert!(s.units[target].combat.packed, "born packed");
    let born: Vec<i32> = s.units[target].guys.iter().map(|g| g.gpiece).collect();
    assert_eq!(
        born,
        (0..4)
            .map(|n| plain(n) + PIECES_PER_GENDER)
            .collect::<Vec<_>>(),
        "a packed figure's piece is the gender slot"
    );
    // Unpacked, as `cast_unpack` leaves it: every figure re-pieced plain.
    s.units[target].combat.packed = false;
    s.update_gpiece(target);
    s.units[spy].owner = 1;
    let n = s.cast_bribe_unit(spy, target).expect("a copy is born");
    assert!(!s.units[n].combat.packed, "the old unit's mask copied");
    let copy: Vec<i32> = s.units[n].guys.iter().map(|g| g.gpiece).collect();
    assert_eq!(
        copy,
        vec![
            plain(0),
            plain(1) + PIECES_PER_GENDER,
            plain(2) + PIECES_PER_GENDER,
            plain(3) + PIECES_PER_GENDER,
        ],
        "guy 0 re-pieced, the crew left on init_unit's packed piece"
    );
}

/// **A bribed unit's trackless crew face the unit's angle, not guy 0's**
/// (`Unit::swap_team@006118d0`, item 5201, `docs/RECGAME.md` §81): the
/// copy's `set_new_location(…, 1, 1)` snaps guy 0 and, through
/// `Guy::set_angle@005d9010:64`'s crew loop, every crew figure to the
/// unit's `angle` (`+0x50`); the per-guy loop then copies the old figure's
/// `angle` (`+0x18`) back onto the squad alone. Row 85's who 1 `88` (TI
/// 269), bribed by who 1 on the tick from 9327: guy 0 prints −2029096344 and guys 1
/// and 3 (trackless) print 1927872512, `angle` and `des_angle`, in theirs.
/// Guy 0's next `Guy::do_turn` turns them with it (`005d97a0:37`).
///
/// Made to fail with the crew's own angle left unset in the copy.
#[test]
fn a_bribed_unit_s_trackless_crew_face_the_unit_s_angle() {
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let ty = s.units[filler].ty.expect("a type");
    s.tables.unit_types[ty].combat.crew_size = 3;
    s.tables.unit_types[ty].hits = 20;
    let target = s.init_unit(0, ty, Pos::new(3 * 768 + 24, 3 * 768 + 24));
    assert_eq!(s.units[target].guys.len(), 4, "guy 0 and three crew");
    assert!(
        s.units[target].alive(),
        "a live figure, set down by the copy"
    );
    let (heading, facing) = (
        crate::movement::Angle(1_927_872_512),
        crate::movement::Angle(-2_029_096_344),
    );
    s.units[target].movement.heading = heading;
    s.units[target].movement.facing = facing;
    s.units[spy].owner = 1;
    let n = s.cast_bribe_unit(spy, target).expect("a copy is born");
    // `guy_record` starts at `+0x8`.
    let word = |s: &Sim, g: usize, off: usize| {
        let b = s.guy_record(n, g);
        i32::from_le_bytes(b[off - 8..off - 4].try_into().expect("four bytes"))
    };
    assert_eq!(word(&s, 0, 0x18), facing.0, "guy 0: the old figure's angle");
    for g in 1..4 {
        assert!(s.units[n].guys[g].follow.is_none(), "a trackless figure");
        assert_eq!(word(&s, g, 0x18), heading.0, "guy {g}: the unit's angle");
        assert_eq!(word(&s, g, 0x64), heading.0, "guy {g}: its des_angle");
    }
    // Guy 0's next turn turns them with it.
    let to = crate::movement::Angle(facing.0.wrapping_add(0x0100_0000));
    s.do_turn_anim(n, facing, to, heading);
    s.units[n].movement.facing = to;
    for g in 1..4 {
        assert_eq!(word(&s, g, 0x18), to.0, "guy {g}: turned with guy 0");
    }
}

/// **A bribed figure's copy takes the old figure's stored `z`, not the
/// ground under it** (`Unit::swap_team@006118d0:92`, item 5634,
/// `docs/RECGAME.md` §258): the per-guy loop copies `+0x14` with the point.
/// Row 2044's who 3 bribes `5/89`'s squad on tick 23,902; that figure, dead,
/// stands held at 48 where a terraform left the ground at 51, and its copy
/// `3/22` hands the 48 on to the Advanced Fighter born on its number.
///
/// Its `last_z` is not in the loop: `set_new_location`'s `param_3` left the
/// ground there.
#[test]
fn a_bribed_figure_s_copy_keeps_the_old_figure_s_held_height() {
    for (held, dead) in [(None, false), (Some(48), false), (Some(48), true)] {
        let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
        let ty = s.units[filler].ty.expect("a type");
        s.tables.unit_types[ty].hits = 20;
        let target = s.init_unit(0, ty, Pos::new(3 * 768 + 24, 3 * 768 + 24));
        let ground = s.guy_stored_z(target, 0).0;
        assert_ne!(ground, 48, "the held height is not the ground's");
        let at = s.units[target].movement.body.pos;
        s.units[target].guys[0].z_held = held.map(|z| (at, z));
        if dead {
            s.units[target].health = 0;
        }
        s.units[spy].owner = 1;
        let n = s.cast_bribe_unit(spy, target).expect("a copy is born");
        assert_eq!(s.units[n].movement.body.pos, at, "the figure's point");
        assert_eq!(
            s.guy_stored_z(n, 0),
            (held.unwrap_or(ground), ground),
            "held {held:?}, dead {dead}: z, last_z"
        );
    }
}

/// **A bribed figure's copy lights its disc where it is set down**
/// (`Unit::set_new_location@005f8d20`'s `update_seen(param_3 == 0)`, item
/// 4838, `docs/VISION.md` §6). `Unit::swap_team` moves each live copy from
/// `init_unit`'s point to the old figure's with `(…, 1, 1)`, and the
/// half-cell change inside the call lights the copy's whole disc under the
/// caster's owner. The sample's 17236: who=3 bribes who=2's Fusiliers, and
/// `2/85`'s copy `3/184` lights who=3's bit round fog (24, 52), where it
/// was set down, not round (27, 48), where it was born.
///
/// Made to fail with the `moved_to` call dropped from the live arm.
#[test]
fn a_bribed_figure_s_copy_lights_its_disc_where_it_is_set_down() {
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    let ty = s.units[filler].ty.expect("a type");
    s.tables.unit_types[ty].combat.uber_size = 2;
    s.tables.unit_types[ty].hits = 20;
    s.tables.unit_types[ty].los = 4;
    let (w, h) = (s.world.width() as usize, s.world.height() as usize);
    assert!(s.world.set_fog(vec![0; w * h * 4]), "a fogged world");
    let at = Pos::new(3 * 768 + 24, 3 * 768 + 24);
    let captain = s.init_unit(0, ty, at);
    let tail = s.units[captain].o_down.expect("the squad's second figure");
    // The tail stands, alive, far from where its copy will be born.
    let far = Pos::new(6 * 768 + 24, 6 * 768 + 24);
    s.set_new_location(tail, far, true);
    let (fx, fy) = (far.x.div_euclid(384), far.y.div_euclid(384));
    assert_eq!(
        s.world.seen(fx, fy).unwrap_or(0) & 2,
        0,
        "who=1 sees nothing there yet"
    );
    s.units[spy].owner = 1;
    let n = s.cast_bribe_unit(spy, captain).expect("a copy is born");
    let m = s.units[n].o_down.expect("the copy's second figure");
    assert_eq!(
        s.units[m].pos, far,
        "the copy is set down at the old figure's point"
    );
    assert_eq!(
        s.world.seen(fx, fy).unwrap_or(0) & 2,
        2,
        "the copy's disc is lit for who=1 where it stands"
    );
}

/// What one frame of each parity takes back from a `mana_burn` of 100.
fn steps(s: &mut Sim, u: usize) -> [i16; 2] {
    [10, 11].map(|frame| {
        s.units[u].mana_burn = 100;
        s.recover_mana(u, frame);
        100 - s.units[u].mana_burn
    })
}

/// **`SPIES_GENERALS_RECOVER_CRAFT` doubles a General's and a Spy's
/// rate** (`Unit::process@00610bc0:610f2d`, item 1673): the Persian
/// General `1/150` of the coverage pair runs `mana_burn` 12, 10, ... 0
/// on 3838..3844 under All Technologies, two a frame, and so ours' 480
/// on 3864 kept it from the Create Decoys cast the original laid. The
/// gate is the bonus's prerequisite tech held; the doubling is `r *=
/// 2` on a General or a Spy, not on any other caster.
///
/// Made to fail with the arm dropped and with the gate read as held.
#[test]
fn the_recover_craft_bonus_doubles_a_generals_and_a_spys_rate() {
    let (mut s, [general, spy, _, filler]) = casters(Tuning::RON);
    s.tables.tech_tree.roles.spy_general_recover_preq = Some(0x40);
    s.tech[1].tech.resize(0x41, false);
    assert_eq!(steps(&mut s, general), [1, 1], "the prerequisite not held");
    s.tech[1].tech[0x40] = true;
    assert_eq!(steps(&mut s, general), [2, 2], "held: the General");
    assert_eq!(steps(&mut s, spy), [2, 2], "held: the Spy");
    assert_eq!(steps(&mut s, filler), [1, 1], "held: a caster of no line");
}

/// **A supplier's pool is `MANA × (get_supply_upgrade + 1)`**
/// (`UnitData::mana@00609a50`, `609a8f`..`609aac`; item 3630,
/// `docs/AI.md` §331): run1292's Monarch `1/17` (TypeIndex 354, a
/// supplier) holds 2000 under one supply upgrade on 1946, so the hero
/// arm's Create Decoy is afforded at `mana_burn` 767 where 1000 was
/// not. The steps are a count, not a prefix; a General (no
/// `SUPPLY_OR_HERO`) and another leader's supplier keep `MANA`.
///
/// Made to fail with the multiple dropped and with it on every unit.
#[test]
fn a_suppliers_pool_grows_with_the_supply_upgrade() {
    use crate::ai::ai_load::{UnitCols, uflags2};
    let mut s = Sim::new(Tuning::RON, World::new(8, 8), 2);
    let mut tree = crate::tech::TechTree::new();
    let steps = [
        tree.add(TypeDef::plain("step one", 0)),
        tree.add(TypeDef::plain("step two", 0)),
        tree.add(TypeDef::plain("step three", 0)),
    ];
    tree.roles.supply_upgrade_preq = steps.map(Some);
    s.set_tech_tree(tree);
    let ty = |s: &mut Sim, flags2: u32| {
        s.add_unit_type(UnitType {
            mana: 1000,
            cols: UnitCols {
                unit_flags2: flags2,
                ..UnitCols::default()
            },
            ..UnitType::default()
        })
    };
    let monarch = ty(&mut s, uflags2::SUPPLY_OR_HERO);
    let general = ty(&mut s, uflags2::FLAG2_GENERAL);
    let unit = |s: &mut Sim, who: u8, t: usize| {
        let mut u = Unit::new(who, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = Some(t);
        s.add_unit(u)
    };
    let mine = unit(&mut s, 1, monarch);
    let theirs = unit(&mut s, 0, monarch);
    let hero = unit(&mut s, 1, general);
    assert_eq!(s.unit_mana(mine), 1000, "no upgrade");
    s.gain_tech(1, steps[2]);
    assert_eq!(s.unit_mana(mine), 2000, "one step, the last");
    assert_eq!(s.unit_mana(theirs), 1000, "another leader's supplier");
    assert_eq!(s.unit_mana(hero), 1000, "a General is no supplier");
    s.units[mine].mana_burn = 767;
    assert_eq!(s.mana_left(mine), 1233, "Create Decoy's 1000 afforded");
    s.gain_tech(1, steps[0]);
    s.gain_tech(1, steps[1]);
    assert_eq!(s.unit_mana(mine), 4000, "all three");
}

/// **A French General takes back two a frame** (`docs/AI.md` §119,
/// item 1470): `Unit::process@00610bc0`'s `r` is 4 under
/// `has_tribe_bonus(10)` and `is(GENERAL, 1)`, and `((frame & 1) + r)
/// / 2` is 2 on either parity; anyone else's `r = 2` is 1 on either.
/// run632's `1/79`, a French General, 102 on 11376 and 64 on 11395.
/// Memnon's `MEMNON_REGEN_RATE` 2/1 (512) doubles his `r` to 4, and a
/// modded 3/2 (384) takes it to 3: one and two by parity. A French
/// General's pool is `(FRENCH_SPECIAL_CRAFT + 100) × MANA / 100`.
///
/// Made to fail with the craft rate back at 2 for everyone, and with
/// the bonus on the Spy (`is(GENERAL, 1)` alone gates it).
#[test]
fn a_french_general_recovers_craft_twice_as_fast() {
    let (mut s, [general, spy, memnon, filler]) = casters(Tuning::RON);
    assert_eq!(steps(&mut s, general), [1, 1], "no nation power");
    s.tech[1].power = Some(crate::cities::nations::power::FRENCH);
    assert_eq!(steps(&mut s, general), [2, 2], "the French General");
    assert_eq!(steps(&mut s, spy), [1, 1], "a French Spy");
    assert_eq!(steps(&mut s, filler), [1, 1], "a French caster of no line");
    assert_eq!(steps(&mut s, memnon), [2, 2], "Memnon, 512 × 2 >> 8");
    assert_eq!(s.unit_mana(general), 1000, "the bonus ships as 0%");

    let mut modded = Tuning::RON;
    modded.memnon_regen_rate = 384;
    modded.french_special_craft = 20;
    let (mut s, [general, _, memnon, filler]) = casters(modded);
    assert_eq!(steps(&mut s, memnon), [1, 2], "Memnon at 3/2: r = 3");
    assert_eq!(s.unit_mana(general), 1000, "not French");
    s.tech[1].power = Some(crate::cities::nations::power::FRENCH);
    assert_eq!(s.unit_mana(general), 1200, "(20 + 100) × 1000 / 100");
    assert_eq!(s.unit_mana(filler), 1000, "only a General's pool");
}

/// **A Spy in range of its Bribe marks itself** (item 4728,
/// `docs/COMBAT.md` §90; `Unit::do_cast@005ebfe0` at `5ec5a6` and
/// `5ec945`): on each in-range step of a targeted craft on another
/// player's object the caster takes `flags |= 0x80`
/// ([`crate::Unit::attacking`]), and a Bribe also takes `unit_masks2 |=
/// 0x60`. `Unit::process_cloak@005e1c20`'s 512-frame pass peels the mark
/// a bit at a time: `0x40` first, `0x20` on the next pass, and a fought
/// unit loses `0x40` only. Made to fail with each write dropped and
/// with the pass's two arms swapped.
#[test]
fn a_bribing_spy_takes_the_attack_flag_and_the_bribe_mark_and_the_pass_peels_it() {
    use crate::combat::Obj;
    use crate::combat::umask2::{BRIBE_HIGH, BRIBE_LOW, BRIBE_MARK};
    use crate::orders::{Body, CastOrder, Order, SpellType, spell};
    let (mut s, [_, spy, _, filler]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let bribe = usize::try_from(spell::BRIBE - spell::FIRST).unwrap();
    s.orders.spells[bribe].flags = 0x2 | 0x20 | 0x80;
    s.orders.spells[bribe].job_time = 100;
    let target = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(3 * 768, 3 * 768), 20);
        u.ty = s.units[filler].ty;
        u
    });
    s.units[target].owner = 0;
    let ty = s.units[target].ty.unwrap();
    s.tables.unit_types[ty].combat.attack = 5;
    s.declare_war(0, 1);
    s.units[spy].owner = 1;
    assert!(s.spell_valid_target(spell::BRIBE, 1, Obj::Unit(target)));
    let order = CastOrder {
        spell: spell::BRIBE,
        paid: false,
        target: Some(Obj::Unit(target)),
        at: s.units[target].pos,
    };
    s.units[spy].orders.push_back(Order {
        flags: 0,
        body: Body::Cast(order),
    });
    assert!(!s.units[spy].attacking);
    s.do_cast_targeted(spy, order);
    assert_eq!(s.units[spy].spell_time, 1, "an in-range step");
    assert!(s.units[spy].attacking, "flags 0x80");
    assert_eq!(s.units[spy].unit_masks2 & BRIBE_MARK, BRIBE_MARK, "0x60");

    // The pass, on the unit's own 512th frame.
    let o = i64::from(s.units[spy].index);
    let pass = |s: &mut Sim, k: i64| {
        s.units[spy].orders.clear();
        let frame = 512 * k - o;
        s.frame = frame;
        s.process_unit(spy, frame, &mut Vec::new());
        s.units[spy].unit_masks2 & BRIBE_MARK
    };
    s.units[spy].fought = false;
    assert_eq!(pass(&mut s, 10), BRIBE_LOW, "the high bit first");
    assert_eq!(pass(&mut s, 11), 0, "the low bit on the next pass");
    s.units[spy].unit_masks2 |= BRIBE_MARK;
    s.units[spy].fought = true;
    assert_eq!(
        pass(&mut s, 12),
        BRIBE_LOW,
        "a fought pass: the high bit only"
    );
    assert!(!s.units[spy].fought, "and the fought bit goes");
    s.units[spy].unit_masks2 = (s.units[spy].unit_masks2 & !BRIBE_MARK) | BRIBE_HIGH;
    assert_eq!(pass(&mut s, 13), 0, "the high bit alone");
}

/// **A dead target hands the cast to its squad's captain** (item 4765,
/// `docs/RECGAME.md` §12.3; `Unit::do_cast@005ebfe0` at `5ec151`..
/// `5ec182`): the target's `flags & 1` clear, `get_captain` (the `o_up`
/// walk) names another `o`, and the order is rewritten to it, paid and
/// kept. A dead head is its own captain and the order goes. Row 83's
/// Commando `2/149` and the Riflemen `1/58` → `1/57` on 4154. Made to
/// fail with the arm dropped (the order goes, its mana handed back).
#[test]
fn a_dead_target_hands_the_sniper_to_its_squad_s_captain() {
    use crate::combat::Obj;
    use crate::orders::{Body, CastOrder, Order, SpellType, spell};
    let (mut s, [_, _, _, caster]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let sniper = usize::try_from(0x281 - spell::FIRST).unwrap();
    s.orders.spells[sniper].flags = 0x2 | 0x20;
    s.orders.spells[sniper].range = 192;
    s.orders.spells[sniper].mana = 1000;
    s.orders.spells[sniper].job_time = 150;
    s.declare_war(0, 1);
    let ty = s.units[caster].ty;
    let soldier = |s: &mut Sim, x: i32| {
        s.add_unit({
            let mut u = Unit::new(0, 0, Pos::new(x, 3 * 768), 20);
            u.ty = ty;
            u
        })
    };
    let head = soldier(&mut s, 3 * 768 + 1200);
    let tail = soldier(&mut s, 3 * 768 + 1400);
    s.tables.unit_types[ty.unwrap()].combat.attack = 5;
    s.units[tail].o_up = Some(head);
    s.units[head].o_down = Some(tail);
    let cast_on = |s: &mut Sim, t: usize| {
        let order = CastOrder {
            spell: 0x281,
            paid: true,
            target: Some(Obj::Unit(t)),
            at: s.units[caster].pos,
        };
        s.units[caster].orders.clear();
        s.units[caster].orders.push_back(Order {
            flags: 0,
            body: Body::Cast(order),
        });
        s.units[caster].mana_burn = 1000;
        s.do_cast_targeted(caster, order);
    };
    s.units[tail].health = 0;
    cast_on(&mut s, tail);
    let held: Vec<_> = s.units[caster]
        .orders
        .iter()
        .filter_map(|o| match o.body {
            Body::Cast(c) => Some((c.target, c.paid)),
            _ => None,
        })
        .collect();
    assert_eq!(held, vec![(Some(Obj::Unit(head)), true)], "the captain's");
    assert_eq!(s.units[caster].mana_burn, 1000, "paid, kept");
    s.units[tail].health = 20;
    s.units[head].health = 0;
    s.units[tail].o_up = None;
    s.units[head].o_down = None;
    cast_on(&mut s, head);
    assert!(
        !s.units[caster]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Cast(_))),
        "a dead head is its own captain: the order goes"
    );
}

/// **A Bribe on a target killed earlier in its frame writes the pair, then
/// dies** (item 5432, `docs/RECGAME.md` §197; `Unit::do_cast@005ebfe0`
/// `:465`–`:479`): the targeted half writes `cavarch_o`/`who`/`uid` from
/// the order's target before it asks the target's `flags & 1`, and asks
/// that only for a craft without `AREA` (`+0x1c8 & 8`). So a Spy whose
/// Bribe target died earlier in the tick holds the dead target's pair and
/// loses the cast (its craft handed back), and an area craft on a dead
/// object keeps its order. Row 79's Spy `1/261` and `6/57` (uid 570),
/// which `1/66` kills on the tick that writes 11,925. Made to fail on the
/// base (the pair stays stale and the area craft's order goes).
#[test]
fn a_bribe_on_a_target_killed_earlier_writes_the_pair_then_dies() {
    use super::craft;
    use crate::combat::Obj;
    use crate::orders::{Body, CastOrder, Order, SpellType, spell};
    let (mut s, [_, spy, _, other]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let bribe = usize::try_from(spell::BRIBE - spell::FIRST).unwrap();
    s.orders.spells[bribe].flags = craft::UNIT | craft::ENEMY;
    s.orders.spells[bribe].range = 192;
    s.orders.spells[bribe].mana = 1000;
    s.orders.spells[bribe].job_time = 150;
    let area = usize::try_from(0x280 - spell::FIRST).unwrap();
    s.orders.spells[area].flags = craft::AREA;
    s.orders.spells[area].range = 192;
    s.orders.spells[area].mana = 1000;
    s.orders.spells[area].job_time = 150;
    s.declare_war(0, 1);
    let ty = s.units[other].ty;
    s.tables.unit_types[ty.unwrap()].combat.attack = 5;
    let here = s.units[spy].pos;
    let stale = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(here.x + 900, here.y), 20);
        u.ty = ty;
        u
    });
    let target = s.add_unit({
        let mut u = Unit::new(0, 0, Pos::new(here.x + 100, here.y), 20);
        u.ty = ty;
        u
    });
    s.units[stale].uid = 592;
    s.units[target].uid = 570;
    let cast_on = |s: &mut Sim, sp: i32| {
        let order = CastOrder {
            spell: sp,
            paid: true,
            target: Some(Obj::Unit(target)),
            at: s.units[target].pos,
        };
        s.units[spy].orders.clear();
        s.units[spy].orders.push_back(Order {
            flags: 0,
            body: Body::Cast(order),
        });
        s.units[spy].mana_burn = 1000;
        s.units[spy].spell_time = 0;
        s.units[spy].cast_target = Some(Obj::Unit(stale));
        s.units[spy].cavarch_who = 0;
        s.units[spy].cavarch_uid = 592;
        s.do_cast_targeted(spy, order);
    };
    let held = |s: &Sim| {
        s.units[spy]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Cast(_)))
    };
    let pair = |s: &Sim| {
        (
            s.units[spy].cast_target,
            s.units[spy].cavarch_who,
            s.units[spy].cavarch_uid,
        )
    };
    cast_on(&mut s, spell::BRIBE);
    assert!(held(&s), "a live target: the cast goes on");
    assert_eq!(
        pair(&s),
        (Some(Obj::Unit(target)), 0, 570),
        "and the pair is its"
    );
    // **Open past its hits, the slot's bit stands** (the pass's reader A,
    // F2): both gates ask `flags & 1`, the captain arm (`open()`) and the
    // kill (`slot_live`), so a target at −10 with its slot open keeps the
    // cast and is not handed to its captain. Without this case `alive()`
    // at the captain arm, or `obj_alive` at the kill, stays green.
    s.units[target].health = -10;
    s.units[target].open_past_hits = true;
    s.units[target].o_up = Some(stale);
    cast_on(&mut s, spell::BRIBE);
    assert!(held(&s), "a target open past its hits: the cast goes on");
    assert_eq!(
        pair(&s),
        (Some(Obj::Unit(target)), 0, 570),
        "and the pair is the target's, not its captain's"
    );
    s.units[target].open_past_hits = false;
    s.units[target].o_up = None;
    s.units[target].health = 0;
    cast_on(&mut s, spell::BRIBE);
    assert_eq!(
        pair(&s),
        (Some(Obj::Unit(target)), 0, 570),
        "a dead target: the pair is written before the kill"
    );
    assert!(!held(&s), "and the cast goes");
    assert_eq!(s.units[spy].mana_burn, 0, "its craft handed back");
    cast_on(&mut s, 0x280);
    assert!(held(&s), "an area craft asks no liveness: the order stays");
    assert_eq!(pair(&s), (Some(Obj::Unit(target)), 0, 570), "with the pair");
}

/// **A target inside a container hands the cast to the container**
/// (item 5068, `docs/RECGAME.md` §25.7; `Unit::do_cast@005ebfe0` at
/// `5ec1a0`..`5ec21b`): after the captain arm, a target off the map
/// (`inside_up >= 0`) is replaced by `ObjectData::get_inside`'s
/// outermost container, written into the order, and `is_valid_target`
/// is asked of that. A container the craft takes keeps the paid order;
/// one it refuses kills it and hands the craft back. Row 57's Spy
/// `2/203` and the figure `1/192` its barge `1/180` took on 10496
/// (run2058's packet: `get_inside` answers `0xb4`, `is_valid_target`
/// 0). Made to fail with the arm dropped (the order stays on the rider).
#[test]
fn a_target_inside_a_boat_hands_the_cast_to_the_boat() {
    use crate::combat::Obj;
    use crate::orders::{Body, CastOrder, Order, SpellType, spell};
    let (mut s, [_, _, _, caster]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    let sniper = usize::try_from(0x281 - spell::FIRST).unwrap();
    s.orders.spells[sniper].flags = 0x2 | 0x20;
    s.orders.spells[sniper].range = 192;
    s.orders.spells[sniper].mana = 1000;
    s.orders.spells[sniper].job_time = 150;
    s.declare_war(0, 1);
    let ty = s.units[caster].ty;
    s.tables.unit_types[ty.unwrap()].combat.attack = 5;
    let enemy = |s: &mut Sim, x: i32| {
        s.add_unit({
            let mut u = Unit::new(0, 0, Pos::new(x, 3 * 768), 20);
            u.ty = ty;
            u
        })
    };
    let rider = enemy(&mut s, 3 * 768 + 1200);
    let inner = enemy(&mut s, 3 * 768 + 1300);
    let outer = enemy(&mut s, 3 * 768 + 1400);
    s.units[rider].inside_unit = Some(inner);
    s.units[rider].on_map = false;
    s.units[inner].inside_unit = Some(outer);
    s.units[inner].on_map = false;
    let cast_on = |s: &mut Sim, t: usize| {
        let order = CastOrder {
            spell: 0x281,
            paid: true,
            target: Some(Obj::Unit(t)),
            at: s.units[caster].pos,
        };
        s.units[caster].orders.clear();
        s.units[caster].orders.push_back(Order {
            flags: 0,
            body: Body::Cast(order),
        });
        s.units[caster].mana_burn = 1000;
        s.do_cast_targeted(caster, order);
    };
    let held = |s: &Sim| -> Vec<_> {
        s.units[caster]
            .orders
            .iter()
            .filter_map(|o| match o.body {
                Body::Cast(c) => Some((c.target, c.paid)),
                _ => None,
            })
            .collect()
    };
    cast_on(&mut s, rider);
    assert_eq!(
        held(&s),
        vec![(Some(Obj::Unit(outer)), true)],
        "the climb's top, written into the order"
    );
    assert_eq!(s.units[caster].mana_burn, 1000, "paid, kept");
    s.units[outer].ty = None;
    cast_on(&mut s, rider);
    assert!(
        held(&s).is_empty(),
        "a container the craft refuses: the order goes"
    );
    assert_eq!(s.units[caster].mana_burn, 0, "and the craft is handed back");
}

/// **`cast_sabotage`'s unit arm picks the death by the target** (item
/// 4843, `docs/RECGAME.md` §13.3; `cast_sabotage@006720e0` at `6723ed`..
/// `672466`): the target's `has_objmask(0x200000)` answers `Unit::die(3,
/// −1, 0)`, otherwise `die(2, −1, 0)`, whichever of Sabotage (`0x280`)
/// and the Sniper (`0x281`) cast it. So the Sniper on a vehicle rolls
/// `cur_anim` 19 or 20, and on a soldier 17 or 18; row 93's Flak `1/94`
/// on 9577. Made to fail with the craft deciding (the Sniper's 2, the
/// Sabotage's 3).
#[test]
fn the_sniper_s_kill_of_a_vehicle_is_the_sabotage_s_death() {
    use crate::combat::{Obj, mask};
    use crate::orders::{SpellType, spell};
    let (mut s, [_, spy, _, _]) = casters(Tuning::RON);
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    for c in [0x280, 0x281] {
        s.orders.spells[usize::try_from(c - spell::FIRST).unwrap()].from = [Some(super::SPY), None];
    }
    s.declare_war(0, 1);
    let target = |s: &mut Sim, obj_masks: u32| {
        let mut ty = UnitType {
            type_index: 0x40,
            ..UnitType::default()
        };
        ty.combat.obj_masks = obj_masks;
        let ty = s.add_unit_type(ty);
        let mut u = Unit::new(0, 0, Pos::new(4 * 768, 3 * 768), 20);
        u.ty = Some(ty);
        s.add_unit(u)
    };
    let anim = |s: &mut Sim, craft: i32, obj_masks: u32| {
        let v = target(s, obj_masks);
        let deaths = s.combat.deaths.len();
        s.cast_on(spy, craft, Obj::Unit(v));
        assert!(!s.units[v].alive(), "{craft:#x}: dead");
        assert_eq!(s.combat.deaths.len(), deaths + 1, "{craft:#x}: a record");
        s.combat.deaths.last().unwrap().cur_anim
    };
    for craft in [0x280, 0x281] {
        let plain = anim(&mut s, craft, 0);
        assert!(matches!(plain, 17 | 18), "{craft:#x} on a soldier: {plain}");
        let vehicle = anim(&mut s, craft, mask::VEHICLE);
        assert!(
            matches!(vehicle, 19 | 20),
            "{craft:#x} on a vehicle: {vehicle}"
        );
    }
}

/// Two Spies of player 1 at war with player 0, each on a march of its own,
/// and two buildings of player 0 an Informer (500 of a pool of 1,000, `m`)
/// may name: the stage of run1857b's cells
/// (`pass-1243/reader-a/spies.py`).
fn two_spies() -> (Sim, [usize; 2], [crate::combat::Obj; 2]) {
    use crate::orders::{SpellType, spell};
    let (mut s, [_, a, _, _]) = casters(Tuning::RON);
    let mut second = Unit::new(1, 0, Pos::new(4 * 768, 3 * 768), 20);
    second.ty = s.units[a].ty;
    let b = s.add_unit(second);
    for u in [a, b] {
        s.units[u].type_index = i32::try_from(super::SPY).unwrap();
        s.order_move(u, Pos::new(6 * 768, 6 * 768));
    }
    s.orders.spells =
        vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
    s.orders.spells[usize::try_from(spell::INFORMER - spell::FIRST).unwrap()] = SpellType {
        job_time: 40,
        flags: 0x1826,
        range: 10 * 192,
        mana: 500,
        from: [Some(super::SPY), None],
        ..SpellType::default()
    };
    s.declare_war(0, 1);
    let to = [Pos::new(768, 6 * 768), Pos::new(6 * 768, 768)].map(|p| {
        let b = s.add_building(0, p, 0);
        let bd = &mut s.buildings[b];
        (bd.started, bd.active, bd.health) = (true, true, 1200);
        bd.combat = Some(crate::combat::Profile::default());
        crate::combat::Obj::Building(b)
    });
    (s, [a, b], to)
}

/// The press of an Informer by `list` at `t`: the casts laid.
fn inform(s: &mut Sim, list: &[usize], t: crate::combat::Obj) -> usize {
    let mut g = crate::groups::group::Group::stack(1);
    for &u in list {
        s.group_add(&mut g, u);
    }
    assert!(s.push_group(&mut g, true));
    let at = s.pos_of(t);
    s.group_action_spell(&g, crate::orders::spell::INFORMER, Some(t), at)
}

/// A unit's orders as the cells print them: a cast by its target, a walk by
/// its action bit.
fn held(s: &Sim, u: usize) -> Vec<String> {
    use crate::orders::{Body, flag};
    let own = s.units[u].orders.iter();
    own.map(|o| match o.body {
        Body::Cast(c) => format!("CAST {:?}", c.target.expect("a target")),
        Body::Move(_) if o.has(flag::ACTION) => "MARCH".to_string(),
        Body::Move(_) => "LEG".to_string(),
        _ => format!("{:?}", o.body),
    })
    .collect()
}

/// **A second Informer re-aims the first Spy** (item 5740, `docs/ORDERS.md`
/// §37; `UnitData::is_casting@0060a530`, whole: the Ambush's bit and the
/// Forced March's, 0 for every other craft). The Spy already at an Informer
/// is still picked for its mana, and the other keeps its march. The cells are
/// `pass-1243/reader-a/spies.py`'s 3, 8 and 4, run on run1857b's packet with
/// `mana_burn` poked: a second Informer elsewhere at burns 0 and 200; the
/// same once the first has paid (500) and the other is drained (800); and an
/// `attack` with `ignore` 1 at the head, whose copy of the leader's craft
/// goes through the same pick. The first press alone is the control.
#[test]
fn a_second_informer_re_aims_the_first_spy() {
    use crate::orders::QueuePos;
    let mut parted = Vec::new();
    for (cell, first, then) in [(3, [0, 200], [0, 200]), (8, [0, 800], [500, 800])] {
        let (mut s, [a, b], [near, far]) = two_spies();
        [s.units[a].mana_burn, s.units[b].mana_burn] = first;
        assert_eq!(inform(&mut s, &[a, b], near), 1, "cell {cell}: the control");
        let control = (vec![format!("CAST {near:?}")], vec!["MARCH".to_string()]);
        assert_eq!((held(&s, a), held(&s, b)), control, "cell {cell}");
        [s.units[a].mana_burn, s.units[b].mana_burn] = then;
        s.units[a].spell_time = 12;
        let laid = inform(&mut s, &[a, b], far);
        let got = (laid, held(&s, a), held(&s, b));
        let want = (1, vec![format!("CAST {far:?}")], control.1);
        if got != want {
            parted.push(format!("cell {cell}: {got:?}, theirs {want:?}"));
        }
        // `:579`-`:581`, read: another target restarts the clock.
        assert_eq!(s.units[a].spell_time, 0, "cell {cell}: the clock");
    }
    let (mut s, [a, b], [near, _]) = two_spies();
    s.units[b].mana_burn = 200;
    let mut g = crate::groups::group::Group::stack(1);
    s.group_add(&mut g, a);
    s.group_add(&mut g, b);
    assert!(s.push_group(&mut g, true));
    let at = s.pos_of(near);
    let informer = crate::orders::spell::INFORMER;
    assert_eq!(s.group_action_spell(&g, informer, Some(near), at), 1);
    assert_eq!(s.group_find_leader(&g), Some(a), "the copy is the first's");
    let head = s.units[a].head_serial.0;
    s.units[a].spell_time = 12;
    s.group_action_attack(&g, near, true, QueuePos::First, 1);
    // `spies.out`: the CAST at `&ac38` is one at `&adf8` after it.
    let copied = s.units[a].head_serial.0 != head || held(&s, b) != ["MARCH"];
    assert!(copied, "the attack gave the leader's craft again");
    let got = (held(&s, a), held(&s, b));
    let want = (vec![format!("CAST {near:?}")], vec!["MARCH".to_string()]);
    if got != want {
        parted.push(format!("cell 4: {got:?}, theirs {want:?}"));
    }
    assert_eq!(s.units[a].spell_time, 12, "the same target keeps the clock");
    assert!(parted.is_empty(), "{}", parted.join("\n"));
}

/// **A caster re-aimed has its paid craft's mana back** (item 5750,
/// `docs/ORDERS.md` §37; `Unit::kill_current_order@005e2cb0:122`-`:133`):
/// counting the cost and refunding it are two acts, and the refund is the
/// dying order's, for one that was *paid*. Reader e's cell D
/// (`pass-1244/reader-e/opt.py`, run1857b, burns 500 and 800, the first
/// Spy's order poked paid): the burn 500 -> 0 and a new cast, unpaid. Not
/// paid, the burn stands: the control.
#[test]
fn a_re_aimed_caster_has_its_paid_mana_back() {
    use crate::orders::Body;
    let mut got = Vec::new();
    for paid in [false, true] {
        let (mut s, [a, b], [near, far]) = two_spies();
        [s.units[a].mana_burn, s.units[b].mana_burn] = [0, 800];
        assert_eq!(inform(&mut s, &[a, b], near), 1);
        s.units[a].mana_burn = 500;
        match &mut s.units[a].orders.front_mut().expect("the cast").body {
            Body::Cast(c) => c.paid = paid,
            other => panic!("{other:?}"),
        }
        assert_eq!(inform(&mut s, &[a, b], far), 1, "paid {paid}");
        assert_eq!(held(&s, a), [format!("CAST {far:?}")], "paid {paid}");
        let laid = match s.units[a].orders.front().expect("the cast").body {
            Body::Cast(c) => c.paid,
            _ => true,
        };
        got.push((s.units[a].mana_burn, s.units[b].mana_burn, laid));
    }
    assert_eq!(got, [(500, 800, false), (0, 800, false)]);
}

/// **A walking caster gets its craft's mana back** (item 5740,
/// `docs/ORDERS.md` §37; `Group::action_spell@006fe1a0` at `:468`-`:484`):
/// the cost counted back is that of the cast which is the unit's *action*,
/// the first order that is not a leg, at the head or behind one. The cells
/// are `spies.py`'s 6 at 100 mana left: with no craft held the Informer is
/// refused, with one at the head it is laid, and with a leg ahead of that
/// one it is laid too.
#[test]
fn a_walking_caster_gets_its_mana_back() {
    use crate::orders::{MoveKind, QueuePos};
    let (mut s, [a, _], [near, far]) = two_spies();
    s.units[a].mana_burn = 900;
    assert_eq!(inform(&mut s, &[a], far), 0, "no craft held: refused");
    assert_eq!(held(&s, a), ["MARCH"]);
    for leg in [false, true] {
        s.units[a].mana_burn = 0;
        assert_eq!(inform(&mut s, &[a], near), 1);
        let mut before = vec![format!("CAST {near:?}")];
        if leg {
            let to = Pos::new(2 * 768, 5 * 768);
            s.add_move_order(a, to, MoveKind::MoveTo, QueuePos::First, false);
            before.insert(0, "LEG".to_string());
        }
        assert_eq!(held(&s, a), before);
        s.units[a].mana_burn = 900;
        let laid = inform(&mut s, &[a], far);
        let got = (laid, held(&s, a));
        assert_eq!(got, (1, vec![format!("CAST {far:?}")]), "a leg: {leg}");
    }
}

/// **A General in ambush is passed over for a second Ambush** (item 5740):
/// the one craft of the `m` kind with a bit that `is_casting` reads. The one
/// in ambush has the more mana left and holds no order; the other takes the
/// cast. Off the bit, the first is picked.
#[test]
fn a_second_ambush_goes_to_the_other_general() {
    use crate::orders::{SpellType, spell};
    for ambushing in [None, Some(500)] {
        let (mut s, [a, _, _, _]) = casters(Tuning::RON);
        let mut second = Unit::new(1, 0, Pos::new(4 * 768, 3 * 768), 20);
        second.ty = s.units[a].ty;
        let b = s.add_unit(second);
        s.units[b].mana_burn = 200;
        s.units[a].ambushing = ambushing;
        s.orders.spells =
            vec![SpellType::default(); usize::try_from(spell::LAST - spell::FIRST + 1).unwrap()];
        s.orders.spells[usize::try_from(spell::AMBUSH - spell::FIRST).unwrap()] = SpellType {
            flags: super::craft::BEST_MANA,
            mana: 500,
            from: [Some(super::GENERAL), None],
            ..SpellType::default()
        };
        let mut g = crate::groups::group::Group::stack(1);
        s.group_add(&mut g, a);
        s.group_add(&mut g, b);
        assert!(s.push_group(&mut g, true));
        let laid = s.group_action_spell(&g, spell::AMBUSH, None, Pos::new(0, 0));
        assert_eq!(laid, 1, "{ambushing:?}");
        let orders = (s.units[a].orders.len(), s.units[b].orders.len());
        let want = if ambushing.is_some() { (0, 1) } else { (1, 0) };
        assert_eq!(orders, want, "{ambushing:?}");
    }
}
