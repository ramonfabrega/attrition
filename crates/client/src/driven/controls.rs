//! Compare the window with decisions run in the installed image. See
//! docs/CLIENT_FIDELITY.md for the exact inputs and what the slices omit.
use super::*;
use input::Event;

#[test]
fn client_controls_against_the_installed_image() {
    let Some(root) = install() else { return };
    let exe = root.join("riseofnations.exe");
    if !exe.exists() && std::env::var_os("RON_FIXTURE_AUDIT_DIR").is_none() {
        println!("skipping: no executable at {}", exe.display());
        return;
    }
    let tools = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools");
    let output = std::process::Command::new("uv")
        .args(["run", "--locked", "--project"])
        .arg(tools.join("emu"))
        .arg("python")
        .arg(tools.join("recomp/client_controls.py"))
        .arg(exe)
        .output()
        .expect("run the client control comparison");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut d = Driver::game().unwrap();
    let mut drag = [0; 2];
    let mut pan = 0;
    let mut seen = std::collections::HashSet::new();
    let mut first_drag = None;
    let mut first_pan = None;
    for line in std::str::from_utf8(&output.stdout).unwrap().lines() {
        let mut words = line.split_whitespace();
        match words.next().unwrap() {
            "drag" => {
                let [button, tick, dx, dy, out, back]: [i32; 6] = words
                    .map(|w| w.parse().unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();
                assert!(matches!(button, 1 | 2) && matches!(out, 0 | 1) && matches!(back, 0 | 1));
                assert!(seen.insert((button, tick, dx, dy)));
                let b = if button == 1 {
                    MouseButton::Left
                } else {
                    MouseButton::Right
                };
                for (returning, click) in [(false, out), (true, back)] {
                    // A right press over an empty selection starts no
                    // stroke (item 5448, §87.3): the right's take one unit.
                    d.app.input.selection.clear();
                    if b == MouseButton::Right {
                        d.app.input.selection = vec![own_unit(&d)];
                    }
                    d.app.bare.as_mut().unwrap().ms = 0;
                    d.move_to(500, 500);
                    // Each row is a single press (item 5733).
                    d.app.double_click.reset();
                    d.press(b);
                    d.app.bare.as_mut().unwrap().ms = tick as u64 * 66;
                    d.move_to(500 + dx, 500 + dy);
                    if returning {
                        d.move_to(500, 500);
                    }
                    d.app.fed.clear();
                    d.release(b);
                    let got = match (b, d.app.fed.as_slice()) {
                        (MouseButton::Left, [Event::Press { .. } | Event::Click { .. }])
                        | (MouseButton::Right, [Event::RightPress { .. }]) => true,
                        (MouseButton::Left, [Event::Drag { .. }])
                        | (MouseButton::Right, [Event::RightDrag { .. }]) => false,
                        _ => panic!("unexpected release for {line}: {:?}", d.app.fed),
                    };
                    if got == (click == 1) {
                        drag[button as usize - 1] += 1;
                    } else {
                        first_drag.get_or_insert((line, returning, got));
                    }
                }
            }
            "pan" => {
                let mask: u8 = words.next().unwrap().parse().unwrap();
                let x = words.next().unwrap().parse().unwrap();
                let y = words.next().unwrap().parse().unwrap();
                assert!(mask < 16 && seen.insert((0, i32::from(mask), x, y)));
                let want: [f32; 2] = words
                    .map(|w| w.parse().unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();
                let mut cam = pinned_camera();
                cam.loc_x = 10000.;
                cam.loc_y = 10000.;
                let mut feel = playfeel::CameraFeel::default();
                feel.cursor_inside = true;
                feel.arrows = playfeel::HeldArrows {
                    left: mask & 1 != 0,
                    right: mask & 2 != 0,
                    up: mask & 4 != 0,
                    down: mask & 8 != 0,
                };
                for t in [0, 200] {
                    feel.advance(
                        &mut cam,
                        t,
                        (x, y),
                        (1920, 1080),
                        true,
                        Some((24576, 24576)),
                    );
                }
                // The oracle's axial step is 100, ours' the whole one's
                // 9 × 63.9936 × 1.25 (§77.11), so ours' displacement is taken to its scale.
                let got = [cam.loc_x, cam.loc_y].map(|at| 10000. + (at - 10000.) * 100. / 719.928);
                if got.iter().zip(want).all(|(a, b)| (a - b).abs() <= 0.002) {
                    pan += 1;
                } else {
                    first_pan.get_or_insert((line, got));
                }
            }
            _ => panic!("unexpected comparison row {line}"),
        }
    }
    println!("left and right classifications {drag:?}, continuous scroll vectors {pan}");
    assert_eq!(
        (drag, pan),
        ([108, 108], 480),
        "first differences {first_drag:?} {first_pan:?}"
    );
}

/// Waiting without moving never tests the distance again. With a build
/// armed, even a one-pixel move still carries both points to picked_spot.
#[test]
fn waiting_does_not_box_and_a_moved_build_keeps_both_points() {
    let Some(mut d) = Driver::game() else { return };
    d.move_to(500, 500);
    d.press(MouseButton::Left);
    d.move_to(530, 500);
    d.app.bare.as_mut().unwrap().ms = 396;
    d.release(MouseButton::Left);
    assert_eq!(
        d.app.fed.last(),
        Some(&Event::Click {
            x: 530,
            y: 500,
            px: 515,
            py: 500
        })
    );
    // A site over nobody goes at the move (item 5666, §153).
    d.app.input.selection = vec![own_unit(&d)];
    d.app.input.placing = Some(424);
    d.press(MouseButton::Left);
    d.move_to(531, 500);
    d.release(MouseButton::Left);
    assert_eq!(
        d.app.fed.last(),
        Some(&Event::Drag {
            x0: 530,
            y0: 500,
            x1: 531,
            y1: 500
        })
    );
}

/// **F04 through the window** (item 5420, `docs/CLIENT_INPUT.md` §83.3): a
/// `--prefs` file's thresholds reach the window's strokes. A 30-pixel left
/// move at once is a click under the fallbacks (64 through the timing) and
/// a box under `ClickDragHighSensitive=10`; a 5-pixel right move is a
/// right click under the fallbacks (6) and a right drag under
/// `ClickDragRightSensitive=2`.
#[test]
fn a_profile_s_thresholds_reach_the_window_s_strokes() {
    let dir = std::env::temp_dir().join(format!("attrition-prefs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let prefs = dir.join("rise2.ini");
    std::fs::write(
        &prefs,
        "[RISE OF NATIONS]\r\nClickDragHighSensitive=10\r\nClickDragRightSensitive=2\r\n",
    )
    .unwrap();
    let path = prefs.to_str().unwrap();
    let release = |extra: &[&str], b: MouseButton, dx: i32| {
        let mut d = Driver::page_with(extra)?;
        d.start();
        // A right stroke over an empty selection is none (item 5448).
        d.app.input.selection = vec![own_unit(&d)];
        d.app.bare.as_mut().unwrap().ms = 0;
        d.move_to(500, 500);
        d.press(b);
        d.move_to(500 + dx, 500);
        d.app.fed.clear();
        d.release(b);
        Some(d.app.fed.clone())
    };
    let Some(fallback) = release(&[], MouseButton::Left, 30) else {
        return;
    };
    assert!(
        matches!(fallback[..], [Event::Click { .. }]),
        "{fallback:?}"
    );
    let loaded = release(&["--prefs", path], MouseButton::Left, 30).unwrap();
    assert!(matches!(loaded[..], [Event::Drag { .. }]), "{loaded:?}");
    let fallback = release(&[], MouseButton::Right, 5).unwrap();
    assert!(
        matches!(fallback[..], [Event::RightPress { .. }]),
        "{fallback:?}"
    );
    let loaded = release(&["--prefs", path], MouseButton::Right, 5).unwrap();
    assert!(
        matches!(loaded[..], [Event::RightDrag { .. }]),
        "{loaded:?}"
    );
    std::fs::remove_dir_all(&dir).ok();
}
