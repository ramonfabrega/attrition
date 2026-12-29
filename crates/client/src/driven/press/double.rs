//! Item 5733 (`docs/CLIENT_INPUT.md` §66.4): a double click acts at its
//! second press, and its release inside half the double's time is dropped.
//! Each row is what the console's four handlers did on run1164's packet and
//! run2393's (the table's own header), played through the window.
use super::*;
use input::OPTION_MOVE_TO as GO;

const ROWS: &str = include_str!("double_run1164_run2393.tsv");

/// The rows of a double whose release leaves another state than the
/// original's, and those whose second press does, of 42; and of the ten
/// controls. As found `[22, 18, 0]`.
const PARTS: [usize; 3] = [0, 0, 0];

/// What the rows are played on: a unit with another of its type on the
/// screen, bare ground a Move orders on, and where a drag is let go.
struct Ground {
    d: Driver,
    unit: ObjId,
    other: ObjId,
    at: (i32, i32),
    bare: (i32, i32),
    far: (i32, i32),
    ms: u64,
    /// The dropped releases that left the feedback line standing.
    lines: usize,
}

fn sorted(mut g: Vec<ObjId>) -> Vec<ObjId> {
    g.sort_by_key(|m| (m.who, m.o));
    g
}

fn ground() -> Option<Ground> {
    let mut d = Driver::game()?;
    let on = pairable(&d);
    let (unit, at) = *on.first().expect("two units of one type");
    let ty = |d: &Driver, id: ObjId| {
        let scene = d.app.world.runner.scene(Some(0));
        scene.units.iter().find(|u| u.id == id).expect("it").ty
    };
    let other = on.iter().map(|&(id, _)| id);
    let other = other
        .into_iter()
        .find(|&id| id != unit && ty(&d, id) == ty(&d, unit))
        .expect("another of its type");
    let orders = |d: &mut Driver, (x, y): (i32, i32)| {
        d.app.input.take(vec![unit], false);
        d.app.input.picking = Some(GO);
        let before = d.app.minted.len();
        d.app.double_click.reset();
        d.click(MouseButton::Left, x, y);
        d.app.input.picking = None;
        d.app.minted.len() > before
    };
    let bare = bare_ground_where(&mut d, |d, px| orders(d, px));
    let mut g = Ground {
        d,
        unit,
        other,
        at,
        bare,
        far: at,
        ms: 1_000_000,
        lines: 0,
    };
    // Let go where the box from the unit takes one of another type, the box
    // from the bare ground some, and a Move orders.
    let of_type = g.of_type();
    let mut fars = (100..1000).step_by(60).flat_map(|y| {
        let xs = (100..1900).step_by(100);
        xs.map(move |x| (x, y))
    });
    let far = fars.find(|&far| {
        let apart = [at, bare].iter().all(|p| (p.0 - far.0).abs() > 80);
        apart && {
            let mut boxes = [at, bare].into_iter().map(|px| {
                let (.., up) = g.stroke((px, far, 100), (false, false, false), vec![unit]);
                up.0
            });
            let (on, off) = (boxes.next().expect("two"), boxes.next().expect("two"));
            on.iter().any(|m| !of_type.contains(m))
                && !(off.is_empty() || off == [unit] || off == [other] || off == of_type)
                && orders(&mut g.d, far)
        }
    });
    g.far = far.expect("a box over another type");
    Some(g)
}

/// A state of the window: the group, the packages sent, and whether the
/// pick stands.
type State = (Vec<ObjId>, usize, bool);

impl Ground {
    fn clock(&mut self, ms: u64) {
        self.ms += ms;
        self.d.app.bare.as_mut().expect("bare").ms = self.ms;
    }

    /// The left button down at `px`, twice for a double, then up at `to`
    /// after `ms`: the state after the last press and after the release.
    fn stroke(
        &mut self,
        (px, to, ms): ((i32, i32), (i32, i32), u64),
        (double, shift, armed): (bool, bool, bool),
        held: Vec<ObjId>,
    ) -> (State, State) {
        use winit::keyboard::ModifiersState;
        let left = MouseButton::Left;
        self.clock(5_000);
        self.d.app.deliver(crate::Delivered::Modifiers(if shift {
            ModifiersState::SHIFT
        } else {
            ModifiersState::empty()
        }));
        self.d.move_to(px.0, px.1);
        if double {
            // The first press, whose own work the poses below write over.
            self.d.press(left);
            self.d.release(left);
            self.clock(100);
        }
        let a = &mut self.d.app;
        a.input.take(held, false);
        a.input.picking = armed.then_some(GO);
        a.input.feedback.text = "a refusal".into();
        let before = a.minted.len();
        let state = |a: &App| {
            let sent = a.minted.len() - before;
            (sorted(a.input.selection.clone()), sent, a.input.armed())
        };
        self.d.press(left);
        let down = state(&self.d.app);
        self.clock(ms);
        self.d.move_to(to.0, to.1);
        self.d.release(left);
        let a = &mut self.d.app;
        let up = state(a);
        if double && ms < 250 && !a.input.feedback.text.is_empty() {
            self.lines += 1;
        }
        assert_eq!((a.dragging, a.left_down), (0, None), "a stroke stands");
        a.input.picking = None;
        (down, up)
    }

    /// Every unit of `unit`'s type on the screen, by the scene.
    fn of_type(&self) -> Vec<ObjId> {
        let scene = self.d.app.world.runner.scene(Some(0));
        let ty = |id| scene.units.iter().find(|u| u.id == id).map(|u| u.ty);
        let on = pairable(&self.d);
        let like = on.iter().map(|&(id, _)| id);
        sorted(like.filter(|&id| ty(id) == ty(self.unit)).collect())
    }
}

/// **A double acts at its second press, and a release sooner than half its
/// time does nothing** (`Console::on_left_double_click@007cd1d0`, `on_left_up
/// @007cde90` :126 to :136; item 5733): the press takes the type; let go at
/// 100 or 249 ms, still or as a drag, nothing more, and an armed Move sends
/// nothing and stands. From 250 ms the release does a single press's work.
#[test]
fn a_double_s_release_inside_half_its_time_is_dropped() {
    let Some(mut g) = ground() else {
        return;
    };
    let ty = g.of_type();
    let boxes = [g.at, g.bare].map(|px| {
        let (.., up) = g.stroke((px, g.far, 100), (false, false, false), vec![g.unit]);
        up.0
    });
    println!("type {ty:?} boxes {boxes:?}");
    let (mut parts, mut rows) = ([0; 3], [0; 2]);
    let mut parted = Vec::new();
    for l in ROWS.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        let (on, shift, armed, double) =
            (f[1] == "unit", f[2] == "s", f[3] == "1", f[5] == "double");
        let px = if on { g.at } else { g.bare };
        let to = match f[4] {
            "still" => px,
            "pixel" => (px.0 + 1, px.1),
            _ => g.far,
        };
        // Held on run1164 the unit pressed on itself, on run2393 another.
        let held = vec![if f[0] == "run1164" { g.unit } else { g.other }];
        let boxed = &boxes[usize::from(!on)];
        assert!(*boxed != ty && !boxed.is_empty() && *boxed != held, "{l}");
        let word = |w: &str| match w {
            "held" => held.clone(),
            "type" => ty.clone(),
            "box" => boxed.clone(),
            "both" => {
                let mut both = ty.clone();
                both.extend(boxed.iter().filter(|m| !ty.contains(m)));
                sorted(both)
            }
            "squad" => vec![g.unit],
            "none" => vec![],
            w => panic!("no group {w}"),
        };
        let theirs = (
            (word(f[7]), 0, armed),
            (word(f[8]), usize::from(f[9] != "-"), f[10] == "1"),
        );
        let ms = f[6].parse().expect("a time");
        let ours = g.stroke((px, to, ms), (double, shift, armed), held);
        rows[usize::from(!double)] += 1;
        let off = [ours.1 != theirs.1, ours.0 != theirs.0];
        if double {
            parts[0] += usize::from(off[0]);
            parts[1] += usize::from(off[1]);
        } else {
            parts[2] += usize::from(off[0] || off[1]);
        }
        if off[0] || off[1] {
            parted.push(format!("{l}: ours {ours:?}"));
        }
    }
    println!("DOUBLE RELEASE {parts:?} of {rows:?}");
    assert_eq!(rows, [42, 10]);
    assert_eq!(parts, PARTS, "{parted:#?}");
    assert_eq!(g.lines, 0, "a dropped release clears the feedback line");
}
