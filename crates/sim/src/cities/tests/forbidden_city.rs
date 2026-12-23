//! A Forbidden City that is a city, closed (item 5549, `docs/RECGAME.md`
//! §218): `Build::close@00628980` closes the city record (`:175`) before the
//! wonder's arm asks who holds what (`:404`), so the arm counts without it.
//! Every expected value is the original's own, `tools/emu/forbidden_close.py`.

use super::*;

/// What the close of who 1's Forbidden City left on who 1: the defeat's type
/// and captor, and the capital clock's timer and modifier.
type Fate = (Option<(i32, i32)>, i32, i32);

struct Case {
    mode: i32,
    /// The Forbidden City's record: its slot in who 1's list, and its race and founder.
    slot: usize,
    of: Player,
    /// Another city of who 1's own founding stands in the other slot.
    other: bool,
    /// Who 0 holds who 1's former capital.
    taken: bool,
}

fn closed(k: &Case) -> Fate {
    let mut sim = world_sim();
    let t = install_types(&mut sim);
    let mut tree = sim.tables.tech_tree.clone();
    while tree.types.len() <= crate::leaders::capital::FORBIDDEN_CITY {
        tree.add(tech::TypeDef::building("filler"));
    }
    tree.types[crate::leaders::capital::FORBIDDEN_CITY].kind = tech::Kind::Building {
        auto: false,
        wonder: true,
    };
    sim.set_tech_tree(tree);
    sim.ai.lobby.elimination = k.mode;
    for l in &mut sim.tech {
        l.epoch[tech::Line::Civic as usize] = 4;
    }
    let mut row = bt(Ident::Metropolis, Some(t.town), "ean", 7, 7, 600, 5000, 20);
    row.tree = Some(crate::leaders::capital::FORBIDDEN_CITY);
    let ty = sim.add_build_type(row);

    let (_, theirs) = city_at(&mut sim, &t, 0, 8, 8);
    let mut own = Vec::new();
    for s in 0..=1 {
        if s == k.slot || k.other {
            own.push((s, city_at(&mut sim, &t, 1, 8 + 40 * s as i32, 48)));
        }
    }
    for &(_, (_, c)) in &own {
        sim.cities.cities[c].capital = false;
    }
    if k.taken {
        sim.cities.cities[theirs].was_capital |= 1 << 1;
    }
    let (b, c) = own.iter().find(|o| o.0 == k.slot).expect("laid").1;
    sim.buildings[b].ty = Some(ty);
    assert!(sim.is_forbidden_city(b) && sim.building_is_city(b));
    sim.cities.cities[c].race = Some(k.of);
    sim.cities.cities[c].founder = k.of;
    // In play a border fix is the daemon's to walk, so no territory moves under the
    // close: the clock's modifier is the city counts' alone, as the rig's is.
    sim.in_play = true;
    for h in &mut sim.economy.holdings {
        h.territory = 0;
    }
    sim.close_building_for(b, 1);
    assert!(!sim.cities.cities[c].alive, "the city closed with it");
    let e = sim.leader_endgame(1);
    (
        sim.leaders.defeated[1].then_some((e.defeat_type, e.defeated_by)),
        i32::from(e.lost_capital_timer),
        e.lost_capital_modifier,
    )
}

/// **The city closes first, and the arm counts without it.** Under Sudden
/// Death the leader's own falls to no one unless a lower slot of its own
/// still stands, and a taken one takes nobody down; under Capital the
/// clock's modifier reads the lowered `city_num`; and a last city's defeat
/// leaves the arm no capital to find.
#[test]
fn a_forbidden_city_closes_its_city_before_the_holders_are_walked() {
    let case = |mode, slot, of, other, taken| {
        closed(&Case {
            mode,
            slot,
            of,
            other,
            taken,
        })
    };
    let got = [
        case(3, 0, 1, true, false),
        case(3, 0, 1, false, false),
        case(3, 1, 1, true, false),
        case(3, 0, 0, true, false),
        case(3, 1, 0, true, false),
        case(1, 0, 1, true, true),
        case(0, 0, 1, true, true),
        case(1, 0, 1, false, true),
    ];
    let still = |timer, modifier| (None, timer, modifier);
    let want: [Fate; 8] = [
        (Some((3, -1)), 0, 0),
        (Some((3, -1)), 0, 0),
        (Some((3, 1)), 0, 0),
        still(0, 0),
        (Some((3, 1)), 0, 0),
        still(1, 256),
        still(1, 256),
        (Some((0, -1)), 0, 0),
    ];
    assert_eq!(got, want);
}
