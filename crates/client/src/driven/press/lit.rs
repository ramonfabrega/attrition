//! Item 5741 (`docs/CLIENT_INPUT.md` §158.6): the options whose button is
//! lit orange while what they turn is on, and every option's hover card.
use super::*;
use frame::slots::Slot;

const AIRBASE: i32 = 0x1bf;
const BARRACKS: i32 = 0x1ab;
const SILO: i32 = 0x208;

/// `ORANGE`, over `WHITE`'s 255.
const ORANGE: [u32; 3] = [255, 160, 0];

impl Stage {
    /// Slot 0's `types` stood, each with the bit `option` shows as `bits`
    /// has it, and selected in that order.
    pub(super) fn turned(&mut self, option: i32, types: &[i32], bits: &[bool]) {
        let base = self.plain;
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let at = sim.buildings[base].pos;
        // The run's TRANSPORT was greyed throughout, the other two clear.
        let level = &mut sim.ai.transport[0];
        (level.civilian, level.military, level.scout) = (false, false, false);
        let mut ids = Vec::new();
        for (&ty, &on) in types.iter().zip(bits) {
            let o = if ty >= BUILD0 {
                let mut setup = sim.setup();
                let b = setup.init_build(0, (ty - BUILD0) as usize, at, false);
                setup.activate(b, false, true);
                sim.buildings[b].repeat_air = on;
                sim.buildings[b].index
            } else {
                let u = sim.init_unit(0, (ty - UNIT0) as usize, at);
                let unit = &mut sim.units[u];
                match option {
                    input::OPTION_AUTO_EXPLORE => unit.auto_explore = on,
                    input::OPTION_TRANSPORT => unit.auto_transport = on,
                    // Kept as its difference from a new Carrier's, set.
                    _ => unit.repeat_toggled = on != (ty == CARRIER),
                }
                unit.index
            };
            ids.push(ObjId { who: 0, o });
        }
        self.select(Sel::Empty);
        self.d.app.input.building = types[0] >= BUILD0;
        self.d.app.input.selection = ids;
    }

    /// The left window as the frame draws it for the selection.
    fn window(&self) -> crate::selection::Texels {
        let (world, input) = (&self.d.app.world, &self.d.app.input);
        let f = frame::console_frame(world, 0).expect("the console's frame");
        let building = frame::panels(world, input).building;
        let on = frame::lit_options(world, input);
        f.left_shown(
            building,
            None,
            &frame::laid_slots(world, input),
            &on,
            &Default::default(),
        )
    }

    /// `option`'s cell and the texels of `win` its picture covers whole.
    fn face(&self, win: &crate::selection::Texels, option: i32) -> Option<(Slot, Vec<[u8; 4]>)> {
        let (world, input) = (&self.d.app.world, &self.d.app.input);
        let f = frame::console_frame(world, 0).expect("the console's frame");
        let art = f.slot_art.as_ref().expect("the slots' art");
        let laid = frame::laid_slots(world, input);
        let cell = *laid.iter().find(|c| c.option == option)?;
        let at = (cell.grid.1 * art.cells.0 + cell.grid.0) as usize;
        let (x, y, ..) = f.spans(frame::panels(world, input).building)[at];
        let (page, (l, t, w, h)) = art.picture(&cell).expect("a picture");
        let whole = |u: usize, v: usize| page.rgba[((t + v) * page.width + l + u) * 4 + 3] == 255;
        let texels = (0..h).flat_map(|v| (0..w).map(move |u| (u, v)));
        let texels = texels.filter(|&(u, v)| whole(u, v));
        let at = |(u, v)| win.at(x as usize + u, y as usize + v);
        Some((cell, texels.map(at).collect()))
    }
}

/// Whether `got` is `white` under [`ORANGE`], each of two layers rounded.
fn orange(got: &[[u8; 4]], white: &[[u8; 4]]) -> bool {
    let of = |c: u8, k: u32| (u32::from(c) * k / 255) as i32;
    let near = |g: &[u8; 4], w: &[u8; 4]| {
        (0..3).all(|i| (i32::from(g[i]) - of(w[i], ORANGE[i])).abs() <= 2)
    };
    got.len() == white.len() && got.iter().zip(white).all(|(g, w)| near(g, w))
}

/// **An option that is on is lit orange**, REPEAT, EXPLORE and TRANSPORT:
/// every selection of `lit.tsv` and every pattern of its bits, by the
/// texels of the drawn window. The control is each selection with no bit
/// set, white in both.
#[test]
fn a_repeating_airbase_s_cell_is_orange() {
    let Some(mut s) = stage(true) else {
        return;
    };
    s.plant(AIRBASE);
    let (mut agree, mut all, mut lit, mut of) = (0, 0, 0, 0);
    let mut wrong = Vec::new();
    let lines = include_str!("lit.tsv").lines();
    for l in lines.filter(|l| !l.starts_with('#')) {
        let c = Vec::from_iter(l.split('\t'));
        let option: i32 = c[0].parse().expect("an option");
        let hex = |t: &str| i32::from_str_radix(&t[2..], 16).expect("a type");
        let types = Vec::from_iter(c[1].split(' ').map(hex));
        let n = types.len();
        let mut white = Vec::new();
        for (i, want) in c[2].chars().enumerate() {
            let bits = Vec::from_iter((0..n).rev().map(|k| i >> k & 1 == 1));
            s.turned(option, &types, &bits);
            let win = s.window();
            let (cell, got) = s.face(&win, option).expect("the cell laid");
            let grey = option == input::OPTION_TRANSPORT;
            assert_eq!(cell.disable != 0, grey, "{l}: greyed");
            if i == 0 {
                assert_eq!(want, '0', "{l}: the control");
                assert!(got.iter().any(|t| t[2] > 20), "{l}: a blue to lose");
                white = got.clone();
            }
            let ours = if got == white {
                '0'
            } else if orange(&got, &white) {
                '1'
            } else {
                '?'
            };
            all += 1;
            agree += usize::from(ours == want);
            of += usize::from(want == '1');
            lit += usize::from(want == '1' && ours == '1');
            if ours != want {
                wrong.push(format!("{l} {bits:?} {cell:?}: {ours}, not {want}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("LIT_CELLS {agree} of {all}, lit {lit} of {of}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((agree, lit), LIT_CELLS);
}

/// (the poses equal to the run's, those of them lit). As found every lit
/// one was white.
const LIT_CELLS: (usize, usize) = (164, 94);

/// **Every option a bar lays has a card**: each typeless cell of the units,
/// the buildings, somebody inside and none, and the rally pick, hovered.
/// As found five had none: 30, 31, 34, 43 and 52. A panel's button beside
/// the bar (the garrison's, 170) is no option of it, and is not asked.
/// The control is an option that had its title before.
#[test]
fn every_option_has_its_card() {
    let Some(mut s) = stage(true) else {
        return;
    };
    let mut cards = std::collections::BTreeMap::new();
    s.every_bar(&mut |s: &Stage| {
        for (option, tip) in s.option_cards() {
            cards.insert(option, tip.map(|t| t.title));
        }
    });
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("OPTION_CARDS {}: {cards:?}", cards.len());
    for o in [
        frame::slots::OPTION_SCRAMBLE,
        input::OPTION_BACK_TO_WORK,
        input::OPTION_EJECT_ALL,
        input::OPTION_ATTACK_GROUND,
        frame::slots::OPTION_REPEAT,
    ] {
        assert!(cards.contains_key(&o), "{o}: laid by no pose");
    }
    assert!(cards[&frame::slots::OPTION_REPEAT].is_some(), "the control");
    let none = Vec::from_iter(cards.iter().filter(|c| c.1.is_none()).map(|c| *c.0));
    assert_eq!(none, [], "the options with no card");
}

impl Stage {
    /// What a card says of the stage's selection, as the window has it.
    pub(super) fn of(&self) -> crate::cards::Of<'_> {
        let (world, input) = (&self.d.app.world, &self.d.app.input);
        crate::cards::Of {
            names: &world.names,
            sim: world.runner.sim(),
            player: input.player,
            verbosity: rondata::help::DEFAULT_VERBOSITY,
            sel: &input.selection,
        }
    }

    /// The card of `cell` under the stage's selection.
    pub(super) fn card(&self, cell: &hud::Cell) -> Option<crate::playfeel::Tooltip> {
        let scene = self.d.app.world.runner.scene(Some(0));
        let cells = std::slice::from_ref(cell);
        crate::playfeel::tooltip(Some(cell.rect.centre()), cells, &scene, &self.of())
    }

    /// Each typeless cell of the bar, and its card.
    pub(super) fn option_cards(&self) -> Vec<(i32, Option<crate::playfeel::Tooltip>)> {
        let laid = frame::laid_slots(&self.d.app.world, &self.d.app.input);
        let cells = self.cells();
        let own = cells.iter().filter(|c| c.slot.ty < 0);
        let own = own.filter(|c| laid.contains(&c.slot));
        own.map(|c| (c.slot.option, self.card(c))).collect()
    }

    /// `see` at each pose of the units, the buildings, somebody inside and
    /// none, and the rally pick: between them every option a bar lays.
    pub(super) fn every_bar(&mut self, see: &mut dyn FnMut(&Stage)) {
        for (ty, inside) in [
            (AIRBASE, Some(0x130)),
            (SILO, Some(0x139)),
            (BARRACKS, Some(SOLDIER)),
            (0x1b0, None),
            (0x1b4, None),
            (0x1b7, None),
        ] {
            self.plant(ty);
            let b = self.plain;
            if let Some(t) = inside {
                let sim = self.d.app.world.runner.sim_mut_for_a_test();
                let at = sim.buildings[b].pos;
                let u = sim.init_unit(0, (t - UNIT0) as usize, at);
                sim.units[u].on_map = false;
                sim.units[u].inside = Some(b);
                sim.buildings[b].garrison = vec![u];
            }
            see(self);
            self.d.app.input.picking = Some(input::OPTION_GATHER);
            see(self);
            self.d.app.input.picking = None;
        }
        // A city, with a Citizen inside and with none.
        self.select(Sel::City);
        see(self);
        let capital = self.capital;
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let at = sim.buildings[capital].pos;
        let u = sim.init_unit(0, (CITIZEN - UNIT0) as usize, at);
        sim.units[u].on_map = false;
        sim.units[u].inside = Some(capital);
        sim.buildings[capital].garrison = vec![u];
        see(self);
        for (ty, inside, passenger) in [
            (CITIZEN, false, None),
            (SOLDIER, false, None),
            (CARRIER, false, Some(0x135)),
            (0x142, false, Some(CITIZEN)),
            (0x14a, false, None),
            (0x130, false, None),
            (0x130, true, None),
        ] {
            self.pose(ty, inside, passenger);
            see(self);
        }
        self.pose(CITIZEN, false, None);
        self.d.app.input.page = Some(input::OPTION_BUILD);
        see(self);
    }
}
