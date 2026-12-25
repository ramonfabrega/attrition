//! The diplomacy screen's clicks against the original's handlers (item
//! 5329, `docs/CLIENT_INPUT.md` §52.2).

use super::*;
use rondata::diff::Built;
use rondata::input::Stream;
use sim::leaders::declare::DECLARE_WAR;
use sim::tech::SPELL_BASE;

/// who=0 the console's human, who=1 and who=2 computers, all at peace,
/// team style 0, no rush rules, 5000 of every good: item 5326's fixture.
fn fixture() -> Sim {
    let mut s = Sim::new(sim::Tuning::RON, sim::World::new(2, 2), 3);
    s.cities.nation[0].human = true;
    s.ai.lobby.team_style = 0;
    s.ai.lobby.difficulty = 0;
    s.ai.lobby.rush_rules = 0;
    for (l, h) in s
        .economy
        .ledgers
        .iter_mut()
        .zip(s.economy.holdings.iter_mut())
    {
        l.bucket = [5_000; 6];
        h.available = [true; 6];
    }
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        s.set_diplo(a, b, 1);
    }
    s.frame = 5_000;
    s
}

const SHIFT: Mods = Mods {
    shift: true,
    alt: false,
};
const ALT: Mods = Mods {
    shift: false,
    alt: true,
};

/// **A click mints the order the original's handler mints** (§52.2): each
/// click on the screen, by who=0, and the order its handler issues, its
/// values written from the handler's reading (§52.1) and never from the
/// module's own arithmetic. Each order is then pushed through the turn
/// pump the runner feeds (`Stream::pump_empty`, `FreeRunner::issue`) and
/// applied, so the next click reads the records the last one moved, and
/// the stream must take every one.
#[test]
fn a_click_mints_the_order_the_original_s_handler_mints() {
    use Command as C;
    let food = Resource::Food;
    let wood = Resource::Timber;
    let (f, t) = (food.index() as i32, wood.index() as i32);
    let none = Mods::default();
    // (whom, click, the order expected; None where the handler mints
    // nothing).
    let steps: Vec<(Player, Click, Option<Command>)> = vec![
        // The peace check asks peace, and asked again withdraws it.
        (
            1,
            Click::Peace,
            Some(C::Treaty {
                who: 0,
                whom: 1,
                treaty: 1,
            }),
        ),
        // The spot already asked mints nothing.
        (1, Click::Spot(1), None),
        (
            1,
            Click::Peace,
            Some(C::Treaty {
                who: 0,
                whom: 1,
                treaty: -1,
            }),
        ),
        (
            1,
            Click::Alliance,
            Some(C::Treaty {
                who: 0,
                whom: 1,
                treaty: 2,
            }),
        ),
        (
            1,
            Click::Spot(0),
            Some(C::Treaty {
                who: 0,
                whom: 1,
                treaty: -1,
            }),
        ),
        (1, Click::Spot(0), None),
        // The give: 100, 500 with shift; alt is the whole stock less what
        // stands offered (5000 − 600), and another alt is clamped to the
        // nothing left.
        (
            2,
            Click::Give(food, none),
            Some(C::Tribute {
                who: 0,
                whom: 2,
                good: f,
                amount: 100,
            }),
        ),
        (
            2,
            Click::Give(food, SHIFT),
            Some(C::Tribute {
                who: 0,
                whom: 2,
                good: f,
                amount: 500,
            }),
        ),
        (
            2,
            Click::Give(food, ALT),
            Some(C::Tribute {
                who: 0,
                whom: 2,
                good: f,
                amount: 4_400,
            }),
        ),
        // The demand: 100, 500 with shift, 1000 with alt.
        (
            2,
            Click::Demand(wood, none),
            Some(C::DemandTribute {
                who: 0,
                whom: 2,
                good: t,
                amount: 100,
            }),
        ),
        (
            2,
            Click::Demand(wood, SHIFT),
            Some(C::DemandTribute {
                who: 0,
                whom: 2,
                good: t,
                amount: 500,
            }),
        ),
        (
            2,
            Click::Demand(wood, ALT),
            Some(C::DemandTribute {
                who: 0,
                whom: 2,
                good: t,
                amount: 1_000,
            }),
        ),
        // The attack check toggles its request.
        (
            2,
            Click::Attack(1),
            Some(C::ProposeAttack {
                who: 0,
                whom: 2,
                whose: 1,
                onoff: 1,
            }),
        ),
        (
            2,
            Click::Attack(1),
            Some(C::ProposeAttack {
                who: 0,
                whom: 2,
                whose: 1,
                onoff: 0,
            }),
        ),
        // Accept commits; accept on a committed deal is the reject.
        (2, Click::Accept, Some(C::Accept { who: 0, whom: 2 })),
        (2, Click::Accept, Some(C::Reject { who: 0, whom: 2 })),
        // The other has not committed: the reject button clears the table.
        (2, Click::Reject, Some(C::ClearAll { who: 0, whom: 2 })),
        (
            2,
            Click::Give(food, ALT),
            Some(C::Tribute {
                who: 0,
                whom: 2,
                good: f,
                amount: 5_000,
            }),
        ),
        (
            2,
            Click::ClearTributes,
            Some(C::ClearTributes { who: 0, whom: 2 }),
        ),
    ];
    let mut screen = Diplomacy::default();
    screen.open();
    let mut built = Built::bare(fixture());
    let mut stream = Stream::pump_empty();
    for (k, (whom, click, want)) in steps.into_iter().enumerate() {
        let frame = k as i32 + 1;
        screen.negotiate(whom);
        let out = screen.click(&built.sim, 0, whom, frame, click);
        let got = match out {
            Outcome::Order((fr, play, cmds)) => {
                assert_eq!((fr, play, cmds.len()), (frame, 0, 1), "{click:?}");
                Some(cmds[0].clone())
            }
            Outcome::Nothing => None,
            other => panic!("{click:?}: {other:?}"),
        };
        assert_eq!(got, want, "step {k}: {click:?} on {whom}");
        if let Some(cmd) = got {
            stream.push(&(frame, 0, vec![cmd.clone()]));
            let done = stream.apply(frame, &mut built);
            assert!(done.skipped.is_empty(), "{cmd:?}: {:?}", done.skipped);
        }
    }
    // What the orders left on who=0's record with who=2, read once: the
    // last give stood and the clear took it off; the attack withdrawn.
    let row = Diplomacy::row(&built.sim, 0, 2).unwrap();
    assert_eq!(row.offers, [0; 6]);
    assert!(row.attacks.is_empty());
    assert!(!row.committed);
}

/// The reject button rejects when the other side has committed the deal
/// (`reject_concept` 1 or 2).
#[test]
fn the_reject_button_rejects_a_committed_deal() {
    let mut s = fixture();
    s.leaders.tribute[2].dip[0].agree = 1;
    let mut screen = Diplomacy::default();
    screen.negotiate(2);
    assert_eq!(
        screen.click(&s, 0, 2, 7, Click::Reject),
        Outcome::Order((7, 0, vec![Command::Reject { who: 0, whom: 2 }]))
    );
}

/// **The declaration**: `do_declare_war`'s confirmation, then
/// `OPTION_DECLARE`'s order at the yes; at war nothing; the alliance
/// broken to peace (level 1); and the war the stream takes.
#[test]
fn the_declare_confirms_and_the_yes_mints_the_declare() {
    let mut screen = Diplomacy::default();
    screen.open();
    let mut built = Built::bare(fixture());
    let out = screen.click(&built.sim, 0, 1, 1, Click::Declare);
    assert_eq!(out, Outcome::Confirm(Confirm { whom: 1, level: 0 }));
    // A no closes it and mints nothing.
    assert_eq!(screen.answer(&built.sim, 0, 1, false), None);
    assert_eq!(screen.confirm, None);
    screen.click(&built.sim, 0, 1, 1, Click::Declare);
    let order = screen.answer(&built.sim, 0, 1, true).unwrap();
    assert_eq!(
        order,
        (
            1,
            0,
            vec![Command::Declare {
                who: 0,
                whom: 1,
                treaty: 0
            }]
        )
    );
    let mut stream = Stream::pump_empty();
    stream.push(&order);
    let done = stream.apply(1, &mut built);
    assert!(done.skipped.is_empty(), "{:?}", done.skipped);
    assert!(built.sim.is_enemy(0, 1));
    // At war: the handler opens nothing.
    assert_eq!(
        screen.click(&built.sim, 0, 1, 2, Click::Declare),
        Outcome::Nothing
    );
    // Allied both ways: the confirmation breaks the alliance, level 1.
    built.sim.set_diplo(0, 2, 2);
    assert_eq!(
        screen.click(&built.sim, 0, 2, 3, Click::Declare),
        Outcome::Confirm(Confirm { whom: 2, level: 1 })
    );
    assert_eq!(
        screen.answer(&built.sim, 0, 3, true),
        Some((
            3,
            0,
            vec![Command::Declare {
                who: 0,
                whom: 2,
                treaty: 1
            }]
        ))
    );
}

/// **`do_declare_war`'s refusals**, each a feedback line and no order: the
/// teams locked, the purse short, the rush rules not run out.
#[test]
fn the_declare_refuses_as_do_declare_war_does() {
    let mut screen = Diplomacy::default();
    // Team style 1 locks the teams.
    let mut s = fixture();
    s.ai.lobby.team_style = 1;
    assert_eq!(
        screen.click(&s, 0, 1, 1, Click::Declare),
        Outcome::Refused(Refusal::TeamsLocked)
    );
    assert_eq!(screen.refused, Some(Refusal::TeamsLocked));
    assert_eq!(screen.confirm, None);
    // Team style 7 with who=1 on no team: neutral, so not refused.
    s.ai.lobby.team_style = 7;
    s.leaders.team[1] = 8;
    assert_eq!(
        screen.click(&s, 0, 1, 1, Click::Declare),
        Outcome::Confirm(Confirm { whom: 1, level: 0 })
    );
    // A declaration priced and a purse short of it.
    let mut s = fixture();
    let row = DECLARE_WAR + 1 - SPELL_BASE;
    s.orders.spells = vec![sim::orders::SpellType::default(); row + 1];
    s.orders.spells[row].cost2 = [8; 6];
    s.economy.ledgers[0].bucket = [0; 6];
    assert!(!s.afford_dow(0, 1, 0), "the fixture prices the war");
    assert_eq!(
        screen.click(&s, 0, 1, 1, Click::Declare),
        Outcome::Refused(Refusal::CannotAfford)
    );
    // Rush rules whose age no leader has reached: no war yet.
    let mut s = fixture();
    s.ai.lobby.rush_rules = 3;
    assert_eq!(
        screen.click(&s, 0, 1, 1, Click::Declare),
        Outcome::Refused(Refusal::NoWarYet)
    );
    // A defeated leader takes an order still, its seat's bit left set (item
    // 5667, §154), and has no row.
    let mut s = fixture();
    s.leaders.defeated[2] = true;
    let ask = Command::Treaty {
        who: 0,
        whom: 2,
        treaty: 1,
    };
    assert_eq!(
        screen.click(&s, 0, 2, 1, Click::Peace),
        Outcome::Order((1, 0, vec![ask]))
    );
    assert_eq!(Diplomacy::others(&s, 0), vec![1]);
}

/// The screen's lines (ours): the overview names each other leader and
/// their ask; the negotiation screen the table.
#[test]
fn the_lines_read_the_records() {
    let mut s = fixture();
    s.leaders.tribute[1].dip[0].treaty = 2;
    s.leaders.tribute[0].dip[1].offers[Resource::Food.index()] = 100;
    let name = |p: Player| format!("P{p}");
    let mut screen = Diplomacy::default();
    assert!(screen.lines(&s, 0, &name).is_empty());
    screen.open();
    assert_eq!(
        screen.lines(&s, 0, &name),
        vec!["Diplomacy", "P1: peace, asks alliance", "P2: peace"]
    );
    screen.negotiate(1);
    assert_eq!(
        screen.lines(&s, 0, &name),
        vec![
            "P1: peace",
            "You ask nothing; they ask alliance",
            "You give 100 Food",
            "No one has agreed",
        ]
    );
    // Back is the overview; close shuts the screen.
    screen.back();
    assert_eq!(screen.whom, None);
    assert!(screen.open);
    screen.close();
    assert_eq!(screen, Diplomacy::default());
}

/// **The drawn screen's buttons** (item 5333, §54; ours): the overview
/// offers each other leader's negotiation and declaration, the table's
/// give takes the press's modifiers, and an open confirmation offers its
/// yes and no alone, the yes the declaration's order.
#[test]
fn the_buttons_act_as_their_clicks() {
    let s = fixture();
    let mut screen = Diplomacy::default();
    assert!(screen.drawn(&s, 0, &name).is_empty());
    screen.open();
    let acts: Vec<Act> = screen
        .buttons(&s, 0, &name)
        .into_iter()
        .map(|(_, a)| a)
        .collect();
    assert_eq!(
        acts,
        vec![
            Act::Negotiate(1),
            Act::Do(1, Click::Declare),
            Act::Do(1, Click::Status),
            Act::Negotiate(2),
            Act::Do(2, Click::Declare),
            Act::Do(2, Click::Status),
            Act::Close,
        ]
    );
    assert_eq!(
        screen.act(&s, 0, 7, Act::Negotiate(2), Mods::default()),
        None
    );
    assert_eq!(screen.whom, Some(2));
    // The give's button carries no modifier; the press's shift is 500.
    let give = Act::Do(2, Click::Give(Resource::Food, Mods::default()));
    assert!(screen.buttons(&s, 0, &name).iter().any(|(_, a)| *a == give));
    assert_eq!(
        screen.act(&s, 0, 7, give, SHIFT),
        Some((
            7,
            0,
            vec![Command::Tribute {
                who: 0,
                whom: 2,
                good: Resource::Food.index() as i32,
                amount: 500,
            }]
        ))
    );
    // The declaration at peace opens its confirmation: yes and no alone.
    assert_eq!(
        screen.act(&s, 0, 7, Act::Do(2, Click::Declare), Mods::default()),
        None
    );
    let acts: Vec<Act> = screen
        .buttons(&s, 0, &name)
        .into_iter()
        .map(|(_, a)| a)
        .collect();
    assert_eq!(acts, vec![Act::Yes, Act::No]);
    assert_eq!(
        screen.act(&s, 0, 7, Act::Yes, Mods::default()),
        Some((
            7,
            0,
            vec![Command::Declare {
                who: 0,
                whom: 2,
                treaty: 0,
            }]
        ))
    );
    assert_eq!(screen.act(&s, 0, 7, Act::Close, Mods::default()), None);
    assert_eq!(screen, Diplomacy::default());
}
