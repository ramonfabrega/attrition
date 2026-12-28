#[test]
fn a_gaia_owner_has_no_modifiers() {
    // A nuke's ring strikes the animals around a city (`docs/AI.md`
    // §158): their owner is past `mods`, which holds the players.
    let sim = Sim::new(
        crate::core::tuning::Tuning::RON,
        crate::world::World::new(16, 16),
        2,
    );
    assert_eq!(sim.mods_of(9).attack, 0);
    assert_eq!(sim.mods_of(9).armor, 0);
    assert_eq!(sim.mods_of(9).range, 0);
    assert_eq!(sim.mods_of(1), sim.combat.mods[1]);
}

/// **The Russian Cossack arm is the leader's own, read on the blow** (item
/// 5119, `get_damage@00644130:448`–`458`): `has_tribe_bonus(0xd)` of the
/// attacker's leader, asked live as the Japanese arm asks `0xf`. Nothing
/// wrote [`combat::Modifiers::russian`] before, so the arm never fired:
/// row 52 of the eighteenth's Rusiny Lancer `1/27` struck the packed
/// Trebuchet `6/19` for 35 where the original's 125 % struck 43 (3315).
#[test]
fn a_russian_owner_s_blow_carries_the_cossack_bonus() {
    let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(8, 8), 2);
    assert!(!sim.mods_of(1).russian, "no bonus, no arm");
    sim.tech[1].power = Some(crate::cities::nations::power::RUSSIANS);
    assert!(sim.mods_of(1).russian, "the Russians' leader");
    assert!(!sim.mods_of(0).russian, "the other player");
    assert!(!sim.mods_of(9).russian, "a gaia owner");
}

/// **The Gunpowder arm is the leader's own, read on the blow** (item 5174,
/// ledger A-10; `get_damage@00644130:60`–`:83`, `docs/COMBAT.md` §6 step
/// 1): a fort or city attacker's owner holding `GUNPOWDER_AGE` — the tech
/// bit `0x222`, `tech[0x44] >> 2 & 1` inlined, the third of the ladder
/// here — clears `ARCHERY` from the attack mask for the call. Nothing wrote
/// [`combat::Modifiers::gunpowder`] before, as `russian` until item 5119.
#[test]
fn a_leader_in_the_gunpowder_age_holds_the_gunpowder_arm() {
    use crate::tech::{PlayerTech, TechTree, Tribe, TypeDef};
    let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(8, 8), 2);
    let mut tree = TechTree::new();
    let names = ["Classical Age", "Medieval Age", "Gunpowder Age"];
    let ages: Vec<_> = (0u8..3)
        .map(|i| tree.add(TypeDef::age(names[usize::from(i)], i)))
        .collect();
    for (i, &a) in ages.iter().enumerate() {
        tree.ages[i] = Some(a);
    }
    tree.add_tribe(Tribe::default());
    tree.finalize();
    sim.tables.tech_tree = tree;
    for w in 0..sim.tech.len() {
        sim.tech[w] = PlayerTech::new(&sim.tables.tech_tree);
    }
    assert!(!sim.mods_of(1).gunpowder, "no age, no arm");
    sim.tech[1].tech[ages[1]] = true;
    assert!(!sim.mods_of(1).gunpowder, "the Medieval Age is not it");
    sim.tech[1].tech[ages[2]] = true;
    assert!(sim.mods_of(1).gunpowder, "the Gunpowder Age");
    assert!(!sim.mods_of(0).gunpowder, "the other player");
    assert!(!sim.mods_of(9).gunpowder, "a gaia owner");
}

/// **Wellington's arm is the attacking unit's, read on the blow** (item
/// 5174, ledger A-10; `get_damage@00644130:231`–`:241`, `docs/COMBAT.md`
/// §6 step 12): a unit whose owner counts a Wellington (the leader's
/// `+0x59de`, `+0x56fe`'s count at `0x170`) and which stands under him
/// (`has_general(unit, 0, 0x170) >= 0`). A building attacker, a hero the
/// leader does not count, one out of reach and another player's do not.
/// Nothing wrote [`combat::Modifiers::wellington`] before.
#[test]
fn a_unit_under_its_owner_s_wellington_holds_his_arm() {
    use crate::ai::ai_load::uflags2;
    use crate::{Unit, UnitType};
    let mut s = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    let soldier = s.add_unit_type(UnitType::default());
    let mut duke = UnitType {
        type_index: 0x170,
        ..UnitType::default()
    };
    duke.cols.unit_flags2 = uflags2::FLAG2_GENERAL;
    let duke = s.add_unit_type(duke);
    let place = |s: &mut Sim, who: u8, ty: usize, x: i32| {
        let mut u = Unit::new(who, 0, Pos::new(x, 9000), 50);
        u.ty = Some(ty);
        u.type_index = s.tables.unit_types[ty].type_index;
        u.on_map = true;
        s.add_unit(u)
    };
    let gun = place(&mut s, 1, soldier, 9000);
    let arm = |s: &Sim| s.damage_mods(Obj::Unit(gun)).wellington;
    assert!(!arm(&s), "no Wellington");
    let hero = place(&mut s, 1, duke, 9000);
    assert!(!arm(&s), "a Wellington the leader does not count");
    s.roster.muster[1].by_type[duke] = 1;
    assert!(arm(&s), "under him");
    assert!(
        !s.mods_of(1).wellington,
        "the leader alone does not hold it"
    );
    s.units[hero].pos.x += 40_000;
    assert!(!arm(&s), "out of his reach");
    s.units[hero].pos.x -= 40_000;
    s.units[hero].owner = 0;
    s.roster.muster[0].by_type[duke] = 1;
    assert!(!arm(&s), "another player's Wellington");
}

/// **The Japanese level is the leader's own, read on the blow** (item
/// 3590, `get_damage@00644130:243`–`262`): `min(ages, epoch[0])` for an
/// owner with tribe bonus `0xf`, nothing for another nation. run1208d's
/// who=1 reads `ages_get()` 3 and `epoch_get` 3 on 2675, and its
/// Arquebusiers' blow on the Citizen `0/12` is 13 + 10/16, not 12.
#[test]
fn a_japanese_owner_s_blow_takes_the_lesser_of_its_ages_and_military_level() {
    let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(8, 8), 2);
    sim.tech[1].ages = 3;
    sim.tech[1].epoch = [2, 4, 0, 0];
    assert_eq!(sim.mods_of(1).japanese_level, None, "no bonus, no level");
    sim.tech[1].power = Some(crate::cities::nations::power::JAPANESE);
    assert_eq!(
        sim.mods_of(1).japanese_level,
        Some(2),
        "epoch[0] the lesser"
    );
    sim.tech[1].epoch = [3, 3, 2, 2];
    sim.tech[1].ages = 3;
    assert_eq!(sim.mods_of(1).japanese_level, Some(3), "run1208d's leader");
    sim.tech[1].ages = 1;
    assert_eq!(sim.mods_of(1).japanese_level, Some(1), "ages the lesser");
    assert_eq!(sim.mods_of(0).japanese_level, None, "the other player");
    assert_eq!(sim.mods_of(9).japanese_level, None, "a gaia owner");
}

/// **`max_range`'s CEO term** (`UnitData::max_range@0060fe90`, item
/// 2825, `docs/AI.md` §236): a ranged unit within its owner's `0x165`
/// hero's radius (here 10 tiles, 1920) reaches two tiles further; one
/// a tile outside it, a siege type, another player's hero, and a hero
/// the leader does not count do not. run881's Strategic Bomber
/// `1/137` bombs on 6452 at `attack_dist` 918 with who=1's `1/161`
/// 2371 off. Made to fail with the term dropped and with the siege
/// test dropped.
#[test]
fn a_unit_near_its_owner_s_ceo_reaches_two_tiles_further() {
    use crate::ai::ai_load::uflags2;
    use crate::{Unit, UnitType};
    let mut s = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    let mut shooter = UnitType::default();
    shooter.combat.max_range = 3;
    let shooter = s.add_unit_type(shooter);
    let mut ceo = UnitType {
        type_index: 0x165,
        ..UnitType::default()
    };
    ceo.cols.unit_flags2 = uflags2::FLAG2_GENERAL;
    let ceo = s.add_unit_type(ceo);
    let place = |s: &mut Sim, who: u8, ty: usize, x: i32| {
        let mut u = Unit::new(who, 0, Pos::new(x, 9000), 50);
        u.ty = Some(ty);
        u.type_index = s.tables.unit_types[ty].type_index;
        u.on_map = true;
        s.add_unit(u)
    };
    let bomber = place(&mut s, 1, shooter, 9000);
    let range = |s: &Sim| s.max_range_of(Obj::Unit(bomber));
    assert_eq!(range(&s), 3, "no hero");
    let hero = place(&mut s, 1, ceo, 9000 + 1920);
    assert_eq!(range(&s), 3, "a hero the leader does not count");
    s.roster.muster[1].by_type[ceo] = 1;
    assert_eq!(s.hero_radius(hero), 10, "6 × 3 / 2 + 1");
    assert_eq!(range(&s), 5, "inside the radius");
    s.units[hero].pos.x += 1;
    assert_eq!(range(&s), 3, "one past it");
    s.units[hero].pos.x -= 1;
    s.units[hero].owner = 0;
    s.roster.muster[0].by_type[ceo] = 1;
    assert_eq!(range(&s), 3, "another player's hero");
    s.units[hero].owner = 1;
    s.tables.unit_types[shooter].combat.siege = true;
    assert_eq!(range(&s), 3, "a siege type");
}

use super::*;
use crate::world::{PLAYER_SLOTS, World};

/// Two players at war, and a soldier type that can shoot.
fn at_war() -> (Sim, usize) {
    at_war_with_slots(2)
}

/// The same, with `slots` player slots — so a test can *widen* the
/// diplomacy table past the eight the original has and check that the
/// leader bound, not the table's length, is what refuses gaia.
fn at_war_with_slots(slots: usize) -> (Sim, usize) {
    let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), slots);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    (sim, ty)
}

fn put(sim: &mut Sim, who: Player, ty: usize, p: Pos) -> usize {
    let index = i16::try_from(sim.units.len()).unwrap();
    let hits = sim.tables.unit_types[ty].hits;
    let mut u = crate::Unit::new(who, index, p, hits);
    u.ty = Some(ty);
    u.on_map = true;
    u.kind = sim.tables.unit_types[ty].kind;
    sim.add_unit(u)
}

/// A round of `shooter`'s landing at `at`, on `target`, done.
fn round(
    sim: &Sim,
    shooter: usize,
    target: Option<Obj>,
    at: Pos,
    splash: i32,
) -> combat::Projectile {
    combat::Projectile {
        left: None,
        shooter: Obj::Unit(shooter),
        owner: sim.units[shooter].owner,
        target,
        launch: sim.units[shooter].pos,
        landing: at,
        cur_time: 1,
        total_time: 1,
        accuracy: 100,
        angle: Angle(0),
        splash_area: splash,
        num_guys: 1,
        air: false,
        rolling: false,
        missed: false,
        harmless: false,
        sz: 0,
        ez: 0,
        v1z: combat::arc_v1z(0, 0, 1),
        slot: 0,
        graphic: Default::default(),
        flame: false,
        punctures: false,
        spent: false,
        crash: None,
        spline: None,
        gpiece: -1,
    }
}

/// **A splash round strikes its own target whoever owns it**
/// (`Ammo::do_damage`, `6787d9`..`6787e1`, item 1200): the team test
/// is asked only of an object that is not the round's target. Chapter
/// forty-one's Biplane on 858, whose round `check_hit` put on who=1's
/// own `1/2003`: the original spends that building's first-wound roll.
/// Another of the shooter's buildings in the splash is left out, and
/// so is an enemy's standing clear of it. Made to fail with the
/// target's exemption dropped.
#[test]
fn a_splash_round_strikes_its_own_target_whoever_owns_it() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 1, ty, Pos::new(1000, 1000));
    let building = |sim: &mut Sim, who: Player, p: Pos| {
        let b = sim.add_building(who, p, 0);
        sim.buildings[b].started = true;
        sim.buildings[b].active = true;
        sim.buildings[b].combat = Some(Profile {
            x_size: 1,
            y_size: 1,
            ..Profile::default()
        });
        sim.buildings[b].health = 500;
        b
    };
    let mine = building(&mut sim, 1, Pos::new(2016, 2016));
    let other = building(&mut sim, 1, Pos::new(2208, 2016));
    let p = round(&sim, me, Some(Obj::Building(mine)), Pos::new(2016, 2016), 1);
    sim.land(p, 858);
    let struck: Vec<Obj> = sim.combat.hits.iter().map(|h| h.target).collect();
    assert_eq!(struck, vec![Obj::Building(mine)], "the target alone");
    assert!(!sim.combat.hits[0].splash, "at the full count");
    let _ = other;
}

/// **A self-destructing shooter splashes from the shot's middle** (item
/// 4622, `docs/RECGAME.md` §14.4; `Ammo::do_damage@00678060`
/// `678652`..`6786b0`): a unit shooter whose type carries `0x2000`
/// centres the splash walk and its distances on `((sx + ex) / 2, (sy +
/// ey) / 2)`, and any other on the landing. run1815's 2740: the Heavy
/// Fire Raft `1/87`'s round leaves who=2's barge `2/61` beside the
/// landing whole in theirs, where ours wounded it 12. Made to fail with
/// the centre kept at the landing.
#[test]
fn a_self_destructing_shooter_splashes_from_the_shot_s_middle() {
    for flags in [0, crate::ai::ai_load::uflags::SELF_DESTRUCT] {
        let (mut sim, land) = at_war();
        let mut t = sim.tables.unit_types[land].clone();
        t.cols.unit_flags = flags;
        let ty = sim.add_unit_type(t);
        let me = put(&mut sim, 0, ty, Pos::new(1000, 1000));
        let beside_landing = put(&mut sim, 1, land, Pos::new(3000, 1250));
        let at_middle = put(&mut sim, 1, land, Pos::new(2000, 1100));
        let p = round(&sim, me, None, Pos::new(3000, 1000), 1);
        sim.land(p, 2740);
        let struck = |o: usize| sim.combat.hits.iter().any(|h| h.target == Obj::Unit(o));
        let raft = flags != 0;
        assert_eq!(
            struck(beside_landing),
            !raft,
            "flags {flags:#x}: beside the landing"
        );
        assert_eq!(struck(at_middle), raft, "flags {flags:#x}: at the middle");
    }
}

/// **A defensive unit's yield keeps the orders under its attack**
/// (item 4757, `docs/RECGAME.md` §13.2; `Unit::target_opportunity
/// @005fffc0`'s tail at `LAB_00600877`): the `QUEUE_NEW` arm is taken
/// only when `order_type()` reads `NONE` after the yield's
/// `kill_current_order`, and any other list takes `QUEUE_FIRST`, which
/// keeps the rest. run1847's 5499: who=1's defensive `1/121` and `1/163`
/// yield their attacks to the barge `2/209` and keep their `ATTACK_TO`s
/// under the new attack. With the `ATTACK_TO` gone, the yield takes
/// `New` and the old post (item 4714's run1844 arm). Made to fail with
/// the `NONE` test dropped.
#[test]
fn a_defensive_yield_with_an_order_left_queues_its_attack_first() {
    use crate::orders::{Body, MoveKind, QueuePos, index};
    for attack_to in [true, false] {
        let (mut sim, ty) = at_war();
        sim.cities.nation[0].human = false;
        let mut t = sim.tables.unit_types[ty].clone();
        t.combat.combat_role = true;
        let soldier = sim.add_unit_type(t);
        let mut t = sim.tables.unit_types[ty].clone();
        t.combat.combat_role = false;
        let barge = sim.add_unit_type(t);
        let me = put(&mut sim, 0, soldier, Pos::new(0x2000, 0x2000));
        let held = put(&mut sim, 1, barge, Pos::new(0x6000, 0x2000));
        let foe = put(&mut sim, 1, soldier, Pos::new(0x2100, 0x2000));
        sim.units[me].combat.stance = Stance::Defensive;
        if attack_to {
            sim.add_move_order(
                me,
                Pos::new(0x2000, 0x4000),
                MoveKind::AttackTo,
                QueuePos::New,
                false,
            );
        }
        sim.add_attack_order(me, Obj::Unit(held), QueuePos::First, false, false);
        sim.units[me].combat.target = Some(Obj::Unit(held));
        sim.target_opportunity(me, Obj::Unit(foe), 5498);
        let kinds: Vec<u8> = sim.units[me].orders.iter().map(|o| o.index()).collect();
        let want: &[u8] = if attack_to {
            &[index::ATTACK, index::ATTACK_TO]
        } else {
            &[index::ATTACK]
        };
        assert_eq!(kinds, want, "attack_to {attack_to}");
        assert!(
            matches!(sim.units[me].orders[0].body, Body::Attack(a)
                if a.target.map(|t| (t.0, t.1)) == Some((sim.units[foe].index, 1))),
            "attack_to {attack_to}: the new attacker at the head"
        );
    }
}

/// **A cleared attack yields to the attacker, fresh** (item 4978,
/// `docs/RECGAME.md` §17.4; `Unit::target_opportunity@005fffc0:139`–`:238`):
/// when the action is an attack whose `ox`/`whom` the uid test wrote −1,
/// the held-target block (`-1 < ox && -1 < whom`, with its mandatory,
/// stance and range tests) is skipped and the arm falls to `LAB_006004e7`
/// — `repath`, `kill_current_order`, `goto LAB_00600877` — whose tail adds
/// a fresh attack. Row 98's Churchill `1/36` (TY 195, TI 245) on run1921's
/// 9763: its target `2/212` (uid 366) died and the number went to an
/// Infantry (uid 440) on 9762, so the uid test cleared the pair; `2/98`
/// strikes it the same frame and theirs prints the attack on `2/98` with
/// `in_range 0`, `ever_in_range 0`, `new_ord 1`. Made to fail with the
/// cleared pair kept off the yield: the old order is re-pointed in place
/// and keeps `1, 1, 0`.
#[test]
fn a_cleared_attack_yields_to_its_attacker_with_a_fresh_order() {
    use crate::orders::{Body, QueuePos, index};
    for mandatory in [false, true] {
        let (mut sim, ty) = at_war();
        sim.cities.nation[0].human = false;
        let mut t = sim.tables.unit_types[ty].clone();
        t.combat.combat_role = true;
        let soldier = sim.add_unit_type(t);
        let me = put(&mut sim, 0, soldier, Pos::new(0x2000, 0x2000));
        let held = put(&mut sim, 1, soldier, Pos::new(0x2100, 0x2000));
        let foe = put(&mut sim, 1, soldier, Pos::new(0x2200, 0x2000));
        sim.add_attack_order(me, Obj::Unit(held), QueuePos::New, mandatory, false);
        let Some(Body::Attack(a)) = sim.units[me].orders.front_mut().map(|o| &mut o.body) else {
            panic!("the attack");
        };
        // Struck in range on the frames before, then cleared by the uid test.
        a.in_range = true;
        a.ever_in_range = true;
        a.new_ord = false;
        a.target = None;
        a.cleared_uid = Some(366);
        sim.units[me].combat.target = None;
        sim.target_opportunity(me, Obj::Unit(foe), 9762);
        let kinds: Vec<u8> = sim.units[me].orders.iter().map(|o| o.index()).collect();
        assert_eq!(kinds, [index::ATTACK], "mandatory {mandatory}");
        let Body::Attack(a) = sim.units[me].orders[0].body else {
            panic!("the attack");
        };
        assert_eq!(
            a.target.map(|t| (t.0, t.1)),
            Some((sim.units[foe].index, 1)),
            "mandatory {mandatory}: the attacker is the target"
        );
        assert_eq!(
            (a.in_range, a.ever_in_range, a.new_ord, a.mandatory),
            (false, false, true, false),
            "mandatory {mandatory}: a fresh order, not the old one re-pointed"
        );
    }
}

/// **A splash strikes a cell's objects in its chain's order, not by
/// slot** (item 4757, `docs/RECGAME.md` §13.2; `Ammo::do_damage@00678060`
/// `678730`..`678b50`): the walk takes each spiral cell's head and then
/// every object's `down`. run1847's 5274: who=1's Fire Raft `1/139`
/// sinks who=2's barges `2/192` and `2/180` in one cell, `2/192` at the
/// head, and theirs strikes (and pools the death of) `2/192` first. Here
/// two enemies share a cell, the later slot threaded last and so at the
/// head, and a third two cells off is met after the centre's cell. Made
/// to fail with the index walk restored.
#[test]
fn a_splash_strikes_a_cell_s_chain_head_first() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(1000, 1000));
    let far = put(&mut sim, 1, ty, Pos::new(3000 + 768, 3000));
    let low = put(&mut sim, 1, ty, Pos::new(3000, 3000));
    let high = put(&mut sim, 1, ty, Pos::new(3010, 3010));
    assert_eq!(
        sim.object_chain(Pos::new(3000, 3000).cell()),
        vec![Obj::Unit(high), Obj::Unit(low)],
        "the later threaded heads the cell"
    );
    let p = round(&sim, me, None, Pos::new(3000, 3000), 4);
    sim.land(p, 5274);
    let struck: Vec<Obj> = sim.combat.hits.iter().map(|h| h.target).collect();
    assert_eq!(
        struck,
        vec![Obj::Unit(high), Obj::Unit(low), Obj::Unit(far)],
        "the centre's chain head first, then the spiral's next cell"
    );
}

/// **A round whose target is gone lands as a ground round** (item
/// 3829, `Ammo::do_damage@00678060`'s first test, `docs/GOLDEN.md`
/// §152.12): an air round on a plane that died in flight splashes no
/// plane beside its landing, and one whose target still stands does.
/// run1476's `0/15` round of 792 on the dead `1/17` left `1/18` whole.
/// Made to fail with the round's own `air` kept at landing.
#[test]
fn a_round_whose_target_died_splashes_no_plane() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 1,
            domain: Domain::Air,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, ty, Pos::new(1000, 1000));
    let dead = put(&mut sim, 1, ty, Pos::new(3000, 3000));
    let near = put(&mut sim, 1, ty, Pos::new(3000, 3200));
    let air_round = |sim: &Sim| combat::Projectile {
        air: true,
        ..round(sim, me, Some(Obj::Unit(dead)), Pos::new(3000, 3000), 4)
    };
    let mut live = sim.clone();
    let p = air_round(&live);
    live.land(p, 797);
    assert!(
        live.combat.hits.iter().any(|h| h.target == Obj::Unit(near)),
        "a standing target's round splashes the plane beside it"
    );
    sim.units[dead].health = 0;
    let p = air_round(&sim);
    sim.land(p, 797);
    assert!(
        sim.combat.hits.iter().all(|h| h.target != Obj::Unit(near)),
        "a dead target's round lands as ground"
    );
}

/// **A decoy target takes `get_damage`'s step 17** (item 3385): armour
/// nothing and the blow `max(attack, base) × 1000`, so any round kills
/// it. `target_side` wrote `decoy` false for every unit; run1011e's
/// packet struck the General's decoy Light Horse `1/82` for 19688 where
/// this crate dealt 6. Made to fail with the target's bit dropped.
#[test]
fn a_decoy_target_dies_to_any_round() {
    for decoy in [false, true] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 1, ty, Pos::new(1000, 1000));
        let them = put(&mut sim, 0, ty, Pos::new(2016, 2016));
        sim.units[them].decoy = decoy;
        let p = round(&sim, me, Some(Obj::Unit(them)), Pos::new(2016, 2016), 0);
        sim.land(p, 3385);
        assert_eq!(!sim.units[them].alive(), decoy, "decoy {decoy}: dead");
    }
}

/// **An archer's Obsidian attack** (item 4927, `docs/RECGAME.md` §17.2):
/// `UnitData::attack@006103c0` adds `OBSIDIAN_ARCHERS_ATTACK × 10` once for
/// `has_objmask(0x4000)` and once for `(0x400)`, each under the owner's
/// Obsidian (`rare` bit 26). A non-archer takes nothing, an archer of a
/// player without the rare takes nothing, a type with both masks takes it
/// twice, and `object_attack` (step 17's direct call) never takes it.
#[test]
fn an_archer_s_obsidian_attack_is_per_mask_under_the_rare() {
    let (mut sim, plain) = at_war();
    let archer_of = |sim: &mut Sim, m: u32| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 160,
                max_range: 4,
                uber_size: 1,
                obj_masks: m,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    let foot = archer_of(&mut sim, mask::FOOT_ARCHER);
    let horse = archer_of(&mut sim, mask::HORSE_ARCHER);
    let both = archer_of(&mut sim, mask::FOOT_ARCHER | mask::HORSE_ARCHER);
    let at = |sim: &mut Sim, who, ty| Obj::Unit(put(sim, who, ty, Pos::new(9000, 9000)));
    let (f1, h1, b1, p1) = (
        at(&mut sim, 1, foot),
        at(&mut sim, 1, horse),
        at(&mut sim, 1, both),
        at(&mut sim, 1, plain),
    );
    let f0 = at(&mut sim, 0, foot);
    let before = [f1, h1, b1, p1, f0].map(|o| sim.attack_of(o));
    assert_eq!(before, [160, 160, 160, 15, 160], "no Obsidian, no term");
    sim.economy.ledgers[1].rare |= 1 << (crate::economy::OBSIDIAN - crate::economy::BASE_RARE);
    assert!(sim.has_rare(1, crate::economy::OBSIDIAN));
    let bonus = sim.tables.tuning.obsidian_archers_attack * 10;
    assert_eq!(bonus, 10, "rules.xml ships OBSIDIAN_ARCHERS_ATTACK 1");
    let after = [f1, h1, b1, p1, f0].map(|o| sim.attack_of(o));
    assert_eq!(
        after,
        [170, 170, 180, 15, 160],
        "one term per mask, the owner's rare alone"
    );
    let direct = [f1, h1, b1].map(|o| sim.object_attack(o));
    assert_eq!(direct, [160; 3], "step 17's ObjectData::attack takes none");
}

/// **Step 17 reads the attacker's own `ObjectData::attack`** (item 4657,
/// `docs/RECGAME.md` §13.3): `get_damage@00644130` calls
/// `ObjectData::attack@006469f0` directly at `644a04`, so a Citizen
/// (`0x164`) in the attacker's reach, whose `THECITIZEN_ATTACK_BONUS`
/// is `UnitData::attack`'s override, does not enter the decoy's
/// `max(attack, base) × 1000`. run1830b's packet: row 93's Infantry
/// `2/51` on the decoy `1/38` at 2964 took 240 there where this crate
/// passed `attack_of`'s 260, and ranked it 594,950 where the original
/// ranks 20,000. Made to fail with the attacker's `object_attack`
/// dropped from its side.
#[test]
fn a_decoy_s_blow_takes_the_object_attack_not_the_citizen_s() {
    use crate::ai::ai_load::uflags2;
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.attack = 240;
    sim.combat.table.set(ty, ty, 86);
    let mut citizen = crate::UnitType {
        type_index: 0x164,
        hits: 100,
        ..crate::UnitType::default()
    };
    citizen.cols.unit_flags2 = uflags2::FLAG2_GENERAL;
    let citizen = sim.add_unit_type(citizen);
    let me = put(&mut sim, 1, ty, Pos::new(9000, 9000));
    let them = put(&mut sim, 0, ty, Pos::new(9600, 9000));
    sim.units[them].decoy = true;
    let (a, t) = (Obj::Unit(me), Obj::Unit(them));
    let blow = |s: &Sim| {
        combat::get_damage_checked(
            &s.tables.tuning,
            &s.profile(a),
            s.attacker_side(a),
            &s.profile(t),
            s.target_side(t, a),
            s.attack_of(a),
            s.armor_of(t),
            s.table_pct(a, t),
            Angle(0),
            false,
            false,
            s.frame,
            &s.mods_of(1),
        )
    };
    let alone = (
        sim.attack_of(a),
        blow(&sim),
        sim.compare_target(a, t, true, false),
    );
    let c = put(&mut sim, 1, citizen, Pos::new(9000, 9000));
    sim.units[c].type_index = 0x164;
    assert_eq!(sim.attack_of(a), 260, "the Citizen's arm is in attack()");
    assert_eq!(alone.0, 240);
    // 240 × 86 / 100 is 206 alone and 260 × 86 / 100 is 223 beside the
    // Citizen, both under the object's 240: step 17's `max` is 240 either
    // way, and the blow past it (24,000 net, doubled by the later steps
    // at this bearing) does not move.
    assert_eq!(alone.1, 48_000);
    assert_eq!(blow(&sim), alone.1, "step 17 takes 240, not 260");
    assert_eq!(sim.compare_target(a, t, true, false), alone.2);
}

/// **A land object's blow on an intruder that is not on land is doubled**
/// (item 5572, `docs/COMBAT.md` §6 step 14, `docs/RECGAME.md` §226):
/// `get_damage` reads the target's `unit_masks & 0x400000`, the peace arm
/// of attrition's bit ([`crate::Unit::ignores_supply`]). Row 2025's Dutch Merchant `1/70` (`TypeIndex` 62, attack 130) strikes the
/// Transport Helicopter `2/22` (311, armour 1) at 25 % on 7827 for 5, where
/// `target_side` wrote the bit false for every unit and the blow was 2. The
/// types are the row's own columns. Made to fail with the bit dropped.
#[test]
fn a_land_blow_on_a_trespassing_aircraft_is_doubled() {
    use crate::territory::attrition::Domain;
    let (mut sim, _) = at_war();
    let mut ty_of = |attack: i32, domain: Domain, obj_masks: u32| {
        sim.add_unit_type(crate::UnitType {
            hits: 130,
            combat: Profile {
                attack,
                max_range: 8,
                armor: 1,
                uber_size: 1,
                domain,
                obj_masks,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    let merchant = ty_of(130, Domain::Land, 4_231_172);
    let helicopter = ty_of(200, Domain::Air, 303_562_816);
    for (a, t) in [(merchant, helicopter), (helicopter, merchant)] {
        sim.combat.table.set(a, t, 25);
    }
    sim.combat.table.set(helicopter, helicopter, 25);
    sim.combat.table.set(merchant, merchant, 25);
    // Each blow on its own target, which has taken nothing before it.
    let mut blow = |a: usize, t: usize, trespasses: bool| {
        let me = put(&mut sim, 1, a, Pos::new(35352, 55128));
        let them = put(&mut sim, 0, t, Pos::new(35071, 55071));
        sim.units[them].ignores_supply = trespasses;
        sim.do_damage(
            Obj::Unit(me),
            Obj::Unit(them),
            Angle(i32::MIN),
            true,
            256,
            false,
            false,
            7827,
        );
        130 - sim.units[them].health
    };
    assert_eq!(
        blow(merchant, helicopter, false),
        2,
        "the bit clear: 37 / 10 - 1"
    );
    assert_eq!(
        blow(merchant, helicopter, true),
        5,
        "the bit up: 69 / 10 - 1"
    );
    // A land target under a land unit, and any target under an aircraft,
    // take the plain blow with the bit up.
    assert_eq!(
        blow(merchant, merchant, true),
        blow(merchant, merchant, false)
    );
    assert_eq!(
        blow(helicopter, helicopter, true),
        blow(helicopter, helicopter, false)
    );
}

/// **Under the assassin's rule a ship takes double from every leader but the
/// one its own owner hunts** (item 5607, `docs/COMBAT.md` §6 step 14,
/// `docs/RECGAME.md` §244.4): `644861`-`644889` asks `get_target` of the
/// struck ship's leader and compares it with the attacker's. The original
/// run on run2365's packet (`tools/recomp/assassin_readers.py`): 0's
/// building on the ship of 1, who hunts 0, is 8 under either style, and on
/// 3's, who hunts 2, it is 7 and 17.
#[test]
fn a_ship_takes_double_from_all_but_its_owner_s_target() {
    use crate::territory::attrition::Domain;
    let mut sim = at_war_with_slots(3).0;
    let mut ty_of = |domain: Domain| {
        sim.add_unit_type(crate::UnitType {
            hits: 130,
            combat: Profile {
                attack: 130,
                max_range: 8,
                armor: 1,
                uber_size: 1,
                domain,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    let (gun, ship) = (ty_of(Domain::Land), ty_of(Domain::Sea));
    let plane = ty_of(Domain::Air);
    for a in [gun, ship, plane] {
        for t in [gun, ship, plane] {
            sim.combat.table.set(a, t, 25);
        }
    }
    // 1 strikes 0. `list` says whom each hunts, `marked` that 0's unit has
    // the peace arm's mark, whose double row 2025 is the diff of.
    let blow = |style: i32, list: [usize; 8], a: usize, t: usize, marked: bool| {
        let mut s = sim.clone();
        s.ai.lobby.team_style = style;
        s.ai.lobby.start_list = list;
        let me = put(&mut s, 1, a, Pos::new(35352, 55128));
        let them = put(&mut s, 0, t, Pos::new(35071, 55071));
        s.units[them].ignores_supply = marked;
        s.do_damage(
            Obj::Unit(me),
            Obj::Unit(them),
            Angle(i32::MIN),
            true,
            256,
            false,
            false,
            7827,
        );
        130 - s.units[them].health
    };
    // 0 hunts 1, 1 hunts 2; then 0 hunts 2, 1 hunts 0.
    let hunted = [0, 1, 2, 3, 4, 5, 6, 7];
    let hunter = [0, 2, 1, 3, 4, 5, 6, 7];
    let plain = blow(1, hunter, gun, ship, false);
    let twice = blow(1, hunter, gun, ship, true);
    assert!(twice > 2 * plain && plain > 0, "{plain} and {twice}");
    let on = |list, a, t| blow(2, list, a, t, false);
    assert_eq!(on(hunted, gun, ship), plain, "by its owner's own target");
    assert_eq!(on(hunter, gun, ship), twice, "by its owner's hunter");
    let once = |a, t| blow(1, hunter, a, t, false);
    assert_eq!(on(hunter, gun, plane), once(gun, plane), "no ship");
    assert_eq!(on(hunter, ship, ship), once(ship, ship), "a ship's own");
}

/// **A detected decoy is worth 1** (item 4717, `docs/RECGAME.md` §12.3):
/// `compare_target@0064e5c0`'s tail (`64f2c1`..`64f2f9`) answers 1 for a
/// unit target with `unit_masks & 1` that `UnitData::is_detected@0060a630`
/// answers for the searcher's leader: `seen3` at its fog cell under the
/// searcher's ally mask. run1845's packet scored row 83's decoy `1/38` at
/// 1 for `2/125`, where this crate scored 376,354 and took it over the
/// real `1/24`. The same bit on a real unit, or the decoy's own side's
/// bit, leaves the value standing.
#[test]
fn a_detected_decoy_scores_one() {
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.attack = 240;
    sim.combat.table.set(ty, ty, 86);
    let me = put(&mut sim, 1, ty, Pos::new(9000, 9000));
    let them = put(&mut sim, 0, ty, Pos::new(9600, 9000));
    let (a, t) = (Obj::Unit(me), Obj::Unit(them));
    let (w, h) = (sim.world.width(), sim.world.height());
    assert!(sim.world.set_fog(vec![0; (w * h * 4) as usize]));
    let fog = crate::vision::UNITS_PER_FOG;
    let (fx, fy) = (sim.units[them].pos.x / fog, sim.units[them].pos.y / fog);
    let real = sim.compare_target(a, t, true, false);
    sim.units[them].decoy = true;
    let hidden = sim.compare_target(a, t, true, false);
    assert!(hidden > 1, "an undetected decoy keeps its value ({hidden})");
    sim.world.set_seen3(fx, fy, 1 << 0);
    assert_eq!(
        sim.compare_target(a, t, true, false),
        hidden,
        "its own side's bit detects nothing for 1"
    );
    sim.world.set_seen3(fx, fy, 1 << 1);
    assert_eq!(
        sim.compare_target(a, t, true, false),
        1,
        "detected by the searcher's side"
    );
    sim.units[them].decoy = false;
    assert_eq!(
        sim.compare_target(a, t, true, false),
        real,
        "a real unit under the same bit stands"
    );
}

/// **Infantry on rocky ground takes `get_damage`'s step 22** (item 4628,
/// `docs/RECGAME.md` §13.5): a target whose type mask carries an
/// infantry bit (`& 0x10108`), standing on a cell whose `WData.flags`
/// has `cell::ROCK` (`644c85`..`644cf2`), takes `dmg × rocky_modifier >>
/// 8`. `target_side` wrote `rocky` false for every unit; run1819's packet
/// struck row 133's Elite Special Forces `2/0` for 11 where this crate
/// dealt 18. Made to fail with the cell's flag unread.
#[test]
fn infantry_on_a_rock_cell_takes_the_rocky_cut() {
    let blow = |flags: u16| {
        let (mut sim, _) = at_war();
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 400,
            combat: Profile {
                attack: 180,
                max_range: 4,
                uber_size: 1,
                obj_masks: combat::mask::MODERN_INF,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        let at = Pos::new(2016, 2016);
        sim.world.set_cell_data(
            at.cell(),
            crate::world::CellData {
                flags,
                ..crate::world::CellData::default()
            },
        );
        let me = put(&mut sim, 1, ty, Pos::new(1000, 1000));
        let them = put(&mut sim, 0, ty, at);
        let p = round(&sim, me, Some(Obj::Unit(them)), at, 0);
        sim.land(p, 2375);
        400 - sim.units[them].health
    };
    let plain = blow(0);
    assert!(plain > 2, "plain ground: {plain}");
    assert_eq!(
        blow(crate::ids::cell::ROCK),
        (plain * 170) >> 8,
        "rock: {plain} × rocky_modifier 170 >> 8"
    );
    // Another cell bit leaves the blow alone.
    assert_eq!(blow(crate::ids::cell::FOREST), plain);
}

/// **A bribed copy born past its hits is open, and the round that lands on
/// its point kills it** (item 5247, `docs/RECGAME.md` §126).
/// `Unit::swap_team@006118d0` copies the old figure's `damage` (`:54`) and
/// its `flags` but `0x40` (`:59`, `:63`), and sets the copy down (`:77`),
/// so a copy whose new owner's hits are under that damage is an open slot
/// at `health <= 0`. `Ammo::do_damage@00678060:76`–`:81` drops the round's
/// closed target, and `check_hit@00678d90:38`'s `find_unit@0065ca80` asks
/// vslots `+8` and `+0xbc`, never hit points, so it finds the copy, and
/// `Object::do_damage` kills it with a `dtype` 2 deaths record. Row 98's
/// 9154 (run2451): who=5's Spy bribes who=2's AA Battery `2/66` at 6 of
/// 180, the copy `5/39` is born at −24 of 150, and who=5's own round on
/// `2/66`'s point kills it (deaths record 25, `cur_anim` 18).
///
/// Made to fail with `check_hit` back on `alive()` (the round flies on
/// and the copy stands), with `units_inc_time` back on `alive()` (the
/// copy's clock stands, and row 98's 9154 is one draw short), and with the
/// copy's open bit not set.
#[test]
fn a_bribed_copy_past_its_hits_dies_to_the_round_landing_on_its_point() {
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.target_size = 200;
    let spy = put(&mut sim, 1, ty, Pos::new(1000, 1000));
    let shooter = put(&mut sim, 1, ty, Pos::new(1000, 4000));
    let at = Pos::new(61848 % 4608, 39144 % 4608);
    let old = put(&mut sim, 0, ty, at);
    // The old owner's hits are 180 where the type's are 100: 124 taken,
    // so the copy is born at 100 − 124 = −24.
    sim.units[old].max_health = 180;
    sim.units[old].health = 56;
    let copy = sim.cast_bribe_unit(spy, old).expect("a copy is born");
    let c = &sim.units[copy];
    assert_eq!(c.health, -24, "born past its hits");
    assert!(c.open() && c.on_map, "and open on the map");
    assert!(!sim.units[old].open(), "the old figure is closed");
    // `Objects::inc_time@0065db70` asks `flags & 1` alone: the copy's
    // figure runs its clock (row 98's `set_anim` draw on 9154).
    assert!(!sim.units[copy].guys.is_empty(), "a figure");
    let before = sim.units[copy].guys[0].cur_time;
    sim.guys_inc_time();
    assert_ne!(
        sim.units[copy].guys[0].cur_time, before,
        "the copy's clock runs"
    );
    let deaths = sim.combat.deaths.len();
    let at = sim.units[copy].pos;
    let landing = Pos::new(at.x + 28, at.y + 24);
    let p = round(&sim, shooter, Some(Obj::Unit(old)), landing, 0);
    assert!(!sim.hit_target(&p), "the closed target is not hit");
    assert_eq!(
        sim.check_hit(&p),
        Some(Obj::Unit(copy)),
        "find_unit finds the copy"
    );
    sim.land(p, 9154);
    assert!(!sim.units[copy].open(), "the copy is closed");
    assert_eq!(
        sim.combat.deaths.len(),
        deaths + 1,
        "with its deaths record"
    );
    let d = sim.combat.deaths.last().expect("a record");
    assert_eq!((d.who, d.o), (1, i32::from(sim.units[copy].index)));
    assert!(
        [combat::death_anim(2, 0), combat::death_anim(2, 1)].contains(&d.cur_anim),
        "a round's kill, dtype 2: {}",
        d.cur_anim
    );
}

/// **A burning round kills with `dtype` 4** (item 3580, `docs/AI.md`
/// §313): `Object::do_damage@0064a480`'s `verify_ammo_flags(…, 0x10)`
/// on the round's ammo piece — `effects_graphics.xml`'s `flame="1"`,
/// the Fire Lances' `FirelanceAmmo` — overrides `get_damage`'s 2, and
/// `Unit::close` then spends its three draws (`+0xcb6`, `+0xce6`,
/// `+0xd0a`) where an ordinary death spends one: run1202b's Fire Lances
/// `1/31` on the Citizen `0/10` at 3030. Made to fail with the arm dropped.
#[test]
fn a_burning_round_kills_with_the_ammo_graphic_s_three_draws() {
    let sites = |flame: bool| {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 1, ty, Pos::new(1000, 1000));
        let them = put(&mut sim, 0, ty, Pos::new(2016, 2016));
        sim.units[them].health = 1;
        let mut p = round(&sim, me, Some(Obj::Unit(them)), Pos::new(2016, 2016), 0);
        p.flame = flame;
        sim.trace.trace_phases = true;
        sim.land(p, 3030);
        assert!(!sim.units[them].alive(), "flame {flame}: dead");
        let marks: Vec<String> = sim
            .trace
            .phase_marks
            .iter()
            .map(|(l, _)| l.clone())
            .filter(|l| l.starts_with("Unit::close"))
            .collect();
        (marks, sim.combat.deaths.last().map(|d| d.cur_anim))
    };
    let (plain, _) = sites(false);
    assert_eq!(plain, [SITE_DEATH_ANIM]);
    let (burning, anim) = sites(true);
    assert_eq!(
        burning,
        [SITE_DEATH_ANIM, SITE_DEATH_ANIM_ALT, SITE_DEATH_ANIM_FACING]
    );
    assert!(matches!(anim, Some(0x11 | 0x12)), "{anim:?}");
}

/// **A decoy's overflow strikes its captain** (`Object::take_damage
/// @00652020:619`–`631`, item 3393): a round on the tail of a decoy
/// squad of three takes `get_damage`'s step 17, and the points past each
/// figure's share pass up the chain as `close` re-links it, so the whole
/// squad falls on the one round — run1015b's Inti Macemen `1/92`,
/// `1/90`, `1/91` on 13392. A squad that is no decoy loses no figure to
/// the one blow. Made to fail with the arm dropped.
#[test]
fn a_decoy_squad_falls_to_one_round_on_its_tail() {
    for decoy in [false, true] {
        let (mut sim, ty) = at_war();
        sim.tables.unit_types[ty].combat.uber_size = 3;
        let me = put(&mut sim, 1, ty, Pos::new(1000, 1000));
        let chain: Vec<usize> = (0..3)
            .map(|k| put(&mut sim, 0, ty, Pos::new(2016 + 48 * k, 2016)))
            .collect();
        let head = i32::from(sim.units[chain[0]].index);
        for (k, &u) in chain.iter().enumerate() {
            let un = &mut sim.units[u];
            un.decoy = decoy;
            un.squad_size = 3;
            un.captain = k == 0;
            un.combat.captain = head;
            un.o_up = (k > 0).then(|| chain[k - 1]);
            un.o_down = chain.get(k + 1).copied();
        }
        let p = round(&sim, me, Some(Obj::Unit(chain[2])), Pos::new(2112, 2016), 0);
        sim.land(p, 3393);
        let dead: Vec<bool> = chain.iter().map(|&u| !sim.units[u].alive()).collect();
        if decoy {
            assert_eq!(dead, [true, true, true], "the decoy squad falls whole");
        } else {
            assert_eq!(dead, [false, false, false], "one blow, no figure down");
        }
    }
}

/// **`UnitData::armor@00610160`'s rally arm** (item 3385): a hero's
/// own unit inside its radius, `get_radius × 0xc0` by `vector_dist`,
/// and the hero itself, add `GENERAL_RALLY_ARMOR × (general_upgrade +
/// 1)`; one tile-unit past the radius, or another player's hero, adds
/// nothing. Made to fail with the arm dropped.
#[test]
fn a_general_rallies_armour_inside_its_radius() {
    use crate::ai::ai_load::uflags2;
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.armor = 2;
    let mut general = crate::UnitType {
        type_index: 0x100,
        hits: 100,
        ..crate::UnitType::default()
    };
    general.cols.unit_flags2 = uflags2::FLAG2_GENERAL;
    let general = sim.add_unit_type(general);
    let me = put(&mut sim, 1, ty, Pos::new(9000, 9000));
    let armour = |s: &Sim| s.armor_of(Obj::Unit(me));
    assert_eq!(armour(&sim), 2, "no hero");
    let hero = put(&mut sim, 1, general, Pos::new(9000, 9000));
    let reach = sim.hero_radius(hero) * 0xc0;
    sim.units[hero].pos.x += reach;
    let rally = sim.tables.tuning.general_rally_armor;
    assert_eq!(rally, 2, "the shipped GENERAL_RALLY_ARMOR");
    assert_eq!(armour(&sim), 2 + rally, "on the radius");
    assert_eq!(sim.armor_of(Obj::Unit(hero)), rally, "the hero itself");
    sim.units[hero].pos.x += 1;
    assert_eq!(armour(&sim), 2, "one past it");
    sim.units[hero].pos.x -= 1;
    sim.units[hero].owner = 0;
    assert_eq!(armour(&sim), 2, "another player's hero");
}

/// **The patriots' armour inside the rally arm** (item 3986,
/// `UnitData::armor@00610160`'s two last terms, `docs/GOLDEN.md` §179):
/// a unit in reach of one of its owner's `THECITIZEN`s (`0x164`, The
/// Comrade) adds `THECITIZEN_ARMOR_BONUS` beside the rally term; a
/// Stable-trained unit in reach of its owner's Monarch (`0x162`) adds
/// `THEMONARCH_CAV_ARMOR`, and a unit of any other trainer does not.
/// Made to fail with either term dropped.
#[test]
fn a_comrade_and_a_monarch_add_their_armour_inside_the_rally_arm() {
    use crate::ai::ai_load::uflags2;
    use crate::cities::build::{BuildType, Ident};
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.armor = 1;
    let rally = sim.tables.tuning.general_rally_armor;
    assert_eq!(
        (
            sim.tables.tuning.thecitizen_armor_bonus,
            sim.tables.tuning.themonarch_cav_armor
        ),
        (2, 2),
        "the shipped THECITIZEN_ARMOR_BONUS and THEMONARCH_CAV_ARMOR"
    );
    let hero = |sim: &mut Sim, type_index: i32| {
        let mut t = crate::UnitType {
            type_index,
            hits: 100,
            ..crate::UnitType::default()
        };
        t.cols.unit_flags2 = uflags2::FLAG2_GENERAL;
        sim.add_unit_type(t)
    };
    let comrade = hero(&mut sim, 0x164);
    let monarch = hero(&mut sim, 0x162);
    // A Stable type: its tree row's `where_` is a building type whose
    // ident is the Stable.
    let mut tree = crate::tech::TechTree::new();
    let horse = tree.add(crate::tech::TypeDef::unit(
        "Heavy Knight",
        crate::tech::UnitTraits::default(),
    ));
    let stab = tree.add(crate::tech::TypeDef::building("Stable"));
    tree.types[horse].where_ = Some(stab);
    tree.finalize();
    sim.set_tech_tree(tree);
    sim.tables.build_types.push(BuildType {
        ident: Ident::Stable,
        tree: Some(stab),
        ..BuildType::default()
    });
    let knight_t = sim.add_unit_type(crate::UnitType {
        hits: 100,
        tree: Some(horse),
        combat: Profile {
            armor: 1,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    assert_eq!(sim.trainer_ident(knight_t), Some(Ident::Stable));
    let foot = put(&mut sim, 1, ty, Pos::new(9000, 9000));
    let knight = put(&mut sim, 1, knight_t, Pos::new(9000, 9000));
    let armour = |s: &Sim, u: usize| s.armor_of(Obj::Unit(u));
    let c = put(&mut sim, 1, comrade, Pos::new(9192, 9000));
    sim.units[c].type_index = 0x164;
    assert_eq!(armour(&sim, foot), 1 + rally + 2, "a Comrade beside it");
    assert_eq!(
        armour(&sim, knight),
        1 + rally + 2,
        "the knight, the Comrade's term alone"
    );
    sim.units[c].owner = 0;
    assert_eq!(armour(&sim, foot), 1, "another player's Comrade");
    let m = put(&mut sim, 1, monarch, Pos::new(9192, 9000));
    sim.units[m].type_index = 0x162;
    assert_eq!(armour(&sim, foot), 1 + rally, "a Monarch: no term on foot");
    assert_eq!(
        armour(&sim, knight),
        1 + rally + 2,
        "a Monarch beside Stable cavalry"
    );
    sim.units[m].pos.x += sim.hero_radius(m) * 0xc0;
    assert_eq!(armour(&sim, knight), 1, "the Monarch out of reach");
}

/// **A Senator armours its own buildings in reach** (item 3986,
/// `WallData::armor@0063fa60`'s Senator term, `docs/GOLDEN.md` §179):
/// one of the owner's `THESENATOR`s (`0x161`) whose radius covers the
/// building less its footprint's `(x_size + y_size) × 0x60` adds
/// `THESENATOR_BUILD_ARMOR` — and before the unfinished halving, so a
/// site holds half the sum. Made to fail with the term dropped, and
/// with it taken after the halving.
#[test]
fn a_senator_armours_its_buildings_before_the_halving() {
    use crate::ai::ai_load::uflags2;
    let (mut sim, _) = at_war();
    assert_eq!(
        sim.tables.tuning.thesenator_build_armor, 5,
        "the shipped THESENATOR_BUILD_ARMOR"
    );
    sim.tables
        .build_types
        .push(crate::cities::build::BuildType {
            x_size: 3,
            y_size: 3,
            ..crate::cities::build::BuildType::default()
        });
    let bt = sim.tables.build_types.len() - 1;
    let b = sim.add_building(1, Pos::new(9000, 9000), 0);
    sim.buildings[b].ty = Some(bt);
    sim.buildings[b].combat = Some(Profile {
        armor: 4,
        x_size: 3,
        y_size: 3,
        ..Profile::default()
    });
    let armour = |s: &Sim| s.armor_of(Obj::Building(b));
    assert_eq!(armour(&sim), 4, "no Senator");
    let mut t = crate::UnitType {
        type_index: 0x161,
        hits: 100,
        ..crate::UnitType::default()
    };
    t.cols.unit_flags2 = uflags2::FLAG2_GENERAL;
    let senator = sim.add_unit_type(t);
    let reach = (3 + 3) * 0x60;
    let h = put(&mut sim, 1, senator, Pos::new(9000, 9000));
    sim.units[h].type_index = 0x161;
    sim.units[h].pos.x += sim.hero_radius(h) * 0xc0 + reach;
    assert_eq!(armour(&sim), 9, "on the reach, the footprint's slack");
    sim.buildings[b].active = false;
    assert_eq!(armour(&sim), 4, "a site: (4 + 5) / 2");
    sim.buildings[b].active = true;
    sim.units[h].pos.x += 1;
    assert_eq!(armour(&sim), 4, "one past it");
    sim.units[h].pos.x -= 1;
    sim.units[h].owner = 0;
    assert_eq!(armour(&sim), 4, "another player's Senator");
}

/// **A decoy's round strikes nothing** (`Object::do_damage@0064a480`,
/// item 1522): the attacker is a unit with `unit_masks & 1`, and the
/// function returns after its `count < 1` test and before `get_damage`
/// — no damage, no `build_masks` bookkeeping, and no first-wound draw.
/// run666's Bombard decoys `1/96`, `1/95` and `1/106` landed on
/// `0/2000` three times without a mark where `1/139` and `1/84`, the
/// same type with the bit clear, took 135 off it. Made to fail with the
/// gate dropped.
#[test]
fn a_decoy_s_round_strikes_nothing() {
    for decoy in [false, true] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 1, ty, Pos::new(1000, 1000));
        sim.units[me].decoy = decoy;
        let b = sim.add_building(0, Pos::new(2016, 2016), 0);
        sim.buildings[b].started = true;
        sim.buildings[b].active = true;
        sim.buildings[b].combat = Some(Profile {
            x_size: 1,
            y_size: 1,
            ..Profile::default()
        });
        sim.buildings[b].health = 500;
        let before = sim.rng;
        let p = round(&sim, me, Some(Obj::Building(b)), Pos::new(2016, 2016), 1);
        sim.land(p, 1522);
        assert_eq!(
            sim.combat.hits.len(),
            usize::from(!decoy),
            "decoy {decoy}: a strike"
        );
        assert_eq!(
            sim.buildings[b].damage > 0,
            !decoy,
            "decoy {decoy}: the building's damage"
        );
        assert_eq!(
            sim.rng == before,
            decoy,
            "decoy {decoy}: the first-wound draw is spent by a real blow alone"
        );
    }
}

/// **A closed decoy's round is a real blow** (`Unit::close@0060ee50:603`,
/// item 3322): `close` clears `unit_masks & 1` at its tail, so a round
/// still in flight when its decoy closes lands as an ordinary one —
/// run956c's Horse Archers decoy `1/110`, closed on 18367, struck who=0's
/// Village for 1.0 on 18368 (`docs/AI.md` §265). Made to fail with
/// `clear_decoy_at_close` taken out of `close_decoy`.
#[test]
fn a_closed_decoy_s_round_in_flight_strikes() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 1, ty, Pos::new(1000, 1000));
    sim.units[me].decoy = true;
    let b = sim.add_building(0, Pos::new(2016, 2016), 0);
    sim.buildings[b].started = true;
    sim.buildings[b].active = true;
    sim.buildings[b].combat = Some(Profile {
        x_size: 1,
        y_size: 1,
        ..Profile::default()
    });
    sim.buildings[b].health = 500;
    let p = round(&sim, me, Some(Obj::Building(b)), Pos::new(2016, 2016), 1);
    sim.close_decoy(me);
    assert!(!sim.units[me].decoy, "a closed unit is no decoy");
    sim.land(p, 3322);
    assert_eq!(sim.combat.hits.len(), 1, "the round strikes");
    assert!(sim.buildings[b].damage > 0, "the building takes it");
}

/// **A decoy's expiry raises its owner's units bit** (`Unit::close`'s
/// `:79`, item 4159's fifteenth residue): `Unit::process` closes an aged
/// decoy through vslot `+0x150`, `Unit::close`, whose `leader_flags |=
/// 0x800000` stands ahead of every count gate, the decoy's included. run1013's
/// 21 decoys of group 65 and run1014's 19 of group 64 close on 13631 at
/// `mana_burn` 2500, and the original's next `compute_score` (13639) recounts
/// the units part. Made to fail with the raise taken out of `close_decoy`.
#[test]
fn a_decoy_s_expiry_raises_its_owner_s_units_bit() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 1, ty, Pos::new(1000, 1000));
    sim.units[me].decoy = true;
    sim.leaders.score[1].dirty_units = false;
    sim.leaders.score[0].dirty_units = false;
    sim.close_decoy(me);
    assert!(
        sim.leaders.score[1].dirty_units,
        "a decoy's close raises its owner's units bit"
    );
    assert!(!sim.leaders.score[0].dirty_units, "and no other leader's");
}

/// **An aircraft's round passes over its own side** (`Ammo::check_hit`,
/// `678db9`..`678dcc`, item 1200): an air shooter that is not a
/// missile searches `SEARCH_NON_FRIENDLY`, which leaves out its own
/// player's units and nothing else; any other shooter searches them
/// all. Chapter forty-one's Biplane on 969, whose round came down
/// beside who=1's `1/1`. Made to fail with the test dropped.
#[test]
fn an_aircraft_s_round_passes_over_its_own_side() {
    for air in [true, false] {
        let (mut sim, ty) = at_war();
        let mut t = sim.tables.unit_types[ty].clone();
        t.combat.domain = if air { Domain::Air } else { Domain::Land };
        let shooter_ty = sim.add_unit_type(t);
        let mut foot = sim.tables.unit_types[ty].clone();
        foot.combat.target_size = 300;
        let foot = sim.add_unit_type(foot);
        let me = put(&mut sim, 1, shooter_ty, Pos::new(1000, 1000));
        let own = put(&mut sim, 1, foot, Pos::new(3050, 3000));
        let foe = put(&mut sim, 0, foot, Pos::new(3100, 3000));
        let p = round(&sim, me, None, Pos::new(3000, 3000), 0);
        sim.land(p, 969);
        let want = if air { foe } else { own };
        assert_eq!(
            sim.combat.hits.last().map(|h| h.target),
            Some(Obj::Unit(want)),
            "air {air}"
        );
    }
}

/// **A ship that attacks sideways turns broadside, to the nearer side**
/// (`Unit::fight@005fd4d0:698–714`, `docs/COMBAT.md` §49). run127's
/// own numbers: who=1's trireme at (12408, 35832), heading `0x55555555`
/// (120°), attacking who=0's at (11640, 34680). The bearing is
/// `−402259968` (−33.7°); the plus side, `671481856`, is 63.7° from the
/// heading and the minus side 116.3°, so the plus side it is, which is
/// what the dump's `angle` holds on block 617. The same geometry from a
/// heading on the other side takes the minus side, a type without `g`
/// takes the bearing, and a Patrol Boat shooting at a ship does too.
///
/// Made to fail first by returning the bearing: the golden widening's
/// `1/6` angle rows on 617 are that failure.
#[test]
fn a_sideways_ship_attacks_broadside_on_the_nearer_side() {
    let (mut sim, ty) = at_war();
    let ship = |sim: &mut Sim, flags: u32, type_index: i32| {
        let mut t = sim.tables.unit_types[ty].clone();
        t.cols.unit_flags = flags;
        t.type_index = type_index;
        t.combat.domain = Domain::Sea;
        sim.add_unit_type(t)
    };
    let trireme = ship(&mut sim, uflags::SIDEWAYS, 0x154);
    let plain = ship(&mut sim, 0, 0x154);
    let patrol = ship(&mut sim, uflags::SIDEWAYS, 0x185);
    let me = put(&mut sim, 1, trireme, Pos::new(12408, 35832));
    let foe = put(&mut sim, 0, trireme, Pos::new(11640, 34680));
    let direct = find_angle(11640 - 12408, 34680 - 35832);
    assert_eq!(direct, Angle(-402_259_968), "run127's bearing");
    sim.units[me].movement.heading = Angle(0x5555_5555);
    assert_eq!(
        sim.attack_angle(me, Obj::Unit(foe), direct),
        Angle(671_481_856),
        "the plus side, as the dump's block 617 holds"
    );
    sim.units[me].movement.heading = Angle(direct.0.wrapping_sub(0x3000_0000));
    assert_eq!(
        sim.attack_angle(me, Obj::Unit(foe), direct),
        Angle(direct.0.wrapping_sub(0x4000_0000)),
        "the minus side when it is the nearer"
    );
    sim.units[me].ty = Some(plain);
    assert_eq!(sim.attack_angle(me, Obj::Unit(foe), direct), direct);
    sim.units[me].ty = Some(patrol);
    assert_eq!(
        sim.attack_angle(me, Obj::Unit(foe), direct),
        direct,
        "a Patrol Boat does not broadside a ship"
    );
}

/// **A type whose pivot bears shoots on its own heading** —
/// `Unit::set_attack@005fce70` and `Guy::set_all_pivots@005d8bc0`
/// (`docs/COMBAT.md` §52). run145's chariot `0/8`: born facing
/// `0x5555_5555` (120°), its target 36.9° off that, and the dump's
/// `angle` still `1431655765` on 634, after the shot. The same unit
/// with the target 60° off turns, a type with no `<RESTRICTION>` turns
/// at 37°, and a node whose own range does not cover the bearing turns
/// too, both for a plain range (a Katyusha's −20..20) and for a
/// wrapped one (a Dreadnought's `45..−45`, the rear arc). The crew
/// figure is never aimed.
///
/// Made to fail first: with `set_attack` answering 0, the first
/// assertion reads the bearing, `993918976` — the golden widening's
/// 634 row in shape (the capture's own bearing is `991232000`; this
/// geometry is the capture's to within a degree).
#[test]
fn a_pivot_that_bears_shoots_without_turning() {
    let (mut sim, ty) = at_war();
    const CHARIOT: i32 = 195;
    let chariot = {
        let mut t = sim.tables.unit_types[ty].clone();
        t.type_index = CHARIOT;
        t.combat.max_range = 8;
        sim.add_unit_type(t)
    };
    sim.roster
        .art
        .pivots
        .insert(CHARIOT, [(4, (-180, 180))].into_iter().collect());
    let here = Pos::new(984, 8136);
    let shoot = |sim: &mut Sim, ty: usize, at: Pos| -> (Angle, Option<Obj>) {
        let me = put(sim, 0, ty, here);
        sim.units[me].guys = vec![anim::Guy::fresh(-1), anim::Guy::fresh(-1)];
        sim.units[me].movement.heading = Angle(0x5555_5555);
        sim.units[me].movement.facing = Angle(0x5555_5555);
        let foe = put(sim, 1, ty, at);
        sim.fight_pub(me, Obj::Unit(foe), 633);
        let aim = sim.units[me].guys[0].aim;
        assert_eq!(aim, Some(Obj::Unit(foe)), "figure 0 is aimed");
        assert_eq!(sim.units[me].guys[1].aim, None, "the crew is not");
        (sim.units[me].movement.heading, aim)
    };
    // run145's `0/8` and a target on the dump's bearing, 36.9° off.
    let near = Pos::new(here.x + 1536, here.y - 192);
    let bearing = find_angle(1536, -192);
    let off = crate::movement::angle_to_degrees(Angle(bearing.0.wrapping_sub(0x5555_5555)));
    assert_eq!(off - 360, -37, "the geometry is the capture's");
    assert_eq!(shoot(&mut sim, chariot, near).0, Angle(0x5555_5555));
    // Due south, 60° off: past the ±45° every pivot is held to.
    let far = Pos::new(here.x, here.y + 1536);
    assert_ne!(shoot(&mut sim, chariot, far).0, Angle(0x5555_5555));
    // No `<RESTRICTION>`: the plain type turns at 37°.
    assert_ne!(shoot(&mut sim, ty, near).0, Angle(0x5555_5555));
    // A node that cannot reach 37°, plain and wrapped.
    sim.roster
        .art
        .pivots
        .insert(CHARIOT, [(4, (-20, 20))].into_iter().collect());
    assert_ne!(shoot(&mut sim, chariot, near).0, Angle(0x5555_5555));
    sim.roster
        .art
        .pivots
        .insert(CHARIOT, [(4, (45, -45))].into_iter().collect());
    assert_ne!(shoot(&mut sim, chariot, near).0, Angle(0x5555_5555));
    sim.roster
        .art
        .pivots
        .insert(CHARIOT, [(4, (-45, -30))].into_iter().collect());
    assert_eq!(shoot(&mut sim, chariot, near).0, Angle(0x5555_5555));
}

/// **The pivot bears from its node, not the unit's square**
/// (`docs/COMBAT.md` §54). run145's `0/8` on 684: at `984, 8136`,
/// facing 120°, its target `1/7` at `1512, 7944` bears 69.9°, 50° off
/// the heading from the square. The Chariot's figure (piece 145) has
/// its node at `(−102, −59)` from the square at that facing, and from
/// there `1/7` is 42° off, so the original shoots without turning:
/// run147's packet answers `Unit::set_attack(0/8, 7, 1)` with 1, and
/// `(6, 1)`, `1/6` at `1608, 7800` (51° off from the node), with 0.
///
/// Made to fail first: with `pivot::offset` answering `(0, 0)` the
/// first assertion reads the bearing, `834011136` — the widening's
/// 685 row.
#[test]
fn a_pivot_bears_from_its_node() {
    let (mut sim, ty) = at_war();
    const CHARIOT: i32 = 195;
    let chariot = {
        let mut t = sim.tables.unit_types[ty].clone();
        t.type_index = CHARIOT;
        t.combat.max_range = 8;
        sim.add_unit_type(t)
    };
    sim.roster
        .art
        .pivots
        .insert(CHARIOT, [(4, (-180, 180))].into_iter().collect());
    let here = Pos::new(984, 8136);
    let heading = Angle(0x5555_5555);
    let shoot = |sim: &mut Sim, piece: i32, at: Pos| -> Angle {
        let me = put(sim, 0, chariot, here);
        sim.units[me].guys = vec![anim::Guy::fresh(piece), anim::Guy::fresh(12817)];
        sim.units[me].movement.heading = heading;
        sim.units[me].movement.facing = heading;
        let foe = put(sim, 1, ty, at);
        sim.fight_pub(me, Obj::Unit(foe), 684);
        sim.units[me].movement.heading
    };
    let seven = Pos::new(1512, 7944);
    let off = |from: Pos| {
        let b = find_angle(seven.x - from.x, seven.y - from.y);
        crate::movement::angle_to_degrees(Angle(heading.0.wrapping_sub(b.0)))
    };
    assert_eq!(
        (off(here), off(Pos::new(here.x - 102, here.y - 59))),
        (50, 42),
        "the geometry is the capture's"
    );
    assert_eq!(shoot(&mut sim, 145, seven), heading, "from the node");
    assert_ne!(shoot(&mut sim, -1, seven), heading, "a piece with no node");
    assert_ne!(
        shoot(&mut sim, 145, Pos::new(1608, 7800)),
        heading,
        "1/6 is past 45° from the node too"
    );
}

/// **Under an `ATTACK_GROUND` order a figure bears on the order's point,
/// aimed or not** (item 4608, `Guy::set_all_pivots@005d8bc0`,
/// `005d8c69`..`005d8d2b`): `do_attack_ground` clears the aim before its
/// swing, and `Guy::move`'s re-aim reaches the call with none. Theirs takes
/// `att_x`/`att_y` off the head order and writes `des_turret_angles`; with
/// no order, a figure with no aim writes nothing and answers 1. A live aim
/// under the order is passed over for the point too.
///
/// Made to fail first: with the seam's old body (the aim alone) the first
/// assertion reads `des[0]` 0 and `des_flags` 0, row 93's guy 51 on 2966.
#[test]
fn a_figure_under_an_attack_ground_order_bears_on_its_point() {
    let (mut sim, ty) = at_war();
    sim.roster.art.pivots.insert(
        sim.tables.unit_types[ty].type_index,
        [(4, (-180, 180))].into_iter().collect(),
    );
    sim.tables.unit_types[ty].combat.max_range = 8;
    let here = Pos::new(3000, 3000);
    let me = put(&mut sim, 0, ty, here);
    sim.units[me].guys = vec![anim::Guy::fresh(-1)];
    sim.units[me].movement.facing = Angle(0);
    let point = Pos::new(3000 + 768, 3000 + 768);
    let bearing = find_angle(768, 768).0;
    // No order, no aim: nothing is written and the answer is 1.
    sim.units[me].guys[0].turret.des = [7, 0, 0, 0];
    assert!(sim.set_all_pivots(me, 0, None));
    assert_eq!(sim.units[me].guys[0].turret.des[0], 7, "no order, no write");
    sim.enqueue(
        me,
        crate::orders::Order {
            flags: 0,
            body: crate::orders::Body::AttackGround(crate::orders::AttackGroundOrder {
                at: point,
                sea: false,
                attack_unit: 2,
            }),
        },
        crate::orders::QueuePos::First,
    );
    sim.set_all_pivots(me, 0, None);
    let t = sim.units[me].guys[0].turret;
    assert_eq!((t.des[0], t.des_flags), (bearing, 1), "the point, unaimed");
    // A live foe due south: the order's point still wins.
    let foe = put(&mut sim, 1, ty, Pos::new(3000, 4536));
    sim.units[me].guys[0].turret.des = [0; 4];
    sim.set_all_pivots(me, 0, Some(Obj::Unit(foe)));
    assert_eq!(
        sim.units[me].guys[0].turret.des[0], bearing,
        "the point, aimed"
    );
}

/// **`set_attack` turns toward a target open on the slot's bit and on the
/// map** (item 5479, the ledger's A-14; `Unit::set_attack@005fce70:27`-
/// `:31`): the pivot arm runs when the target's vslot `+8` (the bit) and
/// `+0xbc` (on the map) both answer, or its `+0x1c`, which a unit's table
/// folds to a function answering 0. A target just garrisoned is off the
/// map: the answer is 0 and the unit turns.
///
/// Made to fail first on the base, which asked `alive()` alone and ran the
/// pivots on the garrisoned target.
#[test]
fn set_attack_on_a_target_off_the_map_runs_no_pivots() {
    let (mut sim, ty) = at_war();
    sim.roster.art.pivots.insert(
        sim.tables.unit_types[ty].type_index,
        [(4, (-180, 180))].into_iter().collect(),
    );
    sim.tables.unit_types[ty].combat.max_range = 8;
    let here = Pos::new(3000, 3000);
    let me = put(&mut sim, 0, ty, here);
    sim.units[me].guys = vec![anim::Guy::fresh(-1)];
    let foe = put(&mut sim, 1, ty, Pos::new(3000 + 768, 3000));
    sim.units[me].movement.facing = find_angle(768, 0);
    assert!(
        sim.set_attack(me, Obj::Unit(foe)),
        "on the map: the pivots bear"
    );
    sim.units[foe].on_map = false;
    assert!(sim.units[foe].open(), "still open on the slot's bit");
    assert!(
        !sim.set_attack(me, Obj::Unit(foe)),
        "off the map: no pivots, the unit turns"
    );
}

/// `ObjectData::valid_target_const@006472c0`'s first line, `7 < who`,
/// which runs *before* the diplomacy question. To show that it is the
/// leader bound doing the work and not the sim's short table, the table
/// here is ten wide and gaia is declared at war: the animal is still
/// nobody's target, and the ring search — which walks the cell chains
/// with no leader bound of its own — steps over it to the enemy behind.
#[test]
fn a_gaia_animal_is_no_ones_target_even_at_war() {
    let (mut sim, ty) = at_war_with_slots(usize::from(PLAYER_SLOTS) + 2);
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let sheep = put(&mut sim, PLAYER_SLOTS, ty, Pos::new(0x1040, 0x1000));
    sim.leaders.at_war[0][usize::from(PLAYER_SLOTS)] = true;
    sim.leaders.at_war[usize::from(PLAYER_SLOTS)][0] = true;
    assert!(sim.units[sheep].is_gaia());
    assert!(sim.is_enemy(0, PLAYER_SLOTS), "the table says enemy");
    assert!(sim.valid_target(Obj::Unit(me), Obj::Unit(foe)));
    assert!(!sim.valid_target(Obj::Unit(me), Obj::Unit(sheep)));
    assert_eq!(
        sim.find_nearby_target(Obj::Unit(me), 0),
        Some(Obj::Unit(foe))
    );
}

/// **A sea-only attacker takes only a sea unit** (item 3646,
/// `ObjectData::valid_target_const@006472c0`, `6473c3`–`6473ea`): a
/// type whose `unit_flags` carries `0x2000` (`n`, the fire rafts and
/// fire ships) or `0x100000` (`u`, the submarines) refuses a land
/// unit and a building, a sea one among them, and takes a ship. A
/// Frigate beside it, with neither flag, takes all three — run1304b's
/// group 71 on 4859, where the Fire Ship `1/86` is never handed the
/// Citizen `0/12` its Frigate and Bombard Ships are. Made to fail on
/// purpose with the arm dropped.
/// **A Bomber-line searcher refuses a helicopter** (item 3800,
/// `ObjectData::valid_target_const@006472c0`, `006474ee`'s arm): a
/// helicopter target (`unit_flags & 0x20`) is refused to a searcher
/// of the Bomber line (`is(0x130)`) or a tank (`unit_flags &
/// 0x80000`), and taken by any other air unit with a range — run1468's
/// Stealth Bomber `1/17` is never handed the Attack Helicopter `2/15`
/// on 622, where the Jet Fighter `1/14` is (`docs/GOLDEN.md` §152.1).
/// Made to fail on purpose with the arm dropped.
#[test]
fn a_bomber_never_takes_a_helicopter() {
    let (mut sim, land) = at_war();
    let air_type = |sim: &mut Sim, tree: Option<crate::tech::TypeId>, flags: u32| {
        let mut t = sim.tables.unit_types[land].clone();
        t.combat.domain = Domain::Air;
        t.cols.unit_flags = flags;
        let ty = sim.add_unit_type(t);
        // The lineage after the add: the fixture keeps no tech table.
        sim.tables.unit_types[ty].tree = tree;
        ty
    };
    let bomber = air_type(&mut sim, Some(crate::air::BOMBER), 0);
    let fighter = air_type(&mut sim, None, 0);
    let heli = air_type(&mut sim, None, crate::ai::ai_load::uflags::FLAG_HELICOPTER);
    let mut tank = sim.tables.unit_types[land].clone();
    tank.cols.unit_flags = crate::ai::ai_load::uflags::TANK;
    let tank = sim.add_unit_type(tank);
    let at = |x| Pos::new(0x1000 + x, 0x1000);
    let b = put(&mut sim, 1, bomber, at(0));
    let f = put(&mut sim, 1, fighter, at(0x20));
    let k = put(&mut sim, 1, tank, at(0x40));
    let target = Obj::Unit(put(&mut sim, 0, heli, at(0x100)));
    assert!(!sim.valid_target_const(Obj::Unit(b), target), "the bomber");
    assert!(!sim.valid_target_const(Obj::Unit(k), target), "the tank");
    assert!(sim.valid_target_const(Obj::Unit(f), target), "the fighter");
}

/// **An air target is aimed at its figure's altitude** (item 3804,
/// `Ammo::init@0067bbf0`, `0x67c949`..: a unit of domain `+0x218 ==
/// 2` loads `guys[0] +0x14`; `docs/GOLDEN.md` §152.3): run1469's
/// Attack Helicopter `1/15` at `z` 60 is aimed at 60 and the parked
/// Jet Fighter `1/14` at 0, whatever the ground under them; a land
/// unit keeps its tile's. Made to fail on purpose with the ground
/// read back (60 against the tile's).
#[test]
fn an_air_target_is_aimed_at_its_figure_s_altitude() {
    let (mut sim, land) = at_war();
    let mut t = sim.tables.unit_types[land].clone();
    t.combat.domain = Domain::Air;
    t.cols.unit_flags = crate::ai::ai_load::uflags::FLAG_HELICOPTER;
    let heli = sim.add_unit_type(t);
    let at = Pos::new(0x1000, 0x1000);
    let h = put(&mut sim, 0, heli, at);
    let ground = sim.ground_z(at);
    sim.units[h].airframe.z = ground + 60;
    assert_eq!(sim.aim_z(Obj::Unit(h), false), (ground + 60).max(0));
    sim.units[h].airframe.z = 0;
    assert_eq!(sim.aim_z(Obj::Unit(h), false), 0, "a parked plane");
    let c = put(&mut sim, 0, land, at);
    assert_eq!(
        sim.aim_z(Obj::Unit(c), false),
        sim.world.object_z(at.tile()).max(0),
        "a land unit"
    );
}

/// **A building target is aimed at its stored height** (item 4755,
/// `Ammo::init@0067bbf0`'s `ez`, `0x67c93a`..: the target's own
/// `ObjectData +0xc`): a building's is [`crate::cities::building::Building::z`],
/// fixed at placement, not the tile under it now. Made to fail on purpose
/// with the tile read back.
#[test]
fn a_building_target_is_aimed_at_its_stored_height() {
    let (mut sim, _) = at_war();
    let at = Pos::new(0x1000, 0x1000);
    let b = sim.add_building(0, at, 0);
    let stored = sim.world.object_z(at.tile()) + 37;
    sim.buildings[b].z = stored;
    assert_eq!(sim.aim_z(Obj::Building(b), false), stored);
    assert_eq!(sim.aim_z(Obj::Building(b), true), stored + 0x4b, "rolled");
}

/// **`get_damage`'s height step reads each side's stored height** (item
/// 4882, `get_damage@00644130:405`–`:407`: `this +0xc` and the target's
/// `+0xc`, `docs/RECGAME.md` §14.4). A building's is
/// [`crate::Building::z`], fixed at placement; a unit's is its held height
/// where a terraform left one. Row 88's tower `2/2014` stands at 130 on
/// tile ground 98: its arrow on the Supply Wagon `1/181` (z 35) takes the
/// bonus's point, `(130 − 35) · 10 · 30 / (200 · 100) = 1`, where the
/// ground's 63 gave none. Made to fail on purpose with the tile read back.
#[test]
fn the_height_bonus_reads_each_side_s_stored_height() {
    let (mut sim, land) = at_war();
    let at = Pos::new(0x1000, 0x1000);
    let b = sim.add_building(1, at, 0);
    let stored = sim.world.object_z(at.tile()) + 37;
    sim.buildings[b].z = stored;
    let u = put(&mut sim, 0, land, Pos::new(0x1400, 0x1000));
    assert_eq!(
        sim.attacker_side(Obj::Building(b)).z,
        stored,
        "the attacker"
    );
    assert_eq!(
        sim.target_side(Obj::Building(b), Obj::Unit(u)).z,
        stored,
        "the target"
    );
    sim.units[u].z_held = Some(stored + 5);
    assert_eq!(sim.attacker_side(Obj::Unit(u)).z, stored + 5, "a held unit");
    assert_eq!(
        sim.target_side(Obj::Unit(u), Obj::Building(b)).z,
        stored + 5,
        "a held unit, struck"
    );
}

#[test]
fn a_fire_ship_or_a_submarine_takes_only_a_ship() {
    let (mut sim, land) = at_war();
    let sea_type = |sim: &mut Sim, flags: u32| {
        let mut t = sim.tables.unit_types[land].clone();
        t.combat.domain = Domain::Sea;
        t.cols.unit_flags = flags;
        sim.add_unit_type(t)
    };
    let fire_ship = sea_type(&mut sim, 0x2000);
    let submarine = sea_type(&mut sim, 0x10_0000);
    let frigate = sea_type(&mut sim, 0);
    let at = |x| Pos::new(0x1000 + x, 0x1000);
    let askers = [
        put(&mut sim, 1, fire_ship, at(0)),
        put(&mut sim, 1, submarine, at(0x20)),
        put(&mut sim, 1, frigate, at(0x40)),
    ];
    let citizen = Obj::Unit(put(&mut sim, 0, land, at(0x100)));
    let ship = Obj::Unit(put(&mut sim, 0, frigate, at(0x120)));
    let dock = sim.add_building(0, at(0x140), 1);
    sim.buildings[dock].hits = 100;
    sim.buildings[dock].health = 100;
    sim.buildings[dock].combat = Some(Profile {
        domain: Domain::Sea,
        ..Profile::default()
    });
    let dock = Obj::Building(dock);
    let takes = |sim: &Sim, a: usize| {
        [citizen, dock, ship].map(|t| sim.valid_target_const(Obj::Unit(a), t))
    };
    assert_eq!(
        takes(&sim, askers[0]),
        [false, false, true],
        "the fire ship"
    );
    assert_eq!(
        takes(&sim, askers[1]),
        [false, false, true],
        "the submarine"
    );
    assert_eq!(takes(&sim, askers[2]), [true, true, true], "the frigate");
}

/// **A submarine is no land asker's target** (item 4976,
/// `valid_target_const@006472c0`'s `647450`–`647488`, `docs/RECGAME.md`
/// §18.3): a sea unit whose type carries `0x100000` is refused to an asker
/// whose own type's domain is land, a building as a unit; a sea asker takes
/// it, and a land asker still takes a ship without the flag. Row 86's
/// Stockade `1/2044` passes over the Submarine `2/144` on run1958's 4964.
#[test]
fn a_submarine_is_no_land_asker_s_target() {
    let (mut sim, land) = at_war();
    let sea_type = |sim: &mut Sim, flags: u32| {
        let mut t = sim.tables.unit_types[land].clone();
        t.combat.domain = Domain::Sea;
        t.cols.unit_flags = flags;
        sim.add_unit_type(t)
    };
    let submarine = sea_type(&mut sim, 0x10_0000);
    let frigate = sea_type(&mut sim, 0);
    let at = |x| Pos::new(0x1000 + x, 0x1000);
    let stockade = sim.add_building(1, at(0), 1);
    sim.buildings[stockade].combat = Some(Profile {
        domain: Domain::Land,
        attack: 10,
        ..Profile::default()
    });
    let askers = [
        Obj::Building(stockade),
        Obj::Unit(put(&mut sim, 1, land, at(0x20))),
        Obj::Unit(put(&mut sim, 1, frigate, at(0x40))),
    ];
    let sub = Obj::Unit(put(&mut sim, 0, submarine, at(0x100)));
    let ship = Obj::Unit(put(&mut sim, 0, frigate, at(0x120)));
    let takes = |sim: &Sim, a: Obj| [sub, ship].map(|t| sim.valid_target_const(a, t));
    assert_eq!(takes(&sim, askers[0]), [false, true], "the stockade");
    assert_eq!(takes(&sim, askers[1]), [false, true], "the citizen");
    assert_eq!(takes(&sim, askers[2]), [true, true], "the frigate");
}

/// **A target on a forest tile is no melee asker's** (item 5214,
/// `valid_target_const@006472c0`'s `6473f0`–`647441`, `docs/RECGAME.md`
/// §94): an asker whose `max_range` (vslot `+0x130`) is 0 is refused a
/// target whose point's TData byte has both `0x30` bits, a forest; a
/// ranged asker still takes it, and a melee asker still takes a target on
/// open ground. Row 43's Solduri `4/73` passes over its captain's Iroquois
/// Scout `1/16` in a forest on the tick that makes 3393 (run2414).
#[test]
fn a_target_on_a_forest_tile_is_no_melee_asker_s() {
    let (mut sim, ranged) = at_war();
    let mut melee = sim.tables.unit_types[ranged].clone();
    melee.combat.max_range = 0;
    let melee = sim.add_unit_type(melee);
    let at = |x| Pos::new(0x1000 + x, 0x1000);
    let askers = [
        Obj::Unit(put(&mut sim, 1, melee, at(0))),
        Obj::Unit(put(&mut sim, 1, ranged, at(0x20))),
    ];
    let wood = Obj::Unit(put(&mut sim, 0, ranged, at(0x200)));
    let open = Obj::Unit(put(&mut sim, 0, ranged, at(0x400)));
    sim.world.set_tile_field(
        at(0x200).tile(),
        crate::world::tile::SURFACE,
        crate::world::tile::SURFACE_FOREST,
    );
    assert_ne!(
        at(0x200).tile(),
        at(0x400).tile(),
        "the fixture's two tiles"
    );
    let takes = |sim: &Sim, a: Obj| [wood, open].map(|t| sim.valid_target_const(a, t));
    assert_eq!(takes(&sim, askers[0]), [false, true], "the melee asker");
    assert_eq!(takes(&sim, askers[1]), [true, true], "the ranged asker");
}

/// **A standing building is a target whatever its hit points** (item 4833,
/// `docs/COMBAT.md` §94): `valid_target_const@006472c0` reads the slot's
/// `flags & 1` and none. Row 93's Howitzer `2/78` fires on at who=1's site
/// `1/2061` at `construct_hits` 86, `damage` 189, on run1799's 8432. A
/// closed slot is still refused.
#[test]
fn a_standing_building_past_its_hit_points_is_still_a_target() {
    let (mut sim, land) = at_war();
    let me = put(&mut sim, 1, land, Pos::new(0x1000, 0x1000));
    let site = sim.add_building(0, Pos::new(0x1100, 0x1000), 1);
    sim.buildings[site].hits = 86;
    sim.buildings[site].damage = 189;
    sim.buildings[site].health = 86 - 189;
    sim.buildings[site].combat = Some(Profile::default());
    assert!(sim.buildings[site].alive, "the fixture's site stands");
    assert!(
        sim.valid_target_const(Obj::Unit(me), Obj::Building(site)),
        "a site past its hit points is a target"
    );
    sim.buildings[site].alive = false;
    assert!(
        !sim.valid_target_const(Obj::Unit(me), Obj::Building(site)),
        "a closed slot is not"
    );
}

/// **A unit killed on the map takes what it carries with it** (item
/// 3862, `docs/GOLDEN.md` §153.6): `Object::close@00647160`'s contents
/// arm is `kill_contents` for every `Unit` (vslot `+0x18` answers 1),
/// and each rider dies by `Object::die(p, 0, −1, 0)` — no death draw.
/// run1483: the Freighter `1/54` sinks and the Elite Special Forces
/// `1/0` aboard is gone from theirs' closing block; ours kept it alive
/// aboard a dead boat, and its slot, until item 3862.
///
/// Made to fail by dropping [`Sim::kill_contents`] from the kill arm:
/// the rider lives on, inside a boat that is gone.
#[test]
fn a_unit_killed_on_the_map_takes_its_rider_with_it() {
    let (mut sim, ty) = at_war();
    let boat = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let rider = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    sim.units[rider].on_map = false;
    sim.units[rider].inside_unit = Some(boat);
    let rng = sim.rng;
    sim.units[boat].health = 1;
    let taken = sim.take_damage_typed(
        Obj::Unit(boat),
        Sixteenths { whole: 5, frac: 0 },
        Obj::Unit(foe),
        10,
        1,
        false,
        None,
    );
    assert!(matches!(taken, Taken::Died { .. }), "the boat sinks");
    assert!(!sim.units[rider].alive(), "its rider goes with it");
    assert_eq!(sim.units[rider].inside_unit, None);
    assert_eq!(sim.units[rider].hold_frames, Sim::CLOSE_HOLD);
    assert!(sim.units[foe].alive());
    // The boat's own death draws (it is on the map); the rider's,
    // `dtype` 0 and off the map, draws nothing past it.
    let mut once = rng;
    let _ = once.roll();
    assert_eq!(sim.rng, once, "one death draw, the boat's");
}

/// **Only a live killer plunders** (item 4671, `docs/AI.md` §259.1):
/// `Object::take_damage@00652020`'s kill arm asks the killer's vslot `+0x8`
/// (`ObjectData +0x8 & 1`) before the splash and ally tests, and a closed
/// killer skips `Unit::plunder` whole. run1835's 3715: who=1's Fire Raft
/// `1/66`, closed by its own ram, sinks who=2's barge carrying The Despot
/// `2/19`, and theirs' who=1 takes no `GENERAL_PLUNDER`.
///
/// Made to fail by dropping the `slot_live` test from the kill arm: the
/// dead killer's player takes 100 wealth.
#[test]
fn a_closed_killer_plunders_nothing() {
    let (mut sim, foot) = at_war();
    let hero = sim.add_unit_type(crate::UnitType {
        hits: 100,
        type_index: 0x160,
        combat: Profile {
            uber_size: 1,
            ..Profile::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: crate::ai::ai_load::uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..crate::UnitType::default()
    });
    sim.economy.holdings[1].available = [true, true, true, true, true, false];
    sim.economy.ledgers[1].bucket = [500, 500, 500, 0, 44, 0];
    let first = put(&mut sim, 0, hero, Pos::new(0x1000, 0x1000));
    let second = put(&mut sim, 0, hero, Pos::new(0x1400, 0x1000));
    let killer = put(&mut sim, 1, foot, Pos::new(0x1100, 0x1000));
    sim.units[killer].health = 0;
    sim.units[first].health = 1;
    let taken = sim.take_damage_typed(
        Obj::Unit(first),
        Sixteenths { whole: 5, frac: 0 },
        Obj::Unit(killer),
        10,
        0,
        false,
        None,
    );
    assert!(matches!(taken, Taken::Died { .. }), "the hero falls");
    assert_eq!(
        sim.economy.ledgers[1].bucket,
        [500, 500, 500, 0, 44, 0],
        "a closed killer's player takes nothing"
    );
    sim.units[killer].health = 100;
    sim.units[second].health = 1;
    let taken = sim.take_damage_typed(
        Obj::Unit(second),
        Sixteenths { whole: 5, frac: 0 },
        Obj::Unit(killer),
        10,
        0,
        false,
        None,
    );
    assert!(matches!(taken, Taken::Died { .. }), "the second falls");
    assert_eq!(
        sim.economy.ledgers[1].bucket,
        [500, 500, 600, 0, 44, 0],
        "a live killer's takes GENERAL_PLUNDER 100 in wealth"
    );
}

/// **A building's kill plunders too** (item 4889, `docs/RECGAME.md` §7.1):
/// `do_damage@0064a480:931`–`:939` calls `Build::plunder` on a raze whose
/// attacker type's `domain` (`ObjectTypeData +0x218`) is not air, which is
/// not splash and not an ally's, and never asks whether the attacker is a
/// unit. The 2017 sample's 19733: leader 0's building `0/70` razes the
/// person's Farm `3/236` (plunder 20 food) and theirs' leader 0 takes the
/// 20 in `bucket[0]`, 277 → 297.
///
/// Made to fail by restoring the `Obj::Unit` test on the attacker: the
/// building's raze pays nothing.
#[test]
fn a_building_s_raze_plunders_the_razed_building() {
    let raze = |splash: bool| {
        let (mut sim, _) = at_war();
        sim.economy.holdings[0].available = [true; 6];
        let tower = sim.add_building(0, Pos::new(0x1000, 0x1000), 0);
        sim.buildings[tower].started = true;
        sim.buildings[tower].active = true;
        sim.buildings[tower].health = 1000;
        sim.buildings[tower].combat = Some(Profile {
            attack: 15,
            max_range: 4,
            x_size: 2,
            y_size: 2,
            ..Profile::default()
        });
        let farm_ty = sim.add_build_type(crate::cities::build::BuildType {
            ident: crate::cities::build::Ident::Farm,
            x_size: 2,
            y_size: 2,
            plunder_value: 20,
            plunder_good: Some(0),
            ..crate::cities::build::BuildType::default()
        });
        let farm = sim.add_building(1, Pos::new(0x1400, 0x1000), 0);
        sim.buildings[farm].ty = Some(farm_ty);
        sim.buildings[farm].started = true;
        sim.buildings[farm].active = true;
        sim.buildings[farm].activated = true;
        // At its last point: any blow, a sixteenth, razes it.
        sim.buildings[farm].health = 0;
        sim.buildings[farm].combat = Some(Profile {
            x_size: 2,
            y_size: 2,
            ..Profile::default()
        });
        let before = sim.economy.ledgers[0].bucket[0];
        let taken = sim.do_damage(
            Obj::Building(tower),
            Obj::Building(farm),
            crate::movement::Angle(0),
            true,
            0x100,
            splash,
            false,
            10,
        );
        assert!(
            matches!(taken, Some(Taken::Died { .. })),
            "the Farm falls: {taken:?}, health {}",
            sim.buildings[farm].health
        );
        sim.economy.ledgers[0].bucket[0] - before
    };
    assert_eq!(raze(false), 20, "PLUNDER 100 % of the Farm's 20 food");
    assert_eq!(raze(true), 0, "a splash raze plunders nothing");
}

/// **A rider closed aboard its sunk boat leaves an empty block where it
/// boarded** (item 4485, `docs/COLLISION.md` §3.2): the rider's
/// `Object::close@00647160` takes the off-map arm, whose
/// `remove_from_inside` paints its disc at its retained point (allocating
/// the null block there) and whose `remove_from_world` clears it. run1742's
/// 3809: world cell (33, 47) holds an empty block for the Citizen `1/11`.
///
/// Made to fail by dropping [`Sim::close_inside_disc`] from
/// `kill_contents`: the cell stays without a block.
#[test]
fn a_rider_closed_aboard_its_sunk_boat_leaves_an_empty_block_where_it_boarded() {
    let (mut sim, ty) = at_war();
    let walker = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            uber_size: 1,
            block_radius: 48,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let boat = put(&mut sim, 0, ty, Pos::new(0x2000, 0x2000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x2100, 0x2000));
    // Boarded at (0x1000, 0x1000), unit cell (85, 85), world cell (5, 5):
    // off the map from its birth, so nothing has painted there.
    let mut u = crate::Unit::new(0, 2, Pos::new(0x1000, 0x1000), 100);
    u.ty = Some(walker);
    u.kind = sim.tables.unit_types[walker].kind;
    u.on_map = false;
    u.inside_unit = Some(boat);
    let rider = sim.add_unit(u);
    assert_eq!(sim.coll_size(rider), 1);
    let at = crate::movement::collide::ucell(sim.units[rider].movement.body.pos);
    let cell = (at.x >> 4, at.y >> 4);
    assert!(
        !sim.movement.coll.block_present(cell.0, cell.1),
        "no block before"
    );
    sim.units[boat].health = 1;
    let taken = sim.take_damage_typed(
        Obj::Unit(boat),
        Sixteenths { whole: 5, frac: 0 },
        Obj::Unit(foe),
        10,
        1,
        false,
        None,
    );
    assert!(matches!(taken, Taken::Died { .. }), "the boat sinks");
    assert!(!sim.units[rider].alive(), "its rider goes with it");
    assert!(
        sim.movement.coll.block_present(cell.0, cell.1),
        "the boarding cell's block is allocated"
    );
    for dx in -1..=1 {
        for dy in -1..=1 {
            assert!(
                !sim.movement.coll.get(at.x + dx, at.y + dy),
                "({}, {}) clear",
                at.x + dx,
                at.y + dy
            );
        }
    }
}

/// **A guided round re-plans to its unit target's first figure's height**
/// (item 4537, `docs/CHECKSUM.md` §18.1): `Ammo::inc_time@0067d380`'s
/// spline arm reads `guys[0] +0x14` for a unit target (vslot `+0x1c`
/// answers 0), which for a ground figure is the ground under its point,
/// `TerrainOut::find_data_z`, and not the tile's object height
/// `Ammo::init`'s `ez` takes. On a slope the two differ, and the re-plan on
/// `cur_time` 4 lays the end point's `z` and `ez` at the figure's.
#[test]
fn a_guided_round_re_plans_to_its_unit_target_s_figure_height() {
    let (mut sim, ty) = at_war();
    // A slope rising 30 a corner eastward: a point inside a tile stands
    // above or below the tile's own height.
    let stride = sim.world.corner_stride();
    let rows = sim.world.height() * crate::world::TILES_PER_CELL + 1;
    let grid: Vec<i64> = (0..rows)
        .flat_map(|_| (0..stride).map(|x| i64::from(x) * 30_000_000))
        .collect();
    assert!(sim.world.set_corner_grid(grid));
    let shooter = put(&mut sim, 0, ty, Pos::new(0x2000, 0x2000));
    let target = put(&mut sim, 1, ty, Pos::new(0x2000 + 2100 + 150, 0x2000));
    let at = sim.units[target].movement.body.pos;
    let figure = sim.world.data_z(at.x, at.y).0;
    let object = sim.world.object_z(at.tile());
    assert_ne!(figure, object, "the slope parts the two heights");
    let speed = crate::num::single::Single::from_i32(200 * combat::UNIT_MOVE_SPEED);
    let s = crate::num::single::Single::from_i32;
    let from = [s(0x2000), s(0x2000), s(100)];
    let path = combat::Spline::from_dir(
        from,
        [s(0x2000 + 400), s(0x2000), s(400)],
        [s(at.x), s(at.y), s(object)],
        speed,
    );
    assert!(path.len() > 6, "a long enough flight: {}", path.len());
    let mut p = round(&sim, shooter, Some(Obj::Unit(target)), at, 0);
    p.graphic.guided = true;
    p.spline = Some(path);
    p.ez = object;
    p.cur_time = 4;
    p.total_time = i32::try_from(path.len()).unwrap();
    sim.combat.projectiles.push(p);
    assert!(!sim.guided_closes(0), "too far to close");
    let q = sim.combat.projectiles[0];
    assert_eq!(q.cur_time, 0, "re-planned");
    assert_eq!(q.ez, figure, "ez is the figure's height");
    let next = q.spline.expect("the new spline");
    let end = next.point(next.len() - 1);
    assert_eq!(end[2].to_i32(), figure, "the end point's z");
}

/// **A guided round chases a target off the map** (item 5059,
/// `docs/RECGAME.md` §26.4): `Ammo::inc_time@0067d380`'s spline arm asks
/// the target slot's `flags & 1` alone (`67d41e`), and never
/// `is_on_map`, so a plane landed in its base still draws the round's
/// re-plan on `cur_time` 4, to its point. Row 94's round on the Strategic
/// Bomber `1/94` on 4500 (run2043).
#[test]
fn a_guided_round_re_plans_on_a_target_off_the_map() {
    let (mut sim, ty) = at_war();
    let shooter = put(&mut sim, 0, ty, Pos::new(0x2000, 0x2000));
    let target = put(&mut sim, 1, ty, Pos::new(0x2000 + 2100 + 150, 0x2000));
    let at = sim.units[target].movement.body.pos;
    let speed = crate::num::single::Single::from_i32(200 * combat::UNIT_MOVE_SPEED);
    let s = crate::num::single::Single::from_i32;
    let path = combat::Spline::from_dir(
        [s(0x2000), s(0x2000), s(100)],
        [s(0x2000 + 400), s(0x2000), s(400)],
        [s(at.x + 300), s(at.y), s(0)],
        speed,
    );
    assert!(path.len() > 6, "a long enough flight: {}", path.len());
    let mut p = round(&sim, shooter, Some(Obj::Unit(target)), at, 0);
    p.graphic.guided = true;
    p.spline = Some(path);
    p.cur_time = 4;
    p.total_time = i32::try_from(path.len()).unwrap();
    sim.combat.projectiles.push(p);
    sim.units[target].on_map = false;
    assert!(sim.units[target].alive(), "live on its slot");
    assert!(!sim.guided_closes(0), "too far to close");
    let q = sim.combat.projectiles[0];
    assert_eq!(q.cur_time, 0, "re-planned on a target off the map");
    assert_eq!(q.landing, at, "to the target's point");
}

/// **A hit is answered by the victim's captain, never by the figure that
/// took it.** `Unit::target_opportunity@005fffc0`'s opening `while`
/// breaks on `is_captain` and otherwise re-enters on
/// `objects[who][this->o_up]`, so every test past it — and the
/// `add_attack_order` at its foot — runs on the head of the squad. The
/// golden record measures it (`docs/COMBAT.md` §18.2): `1/6` strikes
/// `0/7` on frame 616 and it is `0/6` that carries the ATTACKORDER at
/// that frame's end, with `0/7` a frame behind.
///
/// Made to fail on purpose: answering on the victim gives
/// `(None, Some(foe))`, which is what this crate did until item 391 and
/// what put the retaliation a frame early on the golden record's 617.
#[test]
fn the_hit_is_answered_by_the_victim_s_captain() {
    let (mut sim, ty) = at_war();
    let cap = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let sub = put(&mut sim, 0, ty, Pos::new(0x1030, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    sim.units[sub].captain = false;
    sim.units[sub].o_up = Some(cap);
    sim.units[cap].o_down = Some(sub);
    sim.do_damage(
        Obj::Unit(foe),
        Obj::Unit(sub),
        crate::movement::Angle(0),
        false,
        1,
        false,
        false,
        10,
    );
    assert_eq!(
        (sim.units[cap].combat.target, sim.units[sub].combat.target),
        (Some(Obj::Unit(foe)), None),
        "the captain retaliates and the figure that was hit does not"
    );
}

/// **A figure of a squad falls at its share of the squad's hit
/// points, not at the whole of them** — `Object::take_damage`'s step
/// 8 (`docs/COMBAT.md` §7.2, §7.3, §41.4).
///
/// `update_hits` writes one number, the squad's, onto every figure;
/// the divide is on the way in. So a squad of three with `HITS` 120
/// is three figures of 40, and the dump's `myhits` is 120 on each of
/// them with `damage` counting that figure's own share of what has
/// been taken. This crate kept the squad-sized maximum (item 484's
/// row pins it on 245,679 field-frames) and used it as the
/// **threshold** too, so a figure absorbed three figures' worth:
/// run112's hoplite `1/8` reached `damage` 51 still standing where
/// the original's died on block 683 at its fortieth point, and
/// `extra 1/8` was that.
///
/// **Made to fail on purpose** by passing `u.health` again, which is
/// what stood here: the figure survives the third hit and the
/// assertion below reddens on `alive`.
///
/// `combat::share`'s captain remainder is the second half and is not
/// reachable from here — it needs the squad down to one figure — so
/// the arithmetic is tested directly in `combat`'s own tests and the
/// call site is what this pins.
#[test]
fn a_figure_falls_at_its_share_of_the_squad_s_hits() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 120,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 3,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    sim.units[me].squad_size = 3;
    sim.units[me].combat.captain = i32::from(sim.units[me].index);
    // Three fifteen-point hits: 15, 30, 45 against a share of 40.
    let hit = combat::Sixteenths { whole: 15, frac: 0 };
    for expected in [false, false, true] {
        let died = matches!(
            sim.take_damage(Obj::Unit(me), hit, Obj::Unit(foe), 10),
            Taken::Died { .. }
        );
        assert_eq!(died, expected, "share is 120 / 3 = 40");
    }
    assert!(!sim.units[me].alive(), "a dead figure is not alive");
    // And the squad-sized maximum is untouched, because item 484's
    // row compares it against the dump's `myhits`.
    assert_eq!(sim.units[me].max_health, 120);
}

/// **A struck unit that survives raises `0x10` on its captain** (item
/// 3983, `Object::take_damage@00652020:345`–`350`, `docs/AI.md` §415):
/// the member is struck, the captain takes the bit; a blow that kills
/// the figure does not reach the write.
#[test]
fn a_survived_blow_raises_the_captain_s_cant_reach() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 120,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 3,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let cap = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let mem = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let c = i32::from(sim.units[cap].index);
    for u in [cap, mem] {
        sim.units[u].combat.captain = c;
    }
    let hit = combat::Sixteenths { whole: 15, frac: 0 };
    sim.take_damage(Obj::Unit(mem), hit, Obj::Unit(foe), 10);
    assert!(sim.units[cap].cant_reach, "the captain takes it");
    assert!(!sim.units[mem].cant_reach, "the struck member does not");
    sim.units[cap].cant_reach = false;
    let kill = combat::Sixteenths { whole: 40, frac: 0 };
    sim.take_damage(Obj::Unit(mem), kill, Obj::Unit(foe), 11);
    assert!(!sim.units[cap].cant_reach, "a kill is past the write");
}

/// **The remainder share is the last figure's** (item 3618,
/// `docs/AI.md` §326.2): `Object::take_damage` gives a squad figure
/// `hits − (uber − 1) · hits / uber` only when it is a captain whose
/// live `curr_uber_size(this, 1)` is 1. A captain with two live
/// members takes `110 / 3 = 36` and falls at its thirty-sixth point;
/// standing alone it takes `110 − 73 = 37`. This crate read the stored
/// `squad_size`, 1 here, and gave the captain 37 either way.
#[test]
fn a_captain_takes_the_remainder_share_only_alone() {
    let falls_at_36 = |members: bool| {
        let (mut sim, _) = at_war();
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 110,
            combat: Profile {
                attack: 15,
                max_range: 4,
                uber_size: 3,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
        let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
        let c = i32::from(sim.units[me].index);
        sim.units[me].combat.captain = c;
        if members {
            let a = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1030));
            let b = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1060));
            sim.units[me].o_down = Some(a);
            sim.units[a].o_up = Some(me);
            sim.units[a].o_down = Some(b);
            sim.units[b].o_up = Some(a);
            sim.units[a].combat.captain = c;
            sim.units[b].combat.captain = c;
        }
        let hit = combat::Sixteenths { whole: 36, frac: 0 };
        matches!(
            sim.take_damage(Obj::Unit(me), hit, Obj::Unit(foe), 10),
            Taken::Died { .. }
        )
    };
    assert!(falls_at_36(true), "a whole squad's captain: share 36");
    assert!(!falls_at_36(false), "the last figure standing: share 37");
}

/// **A unit struck while moving in contact takes the blow doubled**
/// (item 3567, `docs/AI.md` §309): `Unit::target_opportunity`'s move
/// arm (`600175`..`6002c8`) raises `unit_masks & 0x10` on a victim
/// whose front order is a move and whose attacker stands inside the
/// two types' `big_radius` summed, `Object::do_damage` doubles the
/// blow under it (`0064a5dd`), `UnitData::get_speed` halves the land
/// unit's speed (`0060878c`), and the end of `Unit::work` clears it.
/// The Roman pair's 4068: the Citizen `0/13`, walking to its gather,
/// took the Light Horse `1/42`'s 7 as 14. Each arm of the predicate is
/// asked by a victim that refuses it: standing, out of reach, and
/// attacking a target near enough.
#[test]
fn a_unit_struck_while_moving_in_contact_takes_the_blow_doubled() {
    let blow = |moving: bool, gap: i32, attacking: bool| {
        let (mut sim, _) = at_war();
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            moves: 40,
            combat: Profile {
                attack: 70,
                max_range: 0,
                uber_size: 1,
                big_radius: 60,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
        let foe = put(&mut sim, 1, ty, Pos::new(0x4000 + gap, 0x4000));
        if attacking {
            // The target is the order's: `target_opportunity` reads
            // `update_action`'s `+8`/`+0xc` (item 4797).
            let id = sim.attack_target_id(Obj::Unit(foe));
            sim.units[me].orders.push_front(crate::orders::Order {
                flags: 0x10,
                body: crate::orders::Body::Attack(crate::orders::AttackOrder {
                    target: Some(id),
                    mandatory: false,
                    defensive: false,
                    def: None,
                    in_range: true,
                    ever_in_range: true,
                    new_ord: false,
                    cleared_uid: None,
                }),
            });
            sim.units[me].combat.target = Some(Obj::Unit(foe));
        }
        if moving && attacking {
            // The chase's transit move in front of the attack, as
            // `1/42`'s own queue stood on 4066.
            sim.add_move_order(
                me,
                Pos::new(0x4000, 0x5000),
                crate::orders::MoveKind::MoveTo,
                crate::orders::QueuePos::First,
                false,
            );
        } else if moving {
            sim.order_move(me, Pos::new(0x4000, 0x5000));
        }
        let taken = sim.do_damage(
            Obj::Unit(foe),
            Obj::Unit(me),
            crate::movement::Angle(0),
            false,
            0x100,
            false,
            false,
            10,
        );
        let Some(Taken::Alive { lost }) = taken else {
            panic!("the blow killed or missed: {taken:?}");
        };
        (lost, sim, me)
    };
    // Standing: no move, no mark — the blow as `get_damage` prices it.
    let base = blow(false, 100, false).0;
    // Moving, 100 apart against a reach of 60 + 60: doubled.
    let (lost, mut sim, me) = blow(true, 100, false);
    assert_eq!(lost, 2 * base, "the blow doubled");
    assert!(
        sim.units[me].contact,
        "the bit stands for the unit's next work"
    );
    sim.units[me].movement.speed = 40;
    let halved = sim.get_speed(me, 0);
    sim.units[me].contact = false;
    assert_eq!(
        halved,
        sim.get_speed(me, 0) / 2,
        "a land unit's speed halves"
    );
    sim.units[me].contact = true;
    sim.work(me, 11);
    assert!(!sim.units[me].contact, "Unit::work's last line clears it");
    // Out of reach: 121 against the 120 summed.
    assert_eq!(blow(true, 121, false).0, base, "outside the summed radii");
    assert_eq!(blow(true, 120, false).0, 2 * base, "the sum is inclusive");
    // Attacking a target inside twice the sum: the arm refuses.
    assert_eq!(blow(true, 100, true).0, base, "its own target is near");
}

/// **A hero or a supply unit flees on a shorter ring** (item 4005,
/// `docs/COMBAT.md` §34.2, `Unit::target_opportunity@005fffc0`,
/// `6006e2`–`600785`): `0x180` from a unit attacker with a range
/// (vslot `+0x130`, `max_range`), `0x300` from a melee one, and the
/// `0x600` of anything else; a hero in an Ambush or on a Forced March
/// (`unit_masks & 0xa000`) does not flee. Chapter 129's Senator `0/6`,
/// struck by a Hoplite on 946, flees 751 units on 947 to
/// `(6792, 28632)`, the `0x300` ring.
#[test]
fn a_hero_or_supply_unit_flees_on_the_attacker_s_ring() {
    let (mut sim, archer) = at_war();
    let melee = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 0,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let mk = |sim: &mut Sim, flags2: u32| {
        let mut t = crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 0,
                uber_size: 1,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        };
        t.cols.unit_flags2 = flags2;
        sim.add_unit_type(t)
    };
    let hero = mk(&mut sim, crate::ai::ai_load::uflags2::FLAG2_GENERAL);
    let supply = mk(&mut sim, crate::ai::ai_load::uflags2::SUPPLY_OR_HERO);
    let plain = mk(&mut sim, 0);
    let flight = |sim: &mut Sim, ty: usize, foe_ty: usize, y: i32, ambush: bool| {
        let me = put(sim, 0, ty, Pos::new(0x4000, y));
        sim.units[me].ambushing = ambush.then_some(i64::MAX);
        let foe = put(sim, 1, foe_ty, Pos::new(0x4300, y));
        sim.do_damage(
            Obj::Unit(foe),
            Obj::Unit(me),
            crate::movement::Angle(0),
            false,
            1,
            false,
            false,
            10,
        );
        match sim.units[me].orders.front().map(|o| &o.body) {
            Some(crate::orders::Body::Move(m)) => {
                assert_eq!(m.kind, crate::orders::MoveKind::FleeTo);
                Some(0x4000 - m.dest.x)
            }
            _ => None,
        }
    };
    let near = |d: Option<i32>, ring: i32| d.is_some_and(|d| (d - ring).abs() <= 0x60);
    let d = flight(&mut sim, hero, melee, 0x2000, false);
    assert!(near(d, 0x300), "a hero struck by a melee unit: {d:?}");
    let d = flight(&mut sim, hero, archer, 0x3000, false);
    assert!(near(d, 0x180), "a hero struck by a unit that shoots: {d:?}");
    let d = flight(&mut sim, supply, melee, 0x4000, false);
    assert!(
        near(d, 0x300),
        "a supply unit struck by a melee unit: {d:?}"
    );
    let d = flight(&mut sim, plain, melee, 0x5000, false);
    assert!(near(d, 0x600), "anything else flees on 0x600: {d:?}");
    let d = flight(&mut sim, hero, melee, 0x6000, true);
    assert_eq!(d, None, "a hero in an Ambush does not flee");
}

/// **A hit civilian runs away from whoever hit it** —
/// `Unit::target_opportunity`'s flee arm, `docs/COMBAT.md` §34. The
/// sweep's base bearing is `find_angle(me − attacker)` and its ring
/// is `0x600`, so the spot is on the far side of the victim from the
/// attacker, and the order goes in at `QUEUE_FIRST` as a `FLEE_TO`.
///
/// **Made to fail on purpose**, both ways that matter. With the arm
/// removed the citizen **retaliates** — the `obj_masks & CIVILIAN`
/// return that used to stand in its place is gone with it, so the
/// failure is an `AttackOrder` rather than nothing, which is the
/// shape run100's `0/5` had until item 464. And with the bearing
/// taken from the attacker's side (`attacker − me`) the spot lands
/// *past* the attacker at `(17928, 16392)`, which the `x` assertion
/// below refuses. `QUEUE_FIRST` is the listing's (`60084a` pushes
/// `FLEE_TO` and `600856` calls `add_move_order`), not a diff's.
///
/// run100's own measurement is Great Lakes 10233: the human's citizen
/// `0/5` at `(2232, 31224)` is struck by `1/27` at `(4584, 29784)`
/// and the dump's block 10234 carries `FLEETOORDER x 792 y 31800` —
/// 1,551 units away, on the `0x600` ring, and this crate now lands on
/// that pair exactly.
#[test]
fn a_hit_citizen_flees_away_from_whoever_hit_it() {
    let (mut sim, soldier) = at_war();
    let citizen = sim.add_unit_type(crate::UnitType {
        hits: 40,
        // The gate's own pair: `obj_masks & CIVILIAN` with no range,
        // and an `attack` column that is **not** zero — a citizen's
        // is 40, which is why the attack half of the disjunction is
        // not what carries this.
        combat: Profile {
            attack: 40,
            max_range: 0,
            uber_size: 1,
            obj_masks: mask::CIVILIAN,
            ..Profile::default()
        },
        worker: crate::orders::Worker::Citizen,
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, citizen, Pos::new(0x4000, 0x4000));
    let foe = put(&mut sim, 1, soldier, Pos::new(0x4600, 0x4000));
    sim.do_damage(
        Obj::Unit(foe),
        Obj::Unit(me),
        crate::movement::Angle(0),
        false,
        1,
        false,
        false,
        10,
    );
    let front = sim.units[me].orders.front().cloned().expect("an order");
    let crate::orders::Body::Move(m) = front.body else {
        panic!("the hit citizen did not flee: {front:?}");
    };
    assert_eq!(m.kind, crate::orders::MoveKind::FleeTo);
    assert!(
        m.dest.x < 0x4000,
        "the flight is away from the attacker, not past it: {:?}",
        m.dest
    );
    assert_eq!(
        sim.units[me].combat.target, None,
        "a fleeing civilian takes no target"
    );
    // And it does not answer a second hit while it runs —
    // `UnitData::is_fleeing@0046efa0`, the test at `6002cf`.
    let before = sim.units[me].orders.len();
    sim.do_damage(
        Obj::Unit(foe),
        Obj::Unit(me),
        crate::movement::Angle(0),
        false,
        1,
        false,
        false,
        10,
    );
    assert_eq!(
        sim.units[me].orders.len(),
        before,
        "a unit already fleeing answers the hit again"
    );
}

/// **A packed packer flees; an unpacked one does not** (item 4860,
/// `docs/RECGAME.md` §14.4, `docs/COMBAT.md` §34): the flee arm's third
/// conjunct is `(type->unit_flags & 4) == 0 || (!is_packing() &&
/// (unit_masks & 0x80000))` (`60072c`..`600745`), and its latch `local_8`
/// (`600110`..`600130`: the type packs, `get_packer_stance()` is
/// `PACKER_NEVER`, the unit packed or packing) stands in for `attack == 0`.
/// Row 88's fishing boat `1/63` (TI 317, packed, orderless after its
/// unpack is refused) is hit on 5769 and takes a `FLEE_TO` in theirs.
///
/// Made to fail on the base, which refused every packer: the packed
/// boat took no order.
#[test]
fn a_packed_packer_flees_and_an_unpacked_one_does_not() {
    let (mut sim, soldier) = at_war();
    let packer = |sim: &mut Sim, attack: i32| {
        let mut t = crate::UnitType {
            hits: 100,
            combat: Profile {
                attack,
                max_range: 0,
                uber_size: 1,
                packs: true,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        };
        t.cols.role = crate::ai::ai_load::role::ROLE_MILITARY;
        sim.add_unit_type(t)
    };
    let boat = packer(&mut sim, 0);
    let gun = packer(&mut sim, 15);
    let hit = |sim: &mut Sim, ty: usize, y: i32, packed: bool, stance: u8| {
        let me = put(sim, 0, ty, Pos::new(0x4000, y));
        sim.units[me].combat.packed = packed;
        sim.units[me].stance = stance;
        let foe = put(sim, 1, soldier, Pos::new(0x4600, y));
        sim.do_damage(
            Obj::Unit(foe),
            Obj::Unit(me),
            crate::movement::Angle(0),
            false,
            1,
            false,
            false,
            10,
        );
        sim.units[me].orders.front().map(|o| o.body.clone())
    };
    let flees = |b: Option<crate::orders::Body>| matches!(b, Some(crate::orders::Body::Move(m)) if m.kind == crate::orders::MoveKind::FleeTo);
    assert!(
        flees(hit(&mut sim, boat, 0x2000, true, 0)),
        "a packed unarmed packer flees"
    );
    assert!(
        !flees(hit(&mut sim, boat, 0x3000, false, 0)),
        "an unpacked packer does not flee"
    );
    assert!(
        flees(hit(&mut sim, gun, 0x4000, true, 1)),
        "an armed packer at PACKER_NEVER, packed, flees on the latch"
    );
    assert!(
        !flees(hit(&mut sim, gun, 0x5000, true, 0)),
        "an armed packer at PACKER_AUTO does not"
    );
}

/// **A hit group member of a non-combat type neither flees nor
/// retaliates** (item 1403, `docs/GOLDEN.md` §58):
/// `Unit::target_opportunity@005fffc0`'s group arm hands the hit to
/// `Group::target_opportunity@007107d0` and returns, and that
/// function's 15-frame cooldown (`+0x38`) is set. The golden record's
/// Scout `0/7`, walked by `@move`, takes its fourth wound on 912 with
/// no order.
///
/// Made to fail first with the arm removed: the same unit fled.
#[test]
fn a_hit_group_member_of_a_non_combat_type_keeps_its_orders() {
    let (mut sim, soldier) = at_war();
    let scout = sim.add_unit_type(crate::UnitType {
        hits: 40,
        combat: Profile {
            attack: 0,
            max_range: 0,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, scout, Pos::new(0x4000, 0x4000));
    let foe = put(&mut sim, 1, soldier, Pos::new(0x4600, 0x4000));
    sim.orders.pushed.push(crate::groups::group::Pushed {
        who: 0,
        list: vec![me],
        state: crate::groups::group::GroupState {
            pool: Some(2),
            ..crate::groups::group::GroupState::default()
        },
        builds: Vec::new(),
    });
    sim.units[me].group_ptr = Some(2);
    sim.frame = 912;
    sim.target_opportunity(me, Obj::Unit(foe), 912);
    assert!(sim.units[me].orders.is_empty(), "a group member fled");
    assert_eq!(sim.orders.pushed[0].state.opportunity, 912);
    // Without the seat, the same hit is the flee arm's.
    sim.units[me].group_ptr = None;
    sim.target_opportunity(me, Obj::Unit(foe), 913);
    assert_eq!(sim.units[me].orders.len(), 1, "ungrouped, it flees");
}

/// A group of a non-combat Scout (`0/0`, the one that is hit) and an
/// idle combat-role Hoplite (`0/1`), with a near and a far foe of the
/// other side — `Group::target_opportunity`'s three arms
/// (`docs/GOLDEN.md` §61).
fn group_arms_fixture() -> (Sim, usize, usize, usize, usize) {
    let (mut sim, _) = at_war();
    let scout = sim.add_unit_type(crate::UnitType {
        hits: 40,
        combat: Profile {
            attack: 0,
            max_range: 0,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let hoplite = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 0,
            uber_size: 1,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let s = put(&mut sim, 0, scout, Pos::new(0x4000, 0x4000));
    let h = put(&mut sim, 0, hoplite, Pos::new(0x4100, 0x4000));
    let near = put(&mut sim, 1, hoplite, Pos::new(0x4000 + 0xc0 * 5, 0x4000));
    let far = put(&mut sim, 1, hoplite, Pos::new(0x4000 + 0xc0 * 9, 0x4000));
    sim.orders.pushed.push(crate::groups::group::Pushed {
        who: 0,
        list: vec![s, h],
        state: crate::groups::group::GroupState {
            pool: Some(2),
            ..crate::groups::group::GroupState::default()
        },
        builds: Vec::new(),
    });
    sim.units[s].group_ptr = Some(2);
    sim.units[h].group_ptr = Some(2);
    (sim, s, h, near, far)
}

/// **The cooldown refuses a second hit inside fifteen frames**
/// (`Group::target_opportunity@007107d0`, `0xe < frame − +0x38`;
/// run577's group 1 prints `think_frame` 699, 724 and 750 while the
/// Scout is wounded on 700, 705, 725, 732 and 751). Made to fail with
/// the gate dropped: the second hit moved the stamp to 920 and the
/// Hoplite answered it.
#[test]
fn a_group_answers_a_hit_once_in_fifteen_frames() {
    let (mut sim, s, h, _near, far) = group_arms_fixture();
    sim.frame = 912;
    sim.target_opportunity(s, Obj::Unit(far), 912);
    assert_eq!(sim.orders.pushed[0].state.opportunity, 912);
    assert!(!sim.units[h].orders.is_empty(), "the first hit is answered");
    sim.units[h].orders.clear();
    sim.units[h].combat.target = None;
    sim.frame = 926;
    sim.target_opportunity(s, Obj::Unit(far), 926);
    assert_eq!(
        sim.orders.pushed[0].state.opportunity, 912,
        "inside the window"
    );
    assert!(sim.units[h].orders.is_empty(), "the gate refused the hit");
    sim.frame = 927;
    sim.target_opportunity(s, Obj::Unit(far), 927);
    assert_eq!(
        sim.orders.pushed[0].state.opportunity, 927,
        "past the window"
    );
    assert!(!sim.units[h].orders.is_empty());
}

/// **A combat-role captain with no action order runs its own
/// `find_melee_target`** (`710950`..`710989`, `docs/GOLDEN.md` §61):
/// the hit comes from the far foe and the Hoplite takes the **near**
/// one, by the search's ranking, where `Unit::target_opportunity` would
/// have retaliated on the attacker. With an `ATTACK_TO` action in its
/// stack the same Hoplite takes the attacker. No walk reaches the first
/// arm: run577's `0/7` always holds the `ATTACK_TO` of its `@amove`.
#[test]
fn an_idle_group_captain_searches_for_itself_and_a_busy_one_retaliates() {
    let (mut sim, s, h, near, far) = group_arms_fixture();
    sim.frame = 912;
    sim.target_opportunity(s, Obj::Unit(far), 912);
    assert_eq!(
        sim.units[h].combat.target,
        Some(Obj::Unit(near)),
        "idle: its own search"
    );
    let (mut sim, s, h, _near, far) = group_arms_fixture();
    sim.add_move_order(
        h,
        Pos::new(0x4000 + 0xc0 * 20, 0x4000),
        crate::orders::MoveKind::AttackTo,
        crate::orders::QueuePos::New,
        true,
    );
    sim.frame = 912;
    sim.target_opportunity(s, Obj::Unit(far), 912);
    assert_eq!(
        sim.units[h].combat.target,
        Some(Obj::Unit(far)),
        "busy: Unit::target_opportunity"
    );
}

/// **The asker's own squad captain takes `Unit::target_opportunity`
/// whatever its orders** (`71092e`..`710946`, `param_4 == 0`): a Scout
/// that follows the idle Hoplite is hit by the far foe, and the Hoplite
/// — idle, so otherwise the search's arm — retaliates on the attacker.
#[test]
fn the_asker_s_own_captain_retaliates_on_the_attacker() {
    let (mut sim, s, h, _near, far) = group_arms_fixture();
    sim.units[s].captain = false;
    sim.units[s].o_up = Some(h);
    sim.frame = 912;
    sim.target_opportunity(s, Obj::Unit(far), 912);
    assert_eq!(sim.units[h].combat.target, Some(Obj::Unit(far)));
}

/// **`Unit::think`'s step 3 needs the military bit as well as the
/// attack column** — `think@005f6e40:150`'s second arm is
/// `type->attack != 0 && (type->role & 0x10000) != 0`, and until item
/// 464 this crate's target search read only the first half. A
/// citizen's `attack` is 40, so every idle citizen in run100 ran
/// `find_melee_target` and one of them — the human's `0/5` on Great
/// Lakes 10233 — took an `ATTACKORDER` where the original was still
/// standing still.
///
/// [`Sim::think_attack_join_army`] has carried the same pair since
/// item 350 (`docs/ARMY.md` §4.2's own test says so in as many
/// words); this is the other half of the arm it gates.
///
/// **Made to fail on purpose**: with `combat_role` dropped from the
/// gate the citizen below takes the same order the soldier does.
#[test]
fn an_armed_citizen_does_not_take_an_attack_order_on_its_idle_frame() {
    let armed_citizen = |military: bool| {
        let (mut sim, _) = at_war();
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 40,
            combat: Profile {
                attack: 40,
                max_range: 0,
                uber_size: 1,
                obj_masks: mask::CIVILIAN,
                combat_role: military,
                ..Profile::default()
            },
            worker: crate::orders::Worker::Citizen,
            ..crate::UnitType::default()
        });
        let foe_ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 15,
                uber_size: 1,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
        put(&mut sim, 1, foe_ty, Pos::new(0x4060, 0x4000));
        sim.tick();
        sim.units[me].combat.target
    };
    assert_eq!(
        armed_citizen(false),
        None,
        "a type with an attack column and no `role & 0x10000` entered \
             `think_attack`"
    );
    assert!(
        armed_citizen(true).is_some(),
        "the same type with the military bit must still search"
    );
}

/// **A human's packed siege engine never searches**
/// (`Unit::think_attack@005f5a80`'s packed arm, `docs/COMBAT.md` §51):
/// it holds no order until the first auto-attack frame with `idle ≥
/// 7`, and that order is the unpack, `0x28c`, at the head. A
/// computer's packed engine is not `manual`, so it falls through the
/// arm and searches while it waits out its 21; and a human's engine
/// whose packer stance is `PACKER_NEVER` (1) neither casts nor
/// searches. Golden chapter three's word 621 was the first case: this
/// crate put run145's packed catapult into `Unit::fight` on its birth
/// block.
///
/// **Made to fail on purpose**: with the arm's call taken out of
/// `think`, the human's catapult takes the attack order on its first
/// idle frame, which is 587's word.
/// **A computer's raiding ship leaves a building alone** (item 2001,
/// `compare_target`'s `0064e7a5`..`0064e81f`, `docs/AI.md` §203):
/// run810's packet has the Aegis Cruiser `1/113` answer 0 for the
/// finished `0/2000`. A human's ship, a ship not raiding, a SIEGE
/// ship and an unfinished building each weigh something; a SIEGE
/// ship that fires on the move does not.
/// **A Bark weighs ships by their line** (item 2205, `compare_target`'s
/// `0064f04f`..`0064f0fe`, `docs/GOLDEN.md` §80): run839's packet has
/// the Bark `0/7` value the Trireme `1/6` at 168 where this crate had
/// 66,888 — a four-hundredth — and a transport takes forty times. A
/// ship not of the Bark line, and a Bark against a land unit, weigh
/// all three alike.
#[test]
fn a_bark_weighs_a_trireme_at_a_four_hundredth_and_a_transport_at_forty() {
    let weigh = |bark: bool, line: u32, flags: u32, sea: bool| {
        let (mut sim, ty) = at_war();
        let mut at = sim.tables.unit_types[ty].clone();
        at.combat.domain = Domain::Sea;
        at.kind.domain = Domain::Sea;
        if bark {
            at.combat.roles |= crate::combat::role::IS_BARK;
        }
        let at = sim.add_unit_type(at);
        let mut tt = sim.tables.unit_types[ty].clone();
        let d = if sea { Domain::Sea } else { Domain::Land };
        tt.combat.domain = d;
        tt.kind.domain = d;
        tt.combat.roles |= line;
        tt.cols.unit_flags |= flags;
        let tt = sim.add_unit_type(tt);
        let me = put(&mut sim, 0, at, Pos::new(3000, 3000));
        let t = put(&mut sim, 1, tt, Pos::new(3300, 3000));
        sim.compare_target(Obj::Unit(me), Obj::Unit(t), true, false)
    };
    let (trireme, transport) = (crate::combat::role::IS_TRIREME, uflags::FLAG_TRANSPORT);
    let plain = weigh(true, 0, 0, true);
    assert!(
        weigh(true, trireme, 0, true) < plain / 50,
        "a Trireme to a Bark"
    );
    assert!(
        weigh(true, 0, transport, true) > plain * 10,
        "a transport to a Bark"
    );
    assert_eq!(
        weigh(false, trireme, 0, true),
        weigh(false, 0, 0, true),
        "not a Bark"
    );
    assert_eq!(
        weigh(false, 0, transport, true),
        weigh(false, 0, 0, true),
        "not a Bark"
    );
    assert_eq!(
        weigh(true, trireme, 0, false),
        weigh(true, 0, 0, false),
        "a land target"
    );
}

/// **The chase's retarget takes `fight`'s Bark predicate** (item 2205,
/// `do_move@005f7b30:262`..`271`, `docs/GOLDEN.md` §80): a unit with
/// `unit_masks2 & 4` takes a non-combat candidate or an `n` one, and
/// refuses a combat role; any other unit takes a combat role alone.
/// run839's packet: `do_move+0x6e6` → `change_target(1/8 → 1/7)`.
#[test]
fn a_bark_s_chase_retargets_to_a_fishing_boat_and_not_to_a_warship() {
    let admits = |bark: bool, combat: bool, n: bool| {
        let (mut sim, ty) = at_war();
        let mut tt = sim.tables.unit_types[ty].clone();
        tt.combat.combat_role = combat;
        if n {
            tt.cols.unit_flags |= 0x2000;
        }
        let tt = sim.add_unit_type(tt);
        let me = put(&mut sim, 0, ty, Pos::new(3000, 3000));
        if bark {
            sim.units[me].unit_masks2 |= crate::combat::umask2::MASK2_BARK;
        }
        let t = put(&mut sim, 1, tt, Pos::new(3300, 3000));
        sim.retarget_admits(me, Obj::Unit(t))
    };
    assert!(admits(true, false, false), "a Bark takes the fishing boat");
    assert!(!admits(true, true, false), "a Bark leaves a warship");
    assert!(admits(true, true, true), "a Bark takes an `n` combat unit");
    assert!(admits(false, true, false), "a warship takes a warship");
    assert!(
        !admits(false, false, false),
        "a warship leaves the fishing boat"
    );
}

/// **A computer's raiding ship weighs a peasant at nothing extra**
/// (item 3662, `docs/AI.md` §342; `Object::compare_target`'s sea raid
/// arm, `0064edd8`–`0064ef64`): a transport is `+900,000`, a peasant
/// and a plain unit stand — where the land
/// arm gives a computer's raider `+900,000` for the peasant and a tenth
/// for anything else. run1326's packet scores the Citizens `0/3` and
/// `0/10` at 512 and 596 for who=1's Galley `1/21` on 4567.
///
/// Made to fail by reading the ship as the land arm (the peasant's and
/// the plain unit's rows). The Fireship and fishing-boat lineages need
/// a tech tree, and the military role moves the threat terms above the
/// arm, so neither is asserted here.
#[test]
fn a_computer_s_raiding_ship_weighs_a_peasant_at_nothing_extra() {
    let weigh = |sea: bool, raid: bool, kind: u8| {
        let (mut sim, ty) = at_war();
        sim.cities.nation[0].human = false;
        let mut at = sim.tables.unit_types[ty].clone();
        if sea {
            at.combat.domain = Domain::Sea;
            at.kind.domain = Domain::Sea;
        }
        let at = sim.add_unit_type(at);
        let mut tt = sim.tables.unit_types[ty].clone();
        tt.combat.cost = 5000;
        tt.combat.attack = 0;
        tt.combat.max_range = 0;
        match kind {
            1 => tt.worker = crate::orders::Worker::Citizen,
            2 => tt.cols.unit_flags |= crate::ai::ai_load::uflags::FLAG_TRANSPORT,
            _ => {}
        }
        let tt = sim.add_unit_type(tt);
        let me = put(&mut sim, 0, at, Pos::new(3000, 3000));
        if raid {
            sim.units[me].combat.stance = Stance::Raid;
        }
        let t = put(&mut sim, 1, tt, Pos::new(3300, 3000));
        sim.compare_target(Obj::Unit(me), Obj::Unit(t), false, false)
    };
    // The base is 40,000 here; the tail is `(v + 99) / 100`.
    let plain = weigh(true, true, 0);
    assert_eq!(plain, 400, "a plain unit stands: no tenth");
    assert_eq!(weigh(true, true, 1), 400, "the peasant stands");
    assert_eq!(weigh(true, true, 2), 9400, "a transport: + 900,000");
    assert_eq!(weigh(false, true, 1), 9400, "the land arm's peasant");
    assert_eq!(weigh(false, true, 0), 40, "the land arm's tenth");
}

/// **A computer's raider without its bit weighs a peasant as a human's
/// does** (item 5359, `docs/RECGAME.md` §186; `compare_target@0064e5c0:67`–
/// `:75`, `:418`–`:440`): `bVar3` is the searcher's own `unit_masks &
/// 0x40000` ([`Sim::unit_ai_bit`]), so a computer's unit whose bit a defeat
/// cleared takes the land raid arm's `+9,000,000` for a peasant, not
/// `+900,000`. With the threat term beside it, that decides between a whole
/// peasant at hand and a wounded one further off: row 114's Hoplites `5/61`
/// (TI 132, `unit_masks` `0x1108c`) take the Citizen `1/195` beside them on
/// 23831, and ours, at `+900,000`, took the wounded `1/197` (6 of 50).
#[test]
fn a_computer_s_raider_without_its_bit_weighs_a_peasant_as_a_human_s() {
    let setup = |human: bool, cleared: bool| {
        let (mut sim, ty) = at_war();
        sim.cities.nation[0].human = human;
        // Off the easiest level, so the search's `ai` (`local_40`) is 0
        // and the damage term multiplies, as row 114's search reads.
        sim.ai.lobby.difficulty = 1;
        let mut at = sim.tables.unit_types[ty].clone();
        at.combat.max_range = 0;
        let at = sim.add_unit_type(at);
        let mut tt = sim.tables.unit_types[ty].clone();
        tt.hits = 50;
        tt.combat.cost = 3750;
        tt.combat.attack = 5;
        tt.combat.max_range = 0;
        tt.worker = crate::orders::Worker::Citizen;
        let tt = sim.add_unit_type(tt);
        let at_pos = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, at, at_pos);
        sim.units[me].combat.stance = Stance::Raid;
        sim.units[me].ai_bit_cleared = cleared;
        let near = put(&mut sim, 1, tt, Pos::new(at_pos.x + 100, at_pos.y));
        let far = put(&mut sim, 1, tt, Pos::new(at_pos.x + 500, at_pos.y));
        sim.units[far].health = 6;
        (sim, me, near, far)
    };
    let weigh = |human, cleared| {
        let (sim, me, near, far) = setup(human, cleared);
        let w = |t| sim.compare_target(Obj::Unit(me), Obj::Unit(t), false, false);
        (w(near), w(far))
    };
    let take = |human, cleared| {
        let (mut sim, me, near, far) = setup(human, cleared);
        let found = sim.find_nearby_target_as(Obj::Unit(me), 0x1000, 0, false);
        assert!(found.is_some(), "a peasant is taken");
        if found == Some(Obj::Unit(near)) {
            "near"
        } else if found == Some(Obj::Unit(far)) {
            "far"
        } else {
            "other"
        }
    };
    // The whole one's threat term is 300,000 (`3750 × 4 × 5 × 100 / 50 ×
    // 2`) and the wounded one's 2,500,000; the tail is `(v + 99) / 100`,
    // and past 100,000 a fifth.
    assert_eq!(
        weigh(false, false),
        (12_000, 34_000),
        "the bit set: + 900,000"
    );
    assert_eq!(
        weigh(false, true),
        (93_000, 103_000),
        "the bit cleared: + 9,000,000"
    );
    assert_eq!(weigh(true, false), (93_000, 103_000), "a human's");
    assert_eq!(
        take(false, false),
        "far",
        "the bit set takes the wounded one"
    );
    assert_eq!(
        take(false, true),
        "near",
        "the bit cleared takes the whole one at hand"
    );
    assert_eq!(take(true, false), "near", "as a human's does");
}

#[test]
fn a_computer_s_raiding_ship_weighs_a_finished_building_at_zero() {
    let weigh_at = |human: bool,
                    raid: bool,
                    siege: bool,
                    on_move: bool,
                    active: bool,
                    ident: Option<crate::cities::build::Ident>| {
        let (mut sim, ty) = at_war();
        sim.cities.nation[0].human = human;
        let mut at = sim.tables.unit_types[ty].clone();
        at.combat.domain = Domain::Sea;
        at.kind.domain = Domain::Sea;
        if siege {
            at.combat.obj_masks |= crate::combat::mask::SIEGE;
        }
        if on_move {
            at.cols.unit_flags |= crate::ai::ai_load::uflags::FIRES_ON_MOVE;
        }
        let at = sim.add_unit_type(at);
        let b = sim.add_building(1, Pos::new(3000, 3000), 0);
        sim.buildings[b].started = true;
        sim.buildings[b].active = active;
        sim.buildings[b].health = 1200;
        sim.buildings[b].combat = Some(Profile {
            cost: 200,
            x_size: 2,
            y_size: 2,
            ..Profile::default()
        });
        if let Some(ident) = ident {
            let bt = sim.add_build_type(crate::cities::build::BuildType {
                ident,
                x_size: 2,
                y_size: 2,
                ..crate::cities::build::BuildType::default()
            });
            sim.buildings[b].ty = Some(bt);
        }
        let me = put(&mut sim, 0, at, Pos::new(3600, 3000));
        if raid {
            sim.units[me].combat.stance = Stance::Raid;
        }
        sim.compare_target(Obj::Unit(me), Obj::Building(b), true, false)
    };
    let dock = Some(crate::cities::build::Ident::Dock);
    let weigh =
        |human, raid, siege, on_move, active| weigh_at(human, raid, siege, on_move, active, dock);
    assert_eq!(weigh(false, true, false, false, true), 0, "the cruiser");
    assert_eq!(weigh(false, true, true, true, true), 0, "fires on the move");
    assert!(weigh(true, true, false, false, true) > 0, "a human's ship");
    assert!(weigh(false, false, false, false, true) > 0, "not raiding");
    assert!(weigh(false, true, true, false, true) > 0, "a SIEGE ship");
    assert!(weigh(false, true, false, false, false) > 0, "unfinished");
    // **Item 3642: the second test is `is_dock`.** run1303's raiding
    // Frigate `1/29` takes the human's Farm `0/2004`; a ship that
    // fires on the move still leaves any building alone.
    let farm = Some(crate::cities::build::Ident::Farm);
    assert!(
        weigh_at(false, true, false, false, true, farm) > 0,
        "the Frigate at a Farm"
    );
    assert_eq!(
        weigh_at(false, true, false, true, true, farm),
        0,
        "a Farm, firing on the move"
    );
}

/// **A raiding computer siege ship's `× 5000` is a dock's alone**
/// (`compare_target@0064e5c0`'s military-trainer rung, the target type's
/// vslot `+0x108`, `ObjectTypeData::is_dock`; item 5166,
/// `docs/RECGAME.md` §53). Row 92's raiding Battleship `4/79` (TI 349)
/// weighs who=5's Auto Plant `5/2018` (TI 429) at `× 3`, not `× 15000`;
/// a Dock still takes `× 15000`, and a ship off the raid stance, or
/// without SIEGE, takes `× 3` on both.
#[test]
fn a_raiding_siege_ship_s_five_thousand_is_a_dock_s_alone() {
    use crate::cities::build::{BuildType, Ident, flags};
    let weight = |ident: Ident, raid: bool, siege: bool| {
        let (mut sim, ty) = at_war();
        sim.cities.nation[0].human = false;
        let mut at = sim.tables.unit_types[ty].clone();
        at.combat.domain = Domain::Sea;
        at.kind.domain = Domain::Sea;
        if siege {
            at.combat.obj_masks |= crate::combat::mask::SIEGE;
        }
        let at = sim.add_unit_type(at);
        let b = sim.add_building(1, Pos::new(3000, 3000), 0);
        sim.buildings[b].started = true;
        sim.buildings[b].active = true;
        let bt = sim.add_build_type(BuildType {
            ident,
            flags: flags::MILITARY_TRAINER,
            x_size: 2,
            y_size: 2,
            ..BuildType::default()
        });
        sim.buildings[b].ty = Some(bt);
        let me = put(&mut sim, 0, at, Pos::new(3600, 3000));
        if raid {
            sim.units[me].combat.stance = Stance::Raid;
        }
        sim.building_class_weight(Obj::Unit(me), b, false, false)
            .map(|w| w(480))
    };
    assert_eq!(
        weight(Ident::AutoPlant, true, true),
        Some(1440),
        "the Auto Plant"
    );
    assert_eq!(weight(Ident::Dock, true, true), Some(7_200_000), "a Dock");
    assert_eq!(
        weight(Ident::Dock, false, true),
        Some(1440),
        "off the raid stance"
    );
    assert_eq!(
        weight(Ident::Dock, true, false),
        Some(1440),
        "without SIEGE"
    );
}

/// **An idle captain off the search's phase takes its cached nearest**
/// (`think@005f6e40:104`–`135`, `docs/AI.md` §205): `near_o` a city
/// building at its ceiling (health 0, still standing), in range, idle
/// 6, on a frame that passes the one-in-sixteen gate and is not the
/// search's one in thirty-two — the attack is added, the
/// could-not-reach bit cleared. Not on the search's own frame, not at
/// `HOLD_FIRE`, not out of range, and not when the slot is gone.
#[test]
fn an_idle_captain_off_phase_takes_its_cached_nearest() {
    let think = |frame: i64, stance: Stance, far: bool, gone: bool| {
        let (mut sim, ty) = at_war();
        let b = sim.add_building(1, Pos::new(3000, 3000), 0);
        sim.buildings[b].started = true;
        sim.buildings[b].active = true;
        sim.buildings[b].health = 0;
        sim.buildings[b].alive = !gone;
        sim.buildings[b].combat = Some(Profile {
            x_size: 2,
            y_size: 2,
            ..Profile::default()
        });
        let at = if far { 9000 } else { 3300 };
        let me = put(&mut sim, 0, ty, Pos::new(at, 3000));
        sim.units[me].captain = true;
        sim.units[me].idle = 6;
        sim.units[me].cant_reach = true;
        sim.units[me].combat.stance = stance;
        sim.units[me].near = Some(Obj::Building(b));
        sim.think(me, frame - i64::from(sim.units[me].index));
        (sim.order_type(me), sim.units[me].cant_reach)
    };
    let attack = crate::orders::index::ATTACK;
    let (ty, cant_reach) = think(16, Stance::Aggressive, false, false);
    assert_eq!(ty, attack, "off phase, in range: the cached nearest");
    assert!(!cant_reach, "the could-not-reach bit is cleared");
    assert_ne!(
        think(32, Stance::HoldFire, false, false).0,
        attack,
        "the search's frame, holding fire"
    );
    assert_ne!(
        think(16, Stance::HoldFire, false, false).0,
        attack,
        "holding fire"
    );
    assert_ne!(
        think(16, Stance::Aggressive, true, false).0,
        attack,
        "out of range"
    );
    assert_ne!(
        think(16, Stance::Aggressive, false, true).0,
        attack,
        "the slot is gone"
    );
}

/// **And the cached nearest is a number** (item 5603, `think@005f6e40`,
/// `5f7081`..`5f70a2`, `docs/RECGAME.md` §242): the arm tests and attacks
/// `objects[near_who][near_o]`, so a unit born into a dead sighting's
/// number is the one attacked.
#[test]
fn an_idle_captain_s_cached_nearest_is_the_holder_of_its_number() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(3000, 3000));
    let dead = put(&mut sim, 1, ty, Pos::new(3300, 3000));
    sim.units[dead].health = 0;
    let heir = put(&mut sim, 1, ty, Pos::new(3100, 3000));
    sim.units[heir].index = sim.units[dead].index;
    sim.units[me].captain = true;
    sim.units[me].idle = 6;
    sim.units[me].combat.stance = Stance::Aggressive;
    sim.units[me].near = Some(Obj::Unit(dead));
    sim.think(me, 16 - i64::from(sim.units[me].index));
    assert_eq!(sim.order_type(me), crate::orders::index::ATTACK);
    assert_eq!(sim.units[me].combat.target, Some(Obj::Unit(heir)));
}

/// **A hit on a building spills onto the enemy hands repairing it**
/// (`Object::do_damage@0064a480`'s tail, item 1182, `docs/GOLDEN.md`
/// §50): an eighth for a sea attacker that is not siege and a land one,
/// a quarter for a land siege type, nothing for a sea siege type (the
/// `is_siege` arm at `64c3b3`) or an aircraft, and nothing onto a
/// citizen of the building's side that is not at work on it. Made to
/// fail with the sea arm's `is_siege` test dropped, and with the
/// quarter read as an eighth.
#[test]
fn a_building_s_hit_spills_onto_its_repairers_by_the_attacker_s_domain() {
    use crate::orders::{Body, Order};
    for (domain, siege, repairing, health, share) in [
        (Domain::Sea, false, true, 1200, Some(8)),
        (Domain::Sea, true, true, 1200, None),
        (Domain::Land, true, true, 1200, Some(4)),
        (Domain::Land, false, true, 1200, Some(8)),
        (Domain::Air, false, true, 1200, None),
        (Domain::Land, false, false, 1200, None),
        (Domain::Land, true, true, 1, None),
    ] {
        let (mut sim, ty) = at_war();
        let mut at = sim.tables.unit_types[ty].clone();
        at.combat.domain = domain;
        at.combat.siege = siege;
        at.kind.domain = domain;
        let at = sim.add_unit_type(at);
        let b = sim.add_building(1, Pos::new(3000, 3000), 0);
        sim.buildings[b].started = true;
        sim.buildings[b].active = true;
        sim.buildings[b].health = health;
        sim.buildings[b].combat = Some(Profile {
            x_size: 2,
            y_size: 2,
            ..Profile::default()
        });
        let hand = put(&mut sim, 1, ty, Pos::new(3300, 3000));
        if repairing {
            sim.units[hand].orders.push_back(Order {
                flags: 0,
                body: Body::Repair(b),
            });
        }
        let me = put(&mut sim, 0, at, Pos::new(3600, 3000));
        let count = 0x800;
        sim.do_damage(
            Obj::Unit(me),
            Obj::Building(b),
            Angle(0),
            false,
            count,
            false,
            false,
            700,
        );
        // The outer blow's record, which follows the spill's (item 5346).
        let outer = sim
            .combat
            .hits
            .iter()
            .find(|h| h.target == Obj::Building(b))
            .expect("the blow on the building");
        assert_eq!(outer.killed, health == 1);
        let spilt: Vec<_> = sim
            .combat
            .hits
            .iter()
            .filter(|h| h.target == Obj::Unit(hand))
            .copied()
            .collect();
        match share {
            None => assert!(spilt.is_empty(), "{domain:?} siege {siege}: a spill"),
            Some(k) => {
                assert_eq!(spilt.len(), 1, "{domain:?} siege {siege}: no spill");
                let ap = sim.profile(Obj::Unit(me));
                let want = combat::scale(
                    spilt[0].damage,
                    count / k,
                    true,
                    false,
                    ap.ammo_per_att,
                    ap.uber_size,
                );
                assert_eq!(spilt[0].dealt, want, "{domain:?} siege {siege}: the share");
            }
        }
    }
}

/// An unpacked packer (`Profile::packs`, the bit clear) standing at
/// `(0x4000, 0x4000)`, with the pack's row in the craft table at
/// `JOB_TIME` 80 — `craftrules.xml`'s `0x28b`.
fn unpacked_packer(block_radius: i32) -> (Sim, usize) {
    let (mut sim, _) = at_war();
    sim.orders.spells = vec![crate::orders::SpellType::default(); 55];
    let row = usize::try_from(crate::orders::spell::PACK - crate::orders::spell::FIRST).unwrap();
    sim.orders.spells[row].job_time = 80;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 40,
            max_range: 15,
            uber_size: 1,
            siege: true,
            packs: true,
            block_radius,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 1, ty, Pos::new(0x4000, 0x4000));
    sim.units[me].combat.packed = false;
    (sim, me)
}

/// **A packer mid-pack keeps its cast through a `QUEUE_NEW` clear**
/// (`Group::action_move_near@00704990:410`–`440`, item 3336; run967g's
/// Cannon `1/125` on 20218): the pack cast is lifted off, the rest is
/// cleared, and the cast goes back at the head. A packer whose head is
/// not a pack cast is left alone and answered false.
///
/// Made to fail by answering false always, with the Egyptian word at
/// 20235 (item 3336's M3).
#[test]
fn a_packer_mid_pack_keeps_its_cast_through_a_new_clear() {
    use crate::orders::{Body, MoveKind, QueuePos, spell};
    let (mut sim, me) = unpacked_packer(48);
    let far = Pos::new(0x4000 + 20 * 192, 0x4000);
    sim.add_move_order(me, far, MoveKind::AttackTo, QueuePos::New, true);
    assert!(
        !sim.clear_keeping_pack(me),
        "a march at the head is no pack"
    );
    assert_eq!(sim.units[me].orders.len(), 1, "and is left alone");
    let frame = sim.frame;
    sim.work(me, frame);
    assert_eq!(sim.units[me].orders.len(), 2, "the pack over the march");
    assert!(sim.clear_keeping_pack(me));
    assert_eq!(sim.units[me].orders.len(), 1, "the march is cleared");
    assert!(
        matches!(sim.units[me].orders.front().map(|o| &o.body), Some(Body::Cast(c)) if c.spell == spell::PACK),
        "the pack is not at the head: {:?}",
        sim.units[me].orders
    );
    assert_eq!(sim.units[me].spell_time, 1, "the cast runs on");
}

/// **An unpacked packer told to march packs first** (`Unit::work@0060d180`'s
/// pack arm, `0060d600`, item 1370): the move stays under a `0x28b`
/// cast, and the bit goes up on the cast's eightieth frame with the
/// move at the head again. run544's Bombard `1/132` on 15868. Made to
/// fail with [`Sim::pack_before_move`] answering `Not`.
#[test]
fn an_unpacked_packer_told_to_march_packs_before_it_walks() {
    use crate::orders::{Body, MoveKind, QueuePos, spell};
    let (mut sim, me) = unpacked_packer(48);
    let far = Pos::new(0x4000 + 20 * 192, 0x4000);
    sim.add_move_order(me, far, MoveKind::AttackTo, QueuePos::New, true);
    let frame = sim.frame;
    sim.work(me, frame);
    assert!(
        matches!(sim.units[me].orders.front().map(|o| &o.body), Some(Body::Cast(c)) if c.spell == spell::PACK),
        "no pack at the head: {:?}",
        sim.units[me].orders
    );
    assert_eq!(sim.units[me].orders.len(), 2, "the march stays under it");
    assert_eq!(sim.units[me].pos, Pos::new(0x4000, 0x4000), "it walked");
    assert_eq!(sim.units[me].spell_time, 1, "the cast's first frame ran");
    for _ in 1..80 {
        assert!(!sim.units[me].combat.packed, "packed before the 80th frame");
        let frame = sim.frame;
        sim.work(me, frame);
    }
    assert!(sim.units[me].combat.packed, "cast_pack never set the bit");
    assert!(
        matches!(sim.units[me].orders.front().map(|o| &o.body), Some(Body::Move(m)) if m.kind == MoveKind::AttackTo),
        "the march is not back at the head: {:?}",
        sim.units[me].orders
    );
    // A packed packer is not the arm: the march runs.
    let frame = sim.frame;
    sim.work(me, frame);
    assert!(
        matches!(
            sim.units[me].orders.front().map(|o| &o.body),
            Some(Body::Move(_))
        ),
        "a packed packer packed again"
    );
}

/// The pack arm's other two (`0060d45d`–`0060d5fa`): a point in the
/// unit's own 48-unit cell kills the order and `work` ends; a sole
/// action move inside the type's `block_radius` is re-aimed at the
/// unit's own position and nothing is cast. Each made to fail by
/// swapping the arm's answer.
#[test]
fn an_unpacked_packer_s_short_move_dies_or_holds() {
    use crate::orders::{Body, MoveKind, PackArm, QueuePos};
    let (mut sim, me) = unpacked_packer(48);
    sim.add_move_order(
        me,
        Pos::new(0x4000 + 20, 0x4000),
        MoveKind::MoveTo,
        QueuePos::New,
        false,
    );
    assert_eq!(sim.pack_before_move(me), PackArm::Killed);
    assert!(
        sim.units[me].orders.is_empty(),
        "the same cell: {:?}",
        sim.units[me].orders
    );

    let (mut sim, me) = unpacked_packer(192);
    let near = Pos::new(0x4000 + 100, 0x4000);
    sim.add_move_order(me, near, MoveKind::MoveTo, QueuePos::New, true);
    assert_eq!(sim.pack_before_move(me), PackArm::Held);
    let front = sim.units[me].orders.front().map(|o| &o.body);
    assert!(
        matches!(front, Some(Body::Move(m)) if m.dest == Pos::new(0x4000, 0x4000)),
        "inside the block radius: {front:?}"
    );
    // Without the action bit the same short move is no hold: it packs.
    let (mut sim, me) = unpacked_packer(192);
    sim.add_move_order(me, near, MoveKind::MoveTo, QueuePos::New, false);
    assert_eq!(sim.pack_before_move(me), PackArm::Packing);
}

/// **The latch outlives a move that dies in the unit's own cell** (item 5586,
/// `docs/RECGAME.md` §233): `Unit::work@0060d180` returns from the pack arm's
/// kill (`60d94d`) above the line that drops the idle latch (`60d737`), so
/// the idle packer `0/70` that slot 0's `form` moved onto its own spot still
/// reads `flags` 9 on 15,161 of run2918. The arm's other two answers go
/// through that line and drop it, as a packed packer's move does.
#[test]
fn a_move_that_dies_in_the_packer_s_own_cell_keeps_the_idle_latch() {
    use crate::orders::{MoveKind, QueuePos};
    let after = |dx: i32, block_radius: i32, action: bool, packed: bool| {
        let (mut sim, me) = unpacked_packer(block_radius);
        sim.units[me].combat.packed = packed;
        sim.units[me].idle_latch = true;
        sim.units[me].idle = 2;
        let to = Pos::new(0x4000 + dx, 0x4000);
        sim.add_move_order(me, to, MoveKind::MoveTo, QueuePos::New, action);
        let frame = sim.frame;
        sim.work(me, frame);
        (sim.units[me].idle_latch, sim.units[me].idle)
    };
    assert_eq!(after(0, 48, false, false), (true, 2), "killed");
    assert!(!after(100, 192, true, false).0, "held");
    assert!(!after(100, 192, false, false).0, "packing");
    assert!(!after(960, 48, false, true).0, "packed: it walks");
}

/// **The held move keeps the offset it was made with** (item 4809,
/// `docs/ORDERS.md` §6.9.2). `add_move_facing_order@005e55c0:99`–`:100`
/// writes `MoveOrder +0x4c`/`+0x4e` from the cell centre it stores, and the
/// pack arm (`0060d4e1`–`0060d519`) moves `x`..`last` onto the unit and
/// leaves the pair: run1799's MG42 `1/29` on 6651, point (19396, 4251),
/// `off` (216, 408) — its cell centre's, not the point's (196, 411). The
/// order, the planner's `toff` and the checksum's `order.move` all carry the
/// made pair.
#[test]
fn a_held_short_move_keeps_the_offset_it_was_made_with() {
    use crate::orders::{Body, MoveKind, PackArm, QueuePos, block_offset};
    let (mut sim, me) = unpacked_packer(192);
    let at = sim.units[me].pos;
    sim.add_move_order(
        me,
        Pos::new(at.x + 100, at.y),
        MoveKind::AttackTo,
        QueuePos::New,
        true,
    );
    let Some(Body::Move(made)) = sim.units[me].orders.front().map(|o| &o.body) else {
        panic!("no move at the head");
    };
    let off = block_offset(made.dest);
    assert_eq!(made.off, off, "the order is made with its point's offset");
    assert_ne!(off, block_offset(at), "the staging needs two offsets");
    assert_eq!(sim.pack_before_move(me), PackArm::Held);
    let Some(Body::Move(held)) = sim.units[me].orders.front().map(|o| &o.body) else {
        panic!("no move at the head");
    };
    assert_eq!(held.dest, at, "the arm moves the point onto the unit");
    assert_eq!(held.off, off, "and leaves the offset standing");
    assert_eq!(
        sim.toff(me),
        Some((i32::from(off.0), i32::from(off.1))),
        "the planner's toff is the made pair"
    );
    let record = sim.units[me].index;
    let ranges = sim.checksum_units().ranges;
    let mv = ranges
        .iter()
        .find(|r| r.record == record && r.field == "order.move")
        .expect("the move's range");
    let word = |k: usize| i16::from_le_bytes([mv.bytes[k], mv.bytes[k + 1]]);
    assert_eq!(
        (word(0x48), word(0x4a)),
        off,
        "the checksum prints off_x/off_y as made"
    );
}

/// A packed packer of lineage `tree` on its guard post, guarding a
/// standing unit of its own side from `(0, 372)` — the post the
/// guard's own arithmetic puts at (3768, 12072) for this target —
/// in `PACKER_AUTO` (stance 0), with the four pack and unpack rows in
/// the craft table at `craftrules.xml`'s own lengths.
fn packer_on_post(tree: Option<crate::tech::TypeId>) -> (Sim, usize) {
    let (mut sim, ty) = at_war();
    sim.orders.spells = vec![crate::orders::SpellType::default(); 55];
    for (spell, t) in [
        (crate::orders::spell::PACK, 80),
        (crate::orders::spell::UNPACK, 80),
        (crate::orders::spell::PACK_MACHINEGUN, 50),
        (crate::orders::spell::UNPACK_MACHINEGUN, 50),
    ] {
        let row = usize::try_from(spell - crate::orders::spell::FIRST).unwrap();
        sim.orders.spells[row].job_time = t;
    }
    let packer = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 8,
            uber_size: 1,
            packs: true,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    // Set after the type is added: `add_unit_type` reads a tree id
    // against the player's research, and this table has none.
    sim.tables.unit_types[packer].tree = tree;
    // `get_stance_type`'s column: a military type that packs is a
    // `STANCE_PACKER`.
    sim.tables.unit_types[packer].cols.role |= crate::ai::ai_load::role::ROLE_MILITARY;
    let post = Pos::new(3768, 12072);
    let wagon = put(&mut sim, 1, ty, Pos::new(3456, 11904));
    let guard = put(&mut sim, 1, packer, post);
    sim.units[guard].combat.packed = true;
    sim.units[guard].stance = 0;
    sim.add_guard_order(guard, wagon, 0, 372, crate::orders::QueuePos::New);
    if let crate::orders::Body::Guard(g) = &mut sim.units[guard].orders[0].body {
        g.guard = post;
    }
    (sim, guard)
}

/// **A packed packer on its post unpacks** (`Unit::do_guard@005e5c70:
/// 298`–`:316`, item 1608, `docs/AI.md` §170): the frame the guard's
/// `idle` reaches `0x1e` for the machine gun's lineage (`is(0x7b, 0)`)
/// or `0x46` for any other, the unpack goes on at the head with the
/// guard under it — re-aimed at `0x28e` for the machine gun — and not a
/// frame before. Unpacked, or under any stance but `PACKER_AUTO`, it
/// never does. The coverage pair's Advanced Machine Gun `1/74` on 2868.
/// Made to fail with `guard_unpacks` answering false.
#[test]
fn a_packed_packer_on_its_post_unpacks_when_its_idle_runs_out() {
    use crate::orders::{Body, spell};
    let head = |sim: &Sim, u: usize| sim.units[u].orders.front().map(|o| o.body.clone());
    for (tree, threshold, want) in [
        (Some(0x7b), 0x1e, spell::UNPACK_MACHINEGUN),
        (None, 0x46, spell::UNPACK),
    ] {
        for (idle, casts) in [(threshold - 2, false), (threshold - 1, true)] {
            let (mut sim, guard) = packer_on_post(tree);
            if let Some(Body::Guard(g)) = sim.units[guard].orders.front_mut().map(|o| &mut o.body) {
                g.idle = idle;
            }
            let f = off_phase(&sim, guard);
            sim.work(guard, f);
            let front = head(&sim, guard);
            assert_eq!(
                matches!(front, Some(Body::Cast(c)) if c.spell == want),
                casts,
                "{tree:?} at idle {idle}: {:?}",
                sim.units[guard].orders
            );
            if casts {
                assert!(
                    matches!(sim.units[guard].orders.get(1).map(|o| o.body.clone()),
                        Some(Body::Guard(g)) if g.idle == threshold),
                    "the guard stands under the cast, its idle counted"
                );
            }
        }
    }
    for (packed, stance) in [(false, 0), (true, 1)] {
        let (mut sim, guard) = packer_on_post(Some(0x7b));
        sim.units[guard].combat.packed = packed;
        sim.units[guard].stance = stance;
        if let Some(Body::Guard(g)) = sim.units[guard].orders.front_mut().map(|o| &mut o.body) {
            g.idle = 0x40;
        }
        let f = off_phase(&sim, guard);
        sim.work(guard, f);
        assert!(
            matches!(head(&sim, guard), Some(Body::Guard(_))),
            "packed {packed} stance {stance}: {:?}",
            sim.units[guard].orders
        );
    }
}

/// **`get_job_time`'s two type arms** (`00675a10`–`00675b16`, item
/// 1608): the siege pair's 80 halved for a Howitzer or a Katyusha and
/// quartered for an MLRS, each asked strictly; the machine gun's 50
/// halved for the Heavy Machine Gun's lineage. Every other caster, and
/// every other craft, takes the row. And the clock reads it: an MLRS's
/// unpack lands on its twentieth `do_cast` frame — the coverage pair's
/// `1/65`, cast on 2879 and unpacked on block 2900. Made to fail with
/// `do_cast` reading `spell_job_time`.
#[test]
fn get_job_time_shortens_the_pack_and_unpack_by_type() {
    use crate::orders::spell;
    for (tree, s, want) in [
        (Some(0x111), spell::UNPACK, 20),
        (Some(0x111), spell::PACK, 20),
        (Some(0x10f), spell::UNPACK, 40),
        (Some(0x116), spell::PACK, 40),
        (Some(0x112), spell::UNPACK, 80),
        (None, spell::UNPACK, 80),
        (Some(0x7d), spell::UNPACK_MACHINEGUN, 25),
        (Some(0x7d), spell::PACK_MACHINEGUN, 25),
        (Some(0x7b), spell::UNPACK_MACHINEGUN, 50),
        (Some(0x111), spell::UNPACK_MACHINEGUN, 50),
        (Some(0x7d), spell::UNPACK, 80),
    ] {
        let (sim, u) = packer_on_post(tree);
        assert_eq!(sim.cast_job_time(u, s), want, "{tree:?} casting {s:#x}");
    }
    let (mut sim, u) = packer_on_post(Some(0x111));
    sim.units[u].orders.clear();
    sim.add_cast_order(u, spell::UNPACK);
    for n in 1..=20 {
        assert!(sim.units[u].combat.packed, "unpacked before frame {n}");
        let Some(crate::orders::Body::Cast(c)) =
            sim.units[u].orders.front().map(|o| o.body.clone())
        else {
            panic!("the cast left on frame {n}");
        };
        sim.do_cast(u, c);
    }
    assert!(!sim.units[u].combat.packed, "the twentieth frame unpacks");
}

/// **A packed packer in range of its attack unpacks first**
/// (`Unit::fight@005fd4d0:512`–`543`, item 1182): a human's packed
/// catapult holding an attack on a building in range is given the
/// unpack at the head and strikes nothing, where it used to fall through
/// to the strike. Made to fail with [`Sim::packed_unpacks`] answering
/// false.
#[test]
fn a_packed_packer_in_range_unpacks_before_it_strikes() {
    use crate::orders::{Body, spell};
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 40,
            max_range: 15,
            uber_size: 1,
            siege: true,
            packs: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
    assert!(sim.units[me].combat.packed);
    let b = sim.add_building(1, Pos::new(0x4000 + 6 * 192, 0x4000), 0);
    sim.buildings[b].started = true;
    sim.buildings[b].active = true;
    sim.buildings[b].health = 1200;
    sim.buildings[b].combat = Some(Profile::default());
    sim.add_attack_order(
        me,
        Obj::Building(b),
        crate::orders::QueuePos::New,
        true,
        true,
    );
    let frame = sim.frame;
    sim.work(me, frame);
    assert!(
        matches!(sim.units[me].orders.front().map(|o| &o.body), Some(Body::Cast(c)) if c.spell == spell::UNPACK),
        "no unpack at the head: {:?}",
        sim.units[me].orders
    );
    assert!(sim.combat.hits.is_empty(), "a packed engine struck");
}

#[test]
fn a_human_s_packed_siege_engine_unpacks_before_it_searches() {
    use crate::orders::{Body, spell};
    let catapult = |human: bool, stance: u8| {
        let (mut sim, _) = at_war();
        sim.cities.nation[0].human = human;
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 40,
                max_range: 15,
                uber_size: 1,
                obj_masks: mask::SIEGE,
                siege: true,
                packs: true,
                combat_role: true,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        // The loader writes `role & 0x10000` twice: the profile's
        // `combat_role` and the column `get_stance_type` reads.
        sim.tables.unit_types[ty].cols.role |= crate::ai::ai_load::role::ROLE_MILITARY;
        let foe_ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 15,
                uber_size: 1,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
        assert!(
            sim.units[me].combat.packed,
            "a type that packs is born packed"
        );
        sim.units[me].stance = stance;
        put(&mut sim, 1, foe_ty, Pos::new(0x4000 + 6 * 192, 0x4000));
        // Tick until the engine holds an order or 200 frames pass;
        // answer the `idle` it thought on and what it was given.
        for _ in 0..200 {
            let idle = sim.units[me].idle;
            let frame = sim.frame;
            sim.tick();
            if let Some(o) = sim.units[me].orders.front() {
                return Some((idle, frame, o.body.clone(), sim.units[me].combat.target));
            }
        }
        None
    };
    // The human's: nothing on its first idle frame, and its first
    // order is the unpack, on a thirty-two phase at `idle` 7 or more.
    let Some((idle, frame, body, target)) = catapult(true, 0) else {
        panic!("the human's packed catapult never unpacked");
    };
    assert!(
        matches!(body, Body::Cast(c) if c.spell == spell::UNPACK),
        "the human's first order is not the unpack: {body:?}"
    );
    assert_eq!(target, None, "a packed engine took a target");
    assert!(idle >= 6, "the unpack came before `idle` 7: {idle}");
    // `(frame + o) & 31 == 0` on the frame the think runs, and the
    // engine is `o` 0.
    assert_eq!(frame & 31, 0, "the unpack is on the auto-attack's phase");
    // The computer's searches while packed, on its first idle frame.
    let Some((_, _, body, target)) = catapult(false, 0) else {
        panic!("the computer's packed catapult took no order");
    };
    assert!(
        matches!(body, Body::Attack(_)) && target.is_some(),
        "a computer's packed engine is not `manual` and must search: {body:?}"
    );
    // `PACKER_NEVER`: the human's engine waits, orderless.
    assert_eq!(
        catapult(true, 1).map(|r| r.2),
        None,
        "a `PACKER_NEVER` engine cast or searched"
    );
}

/// **An unpacked siege engine shoots a unit by shooting the ground
/// under it** (`Unit::fight@005fd4d0`'s siege arm and
/// `Unit::do_attack_ground@005f1410`, `docs/COMBAT.md` §57). On the
/// frame the attack comes into range an `ATTACK_GROUND` goes on top of
/// it at the foe's own position and fires in the same frame
/// (`attack_unit` 1, the fired bit), the figure forgets its aim, the
/// attack beneath keeps `new_ord`, and the reload is one frame longer
/// than a strike's. On the ready frame the order dies and the attack
/// beneath, still in range, pushes the next.
///
/// **Made to fail on purpose**: with the arm returning `false`, the
/// engine strikes the unit directly — one order, `new_ord` cleared,
/// the plain reload.
#[test]
fn an_unpacked_siege_engine_fires_on_the_ground_under_its_target() {
    use crate::orders::{Body, flag, index};
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 40,
            max_range: 15,
            recharge: 30,
            uber_size: 1,
            obj_masks: mask::SIEGE,
            siege: true,
            packs: true,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let foe_ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, ty, Pos::new(0x4000 + 24, 0x4000 + 24));
    sim.units[me].combat.packed = false;
    let at = Pos::new(0x4000 + 6 * 192 + 24, 0x4000 + 24);
    let foe = put(&mut sim, 1, foe_ty, at);
    sim.order_attack(me, Obj::Unit(foe));
    sim.tick();
    let u = &sim.units[me];
    let kinds: Vec<u8> = u.orders.iter().map(|o| o.index()).collect();
    assert_eq!(kinds, vec![index::ATTACK_GROUND, index::ATTACK]);
    let head = u.orders[0].clone();
    let Body::AttackGround(g) = head.body else {
        unreachable!()
    };
    assert_eq!((g.at, g.sea, g.attack_unit), (at, false, 1));
    assert!(head.has(flag::FIRED) && !head.has(flag::ACTION));
    let Body::Attack(a) = u.orders[1].body else {
        unreachable!()
    };
    assert!(a.in_range && a.ever_in_range && a.new_ord);
    let reload = sim.reload_frames(me);
    assert_eq!(u.combat.recharging, reload + 1, "the ground shot's reload");
    // Held through the reload, then gone on the ready frame, and the
    // attack beneath pushes the next at once.
    let mut pushes = 0;
    for _ in 0..=reload {
        sim.tick();
        let head = sim.units[me].orders.front().cloned();
        if let Some(o) = head
            && let Body::AttackGround(g) = o.body
            && sim.units[me].combat.recharging == reload + 1
        {
            assert_eq!(g.attack_unit, 1);
            pushes += 1;
        }
    }
    assert_eq!(pushes, 1, "the ready frame re-entered work and fired again");
}

/// **`UnitTypeData::can_attack_ground@0061db20` asks the rush rules first**
/// (item 5516): before the war is allowed a group's ground attack lays no
/// order and a standing one is killed where it would fire. Made to fail
/// first on the unasked gate, both halves.
#[test]
fn a_ground_attack_waits_for_the_war_to_be_allowed() {
    use crate::orders::QueuePos;
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 40,
            max_range: 15,
            recharge: 30,
            uber_size: 1,
            obj_masks: mask::SIEGE,
            siege: true,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, ty, Pos::new(0x4000 + 24, 0x4000 + 24));
    let at = Pos::new(0x4000 + 6 * 192 + 24, 0x4000 + 24);
    let mut g = crate::groups::group::Group::stack(0);
    sim.group_add(&mut g, me);
    // The orders after the group's order under one rule and a frame's work
    // under the other.
    let mut held = |laid: i32, worked: i32| {
        sim.units[me].orders.clear();
        sim.ai.lobby.rush_rules = laid;
        sim.group_action_attack_ground(&g, at, QueuePos::New);
        let n = sim.units[me].orders.len();
        sim.ai.lobby.rush_rules = worked;
        sim.do_attack_ground(me, 1);
        (n, sim.units[me].orders.len())
    };
    assert_eq!(held(0, 0), (1, 1), "no rule");
    assert_eq!(held(7, 7), (0, 0), "no order before the seventh age");
    assert_eq!(held(0, 7), (1, 0), "a standing one is killed");
}

/// **A building is struck square to its side** (item 1040,
/// `docs/COMBAT.md` §70.6): `Unit::fight@005fd4d0`'s `5fe8a7`–`5feb4c`.
/// Great Lakes' Hoplites on the human's city face due south from the
/// row above its footprint, where the centre's bearing is 20° off.
/// West is asked first, then north, east and south; a covered tile that
/// is not blocked, or the unit's own tile covered, keeps the bearing.
///
/// Made to fail first with the arm answering `None`.
#[test]
fn a_building_is_struck_square_to_its_side() {
    let (mut sim, ty) = at_war();
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 3,
        y_size: 3,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let b = sim.add_building(0, at, 0);
    sim.buildings[b].ty = Some(bt);
    sim.buildings[b].hits = 1000;
    sim.buildings[b].health = 1000;
    sim.buildings[b].combat = Some(Profile::default());
    let corner = sim.tile_corner(bt, at);
    for t in sim.footprint(bt, corner) {
        sim.world.set_blocked_at(t, true);
    }
    let me = put(&mut sim, 1, ty, at);
    let tile = |x: i32, y: i32| Pos::new(x * 192 + 96, y * 192 + 96);
    let side = |sim: &mut Sim, p: Pos| {
        sim.units[me].pos = p;
        sim.building_side(me, Obj::Building(b)).map(|a| a.0 as u32)
    };
    let (cx, cy) = (corner.x, corner.y);
    assert_eq!(
        side(&mut sim, tile(cx, cy - 1)),
        Some(0x8000_0000),
        "above: south"
    );
    assert_eq!(
        side(&mut sim, tile(cx + 2, cy + 3)),
        Some(0),
        "below: north"
    );
    assert_eq!(
        side(&mut sim, tile(cx - 1, cy + 1)),
        Some(0x4000_0000),
        "left: east"
    );
    assert_eq!(
        side(&mut sim, tile(cx + 3, cy)),
        Some(0xc000_0000),
        "right: west"
    );
    assert_eq!(
        side(&mut sim, tile(cx - 1, cy - 1)),
        None,
        "a corner: the bearing"
    );
    assert_eq!(
        side(&mut sim, tile(cx + 1, cy + 1)),
        None,
        "inside: the bearing"
    );
    sim.world.set_blocked_at(Pos::new(cx, cy), false);
    assert_eq!(
        side(&mut sim, tile(cx, cy - 1)),
        None,
        "a covered tile that is not blocked"
    );
    // **The slot's `+8 & 1` alone** (item 5082): vslot `+0xc` at `5fe8a7`
    // is `SubObjectData::is_active@0046cda0`, `flags & 1`. A city building
    // at its ceiling (`health` 0), or one with no combat record, is still
    // struck square to its side.
    sim.buildings[b].health = 0;
    assert_eq!(
        side(&mut sim, tile(cx + 2, cy + 3)),
        Some(0),
        "at its ceiling: north"
    );
    sim.buildings[b].combat = None;
    assert_eq!(
        side(&mut sim, tile(cx + 2, cy + 3)),
        Some(0),
        "no combat record: north"
    );
    sim.buildings[b].alive = false;
    assert_eq!(
        side(&mut sim, tile(cx + 2, cy + 3)),
        None,
        "a closed slot: the bearing"
    );
    sim.buildings[b].alive = true;
    let foe = put(&mut sim, 0, ty, at);
    sim.units[me].pos = tile(cx, cy - 1);
    assert_eq!(sim.building_side(me, Obj::Unit(foe)), None, "a unit target");
}

/// **The one-in-five retarget freezes the frame** (item 1040,
/// `docs/COMBAT.md` §70.7): `Unit::fight@005fd4d0`'s `005fdf68`–
/// `005fdfea`. A captain whose roll runs the re-search and finds
/// another target keeps its attack under the new target and carries
/// `unit_masks2 |= 0x10`, so its figures' clocks stand still for the
/// frame. Great Lakes' `1/24` on 4852: its Slinger's attack slot held
/// at 32 of 33 there, and wrapped to the idle here.
///
/// Made to fail first with the mark left off.
#[test]
fn the_one_in_five_retarget_freezes_the_frame() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 1, ty, Pos::new(0x4000, 0x4000));
    let far = put(&mut sim, 0, ty, Pos::new(0x4000 + 9 * 0xc0, 0x4000));
    let near = put(&mut sim, 0, ty, Pos::new(0x4000 + 2 * 0xc0, 0x4000));
    sim.add_attack_order(
        me,
        Obj::Unit(far),
        crate::orders::QueuePos::New,
        false,
        false,
    );
    assert_eq!(sim.find_melee_target(me, -1), Some(Obj::Unit(near)));
    let seed = (1u32..)
        .find(|&k| {
            let mut r = sim.rng;
            r.seed = k;
            r.roll() % 5 != 0
        })
        .unwrap();
    sim.rng.seed = seed;
    sim.units[me].unit_masks2 = 0;
    sim.work(me, 0);
    assert_eq!(sim.units[me].combat.target, Some(Obj::Unit(near)));
    assert_ne!(
        sim.units[me].unit_masks2 & crate::combat::umask2::NOT_FIRING,
        0,
        "the retarget left the frame unfrozen"
    );
}

/// **The re-search's find is written over the head `ATTACK`** (item
/// 5208, `Unit::fight@005fd4d0`, `005fdf68`–`005fdfea`): whatever the
/// search's own add left at the head — a group hand-off's member search
/// names its own target — the head reads the find's `(ox, whom, uid)`.
/// Row 45's `5/235` (TI 133) on run2393's packet, tick 9706: its group's
/// add wrote `2/82` (uid 114), and `fight+0xaea`/`+0xb17` wrote the
/// find `2/40` (uid 67) over it. The write and the mark stand off under
/// `recharging`, a head that is not an `ATTACK`, and a find that is
/// `fight`'s entry pair.
///
/// Made to fail first with the write left off.
#[test]
fn the_re_search_s_find_is_written_over_the_head_attack() {
    for case in ["write", "recharging", "entry", "not an attack"] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 1, ty, Pos::new(0x4000, 0x4000));
        let added = put(&mut sim, 0, ty, Pos::new(0x4000 + 9 * 0xc0, 0x4000));
        let find = put(&mut sim, 0, ty, Pos::new(0x4000 + 2 * 0xc0, 0x4000));
        sim.units[find].uid = 67;
        sim.units[added].uid = 114;
        if case == "not an attack" {
            sim.add_move_order(
                me,
                Pos::new(0x4000, 0x5000),
                crate::orders::MoveKind::MoveTo,
                crate::orders::QueuePos::New,
                false,
            );
        } else {
            sim.add_attack_order(
                me,
                Obj::Unit(added),
                crate::orders::QueuePos::New,
                false,
                false,
            );
        }
        if case == "recharging" {
            sim.units[me].combat.recharging = 3;
        }
        let entry = if case == "entry" {
            Some((sim.units[find].index, sim.units[find].owner))
        } else {
            Some((sim.units[added].index, sim.units[added].owner))
        };
        sim.units[me].unit_masks2 = 0;
        let before = sim.units[me].orders.front().cloned();
        sim.research_retarget(me, Obj::Unit(find), entry);
        let frozen = sim.units[me].unit_masks2 & crate::combat::umask2::NOT_FIRING != 0;
        if case == "write" {
            let Some(crate::orders::Order {
                body: crate::orders::Body::Attack(a),
                ..
            }) = sim.units[me].orders.front().cloned()
            else {
                panic!("{case}: the head is an ATTACK");
            };
            assert_eq!(
                a.target,
                Some((sim.units[find].index, sim.units[find].owner, 67)),
                "{case}: the head reads the find"
            );
            assert_eq!(sim.units[me].combat.target, Some(Obj::Unit(find)), "{case}");
            assert!(frozen, "{case}: the frame is frozen");
        } else {
            assert_eq!(
                sim.units[me].orders.front().cloned(),
                before,
                "{case}: the head stands"
            );
            assert!(!frozen, "{case}: no mark");
        }
    }
}

/// **The one-in-five re-search kills the attack first** (item 1099,
/// `docs/COMBAT.md` §80): `Unit::fight@005fd4d0:413` is
/// `find_new_target(this, &who, 0)`, so with the attack gone the head
/// is the attack-move again and the search runs under its `0x20010`,
/// which halves a building. run347's `1/24` on 5161: under the attack a
/// search names the human's city, under the attack-move the scout it
/// is already attacking, and the original strikes the scout.
///
/// Made to fail with the arm searching under the attack and
/// re-pointing it in place, as it did before: the target is the
/// building.
#[test]
fn the_one_in_five_re_search_runs_under_the_attack_move() {
    let (mut sim, ty) = at_war();
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let b = sim.add_building(0, at, 0);
    sim.buildings[b].ty = Some(bt);
    sim.buildings[b].hits = 800;
    sim.buildings[b].health = 800;
    // A tenth of the cost it was written with: the search here passes
    // `ai` (difficulty 0), and the class arm's `× 10` on a building
    // (item 3615) gives it back.
    sim.buildings[b].combat = Some(Profile {
        attack: 10,
        cost: 160,
        ..Profile::default()
    });
    let me = put(&mut sim, 1, ty, Pos::new(at.x + 3 * 0xc0, at.y));
    let scout = put(&mut sim, 0, ty, Pos::new(at.x + 4 * 0xc0, at.y + 0xc0));
    sim.add_move_order(
        me,
        Pos::new(at.x - 20 * 0xc0, at.y),
        crate::orders::MoveKind::AttackTo,
        crate::orders::QueuePos::New,
        false,
    );
    sim.add_attack_order(
        me,
        Obj::Unit(scout),
        crate::orders::QueuePos::First,
        false,
        false,
    );
    // Under the attack the search takes the building; under the
    // attack-move, the scout.
    assert_eq!(sim.melee_search_flags(me), 0);
    assert_eq!(
        sim.clone().find_melee_target(me, -1),
        Some(Obj::Building(b)),
        "the attack's own search"
    );
    let mut bare = sim.clone();
    bare.kill_current_order(me);
    assert_eq!(
        bare.find_melee_target(me, -1),
        Some(Obj::Unit(scout)),
        "the attack-move's search"
    );
    let seed = (1u32..)
        .find(|&k| {
            let mut r = sim.rng;
            r.seed = k;
            r.roll() % 5 != 0
        })
        .unwrap();
    sim.rng.seed = seed;
    sim.work(me, 0);
    assert_eq!(
        sim.units[me].combat.target,
        Some(Obj::Unit(scout)),
        "the re-search searched under the attack"
    );
}

/// **A captain's attack on a building re-searches every frame**
/// (`docs/COMBAT.md` §62, `Unit::fight@005fd4d0`'s `LAB_005fddf7`,
/// `005fdeb4` → `005fdf50` → `005fdeea`). Out of its search's reach the
/// attack dies where the unit stands, and nothing walks: run177's
/// Fighter on tick 632. In reach, the search re-finds the building and
/// the chase goes on under a fresh order.
///
/// Made to fail both ways: with the arm off, the far unit keeps its
/// attack and adds a chase; with the search's answer dropped, the near
/// one loses its attack.
#[test]
fn a_captains_attack_on_a_building_re_searches_every_frame() {
    let (mut sim, ty) = at_war();
    // A soldier (`role & MILITARY`): its combat stance is its own byte,
    // not `get_combat_stance`'s STAND_GROUND default (item 2265).
    sim.tables.unit_types[ty].combat.combat_role = true;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 3,
        y_size: 3,
        ..crate::cities::build::BuildType::default()
    });
    let target_at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let b = sim.add_building(1, target_at, 0);
    sim.buildings[b].ty = Some(bt);
    sim.buildings[b].hits = 1000;
    sim.buildings[b].health = 1000;
    sim.buildings[b].combat = Some(Profile::default());
    let run = |sim: &mut Sim, from: Pos| {
        let u = put(sim, 0, ty, from);
        sim.add_attack_order(
            u,
            Obj::Building(b),
            crate::orders::QueuePos::New,
            false,
            false,
        );
        let before = sim.find_melee_target(u, -1);
        assert!(sim.valid_target(Obj::Unit(u), Obj::Building(b)));
        sim.tick();
        (u, before)
    };
    // Far: sixteen tiles off, past a human's twelve-tile idle search
    // (`UNIT_RESPOND_RANGE × 0xc0`), as run175's Fighter at its attack
    // point is at about twelve.
    let mut far = sim.clone();
    let (u, before) = run(&mut far, Pos::new(target_at.x - 16 * 0xc0, target_at.y));
    assert_eq!(before, None, "the far unit's search reaches the building");
    assert!(
        far.units[u].orders.is_empty(),
        "the far unit kept an order: {:?}",
        far.units[u].orders
    );
    // Near: eight tiles off, out of range 4 and inside the search.
    let (u, before) = run(&mut sim, Pos::new(target_at.x - 8 * 0xc0, target_at.y));
    assert_eq!(
        before,
        Some(Obj::Building(b)),
        "the near unit's search misses"
    );
    assert!(
        sim.units[u]
            .orders
            .iter()
            .any(|o| matches!(o.body, crate::orders::Body::Attack(_))),
        "the near unit lost its attack: {:?}",
        sim.units[u].orders
    );
    assert_eq!(sim.units[u].combat.target, Some(Obj::Building(b)));
}

/// **The other region's range test is the slot's, never the health's**
/// (item 5205, `docs/RECGAME.md` §79): `check_target` asks
/// `ObjectData::is_in_range@006486b0`, whose head reads `flags & 1` and
/// nothing of a building's health. Row 105's 7973: who=1's Cruiser `1/34`
/// (TI 329, sea) keeps who=7's unfinished site `7/2037`, in range across
/// the regions with no health, where this crate refused it and took
/// `7/2006`.
///
/// Made to fail by `check_target_reaches` asking `is_in_range`: the
/// search answers `None`.
#[test]
fn a_site_with_no_health_in_another_region_is_taken_in_range() {
    use crate::world::Terrain;
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.combat_role = true;
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let land = sim.world.add_region(Terrain::Land);
    let sea = sim.world.add_region(Terrain::Sea);
    for x in 0..60 {
        for y in 0..60 {
            let r = if x < 30 { land } else { sea };
            sim.world.set_region(crate::Cell::new(x, y), r);
        }
    }
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(29 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let site = sim.add_building(0, at, 0);
    sim.buildings[site].ty = Some(bt);
    sim.buildings[site].hits = 400;
    // A site: its slot stands and it has no health yet.
    sim.buildings[site].health = 0;
    sim.buildings[site].combat = Some(Profile::default());
    sim.tables.unit_types[ty].kind.domain = Domain::Sea;
    sim.tables.unit_types[ty].combat.domain = Domain::Sea;
    let ship = put(&mut sim, 1, ty, Pos::new(at.x + 3 * 0xc0, at.y));
    assert!(sim.is_in_range_struck(Obj::Unit(ship), Obj::Building(site)));
    assert!(
        !sim.is_in_range(Obj::Unit(ship), Obj::Building(site)),
        "the health-gated form is what this test separates"
    );
    assert!(sim.valid_target(Obj::Unit(ship), Obj::Building(site)));
    assert_eq!(
        sim.find_melee_target(ship, -1),
        Some(Obj::Building(site)),
        "the ship refused a site of no health in range across the regions"
    );
}

/// **`compare_target`'s range test is the slot's, never the health's**
/// (item 5264, `docs/RECGAME.md` §143): `compare_target@0064e5c0:519`–`:524`
/// calls `ObjectData::is_in_range@006486b0` itself, whose head reads
/// `flags & 1` and nothing of a building's health. Row 26's Cruiser
/// `3/209` (TI 330, sea) re-searches on 7772 with its site `2/2076` at
/// `damage` 15 over `construct_hits` 11: theirs keeps it at 20, where the
/// health term divided it by five to the floor 15 and `2/2054` won.
///
/// Made to fail by `compare_target` asking `is_in_range`: the site of no
/// health scores a fifth of the one with health, floored.
#[test]
fn a_site_with_no_health_in_range_keeps_its_whole_value() {
    let (mut sim, ty) = at_war();
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = true;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(29 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let site = sim.add_building(0, at, 0);
    sim.buildings[site].ty = Some(bt);
    sim.buildings[site].hits = 400;
    sim.buildings[site].combat = Some(Profile {
        cost: 100_000,
        ..Profile::default()
    });
    let ship = put(&mut sim, 1, ty, Pos::new(at.x + 3 * 0xc0, at.y));
    let (a, t) = (Obj::Unit(ship), Obj::Building(site));
    sim.buildings[site].health = 10;
    assert!(sim.is_in_range(a, t), "in range with health");
    let whole = sim.compare_target(a, t, true, false);
    // Struck past its built hits: the slot stands, the health is gone.
    sim.buildings[site].health = -4;
    assert!(sim.is_in_range_struck(a, t));
    assert!(
        !sim.is_in_range(a, t),
        "the health-gated form is what this test separates"
    );
    assert!(whole > 15, "the value clears the floor: {whole}");
    assert_eq!(
        sim.compare_target(a, t, true, false),
        whole,
        "a site of no health in range lost a fifth of its value"
    );
}

/// **A candidate in another region is taken only in range**
/// (`Object::check_target@00649e00`'s head, `docs/COMBAT.md` §86, item
/// 1214). East Indies 8907's shape: the computer's Caravel, idle on
/// the sea, and the human's building inland. Across the regions the
/// building out of range is refused, and in range it is taken; a
/// computer's `SIEGE` ship ignores the regions. The head's other arm:
/// a `DEFENSIVE` unit off duty with an order must reach whatever it
/// takes, in its own region too.
///
/// Made to fail by the search not asking `check_target_reaches`: the
/// first assertion names the building.
#[test]
fn a_candidate_in_another_region_is_taken_only_in_range() {
    use crate::world::Terrain;
    let (mut sim, ty) = at_war();
    // A soldier (`role & MILITARY`): its combat stance is its own byte,
    // not `get_combat_stance`'s STAND_GROUND default (item 2265).
    sim.tables.unit_types[ty].combat.combat_role = true;
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let land = sim.world.add_region(Terrain::Land);
    let sea = sim.world.add_region(Terrain::Sea);
    for x in 0..60 {
        for y in 0..60 {
            let r = if x < 30 { land } else { sea };
            sim.world.set_region(crate::Cell::new(x, y), r);
        }
    }
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(29 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let site = sim.add_building(0, at, 0);
    sim.buildings[site].ty = Some(bt);
    sim.buildings[site].hits = 400;
    sim.buildings[site].health = 400;
    sim.buildings[site].combat = Some(Profile::default());
    // A ship: the domain in the type's kind, the type's combat and the
    // unit's kind.
    sim.tables.unit_types[ty].kind.domain = Domain::Sea;
    sim.tables.unit_types[ty].combat.domain = Domain::Sea;
    let far = put(&mut sim, 1, ty, Pos::new(at.x + 10 * 0xc0, at.y));
    assert_eq!(sim.units[far].kind.domain, Domain::Sea);
    assert!(!sim.is_in_range(Obj::Unit(far), Obj::Building(site)));
    assert_eq!(
        sim.clone().find_melee_target(far, -1),
        None,
        "the ship took a building in another region out of its range"
    );
    // In range, across the regions, it is taken.
    let mut near = sim.clone();
    near.units[far].pos = Pos::new(at.x + 3 * 0xc0, at.y);
    assert!(near.is_in_range(Obj::Unit(far), Obj::Building(site)));
    assert_eq!(near.find_melee_target(far, -1), Some(Obj::Building(site)));
    // A computer's siege ship does not ask the regions.
    let mut siege = sim.clone();
    siege.tables.unit_types[ty].combat.obj_masks |= mask::SIEGE;
    // A human's siege ship asks them (`unit_masks & 0x40000`, item
    // 1254: chapter forty-four's `0/6` against `1/2007`).
    let mut human = siege.clone();
    human.cities.nation[1].human = true;
    assert_eq!(
        human.find_melee_target(far, -1),
        None,
        "a human's siege ship took a building in another region out of its range"
    );
    assert_eq!(
        siege.find_melee_target(far, -1),
        Some(Obj::Building(site)),
        "a computer's siege ship asked the regions"
    );
    // One region: the same ship takes it out of range.
    let mut one = sim.clone();
    for x in 0..60 {
        for y in 0..60 {
            one.world.set_region(crate::Cell::new(x, y), land);
        }
    }
    assert_eq!(
        one.clone().find_melee_target(far, -1),
        Some(Obj::Building(site))
    );
    // Defensive, off duty and with an order: it must reach.
    let mut guarded = one.clone();
    guarded.units[far].combat.stance = Stance::Defensive;
    // The defensive radius is the range itself, so the search is
    // handed a wider one, as `find_melee_target`'s callers may.
    let wide = 12 * 0xc0;
    assert_eq!(
        guarded.clone().find_melee_target(far, wide),
        Some(Obj::Building(site)),
        "defensive with no order is the plain search"
    );
    guarded.add_move_order(
        far,
        Pos::new(at.x + 20 * 0xc0, at.y),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::New,
        false,
    );
    assert_eq!(
        guarded.find_melee_target(far, wide),
        None,
        "a defensive unit with an order took what it cannot reach"
    );
}

/// **An attack-move's look passes over an unarmed building**
/// (`docs/COMBAT.md` §64, item 997). Great Lakes 4555's shape: an AI
/// soldier on an `ATTACK_TO` past the human's Woodcutter's Camp. Under
/// the attack-move's `0x20010` the camp is refused before it is
/// scored, and an armed building is taken; the same soldier with no
/// attack-move at its head searches with 0 and takes the camp. The
/// word itself is checked for each of `melee_search_flags`' arms.
///
/// Made to fail by `search_admits` answering true: the first
/// assertion names the camp.
#[test]
fn an_attack_move_passes_over_an_unarmed_building() {
    let (mut sim, ty) = at_war();
    // A soldier (`role & MILITARY`): its combat stance is its own byte,
    // not `get_combat_stance`'s STAND_GROUND default (item 2265).
    sim.tables.unit_types[ty].combat.combat_role = true;
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let camp = sim.add_building(0, at, 0);
    sim.buildings[camp].ty = Some(bt);
    sim.buildings[camp].hits = 800;
    sim.buildings[camp].health = 800;
    sim.buildings[camp].combat = Some(Profile::default());
    let me = put(&mut sim, 1, ty, Pos::new(at.x + 8 * 0xc0, at.y));
    let walk = |sim: &mut Sim| {
        sim.add_move_order(
            me,
            Pos::new(at.x - 20 * 0xc0, at.y),
            crate::orders::MoveKind::AttackTo,
            crate::orders::QueuePos::New,
            false,
        );
    };
    let mut moving = sim.clone();
    walk(&mut moving);
    assert_eq!(
        moving.melee_search_flags(me),
        search::ARMED | search::HALVE_NON_UNITS
    );
    assert_eq!(
        moving.find_melee_target(me, -1),
        None,
        "the attack-move took the unarmed camp"
    );
    // Idle, the same search takes it.
    assert_eq!(sim.melee_search_flags(me), 0);
    assert_eq!(sim.find_melee_target(me, -1), Some(Obj::Building(camp)));
    // An armed building is taken on the move.
    let mut armed = moving.clone();
    armed.buildings[camp].combat = Some(Profile {
        attack: 10,
        ..Profile::default()
    });
    assert_eq!(
        armed.find_melee_target(me, -1),
        Some(Obj::Building(camp)),
        "the attack-move refused an armed building"
    );
    // The word's other arms: a siege type (AI 0x20002, human 0), a
    // tank (0), and RAZE over any of them (0x20).
    let typed = |flags: u32, stance: Stance, human: bool| {
        let mut s = moving.clone();
        let mut t = s.tables.unit_types[ty].clone();
        t.cols.unit_flags = flags;
        let t = s.add_unit_type(t);
        s.units[me].ty = Some(t);
        s.units[me].combat.stance = stance;
        s.cities.nation[1].human = human;
        s.melee_search_flags(me)
    };
    assert_eq!(
        typed(uflags::FLAG_SIEGE, Stance::Aggressive, false),
        search::BUILDINGS | search::ARMED
    );
    assert_eq!(typed(uflags::FLAG_SIEGE, Stance::Aggressive, true), 0);
    assert_eq!(typed(uflags::TANK, Stance::Aggressive, false), 0);
    assert_eq!(
        typed(uflags::TANK, Stance::Raze, false),
        search::HALVE_NON_BUILDS
    );
}

/// **A computer's units-only search walks buildings too** (item 5114,
/// `docs/COMBAT.md` §33.7). `find_nearby_target@00648da0`'s computer arm
/// (`leader_flags & 4` clear, `get_diff` 0) reads `local_30 = (param_5 ==
/// 1) ? 0 : param_5` at `648fe5`–`648ff6`, so `do_move`'s chase look,
/// which asks for units alone, keeps the nearer building as its `near`.
/// Row 12's 12279: who 6's Dromon `6/25` keeps who 2's `2/2009`, 936 off,
/// where ours wrote the Transport Barge `5/46` at 1296.
///
/// Made to fail by dropping the rewrite: the first assertion names the
/// unit.
#[test]
fn a_computer_s_units_only_search_walks_buildings_too() {
    let (mut sim, ty) = at_war();
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    sim.ai.lobby.difficulty = 0;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let camp = sim.add_building(0, at, 0);
    sim.buildings[camp].ty = Some(bt);
    sim.buildings[camp].hits = 800;
    sim.buildings[camp].health = 800;
    sim.buildings[camp].combat = Some(Profile::default());
    let me = put(&mut sim, 1, ty, Pos::new(at.x + 5 * 0xc0, at.y));
    let them = put(&mut sim, 0, ty, Pos::new(at.x + 12 * 0xc0, at.y));
    let near = |mut s: Sim| {
        s.find_nearby_target_with(Obj::Unit(me), 4608, search::UNITS);
        s.units[me].near
    };
    assert_eq!(
        near(sim.clone()),
        Some(Obj::Building(camp)),
        "a computer at difficulty 0 kept its units-only word"
    );
    // Off the arm the word stands: a harder computer, and a human.
    let mut harder = sim.clone();
    harder.ai.lobby.difficulty = 1;
    assert_eq!(near(harder), Some(Obj::Unit(them)));
    let mut human = sim.clone();
    human.cities.nation[1].human = true;
    assert_eq!(near(human), Some(Obj::Unit(them)));
    // And only a word of exactly 1: `BUILDINGS` stands on the arm.
    let mut b = sim.clone();
    b.find_nearby_target_with(Obj::Unit(me), 4608, search::BUILDINGS);
    assert_eq!(b.units[me].near, Some(Obj::Building(camp)));
}

/// **A ranged chase on a building stops at the edge of its reach**
/// (`do_move@005f7b30`, the listing `5f7f27`–`5f7faa`; `docs/COMBAT.md`
/// §65). The target's vslot `+0x1c` splits the kill: a unit target is
/// asked with `is_in_range`'s `0x90` margin when the attack is not
/// mandatory, a building through `is_in_range@00648d70`, whose sixth
/// argument is 0. run347's `1/26` stops on the human's city at
/// `attack_dist` 1128 against a reach of 1158 (Great Lakes 4593).
///
/// Four arms: a building inside the reach but not inside the margin
/// kills the move; a unit at the same distance does not; an AI siege
/// type is passed over at `5f7f34`; and a building past the reach
/// keeps the chase. Made to fail on purpose by asking the building
/// with the margin again: the first arm keeps its move.
#[test]
fn a_ranged_chase_on_a_building_stops_at_the_edge_of_its_reach() {
    let (mut sim, ty) = at_war();
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let city = sim.add_building(0, at, 0);
    sim.buildings[city].ty = Some(bt);
    sim.buildings[city].hits = 800;
    sim.buildings[city].health = 800;
    sim.buildings[city].combat = Some(Profile::default());
    let foe = put(&mut sim, 0, ty, at);
    let me = put(&mut sim, 1, ty, at);
    // The reach is `4 × 0xc0 + 6`; find a spot east of the target
    // inside it but not inside the margin, for each kind of target.
    let reach = sim.max_range_of(Obj::Unit(me)) * 0xc0 + 6;
    let spot = |sim: &mut Sim, t: Obj, lo: i32, hi: i32| {
        (0..0x1000)
            .map(|dx| Pos::new(at.x + dx, at.y))
            .find(|&p| {
                sim.units[me].pos = p;
                let d = sim.attack_dist(Obj::Unit(me), t);
                (lo..=hi).contains(&d)
            })
            .expect("a spot at that distance")
    };
    let inside = spot(&mut sim, Obj::Building(city), reach - 0x8f, reach);
    let past = spot(&mut sim, Obj::Building(city), reach + 1, reach + 0x40);
    let unit_inside = spot(&mut sim, Obj::Unit(foe), reach - 0x8f, reach);
    let chase = |sim: &Sim, from: Pos, t: Obj, siege: bool| {
        let mut s = sim.clone();
        if siege {
            let mut ut = s.tables.unit_types[ty].clone();
            ut.cols.unit_flags = uflags::FLAG_SIEGE;
            let ut = s.add_unit_type(ut);
            s.units[me].ty = Some(ut);
        }
        s.units[me].pos = from;
        s.add_attack_order(me, t, crate::orders::QueuePos::First, false, true);
        s.add_move_order(
            me,
            Pos::new(at.x - 0x400, at.y),
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        assert!(!s.units[me].combat.mandatory);
        s.work(me, 0);
        s.units[me].orders.iter().any(crate::orders::Order::is_move)
    };
    assert!(
        !chase(&sim, inside, Obj::Building(city), false),
        "a building inside the reach kept the chase"
    );
    assert!(
        chase(&sim, unit_inside, Obj::Unit(foe), false),
        "a unit inside the reach but not the margin ended the chase"
    );
    assert!(
        chase(&sim, inside, Obj::Building(city), true),
        "an AI siege type stopped on the building"
    );
    assert!(
        chase(&sim, past, Obj::Building(city), false),
        "a building past the reach ended the chase"
    );
}

/// **A chase on a building holds while another unit stands in the
/// chaser's block** (`do_move@005f7b30`, `5f7f73`–`5f7f9d`: the
/// building arm's last conjunct is `Objects::find_collision(my spot,
/// o, who, 1) == 0`; `docs/COMBAT.md` §65.8). The fifth argument set
/// skips the land shortcut, so the query is the nine world cells'
/// chains at current positions, Chebyshev in unit cells against the
/// two `coll_size`s. run426's Longbowman `1/29` reaches the human's
/// city at `attack_dist` 2284 with its squad-mate `1/30` two unit
/// cells off, walks one more step, and ends the chase there (Great
/// Sahara 15586).
///
/// Three arms: a mate two cells off holds the chase; three cells off
/// ends it; gaia two cells off is not asked. Made to fail on purpose
/// by dropping the conjunct: the first arm ends its chase.
#[test]
fn a_unit_in_the_chaser_s_block_holds_its_chase_on_a_building() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 1,
            block_radius: 48,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let city = sim.add_building(0, at, 0);
    sim.buildings[city].ty = Some(bt);
    sim.buildings[city].hits = 800;
    sim.buildings[city].health = 800;
    sim.buildings[city].combat = Some(Profile::default());
    let me = put(&mut sim, 1, ty, at);
    // `put` chains a unit where it is born; the chaser is taken off
    // the chain while its spot is sought, and put back there.
    sim.chain_remove(me);
    let reach = sim.max_range_of(Obj::Unit(me)) * 0xc0 + 6;
    // A unit-cell centre east of the target, inside the reach.
    let inside = (0..0x1000)
        .map(|dx| Pos::new(at.x + dx * 48 + 24, at.y))
        .find(|&p| {
            sim.units[me].pos = p;
            let d = sim.attack_dist(Obj::Unit(me), Obj::Building(city));
            (reach - 0x8f..=reach).contains(&d)
        })
        .expect("a spot inside the reach");
    let chase = |sim: &Sim, who: Player, cells: i32| {
        let mut s = sim.clone();
        s.units[me].pos = inside;
        s.chain_add(me);
        put(&mut s, who, ty, Pos::new(inside.x, inside.y + cells * 48));
        s.add_attack_order(
            me,
            Obj::Building(city),
            crate::orders::QueuePos::First,
            false,
            true,
        );
        s.add_move_order(
            me,
            Pos::new(at.x - 0x400, at.y),
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        s.work(me, 0);
        s.units[me].orders.iter().any(crate::orders::Order::is_move)
    };
    assert!(
        chase(&sim, 1, 2),
        "a mate two unit cells off let the chase end"
    );
    assert!(
        !chase(&sim, 1, 3),
        "a mate three unit cells off held the chase"
    );
    assert!(!chase(&sim, 8, 2), "gaia in the block held the chase");
}

/// **A chase on a unit holds while another unit stands in the chaser's
/// block, too** (`do_move@005f7b30`, `5f7f11`–`5f7f2c`: the unit arm's
/// kill asks `Objects::find_collision(my spot, o, who, 1) == 0` after
/// `is_in_range`, as the building arm does; `docs/COMBAT.md` §65.8).
/// run976's Slinger `1/22` reaches the human's `0/5` at `attack_dist`
/// 986 with a mate in its block, walks on, and the Great Lakes Russian
/// word goes 6563 → 7303 (item 3342).
///
/// Three arms, as the building's: a mate two cells off holds the
/// chase; three cells off ends it; gaia two cells off is not asked.
/// Made to fail on purpose by dropping the conjunct: the first arm
/// ends its chase.
#[test]
fn a_unit_in_the_chaser_s_block_holds_its_chase_on_a_unit() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 1,
            block_radius: 48,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let foe = put(&mut sim, 0, ty, at);
    let me = put(&mut sim, 1, ty, at);
    sim.chain_remove(me);
    let reach = sim.max_range_of(Obj::Unit(me)) * 0xc0 + 6;
    // A unit-cell centre east of the target, inside the reach less the
    // non-mandatory chase's `0x90` margin.
    let inside = (0..0x1000)
        .map(|dx| Pos::new(at.x + dx * 48 + 24, at.y))
        .find(|&p| {
            sim.units[me].pos = p;
            let d = sim.attack_dist(Obj::Unit(me), Obj::Unit(foe));
            (reach - 0x8f - 0x90..=reach - 0x90).contains(&d)
        })
        .expect("a spot inside the reach");
    let chase = |sim: &Sim, who: Player, cells: i32| {
        let mut s = sim.clone();
        s.units[me].pos = inside;
        s.chain_add(me);
        put(&mut s, who, ty, Pos::new(inside.x, inside.y + cells * 48));
        s.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            false,
            false,
        );
        s.add_move_order(
            me,
            Pos::new(at.x - 0x400, at.y),
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        s.work(me, 0);
        s.units[me].orders.iter().any(crate::orders::Order::is_move)
    };
    assert!(
        chase(&sim, 1, 2),
        "a mate two unit cells off let the chase end"
    );
    assert!(
        !chase(&sim, 1, 3),
        "a mate three unit cells off held the chase"
    );
    assert!(!chase(&sim, 8, 2), "gaia in the block held the chase");
}

/// **A fleeing target re-aims the chase** (`check_target_path@005e22d0`,
/// the listing `5e24e2`–`5e2873`; `docs/COMBAT.md` §67). On the review's
/// phase, a ranged chaser whose unit target is walking away from it asks
/// whether its **walk spot** still reaches the target; when it does not,
/// the legs go and `find_attack_pos` puts a new one in front. run347's
/// `1/24` re-aims on 4616 after the citizen `0/3` (Great Lakes 4673).
///
/// Four arms: the fleeing target re-aims; a standing target, a target
/// walking toward the chaser and an off-phase frame keep the stale spot.
/// Made to fail on purpose by returning at the fall-through, as this
/// crate did: the first arm keeps its stale spot.
#[test]
fn a_fleeing_target_re_aims_the_chase_on_the_review_s_phase() {
    let (mut sim, ty) = at_war();
    let at = Pos::new(30 * 0x300 + 0x198, 30 * 0x300 + 0x198);
    let foe = put(&mut sim, 0, ty, at);
    let me = put(&mut sim, 1, ty, Pos::new(at.x + 12 * 0xc0, at.y));
    let stale = Pos::new(at.x + 10 * 0xc0, at.y);
    let away = crate::movement::find_angle(at.x - sim.units[me].pos.x, 0);
    let toward = crate::movement::find_angle(sim.units[me].pos.x - at.x, 0);
    // The review's phase: `(frame + o) % 16 == 0`.
    let on = 16 - i64::from(sim.units[me].index);
    let chase_to = |sim: &Sim, stale: Pos, heading: Option<crate::movement::Angle>, frame: i64| {
        let mut s = sim.clone();
        if let Some(h) = heading {
            s.add_move_order(
                foe,
                Pos::new(at.x - 20 * 0xc0, at.y),
                crate::orders::MoveKind::MoveTo,
                crate::orders::QueuePos::New,
                false,
            );
            s.units[foe].movement.heading = h;
        }
        s.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            false,
            true,
        );
        s.add_move_order(
            me,
            stale,
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        let before = s.units[me].orders_pos;
        s.work(me, frame);
        let after = s.units[me].orders.iter().find_map(|o| match o.body {
            crate::orders::Body::Move(m) => Some(m.dest),
            _ => None,
        });
        (before, after, s)
    };
    let chase = |sim: &Sim, heading, frame| chase_to(sim, stale, heading, frame);
    let (before, after, s) = chase(&sim, Some(away), on);
    let after = after.expect("the chase keeps a move");
    assert_ne!(
        after, before,
        "the fleeing target's chase kept its stale spot"
    );
    // A target running straight away answers `flanking(e) == 1`, so
    // `find_attack_pos` leads it (`Sim::chase_lead`, item 3789,
    // `docs/GOLDEN.md` §150.3): the new spot is ahead of the target,
    // taken outright and not tested for range against its seat.
    assert!(
        after.x < at.x && !s.is_in_range_at(Obj::Unit(me), after, Obj::Unit(foe)),
        "the new spot leads the fleeing target: {after:?} against {at:?}"
    );
    for (heading, frame, why) in [
        (None, on, "a standing target"),
        (Some(toward), on, "a target walking toward the chaser"),
        (Some(away), on + 1, "an off-phase frame"),
    ] {
        let (before, after, _) = chase(&sim, heading, frame);
        assert_eq!(after, Some(before), "{why} re-aimed the chase");
    }
    // The range is asked from the **walk spot** (`orders_x/orders_y`,
    // `5e2553`/`5e2558`), not from where the chaser stands: a spot that
    // still reaches the target keeps the chase, though the chaser, at
    // twelve tiles, is out of reach.
    let near = Pos::new(at.x + 3 * 0xc0, at.y);
    let (before, after, _) = chase_to(&sim, near, Some(away), on);
    assert_eq!(
        after,
        Some(before),
        "a walk spot in reach re-aimed the chase"
    );
}

/// **The review reads the leg's end, not a stale `orders_pos`** (item
/// 5269, `docs/RECGAME.md` §148; `Unit::work@0060d180:161`–`:168`): the
/// review takes its action by `update_action`, on the phase and before
/// the leader test, so `orders_x/orders_y` are the transit leg's end when
/// `check_target_path` asks the range from them. Row 26 of the
/// twenty-seventh's `2/7` on 8026 came out of `2/63` with `orders_pos`
/// still at the unloading point and re-moved where theirs kept its leg.
///
/// The fleeing target's chase, its leg ending in reach, with `orders_pos`
/// written back to where the chaser stands (twelve tiles, out of reach):
/// the leg stands. Made to fail on purpose by taking the action through
/// `action_of`, as this crate did: the chase re-aims from the stale point.
#[test]
fn the_review_asks_the_range_from_the_leg_s_end_not_a_stale_orders_pos() {
    let (mut sim, ty) = at_war();
    let at = Pos::new(30 * 0x300 + 0x198, 30 * 0x300 + 0x198);
    let foe = put(&mut sim, 0, ty, at);
    let me = put(&mut sim, 1, ty, Pos::new(at.x + 12 * 0xc0, at.y));
    let near = Pos::new(at.x + 3 * 0xc0, at.y);
    let away = crate::movement::find_angle(at.x - sim.units[me].pos.x, 0);
    let on = 16 - i64::from(sim.units[me].index);
    sim.add_move_order(
        foe,
        Pos::new(at.x - 20 * 0xc0, at.y),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::New,
        false,
    );
    sim.units[foe].movement.heading = away;
    sim.add_attack_order(
        me,
        Obj::Unit(foe),
        crate::orders::QueuePos::First,
        false,
        true,
    );
    sim.add_move_order(
        me,
        near,
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::First,
        false,
    );
    assert_eq!(sim.units[me].orders_pos, near, "the enqueue's own update");
    for (stale, frame, keeps, why) in [
        (sim.units[me].pos, on, true, "a stale point on the phase"),
        (near, on, true, "a fresh point on the phase"),
    ] {
        let mut s = sim.clone();
        s.units[me].orders_pos = stale;
        assert!(
            !s.is_in_range_at(Obj::Unit(me), sim.units[me].pos, Obj::Unit(foe)),
            "the chaser stands out of reach"
        );
        s.work(me, frame);
        let leg = s.units[me].orders.iter().find_map(|o| match o.body {
            crate::orders::Body::Move(m) => Some(m.dest),
            _ => None,
        });
        assert_eq!(leg == Some(near), keeps, "{why}: the leg is {leg:?}");
    }
}

/// **A dead target is re-aimed at** (`check_target_path@005e22d0`,
/// `5e2429`–`5e242e`; `docs/COMBAT.md` §76). The slot's vslot `+0x8`
/// is `SubObjectData::is_active`, and a dead target's `je 5e24e8`
/// jumps the flank triple into the same fall-through a fleeing one
/// takes: its walk spot cannot reach a corpse, so on the review's phase
/// the legs go and `find_attack_pos` aims a new one at where it fell.
/// run347's `1/13` re-aims on 5011, 5027, 5043 and 5059 at `0/2`, dead
/// since 5000 (Great Lakes 5066).
///
/// Three arms: the dead target re-aims, standing still; the same target
/// alive and standing, and the dead one off the phase, keep the stale
/// spot. Made to fail on purpose by returning for a dead target, as
/// this crate did: the first arm keeps its stale spot.
#[test]
fn a_dead_target_is_re_aimed_at_on_the_review_s_phase() {
    let (mut sim, ty) = at_war();
    let at = Pos::new(30 * 0x300 + 0x198, 30 * 0x300 + 0x198);
    let foe = put(&mut sim, 0, ty, at);
    // Past `(max_range + 8)` tiles, `find_attack_pos`' far arm, which
    // takes the sweep's spot without asking the range (a corpse is in
    // nobody's): `1/13` was some fifteen tiles out.
    let me = put(&mut sim, 1, ty, Pos::new(at.x + 16 * 0xc0, at.y));
    // Ten tiles from the chaser, so `do_move`'s dead-target arm
    // (`0x480` from the walk's own goal) leaves it standing.
    let stale = Pos::new(at.x + 6 * 0xc0, at.y + 3 * 0xc0);
    // The review's phase: `(frame + o) % 16 == 0`.
    let on = 16 - i64::from(sim.units[me].index);
    let chase = |sim: &Sim, dead: bool, frame: i64| {
        let mut s = sim.clone();
        s.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            false,
            true,
        );
        s.add_move_order(
            me,
            stale,
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        if dead {
            s.units[foe].health = 0;
        }
        let before = s.units[me].orders_pos;
        s.work(me, frame);
        let after = s.units[me].orders.iter().find_map(|o| match o.body {
            crate::orders::Body::Move(m) => Some(m.dest),
            _ => None,
        });
        (before, after)
    };
    let (before, after) = chase(&sim, true, on);
    let after = after.expect("the chase keeps a move");
    assert_ne!(after, before, "the dead target's chase kept its stale spot");
    assert!(
        crate::world::vector_dist((after.x - at.x).abs(), (after.y - at.y).abs())
            < crate::world::vector_dist((before.x - at.x).abs(), (before.y - at.y).abs()),
        "the new spot is not aimed at the corpse: {after:?}"
    );
    for (dead, frame, why) in [
        (false, on, "a living standing target"),
        (true, on + 1, "an off-phase frame"),
    ] {
        let (before, after) = chase(&sim, dead, frame);
        assert_eq!(after, Some(before), "{why} re-aimed the chase");
    }
}

/// **`do_move`'s target is the action order's, never the copy** (item
/// 5029, `docs/RECGAME.md` §24.1). `Unit::do_move@005f7b30` calls
/// `update_action` and tests the ATTACK's own `(ox, whom, uid)`
/// (`5f7eb1`–`5f7f11`); a gone target sends a walk within `0x480` of its
/// goal to `repath`. Row 91's Spy `2/132` held `1/181` on its action
/// while `combat.target` stayed `None`, and ours popped its walk on 6868
/// at `vector_dist` 1150 where theirs walked on.
///
/// Two arms, the copy cleared in both and the walk's goal three tiles
/// off: a living target keeps the walk; a dead one pops it. Made to fail
/// on purpose by reading `combat.target` again: the first arm loses its
/// walk.
#[test]
fn a_walk_over_an_attack_reads_the_order_s_target_not_the_copy() {
    let (mut sim, ty) = at_war();
    let spy = sim.add_unit_type(crate::UnitType {
        hits: 15,
        ..crate::UnitType::default()
    });
    let at = Pos::new(30 * 0x300 + 0x198, 30 * 0x300 + 0x198);
    let foe = put(&mut sim, 0, ty, at);
    let me = put(&mut sim, 1, spy, Pos::new(at.x + 20 * 0xc0, at.y));
    let goal = Pos::new(at.x + 23 * 0xc0, at.y);
    // Off the review's phase, so `check_target_path` stays out of it.
    let frame = 17 - i64::from(sim.units[me].index);
    let walk = |dead: bool| {
        let mut s = sim.clone();
        s.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            false,
            true,
        );
        s.add_move_order(
            me,
            goal,
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        s.units[me].combat.target = None;
        if dead {
            s.units[foe].health = 0;
        }
        s.work(me, frame);
        s.units[me].orders.iter().any(|o| {
            matches!(o.body, crate::orders::Body::Move(m)
                if m.kind == crate::orders::MoveKind::MoveTo && m.dest == goal)
        })
    };
    assert!(walk(false), "a living target's walk was popped");
    assert!(!walk(true), "a dead target's walk within 0x480 was kept");
}

/// **A barge's corpse is still on the map to the chase review: it was
/// inside nothing** (item 4789, `docs/RECGAME.md` §13.2).
/// `Unit::check_target_path@005e22d0` asks the target's vslot `+0xbc`,
/// `UnitData::is_on_map@0046ce30`, which is `inside_up >> 15`; the barge
/// that put its rider ashore died through `Object::close`'s on-map arm,
/// which leaves `+0x82` −1. Row 53's `1/122` (TI 133) re-aims at who=2's
/// dead Transport Barge `2/209` (TI 320) on 5511, where ours, asking the
/// `on_map` [`Sim::transport_dies`] clears, repathed and retargeted.
///
/// Two arms on the review's phase, the target dead in both: off the map
/// by `on_map` alone, inside nothing, it re-aims; inside a host, the
/// move goes. Made to fail on purpose by answering `on_map` again: the
/// first arm loses its move.
#[test]
fn a_dead_barge_inside_nothing_is_re_aimed_at_on_the_review_s_phase() {
    let (mut sim, ty) = at_war();
    let at = Pos::new(30 * 0x300 + 0x198, 30 * 0x300 + 0x198);
    let foe = put(&mut sim, 0, ty, at);
    let host = put(&mut sim, 0, ty, Pos::new(at.x, at.y + 4 * 0xc0));
    let me = put(&mut sim, 1, ty, Pos::new(at.x + 16 * 0xc0, at.y));
    let stale = Pos::new(at.x + 6 * 0xc0, at.y + 3 * 0xc0);
    let on = 16 - i64::from(sim.units[me].index);
    let chase = |inside: bool| {
        let mut s = sim.clone();
        s.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            false,
            true,
        );
        s.add_move_order(
            me,
            stale,
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        s.units[foe].health = 0;
        // What `transport_dies` leaves on a barge put ashore.
        s.units[foe].on_map = false;
        if inside {
            s.units[foe].inside_unit = Some(host);
        }
        s.work(me, on);
        s.units[me].orders.iter().find_map(|o| match o.body {
            crate::orders::Body::Move(m) => Some(m.dest),
            _ => None,
        })
    };
    let after = chase(false).expect("the corpse's chase lost its move");
    assert_ne!(after, stale, "the corpse's chase kept its stale spot");
    assert!(
        crate::world::vector_dist((after.x - at.x).abs(), (after.y - at.y).abs())
            < crate::world::vector_dist((stale.x - at.x).abs(), (stale.y - at.y).abs()),
        "the new spot is not aimed at the corpse: {after:?}"
    );
    assert_ne!(
        chase(true),
        Some(after),
        "a target inside a host was re-aimed at"
    );
}

/// **An unpacked packer takes only what it can reach, and a hit from
/// inside its minimum is dropped without a chase**
/// (`Object::find_nearby_target@00648da0`'s `local_24`, the listing
/// `64918d` and `6495c2`; `Unit::fight@005fd4d0:1051`'s packer
/// re-search; `docs/COMBAT.md` §60). run146's catapult `0/6` is the
/// diff: its idle search on 864 finds nothing inside three tiles, and
/// each hoplite that hits it after is attacked for one frame and let
/// go.
///
/// Made to fail on purpose, both ways: with the range gate read back
/// as "takes anything" the search names the foe inside the minimum;
/// with the packer re-search off the retaliation walks away to get
/// its range.
#[test]
fn an_unpacked_packer_takes_only_what_it_can_reach() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 40,
            max_range: 15,
            min_range: 3,
            recharge: 30,
            uber_size: 1,
            obj_masks: mask::SIEGE,
            siege: true,
            packs: true,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let foe_ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            uber_size: 1,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let here = Pos::new(0x4000 + 24, 0x4000 + 24);
    let me = put(&mut sim, 0, ty, here);
    sim.units[me].combat.packed = false;
    let near = put(
        &mut sim,
        1,
        foe_ty,
        Pos::new(0x4000 + 2 * 192 + 24, 0x4000 + 24),
    );
    assert_eq!(
        sim.find_melee_target(me, -1),
        None,
        "an unpacked packer's search took a foe inside its minimum"
    );
    // Packed, the same engine must reach too: a packer's combat stance
    // is `get_combat_stance`'s STAND_GROUND (`00610a30`), and
    // `local_24` is set by `stance == 2` before the packer arm is read
    // (item 2265, `docs/GOLDEN.md` §82).
    sim.units[me].combat.packed = true;
    assert_eq!(sim.find_melee_target(me, -1), None);
    sim.units[me].combat.packed = false;
    // The hit: an attack on the hitter, then on the engine's next
    // frame the attack is gone and the engine has not moved.
    sim.do_damage(
        Obj::Unit(near),
        Obj::Unit(me),
        crate::movement::Angle(0),
        false,
        1,
        false,
        false,
        10,
    );
    assert_eq!(sim.units[me].combat.target, Some(Obj::Unit(near)));
    sim.tick();
    assert!(
        sim.units[me].orders.is_empty(),
        "the engine kept an order: {:?}",
        sim.units[me].orders
    );
    assert!(
        sim.units[me].path.is_empty() && sim.units[me].movement.dest.is_none(),
        "the engine walked for its range"
    );
}

/// **A computer's packed siege engine must reach what it takes**
/// (twenty-fourth pass, group 10; A6 row 14): `local_24` and `local_5c`
/// are set before `get_army`, so with the army shortcut failed the
/// ranked search still skips an out-of-range unit. ~~A human's packed
/// engine, and the EASIEST computer's, take it untested.~~ They skip it
/// too, through the stance: a packer reads `get_combat_stance`'s
/// STAND_GROUND, and `stance == 2` sets `local_24` for every packer
/// (item 2265, `docs/GOLDEN.md` §82).
#[test]
fn a_packed_computer_siege_engine_skips_what_it_cannot_reach() {
    for (case, human, difficulty, want) in [
        ("computer", false, 5, false),
        ("human", true, 5, false),
        ("easiest", false, 0, false),
    ] {
        let (mut sim, foe_ty) = at_war();
        sim.cities.nation[0].human = human;
        sim.ai.lobby.difficulty = difficulty;
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 40,
                max_range: 4,
                uber_size: 1,
                siege: true,
                packs: true,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        let at = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, ty, at);
        sim.units[me].combat.packed = true;
        let foe = put(&mut sim, 1, foe_ty, Pos::new(at.x + 10 * 192, at.y));
        assert!(!sim.is_in_range(Obj::Unit(me), Obj::Unit(foe)));
        assert_eq!(
            sim.find_nearby_target(Obj::Unit(me), 0).is_some(),
            want,
            "{case}"
        );
    }
}

/// **An aircraft takes no aircraft it cannot reach** (item 650,
/// `docs/COMBAT.md` §61), on run168's two types. A Bomber (`FLY_HIGH`
/// 0, no `ANTI_AIR`) is refused a plane by `valid_target`'s air ladder,
/// because a plane with no air order flies high. A Fighter (`ANTI_AIR`,
/// seven tiles) may take the Bomber, but its search refuses one eight
/// tiles off through `poor_target`'s plane arm, and takes it at three.
/// A land rifleman (`FLY_HIGH` 0) is refused a plane too, and an
/// anti-aircraft gun is not.
///
/// Made to fail on purpose, both ways. With the ladder read back the
/// Bomber's `valid_target` is true. With the plane arm off the Fighter's
/// search names the Bomber at eight tiles.
#[test]
fn an_aircraft_takes_no_aircraft_it_cannot_reach() {
    let (mut sim, _) = at_war();
    let plane = |attack, max_range, fly_low, masks| crate::UnitType {
        hits: 100,
        combat: Profile {
            attack,
            max_range,
            fly_high: 0,
            fly_low,
            uber_size: 1,
            obj_masks: mask::AIR | masks,
            domain: Domain::Air,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    };
    let fighter_ty = sim.add_unit_type(plane(450, 7, 25, mask::ANTI_AIR));
    let bomber_ty = sim.add_unit_type(plane(430, 3, 10, mask::EXPLOSIVE));
    let ground = |max_range, fly_high, fly_low, masks| crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 200,
            max_range,
            fly_high,
            fly_low,
            uber_size: 1,
            obj_masks: masks,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    };
    let rifle_ty = sim.add_unit_type(ground(8, 0, 20, mask::GUN));
    let flak_ty = sim.add_unit_type(ground(14, 50, 90, mask::ANTI_AIR));
    let y = 0x4000 + 96;
    let fighter = put(&mut sim, 0, fighter_ty, Pos::new(0x4000 + 96, y));
    let bomber = put(&mut sim, 1, bomber_ty, Pos::new(0x4000 + 96 + 8 * 192, y));
    let (f, b) = (Obj::Unit(fighter), Obj::Unit(bomber));
    assert!(!sim.valid_target(b, f), "the Bomber may take a plane");
    assert!(
        sim.valid_target(f, b),
        "the Fighter may not take the Bomber"
    );
    assert_eq!(sim.find_melee_target(bomber, -1), None);
    assert_eq!(
        sim.find_melee_target(fighter, -1),
        None,
        "the Fighter's search took a plane beyond its reach"
    );
    let near = put(&mut sim, 1, bomber_ty, Pos::new(0x4000 + 96, y - 3 * 192));
    assert_eq!(sim.find_melee_target(fighter, -1), Some(Obj::Unit(near)));
    let rifle = put(&mut sim, 0, rifle_ty, Pos::new(0x4000 + 96, y + 192));
    let flak = put(&mut sim, 0, flak_ty, Pos::new(0x4000 + 96, y + 384));
    assert!(!sim.valid_target(Obj::Unit(rifle), b));
    assert!(sim.valid_target(Obj::Unit(flak), b));
}

/// **A Stealth Bomber is no ground searcher's target** (item 5271,
/// `docs/RECGAME.md` §150; `valid_target_const@006472c0`'s `is(0x132)`
/// arm at `0064756b`): an air target of the Stealth Bomber's line is
/// refused to a searcher whose domain is not air and that cannot carry
/// aircraft, a building as a unit. The same searchers take a Bomber, and
/// a Fighter takes the Stealth Bomber. Row 26's SAM Installation `1/2054`
/// (type 525) passes over the Stealth Bomber `5/165` (TI 306) on run2480's
/// 22747.
#[test]
fn a_stealth_bomber_is_no_ground_searcher_s_target() {
    let (mut sim, _) = at_war();
    let plane = |attack, max_range, fly_low, masks| crate::UnitType {
        hits: 100,
        combat: Profile {
            attack,
            max_range,
            fly_high: 0,
            fly_low,
            uber_size: 1,
            obj_masks: mask::AIR | masks,
            domain: Domain::Air,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    };
    let fighter_ty = sim.add_unit_type(plane(450, 7, 25, mask::ANTI_AIR));
    let bomber_ty = sim.add_unit_type(plane(430, 3, 10, mask::EXPLOSIVE));
    let stealth_ty = sim.add_unit_type(plane(430, 3, 10, mask::EXPLOSIVE));
    // The Stealth Bomber's line, set past `add_unit_type`: the fixture's
    // tech table is empty, and the type's own tree index answers
    // `is(0x132, 0)` on its first test.
    sim.tables.unit_types[stealth_ty].tree = Some(crate::air::STEALTHBOMBER);
    let flak_ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 200,
            max_range: 14,
            fly_high: 50,
            fly_low: 90,
            uber_size: 1,
            obj_masks: mask::ANTI_AIR,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let at = |x| Pos::new(0x4000 + x, 0x4000 + 96);
    let sam = sim.add_building(0, at(0), 1);
    sim.buildings[sam].combat = Some(Profile {
        attack: 200,
        max_range: 14,
        fly_high: 50,
        fly_low: 90,
        obj_masks: mask::ANTI_AIR,
        domain: Domain::Land,
        ..Profile::default()
    });
    let askers = [
        ("the SAM", Obj::Building(sam)),
        ("the flak", Obj::Unit(put(&mut sim, 0, flak_ty, at(0x40)))),
        (
            "the Fighter",
            Obj::Unit(put(&mut sim, 0, fighter_ty, at(0x80))),
        ),
    ];
    let stealth = Obj::Unit(put(&mut sim, 1, stealth_ty, at(0x300)));
    let bomber = Obj::Unit(put(&mut sim, 1, bomber_ty, at(0x340)));
    let takes = |a| [stealth, bomber].map(|t| sim.valid_target_const(a, t));
    assert_eq!(takes(askers[0].1), [false, true], "{}", askers[0].0);
    assert_eq!(takes(askers[1].1), [false, true], "{}", askers[1].0);
    assert_eq!(takes(askers[2].1), [true, true], "{}", askers[2].0);
}

/// **A plane strafing within `0x900` of its target flies low, and a
/// `FLY_LOW` Bomber may take it** (item 4007, `docs/GOLDEN.md` §194;
/// `ObjectData::valid_target_const@006472c0`'s ladder asks the target's own
/// `UnitData::is_flying_high@0060a310`). Chapter 134's Bomber `1/6` takes the
/// Fighter `0/12` that strafes it, from 900 off, on 969. The Fighter at 2304
/// off flies high again, and the Bomber is refused.
///
/// Made to fail on purpose: with `high` read back as "every plane", the
/// Bomber's `valid_target` on the strafing Fighter is false.
#[test]
fn a_bomber_takes_a_fighter_strafing_it_low() {
    let (mut sim, _) = at_war();
    let plane = |attack, max_range, fly_low, masks| crate::UnitType {
        hits: 100,
        combat: Profile {
            attack,
            max_range,
            fly_high: 0,
            fly_low,
            uber_size: 1,
            obj_masks: mask::AIR | masks,
            domain: Domain::Air,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    };
    let fighter_ty = sim.add_unit_type(plane(450, 7, 25, mask::ANTI_AIR));
    let bomber_ty = sim.add_unit_type(plane(430, 3, 10, mask::EXPLOSIVE));
    let y = 0x4000 + 96;
    let bomber = put(&mut sim, 1, bomber_ty, Pos::new(0x4000 + 96, y));
    let fighter = put(&mut sim, 0, fighter_ty, Pos::new(0x4000 + 96 + 900, y));
    let (f, b) = (Obj::Unit(fighter), Obj::Unit(bomber));
    assert!(
        !sim.valid_target(b, f),
        "a Fighter with no order flies high"
    );
    sim.units[fighter].orders.push_back(crate::orders::Order {
        flags: 0,
        body: crate::orders::Body::Strafe(crate::orders::StrafeOrder {
            target: Some(b),
            mandatory: false,
            home: None,
            cruising_alt: crate::orders::CRUISING_ALT,
            sharp_turn: 0,
            returning: false,
            at: None,
            cleared_uid: None,
        }),
    });
    assert!(sim.is_flying_low(fighter));
    assert!(
        sim.valid_target(b, f),
        "the Bomber may not take the Fighter strafing it low"
    );
    // The two `low` arms, each a searcher or target with `FLY_LOW` 0: a
    // gun that reaches only high (`FLY_HIGH` 50) is refused the low Fighter,
    // and a gun that reaches both is refused a strafing plane that can be
    // struck only high.
    let ground = |fly_high, fly_low| crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 200,
            max_range: 10,
            fly_high,
            fly_low,
            uber_size: 1,
            obj_masks: mask::GUN,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    };
    let (high_ty, both_ty) = (
        sim.add_unit_type(ground(50, 0)),
        sim.add_unit_type(ground(50, 20)),
    );
    let high_gun = put(&mut sim, 1, high_ty, Pos::new(0x4000 + 96, y + 192));
    let both_gun = put(&mut sim, 1, both_ty, Pos::new(0x4000 + 96, y + 384));
    assert!(
        !sim.valid_target(Obj::Unit(high_gun), f),
        "a gun that reaches only high took the low Fighter"
    );
    let high_only_ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 450,
            max_range: 7,
            fly_high: 30,
            fly_low: 0,
            uber_size: 1,
            obj_masks: mask::AIR,
            domain: Domain::Air,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let high_only = put(
        &mut sim,
        0,
        high_only_ty,
        Pos::new(0x4000 + 96 + 900, y + 384),
    );
    let h = Obj::Unit(high_only);
    assert!(
        sim.valid_target(Obj::Unit(both_gun), h),
        "a plane flying high"
    );
    let strafe = sim.units[fighter].orders[0].clone();
    sim.units[high_only].orders.push_back(strafe);
    assert!(
        !sim.valid_target(Obj::Unit(both_gun), h),
        "a plane struck only high was taken flying low"
    );
    sim.units[fighter].pos = Pos::new(0x4000 + 96 + 0x900, y);
    assert!(
        !sim.valid_target(b, f),
        "the Bomber took the Fighter flying high"
    );
}

/// The flee arm's `else`: a **combat** unit still retaliates, which
/// is the row item 464's restructure could have swallowed. Its gate
/// is `is_worker || is_idle`, and a soldier standing idle passes the
/// second half — so what keeps it out of the flight is the first
/// clause, `(CIVILIAN && max_range == 0) || attack == 0`.
#[test]
fn a_hit_soldier_retaliates_where_a_citizen_flees() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x4100, 0x4000));
    sim.do_damage(
        Obj::Unit(foe),
        Obj::Unit(me),
        crate::movement::Angle(0),
        false,
        1,
        false,
        false,
        10,
    );
    assert_eq!(
        sim.units[me].combat.target,
        Some(Obj::Unit(foe)),
        "an idle soldier answers the hit with an attack, not a flight"
    );
}

/// **A saboteur struck mid-cast loses half its clock to a stranger
/// only** (`Unit::target_opportunity@005fffc0`, `600534`..`60056e`,
/// item 3739, `docs/AI.md` §366.2): a unit whose action is a Sabotage
/// cast (`0x280`) halves `spell_time` when the attacker's `who` and
/// `o` both differ from the cast's target's, and otherwise answers
/// nothing. Any other craft answers nothing either way, and no cast
/// is ever answered with an attack or a flight.
///
/// Made to fail with the arm's `&&` written `||` (the stranger of the
/// target's own player kept its clock).
#[test]
fn a_saboteur_struck_mid_cast_halves_its_clock_only_for_a_stranger() {
    use crate::orders::QueuePos;
    let clock = |spell: i32, target_owner: u8, target_index: i16| {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
        let mark = put(&mut sim, target_owner, ty, Pos::new(0x4400, 0x4000));
        let foe = put(&mut sim, 1, ty, Pos::new(0x4100, 0x4000));
        sim.units[mark].index = target_index;
        sim.units[foe].index = 7;
        let at = sim.units[me].pos;
        sim.add_cast_order_on(me, spell, Some(Obj::Unit(mark)), at, QueuePos::New, true);
        sim.units[me].spell_time = 9;
        let before = sim.units[me].orders.clone();
        sim.target_opportunity(me, Obj::Unit(foe), 10);
        assert_eq!(
            sim.units[me].orders, before,
            "a cast is never answered with an order"
        );
        assert_eq!(sim.units[me].combat.target, None);
        sim.units[me].spell_time
    };
    assert_eq!(
        clock(0x280, 0, 3),
        4,
        "another player's unit, another number: halved"
    );
    assert_eq!(clock(0x280, 1, 3), 9, "the target's own player: kept");
    assert_eq!(clock(0x280, 0, 7), 9, "the attacker's own number: kept");
    assert_eq!(clock(0x281, 0, 3), 9, "the Sniper's cast: kept");
}

/// **A busy unit answers a hit only on duty** (item 1040,
/// `docs/COMBAT.md` §70): `Unit::target_opportunity`'s `600863`
/// returns for a unit that holds any order and is not
/// `Unit::on_duty@005fff70` — a combat-role type whose activity is an
/// `ATTACK_TO`, a patrol, a `GUARD` or a group attack or patrol. Great
/// Lakes' `0/4`, a citizen walking to its drop site under its
/// `GATHER`, took `1/24`'s stone on 4779 and kept walking; this crate
/// had it turn on the Slinger.
///
/// Made to fail first with the gate removed: the walker answered.
#[test]
fn a_busy_unit_answers_a_hit_only_on_duty() {
    use crate::orders::{MoveKind, QueuePos};
    let answer = |role: bool, kind: Option<MoveKind>| {
        let (mut sim, ty) = at_war();
        sim.tables.unit_types[ty].combat.combat_role = role;
        let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
        let foe = put(&mut sim, 1, ty, Pos::new(0x4100, 0x4000));
        if let Some(k) = kind {
            sim.add_move_order(me, Pos::new(0x2000, 0x4000), k, QueuePos::First, false);
        }
        let before = sim.units[me].orders.clone();
        sim.target_opportunity(me, Obj::Unit(foe), 10);
        let answered = sim.units[me].combat.target == Some(Obj::Unit(foe));
        assert_eq!(
            answered,
            sim.units[me].orders != before,
            "an answer is an order, and silence leaves the list alone"
        );
        answered
    };
    assert!(!answer(false, Some(MoveKind::MoveTo)), "a walker");
    assert!(
        !answer(true, Some(MoveKind::MoveTo)),
        "a soldier on a plain move is not on duty"
    );
    assert!(
        answer(true, Some(MoveKind::AttackTo)),
        "a soldier on an attack-move is"
    );
    assert!(
        !answer(false, Some(MoveKind::AttackTo)),
        "on duty asks the combat role first"
    );
    assert!(
        answer(false, None),
        "an idle unit answers whatever its role"
    );
}

/// **A ground attack is a unit's activity, and off duty** (item 5037,
/// `docs/RECGAME.md` §24.2): `UnitData::get_activity@00608370` walks past
/// orders that answer `UnitOrder::is_move_attack@0047ff00`, and
/// `AttackGroundOrder::vftable@00b49f1c` answers 0 to both its slots
/// (`0041bff0`, `xor eax,eax; ret`). Row 131's Rocket Artillery `2/108`
/// (TI 273), an `ATTACK_GROUND` over its army's `GROUP_ATTACK_TO`, struck by
/// `1/137` on 4469, adds no `ATTACK` in theirs.
///
/// Made to fail first with `AttackGround` back in `is_move_attack`: the
/// gunner answered.
#[test]
fn a_ground_attack_is_the_activity_and_takes_the_unit_off_duty() {
    use crate::orders::{AttackGroundOrder, Body, MoveKind, Order, QueuePos};
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.combat_role = true;
    let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x4100, 0x4000));
    sim.add_move_order(
        me,
        Pos::new(0x2000, 0x4000),
        MoveKind::AttackTo,
        QueuePos::First,
        false,
    );
    assert!(sim.on_duty(me), "an attack-move alone is on duty");
    sim.units[me].orders.push_front(Order {
        flags: 0x80,
        body: Body::AttackGround(AttackGroundOrder {
            at: Pos::new(0x4800, 0x4000),
            sea: false,
            attack_unit: 1,
        }),
    });
    assert!(!sim.on_duty(me), "a ground attack over it is the activity");
    let before = sim.units[me].orders.clone();
    sim.target_opportunity(me, Obj::Unit(foe), 10);
    assert_eq!(sim.units[me].orders, before, "the gunner does not answer");
}

/// **The hit's answer goes in front whatever the list holds** (item 5037,
/// `docs/RECGAME.md` §24.2): `Unit::target_opportunity@005fffc0`'s last
/// line is `add_attack_order(ox, who, QUEUE_FIRST, 0, 0)` under a stance
/// not 5, and neither it nor `Unit::add_attack_order@005e5410` asks
/// whether an `ATTACK` is already queued. Row 131's Assault Infantry
/// `1/100` (TI 104), an `ATTACK_TO` over an `ATTACK` on `2/29`, struck by
/// `2/76` on 4241, holds nineteen orders in theirs, the new `ATTACK` first.
///
/// Made to fail first with the old tail (a queued attack only re-aimed).
#[test]
fn a_hit_pushes_an_attack_in_front_of_a_queued_one() {
    use crate::orders::{Body, MoveKind, QueuePos};
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.combat_role = true;
    let me = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000));
    let old = put(&mut sim, 1, ty, Pos::new(0x5000, 0x4000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x4100, 0x4000));
    // Row 131's shape: `ATTACK_TO`s over and under the queued `ATTACK`, so
    // the activity is the last `ATTACK_TO` and the unit is on duty.
    sim.add_move_order(
        me,
        Pos::new(0x2000, 0x4000),
        MoveKind::AttackTo,
        QueuePos::First,
        true,
    );
    sim.add_attack_order(me, Obj::Unit(old), QueuePos::First, false, false);
    // The action, as row 131's `ATTACK_TO`s are (`flags` 5).
    sim.add_move_order(
        me,
        Pos::new(0x2000, 0x4000),
        MoveKind::AttackTo,
        QueuePos::First,
        true,
    );
    let n = sim.units[me].orders.len();
    sim.target_opportunity(me, Obj::Unit(foe), 10);
    assert_eq!(sim.units[me].orders.len(), n + 1, "one order added");
    let attack = |k: usize| match sim.units[me].orders[k].body {
        Body::Attack(a) => a.target.map(|(o, who, _)| (o, who)),
        _ => None,
    };
    let id = |u: usize| Some((sim.units[u].index, sim.units[u].owner));
    assert_eq!(attack(0), id(foe), "the new attack is in front");
    assert_eq!(attack(2), id(old), "the queued one stays, one further down");
}

/// **A dead target outlives its order by the reload** —
/// `docs/ORDERS.md` §7.12, and the arm is `Unit::fight@005fd4d0:102`
/// returning before `:196`'s `Object::valid_target`.
/// `Unit::do_attack@005f1b80` asks nothing about the target for a
/// unit whose type has `attack` (both of its aliveness tests sit
/// under `ptype->attack == 0`), so a recharging attacker whose target
/// has just died keeps the order, and drops it on the frame the
/// reload reaches nought — never before.
///
/// Made to fail on purpose, both ways: with the validity test back in
/// front of the reload gate the order dies on the **first** frame;
/// with [`Sim::forget`] clearing `mandatory` again — which is the
/// order's own field, `TargetOrder +0x1c`, and not the dead object's
/// — a HOLD_FIRE attacker returns at `do_attack`'s stance arm and the
/// order never dies at all.
///
/// **And the target itself outlives the object too** (item 502,
/// `docs/COMBAT.md` §43.3): `Sim::forget` no longer clears it, which
/// is what run112's three bowmen say — their `ATTACKORDER` carries the
/// dead `1/8` for twelve blocks. So the first assertion below is the
/// opposite of what it was, and the reload's twelve frames are now
/// twelve frames of a **named** dead target rather than of nothing.
///
/// run100's own measurement is the six raiders of Great Lakes blocks
/// 10231–10239, each dropping on its own `recharging` clock: `1/42`
/// on 10231, `1/28` on 10233, `1/27` on 10239.
#[test]
fn a_recharging_attacker_keeps_a_dead_target_s_order_until_the_reload_ends() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    // HOLD_FIRE and mandatory, which is run100's raiders exactly: the
    // stance arm is what the cleared `mandatory` used to reach.
    sim.units[me].combat.stance = Stance::HoldFire;
    sim.add_attack_order(
        me,
        Obj::Unit(foe),
        crate::orders::QueuePos::First,
        true,
        false,
    );
    sim.units[me].combat.recharging = 3;
    sim.units[foe].health = 0;
    sim.forget(Obj::Unit(foe));
    assert_eq!(
        sim.units[me].combat.target,
        Some(Obj::Unit(foe)),
        "the dead target is kept until the next use asks about it"
    );
    assert!(
        sim.units[me].combat.mandatory,
        "the order's own `mandatory` outlives the object it named"
    );
    // `Unit::process` counts the reload down before `work`.
    for f in 0..2 {
        sim.units[me].combat.recharging -= 1;
        sim.work(me, f);
        assert_eq!(
            sim.units[me].orders.len(),
            1,
            "frame {f}: the order died while `recharging` was {}",
            sim.units[me].combat.recharging
        );
    }
    sim.units[me].combat.recharging -= 1;
    sim.work(me, 2);
    assert!(
        sim.units[me].orders.is_empty(),
        "the order outlived the reload: {:?}",
        sim.units[me].orders
    );
    // **No freeze mark**, and the reason is the condition rather than
    // the arm (§44.1). This unit reached `Unit::fight`'s
    // invalid-target branch, but it is HOLD_FIRE, so the search
    // returns nothing, so no attack order goes back in front — and
    // `unit_masks2 |= 0x10` is downstream of `order_type() == ATTACK`
    // *after* the search. A unit that finds nothing has nothing to be
    // "still ordered" under.
    assert_eq!(sim.units[me].unit_masks2, 0);
}

/// **The search budget keeps a dead target's order a frame** (item
/// 3598, `docs/AI.md` §318.3). `Unit::fight@005fd4d0`'s invalid-target
/// arm, `LAB_005fdb9e`: with the unit's `waiting` below 5 and its
/// leader's invalid targets past ten this frame, it marks the unit
/// frozen, adds 2 to `waiting` and returns, searching nothing and
/// counting nothing. run1241b's Phalanx `1/116` is the witness: who=1
/// reads `retargets 11` on block 6718, and the Phalanx `waiting 2`,
/// `unit_masks2 16` and its `ATTACKORDER` on the dead `0/12`, which it
/// drops on the next frame with `waiting` 1. At ten, the order drops at
/// once.
#[test]
fn the_search_budget_keeps_a_dead_target_s_order_a_frame() {
    for count in [10, 11] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
        let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
        sim.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            false,
            false,
        );
        sim.units[foe].health = 0;
        sim.forget(Obj::Unit(foe));
        sim.combat.retargets[0] = count;
        sim.work(me, 0);
        if count == 10 {
            assert!(sim.units[me].orders.is_empty(), "at ten, no budget");
            assert_eq!(sim.units[me].waiting, 0);
            assert_eq!(sim.combat.retargets[0], 11, "the search is counted");
            continue;
        }
        assert_eq!(sim.units[me].orders.len(), 1, "past ten the order stands");
        assert_eq!(sim.units[me].waiting, 2);
        assert_eq!(sim.combat.retargets[0], 11, "nothing is counted");
        assert_ne!(
            sim.units[me].unit_masks2 & combat::umask2::NOT_FIRING,
            0,
            "the frozen mark"
        );
        // The next frame: `Unit::process` takes one off, the leader's
        // count starts again, and the order drops.
        sim.units[me].waiting -= 1;
        sim.combat.retargets[0] = 0;
        sim.work(me, 1);
        assert!(
            sim.units[me].orders.is_empty(),
            "{:?}",
            sim.units[me].orders
        );
        assert_eq!(sim.units[me].waiting, 1);
    }
}

/// **A mandatory attack on a dead figure takes its squad's captain, in
/// the same order** (item 4002, `docs/GOLDEN.md` §191; `Unit::fight@
/// 005fd4d0:300`–`:335`). The dead middle figure's `o_up` walks, after
/// the relink, to the squad's head, and the attack names it with its
/// `ever_in_range` and `new_ord` untouched and a chase over it — run1545's
/// `1/14` on 810. A plain attack drops the order to the search instead.
#[test]
fn a_mandatory_attack_on_a_dead_figure_takes_its_squad_s_captain() {
    for mandatory in [true, false] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
        let [a, b, c] = [0x2000, 0x2030, 0x2060].map(|x| put(&mut sim, 1, ty, Pos::new(x, 0x1000)));
        for (f, up, down) in [
            (a, None, Some(b)),
            (b, Some(a), Some(c)),
            (c, Some(b), None),
        ] {
            sim.units[f].captain = up.is_none();
            sim.units[f].o_up = up;
            sim.units[f].o_down = down;
            sim.units[f].combat.captain = i32::from(sim.units[a].index);
        }
        sim.add_attack_order(
            me,
            Obj::Unit(b),
            crate::orders::QueuePos::First,
            mandatory,
            false,
        );
        if let Some(crate::orders::Order {
            body: crate::orders::Body::Attack(x),
            ..
        }) = sim.units[me].orders.front_mut()
        {
            x.ever_in_range = true;
            x.new_ord = false;
        }
        sim.units[b].health = 0;
        sim.relink_squad(b);
        sim.forget(Obj::Unit(b));
        sim.work(me, 0);
        let attack = sim.units[me].orders.iter().find_map(|o| match o.body {
            crate::orders::Body::Attack(x) => Some(x),
            _ => None,
        });
        if !mandatory {
            // `LAB_005fdb9e`: the order goes and the search adds a
            // fresh one or none; it is never the old order retargeted.
            assert!(
                attack.is_none_or(|x| x.new_ord && !x.ever_in_range),
                "the old order kept: {attack:?}"
            );
            continue;
        }
        let attack = attack.expect("the mandatory order stands");
        assert_eq!(sim.units[me].combat.target, Some(Obj::Unit(a)), "the head");
        assert!(
            attack.ever_in_range && !attack.new_ord,
            "the same order: {attack:?}"
        );
        assert!(sim.units[me].combat.mandatory, "still mandatory");
        assert!(
            matches!(
                sim.units[me].orders.front().map(|o| &o.body),
                Some(crate::orders::Body::Move(_))
            ),
            "the re-entered work's chase: {:?}",
            sim.units[me].orders
        );
    }
}

/// **An emplaced weapon drops a dead target's order at once, reload or
/// not** (item 3540, `docs/ORDERS.md` §7.12). `Unit::fight@005fd4d0:
/// 94`–`102`: the type's `unit_flags2 & 1` (the machine gun and
/// flamethrower lineages) and an invalid target set `local_1c`, which
/// walks past the reload gate to `:196`'s kill. run1184's Flamethrowers
/// `1/84` and `1/129` drop their attack on the dead building `0/2004`
/// with `recharging` 23 and 12. The same unit without the bit keeps
/// the order, as §7.12's raiders do. Made to fail on purpose by
/// clearing the latch.
#[test]
fn an_emplaced_weapon_drops_a_dead_target_s_order_while_recharging() {
    for emplaced in [true, false] {
        let (mut sim, ty) = at_war();
        if emplaced {
            sim.tables.unit_types[ty].cols.unit_flags2 |= crate::ai::ai_load::uflags2::EMPLACED;
        }
        let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
        let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
        sim.units[me].combat.stance = Stance::HoldFire;
        sim.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            true,
            false,
        );
        sim.units[me].combat.recharging = 12;
        sim.units[foe].health = 0;
        sim.forget(Obj::Unit(foe));
        sim.units[me].combat.recharging -= 1;
        sim.work(me, 0);
        assert_eq!(
            sim.units[me].orders.is_empty(),
            emplaced,
            "emplaced {emplaced}: {:?}",
            sim.units[me].orders
        );
    }
}

/// **An emplaced weapon whose order carries the re-entry flag walks past
/// the reload gate on a live target** (item 4632, `docs/RECGAME.md`
/// §13.5). `Unit::fight@005fd4d0:92`-`100`: the latch is clear only when
/// the target is valid **and** the head order's `flags & 0x10` is clear,
/// so a gun-line type (`unit_flags2 & 1`) whose order carries
/// `FIGHT_REENTRY` falls through to `LAB_005fd648`'s cell-centre snap
/// while recharging. Row 133's Flamethrower `1/115` on 2439: `recharging`
/// 30, attack `flags` 16, and theirs turns at its target where ours stood.
/// Without the bit, or without the flag, the unit returns at the gate
/// where it stands.
#[test]
fn an_emplaced_weapon_with_the_re_entry_flag_walks_past_the_reload_gate() {
    for (emplaced, reentry) in [(true, true), (true, false), (false, true), (false, false)] {
        let (mut sim, ty) = at_war();
        if emplaced {
            sim.tables.unit_types[ty].cols.unit_flags2 |= crate::ai::ai_load::uflags2::EMPLACED;
        }
        let here = Pos::new(0x1000, 0x1000);
        let me = put(&mut sim, 0, ty, here);
        let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
        sim.units[me].combat.stance = Stance::HoldFire;
        sim.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            true,
            false,
        );
        if reentry {
            sim.units[me].orders.front_mut().expect("the attack").flags |=
                crate::orders::flag::FIGHT_REENTRY;
        }
        sim.units[me].combat.recharging = 12;
        sim.work(me, 0);
        let snapped = sim.units[me].pos != here;
        assert_eq!(
            snapped,
            emplaced && reentry,
            "emplaced {emplaced}, re-entry {reentry}: at {:?}",
            sim.units[me].pos
        );
    }
}

/// **A recharging melee unit with no order steps nothing**:
/// `Unit::work@0060d180:79-86`'s gate returns for a non-`ATTACK` unit
/// with `recharging` (`+0xae`) above nought and no range (`+0x1fc`)
/// when it has **no order** as well as when its order lacks the action
/// bit, so it reaches neither `do_idle` nor `check_idle` (`idle`,
/// `+0xb0`, stays 0) until the countdown ends. The battery word 13054
/// (`docs/AI.md` §245): the Knight `1/65` ends its `ATTACK_TO` at
/// `recharging` 21 and stands orderless at `idle` 0 in the original.
/// Made to fail on purpose by restoring the gate's `Some(order)` test.
#[test]
fn a_recharging_melee_unit_with_no_order_does_not_idle() {
    let (mut sim, _) = at_war();
    let melee = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 0,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, melee, Pos::new(0x1000, 0x1000));
    let _foe = put(&mut sim, 1, melee, Pos::new(0x1100, 0x1000));
    sim.units[me].combat.recharging = 2;
    sim.work(me, 1);
    assert_eq!(
        sim.units[me].idle, 0,
        "a recharging melee unit does not idle"
    );
    assert!(sim.units[me].orders.is_empty(), "and takes no order");
    sim.units[me].combat.recharging = 0;
    sim.work(me, 2);
    assert_eq!(sim.units[me].idle, 1, "the countdown over, it idles");
}

/// **A move whose action's target has died is only re-pathed when
/// the walk is nearly over** (item 487, `docs/ORDERS.md` §20).
///
/// `do_move@005f7b30`'s `action->type == 10` block falls out of the
/// valid-target arm when the object is gone, and what it does then is
/// `005f8221`-`005f825d`:
///
/// ```text
/// vector_dist(|x − move.x|, |y − move.y|)   ; the order's own dest
/// cmp eax, 0x480 / jg   → the planner
/// test $0x10, 0x2b4(ptype) / jne → the planner   ; a sea transport
/// call Unit::repath
/// ```
///
/// `MoveOrder +0x4`/`+0x8` are `x`/`y` by the type record, so the
/// distance is to where the unit was walking. Inside `0x480` the walk
/// is pointless and the transit legs are popped; beyond it the unit
/// keeps the order and plans, dead target and all. This crate popped
/// them at any distance, which is what stood run100's `1/29` still
/// 28,000 units from home for the length of its reload.
///
/// Both arms are asserted, and the gate was made to fail on purpose
/// by taking the distance test out again — which kills the far move
/// on its first frame.
#[test]
fn a_dead_target_s_move_is_repathed_only_within_0x480_of_its_destination() {
    for (name, dest, survives) in [
        ("near", Pos::new(0x1000 + 0x400, 0x1000), false),
        ("far", Pos::new(0x1000 + 0x4000, 0x1000), true),
    ] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
        let foe = put(&mut sim, 1, ty, dest);
        // The attack is the **action** under the move, which is the
        // only shape the block reads.
        sim.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            true,
            true,
        );
        sim.add_move_order(
            me,
            dest,
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::First,
            false,
        );
        assert_eq!(
            sim.units[me].orders.len(),
            2,
            "{name}: the move and its action"
        );
        sim.units[foe].health = 0;
        sim.forget(Obj::Unit(foe));
        sim.work(me, 0);
        assert_eq!(
            sim.units[me]
                .orders
                .iter()
                .any(crate::orders::Order::is_move),
            survives,
            "{name}: the move at {dest:?} should {} have survived: {:?}",
            if survives { "" } else { "not" },
            sim.units[me].orders
        );
    }
}

/// **A squad member never searches: it mirrors its captain.**
/// `Unit::think@005f6e40`'s first statement, above every gate in the
/// function (`docs/COMBAT.md` §21) — a non-captain reads its captain's
/// **action**, and takes that target if the action is an ATTACK order
/// (`get_type() == 10`) on something it can validly attack.
///
/// Three arms, each made to fail on purpose:
///
/// - the captain holding an ATTACK order hands it down;
/// - a captain whose action is a **move** hands nothing down — the
///   `get_type() != 10` return, and the member keeps whatever it had;
/// - a member whose `valid_target` fails on the captain's target takes
///   nothing either, which is the only one of the five returns the
///   golden record cannot see.
///
/// The captain itself is never mirrored: `captain_mirror` is a no-op on
/// it, because `Unit::think` reaches the rest of the function instead.
#[test]
fn a_squad_member_mirrors_its_captain_s_attack_order() {
    let (mut sim, ty) = at_war();
    let cap = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let sub = put(&mut sim, 0, ty, Pos::new(0x1030, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    sim.units[sub].captain = false;
    sim.units[sub].o_up = Some(cap);
    sim.units[cap].o_down = Some(sub);
    // Nothing to mirror while the captain is idle.
    sim.captain_mirror(sub);
    assert_eq!(sim.units[sub].combat.target, None);
    // The captain takes an attack order; the member takes the same one.
    sim.add_attack_order(
        cap,
        Obj::Unit(foe),
        crate::orders::QueuePos::New,
        false,
        false,
    );
    sim.captain_mirror(sub);
    assert_eq!(
        sim.units[sub].combat.target,
        Some(Obj::Unit(foe)),
        "the member is handed the captain's target"
    );
    // **A captain walking to its chase point still hands the target
    // down**: `get_action` skips the leading transit moves, so the
    // ATTACK order under them is still what is read.
    sim.add_move_order(
        cap,
        Pos::new(0x1080, 0x1000),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::First,
        false,
    );
    sim.units[sub].combat.target = None;
    sim.captain_mirror(sub);
    assert_eq!(
        sim.units[sub].combat.target,
        Some(Obj::Unit(foe)),
        "the action is the attack under the transit move"
    );
    // A captain whose **action** is a move hands nothing down — the
    // `get_type() != 10` return, taken with the target still on the
    // captain, so it is the order's kind that refuses and not a
    // missing target.
    sim.add_move_order(
        cap,
        Pos::new(0x1200, 0x1000),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::First,
        true,
    );
    sim.units[sub].combat.target = None;
    sim.captain_mirror(sub);
    assert_eq!(
        (sim.units[cap].combat.target, sim.units[sub].combat.target),
        (Some(Obj::Unit(foe)), None),
        "`get_type() != 10` returns before the target is read"
    );
    // And the **member's own** `valid_target` is what is tested: an
    // ally target passes for nobody, and this is the one of the five
    // returns the golden record cannot see.
    let (mut sim, ty) = at_war();
    let cap = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let sub = put(&mut sim, 0, ty, Pos::new(0x1030, 0x1000));
    let friend = put(&mut sim, 0, ty, Pos::new(0x1100, 0x1000));
    sim.units[sub].captain = false;
    sim.units[sub].o_up = Some(cap);
    sim.units[cap].o_down = Some(sub);
    sim.add_attack_order(
        cap,
        Obj::Unit(friend),
        crate::orders::QueuePos::New,
        false,
        false,
    );
    assert!(!sim.valid_target(Obj::Unit(sub), Obj::Unit(friend)));
    sim.captain_mirror(sub);
    assert_eq!(sim.units[sub].combat.target, None);
    // A captain mirrors nothing — the arm is `!is_captain` only, and
    // `squad_captain` answers the unit itself for one.
    sim.captain_mirror(cap);
    assert_eq!(sim.units[cap].combat.target, Some(Obj::Unit(friend)));
}

/// **The member's mirror takes the captain's `uid` as the captain's order
/// holds it** (item 4877, the ledger's A-1 "the S4 uid comes from the
/// object"): `Unit::fight@005fd4d0:187`–`:189` writes the order's `+8`
/// and `+0xc` from the captain's pair and `+0x10` from the captain's
/// order (`local_28.value + 0x10`), never from the object now holding the
/// number. run1857b's packet: `fight` on the follower `3/122` (TI 99)
/// under its captain `3/121`'s `ATTACK 0/33` writes uid 247, and with the
/// captain's `+0x10` poked to `0x1234` it writes `0x1234` while `0/33`'s
/// own `+0x30` still reads 247.
#[test]
fn a_squad_member_mirrors_its_captain_s_attack_uid_verbatim() {
    use crate::orders::{Body, QueuePos};
    let (mut sim, ty) = at_war();
    let cap = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let sub = put(&mut sim, 0, ty, Pos::new(0x1030, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1060, 0x1000));
    let other = put(&mut sim, 1, ty, Pos::new(0x1000, 0x1060));
    sim.units[sub].captain = false;
    sim.units[sub].o_up = Some(cap);
    sim.units[cap].o_down = Some(sub);
    sim.units[sub].combat.captain = i32::from(sim.units[cap].index);
    sim.add_attack_order(cap, Obj::Unit(foe), QueuePos::New, false, false);
    const STALE: u16 = 0x1234;
    assert_ne!(sim.units[foe].uid, STALE);
    for o in &mut sim.units[cap].orders {
        if let Body::Attack(a) = &mut o.body {
            a.target = a.target.map(|(ox, whom, _)| (ox, whom, STALE));
        }
    }
    sim.add_attack_order(sub, Obj::Unit(other), QueuePos::New, false, true);
    sim.do_attack_fight(sub, 100);
    let held = sim.units[sub].orders.iter().find_map(|o| match o.body {
        Body::Attack(a) => a.target,
        _ => None,
    });
    assert_eq!(
        held,
        Some((sim.units[foe].index, 1, STALE)),
        "the member's order takes the captain's uid, not the object's"
    );
}

/// **A reloading two-mode attacker takes no lost-target mark** (item
/// 4877, the ledger's A-1 "the lost-target mark ignores `recharging`"):
/// `Unit::fight@005fd4d0`'s `LAB_005fdb9e` tail is `order_type() ==
/// ATTACK`, then `recharging != 0 && !latch` returns before `unit_masks2
/// |= 0x10`. A melee-and-ranged type (`unit_flags & 0x400`) walks past
/// the reload gate while it reloads, so it reaches that tail with
/// `recharging` standing. run1857b's packet, the follower `3/122` (TI 99)
/// with its type's `0x400` poked on, its order's uid poked stale and its
/// `collide_frame` past the mirror: `recharging` 22 leaves `+0x6c` at 0
/// under the `ATTACK` its search adds, and `recharging` 0 sets `0x10`.
#[test]
fn a_reloading_two_mode_attacker_takes_no_lost_target_mark() {
    use crate::orders::{Body, QueuePos};
    for recharging in [0u8, 20] {
        let (mut sim, ty) = at_war();
        sim.tables.unit_types[ty].cols.unit_flags |= crate::ai::ai_load::uflags::MELEE_AND_RANGED;
        let me = put(&mut sim, 1, ty, Pos::new(0x4000, 0x4000));
        let dead = put(&mut sim, 0, ty, Pos::new(0x4000 + 0xc0, 0x4000));
        let foe = put(&mut sim, 0, ty, Pos::new(0x4000, 0x4000 + 0x180));
        sim.add_attack_order(me, Obj::Unit(dead), QueuePos::New, false, true);
        sim.units[dead].health = 0;
        sim.units[me].combat.recharging = recharging;
        sim.units[me].unit_masks2 = 0;
        sim.do_attack_fight(me, 100);
        assert!(
            sim.units[me]
                .orders
                .iter()
                .any(|o| matches!(o.body, Body::Attack(a) if a.target.map(|t| t.0) == Some(sim.units[foe].index))),
            "recharging {recharging}: the search puts an ATTACK back"
        );
        assert_eq!(
            sim.units[me].unit_masks2 & combat::umask2::NOT_FIRING != 0,
            recharging == 0,
            "recharging {recharging}: the mark"
        );
    }
}

/// And with the table the size a real lobby gives it — two — asking the
/// question at all is what took the first fuzzed seed down. Both
/// accessors are total now (`Sim::is_ally`).
#[test]
fn the_diplomacy_accessors_are_total_past_the_table() {
    let (sim, _) = at_war();
    assert_eq!(sim.leaders.at_war.len(), 2);
    assert!(!sim.is_enemy(0, PLAYER_SLOTS));
    assert!(!sim.is_ally(0, PLAYER_SLOTS));
    assert!(!sim.is_enemy(PLAYER_SLOTS, 0));
    assert!(!sim.is_ally(PLAYER_SLOTS, 0));
    // Reflexivity survives it.
    assert!(sim.is_ally(PLAYER_SLOTS, PLAYER_SLOTS));
}

/// `Ammo::check_hit@00678d90` is an `ObjectsData::find_unit`, whose
/// leader loop runs eight slots. So an arrow that comes down on top of a
/// sheep passes through it.
#[test]
fn an_arrow_never_lands_on_gaia() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let landing = Pos::new(0x1400, 0x1000);
    let sheep = put(&mut sim, PLAYER_SLOTS, ty, landing);
    let ammo = combat::Projectile {
        left: None,
        shooter: Obj::Unit(me),
        owner: 0,
        target: None,
        launch: sim.units[me].pos,
        landing,
        cur_time: 0,
        total_time: 1,
        accuracy: 100,
        angle: crate::movement::Angle(0),
        splash_area: 0,
        num_guys: 1,
        rolling: false,
        missed: false,
        harmless: false,
        air: false,
        sz: 0,
        ez: 0,
        v1z: crate::num::single::Single::ZERO,
        slot: 0,
        graphic: Default::default(),
        flame: false,
        punctures: false,
        spent: false,
        crash: None,
        spline: None,
        gpiece: -1,
    };
    assert_eq!(sim.check_hit(&ammo), None);
    // The same arrow does find a player's unit standing there.
    let foe = put(&mut sim, 1, ty, landing);
    assert_eq!(sim.check_hit(&ammo), Some(Obj::Unit(foe)));
    assert!(sim.units[sheep].is_gaia());
}

/// **A round with no target that comes down between two units takes the
/// last of the tie** (item 4668, `docs/RECGAME.md` §14.4):
/// `Ammo::check_hit@00678d90`'s `ObjectsData::find_unit@0065ca80` keeps a
/// candidate on `<=` against the running best (`65cf44`, `65cd2f`). run1834's
/// 3032: who=1's Elite Javelineers `1/72`'s round, its Pikeman gone, lands
/// 144 from both Light Cavalry `1/66` and `1/83`, one cell, and theirs
/// strikes `1/83`, the later on the cell's chain. Under nine units the walk
/// is the lists in `o` order, so the later index; at nine or more it is the
/// cell's chain from its head, newest first, so the one chained first.
#[test]
fn a_round_between_two_units_strikes_the_last_of_the_tie_in_find_unit_s_walk() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            target_size: 200,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, ty, Pos::new(0x200, 0x200));
    let landing = Pos::new(768 * 5 + 384, 768 * 5 + 384);
    let first = put(&mut sim, 1, ty, Pos::new(landing.x - 144, landing.y));
    let later = put(&mut sim, 1, ty, Pos::new(landing.x + 144, landing.y));
    let ammo = round(&sim, me, None, landing, 0);
    assert!(sim.total_units() < crate::ai::ai_place::circle().radius[1]);
    assert_eq!(
        sim.check_hit(&ammo),
        Some(Obj::Unit(later)),
        "the list walk: the later by `o`"
    );
    // Six more far off: nine units, and the walk is the cells'.
    for k in 0..6 {
        put(&mut sim, 0, ty, Pos::new(0x200 + 768 * k, 768 * 40));
    }
    assert!(sim.total_units() >= crate::ai::ai_place::circle().radius[1]);
    assert_eq!(sim.cell_chain(landing.cell()), vec![later, first]);
    assert_eq!(
        sim.check_hit(&ammo),
        Some(Obj::Unit(first)),
        "the circle walk: the last on the cell's chain"
    );
}
/// **A round with no target that comes down on a building strikes it
/// as its own target** (item 1077, `docs/COMBAT.md` §73). run371's
/// V2: `whom −1`, landing at (13834, 14969) on who=1's Barracks
/// `1/2006` at (13824, 14976), a 5×5 footprint, with no unit within two
/// tiles. `Ammo::check_hit@00678d90` finds no unit and then
/// `find_building_at` on the landing's tile, so the splash arm's walk
/// hits the Barracks with `splash` 0: the same damage as a round aimed
/// at it, where a fringe takes `SPLASH_PERCENT` of it. A landing one
/// tile past the footprint finds nothing.
///
/// Made to fail by the tile-against-point comparison this replaced:
/// `check_hit` answers `None` and the Barracks takes the fringe's 400.
#[test]
fn a_round_with_no_target_strikes_the_building_it_lands_on() {
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.attack = 150;
    sim.tables.unit_types[ty].combat.splash_area = 1;
    sim.tables.unit_types[ty].combat.splash_percent = 25;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 5,
        y_size: 5,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(13824, 14976);
    let b = sim.add_building(1, at, 0);
    sim.buildings[b].ty = Some(bt);
    sim.buildings[b].hits = 1200;
    sim.buildings[b].health = 1200;
    sim.buildings[b].combat = Some(Profile::default());
    let me = put(&mut sim, 0, ty, Pos::new(9974, 12347));
    let ammo = combat::Projectile {
        left: None,
        shooter: Obj::Unit(me),
        owner: 0,
        target: None,
        launch: Pos::new(9974, 12347),
        landing: Pos::new(13834, 14969),
        cur_time: 120,
        total_time: 120,
        accuracy: 228,
        angle: crate::movement::Angle(0),
        splash_area: 1,
        num_guys: 1,
        rolling: false,
        missed: false,
        harmless: false,
        air: false,
        sz: 466,
        ez: 78,
        v1z: crate::num::single::Single::ZERO,
        slot: 0,
        graphic: Default::default(),
        flame: false,
        punctures: false,
        spent: false,
        crash: None,
        spline: None,
        gpiece: -1,
    };
    assert_eq!(sim.check_hit(&ammo), Some(Obj::Building(b)));
    // The same round aimed at the Barracks, beside it.
    let mut aimed = sim.clone();
    aimed.land(
        combat::Projectile {
            target: Some(Obj::Building(b)),
            ..ammo
        },
        2820,
    );
    sim.land(ammo, 2820);
    assert!(
        sim.buildings[b].health < 1200,
        "the Barracks was not struck"
    );
    assert_eq!(
        sim.buildings[b].health, aimed.buildings[b].health,
        "struck as a fringe, not as the round's own target"
    );
    // One tile past the footprint's east edge: nothing.
    let corner = sim.tile_corner(bt, at);
    let past = Pos::new((corner.x + 5) * 0xc0 + 0x60, 14969);
    assert_eq!(
        sim.check_hit(&combat::Projectile {
            landing: past,
            ..ammo
        }),
        None
    );
}

/// **A round that misses comes down on a city at its ceiling and
/// strikes it** (item 3539, `docs/AI.md` §303). `find_building_at`'s
/// candidate is two flag reads (vslots `0xc` and `0x4c`, flags `& 1`
/// and `& 4`) and nothing about hit points: run1171's Light Tank `1/28`,
/// whose round of 4434 lost its target in flight, comes down on 4443 on
/// the tile of Napata `0/2000`, reduced on 4341 to `health` 0, and
/// theirs strikes it and spends no puncture draws. An unfinished
/// building (`flags & 4` clear) is still refused, and the round
/// punctures the ground.
///
/// Made to fail by [`Sim::active`] in `building_under`: `check_hit`
/// answers `None` and the landing spends the puncture's two draws.
#[test]
fn a_missed_round_strikes_a_city_at_its_ceiling() {
    let (mut sim, ty) = at_war();
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 7,
        y_size: 7,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(6240, 7008);
    let b = sim.add_building(0, at, 0);
    sim.buildings[b].ty = Some(bt);
    sim.buildings[b].hits = 1200;
    sim.buildings[b].health = 0;
    sim.buildings[b].combat = Some(Profile::default());
    let me = put(&mut sim, 1, ty, Pos::new(7272, 10200));
    let ammo = combat::Projectile {
        left: None,
        shooter: Obj::Unit(me),
        owner: 1,
        target: None,
        launch: Pos::new(7218, 10078),
        landing: Pos::new(6818, 6488),
        cur_time: 10,
        total_time: 10,
        accuracy: 250,
        angle: crate::movement::Angle(0),
        splash_area: 0,
        num_guys: 1,
        rolling: true,
        missed: true,
        harmless: false,
        air: false,
        sz: 0,
        ez: 0,
        v1z: crate::num::single::Single::ZERO,
        slot: 0,
        graphic: Default::default(),
        flame: false,
        punctures: false,
        spent: false,
        crash: None,
        spline: None,
        gpiece: -1,
    };
    assert!(
        !sim.active(Obj::Building(b)),
        "the target search refuses it"
    );
    assert_eq!(sim.check_hit(&ammo), Some(Obj::Building(b)));
    let sites = |s: &mut Sim| {
        s.trace.trace_phases = true;
        s.trace.phase_marks.clear();
        s.land(ammo, 4443);
        s.trace
            .phase_marks
            .iter()
            .map(|(m, _)| m.clone())
            .collect::<Vec<_>>()
    };
    let struck = sites(&mut sim.clone());
    assert!(
        !struck.iter().any(|m| m == SITE_PUNCTURE_X),
        "no puncture draws: {struck:?}"
    );
    // A site not yet finished is no candidate: the round punctures.
    sim.buildings[b].active = false;
    assert_eq!(sim.check_hit(&ammo), None);
    assert_eq!(
        sites(&mut sim),
        [SITE_PUNCTURE_X, SITE_PUNCTURE_Y],
        "the puncture's two draws"
    );
}

/// **A round that comes down on its own shooter punctures the ground**
/// (item 4749, `docs/COMBAT.md` §39.4): `Ammo::do_damage@00678060:98`–
/// `:100` takes the puncture arm when the pair `check_hit` left is −1 *or
/// the shooter's own*, so the round spends both draws and is stuck in its
/// slot with that pair. run1847's 4091: who=1's Village `1/2013` drops its
/// round at `2/78` inside its own footprint, and theirs prints the slot
/// as `flags 1`, `whom 1 ox 2013`, `cur_time` 0 on 4092, the Village
/// unhurt. The same round on a foe's building strikes it and draws
/// nothing.
///
/// Made to fail with the shooter's pair striking (`land` returning on it,
/// as before): no draw, and the round closed.
#[test]
fn a_round_on_its_own_shooter_punctures_the_ground_and_sticks() {
    let (mut sim, ty) = at_war();
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 7,
        y_size: 7,
        ..crate::cities::build::BuildType::default()
    });
    let village = |sim: &mut Sim, who: Player| {
        let b = sim.add_building(who, Pos::new(12384, 13920), 0);
        sim.buildings[b].ty = Some(bt);
        sim.buildings[b].hits = 1200;
        sim.buildings[b].health = 1200;
        sim.buildings[b].combat = Some(Profile {
            attack: 15,
            ..Profile::default()
        });
        b
    };
    let b = village(&mut sim, 1);
    let foe = put(&mut sim, 0, ty, Pos::new(13248, 14304));
    let round = |b: usize, owner: Player| combat::Projectile {
        left: None,
        shooter: Obj::Building(b),
        owner,
        target: Some(Obj::Unit(foe)),
        launch: Pos::new(12372, 13679),
        landing: Pos::new(12789, 14190),
        cur_time: 0,
        total_time: 1,
        accuracy: 300,
        angle: crate::movement::Angle(0),
        splash_area: 0,
        num_guys: 0,
        rolling: false,
        missed: false,
        harmless: false,
        air: false,
        sz: 450,
        ez: 253,
        v1z: crate::num::single::Single::ZERO,
        slot: 1,
        graphic: Default::default(),
        flame: false,
        punctures: true,
        spent: false,
        crash: None,
        spline: None,
        gpiece: -1,
    };
    let p = round(b, 1);
    assert!(!sim.hit_target(&p), "the Archer is off the landing");
    assert_eq!(
        sim.check_hit(&p),
        Some(Obj::Building(b)),
        "its own footprint"
    );
    let mut stuck = sim.clone();
    stuck.trace.trace_phases = true;
    stuck.add_ammo(p);
    stuck.process_projectiles(4091);
    let marks: Vec<_> = stuck
        .trace
        .phase_marks
        .iter()
        .map(|(m, _)| m.clone())
        .collect();
    assert_eq!(
        marks,
        [SITE_PUNCTURE_X, SITE_PUNCTURE_Y],
        "the puncture's two draws"
    );
    let q = *stuck.combat.projectiles.first().expect("the spent round");
    assert!(q.spent && q.cur_time == 0, "flags 1, clock reset");
    assert_eq!(q.target, Some(Obj::Building(b)), "check_hit's pair stays");
    assert_eq!(stuck.buildings[b].health, 1200, "the Village unhurt");
    let line = stuck.checksum_ammo().expect("the ammo line");
    assert_eq!(line.ranges[0].bytes, [1], "flags");
    let body = &line.ranges[1].bytes;
    let word = |k: usize| i32::from_le_bytes(body[3 + 4 * k..7 + 4 * k].try_into().unwrap());
    assert_eq!(
        (word(16), word(17)),
        (1, i32::from(stuck.buildings[b].index)),
        "whom, ox"
    );
    // The control: the same round from a foe's building, landing on this
    // one, strikes it and spends nothing.
    let other = village(&mut sim, 0);
    sim.buildings[other].pos = Pos::new(20000, 20000);
    sim.trace.trace_phases = true;
    sim.add_ammo(round(other, 0));
    sim.process_projectiles(4091);
    let marks: Vec<_> = sim
        .trace
        .phase_marks
        .iter()
        .map(|(m, _)| m.clone())
        .collect();
    assert!(
        !marks
            .iter()
            .any(|m| m == SITE_PUNCTURE_X || m == SITE_PUNCTURE_Y),
        "no puncture draw: {marks:?}"
    );
    assert!(sim.combat.projectiles.is_empty(), "closed");
    assert!(sim.buildings[b].health < 1200, "struck");
}

/// **The shield closes a missile's round in its holder's land**
/// (item 1078, `Ammo::do_damage@00678060`'s `678337`..`67845d`):
/// run390's V2b came down on who=1's Barracks `1/2007` on 3169, in a
/// cell of who=1's, after `tech who=1 missile_shield on`, and the
/// Barracks stood at damage 0. The same round with the shield unheld,
/// or in a cell no one owns, strikes it. Made to fail with the close
/// dropped (the Barracks struck).
#[test]
fn the_shield_closes_a_missile_s_round_in_its_holder_s_land() {
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.attack = 150;
    sim.tables.unit_types[ty].combat.splash_area = 1;
    sim.tables.unit_types[ty].combat.splash_percent = 25;
    sim.tables.unit_types[ty].combat.obj_masks |= mask::MISSILE;
    let bt = sim.add_build_type(crate::cities::build::BuildType {
        x_size: 5,
        y_size: 5,
        ..crate::cities::build::BuildType::default()
    });
    let at = Pos::new(13824, 14976);
    let b = sim.add_building(1, at, 0);
    sim.buildings[b].ty = Some(bt);
    sim.buildings[b].hits = 1200;
    sim.buildings[b].health = 1200;
    sim.buildings[b].combat = Some(Profile::default());
    let me = put(&mut sim, 0, ty, Pos::new(9974, 12347));
    let ammo = combat::Projectile {
        left: None,
        shooter: Obj::Unit(me),
        owner: 0,
        target: None,
        launch: Pos::new(9974, 12347),
        landing: Pos::new(13834, 14969),
        cur_time: 120,
        total_time: 120,
        accuracy: 228,
        angle: crate::movement::Angle(0),
        splash_area: 1,
        num_guys: 1,
        rolling: false,
        missed: false,
        harmless: false,
        air: false,
        sz: 466,
        ez: 78,
        v1z: crate::num::single::Single::ZERO,
        slot: 0,
        graphic: Default::default(),
        flame: false,
        punctures: false,
        spent: false,
        crash: None,
        spline: None,
        gpiece: -1,
    };
    let mut tree = sim.tables.tech_tree.clone();
    let shield = tree.types.len();
    tree.types.push(crate::tech::TypeDef::new(
        "Missile Shield",
        crate::tech::Kind::Final,
    ));
    tree.roles.missile_defense_preq = Some(shield);
    sim.set_tech_tree(tree);
    for p in &mut sim.tech {
        p.tech.resize(shield + 1, false);
    }
    sim.tech[1].tech[shield] = true;
    let cell = ammo.landing.cell();
    let mut unowned = sim.clone();
    unowned
        .world
        .set_owner(cell, crate::world::Owner::None, crate::world::Owner::None);
    sim.world.set_owner(
        cell,
        crate::world::Owner::Player(1),
        crate::world::Owner::None,
    );
    let mut unheld = sim.clone();
    unheld.tech[1].tech[shield] = false;
    sim.land(ammo, 3169);
    assert_eq!(sim.buildings[b].health, 1200, "closed under the shield");
    unheld.land(ammo, 3169);
    assert!(
        unheld.buildings[b].health < 1200,
        "struck with the shield unheld"
    );
    unowned.land(ammo, 3169);
    assert!(
        unowned.buildings[b].health < 1200,
        "struck in no one's land"
    );
}

/// **The tie goes to the cell's chain head, not to the lowest object
/// number** (§12.2, §32.1) — chapter two's own geometry, which is the
/// case that separates the two orders.
///
/// `0/9` at `(888, 8376)` looks at three identical hoplites on one
/// world cell. Two of them tie exactly: `attack_dist` 1459 and 1468,
/// nine units apart on a score that divides by `0xc0`, so both land
/// in the same bucket and `compare_target` returns the same value for
/// two undamaged figures of one type. The keep test is strictly
/// greater on both sides, so the winner is whichever the scan reached
/// first — and `Object::add_to_world` pushes on the **head**, so the
/// chain reaches the newest. run112's `ATTACKORDER` on all three
/// slingers reads `ox 8 whom 1`.
///
/// Made to fail on purpose by scanning `(0..units.len())` instead of
/// [`crate::Sim::cell_chain`] — the pick is then `1/6`, which is the
/// answer this crate gave for six items.
#[test]
fn a_tied_target_goes_to_the_cell_chain_s_head() {
    use crate::combat::Profile;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let mut kind = |max_range: i32| {
        sim.add_unit_type(crate::UnitType {
            hits: 120,
            combat: Profile {
                attack: 15,
                max_range,
                uber_size: 1,
                block_radius: 48,
                big_radius: 48,
                combat_role: true,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    let slinger = kind(6);
    let hoplite = kind(0);
    let put = |sim: &mut crate::Sim, who: crate::Player, ty: usize, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 120);
        u.ty = Some(ty);
        u.on_map = true;
        let h = sim.add_unit(u);
        sim.units[h].orders_pos = p;
        h
    };
    let a9 = put(&mut sim, 0, slinger, Pos::new(888, 8376));
    // Block 622's three, in the dump's own order — so the chain, which
    // is newest first, is `1/8, 1/7, 1/6`.
    let b6 = put(&mut sim, 1, hoplite, Pos::new(2424, 7800));
    let b7 = put(&mut sim, 1, hoplite, Pos::new(2568, 7800));
    let b8 = put(&mut sim, 1, hoplite, Pos::new(2472, 7944));
    // **Anti-vacuity, and it is the whole point of the fixture.** The
    // three must sit on one cell — otherwise the ring order decides
    // and the chain never gets asked — and two of them must tie.
    let cell = sim.units[b6].pos.cell();
    assert_eq!(
        (sim.units[b7].pos.cell(), sim.units[b8].pos.cell()),
        (cell, cell),
        "the three hoplites are not on one world cell"
    );
    assert_eq!(
        sim.cell_chain(cell),
        vec![b8, b7, b6],
        "`chain_add` no longer pushes on the head"
    );
    let me = Obj::Unit(a9);
    let bucket = |sim: &crate::Sim, t: usize| (sim.attack_dist(me, Obj::Unit(t)) + 8 * 0x30) / 0xc0;
    assert_eq!(
        (bucket(&sim, b6), bucket(&sim, b8), bucket(&sim, b7)),
        (9, 9, 10),
        "`1/6` and `1/8` no longer tie, or `1/7` no longer fails to"
    );
    assert_eq!(
        sim.find_nearby_target(me, 4608),
        Some(Obj::Unit(b8)),
        "the tie went to the lowest object number instead of the \
             cell chain's head"
    );
}

/// **A cell's building is met in its place on the chain, above the
/// ten-unit stop** (item 5050, `docs/RECGAME.md` §24.2.4;
/// `Object::find_nearby_target@00648da0` walks `WData::down` and each
/// object's `down`, buildings among the units). Row 131's 8718: who 1's
/// `1/236` loses its target and searches; who 2's `2/2067` heads cell
/// (22, 29) above the Anti-Tank Missiles `2/248` and `2/17` (TI 141), and
/// `2/17` is the search's eleventh unit. Theirs scores the building before the stop and takes it
/// (`near_o` 2067); ours walked a cell's units before its buildings and
/// stopped first. Here ten enemies stand in the first cell of ring 1, and
/// the last cell holds one more unit under a building threaded after it,
/// nearer the searcher than any of them. Made to fail with the units'
/// chain and the cell's buildings appended after it restored.
#[test]
fn a_building_heading_its_cell_is_met_before_the_ten_unit_stop() {
    let (mut sim, ty) = at_war();
    // A unit worth something: `compare_target` starts from `cost × 4`, and
    // the stop needs a winner (`best`) as well as eleven units.
    sim.tables.unit_types[ty].combat.cost = 50;
    // And one that reaches every candidate here, so none is skipped by the
    // range gate before it is counted.
    sim.tables.unit_types[ty].combat.max_range = 12;
    let c = UNITS_PER_CELL;
    let me = put(&mut sim, 0, ty, Pos::new(10 * c + c / 2, 10 * c + c / 2));
    // Ring 1's first cell, (9, 9), at its far corner: ten units, so the
    // eleventh unit anywhere later ends the rings once it is scored.
    for k in 0..10 {
        put(&mut sim, 1, ty, Pos::new(9 * c + 10 + 8 * k, 9 * c + 10));
    }
    // Ring 1's last cell, (11, 11): the unit first, the building after
    // it, so the building heads the chain, at the corner nearest the
    // searcher.
    let last = put(&mut sim, 1, ty, Pos::new(12 * c - 10, 12 * c - 10));
    let b = sim.add_building(1, Pos::new(11 * c + 10, 11 * c + 10), 0);
    sim.buildings[b].started = true;
    sim.buildings[b].active = true;
    sim.buildings[b].combat = Some(Profile {
        x_size: 1,
        y_size: 1,
        ..Profile::default()
    });
    sim.buildings[b].health = 500;
    let cell = crate::Cell::new(11, 11);
    assert_eq!(
        sim.object_chain(cell),
        vec![Obj::Building(b), Obj::Unit(last)],
        "the building no longer heads its cell"
    );
    assert!(sim.valid_target(Obj::Unit(me), Obj::Building(b)));
    assert!(
        sim.compare_target(Obj::Unit(me), Obj::Unit(last), false, false) > 0,
        "a unit scores nothing, so the ten-unit stop never fires"
    );
    let _ = sim.find_nearby_target(Obj::Unit(me), 4608);
    assert_eq!(
        sim.units[me].near,
        Some(Obj::Building(b)),
        "the search stopped on the cell's eleventh unit before its \
             building: the cell's units were walked ahead of the chain"
    );
}

/// A shot with nothing to home on, from `launch` to `landing` over
/// `total` frames, leaving at height `sz` and aimed at `ez`.
fn shot(me: usize, launch: Pos, landing: Pos, total: i32, sz: i32, ez: i32) -> combat::Projectile {
    combat::Projectile {
        left: None,
        shooter: Obj::Unit(me),
        owner: 0,
        target: None,
        launch,
        landing,
        cur_time: 0,
        total_time: total,
        accuracy: 100,
        angle: Angle(0),
        splash_area: 0,
        num_guys: 1,
        rolling: true,
        missed: false,
        harmless: false,
        air: false,
        sz,
        ez,
        v1z: combat::arc_v1z(sz, ez, total),
        slot: 0,
        graphic: Default::default(),
        flame: false,
        punctures: false,
        spent: false,
        crash: None,
        spline: None,
        gpiece: -1,
    }
}

/// `Objects::add_ammo`'s lowest free slot, and `Objects::inc_time`'s
/// walk in slot order (`docs/COMBAT.md` §46.4): a landing frees its
/// slot without reordering the rest, and the next shot fired takes the
/// freed one and is stepped first.
#[test]
fn the_pool_takes_the_lowest_free_slot_and_steps_in_slot_order() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let (a, b) = (Pos::new(0x1000, 0x1000), Pos::new(0x1400, 0x1000));
    let mut p = shot(me, a, b, 1, 0, 0);
    p.rolling = false;
    sim.add_ammo(p);
    sim.add_ammo(shot(me, a, b, 5, 0, 0));
    sim.add_ammo(shot(me, a, b, 6, 0, 0));
    let slots = |s: &Sim| {
        s.combat
            .projectiles
            .iter()
            .map(|p| (p.slot, p.total_time))
            .collect::<Vec<_>>()
    };
    assert_eq!(slots(&sim), vec![(0, 1), (1, 5), (2, 6)]);
    sim.process_projectiles(0);
    assert_eq!(
        slots(&sim),
        vec![(1, 5), (2, 6)],
        "slot 0 landed, the rest kept their order"
    );
    sim.add_ammo(shot(me, a, b, 7, 0, 0));
    assert_eq!(
        slots(&sim),
        vec![(0, 7), (1, 5), (2, 6)],
        "the freed slot, stepped first"
    );
}

/// **A `do_damage="0"` round lands and does nothing** (item 853,
/// `docs/ORDERS.md` §39.5): `Ammo::inc_time@0067d380:260` closes a
/// round with flag `0x10` instead of calling `Ammo::do_damage`. The
/// same round without the flag hits its target; with it the target
/// keeps its health, the round is gone, and a ground shot spends no
/// puncture draw. Made to fail with `process_projectiles` landing it
/// regardless.
#[test]
fn a_harmless_round_lands_without_damage() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let (a, b) = (Pos::new(0x1000, 0x1000), Pos::new(0x1400, 0x1000));
    let foe = put(&mut sim, 1, ty, b);
    let aimed = |harmless: bool| {
        let mut p = shot(me, a, b, 1, 0, 0);
        (p.target, p.rolling, p.harmless) = (Some(Obj::Unit(foe)), false, harmless);
        p
    };
    let full = sim.units[foe].health;
    sim.add_ammo(aimed(true));
    sim.process_projectiles(0);
    assert!(sim.combat.projectiles.is_empty(), "the round is closed");
    assert_eq!(sim.units[foe].health, full, "and does no damage");
    let before = sim.rng;
    let mut ground = shot(me, a, Pos::new(0x1000, 0x1400), 1, 0, 0);
    (ground.rolling, ground.harmless) = (false, true);
    sim.add_ammo(ground);
    sim.process_projectiles(0);
    assert_eq!(sim.rng, before, "no puncture draw");
    sim.add_ammo(aimed(false));
    sim.process_projectiles(0);
    assert!(
        sim.units[foe].health < full,
        "the same round, harmful, hits"
    );
}

/// **A puncturing round that strikes nothing is left as a spent
/// arrow** (item 3679, `docs/COMBAT.md` §46.7): `Ammo::do_damage`'s
/// puncture arm keeps it in its slot at `flags 1`, `cur_time` 0, and
/// `Ammo::inc_time` closes it at 200 — bumping a dead shooter's
/// `hold_frames` every frame it lives, which is what held the Korean
/// Medieval pair's decoy `1/139` past the squad born on 4308. The same
/// round from a piece that does not puncture closes at once. Made to
/// fail with `stick` returning before the write, and with the walk's
/// spent arm closing at once.
#[test]
fn a_puncturing_round_into_the_ground_stays_two_hundred_frames() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let (a, b) = (Pos::new(0x1000, 0x1000), Pos::new(0x1000, 0x1400));
    let ground = |punctures: bool| {
        let mut p = shot(me, a, b, 1, 0, 0);
        (p.rolling, p.punctures) = (false, punctures);
        p
    };
    sim.add_ammo(ground(false));
    sim.process_projectiles(0);
    assert!(sim.combat.projectiles.is_empty(), "no puncture: closed");
    sim.add_ammo(ground(true));
    sim.process_projectiles(0);
    let p = *sim.combat.projectiles.first().expect("the spent arrow");
    assert!(p.spent && !p.rolling && !p.missed, "flags 1");
    assert_eq!((p.slot, p.cur_time), (0, 0), "in its slot, clock reset");
    sim.units[me].health = 0;
    let held = sim.units[me].hold_frames;
    sim.hold_frames_tick();
    assert_eq!(sim.units[me].hold_frames, held + 1, "its dead shooter held");
    for f in 1..SPENT_LIFE {
        sim.process_projectiles(i64::from(f));
    }
    assert_eq!(sim.combat.projectiles.len(), 1, "199 frames on");
    assert_eq!(sim.combat.projectiles[0].cur_time, SPENT_LIFE - 1);
    sim.process_projectiles(i64::from(SPENT_LIFE));
    assert!(sim.combat.projectiles.is_empty(), "closed at 200");
}

/// **A round that comes down on nothing and sticks reads `whom -1 ox
/// -1`** (item 4743, `docs/RECGAME.md` §14.4): `Ammo::do_damage`'s
/// `check_hit@00678d90`, asked when `hit_target` fails, writes the round's
/// pair whatever it finds (`:42`–`44`, −1 at `:80`–`82` on a miss), and the
/// puncture arm keeps the round in its slot with that pair. run1846's
/// who=1 Carrack `1/120` round at the Transport Barge `2/137`, dead and
/// still on the round, comes down on 4165 and theirs prints `whom -1 ox
/// -1` beside `flags 1` from 4166, where ours kept `2/137`. Both arms: a
/// live target off the landing, and a dead one the round still holds.
#[test]
fn a_round_that_comes_down_on_nothing_and_sticks_forgets_its_target() {
    for dead in [false, true] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
        let foe = put(&mut sim, 1, ty, Pos::new(0x2000, 0x2000));
        let mut p = shot(
            me,
            Pos::new(0x1000, 0x1000),
            Pos::new(0x1000, 0x1400),
            1,
            0,
            0,
        );
        (p.rolling, p.punctures, p.target) = (false, true, Some(Obj::Unit(foe)));
        sim.add_ammo(p);
        if dead {
            sim.units[foe].health = 0;
        }
        sim.process_projectiles(0);
        assert_eq!(sim.units[foe].alive(), !dead, "the target as staged");
        let q = *sim.combat.projectiles.first().expect("the spent arrow");
        assert!(q.spent, "stuck, flags 1 (dead {dead})");
        assert_eq!((q.target, q.left), (None, None), "check_hit's −1 pair");
        let line = sim.checksum_ammo().expect("the ammo line");
        let body = &line
            .ranges
            .iter()
            .find(|r| r.field == "rolling..start_roll_angle")
            .expect("the body")
            .bytes;
        let word = |k: usize| i32::from_le_bytes(body[3 + 4 * k..7 + 4 * k].try_into().unwrap());
        assert_eq!((word(16), word(17)), (-1, -1), "whom, ox (dead {dead})");
    }
}

/// **`checksum::AMMO_WORDS` names the words the writer writes** (the pass
/// of 2026-11-27): a round whose every named field holds a value of its
/// own, read back off its range by the table's index. A name moved in
/// the table, or a word moved in the writer, reads another field's value.
#[test]
fn the_ammo_words_table_names_what_the_writer_writes() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let mut p = shot(
        me,
        Pos::new(0x1111, 0x2222),
        Pos::new(0x4444, 0x5555),
        77,
        0x333,
        0x66,
    );
    (p.gpiece, p.cur_time, p.splash_area, p.num_guys) = (88, 9, 21, 3);
    p.angle = Angle(0x0abc_0000);
    sim.add_ammo(p);
    let q = *sim.combat.projectiles.first().expect("the round");
    let line = sim.checksum_ammo().expect("the ammo line");
    let body = &line
        .ranges
        .iter()
        .find(|r| r.field == "rolling..start_roll_angle")
        .expect("the body")
        .bytes;
    assert_eq!(body.len(), 3 + 4 * crate::checksum::AMMO_WORDS.len());
    let word = |name: &str| {
        let k = crate::checksum::AMMO_WORDS
            .iter()
            .position(|n| *n == name)
            .expect("a named word");
        i32::from_le_bytes(body[3 + 4 * k..7 + 4 * k].try_into().unwrap())
    };
    let want = [
        ("gpiece", q.gpiece),
        ("launch_x", q.launch.x),
        ("launch_y", q.launch.y),
        ("sz", q.sz),
        ("land_x", q.landing.x),
        ("land_y", q.landing.y),
        ("ez", q.ez),
        ("cur_time", q.cur_time),
        ("total_time", q.total_time),
        ("angle", q.angle.0),
        ("splash_area", q.splash_area),
        ("num_guys", q.num_guys),
        ("v1z", q.v1z.bits() as i32),
    ];
    for (name, value) in want {
        assert_eq!(word(name), value, "{name}");
    }
    let mut seen: Vec<i32> = want.iter().map(|w| w.1).collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), want.len(), "every staged value is its own");
    assert_eq!((word("whom"), word("ox")), (-1, -1), "no target");
    assert_eq!(word("traj"), 1, "no spline");
}

/// **A shooter that boards with its round in the air is not held**
/// (item 4680, `docs/RECGAME.md` §14.4): `Ammo::inc_time@0067d380`'s
/// first statement bumps the shooter's `hold_frames` when its slot's
/// `flags & 1` is clear (`67d3c4`), and asks nothing about the map. On
/// run1840's 3112 who=1's Elite Javelineers `1/72` and `1/73` board
/// `1/112` with rounds in flight and theirs holds `hold_frames` 0, where
/// ours, asking `is_on_map` too, counted 1 and 2. Off the map and alive:
/// no bump; dead: one.
#[test]
fn a_shooter_that_boards_with_its_round_in_the_air_is_not_held() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let mut p = shot(
        me,
        Pos::new(0x1000, 0x1000),
        Pos::new(0x1000, 0x1400),
        1,
        0,
        0,
    );
    p.rolling = false;
    sim.add_ammo(p);
    assert_eq!(sim.combat.projectiles.len(), 1, "the round is in the air");
    sim.units[me].on_map = false;
    let held = sim.units[me].hold_frames;
    sim.hold_frames_tick();
    assert_eq!(
        sim.units[me].hold_frames, held,
        "aboard and alive: the slot is open, no bump"
    );
    sim.units[me].health = 0;
    sim.hold_frames_tick();
    assert_eq!(sim.units[me].hold_frames, held + 1, "dead: held");
}

/// **A dead building's landed round holds its number** (item 4839,
/// `docs/RECGAME.md` §14.4). `Ammo::inc_time@0067d380`'s first statement
/// bumps `objects[+0x3c][+0x40]`'s `+0x32` whatever kind the slot holds,
/// and ahead of the `flags & 2` test, so a spent arrow bumps its dead
/// shooter every frame until its `+0x24` reaches 200. run1858's packet at
/// 4950: row 88's city `2/2032`, closed on 4884, `+0x32` 93, with one of
/// its arrows on the list at `+0x24` 137. Against the dead band's one a
/// frame, the hold stands while the arrow lies there and drains after.
#[test]
fn a_dead_building_s_landed_round_holds_its_number() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let b = sim.add_building(1, Pos::new(9000, 9000), 0);
    let mut p = shot(me, Pos::new(9000, 9000), Pos::new(9000, 9400), 14, 0, 0);
    p.shooter = Obj::Building(b);
    p.spent = true;
    p.cur_time = 137;
    sim.combat.projectiles.push(p);
    sim.hold_frames_tick();
    assert_eq!(sim.buildings[b].hold_frames, 0, "alive: no bump");
    sim.buildings[b].alive = false;
    sim.buildings[b].hold_frames = 93;
    for frame in 4950..4950 + 62 {
        sim.process_building(b, frame);
        sim.process_projectiles(frame);
        assert_eq!(sim.buildings[b].hold_frames, 93, "held on {frame}");
    }
    assert_eq!(sim.combat.projectiles.len(), 1, "the arrow lies at 199");
    sim.process_building(b, 5012);
    sim.process_projectiles(5012);
    assert!(sim.combat.projectiles.is_empty(), "closed at 200");
    assert_eq!(sim.buildings[b].hold_frames, 93, "its last bump");
    sim.process_building(b, 5013);
    assert_eq!(sim.buildings[b].hold_frames, 92, "then it drains");
}

/// **The death pool holds 100 records and evicts the oldest that does
/// not block** (item 3971, `Objects::add_death@00653b60`,
/// `docs/GOLDEN.md` §177). A hundred deaths fill it; the hundred-and-
/// first overwrites the oldest record, whose death leaves the list on
/// that frame's `DeathObj::inc_time`. A type that blocks while dead is
/// passed over for the next oldest, and of two deaths on one frame the
/// lower slot goes first.
#[test]
fn the_death_pool_evicts_the_oldest_record_that_does_not_block() {
    let (mut sim, ty) = at_war();
    let wreck = sim.add_unit_type(crate::UnitType {
        hits: 100,
        ..crate::UnitType::default()
    });
    sim.tables.unit_types[wreck].cols.unit_flags |= crate::ai::ai_load::uflags::BLOCKS_WHILE_DEAD;
    let mut dead = Vec::new();
    // Slot 0 a wreck on frame 0; slots 1 and 2 two deaths on frame 1;
    // then one a frame to slot 99.
    let frames: Vec<i64> = [0, 1, 1].into_iter().chain(2..99).collect();
    assert_eq!(frames.len(), combat::DEATH_POOL);
    for (k, &f) in frames.iter().enumerate() {
        let t = if k == 0 { wreck } else { ty };
        let i = put(
            &mut sim,
            1,
            t,
            Pos::new(
                0x1000 + 0x200 * (k as i32 % 20),
                0x1000 + 0x200 * (k as i32 / 20),
            ),
        );
        sim.frame = f;
        sim.units[i].health = 0;
        sim.close_unit(i, 1, f, None);
        dead.push(sim.units[i].index);
    }
    assert_eq!(
        sim.combat.deaths.len(),
        combat::DEATH_POOL,
        "a hundred records"
    );
    let listed = |sim: &Sim| -> Vec<i32> { sim.combat.deaths.iter().map(|d| d.o).collect() };
    let kill = |sim: &mut Sim, f: i64| -> usize {
        let i = put(sim, 1, ty, Pos::new(0x3000, 0x3000));
        sim.frame = f;
        sim.units[i].health = 0;
        sim.close_unit(i, 1, f, None);
        sim.death_objs_inc_time();
        sim.combat
            .death_pool
            .iter()
            .position(|r| r.is_some_and(|r| r.o == i32::from(sim.units[i].index)))
            .unwrap()
    };
    // The wreck in slot 0 is the oldest and blocks: slot 1 goes.
    assert_eq!(kill(&mut sim, 200), 1, "the oldest that does not block");
    assert_eq!(sim.combat.deaths.len(), combat::DEATH_POOL);
    assert!(
        listed(&sim).contains(&i32::from(dead[0])),
        "the wreck stays"
    );
    assert!(
        !listed(&sim).contains(&i32::from(dead[1])),
        "slot 1's death leaves"
    );
    // Its twin of frame 1, slot 2, is now the oldest.
    assert_eq!(kill(&mut sim, 201), 2, "the tie's other half");
    assert!(!listed(&sim).contains(&i32::from(dead[2])));
    assert_eq!(kill(&mut sim, 202), 3, "then frame 2's");
    assert_eq!(
        sim.combat.deaths.len(),
        combat::DEATH_POOL,
        "never past a hundred"
    );
}

/// **A decoy's wreck leaves the chain at its death** (item 4685,
/// `docs/COLLISION.md` §3.2). `Unit::close@0060ee50` zeroes `param_1`
/// (`:592`) whenever its death-animation arm does not run, and a decoy
/// (`unit_masks & 1`) never runs it; `Object::close@00647160` then takes
/// `remove_from_world` whatever the type's `blocks_while_dead` says. Row
/// 93's decoy Tiger Tank `1/38` (TI 258), killed on 3089's tick over the
/// Bazooka `1/35`, leaves `1/35` heading cell (16, 29) with `up` −1 on
/// run1799's ranges. A twin that is no decoy stays on the chain, a wreck,
/// with its death record.
///
/// Made to fail by dropping `close_draws`'s decoy clause from
/// `keeps_disc` (the decoy stays above `1/35`'s stand-in, with no record
/// to clear it), or by taking `keep` after `clear_decoy_at_close`.
#[test]
fn a_decoy_s_wreck_leaves_the_chain_at_its_death() {
    let spot = Pos::new(0x1018, 0x1018);
    let dies = |decoy: bool| {
        let (mut sim, ty) = at_war();
        sim.tables.unit_types[ty].cols.unit_flags |= crate::ai::ai_load::uflags::BLOCKS_WHILE_DEAD;
        let below = put(&mut sim, 1, ty, spot);
        let top = put(&mut sim, 1, ty, Pos::new(spot.x + 4, spot.y + 4));
        assert_eq!(
            sim.object_chain(spot.cell()),
            vec![Obj::Unit(top), Obj::Unit(below)],
            "the newer unit heads the cell"
        );
        sim.units[top].decoy = decoy;
        sim.units[top].health = 0;
        sim.die_with(top, 2);
        (sim, below, top)
    };
    let (sim, below, top) = dies(true);
    assert_eq!(
        sim.object_chain(spot.cell()),
        vec![Obj::Unit(below)],
        "the decoy is off the whole chain"
    );
    assert_eq!(
        sim.units[below].chain.up, -1,
        "the unit below heads the cell"
    );
    assert_eq!(
        sim.object_head_words(spot.cell()).0,
        sim.units[below].index,
        "WData::down names the unit below"
    );
    assert_eq!(
        (sim.units[top].chain.up, sim.units[top].chain.down),
        (-1, -1)
    );
    assert!(
        sim.combat.deaths.is_empty(),
        "a decoy draws no death record"
    );
    let (sim, below, top) = dies(false);
    assert_eq!(
        sim.object_chain(spot.cell()),
        vec![Obj::Unit(top), Obj::Unit(below)],
        "a wreck that is no decoy stays until its record's cull"
    );
    assert_eq!(sim.units[below].chain.up, sim.units[top].index);
    assert_eq!(sim.combat.deaths.len(), 1, "with its record");
}

/// **Only an unpacked Merchant dies without a death draw** (item 4488,
/// `Unit::close@0060ee50:170`–`:194`). `local_1c`, the flag that skips
/// the death animation's `Random::get` and its `DEATH_OBJS` records, is
/// set on the arm that unblocks four tiles, and that arm needs the type
/// (Merchant, Dutch Merchant, Fur Trapper) **and** `unit_masks & 0x80000`
/// clear **and** `UnitData::is_packing` answering no. The sample's
/// computer 1 Merchant `1/18` (`TypeIndex` 61), killed walking its route
/// on 3931, is packed: theirs takes one draw and leaves two records.
///
/// Made to fail by dropping the packed clause (the packed Merchant dies
/// without its draw or its record) or the packing clause (the unpacked
/// Merchant halfway through its `PACK_MERCHANT` does).
#[test]
fn only_an_unpacked_merchant_dies_without_a_death_draw() {
    use crate::orders::{Body, CastOrder, Order, spell};
    let (mut sim, _) = at_war();
    let merchant = sim.add_unit_type(crate::UnitType {
        hits: 90,
        combat: Profile {
            roles: combat::role::IS_MERCHANT,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let die = |sim: &mut Sim, packed: bool, packing: bool, x: i32| -> (bool, usize) {
        let i = put(sim, 1, merchant, Pos::new(x, 0x1000));
        sim.units[i].combat.packed = packed;
        if packing {
            sim.units[i].orders.push_back(Order {
                flags: 0,
                body: Body::Cast(CastOrder {
                    spell: spell::PACK_MERCHANT,
                    paid: true,
                    target: None,
                    at: Pos::new(-1, -1),
                }),
            });
        }
        sim.units[i].health = 0;
        let rng = sim.rng;
        let before = sim.combat.deaths.len();
        sim.close_unit(i, 2, 3931, None);
        let mut once = rng;
        let _ = once.roll();
        assert!(sim.rng == rng || sim.rng == once, "at most the one draw");
        (sim.rng == once, sim.combat.deaths.len() - before)
    };
    assert_eq!(
        die(&mut sim, true, false, 0x1000),
        (true, 1),
        "a packed Merchant draws and leaves its record"
    );
    assert_eq!(
        die(&mut sim, false, false, 0x2000),
        (false, 0),
        "an unpacked one, unblocking its four tiles, does neither"
    );
    assert_eq!(
        die(&mut sim, false, true, 0x3000),
        (true, 1),
        "an unpacked one packing up dies like the packed"
    );
}

/// **An unpacked Merchant's shot is the first ammo piece, plus one past
/// the owner's second age** (item 4794, `Object::fire_ammo@0064c8b0:70`–
/// `:79`). The arm tests the type's `TypeData +4` for exactly `0x3d`,
/// `0x3e` or 400 and `unit_masks & 0x80000` clear, and it replaces the
/// type's own `fire_proj` word. A packed Merchant keeps the type's word,
/// and so does any other type.
///
/// Made to fail by dropping the arm (the type's word comes back), the
/// packed clause, or the `ages > 2` step.
#[test]
fn an_unpacked_merchant_s_shot_is_the_first_piece_past_the_second_age() {
    let (mut sim, ty) = at_war();
    let merchant = sim.add_unit_type(crate::UnitType {
        type_index: 0x3d,
        hits: 90,
        ..crate::UnitType::default()
    });
    let own = combat::FIRST_AMMO_PIECE + 40;
    sim.roster.art.fire_proj.insert(0x3d, own);
    let other_ti = sim.tables.unit_types[ty].type_index;
    sim.roster.art.fire_proj.insert(other_ti, own + 1);
    let m = put(&mut sim, 1, merchant, Pos::new(0x1000, 0x1000));
    let o = put(&mut sim, 1, ty, Pos::new(0x2000, 0x1000));
    let who = sim.units[m].owner as usize;
    sim.tech[who].ages = 2;
    assert_eq!(
        sim.fire_proj(Obj::Unit(m)),
        combat::FIRST_AMMO_PIECE,
        "the second age: the first piece"
    );
    sim.tech[who].ages = 3;
    assert_eq!(
        sim.fire_proj(Obj::Unit(m)),
        combat::FIRST_AMMO_PIECE + 1,
        "past it: the next"
    );
    sim.units[m].combat.packed = true;
    assert_eq!(sim.fire_proj(Obj::Unit(m)), own, "packed: the type's word");
    assert_eq!(
        sim.fire_proj(Obj::Unit(o)),
        own + 1,
        "any other type: its own word"
    );
}

/// **A dead unit's number is held while its death object lives**
/// (`docs/COMBAT.md` §59). `DeathObj::inc_time` bumps the dead slot's
/// `hold_frames` every frame, `Objects::process_all` takes one off, and
/// `Objects::find_free` skips a dead number whose hold is not zero.
/// run146's arena-A hoplites are born into 9–11 for this reason, and
/// not into the dead 6–8.
#[test]
fn a_dead_unit_s_number_is_held_while_its_death_object_lives() {
    let (mut sim, ty) = at_war();
    let a = put(&mut sim, 1, ty, Pos::new(0x1000, 0x1000));
    put(&mut sim, 1, ty, Pos::new(0x1400, 0x1000));
    sim.units[a].health = 0;
    sim.hold_dead_slot(a);
    sim.combat.deaths.push(combat::Death {
        impact: None,
        who: 1,
        o: 0,
        first_frame: 0,
        cur_anim: 17,
        life: None,
        figures: combat::Figures::one(None),
    });
    for _ in 0..40 {
        sim.tick();
        assert!(sim.units[a].hold_frames > 0, "the death object holds 1/0");
    }
    assert_eq!(
        sim.find_free(1, crate::UNIT_BASE, crate::BUILD_BASE),
        Some(2),
        "a held number is not handed out"
    );
    // The death object's end: nothing bumps it, and `process_all`
    // takes one off a frame — from `Object::close`'s thirty, which the
    // bump and the take have held level (§59.3).
    assert_eq!(sim.units[a].hold_frames, Sim::CLOSE_HOLD);
    sim.combat.deaths.clear();
    for _ in 1..Sim::CLOSE_HOLD {
        sim.tick();
    }
    assert_eq!(sim.units[a].hold_frames, 1, "one frame short");
    assert_eq!(
        sim.find_free(1, crate::UNIT_BASE, crate::BUILD_BASE),
        Some(2),
        "still held"
    );
    sim.tick();
    assert_eq!(sim.units[a].hold_frames, 0);
    assert_eq!(
        sim.find_free(1, crate::UNIT_BASE, crate::BUILD_BASE),
        Some(0),
        "a number nothing holds is reused"
    );
}

/// **A death a round makes is bumped on its own frame** (item 3873,
/// `docs/GOLDEN.md` §156.1). `Objects::inc_time@0065db70` runs every
/// `Ammo::inc_time` and then every live `DeathObj::inc_time`, so the
/// record a killing round makes takes its first bump on the frame it
/// is made: `Object::close`'s thirty, plus one, held level from then
/// on by the bump and `process_all`'s take. run1492's Aircraft Carrier
/// `1/18`, sunk by a round on 1390, held 31 in theirs (run1496's packet
/// at 1539 reads `+0x32` 2), and the Jet Fighter born on tick 1539 took
/// 41. Made to fail with the death bump back ahead of the ammo walk.
#[test]
fn a_death_a_round_makes_is_bumped_on_its_own_frame() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let (a, b) = (Pos::new(0x1000, 0x1000), Pos::new(0x1400, 0x1000));
    let foe = put(&mut sim, 1, ty, b);
    sim.units[foe].health = 1;
    let mut p = shot(me, a, b, 1, 0, 0);
    (p.target, p.rolling) = (Some(Obj::Unit(foe)), false);
    sim.add_ammo(p);
    sim.tick();
    assert!(!sim.units[foe].alive(), "the round kills it");
    assert_eq!(sim.combat.deaths.len(), 1, "its death object");
    assert_eq!(
        sim.units[foe].hold_frames,
        Sim::CLOSE_HOLD + 1,
        "the record's first bump is on its own frame"
    );
    sim.tick();
    assert_eq!(
        sim.units[foe].hold_frames,
        Sim::CLOSE_HOLD + 1,
        "held level"
    );
}

/// **A shooter an earlier round kills is bumped by its own later rounds on
/// that frame** (item 4985, `docs/RECGAME.md` §18.3; parked 3873a).
/// `Ammo::inc_time@0067d380`'s first statement bumps a dead shooter's
/// `+0x32` at the round's own step, and `Objects::inc_time@0065db70`
/// walks the pool in slot order: the foe's round in slot 0 steps while
/// the foe lives, slot 1 kills it, and its round in slot 2 bumps it.
/// Row 86's `2/24` (run1958, 4781) held its number to 5484 so, and the
/// Freighter born there took 132. Made to fail with the bump ahead of the
/// walk (one short) and after it (one over).
#[test]
fn a_shooter_an_earlier_round_kills_is_bumped_by_its_later_rounds() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let (a, b) = (Pos::new(0x1000, 0x1000), Pos::new(0x1400, 0x1000));
    let foe = put(&mut sim, 1, ty, b);
    sim.units[foe].health = 1;
    let its_round = || {
        let mut p = shot(foe, b, a, 10, 0, 0);
        p.rolling = false;
        p
    };
    sim.add_ammo(its_round());
    let mut kill = shot(me, a, b, 1, 0, 0);
    (kill.target, kill.rolling) = (Some(Obj::Unit(foe)), false);
    sim.add_ammo(kill);
    sim.add_ammo(its_round());
    let slots: Vec<_> = sim.combat.projectiles.iter().map(|p| p.slot).collect();
    assert_eq!(slots, [0, 1, 2], "the walk's order");
    sim.process_projectiles(0);
    assert!(!sim.units[foe].alive(), "slot 1 kills it");
    // `Object::die`: `nuke_effect + 1 + total − cur` over its live rounds,
    // slot 2's 31 + 10 − 0 the larger; then slot 2's own bump.
    assert_eq!(
        sim.units[foe].hold_frames,
        Sim::NUKE_SPREAD + 1 + 10 + 1,
        "slot 2 bumps its dead shooter on the death's own frame, slot 0 did not"
    );
}

/// **A crew's number takes one bump per figure's record** (item 3784,
/// `docs/GOLDEN.md` §149.10). `Objects::kill_guy` makes one `DeathObj`
/// per guy and `DeathObj::inc_time@008d5240` bumps the number's
/// `hold_frames` on each, while `Objects::process_all` takes one off a
/// frame: a four-figure crew nets +3 while all four live, and the hold
/// climbs less as each record ends. run1413's Bombard `2/23` held its
/// number through 1568 this way, where one bump a frame freed it.
#[test]
fn a_crew_s_number_takes_one_bump_per_figure_s_record() {
    let (mut sim, ty) = at_war();
    let a = put(&mut sim, 1, ty, Pos::new(0x1000, 0x1000));
    put(&mut sim, 1, ty, Pos::new(0x1400, 0x1000));
    sim.units[a].health = 0;
    sim.hold_dead_slot(a);
    let mut figures = combat::Figures::one(None);
    figures.n = 4;
    figures.life[..4].copy_from_slice(&[3, 5, 8, 8]);
    sim.combat.deaths.push(combat::Death {
        impact: None,
        who: 1,
        o: 0,
        first_frame: sim.frame,
        cur_anim: 17,
        life: Some(8),
        figures,
    });
    let mut nets = Vec::new();
    for _ in 0..10 {
        let held = sim.units[a].hold_frames;
        sim.tick();
        nets.push(sim.units[a].hold_frames - held);
    }
    assert_eq!(
        nets,
        [3, 3, 3, 2, 2, 1, 1, 1, -1, -1],
        "four records, then three, then two; then none and the take alone"
    );
    assert!(sim.combat.deaths.is_empty(), "culled with its last record");
}

/// **A rolled shot comes down on the first step its arc is not above
/// the ground** (`docs/COMBAT.md` §46.1), at the point on its line
/// that step names, and damages what stands there — not before.
#[test]
fn a_rolled_shot_comes_down_on_the_first_step_the_ground_meets_it() {
    let (mut sim, ty) = at_war();
    let side = (sim.world.corner_stride() * sim.world.corner_stride()) as usize;
    assert!(
        sim.world.set_corner_grid(vec![150_000_000; side]),
        "a square world's grid"
    );
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let (launch, landing) = (Pos::new(0x1000, 0x1000), Pos::new(0x1000 + 700, 0x1000));
    let (sz, ez, total) = (400, 200, 7);
    let v1z = combat::arc_v1z(sz, ez, total);
    let ground = crate::num::single::Single::from_i32(150);
    let down = (total..=3 * total)
        .find(|&t| !combat::arc_z(v1z, sz, t).gt(ground))
        .expect("the arc meets flat ground at 150 inside three flight times");
    assert!(
        down > total,
        "the shot flies past its landing point first: {down}"
    );
    let at = combat::arc_point(launch, landing, down, total);
    let foe = put(&mut sim, 1, ty, at);
    let full = sim.units[foe].health;
    sim.add_ammo(shot(me, launch, landing, total, sz, ez));
    for step in 1..=down {
        sim.process_projectiles(i64::from(step));
        let hit = sim.units[foe].health < full;
        assert_eq!(
            hit,
            step == down,
            "step {step}: the shot lands on {down} and only then"
        );
    }
    assert!(sim.combat.projectiles.is_empty());
    assert_eq!(
        sim.trace.ground_inexact, 0,
        "a grid of whole numbers is every corner's own single"
    );
}

/// A three-figure chain, `a → b → c`, on player 0.
fn chain3(sim: &mut Sim, ty: usize) -> [usize; 3] {
    let a = put(sim, 0, ty, Pos::new(0x1000, 0x1000));
    let b = put(sim, 0, ty, Pos::new(0x1030, 0x1000));
    let c = put(sim, 0, ty, Pos::new(0x1060, 0x1000));
    for (f, up, down) in [
        (a, None, Some(b)),
        (b, Some(a), Some(c)),
        (c, Some(b), None),
    ] {
        sim.units[f].captain = up.is_none();
        sim.units[f].o_up = up;
        sim.units[f].o_down = down;
        sim.units[f].combat.captain = i32::from(sim.units[a].index);
    }
    [a, b, c]
}

fn links(sim: &Sim, f: usize) -> (Option<usize>, Option<usize>) {
    (sim.units[f].o_up, sim.units[f].o_down)
}

/// **A dying head hands the squad down, and goes to the tail**
/// (`docs/COMBAT.md` §47.2, `Unit::close@0060ee50`'s relink). run112's
/// `1/6` dies on 743 and the dump's next block carries `1/7` with
/// `o_up -1 o_down 8`, a chain of 7 → 8 → 6. The new head is a captain
/// from that frame (`UnitData::is_captain` is `o_up < 0`), and every
/// figure's captain now reads it, the dead slot's included, because
/// `get_captain` walks `o_up`.
///
/// Made to fail on purpose: with the relink skipped, the golden
/// widening's `o_up` row parts on block 744 (`1/7` ours 6, theirs −1)
/// and chapter two's word falls back to 762.
#[test]
fn a_dead_captain_hands_the_squad_to_the_figure_below() {
    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    sim.units[a].health = 0;
    sim.relink_squad(a);
    assert!(sim.units[b].captain, "the figure below is the captain now");
    assert_eq!(links(&sim, b), (None, Some(c)));
    assert_eq!(links(&sim, c), (Some(b), Some(a)));
    assert_eq!(links(&sim, a), (Some(c), None), "the dead head is the tail");
    let bi = i32::from(sim.units[b].index);
    for f in [a, b, c] {
        assert_eq!(sim.units[f].combat.captain, bi);
    }
    assert_eq!(sim.squad_captain(c), b);
}

/// **A dying tail changes nothing its captain can see.** The unlink
/// sets `above.o_down = −1` and the append puts it straight back:
/// run112's `0/10` still carries `o_down 11` on every block after
/// `0/11` dies on 729. And a dying middle figure is moved behind the
/// one below it, so the chain the living walk is unbroken.
#[test]
fn a_dead_tail_stays_linked_and_a_dead_middle_goes_behind() {
    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    sim.units[c].health = 0;
    sim.relink_squad(c);
    assert_eq!(links(&sim, b), (Some(a), Some(c)));
    assert_eq!(links(&sim, c), (Some(b), None));
    assert!(sim.units[a].captain && !sim.units[b].captain);

    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    sim.units[b].health = 0;
    sim.relink_squad(b);
    assert_eq!(links(&sim, a), (None, Some(c)));
    assert_eq!(links(&sim, c), (Some(a), Some(b)));
    assert_eq!(links(&sim, b), (Some(c), None));
    assert!(sim.units[a].captain, "a middle death moves no captaincy");
}

/// **A gatherer killed by damage leaves its building's chain on the
/// frame it dies** (`Unit::close@0060ee50`'s `close_orders(this, 1)`
/// at `60fa1c`, whose `kill_current_order` gather arm calls
/// `remove_gatherer`; item 1248, `docs/GOLDEN.md` §52). run466's who=1
/// Citizen `1/6`, walking to its tile at the head of `1/2001`'s chain,
/// dies on 1487, and block 1488 prints `gather_down` 2. The walk in
/// front of the gather order is killed with it, and a move killed by a
/// close hands no facing back. Made to fail by taking the close out of
/// the death path: the dead citizen stays at the chain's head.
#[test]
fn a_gatherer_killed_by_damage_leaves_its_building_s_chain() {
    use crate::orders::{MoveKind, QueuePos, Worker};
    let (mut sim, ty) = at_war();
    let citizen = sim.add_unit_type(crate::UnitType {
        hits: 10,
        worker: Worker::Citizen,
        ..crate::UnitType::default()
    });
    let camp = sim.add_building(0, Pos::new(0x1000, 0x1000), 1);
    sim.buildings[camp].ty = Some(sim.add_build_type(crate::cities::build::BuildType {
        flags: crate::cities::build::flags::GATHERER,
        ..crate::cities::build::BuildType::default()
    }));
    let stays = put(&mut sim, 0, citizen, Pos::new(0x1100, 0x1000));
    let dies = put(&mut sim, 0, citizen, Pos::new(0x1200, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1300, 0x1000));
    sim.add_gather_order(stays, camp, QueuePos::New, false);
    sim.add_gather_order(dies, camp, QueuePos::New, false);
    sim.add_move_order(
        dies,
        Pos::new(0x1800, 0x1000),
        MoveKind::MoveTo,
        QueuePos::First,
        false,
    );
    assert_eq!(sim.gather_chain(camp), vec![dies, stays], "newest first");
    let hit = combat::Sixteenths { whole: 50, frac: 0 };
    let taken = sim.take_damage(Obj::Unit(dies), hit, Obj::Unit(foe), 1487);
    assert!(matches!(taken, Taken::Died { .. }));
    assert_eq!(
        sim.gather_chain(camp),
        vec![stays],
        "the dead leave the chain"
    );
    assert!(
        sim.units[dies].orders.is_empty(),
        "and every order goes with them"
    );
}

/// The relink is on the death path itself: a head killed by damage
/// leaves its squad led by the next figure, with nothing called by
/// hand. A dead head over a dead figure is the whole-squad arm and
/// promotes nobody.
#[test]
fn a_captain_killed_by_damage_is_succeeded() {
    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    sim.units[a].health = 1;
    let hit = combat::Sixteenths { whole: 50, frac: 0 };
    let taken = sim.take_damage(Obj::Unit(a), hit, Obj::Unit(foe), 10);
    assert!(matches!(taken, Taken::Died { .. }));
    assert!(sim.units[b].captain);
    assert_eq!(sim.squad_captain(c), b);

    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    for f in [c, b] {
        sim.units[f].health = 0;
        sim.relink_squad(f);
    }
    sim.units[a].health = 0;
    let alive = |s: &Sim| {
        s.units
            .iter()
            .filter(|u| u.alive())
            .map(|u| u.captain)
            .collect::<Vec<_>>()
    };
    let before = alive(&sim);
    sim.relink_squad(a);
    assert_eq!(
        before,
        alive(&sim),
        "nobody alive below the head, nobody promoted"
    );
}

/// **The squad's last death leaves every slot its own captain**
/// (`Unit::close@0060ee50:292`-`316` clears both links of the dead tail
/// and then its own; `UnitData::get_captain@00610ab0` answers `o`
/// (`+0xa`) for `o_up < 0`). Item 4681, `docs/RECGAME.md` §13.3: row 93's
/// Volksgrenadiers `1/39`, `1/40` and `1/41` (TI 109, land) die on 3055's
/// tick, heads first, and the round `1/39` loosed on 3054 lands on the
/// Howitzer `2/77` on 3057. run1799 prints `2/77`'s `damage_o` 39, the
/// dead shooter's own number; this crate's cache still held 41, the last
/// head the chain was handed to, and the units line parted there.
#[test]
fn a_squad_s_last_death_leaves_each_dead_figure_its_own_captain() {
    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    for f in [a, b] {
        sim.units[f].health = 0;
        sim.relink_squad(f);
    }
    let ci = i32::from(sim.units[c].index);
    assert_eq!(sim.units[a].combat.captain, ci, "two heads handed down");
    sim.units[c].health = 0;
    sim.relink_squad(c);
    for f in [a, b, c] {
        let own = i32::from(sim.units[f].index);
        assert_eq!(links(&sim, f), (None, None), "unlinked");
        assert!(sim.units[f].captain, "o_up < 0 is a captain");
        assert_eq!(sim.units[f].combat.captain, own, "get_captain is o");
        assert_eq!(
            sim.attacker_side(Obj::Unit(f)).captain,
            own,
            "the round of a dead figure strikes under its own number"
        );
    }
}

/// **A dead tail of a live squad holds its number; the squad's last
/// death frees the whole tail** (`Unit::close@0060ee50:292`-`316`,
/// `Objects::find_free@0065ad60`'s `+0x8e` term; `docs/AI.md` §324.2).
/// run1254b's who=1 Arquebusier `1/49` dies on 3219 and stays the tail
/// of `1/48 → 1/50 → 1/49`; the squad trained on 3268 skips it and takes
/// 46, 47 and 139, where 46 and 47 were the dead tail of `1/45`'s squad,
/// unlinked when `1/45` died last on 3254. Holds are spent here so the
/// link is the only term asked.
#[test]
fn a_dead_tail_holds_its_number_until_its_squad_is_gone() {
    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    let free = |s: &mut Sim| s.find_free(0, crate::UNIT_BASE, crate::BUILD_BASE);
    sim.units[c].health = 0;
    sim.relink_squad(c);
    sim.units[c].hold_frames = 0;
    assert_eq!(links(&sim, c), (Some(b), None), "linked under the living");
    assert_ne!(
        free(&mut sim),
        Some(sim.units[c].index),
        "a linked dead tail is no captain to the reuse test"
    );
    for f in [b, a] {
        sim.units[f].health = 0;
        sim.relink_squad(f);
        sim.units[f].hold_frames = 0;
    }
    for f in [a, b, c] {
        assert_eq!(
            links(&sim, f),
            (None, None),
            "the last death clears the tail"
        );
    }
    assert_eq!(free(&mut sim), Some(sim.units[a].index));
}

/// **A squad leaves the muster when its last live figure dies, and
/// not before** (`Unit::close@0060ee50`, `0060f3db`; `docs/AI.md`
/// §232). A head over a live figure hands the squad down and keeps the
/// count; the last head, over the dead, takes `num_units`, `control`
/// and `active` off. run867's who=1 kept three shot-down Jet Fighters
/// counted, and its next Fighter finished on 5511 against 5499.
#[test]
fn a_squad_leaves_the_muster_with_its_last_figure() {
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].price.pop = 1;
    let [a, b, c] = chain3(&mut sim, ty);
    sim.track_unit_type(0, ty, 1);
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let hit = combat::Sixteenths {
        whole: 500,
        frac: 0,
    };
    let count = |s: &Sim| {
        (
            s.roster.muster[0].by_type[ty],
            s.roster.muster[0].control,
            s.ai.ai[0].census.active,
        )
    };
    for f in [a, b] {
        let taken = sim.take_damage(Obj::Unit(f), hit, Obj::Unit(foe), 10);
        assert!(matches!(taken, Taken::Died { .. }));
        assert_eq!(
            count(&sim),
            (1, 1, 1),
            "a live figure below holds the squad"
        );
    }
    let taken = sim.take_damage(Obj::Unit(c), hit, Obj::Unit(foe), 10);
    assert!(matches!(taken, Taken::Died { .. }));
    assert_eq!(
        count(&sim),
        (0, 0, 0),
        "the last figure takes the squad off"
    );

    // A lone unit of a type with no population is never counted.
    sim.tables.unit_types[ty].price.pop = 0;
    let lone = put(&mut sim, 0, ty, Pos::new(0x1200, 0x1000));
    sim.units[lone].captain = true;
    sim.take_damage(Obj::Unit(lone), hit, Obj::Unit(foe), 10);
    assert_eq!(count(&sim), (0, 0, 0));
}

/// **The lead is the target's first figure's `avg_speed`, along its
/// angle** (`docs/COMBAT.md` §47.4, `Ammo::init@0067bbf0`,
/// `0067ceb4`-`0067cec7`), and not the unit's per-frame speed. Two
/// copies of one sim fire the same shot, the draws identical, and
/// differ only in the target figure's average. The landings differ by
/// exactly `sinx`/`cosx` of that average times the flight time,
/// whatever the unit's `speed` says.
#[test]
fn the_lead_is_the_first_figure_s_average_speed() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1300, 0x1000));
    let facing = crate::movement::Angle(723_976_192);
    sim.add_move_order(
        foe,
        Pos::new(0x1800, 0x1000),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::First,
        false,
    );
    {
        let m = &mut sim.units[foe].movement;
        m.dest = Some(Pos::new(0x1800, 0x1000));
        m.facing = facing;
        m.heading = facing;
        m.speed = 24;
    }
    let fire = |avg: i32| {
        let mut s = sim.clone();
        s.units[foe].movement.body.avg_speed = avg;
        s.fire_ammo(
            Obj::Unit(me),
            Obj::Unit(foe),
            Angle(0),
            0,
            Pos::new(0x1000, 0x1000),
            0,
        );
        let p = *s.combat.projectiles.last().expect("a shot");
        (p.landing, p.total_time)
    };
    let (still, t) = fire(0);
    let (moving, t2) = fire(9);
    assert_eq!(t, t2, "the flight time is taken before the lead");
    assert_eq!(
        (moving.x - still.x, moving.y - still.y),
        (
            crate::movement::sin_component(facing, 9) * t,
            -crate::movement::cos_component(facing, 9) * t
        ),
    );
}

/// **A rolled round is aimed at its target's own `z`** (item 3593,
/// `docs/AI.md` §315.4). `Ammo::init` reads `ez` from the target's
/// `ObjectData +0xc` (`0x67c93a`), which every writer fills through
/// `find_tcoord_z(·, 1)`: a height under the sea is 0. The Bantu pair's
/// Citizen `0/11` stood on a shore tile at −22, so its rolled javelins
/// were aimed at 75, not 53, and rolled on a frame longer. Made to fail
/// by aiming at [`crate::World::tile_z`].
#[test]
fn a_rolled_round_is_aimed_at_its_target_s_own_clamped_z() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1300, 0x1000));
    let aim = |tile_z: i32| {
        let mut s = sim.clone();
        let t = s.units[foe].pos.tile();
        s.world.set_tile_z(t, tile_z);
        s.fire_ammo_pub(
            Obj::Unit(me),
            Obj::Unit(foe),
            Angle(0),
            0,
            Pos::new(0x1000, 0x1000),
            0,
            0,
            false,
            false,
            -1,
        );
        let p = *s.combat.projectiles.last().expect("a shot");
        assert!(p.rolling, "a shot at a land unit rolls");
        p.ez
    };
    assert_eq!(aim(-22), 0x4b, "under the sea is 0, plus the roll's 75");
    assert_eq!(aim(17), 17 + 0x4b, "above it, the tile's own height");
}

/// **A missile's round is not led and never rolls, and flies its
/// spline's count** (item 1625, `docs/AI.md` §174). `Ammo::init`'s
/// `local_30` — the ammo's `missile="1"` — takes the round past the
/// rolling flag and the `0x4b` (`Ammo::init@0067bbf0:355`–`:360`) and
/// past the lead (`:798`), and times it by the spline
/// ([`combat::missile_flight_time`]). The same shot without the flag
/// at a fleeing land unit is led and rolls. Made to fail with each
/// `missile` conjunct dropped.
#[test]
fn a_missile_s_round_is_not_led_and_does_not_roll() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1300, 0x1000));
    sim.add_move_order(
        foe,
        Pos::new(0x1300, 0x0800),
        crate::orders::MoveKind::FleeTo,
        crate::orders::QueuePos::First,
        false,
    );
    sim.units[foe].movement.heading = crate::movement::Angle(117_506_048);
    let fire = |missile: bool, avg: i32| {
        let mut s = sim.clone();
        s.units[foe].movement.body.avg_speed = avg;
        s.fire_ammo_pub(
            Obj::Unit(me),
            Obj::Unit(foe),
            Angle(0),
            0,
            Pos::new(0x1000, 0x1000),
            0,
            0,
            false,
            missile,
            -1,
        );
        *s.combat.projectiles.last().expect("a shot")
    };
    let (shell, missile) = (fire(false, 23), fire(true, 23));
    assert!(shell.rolling, "a shell at a land unit rolls");
    assert!(!missile.rolling, "a missile does not");
    assert_ne!(shell.landing, fire(false, 0).landing, "a shell is led");
    assert_eq!(missile.landing, fire(true, 0).landing, "a missile is not");
    let d = i64::from(sim.profile(Obj::Unit(me)).proj_speed);
    assert_eq!(
        missile.total_time,
        combat::missile_flight_time(
            Pos::new(0x1000, 0x1000),
            0,
            missile.landing,
            missile.ez,
            Some(combat::Lead {
                angle: missile.angle,
                pitch: Single::from_bits(0x4234_0000),
                r: sim.attack_dist(Obj::Unit(me), Obj::Unit(foe)) / 2,
            }),
            d
        ),
        "a land shooter's spline, half the distance out at 45° up (item 3816)"
    );
}

/// **The lead's gate is the target's order, and its angle is
/// `UnitData +0x50`** (item 1081, `docs/COMBAT.md` §74). `Ammo::init`
/// asks `UnitData::order_type` of `is_move@0046f050`, then of
/// `is_air@0046f000` (`67ce62`-`67ce99`), and leads along `angle`
/// (`67ceba`), this crate's `heading`. run373's `0/1` on 5024 fled
/// between two legs, a `FLEE_TO` head with no `movement.dest`: the
/// original led `1/11`'s round onto it and this crate, asking
/// `movement.dest`, missed. A target with a destination and no move
/// at its head is not led.
#[test]
fn the_lead_asks_the_target_s_order_and_leads_along_its_angle() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1300, 0x1000));
    let heading = crate::movement::Angle(117_506_048);
    let facing = crate::movement::Angle(550_174_720);
    let fire = |s: &Sim, avg: i32| {
        let mut s = s.clone();
        s.units[foe].movement.body.avg_speed = avg;
        s.fire_ammo(
            Obj::Unit(me),
            Obj::Unit(foe),
            Angle(0),
            0,
            Pos::new(0x1000, 0x1000),
            0,
        );
        let p = *s.combat.projectiles.last().expect("a shot");
        (p.landing, p.total_time)
    };
    // A flight between two legs: the head is `FLEE_TO`, the body has no
    // destination, and the figure still faces the old leg.
    let mut fleeing = sim.clone();
    fleeing.add_move_order(
        foe,
        Pos::new(0x1300, 0x0800),
        crate::orders::MoveKind::FleeTo,
        crate::orders::QueuePos::First,
        false,
    );
    {
        let m = &mut fleeing.units[foe].movement;
        m.dest = None;
        m.heading = heading;
        m.facing = facing;
    }
    let (still, t) = fire(&fleeing, 0);
    let (moving, _) = fire(&fleeing, 23);
    assert_eq!(
        (moving.x - still.x, moving.y - still.y),
        (
            crate::movement::sin_component(heading, 23) * t,
            -crate::movement::cos_component(heading, 23) * t
        ),
        "a fleeing target is led along its angle, whatever its body's \
             destination and its figure's facing"
    );
    // A destination with no move at the head: not led.
    let mut standing = sim.clone();
    {
        let m = &mut standing.units[foe].movement;
        m.dest = Some(Pos::new(0x1800, 0x1000));
        m.heading = heading;
    }
    assert_eq!(
        fire(&standing, 23).0,
        fire(&standing, 0).0,
        "no move and no air order at the head, no lead"
    );
}

/// **A landed shot strikes at its own launch-to-landing bearing**
/// (`docs/COMBAT.md` §47.3): `find_angle(ex − sx, ey − sy)`, whatever
/// the target did while the shot flew. run112's `0/9` shot `1/7` on
/// 766, `1/7` walked on, and the original struck at the shot's bearing
/// on flank level 2 where the target's current position gives 1.
#[test]
fn a_shot_strikes_at_its_own_bearing() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1300, 0x1000));
    sim.fire_ammo(
        Obj::Unit(me),
        Obj::Unit(foe),
        Angle(0),
        0,
        Pos::new(0x1000, 0x1000),
        0,
    );
    let mut p = *sim.combat.projectiles.last().expect("a shot");
    p.launch = Pos::new(964, 8180);
    p.landing = Pos::new(1717, 8421);
    assert_eq!(p.bearing(), crate::movement::find_angle(753, 241));
    assert_eq!(
        combat::flank_level(crate::movement::Angle(724_631_552), p.bearing()),
        Some(2),
        "run112's own numbers: 1/7's facing on 770 and 0/9's shot"
    );
}

/// **A hit marks the whole squad in danger, and every figure's guy 0**
/// (item 530, `docs/ORDERS.md` §22). `Object::take_damage@00652020`
/// calls `Unit::set_in_danger(this, 0)` for any unit hit by anything
/// but attrition. That climbs to the captain and walks `o_down`, so
/// hitting the tail marks the head. The attacker is not the victim's
/// squad and is not marked here.
///
/// Made to fail on purpose: with the call out of `take_damage`, golden
/// chapter one's `in_danger` row parts on 617 on all six hoplites and
/// its word falls back to 774.
#[test]
fn a_hit_on_the_tail_marks_the_whole_squad_in_danger() {
    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let hit = combat::Sixteenths { whole: 5, frac: 0 };
    let taken = sim.take_damage(Obj::Unit(c), hit, Obj::Unit(foe), 10);
    assert!(matches!(taken, Taken::Alive { .. }));
    for f in [a, b, c] {
        assert!(sim.units[f].in_danger, "figure {f} was not marked");
        assert!(
            sim.units[f].guy_flag_0x20,
            "figure {f}'s guy 0 was not marked"
        );
    }
    assert!(
        !sim.units[foe].in_danger,
        "the attacker is not the victim's squad"
    );
}

/// **A hit stamps the struck object's owner's `frame_attacked`, at
/// difficulty below 2** (item 729, `docs/AI.md` §71).
/// `Object::take_damage@00652020:67-71` writes
/// `leaders[owner].frame_attacked = frame` for any combat hit, and
/// `Army::find_target`'s difficulty gate keeps a leader out for 7,200
/// frames after it. This crate wrote the field only from `find_target`,
/// so Great Lakes' human stood at 8186 where the original's stood at
/// 10233, and on 15608 the gate reached the coin the original skips.
///
/// Made to fail on purpose: with the stamp out of `take_damage`, the
/// first assertion reads 0.
#[test]
fn a_hit_stamps_the_struck_owner_s_frame_attacked_below_difficulty_two() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let hit = combat::Sixteenths { whole: 1, frac: 0 };
    sim.ai.lobby.difficulty = 1;
    sim.take_damage(Obj::Unit(me), hit, Obj::Unit(foe), 10_233);
    assert_eq!(
        sim.ai.ai[0].frame_attacked, 10_233,
        "the struck owner's stamp"
    );
    assert_eq!(sim.ai.ai[1].frame_attacked, 0, "never the attacker's");
    sim.ai.lobby.difficulty = 2;
    sim.take_damage(Obj::Unit(me), hit, Obj::Unit(foe), 10_300);
    assert_eq!(
        sim.ai.ai[0].frame_attacked, 10_233,
        "difficulty 2 and above: no stamp"
    );
}

/// **An attacker marks its own squad and its target's on every
/// `Unit::work`** (`0060d180:283-313`), whether or not it strikes:
/// the mark is above the dispatch, keyed on the action being an
/// `ATTACK` with a target. A target out of reach is still marked.
#[test]
fn an_attack_order_marks_both_squads_on_its_own_work() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x6000, 0x1000));
    sim.add_attack_order(
        me,
        Obj::Unit(foe),
        crate::orders::QueuePos::First,
        false,
        false,
    );
    assert!(!sim.units[me].in_danger && !sim.units[foe].in_danger);
    sim.work(me, 1);
    assert!(sim.units[me].in_danger, "the attacker marks itself");
    assert!(sim.units[foe].in_danger, "and the unit it names");
}

/// **A reloading unit handed a fresh attack does not turn: it asks for
/// the idle** (item 530, `Unit::fight@005fd4d0:100-127`). The first
/// reading had it turn toward the target and return, and golden
/// chapter one's `1/7` on 774 says otherwise: heading unchanged, and
/// one `Guy::set_anim+0x97a` under `Unit::fight+0x169`, which is the
/// chapter's word. Guy 0 already aimed at the target asks for nothing.
#[test]
fn a_reloading_unit_asks_for_the_idle_and_does_not_turn() {
    for aimed in [false, true] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
        let foe = put(&mut sim, 1, ty, Pos::new(0x6000, 0x3000));
        let mut g = crate::units::anim::Guy::fresh(0);
        g.anim = crate::units::anim::WALK;
        g.aim = aimed.then_some(Obj::Unit(foe));
        sim.units[me].guys = vec![g];
        sim.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::First,
            false,
            false,
        );
        sim.units[me].combat.recharging = 13;
        let heading = sim.units[me].movement.heading;
        sim.work(me, 1);
        assert_eq!(
            sim.units[me].movement.heading, heading,
            "aimed {aimed}: a reloading unit does not turn"
        );
        let asked = sim.units[me].guys[0].anim != crate::units::anim::WALK;
        assert_eq!(asked, !aimed, "aimed {aimed}: the idle request");
    }
}

/// **The reload gate tests guy 0's aim against the order's target**
/// (item 4779, `docs/RECGAME.md` §13.3; `Unit::fight@005fd4d0:111`–`:121`,
/// the attack order's `+0x8`/`+0xc` against guy 0's `+0x8e`/`+0x9f`).
/// `combat.target` is the step's own copy, and a retarget can leave it
/// behind the order. run1799's `1/109` (TI 283) on 4811 was recharging
/// 22 on a fresh order at `2/101` with its aim and `combat.target` both
/// still on `2/58`: theirs rolled the idle, ours did not. Here the
/// order names `ordered` and `combat.target` names `stale`. Aimed at the
/// stale copy, the unit asks for the idle; aimed at the order's target, it
/// asks for nothing.
#[test]
fn the_reload_gate_reads_the_order_s_target_not_the_unit_s_copy() {
    for (aim_at_order, asks) in [(false, true), (true, false)] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
        let ordered = put(&mut sim, 1, ty, Pos::new(0x6000, 0x3000));
        let stale = put(&mut sim, 1, ty, Pos::new(0x6400, 0x3000));
        sim.add_attack_order(
            me,
            Obj::Unit(ordered),
            crate::orders::QueuePos::First,
            false,
            false,
        );
        sim.units[me].combat.target = Some(Obj::Unit(stale));
        let mut g = crate::units::anim::Guy::fresh(0);
        g.anim = crate::units::anim::WALK;
        g.aim = Some(Obj::Unit(if aim_at_order { ordered } else { stale }));
        sim.units[me].guys = vec![g];
        sim.units[me].combat.recharging = 13;
        sim.work(me, 1);
        let asked = sim.units[me].guys[0].anim != crate::units::anim::WALK;
        assert_eq!(
            asked, asks,
            "aimed at the order's target {aim_at_order}: the idle request"
        );
    }
}

/// **The attack-move looks around one frame in fifteen, phased by
/// `o`, and stacks what it finds `QUEUE_FIRST`** (item 530,
/// `Unit::do_attack_to@005f2320`). This crate's attack-move never
/// looked, so golden chapter one's `1/7` walked past `0/8` on 773
/// where the original's took an `ATTACK` above its march.
#[test]
fn the_attack_move_looks_around_one_frame_in_fifteen() {
    for (frame, looks) in [(15, true), (16, false)] {
        let (mut sim, ty) = at_war();
        let me = put(&mut sim, 0, ty, Pos::new(0x1200, 0x1200));
        let foe = put(&mut sim, 1, ty, Pos::new(0x1300, 0x1200));
        let dest = Pos::new(0x4000, 0x1200);
        sim.units[me].index = 0;
        sim.add_move_order(
            me,
            dest,
            crate::orders::MoveKind::AttackTo,
            crate::orders::QueuePos::New,
            true,
        );
        let dest = sim.units[me].orders[0]
            .move_dest()
            .expect("the attack-move");
        sim.do_attack_to_tail(me, frame, dest);
        let front = sim.units[me]
            .orders
            .front()
            .map(crate::orders::Order::index);
        assert_eq!(
            front == Some(crate::orders::index::ATTACK),
            looks,
            "frame {frame}: {:?}",
            sim.units[me].orders
        );
        if looks {
            assert_eq!(sim.units[me].combat.target, Some(Obj::Unit(foe)));
            assert_eq!(
                sim.units[me].orders.back().map(crate::orders::Order::index),
                Some(crate::orders::index::ATTACK_TO),
                "the attack-move stays under the attack"
            );
        }
    }
}

/// **An attack-move drops an aircraft it cannot bring down** (item
/// 4723, `Object::find_nearby_target@00648da0`'s add, lines 552–557):
/// a searcher not guarding, under an `ATTACK_TO`, whose winner is of
/// the air domain and who lacks `ANTI_AIR` returns −1 with no order,
/// after the winner's `targeted` bump. A helicopter is a valid target
/// to any ranged searcher that is not siege, a tank, a missile or a
/// bomber (`006474ee`), so the search does find it. Row 133's
/// Flamethrower `2/73` and the Attack Helicopter `1/36` on run1797's
/// 3632. With `ANTI_AIR` the same find is taken above the march.
#[test]
fn an_attack_move_drops_an_aircraft_it_cannot_bring_down() {
    for anti_air in [false, true] {
        let (mut sim, land) = at_war();
        let mut gun = sim.tables.unit_types[land].clone();
        gun.combat.max_range = 6;
        if anti_air {
            gun.combat.obj_masks |= crate::combat::mask::ANTI_AIR;
        }
        let gun = sim.add_unit_type(gun);
        let mut heli = sim.tables.unit_types[land].clone();
        heli.combat.domain = Domain::Air;
        heli.cols.unit_flags = crate::ai::ai_load::uflags::FLAG_HELICOPTER;
        let heli = sim.add_unit_type(heli);
        let me = put(&mut sim, 0, gun, Pos::new(0x1200, 0x1200));
        let foe = put(&mut sim, 1, heli, Pos::new(0x1300, 0x1200));
        sim.units[me].index = 0;
        sim.add_move_order(
            me,
            Pos::new(0x4000, 0x1200),
            crate::orders::MoveKind::AttackTo,
            crate::orders::QueuePos::New,
            true,
        );
        let dest = sim.units[me].orders[0]
            .move_dest()
            .expect("the attack-move");
        assert!(sim.valid_target_const(Obj::Unit(me), Obj::Unit(foe)));
        assert_eq!(
            sim.nearby_add_refuses_air(me, Obj::Unit(foe)),
            !anti_air,
            "anti_air {anti_air}: the refusal"
        );
        let targeted = sim.units[foe].combat.targeted;
        sim.do_attack_to_tail(me, 15, dest);
        assert_eq!(
            sim.units[foe].combat.targeted,
            targeted + 1,
            "anti_air {anti_air}: the winner is bumped either way"
        );
        let kinds: Vec<_> = sim.units[me]
            .orders
            .iter()
            .map(crate::orders::Order::index)
            .collect();
        if anti_air {
            assert_eq!(
                kinds,
                vec![
                    crate::orders::index::ATTACK,
                    crate::orders::index::ATTACK_TO
                ]
            );
            assert_eq!(sim.units[me].combat.target, Some(Obj::Unit(foe)));
        } else {
            assert_eq!(kinds, vec![crate::orders::index::ATTACK_TO]);
            assert_eq!(sim.units[me].combat.target, None);
        }
    }
}

#[test]
fn a_strike_reseats_tracked_crew_before_requesting_their_attack() {
    let (mut sim, ty) = at_war();
    let at = Pos::new(4632, 4632);
    let me = put(&mut sim, 0, ty, at);
    let foe = put(&mut sim, 1, ty, Pos::new(at.x + 192, at.y));
    sim.units[me].movement.heading = Angle::NORTH;
    sim.units[me].movement.facing = Angle::NORTH;
    sim.units[me].guys.push(crate::units::anim::Guy::fresh(-1));
    let mut crew = sim.units[me].guys[0];
    crew.follow = Some(crate::units::anim::Follow {
        body: crate::movement::Body::at(Pos::new(at.x + 48, at.y)),
        des: Pos::new(at.x + 48, at.y),
        facing: Angle::NORTH,
        des_angle: Angle::NORTH,
        track: (48, 0),
    });
    sim.units[me].guys.push(crew);
    sim.fight(me, Obj::Unit(foe), 0);
    let crew = sim.units[me].guys[1];
    let follow = crew.follow.unwrap();
    assert_eq!(sim.units[me].movement.heading, Angle::EAST);
    assert_eq!(sim.units[me].movement.facing, Angle::NORTH);
    assert_eq!(
        sim.units[me].guys[0].pending_attack, 1,
        "the gun still owes its turn"
    );
    assert_eq!(follow.body.pos, follow.des);
    assert_eq!(follow.facing, follow.des_angle);
    assert_eq!(crew.pending_attack, 0, "the crew can attack immediately");
    assert_eq!(crate::units::anim::category(crew.anim), 12);
}

#[test]
fn packed_ai_siege_takes_its_army_target_before_the_attack_move_search() {
    use crate::orders::{Body, MoveKind, QueuePos};
    for case in [
        "inside",
        "boundary",
        "human",
        "unpacked",
        "not siege",
        "easiest",
        "no target",
        "hold fire",
    ] {
        let (mut sim, foe_ty) = at_war();
        sim.cities.nation[0].human = case == "human";
        sim.ai.lobby.difficulty = if case == "easiest" { 0 } else { 5 };
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 40,
                max_range: 4,
                packs: true,
                siege: case != "not siege",
                uber_size: 1,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        let at = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, ty, at);
        sim.units[me].combat.packed = case != "unpacked";
        if case == "hold fire" {
            sim.units[me].combat.stance = combat::Stance::HoldFire;
        }
        let limit = sim.tables.tuning.unit_respond_range * 0x180;
        let distance = if case == "boundary" {
            limit
        } else {
            limit - 48
        };
        let foe = put(&mut sim, 1, foe_ty, Pos::new(at.x + distance + 48, at.y));
        assert_eq!(sim.attack_dist(Obj::Unit(me), Obj::Unit(foe)), distance);
        let army = sim.init_army(0, None);
        sim.army_add_unit(0, army, me);
        sim.ai.armies[0].list[army].target = (case != "no target").then_some(Obj::Unit(foe));
        let dest = Pos::new(0x6000, 0x1200);
        sim.add_move_order(me, dest, MoveKind::AttackTo, QueuePos::New, true);
        let dest = sim.units[me].orders[0].move_dest().unwrap();
        sim.do_attack_to_tail(me, 15, dest);
        let mandatory = matches!(sim.units[me].orders.front().map(|o| &o.body),
            Some(Body::Attack(_)) if sim.units[me].combat.mandatory);
        assert_eq!(
            mandatory,
            case == "inside",
            "{case}: {:?}",
            sim.units[me].orders
        );
        if mandatory {
            assert_eq!(sim.units[me].combat.target, Some(Obj::Unit(foe)));
            assert_eq!(
                sim.units[me].orders.back().unwrap().index(),
                crate::orders::index::ATTACK_TO
            );
            assert_eq!(
                sim.units[foe].combat.targeted, 0,
                "the normal search was bypassed"
            );
        }
    }
}

/// A computer's packed siege engine of `army`, idle at (0x1200,
/// 0x1200), and a foe `distance` east of it as the army's target.
fn idle_packed_engine(distance: i32, in_army: bool) -> (Sim, usize, usize) {
    let (mut sim, foe_ty) = at_war();
    sim.cities.nation[0].human = false;
    sim.ai.lobby.difficulty = 5;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 40,
            max_range: 4,
            packs: true,
            siege: true,
            combat_role: true,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let at = Pos::new(0x1200, 0x1200);
    let me = put(&mut sim, 0, ty, at);
    sim.units[me].combat.packed = true;
    let foe = put(&mut sim, 1, foe_ty, Pos::new(at.x + distance + 48, at.y));
    if in_army {
        let army = sim.init_army(0, None);
        sim.army_add_unit(0, army, me);
        sim.ai.armies[0].list[army].target = Some(Obj::Unit(foe));
    }
    (sim, me, foe)
}

/// **The idle think takes the army's target first** (item 2864,
/// `docs/AI.md` §238): `think_attack`'s `find_melee_target` reaches
/// `find_nearby_target@00648da0:198`'s shortcut, so a packed computer
/// siege engine of an army with a target is given it `QUEUE_FIRST`
/// and **mandatory** — the peace pair's MLRS `1/124` on 6820. Out of
/// an army the same engine searches, and a packed computer engine must
/// reach what it takes, so at this distance it takes nothing.
#[test]
fn an_idle_packed_engine_takes_its_army_target_mandatory() {
    for in_army in [true, false] {
        let limit = at_war().0.tables.tuning.unit_respond_range * 0x180;
        let (mut sim, me, foe) = idle_packed_engine(limit - 48, in_army);
        sim.units[me].idle = 1;
        sim.think(me, 1);
        let attacking = sim.order_type(me) == crate::orders::index::ATTACK
            && sim.units[me].combat.target == Some(Obj::Unit(foe));
        assert_eq!(
            attacking && sim.units[me].combat.mandatory,
            in_army,
            "in_army {in_army}: {:?}",
            sim.units[me].orders
        );
    }
}

/// **`find_new_target`'s and `Group::target_opportunity`'s searches
/// take the shortcut too** (item 3654, `docs/AI.md` §336.2): it sits
/// inside `find_nearby_target@00648da0:198`–`222`, ahead of the add
/// flag, so every `find_melee_target` caller reaches it. The Lakota
/// Gunpowder pair's decoy Bombards `1/180` and `1/185` took the army's
/// `0/2000` there `mandatory 1` on 4477, and `1/185` walked its ring.
/// Out of an army the engine searches, and at this distance takes
/// nothing.
#[test]
fn find_new_target_and_target_opportunity_take_the_army_target_mandatory() {
    for (arm, in_army) in [
        ("find_new_target", true),
        ("find_new_target", false),
        ("target_opportunity", true),
        ("target_opportunity", false),
    ] {
        let limit = at_war().0.tables.tuning.unit_respond_range * 0x180;
        let (mut sim, me, foe) = idle_packed_engine(limit - 48, in_army);
        if arm == "find_new_target" {
            sim.find_new_target(me, false);
        } else {
            sim.find_melee_target_added_in(me, limit * 2);
        }
        let attacking = sim.order_type(me) == crate::orders::index::ATTACK
            && sim.units[me].combat.target == Some(Obj::Unit(foe));
        assert_eq!(
            attacking && sim.units[me].combat.mandatory,
            in_army,
            "{arm}, in_army {in_army}: {:?}",
            sim.units[me].orders
        );
    }
}

/// **The member search's add is `find_nearby_target`'s queue choice**
/// (item 4837, `docs/COMBAT.md` §95): `Group::target_opportunity`'s
/// member arm calls `find_melee_target(…, 0, 1, 0)`, whose fourth argument
/// is the search's add flag, so a captain with **nothing in front** and no
/// `DEFENSIVE` stance takes the attack `QUEUE_NEW`, which clears the path;
/// a `DEFENSIVE` one takes it `QUEUE_FIRST` and keeps the node. Row 93's
/// Howitzer `2/117` on 8488: its attack-move had died at its last node
/// that frame, leaving the sidestep node beneath, and theirs' path reads 0.
#[test]
fn the_member_search_adds_new_on_an_empty_list_and_clears_the_path() {
    for stance in [
        crate::combat::Stance::Aggressive,
        crate::combat::Stance::Defensive,
    ] {
        let (mut sim, ty) = at_war();
        sim.tables.unit_types[ty].combat.combat_role = true;
        let at = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, ty, at);
        let foe = put(&mut sim, 1, ty, Pos::new(at.x + 300, at.y));
        sim.units[me].captain = true;
        sim.units[me].combat.stance = stance;
        sim.units[me].path.push(crate::orders::PathData {
            to: at,
            tolerance: 0,
            flags: crate::orders::path_flag::SIDESTEP,
        });
        assert!(sim.units[me].orders.is_empty());
        let found = sim.find_melee_target_added_in(me, 0x600);
        assert_eq!(
            found,
            Some(Obj::Unit(foe)),
            "{stance:?}: the search finds the foe"
        );
        assert_eq!(
            sim.order_type(me),
            crate::orders::index::ATTACK,
            "{stance:?}: {:?}",
            sim.units[me].orders
        );
        let kept = sim.units[me].path.len();
        let want = usize::from(stance == crate::combat::Stance::Defensive);
        assert_eq!(kept, want, "{stance:?}: the path's nodes after the add");
    }
}

/// **The member walk is over the live array** (item 4853,
/// `docs/RECGAME.md` §7.1): `Group::target_opportunity@007107d0` reads
/// member `local_18` off `+0x8cc` and the count `+0xc` afresh on every
/// pass (`710880`, `710a69`), so when a member's search prunes the group
/// (`find_nearby_target`'s `Group::normalize`) the members after the
/// dropped one slide down a slot, and the one that slides onto the
/// current slot is never asked. Group `[dead, a, b, c]`: `a`'s find drops
/// the dead member, `b` lands on slot 1, where the walk stands, and the
/// walk goes on to `c`. The 2017 sample on 17341 (run1857b's packet):
/// `2/42`'s find drops the dead `2/103`, and `2/87` is skipped.
#[test]
fn a_prune_inside_the_member_walk_skips_the_member_that_slides_under_it() {
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.combat_role = true;
    sim.frame = 100;
    let at = Pos::new(0x1200, 0x1200);
    let foe = put(&mut sim, 1, ty, Pos::new(at.x + 300, at.y));
    let mut ids = Vec::new();
    for k in 0..4 {
        let u = put(&mut sim, 0, ty, Pos::new(at.x, at.y + 48 * k));
        sim.units[u].captain = true;
        ids.push(u);
    }
    let [dead, a, b, c] = ids[..] else {
        unreachable!()
    };
    let mut g = crate::groups::group::Group {
        who: 0,
        army: None,
        pushed: None,
        scratch: None,
        list: ids.clone(),
    };
    assert!(sim.push_group(&mut g, true));
    let seat = crate::groups::group::Seat::Pushed(sim.orders.pushed.len() - 1);
    sim.units[dead].health = 0;
    sim.group_target_opportunity(seat, Obj::Unit(foe), dead, false);
    assert_eq!(
        sim.seat_list(seat),
        &vec![a, b, c],
        "a's find pruned the dead"
    );
    for (u, want) in [(a, true), (b, false), (c, true)] {
        assert_eq!(
            sim.order_type(u) == crate::orders::index::ATTACK,
            want,
            "member {u}: {:?}",
            sim.units[u].orders
        );
    }
}

/// **The member walk admits a member on the slot's bit** (item 5434,
/// `docs/RECGAME.md` §199): `Group::target_opportunity@007107d0:51` asks
/// each member's vslot `+8`, `SubObjectData::is_active@0046cda0`
/// (`flags & 1`), never its hit points, so a member open past its hits
/// is retargeted with the rest. Row 29 on 14,317 (run2821's packet):
/// `4/43`'s `think_attack` hands group 259 `5/112`, and the walk reaches
/// `4/42` (health −10, flags 0x01), whose order on `7/2030` is killed for
/// the attack on `5/112`. A member closed at no hits is still passed.
#[test]
fn the_member_walk_asks_a_member_open_past_its_hits() {
    for open in [true, false] {
        let (mut sim, ty) = at_war();
        sim.tables.unit_types[ty].combat.combat_role = true;
        sim.frame = 100;
        let at = Pos::new(0x1200, 0x1200);
        let foe = put(&mut sim, 1, ty, Pos::new(at.x + 300, at.y));
        let asker = put(&mut sim, 0, ty, at);
        let m = put(&mut sim, 0, ty, Pos::new(at.x, at.y + 48));
        sim.units[asker].captain = true;
        sim.units[m].captain = true;
        let mut g = crate::groups::group::Group {
            who: 0,
            army: None,
            pushed: None,
            scratch: None,
            list: vec![asker, m],
        };
        assert!(sim.push_group(&mut g, true));
        let seat = crate::groups::group::Seat::Pushed(sim.orders.pushed.len() - 1);
        sim.units[m].health = -10;
        sim.units[m].open_past_hits = open;
        assert_eq!(sim.units[m].open(), open);
        sim.group_target_opportunity(seat, Obj::Unit(foe), asker, true);
        assert_eq!(
            sim.order_type(m) == crate::orders::index::ATTACK
                && sim.units[m].combat.target == Some(Obj::Unit(foe)),
            open,
            "open {open}: {:?}",
            sim.units[m].orders
        );
    }
}

/// **`Group::action_attack`'s member search takes the shortcut too**
/// (item 3690, `docs/AI.md` §348.2): its `find_melee_target(maxd,
/// &ww, 0, 0, word)` reaches `find_nearby_target`'s head, whose add
/// (`00649263`, theirs' `find_nearby_target+0x4c8`) is ahead of the
/// add flag. The American Industrial pair's packed Artillery `1/131`,
/// halted by its group's attack on the Citizen `0/10`, took the army's
/// `0/2000` `mandatory 1` on 5678. Out of an army the search finds
/// nothing a packed engine can reach, and it is ordered on the group's
/// own target. The member's own `QUEUE_NEW` add follows the shortcut's
/// here as in theirs (`action_attack+0xeb1`); whether `mandatory`
/// survives it is the army group's insert, which this bare fixture
/// does not stage — run1356's widening pins that value on block 5679.
#[test]
fn group_action_attack_s_member_search_takes_the_army_target() {
    for in_army in [true, false] {
        let limit = at_war().0.tables.tuning.unit_respond_range * 0x180;
        let (mut sim, me, foe) = idle_packed_engine(limit - 48, in_army);
        let foe_ty = sim.units[foe].ty.unwrap();
        let at = sim.units[me].pos;
        let blocker = put(&mut sim, 1, foe_ty, Pos::new(at.x, at.y + 600));
        let g = match sim.army_of(me) {
            Some(slot) => sim.army_group(0, slot),
            None => crate::groups::group::Group {
                who: 0,
                army: None,
                pushed: None,
                scratch: None,
                list: vec![me],
            },
        };
        sim.group_action_attack(
            &g,
            Obj::Unit(blocker),
            false,
            crate::orders::QueuePos::First,
            0,
        );
        let want = if in_army { foe } else { blocker };
        assert_eq!(
            sim.units[me].combat.target,
            Some(Obj::Unit(want)),
            "in_army {in_army}: {:?}",
            sim.units[me].orders
        );
    }
}

/// **An idle melee-and-ranged type searches at its second range**
/// (`Unit::think_attack@005f5a80:167`–`174`, item 3383, `docs/AI.md`
/// §291): a type whose flags carry `0x400` has `max_range` 0 and its
/// range in `second_max_range`; `think_attack` swaps the second in for
/// its `find_melee_target`, whose radius at a `DEFENSIVE` stance is
/// `max(r × 0xc0, unit_defensive_respond_range × 0xc0)` — 1728 at the
/// Gun Mahout's 9 against a melee type's 768. A foe 1200 off is found
/// with the flag and not without it.
#[test]
fn an_idle_melee_and_ranged_type_searches_at_its_second_range() {
    for flagged in [true, false] {
        let (mut sim, foe_ty) = at_war();
        sim.cities.nation[0].human = false;
        sim.ai.lobby.difficulty = 5;
        let mut ty = crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 40,
                max_range: 0,
                second_max_range: 9,
                combat_role: true,
                uber_size: 1,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        };
        if flagged {
            ty.cols.unit_flags |= crate::ai::ai_load::uflags::MELEE_AND_RANGED;
        }
        let ty = sim.add_unit_type(ty);
        let at = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, ty, at);
        let foe = put(&mut sim, 1, foe_ty, Pos::new(at.x + 1200, at.y));
        sim.units[me].combat.stance = combat::Stance::Defensive;
        sim.units[me].idle = 1;
        sim.think(me, 1);
        assert_eq!(
            sim.units[me].combat.target == Some(Obj::Unit(foe)),
            flagged,
            "flagged {flagged}: {:?}",
            sim.units[me].orders
        );
        assert_eq!(sim.combat.second_range, None);
    }
}

/// **A melee-and-ranged searcher takes nothing of the sea** (item 5220,
/// `docs/RECGAME.md` §95; `Object::find_nearby_target@00648da0:65`–`71`,
/// `:328`–`:331`): `local_50` is a unit searcher whose type carries
/// `unit_flags & 0x400`, and with it a candidate whose type's `+0x218` is
/// 1 is skipped before `check_target`, so neither the find nor `near` is
/// written. The cavalry archer's call (`param_4`) is exempt. Row 63's
/// 7275: the Culverin Mahout `3/109` (TI 264) takes nothing where ours
/// took the Man o' War `2/57` (TI 344). A land foe is still taken, and an
/// unflagged searcher takes the ship.
#[test]
fn a_melee_and_ranged_searcher_takes_nothing_of_the_sea() {
    for (flagged, sea, cavarch, taken) in [
        (true, true, false, false),
        (true, false, false, true),
        (false, true, false, true),
        (true, true, true, true),
    ] {
        let (mut sim, ty) = at_war();
        let mut mine = sim.tables.unit_types[ty].clone();
        if flagged {
            mine.cols.unit_flags |= uflags::MELEE_AND_RANGED;
        }
        let mine = sim.add_unit_type(mine);
        let mut theirs = sim.tables.unit_types[ty].clone();
        if sea {
            theirs.combat.domain = Domain::Sea;
        }
        let theirs = sim.add_unit_type(theirs);
        let at = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, mine, at);
        let foe = put(&mut sim, 1, theirs, Pos::new(at.x + 600, at.y));
        let found = sim.find_nearby_target_as(Obj::Unit(me), 0x1000, 0, cavarch);
        let case = format!("flagged {flagged}, sea {sea}, cavarch {cavarch}");
        assert_eq!(found == Some(Obj::Unit(foe)), taken, "{case}: {found:?}");
        assert_eq!(
            sim.units[me].near == Some(Obj::Unit(foe)),
            taken,
            "{case}: near"
        );
    }
}

/// **Holding fire refuses the search only off duty** (item 5221,
/// `docs/RECGAME.md` §99; `Unit::find_melee_target@005ff9c0:92`–`101`): the
/// `get_combat_stance() > 4` refusal at `LAB_005ffbb2` is reached by a call
/// whose `param_3` (`cavarch`) is 0 only when `Unit::on_duty@005fff70`
/// answers 0. Row 123's Arquebusiers `5/48` (TI 98), stance 5 on both
/// sides, on its army's `ATTACK_TO` took the Citizen `2/20` on 21912 in
/// theirs and nothing in ours. Idle, the same unit takes nothing, and the
/// cavalry archer's call refuses on duty too.
#[test]
fn a_unit_holding_fire_searches_on_duty() {
    use crate::orders::{MoveKind, QueuePos};
    for (attack_move, cavarch, taken) in [
        (true, false, true),
        (false, false, false),
        (true, true, false),
    ] {
        let (mut sim, ty) = at_war();
        sim.tables.unit_types[ty].combat.combat_role = true;
        let at = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, ty, at);
        let foe = put(&mut sim, 1, ty, Pos::new(at.x + 600, at.y));
        sim.units[me].combat.stance = combat::Stance::HoldFire;
        if attack_move {
            sim.add_move_order(
                me,
                Pos::new(0x3000, 0x1200),
                MoveKind::AttackTo,
                QueuePos::First,
                false,
            );
        }
        let found = sim.find_melee_target_as(me, -1, 0, cavarch);
        let case = format!("attack-move {attack_move}, cavarch {cavarch}");
        assert_eq!(found == Some(Obj::Unit(foe)), taken, "{case}: {found:?}");
        assert_eq!(found.is_some(), taken, "{case}: nothing else is taken");
    }
}

/// **A unit holding fire chases the attack it holds** (item 5223,
/// `docs/RECGAME.md` §102): `Unit::do_attack@005f1b80` and
/// `Unit::fight@005fd4d0` read no HOLD_FIRE, so a found, non-mandatory
/// `ATTACK` on a target out of range pushes the approach move above it
/// whatever the stance. Row 123's Arquebusiers `5/48` on 21914: its search
/// on duty took `2/20` out of range, and theirs walks.
#[test]
fn a_unit_holding_fire_chases_the_attack_it_holds() {
    use crate::orders::{QueuePos, index};
    for stance in [combat::Stance::Aggressive, combat::Stance::HoldFire] {
        let (mut sim, ty) = at_war();
        sim.cities.nation[0].human = false;
        sim.ai.lobby.difficulty = 5;
        sim.tables.unit_types[ty].combat.combat_role = true;
        let at = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, ty, at);
        let foe = put(&mut sim, 1, ty, Pos::new(at.x + 0x1800, at.y));
        sim.units[me].combat.stance = stance;
        sim.add_attack_order(me, Obj::Unit(foe), QueuePos::New, false, false);
        sim.work(me, 16);
        let kinds: Vec<u8> = sim.units[me].orders.iter().map(|o| o.index()).collect();
        assert_eq!(
            kinds.last(),
            Some(&index::ATTACK),
            "{stance:?}: the attack stays below: {kinds:?}"
        );
        assert!(
            matches!(kinds.first(), Some(&index::MOVE_TO | &index::EXPLORE_TO)),
            "{stance:?}: the approach stands above it: {kinds:?}"
        );
    }
}

/// **A mandatory attack chases where a found one re-searches**
/// (`Unit::fight@005fd4d0:1051`, `5fe108`/`5fe135`; item 2864): a
/// packer's out-of-range attack carrying `mandatory` (`fight`'s third
/// argument) skips `find_new_target` and the STAND_GROUND gate and
/// walks to `find_attack_pos`'s spot — the MLRS `1/124` on 6821, whose
/// ring is theirs' six draws. Without the bit the packer's attack is
/// killed and re-found, and a packer (stance 2, off duty) stands.
#[test]
fn a_mandatory_packer_chases_without_a_re_search() {
    use crate::orders::{QueuePos, index};
    for mandatory in [true, false] {
        let (mut sim, me, foe) = idle_packed_engine(0x1800, false);
        sim.units[me].combat.stance = combat::Stance::StandGround;
        sim.add_attack_order(me, Obj::Unit(foe), QueuePos::New, mandatory, false);
        sim.work(me, 15);
        let kinds: Vec<u8> = sim.units[me].orders.iter().map(|o| o.index()).collect();
        if mandatory {
            assert_eq!(
                kinds,
                [index::MOVE_TO, index::ATTACK],
                "the chase stands above it"
            );
            assert!(sim.units[me].combat.mandatory);
        } else {
            assert!(
                !kinds.contains(&index::MOVE_TO),
                "a found attack re-searches and stands: {kinds:?}"
            );
        }
    }
}

/// run190's guard, in miniature: a player's chariot-ranged unit on its
/// post (3480, 12264) guarding a standing wagon, with an attack on an
/// enemy stacked above its `GUARD`.
fn guard_on_post(enemy_at: Pos) -> (Sim, usize, usize) {
    let (mut sim, ty) = at_war();
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = true;
    let mut t = sim.tables.unit_types[ty].clone();
    t.combat.max_range = 8;
    // A chariot is a combat unit (`role & 0x10000`), which is what puts
    // a guard on duty (`Unit::on_duty@005fff70`, item 1040).
    t.combat.combat_role = true;
    let chariot = sim.add_unit_type(t);
    let post = Pos::new(3480, 12264);
    let wagon = put(&mut sim, 0, chariot, Pos::new(3456, 11904));
    let guard = put(&mut sim, 0, chariot, post);
    let enemy = put(&mut sim, 1, chariot, enemy_at);
    sim.add_guard_order(guard, wagon, 0, 372, crate::orders::QueuePos::New);
    if let crate::orders::Body::Guard(g) = &mut sim.units[guard].orders[0].body {
        g.guard = post;
    }
    (sim, guard, enemy)
}

/// A frame off `do_guard`'s two sixteen-frame phases and the review's.
fn off_phase(sim: &Sim, u: usize) -> i64 {
    let o = i64::from(sim.units[u].index);
    (3 - o).rem_euclid(16) + 16
}

/// **A guard's attack is leashed to its post** (`Unit::fight@005fd4d0`
/// `005fdd0c`, `check_target@00649e00`'s guarding arm,
/// `docs/COMBAT.md` §63.1–§63.2). run190's own tick 1036: the enemy on
/// (3356, 14040) is ≈1,780 from the post, past `8 × 2 × 0x60` = 1,536,
/// so the unrecharged `fight` kills the attack with no draw, and the
/// guard's own search, leashed too, finds nothing and leaves `near`
/// empty. At 1,400 the attack stands.
///
/// Made to fail first with the arm removed from `do_attack`: the
/// attack stood and fired, the chapter's 1037 rows.
#[test]
fn a_guard_drops_an_attack_whose_target_leaves_its_leash() {
    let (mut sim, guard, enemy) = guard_on_post(Pos::new(3356, 14040));
    sim.add_attack_order(
        guard,
        Obj::Unit(enemy),
        crate::orders::QueuePos::First,
        false,
        false,
    );
    let seed = sim.rng.seed;
    let f = off_phase(&sim, guard);
    sim.work(guard, f);
    assert_eq!(sim.order_type(guard), crate::orders::index::GUARD);
    assert_eq!(
        sim.units[guard].orders.len(),
        1,
        "{:?}",
        sim.units[guard].orders
    );
    assert_eq!(
        sim.units[guard].near, None,
        "the leashed search saw nothing"
    );
    assert_eq!(sim.rng.seed, seed, "a human's guard spends no draw");

    let (mut sim, guard, enemy) = guard_on_post(Pos::new(3480, 13664));
    sim.add_attack_order(
        guard,
        Obj::Unit(enemy),
        crate::orders::QueuePos::First,
        false,
        false,
    );
    let f = off_phase(&sim, guard);
    sim.work(guard, f);
    assert_eq!(
        sim.units[guard].combat.target,
        Some(Obj::Unit(enemy)),
        "inside the leash the attack stands"
    );
}

/// **The guard's search is leashed and centred on its post**
/// (`find_nearby_target@00648da0`'s `local_2c`, §63.3): the enemy at
/// ≈1,635 from the post is inside the search's radius, and an idle
/// unit on the same spot takes it; a guard does not, and its `near`
/// stays empty. Parked 705's non-re-engagement, in miniature.
///
/// Made to fail first with the leash out of the candidate loop.
#[test]
fn a_guard_s_search_refuses_what_is_past_its_leash() {
    let (mut sim, guard, enemy) = guard_on_post(Pos::new(3384, 13896));
    assert_eq!(sim.find_melee_target(guard, -1), None);
    assert_eq!(sim.units[guard].near, None);
    sim.units[guard].orders.clear();
    assert_eq!(
        sim.find_melee_target(guard, -1),
        Some(Obj::Unit(enemy)),
        "unleashed, the same unit takes it"
    );
}

/// **A guard's attack on a building takes no chase** (`Unit::
/// find_attack_pos@00601280`'s `local_34 == 0xc`, `6015ea`, and
/// `fight`'s failure arm `5fe3f8`, `docs/AI.md` §138). A melee guard on
/// its post, its attack on an enemy building inside the leash but out
/// of reach: `find_attack_pos` reads the unit's **activity**, the
/// `GUARD` under the attack, refuses with no draw, and `fight` drops
/// the attack — the guard stands on its post. run662's Elite Pikeman
/// `1/115` on 17318, a lone `GUARD` on block 17319.
///
/// Made to fail first with the head order read in place of the
/// activity: the ring walk spent its draws and the chase went in front
/// (`[MoveTo, Attack, Guard]`).
#[test]
fn a_guard_s_attack_on_a_building_takes_no_chase() {
    let (mut sim, guard, _) = guard_on_post(Pos::new(3384, 13896));
    let ty = sim.units[guard].ty.unwrap();
    let mut melee = sim.tables.unit_types[ty].clone();
    melee.combat.max_range = 0;
    let melee = sim.add_unit_type(melee);
    sim.units[guard].ty = Some(melee);
    let b = sim.add_building(1, Pos::new(3480, 13200), 0);
    sim.buildings[b].hits = 1200;
    sim.buildings[b].health = 1200;
    assert!(!sim.is_in_range(Obj::Unit(guard), Obj::Building(b)));
    sim.add_attack_order(
        guard,
        Obj::Building(b),
        crate::orders::QueuePos::First,
        false,
        false,
    );
    assert!(sim.attack_pos_refused(guard, Obj::Building(b)));
    let seed = sim.rng.seed;
    let f = off_phase(&sim, guard);
    sim.work(guard, f);
    let kinds: Vec<u8> = sim.units[guard].orders.iter().map(|o| o.index()).collect();
    assert_eq!(kinds, [crate::orders::index::GUARD], "no chase in front");
    assert_eq!(sim.rng.seed, seed, "the refusal spends no draw");
}

/// **A human's action order holds its retaliation**
/// (`Unit::target_opportunity@005fffc0`, `LAB_00600877`, §63.4): a
/// player's guard under its `GUARD` (flags `ACTION`) does not answer a
/// hit; the same unit idle does, and so does an AI's guard
/// (`unit_masks & 0x40000`). run190's 1091.
///
/// Made to fail first with the gate removed: the human guard took the
/// attack.
#[test]
fn a_human_guard_does_not_answer_a_hit() {
    let (mut sim, guard, enemy) = guard_on_post(Pos::new(3384, 13896));
    sim.target_opportunity(guard, Obj::Unit(enemy), 1091);
    assert_eq!(sim.order_type(guard), crate::orders::index::GUARD);
    assert_eq!(sim.units[guard].combat.target, None);

    let (mut sim, guard, enemy) = guard_on_post(Pos::new(3384, 13896));
    sim.cities.nation[0].human = false;
    sim.target_opportunity(guard, Obj::Unit(enemy), 1091);
    assert_eq!(
        sim.units[guard].combat.target,
        Some(Obj::Unit(enemy)),
        "an AI's guard"
    );

    let (mut sim, guard, enemy) = guard_on_post(Pos::new(3384, 13896));
    sim.units[guard].orders.clear();
    sim.target_opportunity(guard, Obj::Unit(enemy), 1091);
    assert_eq!(
        sim.units[guard].combat.target,
        Some(Obj::Unit(enemy)),
        "idle"
    );
}

/// **The kill and loss counters count a squad once, at its last figure**
/// (`docs/LEADERS.md` §2.2, item 4176): a figure that is not its squad's
/// captain fails the countable test and steps nothing; the captain, alone
/// now, steps the victim's `units_lost` and the attacker's
/// `units_killed`, with no ally or self test. Attrition's death steps the
/// loss alone.
#[test]
fn a_squad_counts_one_loss_and_one_kill_at_its_last_figure() {
    let (mut sim, ty) = at_war();
    let cap = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let sub = put(&mut sim, 0, ty, Pos::new(0x1030, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    sim.units[sub].captain = false;
    sim.units[sub].o_up = Some(cap);
    sim.units[cap].o_down = Some(sub);
    let kill = combat::Sixteenths {
        whole: 500,
        frac: 0,
    };
    let counts = |sim: &Sim| {
        let (v, k) = (sim.leader_tallies(0), sim.leader_tallies(1));
        (v.units_lost, k.units_killed, v.units_killed, k.units_lost)
    };
    assert!(matches!(
        sim.take_damage(Obj::Unit(sub), kill, Obj::Unit(foe), 10),
        Taken::Died { .. }
    ));
    assert_eq!(
        counts(&sim),
        (0, 0, 0, 0),
        "a member's death counts nothing"
    );
    assert!(matches!(
        sim.take_damage(Obj::Unit(cap), kill, Obj::Unit(foe), 11),
        Taken::Died { .. }
    ));
    assert_eq!(counts(&sim), (1, 1, 0, 0), "the last figure counts once");
    let lone = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1100));
    sim.die_by_attrition(lone, 12);
    assert_eq!(
        counts(&sim),
        (2, 1, 0, 0),
        "attrition: a loss with no killer"
    );
}

/// **The territory step's attack branch on unowned ground** (§4.2 step
/// 4): the victim's `attack_stamp[att]` takes the frame only past a
/// strict 300-frame window, so a blow on frame 300 against the clear's 0
/// stamps nothing, one on 301 stamps, and the next 300 frames are quiet.
/// No other row moves for a unit target, and the attacker's own row
/// never does.
#[test]
fn a_blow_stamps_the_victim_s_attack_row_once_in_three_hundred_frames() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let blow = |sim: &mut Sim, frame: i64| {
        sim.do_damage(
            Obj::Unit(foe),
            Obj::Unit(me),
            crate::movement::Angle(0),
            false,
            1,
            false,
            true,
            frame,
        );
        sim.leader_tallies(0).attack_stamp[1]
    };
    assert_eq!(blow(&mut sim, 300), 0, "exactly 300 does not open it");
    assert_eq!(blow(&mut sim, 301), 301);
    assert_eq!(blow(&mut sim, 601), 301, "601 − 301 is not past 300");
    assert_eq!(blow(&mut sim, 602), 602);
    let v = sim.leader_tallies(0);
    assert_eq!((v.raid_stamp, v.ally_stamp), ([0; 8], [0; 8]));
    assert_eq!(sim.leader_tallies(1).attack_stamp, [0; 8]);
}

/// **The combat rates, end to end** (`docs/LEADERS.md` §3.2, item 4177):
/// every blow steps the attacker's `hits_current_frame` and the victim's
/// `damage_current_frame` by one, whatever it takes; the captain's death
/// steps the attacker's `kills_current_frame` and the victim's
/// `deaths_current_frame` by one; and the fiftieth frame's fold totals the
/// window, folds it ×100 into the averages and clears it. A frame between
/// folds leaves everything standing.
#[test]
fn the_blows_and_the_kill_fold_into_the_rates_on_the_fiftieth_frame() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    for frame in [40, 41] {
        sim.do_damage(
            Obj::Unit(foe),
            Obj::Unit(me),
            crate::movement::Angle(0),
            false,
            1,
            false,
            true,
            frame,
        );
    }
    let kill = combat::Sixteenths {
        whole: 5000,
        frac: 0,
    };
    assert!(matches!(
        sim.take_damage(Obj::Unit(me), kill, Obj::Unit(foe), 42),
        Taken::Died { .. }
    ));
    let (v, k) = (sim.leader_rates(0), sim.leader_rates(1));
    assert_eq!(k.current, [0, 1, 2, 0], "the attacker: one kill, two hits");
    assert_eq!(v.current, [1, 0, 0, 2], "the victim: one death, two blows");
    sim.fold_rates(49);
    assert_eq!(sim.leader_rates(1).current, [0, 1, 2, 0], "no fold off 50");
    sim.fold_rates(50);
    let (v, k) = (sim.leader_rates(0), sim.leader_rates(1));
    assert_eq!((k.current, v.current), ([0; 4], [0; 4]));
    assert_eq!(k.fifteen, [0, 1, 2, 0]);
    assert_eq!(v.fifteen, [1, 0, 0, 2]);
    // deaths, kills, hits, damage: `(c + 0) >> 1` of each count ×100.
    assert_eq!(k.average, [0, 50, 100, 0]);
    assert_eq!(v.average, [50, 0, 0, 100]);
    assert_eq!(sim.leader_rate_leaf(0, "average_damage_rate"), Some(100));
    assert_eq!(sim.leader_rate_leaf(1, "kills_fifteen_seconds"), Some(1));
    assert_eq!(
        (v.frame_battle, k.frame_battle),
        (0, 0),
        "50 + 0 is under 125"
    );
}

/// **`do_damage` asks nothing of its target; `take_damage` asks the slot**
/// (item 5087, A19; `Object::do_damage@0064a480:133`–`:145`,
/// `Object::take_damage@00652020:56`–`:58`). The Immortals' special strike
/// lands `guy_mark` blows with no test between them (`Unit::fight@005fd4d0
/// :787`–`:792`): when the first kills, the rest run `do_damage`'s body on
/// the closed slot — the blow's counters and the treaty bit — and the take
/// answers with nothing. This crate returned at the head on a closed slot.
///
/// Both directions: a blow on the live target counts and takes; a blow on
/// the closed one counts and takes nothing, and kills nothing again.
#[test]
fn a_blow_after_the_kill_counts_and_takes_nothing() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let blow = |sim: &mut Sim| {
        sim.do_damage(
            Obj::Unit(foe),
            Obj::Unit(me),
            crate::movement::Angle(0),
            false,
            0x100,
            false,
            true,
            40,
        )
    };
    assert!(matches!(blow(&mut sim), Some(Taken::Alive { lost }) if lost > 0));
    let kill = combat::Sixteenths {
        whole: 5000,
        frac: 0,
    };
    assert!(matches!(
        sim.take_damage(Obj::Unit(me), kill, Obj::Unit(foe), 40),
        Taken::Died { .. }
    ));
    let health = sim.units[me].health;
    assert_eq!(
        blow(&mut sim),
        Some(Taken::Alive { lost: 0 }),
        "the closed slot's blow runs to the take, which takes nothing"
    );
    assert_eq!(sim.units[me].health, health);
    let (v, k) = (sim.leader_rates(0), sim.leader_rates(1));
    assert_eq!(k.current, [0, 1, 2, 0], "the attacker: one kill, two hits");
    assert_eq!(v.current, [1, 0, 0, 2], "the victim: one death, two blows");
    assert!(matches!(
        sim.take_damage(Obj::Unit(me), kill, Obj::Unit(foe), 41),
        Taken::Alive { lost: 0 }
    ));
}

/// **A citizen's think raises its leader's `0x80000`, and the live slot's
/// step clears it** (item 4332, `docs/CHECKSUM.md` §25.4):
/// `Unit::think@005f6e40:84` stores `leader_flags |= 0x80000` for a
/// captain of `TypeIndex` 0x32 or 0x33, and `Leaders::process_all@
/// 006ed2a0:75` clears it at the end of a slot whose `leader_flags & 2`
/// stands. A squad member returns at the captain mirror first, and a
/// defeated slot is never stepped, so it keeps the bit.
#[test]
fn a_citizen_s_think_raises_its_leader_s_0x80000_until_the_slot_s_step() {
    let bit = |s: &Sim, who| s.leader_flag_words(who).0.unwrap() & 0x8_0000;
    let (mut sim, ty) = at_war();
    let soldier = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    sim.units[soldier].type_index = 0x40;
    sim.think(soldier, 0);
    assert_eq!(bit(&sim, 0), 0, "not a citizen");
    let cit = put(&mut sim, 0, ty, Pos::new(0x1400, 0x1000));
    sim.units[cit].type_index = 0x33;
    sim.units[cit].captain = false;
    sim.think(cit, 0);
    assert_eq!(bit(&sim, 0), 0, "a squad member mirrors and returns");
    sim.units[cit].captain = true;
    sim.think(cit, 0);
    assert_eq!(bit(&sim, 0), 0x8_0000, "the citizen's owner takes it");
    assert_eq!(bit(&sim, 1), 0, "on its owner alone");
    // The next frame's slot step clears it; the citizen, a squad member
    // again, does not raise it back.
    sim.units[cit].captain = false;
    sim.tick();
    assert_eq!(bit(&sim, 0), 0, "the live slot's step clears it");
    sim.units[cit].captain = true;
    sim.think(cit, 0);
    sim.units[cit].captain = false;
    sim.leaders.defeated[0] = true;
    sim.tick();
    assert_eq!(bit(&sim, 0), 0x8_0000, "a defeated slot keeps it");
}

/// **A building weighs a target by its own object** (item 4565,
/// `Object::compare_target@0064e5c0`, the listing `64eb6e`..`64ebc6`): a
/// target with `ObjectData::damage` not zero takes `×3/2`, whatever its
/// health against the type's hits; one whose head order is a move
/// (`UnitData::is_moving`) takes `/4`, whether or not it holds a
/// destination, and one walking under an attack order does not; a damaged
/// building takes the `×3/2` too. Row 43's Village `2/2010` on run1787's
/// 3298: the Spearmen `1/46` at 122 of its 126 (the type's 120) against
/// `1/49`, unhurt, whose head order is a move with no destination set.
#[test]
fn a_building_weighs_a_target_by_its_damage_and_its_head_order() {
    use crate::orders::{Body, Order};
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            cost: 100,
            attack: 15,
            max_range: 4,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let b = sim.add_building(1, Pos::new(3000, 3000), 0);
    sim.buildings[b].started = true;
    sim.buildings[b].active = true;
    sim.buildings[b].health = 1200;
    sim.buildings[b].combat = Some(Profile {
        attack: 10,
        max_range: 6,
        cost: 100,
        x_size: 2,
        y_size: 2,
        ..Profile::default()
    });
    let weigh = |sim: &Sim, t: Obj| sim.compare_target(Obj::Building(b), t, false, false);
    // Hits 100 on the type; health 102 on both weighings, so the
    // `attack × 100 / hits_left` term is the same: whole at `myhits` 102,
    // damage 4 at `myhits` 106.
    let t = put(&mut sim, 0, ty, Pos::new(3400, 3000));
    sim.units[t].max_health = 102;
    sim.units[t].health = 102;
    let whole = weigh(&sim, Obj::Unit(t));
    sim.units[t].max_health = 106;
    let wounded = weigh(&sim, Obj::Unit(t));
    assert!(
        wounded > whole,
        "damage 4 at health 102 over the type's 100: {wounded} against {whole}"
    );
    sim.units[t].max_health = 102;
    // A move at the head, no destination held: moving.
    sim.units[t]
        .orders
        .push_back(crate::orders::new_move_order(1, Angle(0), None, None, None));
    sim.units[t].movement.dest = None;
    let moving = weigh(&sim, Obj::Unit(t));
    assert!(moving < whole, "a head move: {moving} against {whole}");
    // An attack at the head, walking to its target: not moving.
    sim.units[t].orders.clear();
    sim.units[t].orders.push_back(Order {
        flags: 0,
        body: Body::Attack(crate::orders::AttackOrder {
            target: Some((0, 1, 0)),
            mandatory: false,
            defensive: false,
            def: None,
            in_range: false,
            ever_in_range: false,
            new_ord: true,
            cleared_uid: None,
        }),
    });
    sim.units[t].movement.dest = Some(Pos::new(3000, 3000));
    assert_eq!(weigh(&sim, Obj::Unit(t)), whole, "an attack at the head");
    // A damaged building target.
    let other = sim.add_building(0, Pos::new(3600, 3600), 0);
    sim.buildings[other].started = true;
    sim.buildings[other].active = true;
    sim.buildings[other].health = 500;
    sim.buildings[other].combat = Some(Profile {
        cost: 100,
        attack: 10,
        x_size: 2,
        y_size: 2,
        ..Profile::default()
    });
    let standing = weigh(&sim, Obj::Building(other));
    assert!(standing > 15, "off the floor: {standing}");
    sim.buildings[other].damage = 40;
    let struck = weigh(&sim, Obj::Building(other));
    assert!(
        struck > standing,
        "a damaged building: {struck} against {standing}"
    );
}

/// **A building's held target is its object number, not its slot** (item
/// 5054, `Object::compare_target@0064e5c0`, the listing `64eaf1`..`64eb29`):
/// the current-target arm compares `attack_ox` and `attack_who` with the
/// candidate's `o` and `who`. A dead slot holding the number counts as the
/// live unit made again under it; the same number of another leader does
/// not. Row 81's city `2/2042` on 13127, the Fusiliers `1/83` re-made on
/// 13119 (run2030's packet: 58,888 with the arm, ours 101,556 without).
#[test]
fn a_building_s_held_target_is_its_object_number_not_its_slot() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            cost: 100,
            attack: 15,
            max_range: 4,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let b = sim.add_building(1, Pos::new(3000, 3000), 0);
    sim.buildings[b].started = true;
    sim.buildings[b].active = true;
    sim.buildings[b].health = 1200;
    sim.buildings[b].combat = Some(Profile {
        attack: 10,
        max_range: 6,
        cost: 100,
        x_size: 2,
        y_size: 2,
        ..Profile::default()
    });
    let t = put(&mut sim, 0, ty, Pos::new(3400, 3000));
    let gone = put(&mut sim, 0, ty, Pos::new(3500, 3000));
    sim.units[gone].index = sim.units[t].index;
    sim.units[gone].health = 0;
    let weigh = |sim: &Sim| sim.compare_target(Obj::Building(b), Obj::Unit(t), false, false);
    sim.buildings[b].target = None;
    let free = weigh(&sim);
    sim.buildings[b].target = Some(Obj::Unit(t));
    let held = weigh(&sim);
    assert_ne!(held, free, "the current-target arm moves the value");
    sim.buildings[b].target = Some(Obj::Unit(gone));
    assert_eq!(weigh(&sim), held, "the dead slot under the same number");
    sim.units[gone].owner = 1;
    assert_eq!(weigh(&sim), free, "the same number of another leader");
}

/// **A raider weighs an unfinished building by its threat, not `/ 20`**
/// (item 4590, `docs/COMBAT.md` §68.1). `compare_target`'s raid arm at
/// `0064ea57` asks `WallData::is_active` (vslot `+0x4c`, `flags & 4`,
/// finished) of the target; an unfinished armed building takes `v ×
/// attack × 100 / hits_left × 10`. run1803's packet: row 93's raiding
/// Bazooka `1/31` scores the unfinished Small City `2/2027` at 1613 and
/// takes it over the Oil Well `2/2032` at 138, where `/ 20` gave the
/// city the floor 15.
///
/// Made to fail by asking [`Sim::active`] (alive, with hit points) in
/// place of the finished bit: the unfinished city then reads the floor.
#[test]
fn a_raider_weighs_an_unfinished_building_by_its_threat() {
    let weigh = |finished: bool| {
        let (mut sim, ty) = at_war();
        let b = sim.add_building(1, Pos::new(3000, 3000), 0);
        sim.buildings[b].started = true;
        sim.buildings[b].active = finished;
        sim.buildings[b].health = 873;
        sim.buildings[b].combat = Some(Profile {
            cost: 20,
            attack: 80,
            x_size: 2,
            y_size: 2,
            ..Profile::default()
        });
        let me = put(&mut sim, 0, ty, Pos::new(3600, 3000));
        sim.units[me].combat.stance = Stance::Raid;
        sim.compare_target(Obj::Unit(me), Obj::Building(b), false, false)
    };
    assert_eq!(weigh(true), 15, "a finished building: `/ 20`, the floor");
    assert!(
        weigh(false) > 15,
        "an unfinished building takes the threat formula: {}",
        weigh(false)
    );
}

/// **The anti-siege shield keeps only a siege target** (item 4619,
/// `Unit::target_opportunity@005fffc0:150`–`:166`, `docs/RECGAME.md`
/// §14.2). A unit with any of `0x840002` (here `BOMBARD`) holding a
/// non-mandatory attack yields it to a new unit attacker it can reach
/// unless the held target's type is siege and the attacker's is not; and
/// a shielded unit's held building goes through the range tests, where an
/// unshielded one's yields at once (`600440`). Row 28's Bazookas yield
/// their chase of a Citizen to `1/25`'s Special Forces on 3955 (run1816's
/// packet). Each control changes one input. Made to fail by restoring the
/// refusal on the mask alone.
#[test]
fn the_anti_siege_shield_keeps_only_a_siege_target() {
    let shooter = |sim: &mut Sim, masks: u32| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 15,
                max_range: 4,
                uber_size: 1,
                obj_masks: masks,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    let held_type = |sim: &mut Sim, siege: bool| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 0,
                uber_size: 1,
                siege,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    // `held`: `Some(siege)` a unit, `None` a building; `near` puts the held
    // target in reach.
    let run = |masks: u32, held: Option<bool>, attacker_siege: bool, near: bool| {
        let (mut sim, _) = at_war();
        let me_ty = shooter(&mut sim, masks);
        let foe_ty = shooter(&mut sim, 0);
        sim.tables.unit_types[foe_ty].combat.siege = attacker_siege;
        let me = put(&mut sim, 1, me_ty, Pos::new(0x4000, 0x4000));
        let at = if near { 0x4100 } else { 0x7000 };
        let target = match held {
            Some(siege) => {
                let t = held_type(&mut sim, siege);
                Obj::Unit(put(&mut sim, 0, t, Pos::new(at, 0x4000)))
            }
            None => {
                let b = sim.add_building(0, Pos::new(at, 0x4000), 0);
                sim.buildings[b].started = true;
                sim.buildings[b].active = true;
                sim.buildings[b].combat = Some(Profile {
                    x_size: 1,
                    y_size: 1,
                    ..Profile::default()
                });
                sim.buildings[b].health = 500;
                Obj::Building(b)
            }
        };
        let foe = put(&mut sim, 0, foe_ty, Pos::new(0x4000, 0x4100));
        sim.add_attack_order(me, target, crate::orders::QueuePos::New, false, true);
        assert_eq!(sim.units[me].combat.target, Some(target), "the held attack");
        sim.take_yielding_attack(me, Obj::Unit(foe)).is_some()
    };
    let bombard = crate::combat::mask::BOMBARD;
    assert!(
        run(bombard, Some(false), false, false),
        "a shielded unit yields a non-siege target (row 28's Bazookas)"
    );
    assert!(
        !run(bombard, Some(true), false, false),
        "the shield keeps a siege target from a non-siege attacker"
    );
    assert!(
        run(bombard, Some(true), true, false),
        "a siege attacker takes it through the shield"
    );
    assert!(run(0, Some(true), false, false), "no mask, no shield");
    assert!(
        !run(bombard, Some(false), false, true),
        "a held target in reach is kept"
    );
    assert!(
        !run(bombard, None, false, true),
        "a shielded unit's held building in reach takes the range tests"
    );
    assert!(
        run(0, None, false, true),
        "an unshielded unit's held building yields at once"
    );
}

/// **The yield's range tests ask the slot, never the health** (item 4991,
/// `Unit::target_opportunity@005fffc0:212`–`:226`, `docs/RECGAME.md` §17.4):
/// both are `ObjectData::is_in_range@006486b0`, whose head tests the held
/// object's `flags & 1` and nothing of its hits. Row 98's Howitzer `1/123`
/// (TI 271, land, `0x840002`) holds who=2's unfinished `2/2072`
/// (`construct_hits` 19, `damage` 180) in reach on 9936 and is struck by
/// the Bazooka `2/68`: theirs keeps the building (run1921's 9937). The
/// control is the same building with its health above zero. Made to fail
/// by asking `is_in_range`, the health-gated form, for the held object.
#[test]
fn a_shielded_unit_keeps_an_unfinished_building_in_reach_at_no_health() {
    let run = |health: i32, near: bool| {
        let (mut sim, _) = at_war();
        let ty = |sim: &mut Sim, masks: u32| {
            sim.add_unit_type(crate::UnitType {
                hits: 100,
                combat: Profile {
                    attack: 15,
                    max_range: 4,
                    uber_size: 1,
                    obj_masks: masks,
                    ..Profile::default()
                },
                ..crate::UnitType::default()
            })
        };
        let me_ty = ty(&mut sim, crate::combat::mask::BOMBARD);
        let foe_ty = ty(&mut sim, 0);
        let me = put(&mut sim, 1, me_ty, Pos::new(0x4000, 0x4000));
        let at = if near { 0x4100 } else { 0x7000 };
        let b = sim.add_building(0, Pos::new(at, 0x4000), 0);
        sim.buildings[b].started = true;
        sim.buildings[b].combat = Some(Profile {
            x_size: 1,
            y_size: 1,
            ..Profile::default()
        });
        sim.buildings[b].health = health;
        let target = Obj::Building(b);
        let foe = put(&mut sim, 0, foe_ty, Pos::new(0x4000, 0x4100));
        sim.add_attack_order(me, target, crate::orders::QueuePos::New, false, true);
        assert_eq!(sim.units[me].combat.target, Some(target), "the held attack");
        sim.take_yielding_attack(me, Obj::Unit(foe)).is_some()
    };
    assert!(
        !run(-161, true),
        "a held building in reach is kept at health -161 (row 98's 2/2072)"
    );
    assert!(!run(500, true), "and at health 500, the control");
    assert!(run(-161, false), "out of reach it yields");
}

/// **A self-destructing attacker dies with its shot** (item 4614,
/// `Unit::fight@005fd4d0:900`–`906`, `docs/RECGAME.md` §14.4): a type
/// whose `unit_flags` carries `n` (`0x2000`, the fire rafts and fire
/// ships) fires and takes `Object::die(this, 3, −1, 0)`; the same type
/// without the flag fires and lives. run1815's 2740: who=1's
/// Heavy Fire Raft `1/87` dies on the shot that sinks who=2's two barges.
#[test]
fn a_fire_raft_dies_with_its_shot() {
    let (mut sim, land) = at_war();
    let sea_type = |sim: &mut Sim, flags: u32| {
        let mut t = sim.tables.unit_types[land].clone();
        t.combat.domain = Domain::Sea;
        t.cols.unit_flags = flags;
        sim.add_unit_type(t)
    };
    let raft = sea_type(&mut sim, crate::ai::ai_load::uflags::SELF_DESTRUCT);
    let frigate = sea_type(&mut sim, 0);
    let fire = |sim: &mut Sim, ty: usize, x: i32| -> usize {
        let me = put(sim, 0, ty, Pos::new(0x1000 + x, 0x1000));
        sim.units[me].guys = vec![anim::Guy::fresh(-1)];
        let foe = put(sim, 1, frigate, Pos::new(0x1000 + x, 0x1100));
        sim.fight_pub(me, Obj::Unit(foe), 633);
        me
    };
    let f = fire(&mut sim, frigate, 0);
    assert!(sim.units[f].alive(), "the frigate lives");
    let r = fire(&mut sim, raft, 0x400);
    assert!(!sim.units[r].alive(), "the raft dies with its shot");
}

/// **A fire raft that sinks in its own work repaints its disc on its
/// sixty-fourth frame** (item 4689, `docs/RECGAME.md` §14.4):
/// `Unit::process@00610bc0` runs `Guy::process` over the guy array after
/// the `+0x188` think with no test between, and `Objects::kill_guy` leaves
/// the array alone, so the dead raft's standing figure takes
/// `Guy::process@005e0230`'s repaint after `Unit::close` cleared its disc.
/// Row 88's 3573 (run1843): who=1's Heavy Fire Raft `1/139` (TI 335)
/// fires and sinks standing on `(3573 + 139) % 64 == 0`, and theirs holds
/// its whole 9×9 on 3574. Off the phase the death leaves the disc clear.
///
/// Made to fail by sending the dead-in-work arm of `process_unit` back to
/// the boat off the map alone: the disc is clear on the phase frame too.
#[test]
fn a_fire_raft_that_sinks_in_its_own_work_repaints_its_disc_on_its_phase() {
    for (off, marked) in [(0, true), (1, false)] {
        let (mut sim, land) = at_war();
        let sea_type = |sim: &mut Sim, flags: u32| {
            let mut t = sim.tables.unit_types[land].clone();
            t.combat.domain = Domain::Sea;
            t.combat.block_radius = 4 * 48;
            t.kind.domain = Domain::Sea;
            t.cols.unit_flags = flags;
            sim.add_unit_type(t)
        };
        let raft = sea_type(&mut sim, crate::ai::ai_load::uflags::SELF_DESTRUCT);
        let frigate = sea_type(&mut sim, 0);
        let me = put(&mut sim, 0, raft, Pos::new(0x1000, 0x1000));
        sim.units[me].guys = vec![anim::Guy::fresh(-1)];
        let foe = put(&mut sim, 1, frigate, Pos::new(0x1000, 0x1100));
        sim.units[foe].guys = vec![anim::Guy::fresh(-1)];
        sim.add_attack_order(
            me,
            Obj::Unit(foe),
            crate::orders::QueuePos::New,
            false,
            true,
        );
        sim.coll_add(me);
        let c = crate::movement::collide::ucell(sim.units[me].pos);
        assert!(sim.movement.coll.get(c.x, c.y), "the raft's disc stands");
        let o = i64::from(sim.units[me].index);
        sim.frame = 64 * 100 - o + off;
        let frame = sim.frame;
        sim.process_unit(me, frame, &mut Vec::new());
        assert!(!sim.units[me].alive(), "the raft sank in its own fight");
        assert!(sim.units[me].on_map, "on the map");
        for (dx, dy) in [(0, 0), (-4, -4), (4, 4), (4, -4), (-4, 4)] {
            assert_eq!(
                sim.movement.coll.get(c.x + dx, c.y + dy),
                marked,
                "off {off}: the disc at ({dx}, {dy})"
            );
        }
    }
}

/// **A ship's round leaves 100 above the water, not the seabed** (item
/// 4664, `Object::fire_ammo@0064c8b0:166`, `docs/RECGAME.md` §14.4): the
/// unit arm launches from each figure's own `z` (`+0x14`) plus 100, and a
/// ship's figure stands at 0. run1834's 3027: who=1's Heavy Fire Raft
/// `1/94` (TI 335) fires over a seabed at −273 and theirs' round reads
/// `sz` 100, where ours read −173. A land shooter on the same ground
/// still leaves 100 above it.
#[test]
fn a_ship_s_round_leaves_above_the_water_not_the_seabed() {
    let (mut sim, land) = at_war();
    let n = sim.world.corner_stride() * (sim.world.height() * crate::world::TILES_PER_CELL + 1);
    assert!(sim.world.set_corner_grid(vec![-273_000_000; n as usize]));
    let mut t = sim.tables.unit_types[land].clone();
    t.combat.domain = Domain::Sea;
    t.kind.domain = Domain::Sea;
    let ship = sim.add_unit_type(t);
    let launch = |sim: &mut Sim, ty: usize, x: i32| -> i32 {
        let me = put(sim, 0, ty, Pos::new(0x1000 + x, 0x1000));
        sim.units[me].guys = vec![anim::Guy::fresh(-1)];
        let foe = put(sim, 1, ship, Pos::new(0x1000 + x, 0x1100));
        let before = sim.combat.projectiles.len();
        sim.fight_pub(me, Obj::Unit(foe), 633);
        assert_eq!(sim.combat.projectiles.len(), before + 1, "one round");
        let me = Obj::Unit(me);
        sim.combat
            .projectiles
            .iter()
            .find(|p| p.shooter == me)
            .expect("the round")
            .sz
    };
    assert_eq!(sim.ground_z(Pos::new(0x1000, 0x1000)), -273, "the seabed");
    assert_eq!(launch(&mut sim, ship, 0), 100, "the ship's round");
    assert_eq!(launch(&mut sim, land, 0x400), -173, "the land unit's round");
}

/// **A round from `Object::fire_ammo`'s unit arm leaves guy 0's point, not
/// the unit's** (item 5289, `fire_ammo@0064c8b0`, `0064cb30`..`0064cb66`,
/// `docs/RECGAME.md` §154): each round's `x`/`y` are the guy's `+0xc` and
/// `+0x10`, and its `z` the guy's `+0x14` plus 100, for the ram
/// (`resolve_unit_collision`'s) and for `fight`'s plain shot alike. Row
/// 61's Fire Ship `5/15` (TypeIndex 336) rams on 7376 with its body at
/// (28134, 28923) and its `pos` at (28129, 28925), and the Transport
/// Galleon it sinks lies with its impact at 289° in theirs, 290 in ours
/// before. The ram also read the seabed under it (−273, so −173) where
/// the guy stands at 0 (item 4664's rule, built there for `fight` alone).
#[test]
fn a_unit_s_round_leaves_its_guy_s_point_not_the_unit_s() {
    let (mut sim, land) = at_war();
    let n = sim.world.corner_stride() * (sim.world.height() * crate::world::TILES_PER_CELL + 1);
    assert!(sim.world.set_corner_grid(vec![-273_000_000; n as usize]));
    let mut t = sim.tables.unit_types[land].clone();
    t.combat.domain = Domain::Sea;
    t.kind.domain = Domain::Sea;
    let ship = sim.add_unit_type(t);
    let shot = |sim: &mut Sim, x: i32, ram: bool| -> (Pos, i32, Pos) {
        let me = put(sim, 0, ship, Pos::new(0x1000 + x, 0x1000));
        sim.units[me].guys = vec![anim::Guy::fresh(-1)];
        sim.units[me].movement.body.pos = Pos::new(0x1000 + x + 5, 0x1000 - 2);
        let foe = put(sim, 1, ship, Pos::new(0x1000 + x, 0x1100));
        let before = sim.combat.projectiles.len();
        if ram {
            sim.ram(me, foe);
        } else {
            sim.fight_pub(me, Obj::Unit(foe), 633);
        }
        assert_eq!(sim.combat.projectiles.len(), before + 1, "one round");
        let body = sim.units[me].movement.body.pos;
        let me = Obj::Unit(me);
        let p = sim
            .combat
            .projectiles
            .iter()
            .find(|p| p.shooter == me)
            .expect("the round");
        (p.launch, p.sz, body)
    };
    assert_eq!(
        shot(&mut sim, 0, true),
        (Pos::new(0x1005, 0x0ffe), 100, Pos::new(0x1005, 0x0ffe)),
        "the ram's round leaves the body, not the unit's (0x1000, 0x1000)"
    );
    // `fight` re-seats the figures on the unit cell's centre before it
    // fires (`set_new_location`, `docs/COMBAT.md` §89), so the plain shot
    // leaves that point: neither the body set here nor the unit's
    // (0x1400, 0x1000), which this crate launched from before.
    assert_eq!(
        shot(&mut sim, 0x400, false),
        (Pos::new(5112, 4104), 100, Pos::new(5112, 4104)),
        "the plain shot's round leaves the re-seated guy"
    );
}

/// **A follower reads its captain's action order, not the unit's copy**
/// (item 4771, `docs/RECGAME.md` §13.3): `Unit::find_melee_target@005ff9c0`'s
/// squad head, `fight@005fd4d0`'s mirror and `think`'s captain arm take
/// `get_action`'s `(ox, whom)` (vslot `+0xcc`). A group attack's
/// `finish_insert` appends a second `ATTACK` behind the captain's head at
/// `QUEUE_LAST`, and `add_attack_order` writes `combat.target` for that one
/// too: row 93's captain `1/2` holds `ATTACK 2/101` with `ATTACK 2/88`
/// behind it on 4812, and its followers take 101.
#[test]
fn a_follower_takes_its_captain_s_head_attack_not_the_one_queued_behind_it() {
    let (mut sim, ty) = at_war();
    let [a, b, c] = chain3(&mut sim, ty);
    let head = put(&mut sim, 1, ty, Pos::new(0x1200, 0x1000));
    let behind = put(&mut sim, 1, ty, Pos::new(0x1000, 0x1200));
    sim.add_attack_order(
        a,
        Obj::Unit(head),
        crate::orders::QueuePos::New,
        false,
        true,
    );
    sim.add_attack_order(
        a,
        Obj::Unit(behind),
        crate::orders::QueuePos::Last,
        false,
        true,
    );
    assert_eq!(
        sim.action_attack_target(a),
        Some((Some(Obj::Unit(head)), false)),
        "the captain's action is its head attack"
    );
    assert!(
        matches!(
            sim.melee_squad_head(b),
            crate::orders::SquadHead::Captain(t, false) if t == Obj::Unit(head)
        ),
        "the squad head hands the follower the captain's head attack"
    );
    sim.captain_mirror(c);
    assert_eq!(
        sim.action_attack_target(c),
        Some((Some(Obj::Unit(head)), false)),
        "the idle mirror copies the head attack too"
    );
}

/// **`do_attack`'s grouped arm stands off the order's target, not the
/// unit's copy** (item 4775, `Unit::do_attack@005f1b80`: the target is
/// the dispatched order's data, `+8`/`+0xc`). An attack-less member of a
/// group under a head `ATTACK` on one foe, whose `combat.target` names a
/// second foe (what a `QUEUE_LAST` append behind the head writes), walks
/// to the point `0x180` short of the first along the bearing to itself
/// (no member of the group attacks, so the stand-off is `0xc0 + 0xc0`).
/// Row 93's Supply Wagon `1/90` on run1799's 4811 is that member.
#[test]
fn an_attack_less_member_stands_off_its_head_order_s_target_not_its_copy() {
    let (mut sim, _) = at_war();
    let wagon = sim.add_unit_type(crate::UnitType {
        hits: 90,
        combat: Profile {
            attack: 0,
            max_range: 0,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let foe = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 0,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let me = put(&mut sim, 0, wagon, Pos::new(0x4000, 0x4000));
    let ordered = put(&mut sim, 1, foe, Pos::new(0x5800, 0x4000));
    let stale = put(&mut sim, 1, foe, Pos::new(0x4000, 0x5800));
    sim.units[me].group_ptr = Some(2);
    sim.add_attack_order(
        me,
        Obj::Unit(ordered),
        crate::orders::QueuePos::First,
        false,
        false,
    );
    sim.units[me].combat.target = Some(Obj::Unit(stale));
    sim.do_attack(me, 16);
    let dest = sim.units[me]
        .orders
        .front()
        .and_then(crate::orders::Order::move_dest)
        .expect("the stand-off move");
    let near = |p: Pos, q: Pos| (p.x - q.x).abs() + (p.y - q.y).abs() <= 0x180;
    assert!(
        near(dest, Pos::new(0x5800 - 0x180, 0x4000)),
        "the stand-off is the ordered foe's, {dest:?}"
    );
}

/// **`fight` chases the order's target, not the unit's copy** (item 4785,
/// `Unit::fight@005fd4d0`: its target is the pair `do_attack@005f1b80:254`
/// passes, the dispatched order's `+8`/`+0xc`). A ranged unit under a head
/// `ATTACK` on one foe, whose `combat.target` names a second foe on
/// another bearing (what a `QUEUE_LAST` append behind the head writes),
/// takes its chase spot round the first. Row 93's Volksgrenadiers `1/92`
/// on run1799's 4811 is that unit: theirs stands off `2/101`.
#[test]
fn a_chaser_stands_off_its_head_order_s_target_not_its_copy() {
    let (mut sim, _) = at_war();
    let rifle = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    sim.cities.nation[0].human = true;
    sim.cities.nation[1].human = false;
    let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let me = put(&mut sim, 0, rifle, at);
    let ordered = put(&mut sim, 1, rifle, Pos::new(at.x + 0x800, at.y));
    let stale = put(&mut sim, 1, rifle, Pos::new(at.x, at.y + 0x800));
    // Mandatory, so the captain's re-search roll is not asked.
    sim.add_attack_order(
        me,
        Obj::Unit(ordered),
        crate::orders::QueuePos::First,
        true,
        false,
    );
    sim.units[me].combat.target = Some(Obj::Unit(stale));
    sim.do_attack(me, 16);
    let dest = sim.units[me]
        .orders
        .front()
        .and_then(crate::orders::Order::move_dest)
        .unwrap_or_else(|| panic!("the chase move: {:?}", sim.units[me].orders));
    let off = |q: Pos| (dest.x - q.x).abs() + (dest.y - q.y).abs();
    assert!(
        off(sim.units[ordered].pos) < 0x1000
            && off(sim.units[ordered].pos) < off(sim.units[stale].pos),
        "the chase stands off the ordered foe, {dest:?}"
    );
}

/// **`poor_target`'s floor is the type's `role & 0x400`, not its reach**
/// (item 4791, `docs/RECGAME.md` §14.3): `UnitType::determine_roles@0061c320`
/// sets the ranged bit on its military arm alone, so an armed type whose
/// `CAT` is civilian — the Armed Merchant, TI 62, role `0x40100` — chases
/// against the one-tile floor. run1848's 8416: who=2's Armed Merchant
/// `2/128` passes over who=1's faster, departing Scout `1/178` 1296 off,
/// where this crate took it on the reach its `max_range` gave.
///
/// The same searcher, the same candidate walking across it three tiles off,
/// inside a reach of four: a ranged military word answers *not futile*, a
/// civilian word with the same `max_range` answers *futile*.
#[test]
fn an_armed_civilian_s_chase_floor_is_one_tile_whatever_its_reach() {
    use crate::ai::ai_load::role;
    let (mut sim, ty) = at_war();
    let at = Pos::new(30 * 0x300 + 0x198, 30 * 0x300 + 0x198);
    let me = put(&mut sim, 0, ty, at);
    let foe = put(&mut sim, 1, ty, Pos::new(at.x + 3 * 0xc0, at.y));
    sim.add_move_order(
        foe,
        Pos::new(at.x + 20 * 0xc0, at.y),
        crate::orders::MoveKind::MoveTo,
        crate::orders::QueuePos::New,
        false,
    );
    // Across the bearing, a quarter turn off it: `flanking` answers 2
    // there, the window `poor_target` reads (1/178's was 71°).
    let bearing = crate::movement::find_angle(3 * 0xc0, 0);
    sim.units[foe].movement.heading = crate::movement::Angle(bearing.0.wrapping_add(0x4000_0000));
    sim.units[me].movement.speed = 23;
    sim.units[foe].movement.speed = 34;
    assert!(
        sim.get_speed(me, 0) < sim.get_speed(foe, 0),
        "the scene: the foe is faster"
    );
    let d = sim.attack_dist(Obj::Unit(me), Obj::Unit(foe));
    assert!(
        0xc0 < d && d <= sim.max_range_of(Obj::Unit(me)) * 0xc0,
        "the scene: {d}"
    );
    sim.tables.unit_types[ty].cols.role = role::ROLE_LAND | role::ROLE_MILITARY | role::ROLE_RANGED;
    assert!(
        !sim.poor_target(Obj::Unit(me), Obj::Unit(foe)),
        "a ranged military searcher chases inside its reach"
    );
    sim.tables.unit_types[ty].cols.role = role::ROLE_LAND | role::ROLE_CIVILIAN;
    assert!(
        sim.poor_target(Obj::Unit(me), Obj::Unit(foe)),
        "an armed civilian's floor is the tile"
    );
}

/// **`fight`'s invalid-target arm is `find_new_target` whole** (item 4787,
/// `Unit::fight@005fd4d0:213`), so its search's add is
/// `Object::find_nearby_target@00648da0:551`–`611`'s: `QUEUE_NEW` for a unit
/// whose stance is not `DEFENSIVE` and whose head is no attack-move, and
/// `QUEUE_FIRST` for a `DEFENSIVE` one. A unit whose head `ATTACK` names an
/// invalid target, over a second `ATTACK` and a `MOVE`, finds the foe beside
/// it: Aggressive, it holds that one attack; Defensive, the two beneath stay.
/// Row 93's Flamethrowers `1/93`, `1/98` and `1/106` (TI 131, Aggressive) on
/// run1799's 4816 drop `ATTACK 2/88` and hold one `ATTACK` on 4817, as theirs.
#[test]
fn a_dropped_attack_s_search_clears_the_queue_unless_defensive() {
    for (stance, kept) in [
        (combat::Stance::Aggressive, 1),
        (combat::Stance::Defensive, 3),
    ] {
        let (mut sim, _) = at_war();
        let rifle = sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 15,
                max_range: 4,
                uber_size: 1,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        });
        sim.cities.nation[0].human = true;
        sim.cities.nation[1].human = false;
        let at = Pos::new(30 * 0x300 + 0x180, 30 * 0x300 + 0x180);
        let me = put(&mut sim, 0, rifle, at);
        let friend = put(&mut sim, 0, rifle, Pos::new(at.x - 0x600, at.y));
        let near = put(&mut sim, 1, rifle, Pos::new(at.x + 0x300, at.y));
        let far = put(&mut sim, 1, rifle, Pos::new(at.x, at.y + 0x3000));
        sim.units[me].combat.stance = stance;
        sim.add_move_order(
            me,
            Pos::new(at.x, at.y - 0x3000),
            crate::orders::MoveKind::MoveTo,
            crate::orders::QueuePos::New,
            false,
        );
        sim.add_attack_order(
            me,
            Obj::Unit(far),
            crate::orders::QueuePos::First,
            false,
            false,
        );
        // A head attack on its own side: `valid_target` refuses it.
        sim.add_attack_order(
            me,
            Obj::Unit(friend),
            crate::orders::QueuePos::First,
            false,
            false,
        );
        assert_eq!(sim.units[me].orders.len(), 3, "{stance:?}: the queue laid");
        sim.do_attack(me, 16);
        let head = sim.action_attack_target(me).and_then(|(t, _)| t);
        assert_eq!(
            (head, sim.units[me].orders.len()),
            (Some(Obj::Unit(near)), kept),
            "{stance:?}: {:?}",
            sim.units[me].orders
        );
    }
}

/// **`fight`'s latch and the stance gate read the head order, not the
/// unit's copy** (item 4797, `docs/RECGAME.md` §13.3). A `QUEUE_LAST`
/// append behind the head rewrites the copy (`combat.target`,
/// `combat.mandatory`); `do_attack@005f1b80:52`/`:226`/`:243` and
/// `fight@005fd4d0:81`–`:100` read the dispatched order's `+8`/`+0xc`
/// and `+0x1c`. An emplaced unit whose head attack's target is dead
/// drops it while recharging though the appended attack names a live
/// one; a HOLD_FIRE unit whose head is mandatory fights though the
/// appended attack is not.
#[test]
fn fight_reads_the_head_order_s_target_and_mandatory_byte_not_the_copy() {
    use crate::orders::{Body, QueuePos};
    // The latch: the head's target dead, the copy's alive.
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].cols.unit_flags2 |= crate::ai::ai_load::uflags2::EMPLACED;
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let other = put(&mut sim, 1, ty, Pos::new(0x1400, 0x1000));
    sim.add_attack_order(me, Obj::Unit(foe), QueuePos::First, false, false);
    sim.add_attack_order(me, Obj::Unit(other), QueuePos::Last, false, false);
    assert_eq!(
        sim.units[me].combat.target,
        Some(Obj::Unit(other)),
        "the copy names the append"
    );
    sim.units[me].combat.recharging = 12;
    sim.units[foe].health = 0;
    sim.forget(Obj::Unit(foe));
    sim.units[me].combat.recharging -= 1;
    sim.work(me, 0);
    let foe_id = sim.attack_target_id(Obj::Unit(foe));
    assert!(
        !matches!(
            sim.units[me].orders.front().map(|o| &o.body),
            Some(Body::Attack(a)) if a.target == Some(foe_id)
        ),
        "the dead head's order is dropped: {:?}",
        sim.units[me].orders
    );

    // The stance gate: the head mandatory, the copy not.
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(0x1000, 0x1000));
    let foe = put(&mut sim, 1, ty, Pos::new(0x1100, 0x1000));
    let other = put(&mut sim, 1, ty, Pos::new(0x1400, 0x1000));
    sim.units[me].combat.stance = Stance::HoldFire;
    sim.add_attack_order(me, Obj::Unit(foe), QueuePos::First, true, false);
    sim.add_attack_order(me, Obj::Unit(other), QueuePos::Last, false, false);
    assert!(!sim.units[me].combat.mandatory, "the copy is the append's");
    let before = sim.units[me].orders.clone();
    sim.work(me, 0);
    assert_ne!(
        sim.units[me].orders, before,
        "the mandatory head fights under HOLD_FIRE"
    );
}

/// **A land unit with no order steps away from a sea attacker it cannot
/// reach** (item 4832, `Unit::target_opportunity@005fffc0`'s
/// `LAB_00600877` arm, `6008d3`..`600a8f`, `docs/RECGAME.md` §13.2):
/// run1790's 6332 has who=2's Phalanx squad, struck on the shore by the
/// Dromon `1/154`, pushed as group 131 on a `QUEUE_FIRST` `MOVE_TO` at
/// least `0x600` away from the ship, and the Dromon's `full` 5 from the
/// melee ring it found no slot on. The same hit from a land attacker is
/// answered with an `ATTACK`.
///
/// **Made to fail on purpose**: with the arm's call taken out of
/// `target_opportunity_in`, the Phalanx takes the attack on the Dromon.
#[test]
fn a_land_unit_struck_by_a_ship_it_cannot_reach_steps_away_from_it() {
    use crate::orders::{Body, MoveKind};
    let hit = |sea: bool| {
        let (mut sim, shooter) = at_war();
        let mut melee = sim.tables.unit_types[shooter].clone();
        melee.combat.max_range = 0;
        melee.combat.domain = Domain::Land;
        melee.kind.domain = Domain::Land;
        let melee = sim.add_unit_type(melee);
        let mut ship = sim.tables.unit_types[shooter].clone();
        let d = if sea { Domain::Sea } else { Domain::Land };
        ship.combat.domain = d;
        ship.kind.domain = d;
        let ship = sim.add_unit_type(ship);
        let at = Pos::new(0x3000, 0x3000);
        // Every tile within four of the ship's is water (`tile_mask & 0x30
        // == 0x20`), so the land unit's melee ring has no open slot.
        let t = at.tile();
        for dx in -4..=4 {
            for dy in -4..=4 {
                sim.world.set_tile_mask(Pos::new(t.x + dx, t.y + dy), 0x20);
            }
        }
        let foe = put(&mut sim, 1, ship, at);
        let me = put(&mut sim, 0, melee, Pos::new(0x3000, 0x3000 - 0x500));
        sim.frame = 6331;
        sim.target_opportunity(me, Obj::Unit(foe), 6331);
        (sim, me, foe, at)
    };
    let (sim, me, foe, at) = hit(true);
    let front = sim.units[me].orders.front().expect("an order");
    let Body::Move(m) = front.body else {
        panic!("a move, not {:?}", front.body);
    };
    assert_eq!(m.kind, MoveKind::MoveTo, "a MOVE_TO");
    let here = Pos::new(0x3000, 0x3000 - 0x500);
    let off = crate::world::vector_dist((m.dest.x - here.x).abs(), (m.dest.y - here.y).abs());
    assert!(off >= 0x600 - 0x60, "0x600 from its own point: {off:#x}");
    assert!(
        m.dest.y < here.y,
        "away from the ship at {at:?}: {:?}",
        m.dest
    );
    assert!(sim.units[me].group_ptr.is_some(), "pushed as a group");
    assert_eq!(sim.units[foe].full, 5, "find_melee_pos's +5");
    let (sim, me, foe, _) = hit(false);
    assert!(
        matches!(
            sim.units[me].orders.front().map(|o| &o.body),
            Some(Body::Attack(_))
        ),
        "a land attacker is attacked"
    );
    let _ = foe;
}

/// **The step-away's test sweeps with `nocoll`** (item 5190,
/// `docs/RECGAME.md` §74): `Unit::target_opportunity@005fffc0:423` asks
/// `find_attack_pos(this, o, who, 1, &x, &y, 1)`, and the last `1` is
/// `UnitType::find_nearby_spot`'s `param_12`, which takes a passable
/// candidate with no collision test (`0061e334`). Row 30's Flamethrower
/// `7/81` (TI 131, land), struck from the sea by `6/2` (TI 348) on 7137,
/// found a spot on the shore round the ship and attacked it in theirs,
/// where ours swept pairwise, found every shore candidate taken, and
/// stepped away. Here the ship's one land tile within the sweep is held
/// by a blocker: pairwise refuses it, `nocoll` takes it, and the hit is
/// answered with an `ATTACK`.
#[test]
fn the_step_away_s_sweep_takes_an_occupied_shore_spot() {
    use crate::orders::Body;
    let (mut sim, shooter) = at_war();
    let mut short = sim.tables.unit_types[shooter].clone();
    short.combat.max_range = 1;
    short.combat.block_radius = 48;
    short.combat.domain = Domain::Land;
    short.kind.domain = Domain::Land;
    let short = sim.add_unit_type(short);
    let mut ship = sim.tables.unit_types[shooter].clone();
    ship.combat.max_range = 10;
    ship.combat.domain = Domain::Sea;
    ship.kind.domain = Domain::Sea;
    let ship = sim.add_unit_type(ship);
    let mut wall = sim.tables.unit_types[shooter].clone();
    wall.combat.block_radius = 0x180;
    wall.combat.big_radius = 0x180;
    let wall = sim.add_unit_type(wall);
    let at = Pos::new(0x6000, 0x6000);
    let t = at.tile();
    for dx in -20..=20 {
        for dy in -20..=20 {
            sim.world.set_tile_mask(Pos::new(t.x + dx, t.y + dy), 0x20);
        }
    }
    let foe = put(&mut sim, 1, ship, at);
    let me = put(&mut sim, 0, short, Pos::new(at.x, at.y - 14 * 0xc0));
    // The far arm's ring (`local_2c`): `(range + 2) · 0xc0` past both radii.
    let ring =
        sim.profile(Obj::Unit(foe)).big_radius + sim.profile(Obj::Unit(me)).big_radius + 3 * 0xc0
            - 0x60;
    let shore = Pos::new(at.x, at.y - ring);
    let st = shore.tile();
    for dx in -1..=1 {
        sim.world.set_tile_mask(Pos::new(st.x + dx, st.y), 0);
    }
    // Each blocker's bits seated (`CollCheck`), which the land asker's
    // pairwise test reads through `collide_here`.
    for dx in [-0xc0, 0, 0xc0] {
        let w = put(&mut sim, 1, wall, Pos::new(shore.x + dx, shore.y));
        sim.coll_add(w);
    }
    sim.frame = 7137;
    let here = sim.units[me].pos;
    let site = super::SITE_ATTACK_POS_OPPORTUNITY;
    assert_eq!(
        sim.find_attack_pos(me, Obj::Unit(foe), here, site),
        None,
        "every shore spot is taken pairwise (shore {shore:?}, ring {ring:#x}, me {here:?})"
    );
    let spot = sim
        .find_attack_pos_nocoll(me, Obj::Unit(foe), here, site)
        .expect("nocoll takes the passable spot");
    assert_eq!(spot.tile().y, st.y, "on the shore: {spot:?}");
    sim.target_opportunity(me, Obj::Unit(foe), 7137);
    assert!(
        matches!(
            sim.units[me].orders.front().map(|o| &o.body),
            Some(Body::Attack(_))
        ),
        "it attacks, not steps away: {:?}",
        sim.units[me].orders.front().map(|o| &o.body)
    );
}

/// **A lethal turn's crew clears its disc where the turn laid it** (item
/// 4972, `docs/RECGAME.md` §17.4). `Object::take_damage@00652020`'s turn
/// arm runs before `Unit::close@0060ee50`, and `Guy::set_new_location`
/// writes each crew figure's `x`/`y` (`+0xc`/`+0x10`) on the turned offset
/// without a `CollCheck::move_unit` (a crew figure, `guy_num >=
/// squad_size`, owns no bits). `Objects::kill_guy@00659410` then clears
/// `radius[coll_size]` about that figure's *new* cell. Row 98's Heavy
/// Machine Gun `1/152` on 9730: its crew stood at unit cell (5, 5) of world
/// cell 2066 and its record lies at (4, 3); the Infantry `1/94` beside it,
/// stepped to (5, 5) the same frame, kept rows 5 and 6 of its disc in the
/// original, where the clear about the seat took the whole of it here.
#[test]
fn a_lethal_turn_s_crew_clears_its_disc_on_the_turned_offset() {
    use crate::movement::collide::ucell;
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.obj_masks |= mask::FOOT;
    sim.tables.unit_types[ty].combat.block_radius = 48;
    let lead = Pos::new(3192, 31800);
    let u = put(&mut sim, 0, ty, lead);
    sim.units[u].movement.body.pos = lead;
    sim.units[u].movement.facing = crate::movement::Angle::INITIAL;
    sim.roster.art.tracks.insert(9101, (119, 97));
    for piece in [9100, 9101] {
        sim.units[u]
            .guys
            .push(crate::units::anim::Guy::fresh(piece));
    }
    sim.seat_guys(u);
    let seat = ucell(sim.units[u].guys[1].follow.expect("crew").body.pos);
    let bound = Pos::new(60 * UNITS_PER_CELL, 60 * UNITS_PER_CELL);
    let blow = Angle(0x7f1a_0000);
    let turned = Angle(blow.0.wrapping_add(i32::MIN));
    let laid = ucell(crate::movement::follower_des(
        lead,
        turned,
        (119, 97),
        bound,
    ));
    let g0 = ucell(lead);
    let near = |a: Pos, b: Pos| (a.x - b.x).abs() <= 1 && (a.y - b.y).abs() <= 1;
    // A neighbour's bits over both discs: the seat's and the laid point's.
    let mut kept = Vec::new();
    for c in [seat, laid] {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let p = Pos::new(c.x + dx, c.y + dy);
                sim.movement.coll.set(p.x, p.y, true);
                if !near(p, laid) && !near(p, g0) {
                    kept.push(p);
                }
            }
        }
    }
    assert!(
        !kept.is_empty(),
        "the seat's disc reaches past the two cleared"
    );
    sim.units[u].health = 0;
    sim.close_unit(u, 3, 9729, Some(CasualtyPose::Hit(HitSource::Direct, blow)));
    let d = sim.combat.deaths.last().expect("a record");
    assert_eq!(
        ucell(d.figures.place[1].pos),
        laid,
        "the record lies on the laid point"
    );
    for dy in -1..=1 {
        for dx in -1..=1 {
            assert!(
                !sim.movement.coll.get(laid.x + dx, laid.y + dy),
                "the laid point's disc is cleared at ({dx}, {dy})"
            );
        }
    }
    for p in kept {
        assert!(
            sim.movement.coll.get(p.x, p.y),
            "the seat's cell {p:?} is a neighbour's still"
        );
    }
}

/// **A lethal turn re-lays the crew about guy 0** (item 4935,
/// `docs/RECGAME.md` §17.4): `Object::take_damage@00652020`'s turn arm
/// calls `Guy::set_angle(guy 0, angle, 1)`, whose crew loop
/// (`Guy::set_angle@005d9010`) puts every crew figure on guy 0's point plus
/// its track turned by the new angle, so the records `add_death` takes lie
/// there. Row 98's Monarch `2/0` on 3521, seated at `Angle::INITIAL` and
/// struck from `0x7f1a0000`: its crew lay at (3313, 31892) and (3074,
/// 31901) in the original, where the seat's (3047, 31855) and (3165, 31644)
/// stood here (track (119, 97) is near its first). A trackless crew figure
/// lies on guy 0's point.
#[test]
fn a_lethal_turn_lays_the_crew_on_the_turned_offset() {
    let (mut sim, ty) = at_war();
    sim.tables.unit_types[ty].combat.obj_masks |= mask::FOOT;
    let lead = Pos::new(3192, 31800);
    let u = put(&mut sim, 0, ty, lead);
    sim.units[u].movement.body.pos = lead;
    sim.units[u].movement.facing = crate::movement::Angle::INITIAL;
    sim.roster.art.tracks.insert(9101, (119, 97));
    for piece in [9100, 9101, 9103] {
        sim.units[u]
            .guys
            .push(crate::units::anim::Guy::fresh(piece));
    }
    sim.seat_guys(u);
    let bound = Pos::new(60 * UNITS_PER_CELL, 60 * UNITS_PER_CELL);
    let blow = Angle(0x7f1a_0000);
    let turned = Angle(blow.0.wrapping_add(i32::MIN));
    let seated = crate::movement::follower_des(lead, Angle::INITIAL, (119, 97), bound);
    let want = crate::movement::follower_des(lead, turned, (119, 97), bound);
    assert_ne!(seated, want, "the seat and the turn part");
    sim.units[u].health = 0;
    sim.close_unit(u, 3, 3521, Some(CasualtyPose::Hit(HitSource::Direct, blow)));
    let d = sim.combat.deaths.last().expect("a record");
    assert_eq!(d.figures.n, 3);
    assert_eq!(d.figures.place[0].pos, lead, "guy 0 stays");
    assert_eq!(d.figures.place[1].pos, want, "crew 0 on its turned offset");
    assert_eq!(
        d.figures.place[2].pos, lead,
        "a trackless crew figure on guy 0"
    );
    for k in 0..3 {
        assert_eq!(d.figures.place[k].angle, turned, "figure {k} faces away");
    }
}

/// **A unit healed past its hits weighs its hits** (item 5078,
/// `docs/RECGAME.md` §25.8): `compare_target@0064e5c0` divides by
/// `ObjectData::hits_left@006535c0`, `min(hits, hits − damage)`, so a
/// negative `damage` reads the type's hits. Row 97's building `0/2011` on
/// run2076's 16552 took `1/223` at `damage` −7 over `1/225` at −3, the
/// two at 161 and a bearing apart.
#[test]
fn a_unit_healed_past_its_hits_weighs_its_hits() {
    let (mut sim, _) = at_war();
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 161,
        combat: Profile {
            cost: 100,
            attack: 15,
            max_range: 4,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let b = sim.add_building(1, Pos::new(3000, 3000), 0);
    sim.buildings[b].started = true;
    sim.buildings[b].active = true;
    sim.buildings[b].health = 1200;
    sim.buildings[b].combat = Some(Profile {
        attack: 10,
        max_range: 6,
        cost: 100,
        x_size: 2,
        y_size: 2,
        ..Profile::default()
    });
    let t = put(&mut sim, 0, ty, Pos::new(3400, 3000));
    let weigh = |sim: &mut Sim, health: i32| {
        sim.units[t].health = health;
        sim.compare_target(Obj::Building(b), Obj::Unit(t), false, false)
    };
    let max = sim.units[t].max_health;
    assert_eq!(max, 161);
    // Each of these is 'damaged' (health ≠ hits): only the divisor moves.
    let wounded = weigh(&mut sim, 160);
    let minus_7 = weigh(&mut sim, 168);
    let minus_3 = weigh(&mut sim, 164);
    assert_eq!(minus_7, minus_3, "−7 and −3 both weigh 161");
    assert!(
        minus_7 < wounded,
        "161 is over 160: {minus_7} against {wounded}"
    );
    assert!(
        minus_7 > wounded * 160 / 168,
        "and under 168 the value would be lower still: {minus_7}"
    );
    assert_eq!(weigh(&mut sim, -5), weigh(&mut sim, 0), "floored at 0");
}

/// **`do_move`'s captain retarget reads `near` by its number** (item 5203,
/// `do_move@005f7b30:252`–`:283`, `docs/RECGAME.md` §82): the original
/// keeps `near_o`/`near_who` and asks `objects[near_who][near_o]`, so a
/// number handed on after a death names its new holder. Row 65's `4/284`
/// (TI 136) on 11123: `near` `7/116`, our slot the dead uid 595, the
/// number's holder uid 647, which theirs' `change_target` writes.
#[test]
fn a_captain_s_near_is_the_holder_of_its_number_not_the_dead_slot() {
    let (mut sim, ty) = at_war();
    let me = put(&mut sim, 0, ty, Pos::new(3000, 3000));
    let dead = put(&mut sim, 1, ty, Pos::new(3300, 3000));
    let number = sim.units[dead].index;
    sim.units[dead].health = 0;
    let heir = put(&mut sim, 1, ty, Pos::new(3400, 3000));
    sim.units[heir].index = number;
    sim.units[me].near = Some(Obj::Unit(dead));
    assert_eq!(
        sim.near_holding(me),
        Some(Obj::Unit(heir)),
        "the number's holder"
    );
    assert!(sim.active(Obj::Unit(heir)), "and it is live");
    sim.units[me].near = None;
    assert_eq!(sim.near_holding(me), None, "no near, no holder");
}

/// **A trackless crew figure's death record lies on guy 0's body, never on
/// the unit's `pos`** (item 5202, `docs/RECGAME.md` §79). Row 105's Supply
/// Wagon `1/55` (TI 63, three figures, no track) dies on 7748 with its
/// `pos` a step ahead of guy 0's body: theirs' three records lie on
/// (60573, 46870), guy 0's point; ours laid the two crew records on the
/// `pos`, (60596, 46878).
#[test]
fn a_trackless_crew_figure_s_record_lies_on_guy_zero_s_body() {
    let (mut sim, ty) = at_war();
    let body = Pos::new(60573, 46870);
    let ahead = Pos::new(60596, 46878);
    let u = put(&mut sim, 1, ty, ahead);
    sim.units[u].pos = ahead;
    sim.units[u].movement.body.pos = body;
    for piece in [4237, 16909, 29581] {
        sim.units[u]
            .guys
            .push(crate::units::anim::Guy::fresh(piece));
    }
    sim.seat_guys(u);
    assert!(
        sim.units[u].guys.iter().all(|g| g.follow.is_none()),
        "no figure has a track"
    );
    sim.units[u].health = 0;
    sim.close_unit(u, 3, 7748, Some(CasualtyPose::Unarmed));
    let d = sim.combat.deaths.last().expect("a record");
    assert_eq!(d.figures.n, 3, "one record a figure");
    for k in 0..3 {
        assert_eq!(
            d.figures.place[k].pos, body,
            "figure {k}'s record lies on guy 0's body"
        );
    }
}

/// **The idle radius's computer rung asks the unit's `0x40000`, not the
/// leader** (item 5261, `docs/RECGAME.md` §140): `find_melee_target@005ff9c0`
/// widens an idle search to `unit_respond_range * 0x180` on `5ffd79: testl
/// $0x40000, 0x68(%esi)`, the unit's own `unit_masks`, which
/// `Leader::defeat@006ecb00`'s unit walk clears. A defeated computer's
/// surviving unit searches at the human's `unit_respond_range * 0xc0`: row
/// 103's who 5 Flamethrower `5/59` took 4/1586 at 0x1200 on 16949 in this
/// crate, and theirs took nothing.
#[test]
fn a_defeated_computer_s_unit_searches_at_the_human_s_respond_radius() {
    for case in ["computer", "bit cleared", "human"] {
        let (mut sim, foe_ty) = at_war();
        sim.cities.nation[0].human = case == "human";
        sim.ai.lobby.difficulty = 5;
        let t = sim.tables.tuning;
        let (near, far) = (t.unit_respond_range * 0xc0, t.unit_respond_range * 0x180);
        let at = Pos::new(0x1200, 0x1200);
        let me = put(&mut sim, 0, foe_ty, at);
        sim.units[me].combat.stance = combat::Stance::Aggressive;
        sim.units[me].ai_bit_cleared = case == "bit cleared";
        let distance = (near + far) / 2;
        let foe = put(&mut sim, 1, foe_ty, Pos::new(at.x + distance + 48, at.y));
        assert_eq!(sim.attack_dist(Obj::Unit(me), Obj::Unit(foe)), distance);
        assert_eq!(
            sim.find_melee_target(me, -1),
            (case == "computer").then_some(Obj::Unit(foe)),
            "{case}"
        );
    }
}

/// **A unit open past its hits is in range of an enemy in reach** (item
/// 5454, `docs/RECGAME.md` §201; the ledger's A-14): `ObjectData::
/// is_in_range@006486b0:18` heads with the slot's bit (`obj + 8 & 1`) and
/// then, for a unit, the map; no compare of hit points in the function. A
/// `swap_team` copy or a captain rescaled under its damage is open at or
/// under 0 hits, and the original reaches it; a closed slot it does not.
///
/// Made to fail with `Unit::alive` back on `health > 0`.
#[test]
fn a_unit_open_past_its_hits_is_in_range_of_an_enemy_in_reach() {
    let (mut sim, ty) = at_war();
    let at = Pos::new(29 * 0x300 + 0x180, 30 * 0x300 + 0x180);
    let target = put(&mut sim, 0, ty, at);
    let shooter = put(&mut sim, 1, ty, Pos::new(at.x + 3 * 0xc0, at.y));
    let (a, t) = (Obj::Unit(shooter), Obj::Unit(target));
    assert!(sim.is_in_range(a, t), "in reach with its hits");
    sim.units[target].health = -4;
    sim.units[target].open_past_hits = true;
    assert!(!sim.units[target].has_hits() && sim.units[target].open());
    assert!(sim.is_in_range(a, t), "open past its hits: the slot's bit");
    assert!(sim.is_in_range_struck(a, t), "and the struck form agrees");
    sim.units[target].open_past_hits = false;
    assert!(!sim.is_in_range(a, t), "a closed slot is out of range");
}
