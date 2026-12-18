# Client fidelity, first direct batch, 2026-12-17

Codex, one session on `codex/client-fidelity` off `f6bbf114a`. Separate from
the commander's numbered queue. The first review boundary covers the inventory,
single-button gesture classification and continuous scroll composition. No capture,
new install, profile write, original data in git or change to the simulation.
[Specification and inventory](../CLIENT_FIDELITY.md).

## Baseline and outcome

The old four tests (right threshold, held arrows, edges and menu release) all passed.
The old P12 assertion demanded equal total distance on a diagonal and on an axis.
P13 demanded zero motion at the old edge margin. Those were client choices.
The new assertions retain the same timing, stall, focus and bounds checks but ask
for a full step per direction and check both sides of the measured edge.

| Comparison | Base with new test | Mouse change alone | Both changes |
|---|---:|---:|---:|
| Left releases dispatched as click or box | 54/108 | 108/108 | 108/108 |
| Right releases dispatched as click or drag | 60/108 | 108/108 | 108/108 |
| Continuous scroll positions | 30/480 | 30/480 | 480/480 |

Both intermediate comparisons exited 101. First red at tick 0, left 6 px on X,
click flag 1 on the original, window dispatched a drag. For the right button a
7 px excursion and return yielded a press on the client, with the original's click
flag already 0. First scroll red at (0,2) without keys, client (9900.295,10007.67)
against (9858.578125,10000). Changing only gesture handling removed every mouse
mismatch while leaving the camera red. The combined comparison exited 0.
The inventory over these 36 questions moves from 1 verified and 12 divergent to
4 verified and 9 divergent. Provisional 4, unverified 13 and missing 6 unchanged.
Only F01–03 moved. Existing Play 23/28 and Parity 247/248 pins unchanged.

The hand-minted moves still match 222/222, including 70 facing moves after
replacing their test's four-pixel shortcut with the right-button predicate.
Placements match 31/31. A driver check separately waits without moving, then
places with a one-pixel movement. The release and press survive in that order.
The existing recordings carry no raw mouse traces. No new claim about actual
historical gestures or simulation coverage follows.

## Reproduce

From this checkout with the established host paths, the first command after the
export checks the four independent packet settings and prints the original's
rows. The Rust test reruns the image decisions without requiring those packets.

```sh
export RON_INSTALL="$HOME/code/fun/attrition/game"
uv run --locked --project tools/emu python tools/recomp/client_controls.py \
  "$RON_INSTALL/riseofnations.exe" ~/ron-golden/run{1236,1600,1652,1653}/map-*/frame-snapshot.bin
zsh tools/check.sh test --release -p client --bins -- driven::controls \
  minted_hand_moves_equal minted_placements_by_hand minted_dragged_placements \
  marquee a_held_arrow_pans the_pointer_at_each_edge held_arrows_and_edge \
  a_right_press_drags a_menu_press_leaves_nothing --nocapture
```

The initial exploratory output at `/private/tmp/attrition-7c72-controls.tsv`
uses zero prior scroll, before setting last_scroll for F03. To repeat that
experiment, change only the test setup in `pans` from `word(uc, CAMERA + 0x2e8, 1)`
to `word(uc, CAMERA + 0x2e8, 0)` in a scratch copy beside the probe. The (0,1077)
counterexample in §3 belongs to F12 and stays open. Shared log and packet
directories were read only. The first focused release run after both corrections
passed ten checks. Client clippy with warnings denied and both driver checks
then passed. The play inventory, malformed-row controls and executable timings
checks passed, as did `zsh tools/guard.sh --built` (exit 0, 3042 debug simulation
tests plus the guards). Full required-fixture validation pending at this checkpoint.

## Branch validation

Both runs used the same command on a clean committed tree, with separate logs
under `~/Library/Caches/attrition/gates/`.

```sh
python3 tools/release_gate.py "$HOME/code/fun/attrition/game" --test-threads 4 --require-fixtures
```

- `ed106c2de`, `gate-7c72-client-fidelity.log`, exit 1. Clippy rejected the
  inventory test's manual counter. The gate stopped at step 3 before release.
- `29cc682bb`, `gate-7c72-client-fidelity-b.log`, exit 0. The only change
  was to zip the rows with a one-based sequence. All nine steps ran, including
  the 3042 debug simulation tests, 95 merge checks and full release suite.
  The client binary had 406 passing tests and one ignored. Both the inventory
  and the installed-image comparison ran. The audit counted 274426 fixture
  requests and zero missing fixtures.

The clock first exited 101 under load (p99 of 32.702 and 43.645 ms in the two
sessions). The gate's automatic isolated retry passed the same 22 ms ceiling.
No floors or ceilings changed. This verdict covers the direct branch. Review
and the integration owner's gate are still owed.

## For the next steer

- Review the isolated instruction boundaries, synthetic state and profile inputs.
  The window's motion path and the pre-HUD classification are in scope. Only
  the camera direction dispatch is compared at fixed scale and 45 degrees.
- Blind review remains owed for F07, F20, F21 and F36, the interpretation of
  the settings loader, the left/right release paths beyond the probes and
  the original-side readings behind divergences. No self-ratification.
- Proposed governing language for TRACKS. Preserve all observable behaviour,
  including bugs, through the fidelity milestone. Record deviations as defects
  or explicit limitations. Defer deliberate fixes and replacements until after
  that milestone. Keep the separate tests for orders and the events preceding them.
- Next measure F12 from rest across the lower panel and F11 over zoom levels.
  Keep P21, P22, P26 and the audio work with their existing owners. Reconcile
  the small window event changes with any concurrent main.rs work before integration.
