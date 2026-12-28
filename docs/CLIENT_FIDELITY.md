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
| F05 | Which object a click picks | Divergent | CLIENT_INPUT §60, §62. Units and buildings are scored by the original's bounding spheres and boxes in one world-unit comparison, an unfinished building by its construction box. This is built from a reading and held by three tests. Against the original's `left_click` run on run1164's packet (CLIENT_INPUT §91), ours agrees on 4,940 of 5,043 pixels (§93, the owner byte built). The reveal costs 152 as built (§96.3, pinned); the walk's gate and order are open. Another slot's seen objects are candidates (§69). Goods, herds and items are not, and objects that declare no volume keep `input::PICK_RADIUS`. Item 5683 built a click's keys and moves nothing here (the pass of 2026-12-27, evening, reader C): goods, herds and items under a plain click are read, not run. Next: read the walk's gate and the drawn list's order. Resources need a packet holding a good's volume (§91.2) |
| F06 | Which units a box includes | Divergent | CLIENT_INPUT §64, §69, §97, §101, §103, §105, §112, §126. `box_walk.py`, ours in order: run1164's 3,010 of 3,010 boxes, two seats; empty box's good, 42 of 42; run2538's items, 2,754 of 2,754. Keys and traders: 992 of 992, 80 of 80 (§112.7); fog, 3,010 twice (§112.8); a beaten person's box, both packets (§126.2). **Divergent** (the pass of 2026-12-23): the on-screen byte the item, good and herd walks ask, unasked in ours; walls; herds. Reading: an ally's unit. Not a box's: 5556a |
| F07 | One-pixel placement with a building armed | Provisional | CLIENT_INPUT §§30.3, 38.2. Order bytes agree, original gestures absent from recordings |
| F08 | Repeated Shift placement and right cancellation | Unverified | Check suppression time and target preference separately on the unmodified game |
| F09 | Left click during a right drag cycles formation | Divergent | CLIENT_INPUT §82, §87.3, §95, §107 (items 5418 to 5482). `dragging` is the original's two bits and every arm of the four handlers is §95.1's table, run on run1164's packet (`drag_form.py`, 15 rows, `--empty` 11). A press cycles `drag_form` and the release's `move_to` mints it, and one that does not leaves 3. Held by `driven::drag_form`'s six. Who holds the mouse: `mouse_capture.py` through ours' window (`driven::capture`). Its 197 chains agree: §115's 82, red 62; the bar's and the chat box's 101 (§115.10), red 83; the buttons' 14 (§118.5). §118's grid: 0 of 129,600 cells part at 60 x 60; the last 16, the minimap's edge, were a half pixel (§120). A score line takes a cycled drag's release (§125), and ours' too (§136). **Divergent** (the pass of 2026-12-24): the `~` window; a middle release off the holder (D9, run); a closed bar's map is clear since item 5608. Readings: §95.3's five and §107.4's. Not run: the menu's, ctrl Q's and the end window's `set_modal`, a hidden minimap, another seat |
| F10 | Aircraft and trader right drags | Provisional | CLIENT_INPUT §72, §74. The original's bytes were measured on a packet (`tools/recomp/right_drag.py`), and ours now issues each: a plane's drag is `patrol`; a trader's press on an enemy building or a unit falls through to the facing move; on its own city it is `trade` (`Sim::verify_trade`); on its own Market nothing. The second end's arms rest on a reading. The minimap's plane patrol is run on a packet and built (§77.7, 18 rows). The minimap's trader arm is run on the packet and built (§77.10, items 5407, 5410): ours' walk of run1164's game agrees on 40 of 40, red at 8 with the arm off. The window carries both points (item 5413; the capture and the bounds test are a reading), held by `driven::map_right` through the minimap's camera (item 5557, §127). `has_plane` counts a plane off the map, as the count asks every open member: §77.7's 18 rows on ours' walk agree, 6 before. Item 5429 (§86): which building the trader's press finds is the original's search, `Input::trade_pick`: the left click's volume score (§62) over the seen cities (`is_trade`, flag `0x800`) a non-enemy slot holds, the release's not the press's. The comparison runs `find_first_target` and `find_second_target` themselves on run1164's packet at its own camera (`right_drag.py --search`, 939 pixels in three maps): ours agrees on 939, item 5373's anchor search on 881, and the search with the city flag dropped on 933 (`a_trader_s_search_against_the_original_s_volumes`). Readings: the second end's arms past the search (`verify_trade`'s two-end rules, §74.4). No packet runs a two-ended trade: the packet's camera shows one city of one slot (reader D's D7, parked 5429b). The ack sounds and the pings are F32's and F26's. Item 5447 (§94): the daemon's gate, first met and miss, each red; run1645's packet runs the gate (seat 2: 56 pixels under `0x0a`, none under `0x08`). Item 5456 (§96): the on-screen byte parts no building on run1164; the observer arm is dead (`on_right_up`). **Provisional**: ours' run1645 map (5447a), the second end |
| F11 | Absolute pan rate and stall response | Divergent | `CameraFeel::advance` scales by view distance, caps at 100 ms. Compare the original's zoom speeds and clock before §3's entry |
| F12 | Side scrolling starts over the lower panel | Divergent | §3, initial suppression when coming from rest. Ours has none. D2: CLIENT_INPUT §92.3; ours holds every edge off under the minimap or a middle drag, where `Camera::check_scroll@008440f0` passes the left and right edges at once under `dragging` (§95.1 row 34) |
| F13 | Wheel zoom steps and focus (P11) | Unverified | `zoom_lines` uses 1.12 and limits 3200–28000. Measure look point, tilt and distance per notch |
| F14 | Middle-button pan | Unverified | `middle_moved` scales by screen height. Try the same stroke at two zooms |
| F15 | Modifier and modal gates on scrolling (P5, P12, P13) | Provisional | CLIENT_INPUT §77, §85, §92.3. `Camera::check_scroll` was run on a packet over ctrl, alt, shift, the modal count, the key capture and 16 key sets (`tools/recomp/scroll_gate.py`, 816 rows), and `playfeel::KeyScroll` answers each row as it does: a key pans on an arrow or keypad 4, 6, 8, 2 with no modal window, no foreign capture and ctrl and alt up; an edge under any of them. Which of ours' windows is modal or a capture is a reading (§77.9 lists every caller of `Window::set_modal` against ours'): the line, the diplomacy screen, the game menu, ctrl Q's question and the rename box are modal, the `~` console a capture, each held by 56 driven states under ctrl, alt and shift (red first under the menu and the question). **Provisional** (item 5428; entry 201 §5): the modal list, each popup's flag and the edge under a modal count are readings, and no packet holds a window of ours open; the keypad under the popups is not driven. The end window's hold is F38's. |
| F16 | Double-click recognition (P2, P10) | Verified | CLIENT_INPUT §66. The original recognises none itself: its window class asks the host (`CS_DBLCLKS`), and its double acts at the second press. `DoubleClick` keeps the host's rule, press to press, and agrees with Wine 11.0's own decision block, run under unicorn with the oracle prefix's 500 ms and 4 × 4 px, on 1,173 swept rows. The domain is the oracle host. Windows' own block is not swept. **Verified for the recognition alone** (the pass of 2026-12-28, DECISIONS 218): what the second press picks is not in the question and is not claimed. Item 5704 built it by the keys (§66.6; 74 of 100 parted rows to 0), and three of its rules are open, each run by reader E: a double on a decoy takes every decoy of its slot, of any type (E6); one on nothing keeps the selection, and one under an armed pick does nothing (E7) |
| F17 | Held inputs across menu and new game (P3–5) | Unverified | `driven` tests cleanup locally. Record press, menu, release and resume |
| F18 | Marquee paint (P14) | Unverified | The latch is shared with F01. Compare pixels and lifetime on return to origin |
| F19 | Original key assignment coverage (P6, P19, P21) | Missing | CLIENT_INPUT §47.5, 76 of 403 pressable entries answered at the merge. Keep the key lane's denominator |
| F20 | Selection and camera after building cycles (P19) | Provisional | CLIENT_INPUT §§43, 45, 47. Compare tied weights, repeated presses and absence of a city |
| F21 | Tree, mountain and enemy cursor decisions (P22) | Divergent | **Divergent** (the pass of 2026-12-27, evening: the enemy's cursor is in the row's own question, and a plane's parts; DECISIONS 217). `cursor.rs`: tree and mountain, 7 and 14 cases against branch constants; the enemy's 8 against the original's run, 8 of 8 (5675: `cursor::may_attack` asks `Sim::valid_target_const` and no reach; 140 of 160 through the window). A selection that holds a plane, in the air or aboard, shows `0xa` at war, `0x1b` at peace and `0x1e` on an ally's or one's own, ahead of the attack's arm (`execute_at_cursor@007c6630` :1511; reader C's C1, run unposed); ours too since item 5695 (§157.4), but for a carrier's plane over an Airbase and a Helicopter aboard beside another captain (the pass of 2026-12-28; reader D's D9 and D10, run, the ledger's A-26). The eight cells are all a typed `0xe`: an always-attack rule passes them (C6). Exercise the dispatch itself |
| F22 | Enemy reach and oil cursor branches (P22) | Divergent | CLIENT_INPUT §§42, 44, 48, 148, 151, 155; F21's 14 and 8 cases. Built and run: a city's, a Tower's, a Fort's and a loaded Airbase's cursor over an enemy (5659, 5662), a Citizen's press on a forest, a mountain or oil (5668). Built and run since: a unit selection's enemy arm by `valid_target` (5675), a loaded silo and a full or foreign Airbase (5678; every silo cell posed), alt alone and a camp's room (5677). **Divergent** (the pass of 2026-12-27, evening; reader C's C1 to C3 and runner 13's M1, each run): planes, flying or aboard (`0xa`, `0x1b`, `0x1e`; built by item 5695, 80 of 108 cells to 0, but for F21's two, D9 and D10), a Caravan over a City (`0x35`, at peace beside infantry too), a lone Commando or Spy (`0x3b`), and the garrison pick's own pointer (`7`, `0x36`; C7, read). Not run: a V2 in reach (`0x3d`). Next: D9 and D10 |

## 2.1 Inventory, F23 on

*The same table, split under the section ceiling at the pass of 2026-12-25, evening.*

| ID | Observable or question | State | Evidence or next comparison |
|---|---|---|---|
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
| F34 | Voice selected for a mixed group (P28) | Provisional | CLIENT_INPUT §59, §89 (items 5342, 5438). `GroupData::play_sound@0070d060` was run on run1164's packet (`tools/recomp/find_leader.py`, 28 groups) with `play_sound_nonlocal` answering the object it was handed. The groups mix dead members (open slots, bit 0 clear), a garrisoned citizen, parked planes, a battalion's figures, twelve types in both orders, and three building groups. Ours (`audio::group_speaker`: `Sim::group_find_leader`, or `list[0]` for a building group) names the same speaker on 28 of 28 (`a_group_s_speaker_against_the_original_on_run1164`). It was red at 25 with the building arm off and at 26 with the walk's on-map pass dropped. Provisional: two parts are readings. Ours recognises a building group by its first object number, because the order carries no `buildings` byte. The frame the voice is chosen on is also a reading. Not run: a unit open past its hits, a dead building at `list[0]`. Which category and file play is F32's. D8: §92.3 |
| F35 | Solo frame timing table | Verified | `pace::tests::the_timings_are_the_executable_s`, five entries. Scheduling under load is separate |
| F36 | Pause, speed changes and stall rebasing | Provisional | CLIENT_INPUT §40 and `pace.rs`. Diff the same elapsed times and pauses against the turn controller |
| F37 | Reaching the edge band in a window (P13) | Divergent | §3's width is 2 px, measured where the original holds the pointer inside a full screen. The client is a window the pointer leaves, with no full-screen path, so the band is a strip two physical pixels wide. Confine the pointer or go full screen, then compare; widening the band is an improvement, after the baseline (§1) |
| F38 | The end window over a game: what holds the keys under it, and its Examine Map and Quit | Divergent | CLIENT_INPUT §81, §98, §108, §111, §122, §154. `exec` releases the modal stack and ends `set_modal(2)`; ours shuts the other windows, takes every press, and the gate counts it modal. The `~` console's capture holds the keys over it (`key_window.py`, 28 rows, red 5). The focus (items 5475, 5492): `end_focus.py`, 68 rows of keys, ours answering each (red 45, then 27); a press moves it nowhere (`press_focus.py`, run, as ours). A declaration unanswered at the game's end is declared (5667). A press under ctrl Q's question over the window does nothing, as built (5684, 13 of 13 chains). The question's own keys over the window, and a window opened over that question, are the original's since item 5700 (§156.6, §156.7; 138 and 96 rows run, none parting). **Divergent** (the pass of 2026-12-28, DECISIONS 218; reader D's D4, run, 48 of 48 rows): a chat box or a screen opened over the end window itself, from the `~` console, has the keys, and its close gives the window's focus back; ours gives them to the end window, so Enter in that chat box leaves the game (`window/modal.rs:339`; §122.5). The menu's two, D5 and D7, are F41's. Not run: the negotiation or a declaration's question over it. Ctrl Q's built (5575). Cut: F40, F41, F42 (item 5458). |
| F39 | `rise2.ini`'s mouse thresholds beyond the forms two launches wrote, and on a Windows host | Unverified | CLIENT_INPUT §87.2 (item 5430), cut out of F04. Not run on any host: a value below `INT_MIN`, white space inside quotes, a value with no digit. Ours follows the UCRT's documentation (`input::wtoi`). Windows' own `GetPrivateProfileStringW` is not run: every launch is Wine's. One launch of run2820's shape with `-99999999999`, `" 9"` and `abc` makes the first three a diff on Wine. D7: §92.3 |
| F40 | Game Stats and View Playback on the end window | Missing | CLIENT_INPUT §81.1, §98 (cut from F38, item 5458). `AchieveWin::exec(1)`, and `issue_quit(play, 1, 0)` under the profile's `record_games`; ours has View Playback (§142), no Game Stats. |
| F41 | A chat line open when another window releases the modal stack | Divergent | CLIENT_INPUT §109, §122, §156. `chat_release.py`: sent unless `result` is −1; ours too, 27 of 27. Its 121 sequences: 3 cells part (a targeted chat). The screens', the menu's and a declaration's keys are built as run (5669: 63 of 108 rows parted as found, none after; E5 in its red test). **Divergent** (the pass of 2026-12-27, evening): a screen has a focus and a chat box of its own: Tab walks its buttons, Enter sends the box from every position and a letter is typed only in the box (runner 11's K4, run, 528 rows: 22 of 72 and 64 of 240 part); with ours' line open over a screen Escape, F9, F10 and Pause part in 7 cells (reader E's E4); §122.5's boxes (read). The menu's seven items, focus and questions are built (5697, §162; K2, 40 of 98 to 0). And by the pass of 2026-12-28 (DECISIONS 218; reader D, each run): a chat box or a screen over the end window has the keys (D4, F38's); ctrl Q over a standing menu leaves the menu under the question and its no gives it back, where ours shuts it (D5, 12 of 12 rows); the menu's items act at the release over the row pressed, ours' at the press (D7). 5575 built the rest. Not run: `parse`, a popup over the line or a screen. |
| F42 | The console window's own keys | Provisional | CLIENT_INPUT §102, §104. Every arm run on a packet (`console_keys.py`, 52 rows) and built (`crate::console`), compared over every column (`driven::console`, seen red). **Provisional** at the pass of 2026-12-22 (DECISIONS 209 §3): four `PARTING` cells no key reaches; two keys unrun. The clipboard is ours (§104.3). |
| F43 | The end window's reason line, in a game of our own modes | Provisional | CLIENT_INPUT §161 (items 5679, 5693). **Provisional** since the pass of 2026-12-28 (DECISIONS 218; reader D's D2). Which fields and which entry are run and agree: `EndGameWin::exec`'s six fields, 109 rows on three packets, and `get_type_string@0083a420` alone, 4,992 cells, a loser's line by the winner's `victory_type` first (1,728 parted cells to 0). The drawing is a reading: the rectangle, the wrap at 174, the centring (`on_redraw@0083b160`); no photograph. The scenario's message and Conquer the World's are F44 |
| F44 | The end window's line in a scenario and in Conquer the World | Missing | CLIENT_INPUT §161.4, cut from F43 (the pass of 2026-12-28, DECISIONS 218). `get_type_string@0083a420` :18 to :34 puts a scenario's own victory or defeat message ahead of the table, under `semaphore[1] & 0x10` or `[2] & 2`; :114 to :122 gives a loss under `[2] & 2` 1133, or 1141 on a defeat of type 10. Read; ours has no path to either, both modes being cut from the first version |
| F45 | Which cells the options' grid and the bar hold for a selection, and what a press on each does | Divergent | CLIENT_INPUT §32.16, §158.5, §163 (items 5696, 5702, 5698). A new row (the pass of 2026-12-28, DECISIONS 218). Run and alike: one own building or a group, 1,389 selections; 26 units of land, sea and air; the bar under a pick, 45 of 45. **Divergent**, each run: a building in a city not yet assimilated, or in none, holds the rally point and the ways out alone (reader E's E1); any player's bar stands whole once the game is decided (E2); another slot's building that holds the console's own or is infiltrated (5696a, §145.5's area 11); DISEMBARK and TRANSFER are laid and dead (5702a). The domain is a fresh profile: with `prefs & 2` set nothing was run |
| F46 | The Repair pick: what it orders and what it shows, by what is under it | Divergent | CLIENT_INPUT §32.10.6 (item 5701). A new row (the pass of 2026-12-28, DECISIONS 218). Run and alike: the orders by state, owner, sight and land, 100 of 100 cells and 14 of 14 lands. **Divergent**, each run: one's own whole University takes nothing and ours sends `gather` (reader E's E5); the mark is a flash on the building, green, and ours shows none (runner 7's 5701a); the pointer over it is by its state, `9` damaged, and ours −1 (5701b); a trader's press on a building beside it trades or walks and ours repairs (5701c) |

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
