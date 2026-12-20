# Client fidelity

## 1. What counts

Ramon's direction, 2026-12-17. Reproduce observable behaviour first, including bugs.
Keep differences open until demonstrated against the original. Improvements belong
after that baseline. Other projects can suggest a counterexample. Their patched
behaviour cannot supply the expected result.

This is the first inventory, taken at `f6bbf114a` plus the changes in §3 and
re-taken at its merge by the pass of 2026-12-17, fifth (`docs/DECISIONS.md` entry
195 §2): the cursor's reach and oil (F22), diplomacy (F30) and a fight's
audibility (F33) had been built on the integration tree while the branch stood,
F19 and F21 carried older counts, and F37 is the pass's. It covers all 28
[play checks](PLAY.md) on that tip and separates several decisions those checks
cannot see. Each row asks one bounded question. This count has no denominator for
undiscovered behaviours. It cannot certify a whole client or change `Play:` or
`Parity:`. The rendering and simulation suites retain their own scopes.

- **Verified** requires a direct comparison against the original's observed data
  or behaviour for the stated domain. A table check covers only that table.
- **Provisional** rests on a reading and needs independent review. All claims
  about original behaviour below without an executable or data comparison are
  reading-only, including explanations of divergences.
- **Divergent** has a known counterexample or a documented implementation difference.
- **Unverified** lacks an adequate comparison. A client-only test can still pass.
- **Missing** has no corresponding client path for the named action.
- **A row's state is its weakest claim inside its question** (the pass of 2026-12-19, `docs/DECISIONS.md`
  entry 200 §5). A part the cell itself calls a reading holds the row at Provisional however much of the
  rest was measured, and a known counterexample inside the question holds it at Divergent. A row narrows
  its question only by giving the part cut out a row of its own.

## 2. Inventory

| ID | Observable or question | State | Evidence or next comparison |
|---|---|---|---|
| F01 | Left map click versus box, default thresholds | Verified | §3, 108 releases |
| F02 | Right map click versus drag, default threshold | Verified | §3, 108 releases |
| F03 | Continuous key and edge scroll composition | Verified | §3, 480 final positions at fixed speed |
| F04 | Loading custom mouse thresholds | Verified | CLIENT_INPUT §83, §87 (items 5420, 5422, 5430). The four are `rise2.ini`'s `ClickDrag*` keys, which `System::init@00599700` loads once, not a player profile's fields. `tools/recomp/click_drag.py` ran on run1164's packet: `Console::on_mouse_move`'s decision with each field varied alone over five values (12,012 rows), and under both buttons (`dragging` 3, 156 rows: the right threshold, whatever the tick and the left ones). `input::ClickDrag` answers every row, and `--prefs` loads it into the window's strokes; red with the profile ignored (1,233 rows) and with the left stroke under both buttons as before (82). `dragging` 3's strokes are F09's. Two launches loaded a `rise2.ini` whose forms the host's lexing and `_wtoi` could part on, and each packet's console was read: run2817 (white space, a sign, both quotes, hex, an empty value, a key in lower case: −12, 30, 0, 9) and run2820 (`99999999999`, a key twice, an inline `;`, a key with no `=` ahead of the same key with one: 2147483647, 11, 40, 6). Ours gives each console and each string the host wrote back, two tests, each red first (the quotes; the key with no `=`, 9 against 6). The domain is the oracle host (Wine) and the forms written; the rest of the host's half is F39. The 31-string sweep's decimal rows are a stub's and are not cited for the host |
| F05 | Which object a click picks | Divergent | CLIENT_INPUT §60, §62. Units and buildings are scored by the original's bounding spheres and boxes in one world-unit comparison, an unfinished building by its construction box. This is built from a reading and held by three tests. Against the original's `left_click` run on run1164's packet (CLIENT_INPUT §91), ours agrees on 4,919 of 5,043 pixels. It parts on the owner condition, the reveal and the walk's order. Another slot's seen objects are candidates (§69). Goods, herds and items are not, and objects that declare no volume keep `input::PICK_RADIUS`. Build the owner condition and the reveal, and re-run §91's maps. Resources need a packet holding a good's volume (§91.2) |
| F06 | Which units a box includes | Divergent | CLIENT_INPUT §7, §64. Units and buildings are taken by their volumes' projected centres within 30 px, as the original's folded `around_bounding_volume` tests them. This is built from a reading and held by two tests that the anchor box fails. Another slot's seen units are taken when the box holds none of the player's own, the slots walked from the player's own (§69). Objects that declare no volume keep the anchor. Compare a drag over a tall unit and over an enemy's units on the unmodified game |
| F07 | One-pixel placement with a building armed | Provisional | CLIENT_INPUT §§30.3, 38.2. Order bytes agree, original gestures absent from recordings |
| F08 | Repeated Shift placement and right cancellation | Unverified | Check suppression time and target preference separately on the unmodified game |
| F09 | Left click during a right drag cycles formation | Divergent | CLIENT_INPUT §82 (item 5418). `Console::down@007cd8f0`'s arm under `is_dragging_formation@007c62c0` was run on run1164's packet (`tools/recomp/drag_form.py`, 15 rows), chained into `on_right_up` and `on_left_up`: each press cycles `drag_form` `(f + 1) % 5`, the width is kept, the release's `move_to` mints it (the click's too, before the slop with the pointer at −1), a press that does not cycle (`prefs & 0x400`, or before the slop over a cursor ≠ −1) leaves `dragging` 3 and the release issues nothing, and a cycling press's left release selects nothing. Ours answers the 13 release rows through the layer and the window (`a_left_press_in_a_right_drag_cycles_the_formation_as_the_original`, `driven::drag_form`), each seen red. Readings: `can_activate` and the group's count (ours: a non-empty unit selection), the left press reaches the console only past the menu, the end window and the diplomacy panel, where `mouse_capture` is the original's route; and under `dragging` 3 (§87.3, item 5430) a left stroke's threshold is run (F04), but its distance from the right press's pixel and its box from the right press are one reading each. **Divergent** (entry 202 §4): `Console::down` :65-:68 starts no drag on a right press over an empty selection; ours measures the next left stroke from it (ledger A-13) |
| F10 | Aircraft and trader right drags | Divergent | CLIENT_INPUT §72, §74. The original's bytes were measured on a packet (`tools/recomp/right_drag.py`), and ours now issues each: a plane's drag is `patrol`; a trader's press on an enemy building or a unit falls through to the facing move; on its own city it is `trade` (`Sim::verify_trade`); on its own Market nothing. Held by two tests, seen red. The second end's arms rest on a reading. The minimap's plane patrol is run on a packet and built (§77.7, 18 rows). The minimap's trader arm is run on the packet and built (§77.10, items 5407, 5410): ours' walk of run1164's game agrees on 40 of 40, red at 8 with the arm off. The window carries both points (item 5413; the capture and the bounds test are a reading), held by `driven::map_right`. `has_plane` counts a plane off the map, as the count asks every open member: §77.7's 18 rows on ours' walk agree, 6 before (the Bomber `1/45` has landed). Item 5429 (§86): which building the trader's press finds is the original's search, `Input::trade_pick`: the left click's volume score (§62) over the seen cities (`is_trade`, flag `0x800`) a non-enemy slot holds, the release's not the press's. The comparison runs `find_first_target` and `find_second_target` themselves on run1164's packet at its own camera (`right_drag.py --search`, 939 pixels in three maps): ours agrees on 939, item 5373's anchor search on 881, and the search with the city flag dropped on 933 (`a_trader_s_search_against_the_original_s_volumes`). Readings: the anchor fallback for a building with no volume (ours, §62.3), the daemon's first-met tie, and the second end's arms past the search (`verify_trade`'s two-end rules, §74.4). No packet runs a two-ended trade: the packet's camera shows one city of one slot (reader D's D7, parked 5429b). The ack sounds and the pings are F32's and F26's. **Divergent** (entry 202 §4): the daemon passes an object on the reveal or the observer's flags (:78-:86), `trade_pick` on `seen` alone; §86.4's two are ours (ledger A-13) |
| F11 | Absolute pan rate and stall response | Divergent | `CameraFeel::advance` scales by view distance, caps at 100 ms. Compare the original's zoom speeds and clock before §3's entry |
| F12 | Side scrolling starts over the lower panel | Divergent | §3, initial suppression when coming from rest. Client has no matching delay. Also inside this row (item 5445, reader D's D2): ours holds every edge off while the left button, the minimap or a middle drag is held (`main.rs`, `allow_edge`); `Camera::check_scroll@008440f0` reads none of the three, and passes the left and right edges at once under the console's `dragging`. A reading; parked 5384c |
| F13 | Wheel zoom steps and focus (P11) | Unverified | `zoom_lines` uses 1.12 and limits 3200–28000. Measure look point, tilt and distance per notch |
| F14 | Middle-button pan | Unverified | `middle_moved` scales by screen height. Try the same stroke at two zooms |
| F15 | Modifier and modal gates on scrolling (P5, P12, P13) | Provisional | CLIENT_INPUT §77. `Camera::check_scroll` was run on a packet over ctrl, alt, shift, the modal count, the key capture and 16 key sets (`tools/recomp/scroll_gate.py`, 816 rows), and `playfeel::KeyScroll` answers each row as it does: a key pans on an arrow or keypad 4, 6, 8, 2 with no modal window, no foreign capture and ctrl and alt up; an edge under any of them. The domain is the check's own fields on one packet; its 48 edge rows hold a constant of ours (`KeyScroll::edges`), and the window's edge is held by the driven states below. Which of ours' windows is a capture is a reading, and so is which is modal: every caller of `Window::set_modal` in the export is listed against ours' windows (§77.9), and the line, the diplomacy screen, **the game menu** (`MainMenuBase::exec` ends `set_modal(3)`; Divergent until item 5408) and **the two popups** (ctrl Q's question, `Popup` 4, and the rename box, `Popup` 6: `BasePop::exec` passes `set_modal` 2 for both, read off the listing, §85; Divergent until item 5428) are each held by driven states: 48 of them, none and the five windows under ctrl, alt and shift, through the present's own edge path. Red first: a held arrow panned under the menu, and under the question (2 of 40 states). The end window's hold is cut out to F38. **Provisional** (item 5428; Divergent by the pass of 2026-12-20, entry 201 §5, on ctrl Q's question, which ours opened and the gate did not count): the modal list, each popup's flag, and the edge under a modal count are readings, and no packet holds any of ours' windows open. Ours' keypad digits under the two popups are not driven (the arrow is); the end window's hold is F38's. |
| F16 | Double-click recognition (P2, P10) | Verified | CLIENT_INPUT §66. The original recognises none itself: its window class asks the host (`CS_DBLCLKS`), and its double acts on what the second press picks. `DoubleClick` keeps the host's rule, press to press, and agrees with Wine 11.0's own decision block, run under unicorn with the oracle prefix's 500 ms and 4 × 4 px, on 1,173 swept rows. The domain is the oracle host. Windows' own block is not swept, and what a double selects is P2's |
| F17 | Held inputs across menu and new game (P3–5) | Unverified | `driven` tests cleanup locally. Record press, menu, release and resume |
| F18 | Marquee paint (P14) | Unverified | The latch is shared with F01. Compare pixels and lifetime on return to origin |
| F19 | Original key assignment coverage (P6, P19, P21) | Missing | CLIENT_INPUT §47.5, 76 of 403 pressable entries answered at the merge. Keep the key lane's denominator |
| F20 | Selection and camera after building cycles (P19) | Provisional | CLIENT_INPUT §§43, 45, 47. Compare tied weights, repeated presses and absence of a city |
| F21 | Tree, mountain and enemy cursor decisions (P22) | Provisional | `cursor.rs` tests 7, 14 and 8 cases against branch constants. Exercise the dispatch itself |
| F22 | Enemy reach and oil cursor branches (P22) | Provisional | CLIENT_INPUT §§42, 44, 48, built at items 5310 and 5312 from readings; oil is among F21's 14 cases and reach its 8. A member in forest and an enemy building are not among the reach cases (parked 5312a). Show the cursor over a reachable and an unreachable enemy and over oil on the unmodified game |
| F23 | Minimap click and drag coordinates | Unverified | `minimap.rs` assumes the window rectangle. Compare all corners and a press released outside |
| F24 | Hover names, prices and text layout (P1, P23) | Unverified | The help key table covers 1813 entries. Compare visible text and costs under discounts |
| F25 | Rally line following a moving unit (P8) | Unverified | Compare endpoints after motion, disappearance and reselection |
| F26 | Confirmation pulse (P15) | Unverified | `PING_DURATION_MS` is 450. Check presence, colour and duration by order |
| F27 | Figure and overlay motion between ticks (P9, P16) | Unverified | `MAX_INTERP_STEP` is 1536. Record consecutive presents, including a reused slot |
| F28 | Victory and defeat banner (P17) | Unverified | Compare onset and dismissal, including spectator and pause |
| F29 | Lobby presentation and interaction (P6, P18) | Divergent | `lobby.rs` describes a custom page. Equivalent start data cannot establish menu parity |
| F30 | Diplomacy controls (P26) | Provisional | CLIENT_INPUT §§50–56. F9's screen mints the two screens' nine orders from a reading of their handlers; the original played two of them, a treaty and a tribute (run2523), and both seats' records equal ours. Play the other seven, a computer's answer among them (§56.4), and compare the screen itself |
| F31 | Native save and restore (P25) | Missing | CLIENT_INPUT §46. Replaying the client's recorded orders does not read a retail save |
| F32 | Order, age and music playback (P7, P20, P24) | Unverified | Compare actual voice, throttling, overlap, music order and exit. File resolution alone is insufficient |
| F33 | Audibility by visibility and distance (P27) | Provisional | PLAY §2, FORMATS (the sound tables). Both gates are built from readings, the window's numbers from two that were not blind; no capture holds the original's sounds. Compare unseen and distant fights. Volume and pan stay F32's |
| F34 | Voice selected for a mixed group (P28) | Provisional | CLIENT_INPUT §59, §89 (items 5342, 5438). `GroupData::play_sound@0070d060` was run on run1164's packet (`tools/recomp/find_leader.py`, 28 groups) with `play_sound_nonlocal` answering the object it was handed. The groups mix dead members (open slots, bit 0 clear), a garrisoned citizen, parked planes, a battalion's figures, twelve types in both orders, and three building groups. Ours (`audio::group_speaker`: `Sim::group_find_leader`, or `list[0]` for a building group) names the same speaker on 28 of 28 (`a_group_s_speaker_against_the_original_on_run1164`). It was red at 25 with the building arm off and at 26 with the walk's on-map pass dropped. Provisional: two parts are readings. Ours recognises a building group by its first object number, because the order carries no `buildings` byte. The frame the voice is chosen on is also a reading. Not run: a unit open past its hits, a dead building at `list[0]`. Which category and file play is F32's. Also inside this row's question (item 5445, reader D's D8): the voice of a *selection* of a mixed group, `SelectGroup::selection_sound@007162c0` (the same leader rule, with no `flags & 1` re-check), which ours does not play (`SoundTypeCat::Select` is parsed and never played). That part is Missing, a reading |
| F35 | Solo frame timing table | Verified | `pace::tests::the_timings_are_the_executable_s`, five entries. Scheduling under load is separate |
| F36 | Pause, speed changes and stall rebasing | Provisional | CLIENT_INPUT §40 and `pace.rs`. Diff the same elapsed times and pauses against the turn controller |
| F37 | Reaching the edge band in a window (P13) | Divergent | §3's width is 2 px, measured where the original holds the pointer inside a full screen. The client is a window the pointer leaves, with no full-screen path, so the band is a strip two physical pixels wide. Confine the pointer or go full screen, then compare; widening the band is an improvement, after the baseline (§1) |
| F38 | The end window over a game: its hold on the scroll keys and its four buttons | Divergent | CLIENT_INPUT §81. `Game::process_end_game` opens `EndGameWin::exec` once at the game's end (ours' `Sim::game_over`, the bit `check_victory` sets), and `exec` releases every modal window and ends `set_modal(2)`. Ours builds the window from `Data/interface.xml`'s `ENDGAMEWIN` layout (`endwin`): it opens once, shuts the menu, the line and the diplomacy screen, takes every key and press, and the gate counts it modal. Held by four driven states, seen red: a held arrow panned under ours' banner (`loc_x` 3168 → 3684.229), and with the hold off, 2 of the 8 modifier states part. Examine Map and Escape shut it, and Quit and Enter leave for the page. Divergent: Game Stats (`AchieveWin`) and View Playback are drawn disabled, because ours has neither the statistics window nor a viewer. The modal count and the opener are a reading. Build the statistics window, or cut it out to a row of its own. Also Divergent (item 5445, reader D's D3), by a reading: ours' end window shuts the `~` console line (`end_opened`; `driven::endwin`'s `the_end_window_shuts_the_console_s_line_whole` pins ours'). The original's `ConsoleWin` is a key capture, not modal, and neither `EndGameWin::exec@0083bcc0`'s release of the modal stack nor `Game::process_end_game@00591ce0`'s hides shut it, so it keeps the keyboard over the end window. What the dispatch does with an Escape the console declines is not traced |
| F39 | `rise2.ini`'s mouse thresholds beyond the forms two launches wrote, and on a Windows host | Unverified | CLIENT_INPUT §87.2 (item 5430), cut out of F04. Not run on any host: a value below `INT_MIN`, white space inside quotes (the one way `_wtoi` meets it from this file), a value with no digit. Ours follows the UCRT's documentation (`input::wtoi`). Windows' own `GetPrivateProfileStringW` is not run: every launch is Wine's. One launch of run2820's shape with `-99999999999`, `" 9"` and `abc` makes the first three a diff on Wine. Also not run (item 5445, reader D's D7): an absent key for the timing, low and high thresholds (the fallbacks in `System::init@00599700`'s listing `599807`–`5998ab` are a reading; run2820 ran only `right`'s), and a repeated `[RISE OF NATIONS]` section, which ours' `profile_string` scans on past the first |

## 3. Measurements on the original input path

`tools/recomp/client_controls.py` uses the existing emulator on the owned executable,
checked by SHA-256. It runs two bounded decisions with synthetic inputs. The test
`driven::controls::client_controls_against_the_installed_image` compares every row.
No emulator, image or packet is needed by the running client.

**Mouse.** Runs 1236, 1600, 1652 and 1653 all hold the four values 5, 20, 64, 6
at Console +0x1cf4 through +0x1d00. The local rise2.ini agrees. Reading only for the
fallbacks in System::init, listing 599807–5998ab. **The four values and the edge
width are held against the packets by a manual command alone** (the journal's: the
probe with the four `frame-snapshot.bin` paths after the executable; the pass of
2026-12-17, fifth, ran it and all four agreed). The gated test passes no packet,
and both of its sides carry the same transcribed numbers, so it can fail on the
decision and never on a value. The probe runs the movement decision
in Console::on_mouse_move from 7cf111 to 7cf1a1, including vector_dist. It reads
the click flag on the outbound move and again after a return. Distances of 6, 7,
20, 21, 64 and 65 along X, negative Y and a diagonal, at elapsed graphic ticks 0,
5 and 6, give 54 paths per button. Each path is released both ways through the
headless window driver. The comparison is the event kind entering the HUD. On the
old left path an Event::Drag could still be rejected later by the four-pixel test.

A move must strictly exceed 64 through tick 5, then 20 for the left button, or 6
for the right. The first crossing lasts until release. Waiting alone cannot turn
a click into a drag: that sentence is a reading (the release handler tests no
distance) and the probe covers no wait; the client's side of it is held by
`waiting_does_not_box_and_a_moved_build_keeps_both_points`. The window uses the existing graphics clock. For an armed
pick both endpoints still travel together. The latter is a client regression
check, outside the unarmed classification sweep. Custom profiles, simultaneous
buttons, hit testing, OS event delivery and release outcomes are outside F01–02.

**Scroll.** Each of the four packets has edge width 2 at Camera +0x2e4. The probe
enters Camera::check_scroll at 8442e5 and stops at 8444dc after the real scroll_dir
and loc_bounds calls. It sets prior scrolling active and a 100-unit axial step
on both sides. All 16 arrow masks cross six X and five Y positions at 1920×1080,
heading 45°, from (10000,10000) inside a 24576-square extent. Compare both
coordinates within 0.002 world units (about two single-precision steps there).
The probe sets the caller's frame by hand (the pointer and the screen's size at
four stack slots); no listing line is cited for which slot is which, and the
evidence is the 480 rows' agreement across both axes' own edges.
At the inclusive edges (≤2 or ≥size−2) each axis gets a full step. A diagonal
retains both components. A key and the same edge add. This measures composition,
not the rate, map limits, or which windows enable scrolling.

**Counterexample kept open.** With prior scrolling clear, a synthetic panel
boundary of 900, frame 0 and no keys, (0,1077) leaves (10000,10000) unchanged.
With prior scrolling active it moves to (9929.289,10070.711). F12 needs the
window's real panel boundary and a sequence across frames. The initial observation
does not establish the duration. See the [journal](journal/2026-12-17-client-fidelity.md).
