# The window, played

What a person meets in the client's window during a game, row by row, and
which rows a test holds. Written at the pass of 2026-12-16
(`docs/DECISIONS.md` entry 189 §4), the day the client's seats came back.

The client's scored lines read stills and bytes: `Renderer:` counts pieces
on a photograph's camera, `Hud:` and `Recording:` count values and orders.
None of them counts what the window does under a hand, and from 2026-12-02
to this pass the client had no seat for that reason: six landings had moved
no count, and nothing but a person's report could book the next one. This
file is the count.

## 1. The rule

- **A row is one thing a person does or sees**, said as the window should
  behave, with where the row came from.
- **A row is `held` when a test holds it and that test has been seen red on
  the fault the row names.** A test that passes and has never failed holds
  nothing: the settlement of 2026-12-16 found a hover that ended the client
  under 46 green tests. The landing's journal names the mutation and quotes
  the red.
- **A row with a table of the original's** (a key table, the cursors, the
  help strings, the sounds) opens on a lister of that table read from the
  install at test time, carries its own count in its cell, and is held when
  the count is whole.
- **The rows are added to, never renumbered.** A person's play adds rows; so
  does a reader, and a pass that looks. A row that turns out wrong is struck
  with its reason and keeps its number.
- **The line is `Play:` in `docs/QUEUE.md`**, held to this table and to
  `play::PLAY_ROWS` by `the_play_list_is_as_pinned` (the table, the
  worker's) and `the_handoff_s_play_line_is_the_pin` (the line, the
  driver's) in the client crate. A
  landing that holds a row moves all three.

What the list is not: a parity score. Nothing here is diffed against the
original but the table rows. The separate [fidelity inventory](CLIENT_FIDELITY.md)
records what has been compared with the original, and a held play check can
still differ from the game. It is a punch list with teeth, and the feel of the
window is still a person's to say.

## 2. The rows

Sources: **R** the reader's report on the settlement
(`~/Library/Caches/attrition/pass-1216/neon-client-review.md`, finding
numbers; P27 and P28 are findings F3 and F5 of the sound rows' reader,
`~/Library/Caches/attrition/pass-1220/neon-sound-review.md`); **N** a feature of `neon/client-playfeel` or `neon/client-audio`
whose test nobody has seen red; **O** a table of the original's; **F** the
finish line's own sentence (`docs/TRACKS.md`); **D** a word of Ramon's, by its `docs/DECISIONS.md` entry.

| row | what a person meets | source | state | held by |
|---|---|---|---|---|
| P1 | A hover over any button of a panel names it and prices it, a building's and a technology's as a unit's | R1 | held | `a_hover_prices_every_type_by_its_tree_id` |
| P2 | A double click takes the visible units of one type, never more than a selection holds | R7 | held | `a_double_click_takes_no_more_than_a_selection_holds` |
| P3 | A second game from the menu opens unpaused, with nothing selected, and a recording is closed before another is opened | R2, F | held | `a_second_game_from_the_menu_opens_fresh` |
| P4 | A press on a button of the menu leaves no click, no drag and no box behind it | R3 | held | `a_menu_press_leaves_nothing_behind` |
| P5 | An arrow let go under the console, the chat line or the page stops the pan | R4 | held | `an_arrow_let_go_under_the_console_stops` |
| P6 | Q, and Start on the page, do what `docs/CLIENT_INPUT.md` says they do | R5 | held | `q_and_start_do_what_the_original_s_keys_do` |
| P7 | No sound outlives the client, whichever way it exits | R6 | held | `no_sound_outlives_the_client` |
| P8 | A gather point set on a unit is drawn to the unit | R8 | held | `a_gather_point_on_a_unit_is_drawn_to_the_unit` |
| P9 | A ring, a bar and a name plate stand on the figure as drawn between ticks | R11 | held | `a_ring_stands_on_the_figure_as_drawn` |
| P10 | Two clicks on a button, or a unit, the ground and a unit, select nothing more | R12 | held | `a_unit_the_ground_and_a_unit_is_no_double_click` |
| P11 | The wheel zooms inside its bounds, and a window opened outside them does not jump | N, R5 | held | `a_camera_outside_the_zoom_bounds_moves_a_notch_and_never_jumps` |
| P12 | A held arrow pans at one rate, whatever the key's repeat | N | held | `a_held_arrow_pans_at_one_rate_whatever_the_presents` |
| P13 | The pointer at the window's edge scrolls, and the camera stops at the map's edge | N | held | `the_pointer_at_each_edge_scrolls_that_way_and_stops_at_the_map` |
| P14 | A drag draws its box while it is dragged | N | held | `the_dragged_box_is_drawn_on_its_four_sides` |
| P15 | An order's mark is the original's: a press on an object flashes it, refused too, green or red (`a_press_flashes_what_it_names`, the original's 19 presses; `a_refused_press_flashes_what_it_names`, 55 cells), but for a craft's pick; three times in 1.5 s, its selection's own mark hidden meanwhile (`a_flash_is_drawn_three_times_and_hides_the_selection_s_own`, 120 drawings); a ground order given by the main view shows on the minimap and, under Shift, as a flag at a unit's ordered point (`a_ground_order_shows_on_the_minimap_and_a_flag_under_shift`); nothing is marked on the ground (`a_ground_order_leaves_no_mark`) (`docs/CLIENT_INPUT.md` §32.10.6, item 5717). The original's presses and drawings are a run; its rectangle, circles and flag were recorded as calls and not drawn, so no pixel is claimed, and the flag's look is ours. `a_drawn_frame_holds_the_flash` reads the frame's layers and not its pixels (item 5729). Left out by name, each parted in a run (the pass of 2026-12-29, morning, DECISIONS 221): a craft let go on an object, which flashes it green, sent or refused (reader f's f5); a plain order given on the minimap, which adds a white event there (f6); a trade given there, which marks both cities (runner 5); and, read, a good's and a ruin's flash | O | held | `a_press_flashes_what_it_names` |
| P16 | A figure moves between ticks, and a figure that jumped is not slid | N | held | `a_figure_whose_piece_changed_is_not_slid` |
| P17 | The end of a game is said on screen | N | held | `the_end_of_a_game_is_said_to_each_side` |
| P18 | The page's rows answer the mouse | N | held | `a_click_on_a_page_line_is_the_row_drawn_there` |
| P19 | A key finds the next idle Citizen, and another the capital | N | held | `a_busy_citizen_is_skipped_and_c_finds_the_city` |
| P20 | An order is heard, and an age reached | N | held | `an_order_is_heard_and_an_age_reached` |
| P21 | The original's keys do here what they do there: 331 of 360 answered (`the_original_s_keys_are_answered_k_of_m`; the cell is held to the pin by `the_play_list_s_keys_cell_is_the_pin`), and 329 do it when pressed through the window (308 in `every_answered_row_does_by_a_press_what_its_entry_does`, J, shift J, G and `\` in `driven::press::six`, Insert in `driven::press::two`, alt R, E, M and I, alt shift 1 to 0, F12 and shift F12 in `driven::grid`), the other two, the zoom on the keypad's 3 and 9, being on keys that arrive as the digits there and here (§113.6); thirteen more entries are a bare modifier on an unbound entry and answer no input, and three are bound to the wheel and an extra button, counted in neither (`docs/CLIENT_INPUT.md` §47.5); nor are the script editor's 40, bound in a mode no call sets, and the three that open a screen v1 cuts, the multiplayer stats window, the script editor and the script log (§76) | O | open | |
| P22 | The pointer's cursor is the original's for what it is over: the ground, one's own unit and an enemy (`INPUT_CURSOR` 7 of 7, item 5308), a tree, a mountain and oil (`INPUT_CURSOR_RESOURCE` 60 of 60, the keys among them, items 5310, 5312, 5668 and 5677), and an enemy under units, by the captains that may attack it and at any distance (`INPUT_CURSOR_REACH` 8 of 8, item 5675; `INPUT_CURSOR_UNITS` 160 of 160 through the window, `docs/CLIENT_INPUT.md` §157), a plane or a Helicopter among them or not (`a_plane_s_right_press_flies_it`, 293 rows, item 5695; `a_carrier_s_plane_does_not_land_at_an_airbase` and `a_helicopter_aboard_flies_only_where_it_leads`, 75, item 5711), the units' four tables runs of the original. A Caravan's is built since (item 5716), and every armed pick's own (98 of 98, item 5732, §42.1). Left out by name, run and parted: a lone Commando or Spy (`0x3b`; 26 of 28 kinds of target for each), a Carrier selected or under a plane (§157.3, §157.4), Attack armed on a Helicopter with a plane (10 in the original, 35 in ours; reader G's G7), and, read, a Korean's Scholar over his University (G6) | O | held | `a_unit_selection_s_cursor_over_an_object_is_the_original_s` |
| P23 | A button's help is the original's text: 1,813 of 1,813 keyed buttons, 898 technologies with no entry (`INPUT_HELP`) | O | held | `a_button_s_help_is_the_original_s_text_k_of_m` |
| P24 | A unit answers an order in its own voice, and a fight is heard: 284 of 284 order-voice units, 292 of 292 combat/death units, 57 of 57 buildings, 8,277 of 8,277 `<FILE>` refs (`SOUND_ORDER_VOICES`, `SOUND_COMBAT_VOICES`, `SOUND_BUILDING_VOICES`, `SOUND_FILE_REFS`) | O | held | `a_unit_answers_in_its_own_voice_and_a_fight_is_heard` |
| P25 | A game is saved and loaded from the menu | F | held | `a_game_saved_from_the_menu_loads_on_its_frame` |
| P26 | Peace, war and alliance are offered and answered in the window: F9's screen mints the negotiated script (a peace asked and a food tribute, who 0 to 1 on frame 5), and the original's playback of that file (run2523) holds both seats' `DIPLOMACY` records and buckets equal to ours (`diff::negotiated`, `docs/CLIENT_INPUT.md` §56) | F | held | `a_diplomacy_click_in_the_window_mints_the_handler_s_order` |
| P27 | A fight is heard only where the original lets it be: a hit or a death the player's side sees, near the camera, and never a fight in the fog or across the map | R | held | `a_fight_is_heard_only_where_seen_and_near_the_camera` |
| P28 | A group answers in the voice of the leader the original picks: the active, top-level members on the map first, then the active, top-level ones (`Sim::group_find_leader`, `docs/CLIENT_INPUT.md` §59) | R | held | `a_group_answers_in_the_voice_of_the_leader_the_original_picks` |
| P29 | A person starts a game with no terminal: `Attrition.app`, opened with no argument, finds the install (remembered, a Steam library, a Wine prefix), opens on the lobby page and starts its game, its log and trace under `~/Library/Application Support/Attrition` (`docs/CLIENT_INPUT.md` §100) | D204 | held | `a_game_starts_from_the_built_bundle_with_no_argument` |
| P30 | The panel's HALT stops the unit that walks, and ends a Scout's exploring: the order reaches the simulation (`docs/CLIENT_INPUT.md` §110; the kinds still dropped are its §110.3, held by `driven::effects`' lister) | R | held | `a_halt_pressed_stops_the_unit_that_walks` |
| P31 | A person's game is kept: every game started leaves a file of its own under `Recorded Games`, closed on its last frame at every end, and a client killed in play leaves one less than a minute behind (`docs/CLIENT_INPUT.md` §114) | D207 | held | `a_person_s_game_is_kept_at_its_end_and_when_the_client_is_killed` |
| P32 | A hot key recalls what it holds: plain takes the group, or empties the selection on an empty key, a second press goes to it, shift joins it, ctrl stores the selection or the screen, ctrl shift empties the key, and F1 is the capital from the start; a keypad digit is the digit; alt and a nation's digit opens the negotiation with that leader, met and in the game; an F key seats the console on another leader in a revealed or decided game, or once the person is out of it, and F1 brings it back (`docs/CLIENT_INPUT.md` §116) | O | held | `a_hot_key_does_by_a_press_what_the_original_s_table_says` |
| P33 | A building's train and research rows stand and answer while a unit is inside it and while something is queued, as they do with neither (`docs/CLIENT_INPUT.md` §150) | R | held | `a_building_s_rows_answer_with_somebody_inside_and_with_a_queue` |

## 3. Confidence, and what is not established

*Rewritten by the pass of 2026-12-17, fourth, and amended by the fifth. The section as first written (one row
held, the O rows' tables unread, P25 and P26 unprobed) is this file at `ec6f4ace1`.*

- **32 of 33 rows are held, each by the test its cell names.** Each was seen red on the row's own fault by the
  landing that held it, and that landing's journal quotes the mutation. No pass has re-run those mutations.
- **P15 came down at the pass of 2026-12-28 and is held again since item 5717**: the row read "an order leaves a mark
  on the ground where it was given", a feature of ours, and the original marks no ground (`docs/DECISIONS.md` entry
  218 §1). The diamond and its test, `an_order_s_mark_stands_at_its_point_and_height`, are gone. **Its words were too wide until the
  pass of 2026-12-29, morning**: "refused too" is false of a craft's pick and "shows on the minimap" of an order given there;
  both are left out by name now, and the row stays held for what its tests ask.
- **P22 came down at the pass of 2026-12-25, evening**: its test's expected side was a reading of the building
  branch, and a run of the original gives units another rule (`docs/CLIENT_INPUT.md` §48). It was held 8 of 8 from
  item 5312 and was 4 of 8 as found. ~~**It is held again since item 5675**~~ Item 5675 held it again: units ask
  `valid_target`, 8 of 8 against the run (`docs/CLIENT_INPUT.md` §157).
- **P22 came down again at the pass of 2026-12-27, evening** (`docs/DECISIONS.md` entry 217): a row's state is its
  weakest claim. A plane, in the air as well as aboard, has an arm of its own in the original, pointer and press, and
  ours answers it as infantry (run, 80 of 108 cells part); and the row's one named test asks eight cells that are all
  `0xe`, so a rule that always answers attack passes it. The row comes back at item 5695, which builds the plane's arm,
  naming both `the_enemy_arm_s_reach_is_the_original_s_k_of_m` and
  `a_unit_selection_s_cursor_over_an_object_is_the_original_s`. **It stayed down at the pass of
  2026-12-28**: the arm is built, and a Fighter-Bomber a person selects still has the wrong pointer and the wrong order over
  its own Airbase (reader D's D9, run). It goes up when D9 is mended, on those two and
  `a_plane_s_right_press_flies_it` with that line's rows and `infantry+helicopter aboard`'s in it.
  **It is held again since item 5711**, which built D9 and D10. The rows stand beside that table in one of their own, asked by the
  same function, and the cell names the window's test: a rule that always answers attack passes the reach test and fails this one.
- **P7, P20 and P24 are Neon's, read by one Opus reader from the diff and not run**
  (`~/Library/Caches/attrition/pass-1220/neon-sound-review.md`): nothing blocked. P24's test indexes the lines it
  ~~played before it checks how many there are, so two of its four reds are index panics that name nothing; its
  deaths path is run by no test;~~ (both mended by item 5342, `docs/CLIENT_INPUT.md` §59.3) its install half checks
  the engine against the branch's own `<UNIT>` reader and not `rondata`'s (the reader's F7 and F8). Sound has no
  throttle: one `afplay` a sound, cut at eight (F4); what the original's `SoundRef::play` does with a file already
  sounding is not read (§59.5).
- **P27 and P28 are that reader's findings, each read at the address by the pass. P27 is held, Neon's, read by
  one Opus reader from the diff and not run** (`~/Library/Caches/attrition/pass-1221/neon-sound-review.md`): a
  hit or a death plays when its object passes `is_seen` for the player and stands inside `localize_sound`'s
  window round the camera, both reds quoted in its journal. The window is two readings that were not blind and
  no diff (`docs/FORMATS.md`, the sound tables); the sound is still full volume and centred, and a large fight on
  screen still starts a player a hit. The listener the tick builds is held by
  `the_tick_s_listener_is_the_window_s_camera`, the pass's. ~~**P28 is not built**: a group still answers in the
  voice of a member picked on `moves` and `health`.~~ **P28 is held by item 5342** (`docs/CLIENT_INPUT.md` §59): the
  client asks the sim's own `find_leader`, and its test was red on a garrisoned member beside one on the map. Neon
  ended on Ramon's word of 2026-12-18 and sound is the loop's (`docs/DECISIONS.md` entry 196 §1).
- **P13's band is the original's 2 px since the pass of 2026-12-17, fifth** (it was 14): measured in four runs'
  packets, and in a window the pointer leaves it is hard to reach (`docs/CLIENT_FIDELITY.md` F37). A diagonal of
  two arrows now pans both axes at the full step, and a quick box needs more than 64 px in its first five
  graphic ticks, 20 after (F01, F03).
- **P21's M is 360** since item 5379 (403 before it), the entries a key press of a game reaches less the three
  that open a screen v1 cuts (`docs/CLIENT_INPUT.md` §47.5, §76); what the wheel and the fifth button do against the
  original's three mouse entries is not read. **K is 318** since item 5577 (shift J, Back to Work), 317 since item 5562 (alt I, the bar's), 316 since item 5560 (alt R, E and M, the strip's), 313 since item 5564 (J, G and `\`), 310 since item 5506: the panel's keys, 294 before it
  (`docs/CLIENT_INPUT.md` §113.4). It was 279 since item 5400 (275 before it): the help keys, option 126's
  four, the help's level set as the original's arm sets it and the tooltip's help read at it (§80); 275 since item
  5397, the default arm's six (§76.6).
- **P26 is held on two of the nine orders** (items 5325, 5326, 5329, 5333, 5336; `docs/CLIENT_INPUT.md` §50 to
  §54, §56): the window's treaty and tribute are played by the original (run2523) with both records equal to ours.
  Declare, accept, reject, demand, propose_attack and the two clears are minted by the window and taken by the
  stream, and no playback has carried them; a computer's answer to an offer is not on the take (§56.4).
- **P29 is held by a process start, not a Finder's** (item 5463, `docs/CLIENT_INPUT.md` §100.5): the test
  starts the bundle's launcher with no argument and a drive for the hand; Launch Services, the Dock and the
  no-install dialog are unseen by any test or person.
- **No person has played the client since 2026-11-25.** Every row here was found by reading. The rows a game
  finds are not on this list yet.
