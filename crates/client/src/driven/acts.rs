//! **P21: five of the original's acting keys act here as there** (item
//! 5369, `docs/CLIENT_INPUT.md` §71): alt Up and alt Down (entries 83 and
//! 84) step the selection's hilite index and pan nothing; Space and shift
//! Space (108 and 109) walk the message window's events and put the
//! camera on each; ctrl alt F12 (73) does nothing outside a scenario
//! test. Each pressed through the window's own key path on a started game.
use super::*;

fn with(d: &mut Driver, mods: input::Mods, f: impl FnOnce(&mut Driver)) {
    d.app.input.mods = mods;
    d.app.ctrl = mods.ctrl;
    f(d);
    d.app.ctrl = false;
    d.app.input.mods = input::Mods::default();
}

const ALT: input::Mods = input::Mods {
    shift: false,
    ctrl: false,
    alt: true,
};

#[test]
fn the_original_s_acting_keys_act_here() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let scene = d.app.world.runner.scene(Some(0));
    let own: Vec<_> = scene
        .units
        .iter()
        .filter(|u| u.owner == 0)
        .take(2)
        .map(|u| u.id)
        .collect();
    assert_eq!(own.len(), 2, "slot 0 has two units");
    d.app.input.selection = own.clone();

    // Alt Up held across a present: the hilite index steps, the arrows
    // pan nothing (`Camera::check_scroll` reads them only with alt up).
    let camera = d.app.camera;
    let mut now = 100;
    let mut walk = Vec::new();
    for up in [true, true, true, false, false] {
        let arrow = if up {
            NamedKey::ArrowUp
        } else {
            NamedKey::ArrowDown
        };
        with(&mut d, ALT, |d| {
            d.down(named(arrow));
            now += 100;
            d.tick(now);
            d.up(named(arrow));
        });
        walk.push(d.app.input.hilite.index_on(&own));
    }
    assert_eq!(walk, [0, 1, -1, 1, 0], "alt Up and alt Down's walk");
    assert_eq!(d.app.camera, camera, "a held arrow under alt panned");
    assert_eq!(d.app.input.selection, own, "the selection moved");
    assert!(d.app.issued.is_empty() && d.app.fed.is_empty());
    // The ring: the hilited member's, grown, after the selection's.
    let drawn = d.app.world.as_drawn(d.app.world.runner.scene(Some(0)));
    let names = &d.app.world.names;
    let rings = hud::rings(&d.app.input, &drawn, names);
    d.app.input.hilite.index = -1;
    let plain = hud::rings(&d.app.input, &drawn, names);
    assert!(rings.len() > plain.len(), "no hilite ring");

    // Space and shift Space: two events told slot 0, newest last raised.
    let (x0, y0) = (own_pos(&d, own[0]), own_pos(&d, own[1]));
    let alert = |at: (i32, i32)| sim::observe::alerts::Alert {
        frame: 1,
        ping: -1,
        x: at.0,
        y: at.1,
        told: 1,
        tint: sim::observe::alerts::Tint::White,
        times: -1,
        radius: sim::observe::alerts::RADIUS,
    };
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.alerts.log.push(alert(x0));
    sim.alerts.log.push(alert(y0));
    let playing = d.app.playing;
    let at = |d: &Driver| (d.app.camera.loc_x as i32, d.app.camera.loc_y as i32);
    d.key(named(NamedKey::Space));
    assert_eq!(at(&d), y0, "Space: the newest event");
    d.key(named(NamedKey::Space));
    assert_eq!(at(&d), x0, "Space again: the next older");
    with(
        &mut d,
        input::Mods {
            shift: true,
            ..Default::default()
        },
        |d| d.key(named(NamedKey::Space)),
    );
    assert_eq!(at(&d), y0, "shift Space: the next newer");
    assert_eq!(d.app.playing, playing, "Space stopped the game");
    assert!(d.app.issued.is_empty() && d.app.fed.is_empty());

    // Ctrl alt F12: no scenario test, nothing.
    let camera = d.app.camera;
    with(
        &mut d,
        input::Mods {
            shift: false,
            ctrl: true,
            alt: true,
        },
        |d| d.key(named(NamedKey::F12)),
    );
    assert_eq!(d.app.camera, camera);
    assert!(!d.app.input.menu && !d.app.input.paused);
    assert!(d.app.issued.is_empty() && d.app.fed.is_empty());
}

/// A unit's place, a point inside the map the camera may sit on.
fn own_pos(d: &Driver, id: sim::observe::ObjId) -> (i32, i32) {
    let scene = d.app.world.runner.scene(Some(0));
    let u = scene.units.iter().find(|u| u.id == id).expect("the unit");
    (u.pos.x, u.pos.y)
}
