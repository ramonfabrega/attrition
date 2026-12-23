# Client input: a person's events, as the script's orders

*Item 4145, 2026-11-11; §5 item 4149, the same day; §6 item 4179, 2026-11-12; §7 item 4180, the same day; §8 item 4195, the same day; §9 item 4194, the same day; §10 item 4202, 2026-11-13; §11 item 4249, 2026-11-14; §12 item 4250, the same day; §13 item 4252, the same day; §14 item 4254, the same day; §15 item 4256, the same day; §16 item 4259, the same day; §17 item 4261, the same day; §18 item 4264, 2026-11-15; §19 item 4265, the same day; §20 item 4267, the same day; §21 item 4268, the same day; §22 item 4270, the same day; §23 item 4273, the same day; §24 item 4276, the same day; §25 item 4277, the same day; §26 item 4280, the same day; §27 item 4282, the same day; §28 item 4283, the same day; §29 item 4287, the same day; §30 item 4285, the same day; §31 item 4288, 2026-11-16. Not `docs/INPUT.md`, which is the recorded order stream into the harness. The client's `input` module (`crates/client/src/input.rs`); the oracle is the minted script
(`docs/RECGAME.md` §9), whose file the original played for 24,000 frames (run1561).*

An order minted from input events that equals the script's order, field for field, is an order the original has
already played. This checks order bytes. For the preceding window gestures see [client fidelity](CLIENT_FIDELITY.md).

## 1. What an event becomes

The layer takes events, the session's state and a view, and mints orders in the script's own vocabulary,
`recgame::Order`: a recording frame, the issuing slot, then a `group` and the one command behind it.

- **The events** are a press at a pixel, a drag from one pixel to another, a right press at a pixel, and a key.
- **The session's state** (`input::Input`) is the issuing slot, the selection, whether the selection is a building,
  and the building chosen to place.
- **The view** (`input::View`) is the camera's matrix and screen, the size the draw takes, the frame's `Scene` and the
  ground's `TerrainScene`.

Each event does one thing:

- **A press** selects the issuing slot's unit whose figures' bounding spheres the pixel's sight passes nearest (§60).
  Failing one, it selects the slot's drawn object whose anchor is nearest the pixel, within `PICK_RADIUS` (24 px).
  The anchor is the object's point at its own `z`, through `render::camera::world_to_screen`. A press on nothing clears
  the selection. If a building has been chosen, the press places it instead: a `build` at the ground under the pixel,
  with `x2`/`y2` equal to `x`/`y`, and `queued` 2.
- **A drag** selects the slot's units in the box, in the order the original lists them, filtered by its civilian
  rule (§7).
- **A right press**, with units selected, on an object gives the command the original's dispatch issues for it
  (§6). On nothing it moves them: a `move_to` at the ground under the pixel. Its fields are the
  script's right-click fields: `set_angle` 0, `angle` 0, `orders` 1, `queued` 2, `disembark` 0, and `form`/`width`
  the formation the original reads off the selection (§7.1), for one unit as for many (§9).
- **A right press on the minimap** (`Event::MapRightPress`) moves the selection to the point it names, with
  `form`/`width` −1/−1, the minimap's own fields (§9). Ours: the minimap is not drawn, so the event carries the
  world point rather than a pixel.
- **A key** trains or chooses:
  - With a building selected, a key in `TRAIN_KEYS` trains: `c` gives a `queue_up` of the Citizen (50), `num` 1.
  - ~~With units selected, a key in `BUILD_KEYS` chooses the building the next press places: `f` chooses the Farm
    (417).~~ The build page's keys choose it (§63); F is the original's step (§80.6), B its economic page (§113.4).

**The orders reach the walk through the script's door.** `FreeRunner::issue` hands the order to the turn pump. It
goes through `Stream::push`, which encodes and decodes the commands as a recording stores them, and then
`Stream::pump`. They reach a file through `recgame::minted_packages`. Nothing new is minted beside it.

**The ground under a pixel** (`input::ground_at`) is the camera's inverse onto the heightfield, taken to integers:

1. The camera's two equations are solved for `(x, y)` at a height, in `f64`.
2. The height is re-read at the solution until it holds. It is the tile's height (`TerrainScene::tile_z`, 192 units a
   tile, never below 0), which is `World::object_z`'s rule but for its ocean arm.
3. The solution is rounded with `f64::round`.
4. The rounded point is kept if the forward arithmetic takes it back to the same pixel. Otherwise the nearest integer
   point that does is taken. If no integer point does, the rounded point stands; that happens when a pixel is finer
   than the integer grid.

So no float reaches an order's bytes except through that rounding. A stored screen's point is cut to an
integer first (§116.5).

**The window** feeds the same layer. `main.rs` turns the cursor's pixel and a left or right mouse press into a press or
a right press, and an unbound character key into a key. A left press becomes a press or a drag when it is released
(§7.1). Each event runs under the camera and window size the frame is
drawn with. The HUD is asked first (`docs/HUD.md` §2, item 4197): a press on one of its buttons is that button's key.
A minted order is issued for the frame about to be stepped, and printed. `--lobby` opens the script's
lobby, built from its choices by `FreeRunner::from_lobby` (`docs/START.md` §7), in place of the pair's game.

## 2. The values (stage 0)

The script is walked on the built start, and each order's object and target are read on the order's own frame. The
height rule holds there: all 52 units of the scene stand at `ground_z` on frames 30, 60 and 90. Every pixel below
comes from `world_to_screen` with `graphsys`'s size, and all of them are on the 1920×1080 screen.

**The camera the client opens with** is `pinned_camera()`:

| frame | object | point, `z` | pixel | target | ground `z` | pixel | the inverse | footprint |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 30 | Scout `0/0` | (3480, 31896), 545 | (1006, 629) | (5880, 31896) | 313 | (1384, 862) | (5883, 31896) | 39 points, 9 × 9 |
| 60 | Village `0/2000` | (3168, 30816), 536 | (1127, 521) | — | | | | |
| 90 | Citizen `0/1` | (4008, 28296), 511 | (1655, 394) | (3552, 29856) | 526 | (1338, 478) | (3554, 29860) | 46 points, 10 × 10 |

At this camera, one pixel covers 39 to 46 integer points of ground. So a click names the script's coordinate's pixel,
and the inverse comes back one rounding away: (+3, 0) and (+2, +4). The item's kill does not hold: each target is
inside its own pixel's footprint. The nearest other anchor of slot 0 is 157, 173 and 46 px away (the Woodcutter
`0/2001` beside the Citizen), so each press selects its own object.

**The closer camera** is the same camera looked at the target at its ground height (`loc`, `loc_z_adjust`) and zoomed
×8 (`parallel_distance / 8`). There the target is at (960, 540) and (960, 541). The footprint is one point, and the
inverse returns the script's coordinate exactly. At this zoom many pixels hold no integer point of their own, and the
rounded point stands (`minted_a_fine_pixel_still_names_the_ground`).

Pinned by `minted_stage_zero_pixels_and_round_trips` (`OBJECTS`, `TARGETS`). Seen red: the Scout's pixel pinned at
(1006, 628).

## 3. The count

`INPUT_MINTED`: **3 of 3**. It was 0, when there was no input layer.

Seven synthetic events go through the layer, each at a stage 0 pixel on its order's frame:

1. Frame 30: a press on the Scout, then a right press at its target under the closer camera.
2. Frame 60: a press on the Village, then `c`.
3. Frame 90: a press on the Citizen, then `f`, then a press at the Farm's site under the closer camera.

They mint three orders, and every field equals the script's. The file written from them is the file the original
played, byte for byte: `~/ron-golden/recordings/item4059-minted-greatlakes-24000.rcx`, 59,280 bytes. The walk that
took the orders stands where the script's effects put it on frame 299 (`docs/RECGAME.md` §9.3): the Scout on
(5880, 31896), and the Farm's site `0/2007` at (3456, 29760). The test is `minted_from_events_the_script_s_orders`.
Seen red: the opening camera's orders, written in the file's place, part from its bytes.

`INPUT_MINTED_OPENING`: **1 of 3**. These are the same events with the targets clicked under the opening camera. The
`queue_up` comes out whole. The move parts by (+3, 0) on frame 30, and the build by (+2, +4) on frame 90. The Farm's
site still snaps to (3456, 29760). The test is `minted_from_events_under_the_opening_camera`.

## 4. Confidence, and what is not established

**Backed by the clicked file's playback** (§5). The clicks at the opening camera mint a file the original plays in
lockstep for 24,000 frames. Over its first 300 frames the records agree whole, the clicked move's three units among
them.

**Backed by the script's count.** On these three orders, the press, right press and key arms mint the bytes of a file
the original played in lockstep. The stage 0 projections are the original's own forward arithmetic
(`docs/RENDERER.md` §3.4).

**Ours, not the original's.** These rest on no reading:

- the console's clipboard: the system's through `pbcopy` and `pbpaste` on macOS, the window's own text under test
  (§104.3);
- the two switches' road: `--cheat-keys` and `--start-console`, or `CheatKeys` and `StartConsole` in the app's
  `settings.ini` (§106.3);
- the pick: the nearest anchor within 24 px, ~~for every object~~ for buildings and for units with no sphere (§60.3);
- the keys `c` and `f`;
- the inverse's rounding;
- ~~that a right press always moves~~ a right press on an object mints what `Console::execute_at_cursor` issues
  (§6); on the ground it moves, and the move's fields are the script's;
- the right press's look (§6): the nearest anchor within 24 px, where the original searches a ±5 px box by bounding
  volume;
- the box's anchor test and its drag threshold (§7.1), ~~and one unit's (−1, −1)~~ the main view's formation for
  one unit (§9);
- the minimap's event carrying a world point (§9);
- the mouse thresholds' file: `--prefs` names it, nothing is written back, and its lexing is the host's documented
  rule (§83.3).

**Not established:**

- **How the original turns a click into a coordinate.** Its inverse and its rounding were not read. At the opening
  camera, no rule could reach an arbitrary script coordinate, because one pixel covers 39 to 46 points. The clicked
  file (§5) is the layer's coordinate played by the original, not the original's own click.
- **The clicked build's coordinate on the original's side.** The dump prints the snapped site, not the drop point, so
  the build's (+2, +4) is compared by no field (parked 4149b).
- **The clicked file past frame 300.** The long take's draws and closing record cannot tell it from the first
  script's file (§5).
- ~~**The original's hit test**, which uses a piece's drawn pixels.~~ It scores bounding volumes declared in the XML,
  not drawn pixels (§60.1).
- **The interface**: hotkeys, the build menu and the cursor.
- **Ground height**: the ocean arm of `object_z`, and any point off the map.
- **Everything the item ruled out**: ~~a right press on an object (gather, attack, garrison)~~ the gather and the help
  to build are played (§6), and the attack, repair and garrison are §6's "not established"; ~~drag and box selection~~ a box of three Citizens is played (§7),
  control groups, queued (shift) orders, ~~more than one object selected~~ a box of more than one type (§7.4), a
  second slot, and every command beyond the ~~script's three~~ five §6 plays and §7's group move.
- **The window under a real mouse.** It is checked by eye only; no capture ran.
- **The window size.** The window draws with its own size, where these tests use `graphsys`'s.
- **The zoom.** The closer camera's ×8 is beyond the original's nearest fixed zoom: `fixed_zooms[6]` is about 1.5×
  closer than the default.

## 5. The clicked script and its playback (item 4149)

§2's table cannot reach the script at the opening camera. So this turns the oracle round: the orders a person can
click there become a second script, and the original's own playback of their file is the oracle.

**The clicks** are §3's seven events, each target clicked under the opening camera:

| frame | event | pixel | the ground the layer mints | why this pixel |
| --- | --- | --- | --- | --- |
| 30 | press, then right press | (1006, 629), then (1384, 862) | `move_to` (5883, 31896) | the script's target's own pixel; its footprint holds the script's point |
| 60 | press, then `c` | (1127, 521) | — (`queue_up` 50) | the Village's anchor |
| 90 | press, `f`, then press | (1655, 394), then (1338, 478) | `build` (3554, 29860) ×2, 417 | the script's drop point's own pixel |

Our walk accepts each order there. The Scout's destination is on open grass, and our walk's Scout stands on it by
frame 299. The Farm's drop point is `Clear` on `blocked_site`, and `snap_center` puts its site `0/2007` at
(3456, 29760), where the first script's stands.

**The second script** is `rondata::script::clicked()`, the first script with `CLICKED_SCOUT_TO` (5883, 31896) and
`CLICKED_FARM_AT` (3554, 29860). It stands beside `script()` and does not replace it. Its constants are typed in
`rondata`, which cannot call the client; the client's `minted_clicked_at_the_opening_camera` mints the orders from the
clicks and holds them equal to `clicked()` field for field.

`INPUT_CLICKED`: **3 of 3**. It was 0, when there was no clicked script. Seen red: `CLICKED_FARM_AT` set to the first
script's (3552, 29856) gave 2 of 3.

**The file** is `~/ron-golden/recordings/item4149-clicked-greatlakes-24000.rcx`, 59,280 bytes, SHA-256
`9636d81e…ca14`. It is the first script's file with the move's and the build's packages changed and nothing else
(`the_clicked_minted_packages_round_trip_and_stand_on_our_placement_check`, `CLICKED_RCX_BYTES`). The client writes
the same bytes from the orders it minted.

**The playback** (`docs/RUNS.md` run1563a, run1563): the click-free lane, `docs/RECGAME.md` §9.3's line with this file.
`the_original_s_playback_of_the_clicked_minted_file_walks_in_lockstep` walks the built start under the pump against
each take (`CLICKED_WALKED`):

- run1563a, `end:MISC,UNITS=3,BUILDS=7`, 300 frames: draws agree on **300 of 300**, count and sequence; **299 records
  compared whole, none parted**. Seen red first: the row pinned `(0, 0, 0, 0)` printed `(300, 300, 299, 0)`.
- run1563, `end:MISC`, the game's whole length: draws agree on **24,000 of 24,000**, count and sequence; one record,
  none parted. Seen red first: the row pinned `(0, 0, 0, 0)` printed `(24000, 24000, 1, 0)`. run1563b, the 2,400-frame
  trace-only take, was not run: the whole length covers its frames.

**`INPUT_PLAYED`**: **24,000 of 24,000** frames in lockstep, 299 records whole, and each order's effect equal on
both sides. It was 0, when no clicked file had been played.

**What the long take cannot see.** The original's word is identical between the two playbacks, the first script's
(run1561) and the clicked one (run1563), on all 24,001 frames (`rngcmp.py`). Our walk under the *first* script's file
also agrees with run1563 on all 24,000 frames' draws and on its closing record. So the 24,000 frames are lockstep, but
they do not tell the clicked file from the first one. The click is seen by run1563a's per-frame records, over 300
frames, and nowhere past them.

**Each order's effect, both sides** (`clicked_effects`, on 31, 61, 91 and 299), equal:

- the Scout at (3514, 31896), (4534, 31896) and (5554, 31896), and on 299 on the clicked (5883, 31896);
- the Village's live queue `[50]` on 61 and 91, and empty by 299;
- the site `0/2007`, type 417, at (3456, 29760) from 91;
- the builder's `move`, `build` on 91, and `gather` on 299.

**The value diff** against the first script's playback (run1561a), on the original's two dumps of 300 frames: only
the Scout's `x` fields part. Its move order holds `x` 5880 on both. Its `orig_x` and its path's `to_x` hold the
clicked 5883 in run1563a where run1561a holds 5880, and its `dest_x`, `orders_x` and `x_internal` part on the frames
after. On 299 it
stands on (5883, 31896) against (5880, 31896). Our walk carries the same split: its move order's target reads
(5880, 31896) on 31, 61 and 91 for the click at 5883 as for the script's 5880, and it stands the Scout on the clicked
point (parked 4149a).

**The build's (+2, +4) is printed nowhere.** Neither the script's drop point nor the clicked one appears in either
dump. The site both snap to, (3456, 29760), is the same for both scripts. So the build's clicked coordinate is equal on
both sides only through the file's bytes and the snapped site; no field compares it.

**Made to fail** (`the_first_minted_script_against_the_clicked_playback_parts`, `FIRST_AGAINST_CLICKED`): our walk
under the first script's file, against run1563a, parts first on frame 31. The parting is the Scout's path target,
ours (5880, 31896) against the original's (5883, 31896), and 269 of 299 records part. The draws do not part inside
300 frames. So the comparison sees three units of a click. Against run1563 the same walk parts nowhere, as above. Seen
red first: pinned `(0, "", "", None)`, and the long take pinned to part.

## 6. A right press on an object (item 4179)

A right press on a thing mints the command the original's own dispatch issues for it. The dispatch is
`Console::execute_at_cursor@007c6630`. `Console::on_right_up@007cd3c0` calls `Console::right_click@007c4e70`, which
calls it with `(0, 0)`: execute, no pick mode. `Console::on_mouse_move@007cef20` calls it with `(1, 0)`, which only
sets the cursor. The arms were read off the decompile and the listing by one reader and checked against the
decompile's call sites (lines 885–897, 931–945 and 1225–1240).

### 6.1 What the dispatch issues

The case read is one selected Citizen of the human's, no modifier held, and the default profile's prefs
(`PlayerProfile::default_mouse@005d01f0` clears `0x20`, `0x200`, `0x400` and `0x800`). Every arm's queue is `QUEUE_NEW`
(2). With shift it is `QUEUE_LAST`, and with shift and alt `QUEUE_FIRST`. Since item 4293 the layer writes these
(§33).

| under the cursor | the command | its fields |
| --- | --- | --- |
| one's own unfinished building | `swarm_around` (`GroupOut::issue_swarm_around@0070afc0`) | `ox`, `whom`, `QUEUE_NEW`, `BUILD_AT` (6) |
| one's own finished gather building with room | `gather` (`GroupOut::issue_gather@0070aa20`) | `ox`, `QUEUE_NEW` |
| one's own finished building, damaged, and full or not a gather type | `swarm_around` | `ox`, `whom`, `QUEUE_NEW`, `REPAIR` (13) |
| one's own finished building, undamaged, not a gather building with room (the city, a full camp) | nothing | |
| an enemy unit, seen | `attack` (`GroupOut::issue_attack@0070b060`) | `ox`, `whom`, `ignore` 0, `QUEUE_NEW` |
| the ground | `move_to` | §1's fields |

The predicates, in the dispatch's order:

1. **An enemy unit under the cursor is looked for first**, then a friendly building.
2. **Built** is the object's `is_active` slot (`flags & 4`).
3. **A gather type** is `build_flags & 0x40`, the letter `g` of `BUILD_FLAGS`: the Woodcutter's camp, the Farm and the
   Mine.
4. **Room** is `BuildData::num_gatherers@00630450` below `gather_max`.
5. **Damaged** is `ObjectData +0x24` nonzero. A repair also asks that the cell's owner be nobody, the player or an
   ally.

**Ours.** The client mints these arms from the scene (`input::View::target`, `Input::on_object`). `BuildingScene::gather`
carries the gather test's inputs: the length of the building's `gather_down` chain, and `gather_max`. The look takes
the nearest anchor within 24 px. It looks for another slot's unit, then the slot's own building, then another slot's
building. Another slot's building draws the attack, as the dispatch's attack search does, with units and buildings in
its mask.

### 6.2 The third script

`rondata::script::right_pressed()` is the clicked script (§5) with two right presses on the opening frames' own
objects, and nothing else:

| frame | press, then right press | pixels at the opening camera | what the layer reads | the order |
| --- | --- | --- | --- | --- |
| 120 | the woodcutter `0/2` (TI 50, Citizen, land), then the Farm's site `0/2007` (TI 417) | (1678, 468), (1338, 463) | own, not built | `swarm_around` 2007, 0, 2, `BUILD_AT` |
| 200 | the trained Citizen `0/6` (TI 50, land), idle by the Village, then the Woodcutter's camp `0/2001` (TI 418) | (976, 602), (1640, 438) | own, built, room | `gather` 2001, 2 |

`INPUT_RIGHT_PRESSED`: **5 of 5**. The seven clicked events and these four mint the script field for field
(`minted_right_pressed_at_the_opening_camera`, `RIGHT`). Before this item it was 0: no right press on an object.
Seen red: the script's `BUILD_AT` set to `REPAIR` gave 4 of 5. `INPUT_CLICKED` stays 3 of 3.

The turn pump takes `swarm_around`, `gather`, `garrison` and `attack` through their `group_*` entries, through
`Sim::command` (`rondata::input::Stream`).

**The file** is `~/ron-golden/recordings/item4179-right-pressed-greatlakes-24000.rcx`, 59,312 bytes, SHA-256
`020ed105…a334c` (`RIGHT_PRESSED_RCX_BYTES`). It is the clicked file with two packages added; the closing package's
`stamp` goes from 5 to 7 with them (`the_right_pressed_minted_packages_round_trip`). The client writes the same bytes
from the orders it minted.

### 6.3 The playback, and each order's effect

**run1568**: the click-free lane, `end:MISC,UNITS=3,BUILDS=7`, 300 frames (`docs/RUNS.md`).
`the_original_s_playback_of_the_right_pressed_file_walks_in_lockstep` gives `RIGHT_PRESSED_WALKED`: draws agree on
**300 of 300** frames, count and sequence; **299 records compared whole, none parted**. Seen red first: pinned
`(0, 0, 0, 0)`, it printed `(300, 300, 299, 0)`.

**The effects, both sides** (`right_pressed_effects`, on 121, 201 and 299), equal:

- the helper `0/2`: `move`, `build` on 121; `build` on 201; `gather` on 299;
- the trained `0/6`: no order on 121; `move`, `gather` on 201 and 299;
- the site `0/2007` finished first on **254**.

The clicked orders' own effects hold, but for one: on 299 the first builder `0/1` holds `move`, `gather`
(`right_pressed_base_effects`).

**The value diff** against the clicked file's playback, run1563a. Our clicked walk agrees with run1563a on all 299
records, and the control walk (`clicked_right_effects`) reads it:

| record | field | run1563a | run1568 |
| --- | --- | --- | --- |
| `0/2` on 121 | position | (4536, 28680) | (4519, 28700) |
| `0/2` on 121 | orders | 1 | 2 |
| `0/2001` on 121 | `gather_down` | 2 | −1 |
| `0/2007` | `flags & 4` set from | 297 | 254 |
| `0/6` on 201 | orders | 0 | 2 |

**Made to fail** (`the_clicked_script_against_the_right_pressed_playback_parts`, `CLICKED_AGAINST_RIGHT_PRESSED`):
our walk under the clicked file, against run1568, parts first on 121, on the helper's position. 179 of 299 records
part, and the draws part from 244. Seen red first: pinned `(0, "", "", None, 0)`.

### 6.4 Confidence, and what is not established

**Backed by the playback.** The arms for one's own unfinished building and for a gather building with room are played
by run1568, with their effects equal on both sides.

**Reading only.** The table's other rows rest on one reading with its call sites checked. No blind second reading was
made. Those rows are the repair, the nothing, the attack and the predicates' order.

**Not established:**

- ~~**The attack.** It is minted, but no enemy stands in view on the opening frames, so no file carries it. It waits for
  a lobby with one (parked 4179a).~~ Played on the harness lobby on the frame our walk first shows an enemy (§8).
- ~~**A selection that cannot attack.** A Scout's `ATTACK` is 0. On an enemy unit it reads as `follow`
  (`GroupOut::issue_follow@00708980`), and on an enemy Spy as a counter-intelligence spell. The layer mints neither:
  it would mint an attack. The scene does not carry a unit's attack (parked 4179b).~~ The follow is minted and played
  (§10). The counter-intelligence arm is not minted (§10.4).
- **The garrison.** It is issued only with the profile's `0x200` set, the advanced option. Then it is issued ahead of
  the build, gather and repair arms, for any building with a garrison limit. The default profile clears it, so the
  layer has no garrison arm on the right press (parked 4179c). ~~No garrison is minted.~~ The unit's garrison button
  and its pick write the same bytes, and are minted and played (§23).
- **Trees, mountains and oil.** The dispatch sends a Citizen to the nearest own Woodcutter's camp or Mine within
  `0x600` units, and gathers there. The scene does not carry the terrain object, so the layer does not mint this (parked 4179d).
- ~~**Is seen.** The attack asks `is_seen`; an unseen enemy is moved to instead. The layer does not test the fog.~~
  The layer tests it, and the fog's press is played (§10).
- **The repair's territory test**, and **the University's** Citizen arm.
- **The room test's count.** `num_gatherers` counts the chain's units that `is_gathering_at` the building, plus a few
  types' insiders. The layer takes the chain's length.
- **Allies.** The scene names an owner, not an alliance. The layer treats every other slot as an enemy.
- ~~**A right press on one of the slot's own units**: in the original, follow or guard. The layer moves to the ground
  under it.~~ It is a `guard` (`is_ally` of the slot itself), minted and not played (§10).

## 7. A dragged box, and a group that moves (item 4180)

A press, a drag and a release select a box of the slot's units, and a right press on the ground moves them as one
`group`. The ids and the move's formation fields are the ones the original mints for that selection, read off
`Console::on_left_up@007cde90`, `Console::down@007cd8f0` and the functions they call, and checked against the
recordings on disk where the recordings can say.

### 7.1 The box, and the move's fields

**The box** is `Console::on_left_up`'s arm for a release that is no longer `clicking`:

1. The rectangle is `select_x`..`select_x2` and `select_y`..`select_y2`, sorted (`RectTemplateBase<short>::sort`).
   Without shift the selection is cleared first.
2. The units are walked before the buildings. The buildings are walked only when no unit was taken. The slots are
   walked from the console's own, and the first slot with a unit in the box fixes the selection's owner. Within a
   slot the objects are walked in index order, from `obj_base[kind]`.
3. A unit is in the box when it is alive, on the map, and seen by the console's player, and when
   `UnitOut::around_bounding_volume@00608a30` holds: one of its figures' bounding boxes has its centre, projected,
   within 30 px of the rectangle on every side (`BoundingBox::around_bounding_volume@00544860`, `0x41f00000` and
   `0xc1f00000`).
4. Each unit is added by `SelectGroup::add@00716c10`. It refuses past `0x80` members, and it inserts the unit before
   the first member whose `TypeIndex` (`ptype +4`) is greater. So the list is sorted by type, and within one type it
   is in index order.
5. **The civilian rule.** The default profile sets pref `0x200000` (`PlayerProfile::default_mouse@005d01f0` and
   `default_profile@005ceca0`), so a box with no modifier is filtered after the adds:
   - When every member but the Merchants (61), fishermen (317) and trade units is a worker
     (`ObjectData::is_worker@0046fa10`: TI 50 to 53), and there is a worker, only the workers stay (mode 5).
   - Otherwise the civilians go (mode 1): caravans, workers, merchants (`UnitData::is_merchant@0046d370`: 61, 62,
     400), and anything that `is` the merchant fleet (318) or the fishermen (317).
   - So a box of Citizens and a Scout takes the Scout alone.

**The move's fields.** A right button going down with a selection writes `drag_form = max(GroupData::get_form, 0)`
and `drag_form_mod = GroupData::get_form_mod_option` (`Console::down`, its `param_3 == 1` arm). A plain right press on
the ground then reaches `Console::execute_at_cursor@007c6630`, which calls `GroupOut::issue_move_to(drag_x2,
drag_y2, queue, 0, 0, MOVE_TO, drag_form, drag_form_mod, 0)`. `CommandManager::issue_move_to@00941720` writes the
arguments into the command's bytes in that order: `set_angle` 0, `angle` 0, `orders` 1, `queued`, `form`, `width`,
`disembark` 0.

- `get_form@0070b9f0` is the `UnitData +0xaa` that every active member on the map shares, and −1 as soon as two
  differ.
- `get_form_mod_option@0070bd00` is, for more than one member, the mean of their `+0xab` bytes that are not −1, and 50
  when none is. For one member it is the leader's own byte, or 50.

The minimap's right press is another arm: `WorldMap::on_right_up@008c7050` issues `MOVE_TO` with `-1, -1`.

**The recordings agree.** In the heavengames sample (Seifer008's 2017 match), the `move_to` commands with
`orders` 1 and `set_angle` 0 carry `form`/`width` (0, 50) or (9, 50), at every group size from one to nine and up.
They also carry (−1, −1) 114 times for one unit, which is the minimap's arm. Its 2-to-9-unit groups are ascending in
object number 66 times and not 81 times, as a list sorted by type first would be. The 49 recordings this machine's
captures wrote hold `move_to`s with (0, 50) and (9, 50) only. This was a one-off probe over
`recgame::tests::recordings_on_disk`, not kept as a test.

**The bytes on the box's frame.** run1568's `UNITDATA` prints `form 9` and `form_mod -1` for `0/3`, `0/4` and `0/5`
on frames 230 and 239. So the minted move carries `form` 9 and `width` 50.

**Ours.**

- ~~The box tests each unit's anchor (§1) within `BOX_MARGIN`, 30 px, of the rectangle. The original projects each
  figure's bounding box centre instead.~~ Since item 5352 the box tests each figure's volume centres, a sphere's
  and a box's alike, and a building's: §64. A unit that declares no volume keeps the anchor.
- Only the issuing slot's units are taken. ~~A box with none clears the selection, where the original walks the
  buildings next.~~ Since item 4318 a box with none walks the issuing slot's buildings, by anchor (§30.3).
- ~~The box uses four pixels at release.~~ The window remembers the first threshold crossing on a move.
  See CLIENT_FIDELITY §3 for the default profile, clock and comparison. Armed picks still take both points.
- The window now selects on the left button's release, as `on_left_up` does.
- ~~**One unit keeps the scripts' (−1, −1).**~~ The main view mints `max(form, 0)` and the leader's width for one
  unit too, (0, 50) for the Scout on frame 30; the scripts' −1/−1 is the minimap's arm. Played by run1572 (§9).

The scene carries what the box and the formation read (`observe::UnitScene`): `type_index`, `form` and
`form_width`. In the layer they are `input::View::boxed` and `View::formation`, with `Event::Drag`.

### 7.2 The fourth script

`rondata::script::boxed()` is the right-pressed script (§6) with one more package:

| frame | events | pixels at the opening camera | what the layer reads | the order |
| --- | --- | --- | --- | --- |
| 240 | a drag from (740, 450) to (910, 610), then a right press | the three anchors at (886, 587), (765, 522), (795, 473); the right press at (700, 600) | `0/3`, `0/4`, `0/5` (TI 50, land, farming at `0/2002`..`0/2004`), `form` 9 and `form_width` −1 each; the ground (2344, 32710) | `group` [3, 4, 5]; `move_to` (2344, 32710), `set_angle` 0, `angle` 0, `orders` 1, `queued` 2, `form` 9, `width` 50, `disembark` 0 |

The nearest other unit of slot 0 on 240 is `0/6`, at (1185, 616), outside the grown rectangle. The box's three are
one type, so the type sort leaves them in index order. They are all workers, so the civilian rule keeps all three.

`INPUT_BOXED`: **6 of 6** (`minted_boxed_at_the_opening_camera`). The right-pressed events, the drag and the right
press mint the boxed script field for field. Before this item it was 0: no box and no group of more than one unit.
`INPUT_RIGHT_PRESSED` stays 5 of 5 and `INPUT_CLICKED` 3 of 3. The rule without a walk is
`minted_a_box_lists_filters_and_forms_as_the_original`: the type sort, the civilian rule both ways, another slot
left out, and the formation's clamp and mean.

**The file** is `~/ron-golden/recordings/item4180-boxed-greatlakes-24000.rcx`, 59,338 bytes, SHA-256
`5d797ddd…3c838` (`BOXED_RCX_BYTES`). It is the right-pressed file with one package added, 31 bytes of payload. The
closing `stamp` goes from 7 to 8 (`the_boxed_minted_packages_round_trip`). The client writes the same bytes.

### 7.3 The playback, and each unit's path target

**run1569**: the click-free lane, `end:MISC,UNITS=3,BUILDS=7`, 300 frames (`docs/RUNS.md`).
`the_original_s_playback_of_the_boxed_file_walks_in_lockstep` gives `BOXED_WALKED`: draws agree on **300 of 300**
frames, count and sequence; **299 records compared whole, none parted**. Seen red first: pinned `(0, 0, 0, 0)`, it
printed `(300, 300, 299, 0)`. §5's and §6's effects hold on it unchanged.

**Each unit's path target, both sides** (`boxed_effects`, on 241, 270 and 299), equal:

| unit | 241 and 270: the move's target | the path's goal | `form`, `form_mod` | 299 |
| --- | --- | --- | --- | --- |
| `0/3` | (2328, 32712) | (2344, 32710), the click | 9, 50 | stands on its goal, no order |
| `0/4` | (2232, 32760) | (2214, 32775) | 9, 50 | stands on its goal, no order |
| `0/5` | (2424, 32568) | (2408, 32580) | 9, 50 | stands on its goal, no order |

Each Citizen goes to its own slot of the mob formation round the click. The move's target is the slot's 48-unit cell
centre, and the path's goal is the slot.

**The value diff** against the right-pressed file's playback, run1568, on the same frames:

| record | field | run1568 | run1569 |
| --- | --- | --- | --- |
| `0/3` on 241 | position | (2808, 31992) | (2794, 32014) |
| `0/3` on 241 | orders | `gather` behind a move to (2424, 32376) | one move to (2328, 32712) |
| `0/3`, `0/4`, `0/5` on 241 | `form_mod` | −1 | 50 |
| `0/4` on 241 | `orders_x`, `orders_y` | (2040, 31992) | (2232, 32760) |
| `0/5` on 241 | `orders_x`, `orders_y` | (1848, 31608) | (2424, 32568) |
| `0/3`, `0/4`, `0/5` on 299 | position | (2424, 32376), (2040, 31992), (1848, 31608), farming | (2344, 32710), (2214, 32775), (2408, 32580) |

Our right-pressed walk is the control (`right_box_effects`): it reads run1568's column.

**Made to fail** (`the_right_pressed_script_against_the_boxed_playback_parts`, `RIGHT_PRESSED_AGAINST_BOXED`): our walk
under the right-pressed file, against run1569, parts first on 241, on `0/3`'s position, (2808, 31992) against
(2794, 32014). 59 of 299 records part, all of them from 241, and the draws part from 240. Seen red first: pinned
`(0, "", "", None, 0)`.

### 7.4 Confidence, and what is not established

**Backed by the playback.** A box of three Citizens moved with `form` 9 and `width` 50 is played by run1569, with
each unit's slot, path goal and formation bytes equal on both sides.

**Backed by the recordings.** The main view's formation fields, and the minimap's (−1, −1), as §7.1's histogram.

**Reading only**, one reader, with the call sites checked; no blind second reading:

- the box's predicates: the 30 px margin, units before buildings, the slot order, the seen test;
- the type sort, and the cap;
- the civilian rule and its pref;
- `get_form_mod_option`'s mean.

**Not established:**

- **A box of more than one type.** The type sort is read, and the recordings' order fits it. No playback carries it.
- **The civilian rule in a playback.** No box with a Scout, a Merchant or a soldier among the workers has been played.
- **A formation other than the mob's.** `form` 0 with soldiers, a width other than 50, and the right drag that
  sets an angle (`Console::on_right_up`'s `set_angle` 1 arm, and the wheel's `drag_form_mod` ±5).
- **The pump drops `form` and `width`.** `rondata::input::group_move_to` passes neither, and `Sim::group_action_move_to`
  takes `max(get_form, 0)` and `get_form_mod_option` as the original does for (−1, −1). These are the values the right
  press mints, so the effect is the same here. A drag-set formation would part (§7.1; parked 4180b).
- ~~**The figure's bounding box.** The anchor stands in for its centre. A unit near the margin can fall either way.~~
  Built from a reading at item 5352: §64.
- **Another slot's units in a box, buildings in a box, shift, ctrl and alt,** and the planes' arm of the width's
  mean.
- ~~**The single unit's main-view fields** (parked 4180a).~~ Played by run1572 (§9).

## 8. An attack on an enemy unit (item 4195)

A soldier is trained and right-pressed on the first enemy our walk shows slot 0. The original plays the file in
lockstep up to the soldier's first blow, and the target's hits are equal on both sides. §6.1's enemy arm is the one
played here: `attack(ox, whom, ignore 0, QUEUE_NEW)`.

### 8.1 The fifth script and its stage 0

**Where an enemy is first seen.** The harness lobby has two players. Slot 1 starts about 37,000 units from slot 0.
Under the boxed script our walk shows slot 1's units to slot 0 on no frame before 6187 (`Sim::world_sees`, the
live sight at the unit's half-cell). On 6187 slot 1's Scout `1/0` (TI 69, land) wanders within 1,465 units of
slot 0's objects. Slot 1's Citizens never leave their base. Slots 8 and 9 are nature, not enemies.

**What a soldier needs.** Slot 0 starts with no Barracks. The Barracks' `PREQ0` is The Art of War, researched at the
Library. Until it is researched, `group_action_build` places nothing.

`rondata::script::attacked()` is the boxed script (§7) with four packages more:

| frame | events, at the opening camera | what the layer reads | the order |
| --- | --- | --- | --- |
| 310 | a press on the Library `0/2005` (1006, 397), then `a` | a building selected | `group` [2005]; `queue_up` 572 (The Art of War), `num` 1 |
| 521 | a press on `0/3` (TI 50) (735, 523), then `b`, then a press at (614, 475) | the ground (1249, 32163) | `group` [3]; `build` 427 at (1249, 32163), `x2`/`y2` the same, `queued` 2 |
| 965 | a press on the Barracks `0/2008` (614, 458), then `s` | a building selected | `group` [2008]; `queue_up` 82 (the Slingers), `num` 1 |
| 6703 | a press on the Slinger `0/7` (TI 82, land) (509, 513), then a right press on `1/0` (1645, 884) | another slot's unit | `group` [7]; `attack` `ox` 0, `whom` 1, `ignore` 0, `queued` 2 |

- The build and the train come ten frames after our walk first allows each. The Barracks is available from 511 and
  finished on 955.
- The drop pixel is the pixel of (1248, 32160), the clear site on a 192-unit grid nearest the builder. Its ground
  under the layer's inverse is (1249, 32163), and `snap_center` puts the site at (1152, 32064).
- 6703 is the first frame our walk shows `1/0` under this script. The first-seen frame moves with the orders' timing:
  with the build and the train issued as soon as allowed it was 5474, and under the boxed script 6187.
- Every anchor is on the 1920×1080 screen at the opening camera, so the script's camera is the client's own.
- Each press lands on its own object. The nearest other anchors are 142, 4, 74 and 17 px away; the 4 px one is the
  Farm `0/2003` beside `0/3`.
- Under the right press, `View::target` finds `1/0` and no other slot's unit within the pick.

~~The keys are ours: `a` and `s` in `TRAIN_KEYS`, `b` in `BUILD_KEYS`.~~ They are the original's: W and G (§41), and
for the Barracks Y then K, the military page and its key (§63; ours' `b` is gone since item 5506, §113.4). The HUD's menu grows to match
(`docs/HUD.md` §2), and its labels name the technology through `BASE_TECHTYPES`.

`INPUT_ATTACKED`: **10 of 10** (`minted_attacked_at_the_opening_camera`, `ATTACK_ANCHORS`, `BARRACKS_DROP`). The boxed
events and these nine mint the attacked script field for field. Before this item it was 0: no file carried an attack.
Seen red: the script's `ignore` set to 1 gave 9 of 10. `INPUT_BOXED` stays 6 of 6.

**The file** is `~/ron-golden/recordings/item4195-attacked-greatlakes-24000.rcx`, 59,404 bytes, SHA-256
`619c27db…bcb2e6` (`ATTACKED_RCX_BYTES`). It is the boxed file with four packages added, and the closing `stamp` goes
from 8 to 12 (`the_attacked_minted_packages_round_trip`). The client writes the same bytes from the orders it minted.

### 8.2 The playback, and the blow

**run1571**: the click-free lane, `end:MISC,UNITS=3,BUILDS=7` with records in the window 6690..6900, to frame 6900
(`docs/RUNS.md`). `the_original_s_playback_of_the_attacked_file_walks_in_lockstep` gives `ATTACKED_WALKED`:

- draws agree on **6,900 of 6,900** frames, count and sequence;
- **210 records compared whole, none parted**, 6690 to 6899 (the window prints no record of 6900).

Seen red first: pinned `(0, 0, 0, 0)`, it printed `(6900, 6900, 210, 0)`.

**The attack's effect, both sides** (`attacked_effects`, on 6703, 6704, 6804, 6805 and 6899), equal:

| frame | `1/0`: position, hits left | `0/7`: position, orders |
| --- | --- | --- |
| 6703 | (6762, 31117), 50 | (1176, 32760), none |
| 6704 | (6731, 31133), 50 | (1202, 32744), `move`, `attack` |
| 6804 | (4320, 32084), 50 | (3104, 31512), `move`, `attack` |
| 6805 | (4320, 32118), **47** | (3135, 31512), `move`, `attack` |
| 6899 | (2130, 33412), 31 | (3463, 31825), `move`, `attack` |

The hits left are `myhits − damage` in the dump and `Unit::health` in ours. Our walk's values were pinned before
the playback was read.

**The value diff** against the boxed script's walk, the control. No playback of the boxed file reaches these
frames: run1569 stops at 300. On 6805 the boxed walk has no `0/7`, and `1/0` stands at (8472, 33213) with 50 hits.

**Made to fail** (`the_boxed_script_against_the_attacked_playback_parts`, `BOXED_AGAINST_ATTACKED`): our walk under the
boxed file, against run1571, parts on every one of the 210 records. The first parting, on 6690, is the Slinger
`0/7`, which that walk never trains. The draws part from 535, while the Barracks' site is under construction. Seen
red first: pinned `(0, "", "", None, 0)`. **Our side perturbed**: with the attack consumed one frame late, on 6704,
the lockstep test turns red. What it printed is in the journal.

### 8.3 Confidence, and what is not established

**Backed by the playback.** These are played by run1571, with the blow's hits equal on both sides:
- §6.1's enemy arm, an `attack` with `ignore` 0 and `QUEUE_NEW` on another slot's unit;
- a `queue_up` of a technology at the Library;
- a `build` of the Barracks;
- a `queue_up` of a soldier.

**Not established:**

- ~~**The right press's fog test.** The dispatch asks `is_seen`, and an unseen enemy is moved to instead. The layer still
  does not test the fog. The script presses only on the frame our walk first shows the Scout.~~ Tested and played
  (§10).
- ~~**A Scout or another unit with no attack, selected** (parked 4179b, then item 4194's). Its right press would read as
  `follow` (§9.4).~~ Its follow is played (§10).
- **An enemy building, an ally, and a target the soldier cannot reach.**
- **The record of 6900.** The window ends one record short of the take's last frame.
- **The original's hotkeys and menu.** The keys `a`, `s` and `b` are ours.

## 9. One unit's press, as the main view mints it (item 4194)

A right press on the ground mints the selection's formation for one unit as it does for many. The −1/−1 that every
script before this one carries for its single move is the minimap's arm, not the main view's.

### 9.1 The two arms

- **The main view.** A right button going down with a selection writes `drag_form = max(GroupData::get_form, 0)` and
  `drag_form_mod = get_form_mod_option` (`Console::down@007cd8f0`, §7.1). `Console::execute_at_cursor@007c6630`'s
  ground arm hands both to `issue_move_to` as `form` and `width`. Nothing in that path tests the selection's size.
  For one member, `get_form` is its own `UnitData +0xaa`, and `get_form_mod_option` is its own `+0xab`, or 50 when
  that is −1.
- **The minimap.** `WorldMap::on_right_up@008c7050` takes the world point the minimap names. It holds that point
  inside the map (`0 ≤ x < worldc +0x18 · 0xc0`, the same in `y`) and asks `Group::can_activate`. When
  `count(COUNT_DOMAIN, 4)` is 0 (a domain this item did not name) it issues `issue_move_to(…, MOVE_TO, -1, -1, 0)`, or `ATTACK_TO` with
  ctrl held.

**The bytes on the press's frame.** run1563a's `UNITDATA` prints `form 0` and `form_mod -1` for the Scout `0/0` on 29.
So the main view's move carries `form` 0 and `width` 50 (`script::SCOUT_FORM`, `SCOUT_WIDTH`).

**Ours.** The layer's `Event::RightPress` on the ground always mints `View::formation`. `Event::MapRightPress`
carries a world point and mints −1/−1, bounded by `View::map_extent`. The event carries the point rather than a pixel;
since item 4581 the window sends it from a press on the drawn minimap (`docs/RENDERER.md` §3.32).

### 9.2 The scripts, and the counts

**The main view's clicked script** is `rondata::script::clicked_main_view()`: `clicked()` (§5) with the move's
`form`/`width` (0, 50). It stands beside `clicked()` and changes nothing else.

| frame | events | the order |
| --- | --- | --- |
| 30 | a press on the Scout at (1006, 629), then a right press at (1384, 862) on the main view | `group` [0]; `move_to` (5883, 31896), `orders` 1, `queued` 2, **`form` 0, `width` 50** |
| 60, 90 | §5's | §5's |

`INPUT_CLICKED`: **3 of 3**, now counted against this script (`minted_clicked_at_the_opening_camera`). The old
clicked script counts **2 of 3** against the same events (`INPUT_CLICKED_MINIMAP_ON_MAIN`): the move parts on
`form`/`width` alone. That was "fails today": the layer minted −1/−1 for one unit. Seen red: `SCOUT_WIDTH` set to 49
gave 2 of 3.

**The played files keep their counts.** The test lists for the earlier scripts send the Scout's move as the
minimap's press, at the ground stage 0's inverse names under the event's camera: (5880, 31896) under the closer
camera, and (5883, 31896) under the opening one. `INPUT_MINTED` 3 of 3, `INPUT_MINTED_OPENING` 1 of 3 with
`(30, 3, 0)`, `(90, 2, 4)`, `INPUT_RIGHT_PRESSED` 5 of 5, `INPUT_BOXED` 6 of 6 and §8's `INPUT_ATTACKED` 10 of 10 are unchanged. The HUD's
`HUD_BUTTONS` 2 of 2 is unchanged too, and every file those tests write is still byte for byte the file the original
played. The same test asserts that the minimap's list mints `clicked()` whole and writes the played clicked file.

**The file** is `~/ron-golden/recordings/item4194-clicked-main-view-greatlakes-24000.rcx`, 59,278 bytes, SHA-256
`7a8bffce…5f864d` (`CLICKED_MAIN_RCX_BYTES`). It parts from the clicked file in the move's package alone
(`the_clicked_main_view_minted_packages_round_trip`). The client writes the same bytes from the orders it minted.

### 9.3 The playback, and each order's effect

**run1572**: the click-free lane, `end:MISC,UNITS=3,BUILDS=7`, 300 frames (`docs/RUNS.md`).
`the_original_s_playback_of_the_main_view_clicked_file_walks_in_lockstep` gives `CLICKED_MAIN_WALKED`. The draws
agree on **300 of 300** frames, count and sequence, and **299 records are compared whole, with none parted**. Seen
red: pinned `(0, 0, 0, 0)`. Each order's effect is equal on both sides on 31, 61, 91 and 299, and it is §5's
(`clicked_effects`):

- the Scout at (3514, 31896), (4534, 31896) and (5554, 31896), and on (5883, 31896) on 299;
- the Village's queue `[50]` on 61 and 91;
- the site `0/2007` at (3456, 29760) from 91;
- the builder's `move`, `build`, then `gather`.

**The Scout's formation bytes, both sides** (`the_main_view_s_scout_holds_the_move_s_formation_on_both_sides`,
`SCOUT_FORM`):

| frame | run1572 `form`, `form_mod` | our walk `form`, `form_width` |
| --- | --- | --- |
| 29 | 0, −1 | 0, −1 |
| 31 | 0, 50 | 0, 50 |
| 101 | 0, 50 | 0, 50 |
| 299 | 0, 50 | 0, 50 |

Seen red: pinned −1 on every frame.

**The value diff against run1563a**, the minimap's −1/−1, is **none**. The two dumps differ only in three wall-clock
lines before frame 0: two `SYNCPOINT` timings and `Sys Memory`. On frame 31 run1563a's Scout prints `form 0`,
`form_mod 50`, and so does run1572's. Its `MOVEORDER` `x` reads 5880 in both. So the original fills an unset
`width` with what the main view would have sent, and our walk's `Sim::group_action_move_to` does the same (§7.4).

**Made to fail** (`the_minimap_s_clicked_file_against_the_main_view_playback`). The played clicked file against
run1572 parts **nowhere**: 299 records, none parted, and no draw parts. Seen red: pinned to part on 31. The first
script's file, three units off on the move, parts against run1572 exactly as it parts against run1563a: frame 31, the
Scout's path target (5880, 31896) against (5883, 31896) (`FIRST_AGAINST_CLICKED`). So this take can fail. It does
not tell the two clicked files apart because their state is the same.

### 9.4 Confidence, and what is not established

**Backed by the playback.** One unit moved with the main view's (0, 50) is played by run1572, in lockstep for 300
frames, with each effect and the formation bytes equal on both sides.

**Reading only**, one reader, with the call sites checked:

- the minimap's bound and its `can_activate` test;
- its other arm, for `count(COUNT_DOMAIN, 4)` nonzero, which this item did not read;
- that nothing on the main view's path tests the selection's size.

**Not established:**

- ~~**A Scout on an enemy draws `follow`, and an ally `guard`** (parked, second).~~ Read to the end, the member's
  test named by the PDB, and the follow played: §10. The dispatch's arm for a selection
  none of whose members can attack is read as far as `GroupData::count(COUNT_ATTACK)`. A seen unit under the cursor
  draws `GroupOut::issue_guard` when it is an ally's, and `issue_follow@00708980` otherwise. `COUNT_ATTACK` counts the
  members whose type's `+0x1e8` is nonzero and whose vtable slot `+0xe8` answers nonzero. The export names neither:
  the type's field prints as padding, and COMDAT folding names the slot `is_captain`. The layer still mints an attack.
  No take can play it here: the harness lobby shows slot 0 no enemy until frame 6703 (item 4195).
- ~~**The minimap's pixel.** Its transform from a minimap pixel to the world is not read, and the client draws no
  minimap.~~ Read off run1564's packet and drawn: `docs/RENDERER.md` §3.32 (item 4581). The window sends
  `Event::MapRightPress` from a press on the quad at `minimap::to_world`'s point, the minimap's camera's since item 5557
  (§127).
- **A one-unit `form` other than 0**, and a member whose `form_mod` is set. Neither is played.

## 10. A press that follows, and the fog's press (item 4202)

A Scout cannot attack. Its right press on an enemy unit mints `follow`, not `attack`. A right press on an enemy the
fog hides names no object at all: it is a move to the ground under the cursor. Both are minted on the attacked script
(§8), one frame either side of the Slinger's attack.

### 10.1 What the dispatch reads

`Console::execute_at_cursor@007c6630`, the same no-modifier path as §6.1. The member names come from the PDB's type
stream (`llvm-pdbutil dump --types`), not from the code around them:

- **`COUNT_ATTACK`** (`GroupData::count@00711720`) counts a member whose type's `+0x1e8` is nonzero and whose
  `ObjectData` vslot `+0xe8` answers yes. The type record names `+0x1e8` `attack` (`docs/ORDERS.md`). `ObjectData`'s
  field list names vftable offset 232 `is_captain`, `public intro virtual`. The export calls the slot `is_captain`
  too, and the record settles it. The count's other arm is a `TRANSPORTBARGE` (0x140) on the map whose `+0x28`
  object is such a member.
- **The arm for a selection with `COUNT_ATTACK` 0.** The dispatch reaches `LAB_007c98d3` past the gather,
  air-garrison and air arms, which a Scout does not enter. Before that, the Scout's own arm (`COUNT_TYPE` 0x45,
  `SCOUT`) looks under the cursor for one of the player's own objects that is infiltrated (vslot `+0xdc`) and casts
  `COUNTERINTEL` on it. An enemy unit is not the player's own, so it falls through. Then the spy arm (0x3a) and the
  trade arms (0x3b, 0x13e) are skipped. Last comes `find_target(SEARCH_ALL, units, FILTER_ALL)`: a unit found there
  draws `GroupOut::issue_guard(ox, whom, QUEUE_NEW)` if `LeaderData::is_ally` answers yes, and
  `issue_follow(ox, whom, QUEUE_NEW)` otherwise. `is_ally` answers yes for the player itself (`param == who`).
- **The same arm for a selection that can attack.** It is reached when the attack's search finds nothing, or finds
  an ally: `is_over_enemy`, then `find_target(SEARCH_NON_FRIENDLY)`, and an object that is neither enemy nor ally
  sets `local_54`, which skips it. So for any selection, a press on one's own unit is a `guard`.
- **The fog.** `Console::find_target_daemon@007c5930` takes an object only if it answers `is_seen(console->who, 0)`
  (`SubObjectData` vslot `+0x48`). Its field list names vftable offset 72 `is_seen`, `public intro virtual`. The
  only exceptions are an observer's flags and the semaphore's `0x42`. So every `find_target` above passes over what
  the fog hides. The press then reaches the dispatch's ground arm, `issue_move_to(drag_x2, drag_y2, QUEUE_NEW, 0, 0,
  MOVE_TO, drag_form, drag_form_mod, 0)`. The attack arm also asks `is_seen` (`+0x48`) of what it found, and sends a
  move with the same fields when the object is unseen. Either way the order is the ground's.

**Ours.** The scene carries both answers, as reads that change no state (`sim::observe`):
- `UnitScene::seen` is `Sim::target_seen_by`, the port of `UnitData::is_seen`.
- `BuildingScene::seen` is `Sim::build_is_seen`.
- `UnitScene::attacks` is `captain && unit_types[ty].combat.attack != 0`.

`View::target` takes only seen objects. After another slot's buildings it looks at the slot's own units
(`Hit::Friend`). `View::attacks` is `COUNT_ATTACK` as far as nonzero. `Input::on_object`:
- an enemy unit or building, with a member that attacks: `attack`, as before;
- an enemy unit, with none: `follow`;
- one's own unit: `guard`;
- an enemy building, with none: falls to the ground move. **Ours**: the arms past the follow are not read.

The client and the tests build the layer's scene for the issuing slot (`scene(Some(player))`).

### 10.2 The followed script, and the count

`rondata::script::followed()` is `attacked()` with two packages more (a file holds one package a frame):

| frame | events, at the opening camera | what the layer reads | the order |
| --- | --- | --- | --- |
| 6702 | a press on the Scout `0/0` (1384, 862), then a right press on `1/0` (1652, 882) | `1/0` unseen: nothing; the ground (6792, 31100) | `group` [0]; `move_to` (6792, 31100), `orders` 1, `queued` 2, `form` 0, `width` 50 |
| 6703 | §8's | §8's | §8's attack |
| 6704 | a press on the Scout (1399, 860), then a right press on `1/0` (1637, 883) | another slot's unit, seen; the Scout (TI 69) has no attack | `group` [0]; `follow` `ox` 0, `whom` 1, `queued` 2 |

- 6702 is the last frame our walk hides `1/0` from slot 0. It stands at (6792, 31099), and nothing else is within
  120 px. With the fog press in, `1/0` still stands at (6762, 31117) on 6703 and is first seen there, so §8's frames
  hold (parked 4195a's chaos did not bite).
- The stage 0 test lights the same scene (every `seen` set) and checks that the same pixel then draws the follow. So
  on 6702 the fog test, and nothing else, makes the move.

`INPUT_FOLLOWED`: **12 of 12** (`minted_followed_at_the_opening_camera`, `FOLLOW_ANCHORS`). Before this item it was
**10**: seen red with the fog filter and `COUNT_ATTACK` both taken out, the layer minted `attack` on 6702 and on 6704.
`INPUT_ATTACKED` stays 10 of 10, and every earlier count is unchanged.

**The file** is `~/ron-golden/recordings/item4202-followed-greatlakes-24000.rcx`, 59,435 bytes, SHA-256
`7d0f8302…2048b4` (`FOLLOWED_RCX_BYTES`). It is the attacked file with two packages added. The attack's package moves
up one stamp, and the closing `stamp` goes from 12 to 14 (`the_followed_minted_packages_round_trip`). The client
writes the same bytes from the orders it minted.

**The pump** takes `follow` and `guard` through `rondata::input::group_follow` and `group_guard`, the golden
harness's entries (`docs/GOLDEN.md` §19, §20). Before this item it dropped them as unmapped.

### 10.3 The playback, and each order's effect

**run1573**: the click-free lane. It is run1571's take with the followed file: `end:MISC,UNITS=3,BUILDS=7`, records
in the window 6690..6900, to frame 6900 (`docs/RUNS.md`).
`the_original_s_playback_of_the_followed_file_walks_in_lockstep` gives `FOLLOWED_WALKED`:

- draws agree on **6,900 of 6,900** frames, count and sequence;
- **210 records compared whole, none parted**.

Seen red first: pinned `(0, 0, 0, 0)`, it printed `(6900, 6900, 210, 0)`.

**Each order's effect, both sides** (`followed_effects`), equal on every frame. Our walk's values were pinned before
run1573 was read.

| frame | `1/0`: position, hits | `0/7`: position, orders | `0/0` the Scout: position, orders |
| --- | --- | --- | --- |
| 6702 | (6792, 31099), 50 | (1176, 32760), none | (5883, 31896), none |
| 6703 | (6762, 31117), 50 | (1176, 32760), none | (5908, 31874), `move` |
| 6704 | (6731, 31133), 50 | (1202, 32744), `move`, `attack` | (5933, 31852), `move` |
| 6705 | (6700, 31148), 50 | (1228, 32729), `move`, `attack` | (5959, 31831), `move`, `follow` |
| 6805 | (4320, 32118), **47** | (3135, 31512), `move`, `attack` | (4506, 31571), `move`, `follow` |
| 6899 | (2122, 32090), 31 | (3240, 31944), `attack` | (2641, 32500), `move`, `follow` |

**The value diff against run1571**, the attacked file's playback:
- The fog press moves the Scout from 6703. Under the attacked file it stands idle at (5883, 31896).
- The blow is the same, on 6805, 50 to 47.
- On 6899 the two walks part. `1/0` is at (2122, 32090) on run1573 and at (2130, 33412) on run1571. The Slinger holds
  `attack` alone at (3240, 31944) on run1573, and `move`, `attack` at (3463, 31825) on run1571.

**Made to fail** (`the_attacked_script_against_the_followed_playback_parts`, `ATTACKED_AGAINST_FOLLOWED`): our walk
under the attacked file, against run1573.
- It parts first on 6703, the frame after the fog press, at the Scout: ours idle at (5883, 31896), theirs at
  (5908, 31874) with one order.
- 197 of 210 records part, and the draws part from 6725.

Seen red first: pinned `(0, "", "", None, 0)`.

### 10.4 Confidence, and what is not established

**Backed by the playback.** run1573 plays these, each with its effect equal on both sides:
- the follow arm of a selection with `COUNT_ATTACK` 0, on another slot's seen unit;
- the fog's press: a right press on an enemy the fog hides, minted as the ground's `move_to` in the Scout's own
  formation.

The count's red shows that both turn on the new tests. It is (12, 10) with the fog filter and `COUNT_ATTACK` taken
out.

**Reading only**, one reader, with the call sites and the PDB's records checked:
- that the playback could not tell the fog press's `move_to` from any other: the file is the layer's order, played.
  That the original's own dispatch would have issued it rests on `find_target_daemon`'s `is_seen` admission.
- the guard arm, on one's own unit or an ally's;
- the Scout's counter-intelligence arm on an infiltrated object of one's own;
- that the gather, air-garrison and air arms do not take a Scout's press.

No blind second reading was made of these.

**Ours, not the original's:**
- an enemy building under a press by a selection with no attack falls to the ground move. The arms past the follow
  (`local_38`'s allied search, and on) are not read.

**Not established:**

- **The `TRANSPORTBARGE` arm of `COUNT_ATTACK`.** The scene does not carry what a barge holds.
- **The counter-intelligence spell.** It is not minted: the layer has no spell order.
- **A guard played.** No take carries one. The layer mints it for a press on one's own unit (`Hit::Friend`).
- **Allies.** The layer still names an owner, not an alliance: every other slot is an enemy, so it never draws the
  follow arm's `guard` on another slot.
- **A target the fog hides behind an observer's flags** (`find_target_daemon`'s `0x42` and player-flag arms). The
  layer takes the issuing slot's own sight.
- **`UnitData::is_seen`'s two `unit_masks` bits.** These are `0x800` and `0x1000`, which `Sim::target_seen_by` does
  not carry (`docs/VISION.md`).

## 11. The kinds a game carries, and the layer's share of them (item 4249)

*Item 4249, 2026-11-14. The score is the input track's census: of the order kinds the recordings on disk carry, the
kinds this layer mints, with each kind's share of the orders. A game a person can play is one whose orders the layer
can make; this is how far it is from one.*

### 11.1 The census

The corpus is `recgame`'s (`docs/RECGAME.md` §8): the 49 recordings in the bottle's `Logs\` and the 2017 sample, 50
files. Every package of every file decodes. An order is a command `rondata::input::is_input` keeps: everything but
`camera`, `player_speed` and `check_sums`. They are counted by `Command::name` (`rondata::input::kinds`), and pinned
as `rondata::input::KINDS_ON_DISK`, checked against the disk by `the_order_kinds_on_disk`.

**`INPUT_KINDS`: 20 of 26 kinds, 2,365 of 2,429 orders (97.4 %).** It was 8 of 26 and 1,879 (77.3 %) when the census
was first taken, 9 and 2,056 (84.6 %) once the rally point (§11.2) was minted, 10 and 2,216 (91.2 %) once the chat
(§12) was, 11 and 2,240 (92.2 %) once the pause (§13) was, 13 and 2,286 (94.1 %) once the market's sale and purchase (§16) were, 14 and 2,306 (94.9 %) once the city's gather (§17) was, 15 and 2,323 (95.6 %) once the craft button's spell (§18) was, which no playback has carried, 16 and 2,336 (96.1 %) once the queue button's cancel (§19) was, 17 and 2,346 (96.5 %) once the city's name (§21) was, 18 and 2,354 (96.9 %) once the hot key (§22) was, 19 and 2,360 (97.1 %) once the garrison (§23) was, and is 20 since the buildmask (§24). The kinds the layer mints are `input::MINTS`, held to the
`Command::` values the layer's own source builds by `the_layer_mints_what_it_says`. The count is
`input_kinds_of_the_recordings_on_disk`.

| kind | orders | share | minted |
| --- | ---: | ---: | --- |
| `group` | 1,059 | 43.5 % | yes |
| `move_to` | 396 | 16.3 % | yes |
| `queue_up` | 264 | 10.8 % | yes |
| `gather_point` | 177 | 7.2 % | yes (§11.2) |
| `chat` | 160 | 6.5 % | yes (§12) |
| `attack` | 80 | 3.2 % | yes |
| `leader_options` | 50 | 2.0 % | |
| `build` | 31 | 1.2 % | yes |
| `sell` | 28 | 1.1 % | yes (§16) |
| `swarm_around` | 28 | 1.1 % | yes |
| `pause` | 24 | 0.9 % | yes (§13) |
| `city_gather` | 20 | 0.8 % | yes (§17) |
| `buy` | 18 | 0.7 % | yes (§16) |
| `spell` | 17 | 0.6 % | §18 (the button's 6; the right press's 11 are not minted) |
| `unqueue` | 13 | 0.5 % | yes (§19) |
| `gather` | 11 | 0.4 % | yes |
| `guard` | 10 | 0.4 % | yes |
| `rename_city` | 10 | 0.4 % | yes (§21) |
| `hotkey` | 8 | 0.3 % | yes (§22) |
| `garrison` | 6 | 0.2 % | yes (§23) |
| `buildmask` | 5 | 0.2 % | yes (§24) |
| `cheat_ai_toggle` | 4 | 0.1 % | yes (§28) |
| `come_out` | 4 | 0.1 % | yes (§26) |
| `stance` | 4 | 0.1 % | yes (§27) |
| `disband` | 1 | 0.0 % | yes (§29) |
| `unitmask` | 1 | 0.0 % | |

The shares are cut to the tenth, not rounded.

**Where the orders come from.** Twelve of the 50 files carry anything past `leader_options`. The 2017 sample
(`seifer008 - Toughest AI 4 v 1`, 21,044 frames) carries 2,104 of the 2,429 orders and 22 of the 26 kinds. The other
eleven are the bottle's captures of 2026-08-20 to 08-26, months before any file of ours was minted
(item 4058's, in November), so no order in the census is one this layer made. In lockstep only real input travels, so the AI
players' orders are in no file.

**What the census counts and what it does not.**
- `follow` is minted (§10) and carried by no file, so it is in `MINTS` but not in the 8.
- `guard` is counted as minted, though no take has played one (§10.4).
- `leader_options` is the lobby's, one a file: every file of ours carries it through `recgame::minted_packages`, and
  the layer does not mint it.
- `chat` in the bottle's captures is the cheat console's line (`rondata::input`'s `Chat` arm), all 160 of them;
  `cheat_ai_toggle` is a capture driver's.

**The first kind taken by share was `gather_point`**, 177 orders: a building's rally point. Of them 153 carry `action`
0 and `add_to_end` 0, 12 carry `action` 3, 9 `action` 1 and 3 `action` 2. The layer mints the first form (§11.2).
The next kind by share was `chat`, 160 orders (§12); after it come `leader_options` (the lobby's), `sell` 28,
`pause` 24, `city_gather` 20 and `buy` 18.

### 11.2 A building's rally point (item 4249)

**What the dispatch issues.** With a building selected, `Console::execute_at_cursor@007c6630` reaches its gather arm
when `GroupData::count(COUNT_GATHER_POINT)` is nonzero. It then looks twice: `find_target(SEARCH_ALL, …,
FILTER_ALL)`, then `find_target(SEARCH_FRIENDLY, …)`. When neither finds an object, it calls
`GroupOut::issue_gather_point(drag_x2, drag_y2, 0, shift)`, and `CommandManager::issue_gather_point@00941b20` adds the
group and command `0x16`: `gather_point(x, y, action 0, add_to_end)`. A plain press has no modifier held, so
`add_to_end` is 0. That is the form of 153 of the 177 recorded rally points (§11.1).

`COUNT_GATHER_POINT` (`GroupData::count@00711720`, arm 23) admits a member that is a building with any of:
- a garrison limit;
- `BuildTypeData::is_training_building`;
- one of a chain of type abilities.

**What the layer does.**
- `View::takes_gather_point` reads the training arm alone. It uses `BuildingScene::trains`, a read the scene door
  gained (`crates/sim/src/observe.rs`, `cities::build::is_training_building`); nothing the simulation computes
  changes.
- `View::names_object` stands in for the two looks: any seen object of any slot within `PICK_RADIUS`.
- A right press with such a building selected, and nothing under the cursor, mints `gather_point` at
  `ground_at`'s point, `action` 0 and `add_to_end` 0.
- On an object it mints nothing.

**The script.** `rondata::script::gathered` is the followed script (§10) and two packages more:
- on `GATHER_FRAME` 6706, the capital `0/2000` given a rally point at `GATHER_AT` (4306, 31001);
- on `GATHER_TRAIN_FRAME` 6708, the capital's Citizen.

**Stage 0.** On 6706 at the opening camera, the capital stands at (3168, 30816), `z` 536, pixel (1127, 521); it
trains. The ground pixel (1277, 611) names no object, and the layer's inverse takes it to (4306, 31001). A first point
chosen nearer, (3600, 31400), fell on the capital's own footprint. There `action_gather_point` stores (−1, −1), the
"inside" arm, and the Citizen stays in the building. The point was moved out.

**The count.** `INPUT_GATHERED`: **14 of 14**. The followed events and three more (a press on the capital, the right
press, the key `c`) mint the gathered script field for field (`minted_gathered_at_the_opening_camera`). The file
written from them is the gathered file. Seen red with the building arm minting nothing, as the layer did before: 13
orders, 12 whole in place.

**The file.** `~/ron-golden/recordings/item4249-gathered-greatlakes-24000.rcx`, 59,459 bytes, SHA-256
`d419163f…179ae01`. It is the followed file plus the two packages, and the closing stamp goes from 14 to 16
(`the_gathered_minted_packages_round_trip`).

**The playback** (run1598, `docs/RUNS.md`): draws agree on 7,000 of 7,000 frames, count and sequence. 300 records
(6700..6999) are compared whole, none parted (`GATHERED_WALKED`).

**Each order's effect, equal on both sides** (`gathered_effects`, pinned from our walk before run1598 was read):

| frame | the capital's gather list | the Citizen `0/10` |
| --- | --- | --- |
| 6706 | empty | not on the map |
| 6707 | (4306, 31001, 0) | not on the map |
| 6709 | (4306, 31001, 0) | queued; not on the map |
| 6814 | (4306, 31001, 0) | (4008, 31320), `move` |
| 6832 | (4306, 31001, 0) | (4296, 30984), idle at the point |
| 6999 | (4306, 31001, 0) | (4271, 30624), `move`, `gather` |

**The value diff against run1573**, the followed file's playback: there the capital's gather list is empty through
6899 and no `0/10` stands on the map. **Made to fail:** the followed file walked against run1598 parts first on 6707
at the capital's `gather_len`, ours 0 and theirs 1. 293 of 300 records part, and the draws part from 6813, the
Citizen's coming out (`FOLLOWED_AGAINST_GATHERED`).

### 11.3 Confidence, and what is not established

**Backed by the playback.** run1598 plays a rally point minted from a right press on bare ground, and a Citizen trained
after it walks to it, with every effect equal on both sides.

**Reading only**, one reader, no blind second reading:
- the gather arm's gate and its two looks;
- `add_to_end` as the shift's;
- `COUNT_GATHER_POINT`'s arms.

**Ours, not the original's:**
- `takes_gather_point` reads the training arm alone;
- `names_object` is the nearest-anchor look, not `find_target`'s.

**Not established:**
- ~~**A rally point on an object**: `action` 1 and 2 (the arm by `LeaderData::is_enemy`) and 3 (a friendly target, the
  second look). The layer mints nothing there. Recorded: 9, 3 and 12 orders.~~ The layer's since item 4301 (§11.4):
  the 24 heads minted byte for byte from a scene holding the object each names.
- **The shift-held rally point** (`add_to_end` 1). No recording carries one.
- **A garrisonable building that does not train**, and the type-ability arms of the count.
- **The capital's snap** to a Woodcutter or Mine under the point (`action_gather_point`'s Village arm). The point here
  is bare ground.


### 11.4 A rally point on an object (item 4301)

*Item 4301, 2026-11-16. The score: `INPUT_WHOLE_ORDERS` missed 118 → 70. §30.2's largest arm was the 48 orders of a
gather point on an object. The first act was their census against the right press's issuer, with the stop "an action
whose issuer is not the right press". It was not reached.*

**The census** (`gather_points_on_an_object_on_disk`, `GATHER_POINTS_ON_AN_OBJECT`):
- 24 packages, every one in the 2017 sample, slot 3's on play 0, each the `gather_point` and its `group` alone. So
  none is a two-issue turn's (item 4302).
- By action: 1 nine times, 2 three times, 3 twelve times.
- Actions 1 and 2 carry a world point, each a building's position. Action 3 carries `(x, 3)` with `x` one of 27, 69,
  137 or 139: a unit index and the issuer's slot.

**The reading.** All three actions come from one arm, `Console::execute_at_cursor@007c6630`'s gather arm (§11.2). It
runs with a selection whose `COUNT_GATHER_POINT` is nonzero, and in this order:
- **First look**: `find_target(SEARCH_INDEX_SEARCH_ALL, 2, FILTER_ALL)`, a building (kind 2) of any slot. It sees
  only what `find_target_daemon`'s `is_seen` admits. On a hit:
  - *refused* (`S_INVALID_ORDER`) when the building `is(0x1a4)` (the University), is the console's own, is
    `is_active` (vslot `+0x4c`), and the selection counts a `VILLAGE` (`COUNT_TYPE 0x19e`). The `is` argument is
    `push 0x1a4` at `0x7c7269` in the listing; the decompile drops it.
  - *refused* when the building is a member of the selection (`GroupData::member`), unless the profile's `prefs` has
    `0x2` or `0x200` (`0x7c736c`). The fresh profile has neither.
  - *otherwise* `issue_gather_point(x, y, 1 + is_enemy(console->who, owner), mods)`. The point is the building's
    `+0x10`/`+0x14`, each with `^ 0x63637` taken off.
- **Second look**, when the first finds nothing: `find_target(SEARCH_FRIENDLY, 1, …)`, a unit (kind 1). The PDB's
  `SearchIndex` has `SEARCH_FRIENDLY` = 1, and `Search::valid_search` case 1 admits the slot itself and nothing else.
  On a hit: `issue_gather_point(get_captain(), slot, 3, mods)`. `get_captain` is vslot `+0xe4`, named by the vtable
  export. The sim already reads an action-3 point as `(o, who)` naming a captain (`Build::replace_gather`, item 3989).
- **Otherwise** the ground (§11.2).

`mods` is the same on every arm: ctrl or shift. The listing's `-0x2c(%ebp)` and `-0x48(%ebp)` are both
`GetKeyState(0x11)`, and `-0x3c` is `0x10`. The decompile's `local_30` in the object arm is ctrl's byte.

**What the layer does** (`crates/client/src/input.rs`):
- `View::gather_target` makes the two looks, each the nearest anchor within `PICK_RADIUS`.
- `View::selects_city` is the `VILLAGE` count.
- `Event::RightPress`'s building arm mints in the reading's order, with its two refusals, and falls to the ground.
- **A press on an enemy unit now names the ground** (action 0). Before, the layer read any object as the first look
  and minted nothing.
- `names_object` stays for the trader's drag (§34) alone.

The scene door gained three reads (`crates/sim/src/observe.rs`; nothing the simulation computes changes):
- `UnitScene::captain`, `combat::State::captain`;
- `BuildingScene::university`, `building_is(University)`;
- `LeaderScene::enemies`, the slots `Sim::is_enemy` answers yes for.

**The count.** `GATHER_POINTS_MINTED` **24 of 24**. For each recorded head the scene holds the object it names, and a
press on that object's anchor mints the head byte for byte:
- for actions 1 and 2, a building at the recorded point, the issuer's own or an enemy's;
- for action 3, a unit of the issuer's whose captain is the recorded `x`.

The layer is seated on the slot, as every census mint is, and the group is not compared. **Seen red:** with the
action-3 arm minting the pressed unit's own `o` (900), 12 of 24. `minted_a_gather_point_on_an_object_as_the_original`
holds the arm's edges: an own, an enemy's and a peaceful building (1, 2, 1), shift and ctrl, an own unit (3) and an
enemy unit (the ground), a building over a unit, the selected building with and without `prefs & 0x202`, and the
University three ways.

**The census verdict.** `gather_point` actions 0 to 2, and 3 with `y` the recording's `who`, are of the layer's form.
`INPUT_WHOLE_ORDERS` **927 shown, 1,432 form, 70 missed** of 2,429 (from 1,384 and 118). `INPUT_WHOLE` holds at 42
of 50: the 2017 sample still misses the other three arms.

**Backed by the disk:** the census and the 24 heads. **Reading only**, one reader, no blind second reading. No score
rests on these beyond the form verdict:
- the two looks' kinds;
- the refusals;
- `get_captain` as the point's `x`.

**Ours, not the original's:**
- `gather_target`'s nearest-anchor looks, not `find_target`'s box;
- a scene with no leader record for the issuer answers "not an enemy";
- the census seats the layer on the slot, where the original's `player` is the play.

**Not established:**
- **No playback.** Nothing minted here has been played by the original. The 24 are the 2017 sample's. A playback
  needs a minted game with a building and an object under the press, and the item booked no capture.
- **Which object** each recorded head named. The sample is not walked, so an action-1 point could be the issuer's
  own building or a neutral one, and an action-3 `x` names a captain without its type.
- **The shift-held arms**: no recording carries one on an object.


## 12. A chat, from the entry line (item 4250)

*Item 4250, 2026-11-14. The next kind by share after the rally point (§11.1) is `chat`, 160 orders, and it needs a part
of the HUD that did not exist: a line to type into. The score is `INPUT_KINDS`.*

### 12.1 What the chat box issues

The reading is one reader's, from the decompile; nothing here has had a blind second reading.

- **The box.** `Options::exec@007188c0` opens it with `ChatBox::exec(special_flags)`: 0 for the plain chat key, 1, 2 and
  3 for chat to all, to allies and to enemies. `ChatBox::exec@0093cf80` limits the edit box to `0x80` characters.
  `docs/ORACLE.md` already drives it with Return.
- **The send.** `ChatBox::on_modal_end@0093d560` takes the line when the box closes with `result` 0:
  - A line that begins with the cheat string (`get_cheat_string@00497c00`; the install's `CHEAT `, compared without case
    over its length by `String::ignore`) goes, in a solo game, to `CommandManager::issue_chat(who, line, 0, 0, 1 << who)`.
  - A line that begins with `@` takes `special_flags` 5.
  - Any other line goes to `LeaderOut::issue_chat@006d2c50` with the box's `special_flags`.
- **The plain box** (`LeaderOut::issue_chat`, `special_flags` 0, the options not in diplomacy's negotiate mode):
  - A first character `*` or `!`, `;`, `:` or `@` picks the targeted arms 1, 2, 3 and 5. They prefix localised strings.
  - `taunt` is `Taunts::check_for_order@009809d0`: the line's leading integer, matched against the taunts' indices, and
    −1 when none matches or the match has no order. The install's taunts are numbered from 1, so a line that does not
    begin with a digit converts to 0 and gives −1.
  - `taunt_num` is the line's number when it is shorter than four characters and names a taunt, else 0.
  - **The recipients** (`bits`): the slot itself, and every live leader (`leader_flags & 1`) whose `chat_status` toward
    the slot is 0. `Game::init_teams` leaves 0 on every seated slot of a game that is not cooperative (`docs/CHECKSUM.md`).
  - With fewer than three nations the text is sent unchanged; with more, a localised prefix goes before it.
- **The command.** `CommandManager::issue_chat@00942b10`, in a game that is not networked, trims the spaces at both ends
  and adds `chat(bits, taunt, taunt_num, text)` to the local package, or nothing when the line is left empty. Every
  recorded chat's package holds the chat alone, beside the frame's `camera` and `player_speed`.
- **Its effect.** `CommandPackage::process_chat@009454f0` hands the line to each recipient: `Leader::receive_chat`, which
  displays it (`LeaderOut::display_chat`, for the console's slot alone), and `Leader::receive_taunt` when `taunt` is not
  −1. A cheat line goes to `ConsoleWin::parse_cmd`. **A plain line writes nothing the simulation keeps.**

### 12.2 What the layer does

- **The entry line** is `Input::line`: Return opens it (`Event::Enter`). While it is open every typed key goes to it,
  Backspace takes a character, and Escape closes it and sends nothing. Return sends it (`Input::chat`). The HUD draws it
  above the menu's row as `SAY: ` and the text (`hud::line_text`, `hud::line_rect`).
- **The cheat arm**: `bits` the slot's own, `taunt` 0, `taunt_num` 0, the line trimmed.
- **The plain arm**: `bits` the slot and every leader the scene carries, `taunt` −1, `taunt_num` 0, the line trimmed.
- **What it mints nothing for**: a targeting first character, a game of three nations or more, a line whose trimmed form
  begins with a digit or a sign, and an empty line.

**`INPUT_CHEATED`: 160 of 160.** Every chat the recordings on disk carry is a cheat line, the original's own mint. Each
one's text, typed into the line by its own slot on its own frame, mints its command field for field
(`minted_cheat_lines_equal_the_recordings`). Seen red with the cheat arm taken out: 0 of 160, each parting at `taunt`,
ours −1 and theirs 0.

### 12.3 The chatted script, the count and the playback

**The script.** `rondata::script::chatted` is the gathered script (§11.2) and one package more: on `CHAT_FRAME` 6710,
`chat(CHAT_BITS 3, −1, 0, CHAT_TEXT "good luck")`. The lobby seats two nations, so the plain box names both.

**The count.** `INPUT_CHATTED`: **15 of 15.** The gathered events and the line typed on 6710 (Return, the nine
characters, Return) mint the chatted script field for field (`minted_chatted_at_the_opening_camera`). On 6710 the scene
carries leaders 0 and 1. Seen red with the line's send minting nothing: 14 orders, 14 whole in place.

**The file.** `~/ron-golden/recordings/item4250-chatted-greatlakes-24000.rcx`, 59,491 bytes, SHA-256
`95817167…c36e37`. It is the gathered file plus the one package, and the closing stamp goes from 16 to 17
(`the_chatted_minted_packages_round_trip`). Seen red first: pinned 0, it printed 59,491.

**Our side, before the playback was read.** Our walk applies nothing for a chat (`rondata::input`'s `Chat` arm). Under
the chatted file against run1598, the gathered file's playback, it is as whole as the gathered walk: draws agree on
7,000 of 7,000 frames, 300 records compared, none parted (`the_chatted_script_against_the_gathered_playback_is_whole`).

**The playback** (run1599, `docs/RUNS.md`): draws agree on 7,000 of 7,000 frames, count and sequence. 300 records
(6700..6999) are compared whole, none parted (`CHATTED_WALKED`). The dump is the same size as run1598's, 64,827,222
bytes, and our walk under either file is whole against either take: the chat moves no record on either side.

**The chat's effect on the original's side** (`CHAT_ENTRIES`, pinned before run1599 was read; seen red first with
run1599 pinned as run1598's). The trace's coverage dates each function's first entry, in sim-frames:

| function | run1598 | run1599 |
| --- | --- | --- |
| `CommandPackage::process_chat@009454f0` | never | 6709 |
| `Leader::receive_chat@006b8ab0` | never | 6709 |
| `LeaderOut::display_chat@006d3320` | never | 6709 |
| `Leader::receive_taunt@006b8bf0` | never | never |
| `Taunts::play@00980cf0` | never | never |

6709 is the tick that consumes 6710's package: run1598's rally point, on 6706, is first entered on 6705
(`CommandPackage::process_gather_point`).

### 12.4 Confidence, and what is not established

**Backed by a diff.**
- The cheat arm's fields, against the 160 chats the original minted.
- The playback: run1599 plays the typed chat in lockstep, and its trace shows the original running it as a plain
  chat, displayed and not a taunt (`CHAT_ENTRIES`).

**Reading only**, one reader:
- the plain box's `bits`, `taunt` −1 and `taunt_num` 0; the playback holds lockstep whatever they hold, and no dump
  prints them;
- the targeted arms, the prefixes and the `@` arm, which the layer refuses.

**Ours, not the original's:**
- Return opens and sends the line, Escape closes it, and `SAY:` is ours;
- every leader the scene carries is taken as live and seated;
- the limit counts UTF-16 units as `text_limit` does, but the box's own handling of a key past it is not read;
- the cheat prefix compares ASCII without case, where `_wcsnicmp` folds by the locale.

**Not established:**
- **4250a. A taunt typed into the line** (a line that begins with a number). It reaches `Leader::receive_taunt` and the
  AI's taunt fields (run1575 printed them: `docs/LEADERS.md`); our walk applies no chat. The layer mints none.
- **A game of three nations or more**, whose plain line takes a localised prefix not read. The layer mints none.
- **The targeted chats** (`*`, `!`, `;`, `:`, `@`, and the box's own 1 to 3).
- **The chat flood guard** (`Console::chat_flood_protection`), local to the box.
- **The original pausing a solo game while its box is open** (`docs/ORACLE.md`). Ours does not pause.


## 13. A pause, from the key (item 4252)

*Item 4252, 2026-11-14. The next kind by share after the chat is `leader_options`, the lobby's (§11.1); after it come
`sell` 28 and `pause` 24. Pause needs no panel, only a key, so it was taken first. The score is `INPUT_KINDS`.*

### 13.1 What the key issues, and what a pause does

The reading is one reader's, from the decompile; the recordings back its shape, and the playback (§13.3) its effect.

- **The key.** `Options::exec@007188c0`'s `OPTION_PAUSE` arm, unless the scenario disables pausing, calls
  `TurnControl::issue_toggle_pause@00956b40`. In a playback (`game.semaphore & 0x10`) that toggles locally and issues
  nothing. Otherwise it adds `pause(state)` to the local package, `state` the complement of the turn control's pause
  bit: 1 to pause, 0 to lift it. `CommandManager::issue_pause@00940ba0` builds the same two bytes, `0x4c` and the
  state. ~~It does so for the console's `pause 1|0`.~~ The console's `pause` (`ConsoleWin::run_cmd@007d6a70` case 9)
  calls `issue_toggle_pause` too, when the asked state differs from the bit. Nothing in the image calls
  `issue_pause`: no call and no copy of its address (item 4378's scan, `report.py refs`).
- **Its processing.** `CommandPackage::process_pause@00944160` logs it to the sync log and calls
  `TurnControl::process_pause@00956990`. When `state` equals the bit, it only logs. Otherwise it calls
  `toggle_pause@00957ab0`, and in a solo game it resets the frame clock and puts up the notice
  (`IFaceMainBase::do_pause_notice`).
- **The toggle, in a solo game** (`game.semaphore & 4` clear): it sets or clears the bit and pauses or resumes the
  sound. A networked game's arm counts each slot's `pauses` (ten allowed) and announces them. The recordings' slots all
  carry `pauses` 0 (`docs/RECGAME.md` §3.2).
- **What a paused game does.** `do_frame_solo@009556a0` runs `CommandManager::process_turn` on every call, paused or
  not. While the bit is set, `check_new_frame_solo@00956320` (and `check_new_frame_playback@00956010`) answers 0, so no
  frame is stepped. So the turns go on, and every package issued while paused carries the frame the game stopped on.
  **A pause writes nothing the simulation keeps.**

**Every recorded pause holds its frame** (`every_recorded_pause_holds_its_frame`, `rondata::input::PAUSES_HELD`).
Twelve pairs, all slot 0, eleven in the 2017 sample and one in a bottle capture. Each `pause(1)` is followed, on the
same frame, by the packages issued while paused, one a turn, then by its `pause(0)`. The next package is on a later
frame. 70 packages stand between the twelve pairs: moves, builds, gathers, rally points, `city_gather`, `buy` and
`sell`. Seen red pinned `(12, 0)`.

### 13.2 What the layer does, and the file

- **The key** is `Event::Pause`. It mints `pause(!paused)` in a package of its own and turns `Input::paused`. With
  nothing selected it still mints: a pause names no object.
- **The window** binds Pause and F3 to it, which is ours, and steps no frame while the pause stands. Space stays the
  viewer's own stop, which mints nothing. The HUD draws `PAUSED` (`docs/HUD.md` §1).
- **The file.** `recgame::minted_packages` refused two packages on one frame. It now admits a package on the frame
  before it while the script stands paused, toggling as `process_pause` does. It refuses a script that ends paused,
  because the playback would stand before the closing package. `a_paused_script_holds_its_frame` holds the shape and
  four refusals.
- **Our walk.** `Stream`'s pause arm applies nothing, the turn control's. The packages on a held frame are applied in
  order before that frame's tick.

**The script.** `rondata::script::paused` is the chatted script (§12) and three packages more, all on `PAUSE_FRAME`
6712, the recorded shape:
1. `pause(1)`;
2. the capital `0/2000` given a rally point at `PAUSE_GATHER_AT` (4655, 31075) while paused;
3. `pause(0)`.

**Stage 0.** On 6712 at the opening camera the capital is still the selection and still trains. The ground pixel
(1320, 650) names no object, and the layer's inverse takes it to (4655, 31075) (`PAUSE_ANCHOR`).

**The count.** `INPUT_PAUSED`: **18 of 18.** The chatted events and three more on 6712 (the pause key, the right press,
the pause key) mint the paused script field for field (`minted_paused_at_the_opening_camera`). The runner steps no
frame between them: each event is on 6712. Seen red with the pause arm minting nothing: 16 orders, 15 whole in place.

**The file.** `~/ron-golden/recordings/item4252-paused-greatlakes-24000.rcx`, 59,515 bytes, SHA-256
`495f2016…5f8ab5`. It is the chatted file plus three packages on 6712, stamped 17, 18 and 19, and the closing stamp
goes from 17 to 20 (`the_paused_minted_packages_round_trip`). Seen red first: pinned 0, it printed 59,515.

### 13.3 The playback, and each order's effect

**Our side, pinned before the playback was read** (`paused_effects`):

| frame | the capital's gather list | the Citizen `0/10` |
| --- | --- | --- |
| 6712 | (4306, 31001, 0) | not on the map |
| 6713 | (4655, 31075, 0) | not on the map |
| 6814 | (4655, 31075, 0) | (3960, 31320), `move` |
| 6844 | (4655, 31075, 0) | (4632, 31080), idle at the point |
| 6999 | (4655, 31075, 0) | (4632, 31080), `gather` |

**The value diff against run1599**, the chatted file's playback (`PAUSED_AGAINST_CHATTED`). Our walk under the paused
file parts first on 6713 at the capital's `gather[0].x`, ours 4655 and theirs 4306. 287 of 300 records part, and the
draws part from 6832: there run1599's Citizen stands at the old point, and ours walks on toward the new one.

**The playback** (run1601, `docs/RUNS.md`): draws agree on 7,000 of 7,000 frames, count and sequence. The paused
file plays to its end: the original's playback did not stand at the pause. Of the 300 records (6700..6999), 260 are
whole and **40 part, the first on 6866** (`PAUSED_WALKED`, pinned at none parted before run1601 was read and seen red).

**Each order's effect, equal on both sides.** run1601's values on `PAUSE_READ_AT` are the table above, row for row.

**The pause's effect on the original's side** (`PAUSE_ENTRIES`, pinned before run1601 was read). The trace dates
each function's first entry, in sim-frames:

| function | run1599 | run1601 |
| --- | --- | --- |
| `CommandPackage::process_pause@00944160` | never | 6711 |
| `TurnControl::process_pause@00956990` | never | 6711 |
| `TurnControl::toggle_pause@00957ab0` | never | 6711 |
| `IFaceMainBase::do_pause_notice@0080d9e0` | never | 6711 |

The whole first-entry diff of the two traces adds only these, the rally point's `remove_current` and the notice's
`AnimNotice` chain, all on 6711.

### 13.4 Confidence, and what is not established

**Backed by a diff.**
- The pause's shape, against the twelve recorded pairs (`PAUSES_HELD`).
- The playback: run1601 plays a pause, an order given while paused and the unpause, all on one frame, with every
  draw in lockstep. The original runs the pause as a pause (`PAUSE_ENTRIES`). The rally point given while paused is
  the capital's from the next frame on both sides, and the Citizen walks to it on both sides.

**Reading only**, one reader: the key's arm and the scenario's `pause_disabled`; the networked arm and its ten
`pauses`; the solo frame clock's reset.

**Entered by a capture** (item 4378, run1671b; `rondata::blind::TRACES`): the key's issuer, `TurnControl::issue_toggle_pause`, on 800 from KEYMAP_OPTION_PAUSE
pressed in a live game, and `toggle_pause` with it; the second press came three seconds later on the loop's
clock, and the game played on to its last frame, 1000. `CommandManager::issue_pause` was entered on 770, by the DLL's `@pause 0` only, since nothing calls it.

**Ours, not the original's:**
- Pause and F3 for the key (the install's default binding is not read);
- the `PAUSED` notice's text and place;
- the layer turns `Input::paused` when it mints, where the original turns its bit when the package is processed. In a
  solo game that is the same turn; two presses in one turn would mint `pause(1)` twice on the original.

**Not established:**
- **4252a. Forty records part on run1601 from 6866.** Player 1's `1/0`, at (2926, 32736) on both takes, takes a
  blow on 6866 that leaves its `damage_frame` at 6836: `damage` 13 → 16, `damage_frac` 4 → 9. On run1599 the same
  blow lands on 6872, and our walk under the paused file lands it where run1599 does. From 6872 the unit's flee target
  differs too (`orders_x` 1272 on run1601, 504 on run1599). Before 6866 our walk follows run1601 on every record,
  including player 1's units that move differently from run1599 from about 6830 (`1/3`'s target, a new move order).
  So the moved rally point's consequences are modelled up to there. ~~Whether the pause's three turns or the new
  situation sets off the early blow is not separated.~~ **Separated by run1602 (§14.1): the pause moves nothing; the
  moved rally point sets off the early blow, and our walk misses it.**
- **The pause notice**, `do_pause_notice`'s text and sound, and the game standing with nothing issued.
- **A paused game's own clock**: the original keeps processing turns while paused; ours steps no frame and issues
  orders on the held frame, which is the recorded shape, but nothing reads what else a paused turn runs.

## 14. The paused file without its pause (item 4254)

*Item 4254, 2026-11-14. Item 4252 left one question open (§13.4, 4252a): on run1601, forty records part from 6866,
and either the pause's three turns or the moved rally point could be the cause. One take answers it. The pause moves
nothing; the parting is in our walk. No score moves: `INPUT_KINDS` stays 11 of 26.*

### 14.1 The separation

**The rallied script** (`rondata::script::rallied`) is the paused script without `pause(1)` and `pause(0)`: the
chatted script plus one package on 6712, the capital's rally point to (4655, 31075). Its file is 59,504 bytes
(`RALLIED_RCX_BYTES`, seen red at 0) and round-trips (`the_rallied_minted_packages_round_trip`). Our walk under it is
our walk under the paused script, because `Stream`'s pause arm applies nothing.

**run1602** plays that file on run1601's line (`docs/RUNS.md` run1602).
- **Its window is run1601's, byte for byte**: 64,832,328 bytes from the first `BEGIN FRAME` on. run1599's window
  differs. So a pause given, an order given while paused and the unpause leave no dumped trace beyond the order's own.
- **Our walk against it** (`RALLIED_WALKED`): draws agree on 7,000 of 7,000 frames. 40 of 300 records part, the first
  on 6866 at player 1's `1/0`, `damage` ours 13 and theirs 16. Pinned at 0 before the take was read and seen red.
- The rally point's effects are the paused file's on both sides, and none of the pause's four functions is entered.
- `the_original_s_playback_of_the_rallied_file_separates_the_pause` holds all of this. It also asserts that run1602's
  window is not run1599's, which is the side that can fail.

**The blow itself** (a dump reading, run1599 against run1601):
- `1/0` flees west at 34 a frame on both takes, with identical records to 6865. It takes blows of 3 and 5/16 each:
  on 6837, 6838 and 6858 on both takes. Then on 6866 and 6870 on run1601 and run1602, and on 6870 and 6872 on run1599
  and on our walk. The total by 6872 is 19 and 14/16 on every side.
- The 6866 blow leaves `damage_frame` at 6836: it lands 29 frames after the last refresh, inside `overkill_frames`.
- `damage_o` 7, `damage_who` 0: the captain of player 0's group 1, `0/7`, `0/8` and `0/9`. Their records are
  identical on both takes through 6875, recharges included: `0/7` fires on 6830, `0/8` on 6844, `0/9` on 6846.
- At 6865 the two takes differ only in the Citizen `0/10`'s place, the capital's gather list, and two far units
  (`1/3` and player 8's `8/3`). So what lands the 6866 blow is state the dump does not print. A missile in
  flight is the candidate. Its flight would then depend on something the Citizen's walk changes.
- From 6872, `1/0`'s flee target differs (`orders_x` 1272 against 504). That follows the blow.

### 14.2 Confidence, and what is not established

**Backed by a diff:** the separation. run1602's window equals run1601's, and our walk parts from both on the same
record.

**Not established:**
- ~~**4254a. What lands `1/0`'s blow on 6866.** The candidate is a missile from `0/9`'s shot on 6846, or `0/8`'s on
  6844. The dump prints no missile. The next instrument is a packet at `RON_STATE_FRAME` 6860 on run1602's file,
  reading the missiles in flight and their targets, then the same on run1599's. The question to answer: why the
  Citizen walking to (4632, 31080) instead of standing at (4296, 30984) changes when a blow lands about 2,400 units from it.
  The fix follows from that.~~ **Answered by item 4256** (§15): `0/8`'s round born on 6859, released by the
  Slinger's `CHAR_ATTACK3` from a node our table lacked. The Citizen's walk moves the draws that pick the swing.

## 15. The rally point's blow: the Slinger's third swing (item 4256)

*Item 4256, 2026-11-14. Item 4254 placed the parting in our walk (§14). One packet names the round, and one row of
the release table closes it. The score: run1601's records whole, **260 → 300 of 300**, and run1602's the same.*

### 15.1 The round, and the row

**The packet** (run1603, `docs/RUNS.md`): the rallied file played to 6863 with `RON_STATE_FRAME=6860`. Its ammo pool
(`tools/recomp/ammo.py`) holds one live round: `0/8`'s on `1/0`, born on 6859, from (3762, 31769, 710) to
(2915, 32738, 632), 1 of 7 frames. Our walk held the same round, born on the same frame, from (3720, 31656, 533) to
(2884, 32738, 632), 1 of 8. So the shot is right and its launch point is wrong. Flying one frame longer, ours lands on
6867, where the dump's blow is on 6866.

**Why the rally point moves it.** `0/8` is a Slinger (piece 384). On the rallied script its figure swings
`CHAR_ATTACK3` (animation 13) from 6844; on the chatted script, `CHAR_ATTACK1` (11). The swing is a draw, and the
Citizen's walk to the moved point changes the draws before it. The draws agree with the original's on every frame of
both takes, so both sides swing the same. `CHAR_ATTACK3` releases at its frame 16, on 6859; `CHAR_ATTACK1` at 21, on
6864. That is the six frames between the takes' blows (§14.1).

**The missing row.** `sim::data::launch::MEASURED` had piece 384's `CHAR_ATTACK1` and `CHAR_ATTACK2` rows (chapter two,
`docs/COMBAT.md` §22) and no `CHAR_ATTACK3`. A release with no row leaves the unit's own square at ground height. The
row is solved from the packet's one round as §22 solves a one-shot row. The unit stands at (3720, 31656) facing
−2140667904, over ground 533. Radius 120 is the only radius that fits (3762, 31769). The bearing is the middle of its
exact fits, −256,363,008 to −250,333,696 stepped by 65,536: **−253,348,352**. The height is 710 − 533 = **177**.

**The value diff** (our walk on the rallied script, against run1602):
- On 6860, `0/8`'s round: launch (3720, 31656, 533) → (3762, 31769, 710); landing (2884, 32738) → (2915, 32738);
  `total_time` 8 → 7. The packet's, field for field (`the_rallied_game_s_round_in_flight_is_the_packet_s`, seen red
  on the old row's values).
- On 6866, `1/0`'s `damage`: ours 13 → 16, theirs 16.
- `RALLIED_WALKED` 40 → 0 of 300 records parted; `PAUSED_WALKED` (run1601) 40 → 0 of 300. Draws on 7,000 of 7,000
  frames on both.

### 15.2 Confidence, and what is not established

**Backed by a diff:** the round on 6860, against the packet; run1601's and run1602's 300 records each, whole.

**Not established:**
- The row is one shot at one facing. A bearing anywhere in the 6,029,312-wide range of exact fits reproduces this
  shot; another facing would narrow it. The same holds for the Crossbowmen's one-shot rows (`docs/COMBAT.md` §22).
- The minted game's other Slinger swings move with the row wherever a `CHAR_ATTACK3` releases. The booking gate's
  corpus says whether any floor moved.

## 16. The market's sale and purchase, from its panel (item 4259)

*Item 4259, 2026-11-14. The score is the census (§11.1): `INPUT_KINDS` 11 → 13 of 26 kinds, 2,240 → 2,286 of 2,429
orders. The HUD gains the market's row; the layer mints `sell` and `buy` as the original's market panel does; our walk
carries both out; the original plays the file (run1604) with every draw and every record in lockstep and the
leader's buckets equal on both sides.*

### 16.1 What the panel issues, and what the orders do

**The panel.** `BuildOut::make_options@00629ed0` fills a finished Market's panel (`is_active`, `is(0x1b4)`). With
`has_tribe_bonus(4)` (the Nubians' power) or `has_preq(BUY_SELL)` (Coinage), for each good but wealth and knowledge
that `type_avail(g, 1)` admits, it adds `OPTION_SELL` and `OPTION_BUY` with the good as the option's object. The sale
is added disabled under a hundred of the good, the purchase under the wealth its buy price
(`LeaderData::calc_market_prices`) asks.

**The issue.** `Options::exec@007188c0`'s `OPTION_SELL`, `_500` and `_ALL` arms call
`LeaderOut::issue_sell@006d3eb0(good, 0, 1 or 2)` on the console's leader; `OPTION_BUY` and its two the same through
`issue_buy@006d3ef0`. `CommandManager::issue_sell@00942a80` writes command `0x2f`, `sell(who, good, flags)`, `who`
the leader's own number, and adds no group; `issue_buy` writes `0x2e`, `buy`, the same way. The resource bar
(`IFaceResources`, not entered by any trace) reaches the same options, with the shift for `_500` and the alt for
`_ALL`.

**The recordings agree.** All 46 sales and purchases on disk, 28 and 18, carry `flags` 0 and stand in a package of
their own with no `group`: the 2017 sample's 44, slot 3's, and one of each in the bottle's capture of 2026-08-24
10'15'53, slot 0's, a sale of food on 1276 and a purchase of timber on 1280.

**What they do.** `CommandPackage::process_sell@009468a0`: with the ability (the bonus or the prerequisite), a market
(`LeaderData::has_market@006d5410`) and no nuclear embargo, `Leader::do_sell@006cfc60` until it refuses, once, five
times with bit 0, every hundred with bit 1. `process_buy@00946a20` is `Leader::action_buy@006cfa20` whole: the gate
`can_buy_sell@006d53e0` (`has_bonus(BUY_SELL)`, which admits the Nubians, and a market) and the embargo, then
`do_buy@006cfbd0` once, five times with bit 0, ten (or a hundred beside bit 0) with bit 2, every hundred with bit 1.
`do_sell` and `do_buy` were already ported for the AI (`docs/AI.md` §40), and so was the gate
(`Sim::market_gate`); `Sim::process_sell` and `Sim::process_buy` are the counts around them, behind the order door.

### 16.2 What the layer does

- **The scene** (`crates/sim/src/observe.rs`, reads only): `BuildingScene::market`, the type's `is(MARKET)`; and
  `LeaderScene::market`, per good the `(buy, sell)` price where the panel has a button, `None` elsewhere
  (`Sim::market_offer`, the panel's gate and its goods without the building's).
- **The HUD** (`hud::market_menu`, `docs/HUD.md` §1): with the slot's own finished Market the selection, a sell and a
  buy button for each good offered, in the goods' order, each with its price. A press on one is `Event::Sell(good)` or
  `Event::Buy(good)`.
- **The layer**: `sell(who, good, 0)` or `buy(who, good, 0)`, `who` the slot, in a package of its own, when the
  button is live (`input::trades`); otherwise nothing.

**The script.** `rondata::script::marketed` is the paused script (§13) and two packages more:
- on `SELL_FRAME` 6714, `sell(0, food, 0)` from slot 0's Market `0/2006`;
- on `BUY_FRAME` 6716, `buy(0, timber, 0)`.

Slot 0 is the Nubians, so the market trades in the Ancient age without Coinage.

**Stage 0.** On 6714 at the opening camera, the Market stands at (2688, 29568), `z` 515, its anchor at pixel
(1248, 389). Its row offers food and timber: SELL FOOD 81, BUY FOOD 106, SELL TIMBER 82, BUY TIMBER 107, all live, at
centres (1258, 1054), (1446, 1054), (1634, 1054), (1822, 1054) at 1920×1080. Slot 0 holds food 721, timber 425,
wealth 249.

**The counts.**
- `INPUT_MARKETED`: **20 of 20**. The paused events and three more, through the HUD and the layer (a press on the
  Market, its SELL FOOD button, then its BUY TIMBER button), mint the marketed script field for field
  (`minted_marketed_at_the_opening_camera`). The file written from them is the marketed file. Seen red with the arm
  adding the selection's `group` before the order: 20 orders, 18 whole.
- `INPUT_TRADED`: **46 of 46**. Every recorded sale and purchase, pressed from its leader's market panel, mints the
  recorded order (`minted_trades_equal_the_recordings`). Seen red the same way: 0 of 46.
- `minted_market_button_edges`: no row for another slot's market or an unfinished one, no button for a good not
  offered, a dead button at a hundred less one or a price less one mints nothing.

**The file.** `~/ron-golden/recordings/item4259-marketed-greatlakes-24000.rcx`, 59,535 bytes, SHA-256
`6affa99f9f45bd2b6b8263fb5f8c19af3a2a187323c7aea7eef809c117e6e3de`. It is the paused file plus the two packages,
stamped 20 and 21; the closing stamp goes from 20 to 22 (`the_marketed_minted_packages_round_trip`; seen red pinned 0).

### 16.3 The playback, and each order's effect

**Our walk under the marketed file against run1601** (`MARKETED_AGAINST_PAUSED`, pinned before run1604 was read):
whole, draws on 7,000 of 7,000 frames and 300 of 300 records. A sale and a purchase write the leader's buckets and
the market's prices; run1601 prints neither, and player 1's Market reads the prices only from its first market draw,
on 8582 of this game.

**run1604** (`docs/RUNS.md`): run1601's line with this file and `LEADERS=2` added, so the take prints the leaders'
buckets. Draws agree on 7,000 of 7,000 frames, count and sequence; 300 records compared whole, none parted
(`MARKETED_WALKED`).

**Each order's effect, equal on both sides** (`marketed_effects`, pinned from our walk before run1604 was read; the
take's leader 0 `bucket` lines read as text, `market_effects_theirs`):

| frame | food | timber | wealth | without the orders (our walk on the paused file) |
| --- | ---: | ---: | ---: | --- |
| 6714 | 721 | 425 | 249 | 721, 425, 249 |
| 6715 | 622 | 425 | 330 | 722, 425, 249 |
| 6716 | 622 | 425 | 330 | 722, 425, 249 |
| 6717 | 622 | 526 | 223 | 722, 426, 249 |
| 6999 | 653 | 544 | 229 | 753, 444, 255 |

The sale takes a hundred food and pays the sell price, 81; the purchase pays the buy price, 107, for a hundred timber.
Both prices are the ones the HUD shows on 6714 and 6716. Knowledge, metal and oil stay 0. **Made to fail:** the take's
buckets from 6715 differ from the walk without the orders. The reader reads run1577's `@dumpall` of frame 91 as
printed, (182, 153, 102, 0, 0, 0), where our walk on the minted script agrees, and reads nothing from run1601
(`the_bucket_reader_reads_a_known_dump`).

**The functions** (`MARKET_ENTRIES`, pinned before the read): `process_sell` and `do_sell` are first entered on 6713,
the tick that consumes 6714's package, and `process_buy`, `action_buy` and `do_buy` on 6715. run1601 enters none of
the five.

### 16.4 Confidence, and what is not established

**Backed by the playback.** run1604 plays a sale and a purchase minted from the market's buttons, and slot 0's six
buckets are ours on the five frames read. The sale's and the purchase's counts at `flags` 0, the gate's Nubian arm,
and the sell and buy prices on those frames are all inside that.

**Reading only**, one reader, no blind second reading:
- the panel's gate and its goods (`make_options`), and the disabled states;
- the counts for `flags` 1, 2 and 4; the emulator sweep of `process_sell` (item 3014) agrees on its counts;
- the embargo's arm.

**Ours, not the original's:**
- the row's place, size and labels; the original's market interface (`IFaceMarket`) is not read;
- a dead button mints nothing; whether the original's disabled option can be pressed is not read;
- the shift and the alt are not read, so the layer mints `flags` 0 alone;
- the market's buttons are no key's event.

**Not established:**
- **The market's price**: `Game`'s `market[6]` is not printed by the take, so the price's fall by
  `MARKET_SUPPLY_DEMAND` after a sale and its rise after a purchase are checked only through the next order's price,
  inside the buckets.
- **`flags` 1 and 2** (the shift's five hundred, the alt's all). No recording carries one.
- **The resource bar's buttons** (`IFaceResources`), the other door to the same options.
- **A market of the Ancient age offers no metal or oil**: `type_avail` is read through `Holdings::available`, and the
  take checks food and timber alone.

## 17. The city's gather, from its panel (item 4261)

*Item 4261, 2026-11-14. The score is the census (§11.1): `INPUT_KINDS` 13 → 14 of 26 kinds, 2,286 → 2,306 of 2,429
orders. The HUD gains the city's row; the layer mints `city_gather` as the city panel's buttons do; our walk carries
it out; the original plays the file (run1605) with every draw and every record in lockstep and the capital's gather
list equal on both sides.*

### 17.1 What the panel issues, and what the order does

**The panel.** `BuildOut::make_options@00629ed0` gives a city centre's panel (`SubObjectData::flags & 0x20`) four
buttons, `OPTION_CITY_FARM_GATHER`, `_WOODCUTTER_`, `_MINE_` and `_ALL_`, when the player profile's preference bit
(`prefs & 2`) is set.

**The issue.** `Options::exec@007188c0` maps the four to `Options::do_city_gather@0071cdb0` with 0x1a1 (Farm), 0x1a2
(Woodcutter), 0x1a3 (Mine) and −1. `do_city_gather` issues when the console's selection can act
(`Group::can_activate`), is of buildings (`GroupData::buildings`), counts one that takes a gather point
(`COUNT_GATHER_POINT`) and one of type 0x19e, the `VILLAGE` lineage (`COUNT_TYPE`). It flashes the selection and calls
`GroupOut::issue_city_gather@0070ac70`: the rally sound, then the selection's `group` and command `0x12`,
`city_gather(t, queued 2)`, whatever the keys.

**The recordings agree, in 18 of 20.** All 20 on disk are the 2017 sample's, slot 3's, `queued` 2; 19 carry `t` 417
and one 419. Eighteen carry a `group` of one city building (`3/2000`, `2010`, `2019` or `2037`) before the order. Two,
on 7205 and on 8179, carry a `group` of no objects; `process_city_gather` then acts on an empty group.

**What it does.** `CommandPackage::process_city_gather@00948a10` is `Group::action_city_gather(t, …)` on the
package's group; `queued` is logged and not read. The action was already ported (`Sim::group_action_city_gather`,
item 3915, `docs/GOLDEN.md` §162): each finished centre in the group has its gather list cleared, then one point per
building of its city whose type is `t` (all three for −1), at that building's own position, action 1. The golden
harness reached it (`input::group_city_gather`); our walk's `Stream` did not, and now does.

### 17.2 What the layer does

- **The scene** (`crates/sim/src/observe.rs`, reads only): `BuildingScene::city`, the building its city names (the
  centre, as `group_action_city_gather` tests it), and `BuildingScene::village`, `Sim::building_is_city`.
- **The HUD** (`hud::city_menu`, `docs/HUD.md` §1): with the slot's own city centre the selection
  (`input::city_panel`), the four buttons in `make_options`' order, in the market's place. A press on one is
  `Event::CityGather(t)`.
- **The layer**: with a building selection that `input::city_gathers` passes (every member a building of the scene,
  one that trains, one a `VILLAGE`), the selection's `group` and `city_gather(t, 2)`; otherwise nothing.

**The script.** `rondata::script::city_gathered` is the marketed script (§16) and one package more: on
`CITY_GATHER_FRAME` 6718, the capital `0/2000`'s FARM button, `group(0, [2000])` and `city_gather(417, 2)`.

**Stage 0.** On 6718 at the opening camera, the capital stands at (3168, 30816), `z` 536, its anchor at pixel
(1127, 521). It is a centre, trains and is a `VILLAGE`, and it is finished. Its row holds GATHER FARM, WOOD, MINE and
ALL at centres (1258, 1054), (1446, 1054), (1634, 1054), (1822, 1054) at 1920×1080.

**The counts.**
- `INPUT_CITY_GATHERED`: **21 of 21**. The marketed events and two more, through the HUD and the layer (a press on
  the capital, then its GATHER FARM button), mint the city-gathered script field for field
  (`minted_city_gathered_at_the_opening_camera`). The file written from them is the city-gathered file. Seen red
  with the layer's `queued` 0: 21 orders, 20 whole.
- `INPUT_CITY_GATHERS`: **18 of 20** (20 of 20 since item 4267, §20.3). Every recorded city gather whose `group` names its building, that building
  pressed and the button of its type, mints the package's `group` and `city_gather` whole
  (`minted_city_gathers_equal_the_recordings`). The two with an empty group part: the panel's gate passes no empty
  selection, so the layer mints nothing. Seen red with `queued` 0: 0 of 20.
- `minted_city_gather_button_edges`: no row for another slot's building or one that is not a centre; each of the four
  types minted; nothing without a trainer, without a `VILLAGE`, with an empty scene, or with a unit selection.

**The file.** `~/ron-golden/recordings/item4261-city-gathered-greatlakes-24000.rcx`, 59,546 bytes, SHA-256
`a823ac470a26a14acb34a2b1e90497929deac3687a3419bccc2812b58c37763c`. It is the marketed file plus the one package,
stamped 22; the closing stamp goes from 22 to 23 (`the_city_gathered_minted_packages_round_trip`; seen red pinned 0).

### 17.3 The playback, and the order's effect

**Our walk under the city-gathered file against run1604** (`CITY_GATHERED_AGAINST_MARKETED`, pinned before run1605
was read): it parts first on 6719, the frame after the package, at the capital's `gather_len`, ours 4 and theirs 1.
281 of 300 records part, and the draws part from 6822.

**run1605** (`docs/RUNS.md`): run1604's line with this file. Draws agree on 7,000 of 7,000 frames, count and sequence;
300 records compared whole, none parted (`CITY_GATHERED_WALKED`).

**The order's effect, equal on both sides** (`city_gathered_effects`, pinned from our walk before run1605 was read;
the take's records read by `gather_effects_theirs_at`):

| frame | the capital's gather list | the Citizen `0/10` | without the order (our walk on the marketed file) |
| --- | --- | --- | --- |
| 6718 | (4655, 31075, 0) | not on the map | the same |
| 6719 | (2688, 32064, 1), (1920, 32064, 1), (2112, 31296, 1), (3456, 29760, 1) | not on the map | (4655, 31075, 0) |
| 6999 | the same four | (5572, 29304), `move`, `gather` | (4655, 31075, 0); the Citizen at (4632, 31080), `gather` |

The paused script's rally point (§13) is cleared, and the capital gains one point per Farm of its city, at the Farm's
position, action 1. **Made to fail:** the take's lists from 6719 differ from the walk without the order.

**The functions** (`CITY_GATHER_ENTRIES`, pinned before the read): `CommandPackage::process_city_gather` and
`Group::action_city_gather` are first entered on 6717, the tick that consumes 6718's package. run1604 enters
neither.

### 17.4 Confidence, and what is not established

**Backed by the playback.** run1605 plays a city gather minted from the capital's FARM button, and the capital's
gather list and the Citizen it sends are ours on the three frames read. The Farm arm of `action_city_gather`, the
clearing of the rally point and the points' order are all inside that.

**Reading only**, one reader, no blind second reading:
- the panel's gate (`flags & 0x20` and the preference bit) and `do_city_gather`'s gate;
- the Woodcutter, Mine and all arms (`t` 418, 419, −1); the golden harness's §162 carries −1.

**Ours, not the original's:**
- the row's place, size and labels; the city panel's interface is not read;
- the profile's preference bit is taken as set;
- `COUNT_GATHER_POINT` is read by its training arm alone, as §11.2;
- `Group::can_activate` is not read; the layer asks only that every member be a building of the scene;
- the buttons are no key's event.

**Not established:**
- ~~**The two recorded gathers with an empty group** (7205, 8179): how the original wrote a `group` of no objects
  behind a gate that counts the selection is not read. Parked 4261a.~~ Read in §18.1: `CommandPackage::add_group`
  writes no objects for a group equal to the last one sent. ~~The layer does not write that yet (4264a).~~ It
  does since item 4267 (§20), and both mint whole.
- **A selection of several buildings**: the panel is a single centre's here, and the layer mints the whole
  selection's group; no recording carries more than one.

## 18. A unit's craft button, and its pick (item 4264)

*Item 4264, 2026-11-15. The score is the census (§11.1): `INPUT_KINDS` 14 → 15 of 26 kinds, 2,306 → 2,323 of 2,429
orders. The HUD gains a unit's craft row; the layer mints `spell` as `Options::do_spell` and `picked_spot` issue it.
**No playback carries it**: slot 0 of the minted game holds no unit with a cast the original would make (§18.3). The
count is against the recordings, the original's own orders.*

### 18.1 What the button and the pick issue

**The button.** `Options::exec@007188c0`'s `OPTION_SPELL` is `Options::do_spell@0071d7a0(t, …)`. It returns unless the
selection can act (`Group::can_activate`) and holds a caster (`GroupData::get_spellcaster`); To Arms also needs the
leader's `has_tech(MILITIA)`, and every craft but Disband and Depopulate a valid caster
(`get_valid_spellcaster`). A craft whose `spell_flags & 0xe` is clear is issued at once:
`target_spell(t, −1, −1, 0, 0)`. A targeted one sets `selecting_spot` and the cursor.

**The pick.** `Options::picked_spot@00721c40`'s `OPTION_SPELL` arm calls `reset`, then `target_spell(t, −1, −1, x, y)`
for a ground craft (`& 8`), or `SpellTypeData::find_target@00674920`'s object, as `target_spell(t, ox, whom, x, y)`.
In both cases `x`, `y` is the pressed point. `Options::target_spell@0071dda0` packs a pack or unpack craft straight
away (`dbg_pack_or_unpack`). Otherwise it calls `GroupOut::validate_spell`, then
`CommandManager::issue_spell@00941b80`: the selection's `group` and command `0x17`, `spell(ox, whom, t, x, y)`.

**The right press.** `Console::execute_at_cursor@007c6630` calls `GroupOut::issue_spell` with the point
(0, 0) on a target: a Scout-line selection's Counterintelligence on an enemy Spy or its own infiltrated object, and
the other crafts beside it. ~~It is not minted here.~~ Minted since item 4303 (§37): the Scout-line and Spy arms.

**The recordings.** All 17 on disk are the 2017 sample's, slot 3's:
- six Forced March (`0x27c`), `ox`/`whom` −1 at (0, 0): the button's;
- eleven targeted ones (Bribe ×5, Informer on a building, Sabotage ×2, Sniper ×3), each at (0, 0). The pick writes
  the point, so these are the right press's.

Thirteen of the 17 carry a `group` of no objects. **`CommandPackage::add_group@0094bb60` writes that**: when the
group's `who`, its objects and their uids (`+0x30`) all equal the last group sent (`last_who_sent`,
`last_objects_sent`, `last_uids_sent`), it writes a count of zero. Otherwise it writes the list and keeps it. This
answers 4261a's question (§17.4).

### 18.2 What the layer does

- **The scene** (`crates/sim/src/observe.rs`, reads only): `UnitScene::crafts`, each craft row whose `FROM` line the
  unit is and that `Sim::spell_castable` passes, with `targeted` (`& 0xe`) and `ground` (`& 8`).
- **The HUD** (`hud::spell_menu`, `docs/HUD.md` §1): with a unit selection, one button per craft a member offers, in
  row order. A press on one is `Event::Spell(t)`.
- **The layer**: `Event::Spell(t)` with a unit selection one of whose members offers `t` (`input::selection_craft`).
  An untargeted craft gives the selection's `group` and `spell(−1, −1, t, 0, 0)`. A targeted one sets
  `Input::casting`; the next left press gives the `group` and `spell(ox, whom, t, x, y)`, where the object is the
  one a right press would name (`View::target`) and `x`, `y` is the ground under the press. A ground craft gives
  `spell(−1, −1, t, x, y)`. A pick on no object mints nothing and spends the pick; a right press drops it.

**The counts.**
- `INPUT_SPELLS`: **1 of 6** (6 of 6 since item 4267, §20.3). Every recorded button spell, minted from its group's units offering the craft and a
  press on its button (`minted_spells_equal_the_recordings`). The five with an empty group part, because the layer
  does not write `add_group`'s repeat (parked 4264a). Seen red with the arm's point (1, 1): 0 of 6.
- `minted_spell_button_edges`: the row, each craft once; the untargeted spell, also through the HUD; the targeted
  craft's pick on another slot's unit; a ground craft's point; nothing for a craft no member offers, for a building
  selection, for another slot's unit, or for a pick on no object; a right press dropping the pick.

### 18.3 Why no playback, and what is not established

**Slot 0 of the minted game cannot cast anything.** On our walk of the city-gathered file, slot 0 holds six Citizens,
a Scout and three Slingers from 6720 to 12,000, and the same 18 techs. The Citizens' To Arms needs `has_tech(MILITIA)`,
which slot 0 lacks: no slot-0 building researches it, and `do_spell` refuses the button. The Scout's
Counterintelligence needs an enemy Spy, or an infiltrated object of its own or an ally's
(`Sim::counterintel_valid_target`), and the game has neither. So the original's button or pick would issue nothing
the original then casts. A file carrying such an order would test nothing. The probe was a scratch test on this
branch and was not kept.

**Reading only**, one reader, no blind second reading:
- `do_spell`'s gates, `picked_spot`'s arm and `target_spell`;
- `add_group`'s repeat.

**Ours, not the original's:**
- the row's place, size and labels; `UnitOut::make_options` is not read beyond the craft's `FROM` line;
- `get_spellcaster`, `get_valid_spellcaster` and `validate_spell` are stood in for by `Sim::spell_castable` on one
  member;
- the pick's object is `View::target`'s, not `SpellTypeData::find_target`'s;
- the pack and unpack crafts' `dbg_pack_or_unpack` is not taken: the layer would mint a spell for them.

**Not established:**
- **A spell the original plays from our file.** The minted game's slot 0 needs a caster first (parked 4264b).
- ~~**The right press's crafts** (11 recordings), `execute_at_cursor`'s Scout-line and Commando arms (parked 4264c).~~
  Built in item 4303 (§37): `INPUT_SPY_SPELLS` 11 of 11.
- ~~**`add_group`'s repeat in the layer** (parked 4264a): the five button spells and 4261a's two city gathers would mint
  whole with it. Every script whose groups repeat back to back would change bytes, so it moves the layer's pins.~~
  Built in item 4267 (§20): the five mint whole, and the scripts are re-pinned.


## 19. A building's queue button: the cancel (item 4265)

*Item 4265, 2026-11-15. The score is the census (§11.1): `INPUT_KINDS` 15 → 16 of 26 kinds, 2,323 → 2,336 of 2,429
orders. The HUD gains a building's queue row. The layer mints `unqueue` as the queue button issues it. The original
plays the file (run1606) with every draw and every record in lockstep, and the capital's queue is equal on both sides.*

### 19.1 What the button issues, and what the order does

**The button.** `IFaceSelected::on_button_clicked@00826e00` turns a press on a queue entry's button into
`Options::exec(OPTION_QUEUE, slot)`. `OPTION_QUEUE` is 0xa6 (`docs/AI.md`'s row). In `Options::exec@007188c0`, the
0xa6 arm asks `Group::can_activate` of the selection, plays `S_UNQUEUE_BUILDING`, then walks the selection. For each
finished building (`ObjectData::is_active_build`) it calls `BuildOut::issue_unqueue@00629e70(slot)`: command `0x30`,
`[who][o][slot][uid]`, the building's `+0x9`, `+0xa` and `+0x30`, 15 bytes. **No `group` is written.** A unit member
takes `UnitOut::issue_unqueue`, or `GroupOut::issue_stop_spell` with nothing queued. That arm is not minted here. With
no object (`slot` < 0), Shift or Ctrl turn the slot into the selector's negatives. Those are not minted either.

**The recordings agree, 13 of 13.** All 13 are the 2017 sample's, slot 3's. None carries a `group`. Twelve name the
capital `3/2000` with `uid` 0: slot 2 once, slot 0 eleven times. One names `3/2019`, `uid` 58, slot 1.

**What it does.** `CommandPackage::process_unqueue@009466f0` calls `Build::action_unqueue@00620280(slot)` on the
named building. That was already ported (`Sim::action_unqueue`, item 884, `docs/GOLDEN.md` §34), and our walk's
`Stream` already carried it (`rondata::input::unqueue`).

### 19.2 What the layer does

- **The scene** (`crates/sim/src/observe.rs`, reads only): `BuildingScene::uid` and `BuildingScene::queued`.
- **The HUD** (`hud::queue_menu`, `docs/HUD.md` §1): with one finished building of the slot's own selected
  (`input::queue_panel`), one CANCEL button per live queue entry. A press on one is `Event::Unqueue(slot)`.
- **The layer** (`input::unqueues`): with a building selection whose every member is the slot's own building in the
  scene, one `unqueue(who, o, slot, uid)` per finished member, in a package with no group. It mints nothing when no
  member is finished.

**The script.** `rondata::script::unqueued` is the city-gathered script (§17) and one package more. On `UNQUEUE_FRAME`
6720 the capital, still selected from the gather and still training the gathered script's Citizen, has its first
queue button pressed: `unqueue(0, 2000, 0, 0)`.

**Stage 0.** On 6720 the capital is finished, `queued` 1, `uid` 0. Its queue row holds CANCEL 1 centred at
(1822, 1010) at 1920×1080.

**The counts.**
- `INPUT_UNQUEUED`: **22 of 22**. The city-gathered events and one press more, through the HUD and the layer, mint
  the unqueued script field for field (`minted_unqueued_at_the_opening_camera`). The file written from them is the
  unqueued file. Stage 0's button was seen red pinned (0, 0).
- `INPUT_UNQUEUES`: **13 of 13**. Each recording's building is selected with its `uid` and a queue long enough for
  its slot, then its button is pressed. That mints the package whole (`minted_unqueues_equal_the_recordings`). Seen
  red pinned (0, 13).
- `minted_unqueue_button_edges`: a row per live entry, and none for an empty queue, an unfinished building or a
  selection of two buildings. A press through the HUD gives its slot. Two finished buildings give one cancel each,
  in the selection's order, and an unfinished one gives none. Another slot's building, a unit selection and an empty
  scene give nothing.

**The file.** `~/ron-golden/recordings/item4265-unqueued-greatlakes-24000.rcx`, 59,559 bytes, SHA-256
`0301987ecc3b5fe1d941a4cbedf7cf3b89598475f6a9b445b2b0e8ab9553e27b`. It is the city-gathered file plus the one package,
stamped 23; the closing stamp goes from 23 to 24 (`the_unqueued_minted_packages_round_trip`; seen red pinned 0).

### 19.3 The playback, and the order's effect

**Our walk under the unqueued file against run1605** (`UNQUEUED_AGAINST_CITY_GATHERED`, pinned before run1606 was
read): it parts first on 6721, the frame after the package, at the capital's `queued`, ours 0 and theirs 1. 279 of
300 records part, and the draws part from 6813, the frame run1605's Citizen leaves the capital.

**run1606** (`docs/RUNS.md`): run1605's line with this file. Draws agree on 7,000 of 7,000 frames, count and sequence;
300 records compared whole, none parted (`UNQUEUED_WALKED`).

**The order's effect, equal on both sides** (`unqueued_effects`, pinned from our walk before run1606 was read; the
take's records read by `queue_effects_theirs`):

| frame | the capital's live queue (`job_counter`) | the Citizen `0/10` | without the order (our walk on the city-gathered file) |
| --- | --- | --- | --- |
| 6720 | 1200 | not on the map | the same |
| 6721 | empty | not on the map | 1300 |
| 6999 | empty | not on the map | empty; the Citizen at (5572, 29304) |

**Made to fail:** the take's values from 6721 differ from the walk without the order. The effect test was seen red
pinned empty.

**The functions** (`UNQUEUE_ENTRIES`, pinned before the read): `CommandPackage::process_unqueue` and
`Build::action_unqueue` are first entered on 6719, the tick that consumes 6720's package. run1605 enters neither.

### 19.4 Confidence, and what is not established

**Backed by the playback.** run1606 plays a cancel minted from the capital's first queue button, on the entry in
training. The capital's queue and the Citizen it no longer trains are ours on the three frames read.

**Reading only**, one reader, no blind second reading:
- the 0xa6 arm's walk of the selection and its finished-building test;
- that `IFaceSelected`'s queue button passes its slot as the option's object.

**Ours, not the original's:**
- the row's place, size and labels; `IFaceSelected`'s panel is not read beyond the click;
- the row is drawn for one building only, though the arm walks a selection of several;
- `Group::can_activate` is not read; the layer asks that every member be the slot's own building in the scene;
- the buttons are no key's event.

**Not established:**
- **A cancel of an entry waiting behind the one in training**: slot 1 or higher, which one recording carries. The
  layer mints it, as the edges show, but no playback has carried one.
- **The selector's negatives** (Shift, Ctrl, no object) and **a unit's cancel** (`UnitOut::issue_unqueue`, a
  carrier's plane): not minted.
- **A refund** is inside the playback's records (300 whole) but is not read as a value of its own.

## 20. The repeated group: a group equal to the last one sent (item 4267)

*Item 4267, 2026-11-15. The score: `INPUT_SPELLS` 1 → 6 of 6 and `INPUT_CITY_GATHERS` 18 → 20 of 20. The census
(§11.1) does not move: no new kind is minted. The layer now writes a `group` the way `CommandPackage::add_group`
does. A group equal to the last one sent goes as no objects. The scripts from the gathered script on are re-pinned
toward the original: each carries the original's empty group where it selects the capital again. The original plays
the re-pinned unqueued file (run1607).*

### 20.1 What `add_group` writes

`CommandPackage::add_group@0094bb60` builds the group's list from the `GroupOut`'s objects. Each live object
(`flags & 1`) goes in with its uid (`ObjectData +0x30`). It then compares `who`, the count, the objects and the uids
against three statics: `last_who_sent`, `last_num_sent`, `last_objects_sent` and `last_uids_sent`. **When all are
equal it writes `[0][0][who]`, a group of no objects, and leaves the statics alone.** Otherwise it keeps the new list
in the statics and writes `[0][count][who]` and the objects. `CommandPackage::init_class@0094c440` sets `last_who_sent`
to −1, the count to 0 and both lists to −1 when a game starts. Nothing else writes them. The state belongs to the
sending machine, not to a package: a package with no group (a pause, a sale, a cancel) leaves it standing.

The receiver is already ported. `CommandPackage::process_group@0094a0c0`'s `num = 0` arm re-adds the last list it
recorded for that player, each object still alive with the uid it had (`Sim::process_group_play_repeat`, item
4113). The walk's `Stream` keeps the previous selection for an empty group.

### 20.2 What the layer does

- **The scene** (`crates/sim/src/observe.rs`, reads only): `UnitScene::uid`, `Unit::uid`. `BuildingScene::uid` was
  item 4265's.
- **The layer** (`crates/client/src/input.rs`): `input::Sent` holds the statics, and its `Default` is `init_class`'s.
  `Sent::add_group` makes the write. `Input::sent` is the session's state, and `Input::group` now takes the scene: each
  selected object goes with the uid the scene holds for it. Every `group` the layer mints goes through it.
- **The scripts** (`crates/rondata/src/script.rs`): `repeated()`, slot 0's group of no objects, stands in three places.
  These are the gathered script's Citizen queue on 6708, after the rally point's `group(0, [2000])` on 6706; the
  paused and rallied scripts' rally point on 6712; and the city-gathered script's gather on 6718. Between each and the
  capital's last group lie only packages with no group (the chat, the pauses, the sale and purchase). The followed
  script's Scout groups on 6702 and 6704 do not repeat, because the Slinger's attack on 6703 lies between them.
  `script::full_groups` puts each empty group back in full: the last list of the same `who`, which `process_group`'s
  `num = 0` arm repeats. It is the form the files before this item carried.

**Stage 0.** The scripts assume the capital's uid does not change between its groups; the layer reads it off the
walk's scene. The opening-camera tests (`minted_gathered_at_the_opening_camera` to
`minted_unqueued_at_the_opening_camera`) mint the re-pinned scripts field for field with the layer's own uids:
`INPUT_GATHERED` 14, `INPUT_CHATTED` 15, `INPUT_PAUSED` 18, `INPUT_MARKETED` 20, `INPUT_CITY_GATHERED` 21 and
`INPUT_UNQUEUED` 22, all unchanged. On the first run after the layer changed, they parted only at the bytes of the
played files, which `full_groups` now writes.

### 20.3 The counts

- `INPUT_SPELLS`: **6 of 6** (from 1). The test now walks each recording's packages in order and keeps, for each
  slot, the last `group` it carried in full. A recorded group of no objects is minted with the selection that list
  names, and with the layer's `Sent` set to it. The five that parted mint whole. Red at the old pin: (6, 6) against
  (1, 6).
- `INPUT_CITY_GATHERS`: **20 of 20** (from 18), the same way: 7205's and 8179's empty groups follow the same city
  building's full group. Red at the old pin: (20, 20) against (18, 20).
- `minted_spell_button_edges`: the craft pressed twice on one selection, through the layer and then through the HUD,
  now writes the second `group` as no objects.
- **The files the original played** (run1598 to run1606) stay pinned. The round trips and the opening-camera byte
  tests write them from `full_groups` of the re-pinned scripts. They are byte for byte the gathered, chatted, paused,
  rallied, marketed, city-gathered and unqueued files.

**The file.** `~/ron-golden/recordings/item4267-repeated-greatlakes-24000.rcx`, 59,564 bytes, SHA-256
`1efd3a672cccf3957d4a34c7daaed9196e1eae7fae709407562ae5f830d14b3c`
(`the_repeated_minted_packages_round_trip`; seen red pinned 0). It holds the unqueued file's packages, each with its
frame, slot and stamp. Its groups on 6708, 6712 and 6718 carry no objects, and on no other frame
(`REPEATED_FRAMES`). Each repeat drops one object's two bytes. The gzip grows by five bytes, from 59,559. With the
groups put back in full, it is the file run1606 played. The client's events through the HUD write it byte for byte
(`minted_unqueued_at_the_opening_camera`).

### 20.4 The playback

**run1607** (`docs/RUNS.md`) is run1606's line with the repeated file. The receipt names the file's SHA-256. Draws
agree on 7,000 of 7,000 frames, count and sequence, and 300 records are compared whole, with none parted
(`REPEATED_WALKED`, pinned before the take was read; `the_original_s_playback_of_the_repeated_file_walks_in_lockstep`).
The window, 6700 to 6999, holds all three repeats.

**Each order's effect, against the previous playback.** The capital's queue and the Citizen `0/10`, read off
run1607's records, are run1606's under the full groups and our walk's (`unqueued_effects`):

| frame | the capital's queue | the Citizen `0/10` | run1606 (full groups) |
| --- | --- | --- | --- |
| 6720 | [1200] | not on the map | the same |
| 6721 | [] | not on the map | the same |
| 6999 | [] | not on the map | the same |

Each repeat's own effect is inside the 300 records. The gathered Citizen is queued on 6708, the rally point moves on
6712 and the capital's gather list is rebuilt on 6718, each on the capital. Our walk is whole against run1606 and
against run1607, so the two takes' windows are equal record for record. The gamelogs are the same length,
67,852,152 bytes. **Made to fail:** the walked table and the effects were pinned before the read. A receiver that
read an empty group as no selection would leave the Citizen unqueued and the rally point unmoved, which the capital's
records in the window would show. No such take was made.

### 20.5 Confidence, and what is not established

**Backed by the recordings and the playback.** The recordings' 7 empty groups mint whole once the layer keeps the
sender's last group. run1607 plays the three repeats from our file in lockstep, with the window record for record run1606's.

**Reading only**, one reader, no blind second reading:
- that `init_class` is the statics' only other writer (one grep over the export: `add_group` and `init_class` alone
  name `last_objects_sent`);
- the live test (`flags & 1`) and the captain branch of the list's build. The layer writes every selected object;
  §20.2's scripts select nothing dead.

**Ours, not the original's:**
- an object the scene does not hold goes with uid `u16::MAX`, where `add_group` drops a dead object from the list;
- the recording tests keep the statics per package slot. The original keeps one set per machine, and an AI's
  packages, if a host sent them, would share it. No recording on disk is read for that;
- the recordings carry no uids, so the tests give each object the scene's uid. They take an empty group to mean the
  sender's last full group with the uids unchanged, which is what `add_group`'s equality says.

**Not established:**
- **A group that repeats across a selection made again**: a press that selects the same object a second time sends
  no group until an order. The layer keeps `Sent` across a selection change, as `add_group` does, but only the
  capital's case is played.
- **The `Random::get` padding** that `add_group` adds when the game's semaphore bit 4 is set is not written. The
  layer's files never carry it, and no file the original played needed it.

## 21. A city's name, from its panel (item 4268)

*Item 4268, 2026-11-15. The score: `INPUT_KINDS` 16 → 17 of 26, and 2,336 → 2,346 of 2,429 orders (96.1 % → 96.5 %).
The census's next kind by share whose actor slot 0 of the minted game holds is `rename_city` (10): its actor is a
city, and slot 0's capital `0/2000` is one. `leader_options` (50) is the lobby's. The layer mints `rename_city` as
the city's name popup sends it. The renamed script mints 23 of 23 and the recorded renames 10 of 10. The original
plays the file (run1609).*

### 21.1 What the panel issues, and what the order does

- **The option**: `Options::exec@007188c0`'s option `0x117` takes the selection's first object
  (`GroupData::get_o`). It returns unless that object is a building (`ObjectData +0x8 & 0x20`), passes an
  `ObjectData::is` test, is finished (the type's `is_active`) and belongs to a city (`BuildData +0x72 >= 0`). Then it
  opens a `Popup` with `popup_id` 6 and `extra_data` the object, whose edit box holds the city's name (`City +0x90`)
  with a limit of `0x15` units.
- **The popup**: `Popup::on_modal_end@007c13f0`'s case 6, on OK, trims the spaces at both ends of the box's text. A
  line left empty sends nothing. A multiplayer game (semaphore bit 4) first shows "Renaming city…". Then it calls
  `CommandManager::issue_rename_city@009411d0(console who, o, text)`.
- **The command**: byte `0x4b`, `[who][o][22 units]`, `0x35` bytes, in a package of its own with no group. A name
  of more than `0x13` units is cut to `0x14`, and a NUL is written after it. The issuer copies its whole 22-unit
  stack buffer, so past the NUL ride whatever bytes the stack held (`Command::RenameCity::after_nul`; `RECGAME.md`).
- **The receiver**: `CommandPackage::process_rename_city@00944090` takes `objects[who][o]`. When its flag `0x20`
  holds, it assigns the name to the `City +0x90` of the city its `BuildData +0x72` names. It then asks
  `HotKeyGroups::find_group` for a group holding the object, to redraw its name. The receiver reads the name up to
  its NUL and never reads the stack bytes after it.
- **The dump**: `CityData::log_data@004895c0` writes the name bare, after `who`, in the `CITY` record (`CITIES=5`).
  The block parser keeps it as a key and the rest of the line as the value. `CityDump` does not carry it (§21.4).

### 21.2 What the layer does

- **The sim** (`crates/sim/src/cities/rename.rs`): `Sim::process_rename_city`, through the command door
  (`Command::process_rename_city`), writes `CitiesState::names` for the building's city. `Sim::city_name_written`
  reads it. The founding name (`City::generate_name`, the tribe's list) is not carried, so a city reads `None` until
  a rename writes it. **This touches `crates/sim`.** `BuildingScene::in_city` is a read.
- **The walk** (`crates/rondata/src/input.rs`): `RenameCity` is `process_rename_city` on the order's `who` and `o`.
  It was "not mapped" before.
- **The layer** (`crates/client/src/input.rs`): `Event::Rename`, the HUD's press. `input::renames` is the option's
  test. `Input::renaming` makes the entry line the popup's edit box, with `RENAME_LIMIT` (`0x15`) units. Return sends
  `input::rename`: trimmed, empty sends nothing, cut to `RENAME_SENT` (`0x14`) units, `after_nul` empty. Escape
  closes it with nothing sent. `rename_city` is added to `MINTS`.
- **The HUD** (`crates/client/src/hud.rs`): `rename_button`, one RENAME button three rows above the bottom edge at
  the right; `hud::event` routes a press on it; `paint` draws it.
- **The script** (`crates/rondata/src/script.rs`): `renamed()`, the unqueued script and `rename_city(0, 2000,
  "Attrition")` on `RENAME_FRAME` 6730 with no group.

**Stage 0.** On 6730 the capital is finished and in a city. Its RENAME button stands at (1822, 966) under the HUD's
1920 × 1080 (`RENAME_AT`; seen red pinned (0, 0)).

### 21.3 The counts and the file

- `INPUT_RENAMED`: **23 of 23**. The unqueued events, then a press on RENAME, `Attrition` typed and Return, all on
  6730, through the HUD and the layer under the opening camera, mint `script::renamed()`
  (`minted_renamed_at_the_opening_camera`).
- `INPUT_RENAMES`: **10 of 10** (seen red pinned (0, 0)). All ten are in two recordings: `17'27'47` renames `0/2010`
  Norwich and `0/2000` London on 8516 to 8528, and `20'17'33` renames `0/2000` Napata on 14401 to 15153. None carries
  a group. Each is minted from its building, RENAME, its name and Return. **All ten carry stack bytes past the
  terminator.** The count compares every field but those, and strictly it is 0 of 10. The receiver never reads them.
- `minted_rename_edges`: the spaces trimmed, 22 typed units kept as 21 and sent as 20, a blank line sends nothing,
  Escape. No box opens for another slot's building, an unfinished one, or one in no city.
- `INPUT_KINDS` (17, 26), `INPUT_KINDS_ORDERS` (2,346, 2,429); `NOT_MINTED` drops `rename_city`.

**The file.** `~/ron-golden/recordings/item4268-renamed-greatlakes-24000.rcx`, 59,591 bytes, SHA-256
`3bea7e5cd23969ae34ba40d28b428abeb22384574c96aed7b70ecc40269067e4` (`the_renamed_minted_packages_round_trip`;
seen red pinned 0). It is the repeated file's packages, each with its frame, slot and stamp, then the rename on 6730,
stamped 24. The closing stamp goes from 24 to 25. The client's events through the HUD write it byte for byte.

### 21.4 The playback, and the order's effect

**run1609** (`docs/RUNS.md`) is run1607's line with the renamed file and `CITIES=5` added to the window's detail, so
the `CITY` record prints the name. The receipt names the file's SHA-256. Draws agree on 7,000 of 7,000 frames, count
and sequence, and 300 records are compared whole, with none parted (`RENAMED_WALKED`, pinned before the take was
read; `the_original_s_playback_of_the_renamed_file_walks_in_lockstep`). run1607's take could not have told the files
apart: it prints no `CITY` record, and the order moves nothing the record diff reads.

**The order's effect.** The capital's name, slot 0's `CITY` record with `o` 2000, its bare line after `who`
(`name_effects_theirs`), against our walk (`name_effects_ours`). Both were pinned before the take was read. Ours was
seen red pinned empty:

| frame | run1609 | ours | ours without the order (the repeated file) |
| --- | --- | --- | --- |
| 6730 | Napata | none (the founding name is not carried) | none |
| 6731 | Attrition | Attrition | none |
| 6999 | Attrition | Attrition | none |

`Napata` is the same lobby's capital in run1579's `CITY` record. From 6731 on the two sides are equal, and the order
is what moves ours (`the_renamed_minted_script_s_effects_on_our_walk`).

### 21.5 Confidence, and what is not established

The option's tests, the popup's trim and the issuer's cut are read from the decompile, one reading each. The playback
backs the command's bytes and the receiver's write (§21.4).

- **The founding name.** The sim does not carry `City::generate_name`'s list, so our side has no name until a rename.
  The effect agrees from the frame after the package.
- **`CityDump` does not carry the name.** The effect test reads the bare line itself. Adding it to the reader
  would change the oracle cache's generation for every lane, and only this test reads it.
- **The arm's `ObjectData::is` test** (`vtable +0xb8`) is not read by the layer. Neither is `Group::can_activate`;
  the layer asks for the slot's own building instead.
- **A rename from a building that is not the centre.** Any finished building in a city opens the popup. Only the
  capital is played.
- **The box's starting text.** The original's box opens on the city's current name; ours opens empty (below).

**Ours, not the original's:**

- The RENAME button and where it stands. The original opens the popup from the city's name on the selected panel.
- The box opens empty, because the scene does not carry the founding name.
- A name cut inside a surrogate pair keeps the pair whole or drops it.

## 22. A hot key: ctrl and a key, over a selection (item 4270)

*Item 4270, 2026-11-15. The score: `INPUT_KINDS` 17 → 18 of 26, and 2,346 → 2,354 of 2,429 orders (96.5 % → 96.9 %).
The census's next kind by share is `hotkey` (8). What it names is one of a player's hot-key groups, `who × 18` plus
the key, and its contents, the package's selection. Slot 0 of the minted game holds both: its eighteen hot-key groups
are 0 to 17 of the original's 162 (run1562's whole dump on frame 91 prints them, group 10, F1, already holding the
capital `0/2000`), and the capital it selects. The layer mints the selection form, the only one the recordings
carry. The hot-keyed script mints 24 of 24 and the recorded hot keys 8 of 8. The original plays the file (run1610).*

### 22.1 What the key issues, and what the order does

- **The key**: `Console::on_key_down@007cc210` takes `0`..`9` as 0 to 9 and F1..F8 (`0x70`..`0x77`) as 10 to 17, after
  the key map and the nation hot keys (alt) have declined it. A computer leader's console (`leader_flags & 4` clear)
  selects an army instead. With ctrl (`0x20000`) and no shift (`0x10000`), and a selection, it calls
  `GroupOut::issue_hotkey@00708800(who × 0x12 + key)`; with an empty selection it adds a screen group itself (`clear`
  1, `valid` 1, the camera's point and zoom). ~~With ctrl and shift it is `Group::action_hotkey`, which issues nothing.~~
  With ctrl and shift it issues `hotkey` with `clear` 1 and `valid` 0, which empties the slot (§116.2, run on a packet);
  `action_hotkey` is an observer's arm.
- **The issuer**: `GroupOut::issue_hotkey` issues nothing in a playback (`semaphore & 0x10`). Otherwise
  `CommandManager::issue_hotkey@00941fd0(group, key, 0)` writes the package's group (`add_group`) and the command:
  byte `0x22`, `[group][clear][valid][x f32][y f32][zoom]`, `0x19` bytes. With a group, `clear` is 0; with the camera
  flag clear, `valid` is 0, `x` and `y` are −1.0 and `zoom` 0.
- **The receiver**: `CommandPackage::process_hotkey@009474d0`, with `clear` 0 and a package group, runs
  `HotKeyGroups::copy_group@00715120`: the package's pool group (the slot `process_group@0094a0c0`'s
  `Groups::push_group(…, 1)` handed back) is copied into the hot-key group. The fields copied are `who`, `num`, `ox`,
  `oy`, `o_dist`, `o_angle`, `buildings`, `speed` (`+0x40`) and the six per-member arrays, and `stamp` becomes the
  frame. Then `valid` (`+0x9d8`) is 0 and the slot's name is redrawn for the console's own. With `clear` 1 it empties
  the slot (`num` 0, `valid` 0) and, with `valid`, writes the camera's point and zoom.
- **The array**: `HotKeyGroups`, `0xa2` groups, apart from the pool. `HotKeyGroups::clear@00715230` gives each its
  index as `id`, `priority` 1, `army` and `form` −1. A whole dump (`@dumpall`) prints it under `HOTKEYGROUPS`,
  one `HOTKEYGROUPDATA` each with its `GROUPDATA` nested, then `loc_x`, `loc_y` and `valid` (run1562, run1610). Which
  writer prints it there is not read: run1610's trace does not enter `GameLog::dump_hotkey_groups`. No checksum line
  reads the array: `check_groups` walks the pool.

### 22.2 What the layer does

- **The sim** (`crates/sim/src/groups/hotkey.rs`): `Sim::process_hotkey`, through the command door
  (`Command::process_hotkey`), copies the pool slot the player pushed last (`Groups::last_group`) into
  `OrdersState::hotkeys` at the command's index, as `copy_group` does, with `stamp` the frame and `valid` 0; `clear` 1
  empties it. `Sim::hotkey_slot` reads it. **This touches `crates/sim`.**
- **The walk** (`crates/rondata/src/input.rs`) pushes the package's live selection, then copies
  its pool slot. A unit captain brings its squad. The first accepted member determines whether the group
  holds units or buildings. A repeated selection checks the saved object IDs before adding members.
  Run1824 records all seven units naming pool slot 199 after the five-object package on frame 9233.
  [Item 4644](journal/2026-11-24-item-4644.md)
- **The layer** (`crates/client/src/input.rs`): `Event::Hotkey(key)`. With a selection and no entry line open, it
  sends the selection's `group` and `hotkey(who × HOTKEY_SLOTS + key, 0, 0, HOTKEY_NO_CAMERA, HOTKEY_NO_CAMERA, 0)`.
  `HOTKEY_SLOTS` is `0x12`; `HOTKEY_NO_CAMERA` is −1.0f's bits, a constant, so no float is computed. `hotkey` is added
  to `MINTS`.
- **The window** (~~`crates/client/src/main.rs`~~ `crates/client/src/hotkeys.rs`, §116.5): ctrl and `0`..`9`, or
  F1..F8, send `Event::Hotkey`.
- **The script** (`crates/rondata/src/script.rs`): `hotkeyed()`, the renamed script and, on `HOTKEY_FRAME` 6740, the
  capital's group (repeating the last one sent, so no objects) and `hotkey(1, 0, 0, −1.0, −1.0, 0)`.

**Stage 0.** A key has no pixel. On 6740 the capital, the selection the key copies, is slot 0's and standing
(`minted_hotkeyed_at_the_opening_camera`), and hot-key group 1 is empty on our walk (§22.4).

A hot key can change during training. In run1826 factory 3/2045 rallies
on unit 27, a member of hot-key slot 55. The next trainee, 34, joins the
same hot key. Run1826 prints seven then eight members, with the group's
stamp changing from 9233 to 9601, role to 262400 and both speeds to 30.
The original's unit and group checksum lines independently match the
factory exit. [Factory and hot-key records](journal/2026-11-24-item-4646.md)

### 22.3 The counts and the file

- `INPUT_HOTKEYED`: **24 of 24**. The renamed events, then ctrl and `1` on 6740, through the HUD and the layer under the
  opening camera, mint `script::hotkeyed()`.
- `INPUT_HOTKEYS`: **8 of 8** (seen red pinned (0, 0)), on every field, the `group` before each included. All eight
  are in the 2017 sample, slot 3's groups 55, 57, 58 and 59 (keys 1, 3, 4 and 5) on 973 to 12303; each carries a
  group in full, of buildings or of units, `clear` 0, `valid` 0, −1.0 and −1.0, `zoom` 0. Each is minted from a fresh
  layer whose selection is the package's group, and ctrl with `group − 3 × 18`.
- `minted_hotkey_edges`: no selection sends nothing; a key past F8 sends nothing; slot 1's F8 is group 35; a key
  while the entry line is open sends nothing.
- `INPUT_KINDS` (18, 26), `INPUT_KINDS_ORDERS` (2,354, 2,429); `NOT_MINTED` drops `hotkey`.

**The file.** `~/ron-golden/recordings/item4270-hotkeyed-greatlakes-24000.rcx`, 59,605 bytes, SHA-256
`69906463b386719fc9ff0144d75b5c589d4b45c79a90ab8c657f952b3fa0d65c` (`the_hotkeyed_minted_packages_round_trip`; seen
red pinned 0). It is the renamed file's packages, each with its frame, slot and stamp, then the hot key's package on
6740, stamped 25. The closing stamp goes from 25 to 26. The client's events through the HUD write it byte for byte.

### 22.4 The playback, and the order's effect

**run1610** (`docs/RUNS.md`) is run1609's line with the hot-keyed file, `CITIES=5` taken out, and whole dumps
(`@dumpall`) on 6740 and 6741. The receipt names the file's SHA-256. Draws agree on 7,000 of 7,000 frames, count and
sequence, and 300 records are compared whole, with none parted (`HOTKEYED_WALKED`, pinned before the take was read;
`the_original_s_playback_of_the_hotkeyed_file_walks_in_lockstep`).

**Where a whole dump falls.** A `@dumpall` on frame N is written inside the take's `FRAME N` block after that frame's
packages ran: block 6740 already holds the slot the hot key wrote, stamped 6740. So it is our walk's state at N + 1
(`DUMPALL_LAGS`), where the end-frame records of the same block are its state at N (§21.4's `CITY` on 6730 still
prints the founding name). run1610 therefore held no dump from before the package, and **run1611** plays the same file
to 6745 with one whole dump in block 6739.

**The order's effect.** Slot 0's hot-key group 1, the `HOTKEYGROUPDATA` record's every field (`hotkey_effects_theirs`),
against our walk's slot (`hotkey_effects_ours`). Both were pinned before either take was read. Ours was seen red
pinned empty, and the reader's first form red on the wrapper's fields read twice:

| our frame | the take's block | the original | ours | ours without the order (the renamed file) |
| --- | --- | --- | --- | --- |
| 6740 | run1611 6739 | `num 0`, `stamp 0`, no member | the same | the same |
| 6741 | run1610 6740 | `who 0`, `num 1`, `buildings 1`, `stamp 6740`, `list[0] 2000`, offsets, positions and angle 0 | the same | `num 0`, `stamp 0` |
| 6742 | run1610 6741 | the same as 6741 | the same | `num 0`, `stamp 0` |

On every row the fields `copy_group` does not write read as `HotKeyGroups::clear` left them (`army` and `form` −1,
`priority` 1, the rest 0), with `loc_x`/`loc_y` 0.0 and `valid` 0. The order is what moves ours
(`the_hotkeyed_minted_script_s_effects_on_our_walk`).

### 22.5 Confidence, and what is not established

The key's arms, the issuer and the receiver are read from the decompile, one reading each; `copy_group`'s field list
is read off its offsets against `GroupData`'s type record. The playback backs the command's bytes and the copy into
the slot the command names (§22.4).

- **A selection of units.** Run1825 covers the recorded assignment of slot 55. Run1826 covers a factory trainee
  joining the target’s slot. Run1827 controls show that a retired member keeps its place and offsets. An append
  preserves the existing role bits. A duplicate or a full slot leaves the stamp and stored speeds alone.
  [Slot captures and controls](journal/2026-11-24-item-4646.md)
- **A closing unit leaves its owner's slots** (item 4835, `Sim::hotkeys_kill`; *diff-backed* on run1844's 17192):
  `HotKeyGroups::kill@00714e30`, from `Unit::close@0060ee50:288` for an owner below 8, runs each holding slot's
  `Group::kill(o, who, 0, 1)@00714110`: a figure hands the call to its captain, the `o_down` chain goes first, the six
  arrays shift down, `num` drops, the stamp is the frame (`Group::clear(-1)` at 0), and `speed`/`new_speed` are the new
  leader's. A member whose `+0x80` equals the slot's id `k` (`HotKeyGroups::clear`'s) is cleared. The first slot left
  with members names a successor (`list[0]` for buildings, else `find_leader`), and `Build::replace_gather` renames an
  action-3 point on the dying unit's captain to the successor's captain rather than dropping it to the ground. Who=3's
  Barracks `3/2047` held `(139, 3, 3)`; `3/139` (TI 230) closed on 17191 in hot key 1's slot 55, and theirs' 17192
  reads `(107, 3, 3)`. Not carried: `disband` (`+0x28`) zeroed, and `update_name`, which is the interface's.
- **The slot's remaining writers** include `find_group` (a rename, `docs/GROUPS.md`), and whatever puts the capital in
  F1 before the first frame. A slot no hot key wrote reads as `HotKeyGroups::clear` left it.
- **The screen group** (ctrl and a key with nothing selected) is not minted: its `x` and `y` are the camera's floats.
- ~~**The ctrl-and-shift arm** (`Group::action_hotkey`) and the plain key's recall of a group are the interface's and
  issue nothing; they are not built.~~ Read wrong for ctrl and shift, which empties the slot by an order; the recall
  issues nothing. Both are run in §116 and not built.

- **Entered by a capture** (item 4378, run1671b; `rondata::blind::TRACES`): ctrl and 1 over the selected capital in a live game enter `GroupOut::issue_hotkey`,
  `CommandManager::issue_hotkey` and `process_hotkey` on 724.

**Ours, not the original's:**

- The layer reads ctrl from the window's modifiers; the key map's own bindings are not consulted.
- Ctrl and F3 is a hot key; F3 alone is the pause (§13).

## 23. A garrison: the unit's button, and its pick (item 4273)

*Item 4273, 2026-11-15. The score: `INPUT_KINDS` 18 → 19 of 26, and 2,354 → 2,360 of 2,429 orders (96.9 % → 97.1 %).
The census's next kind by share is `garrison` (6). All six recorded orders have the same form: the selection's
`group`, then `garrison(ox, whom, 2)` into one of the slot's own buildings. Five are the 2017 sample's (slot 3, into
2037, 2045 and 2047, two of them with an empty group) and one is in `20'17'33` (slot 0, a Citizen into `0/2000`).
Slot 0 of the minted game holds both the actor and the target. On 6750 its six Citizens each pass the type test into
the capital `0/2000`, which is finished, has limit 10 and holds nobody. The layer mints the button-and-pick form. The
garrisoned script mints 25 of 25, and the recorded garrisons mint 6 of 6. The original plays the file (run1613).*

### 23.1 What the button and the pick issue

- **Two issuers write the same bytes.** `GroupOut::issue_garrison@0070a9b0(ox, whom, queue)` writes the package's
  group (`add_group`), then command `0x14`, `[ox][whom][queue]`, `0xd` bytes. In a playback it issues nothing
  (`semaphore & 0x10`). `CommandManager::issue_garrison@00941a70` is the same without that test.
- **The right press.** `Console::execute_at_cursor@007c6630` issues a garrison with `QUEUE_NEW` on one of the slot's
  own buildings, when the building's type has a garrison limit and `GroupData::test_garrison` passes. It does so only
  with the profile's `0x200` set, the advanced option (§6), so the layer has no right-press arm.
- **The button.** `UnitOut::make_options@00615fc0` adds `OPTION_GARRISON` to a unit's panel by its type
  (`ptype +0x218`, `unit_flags & 0x1800` and three type tests). `Options::exec@007188c0` calls
  `Options::do_garrison@0071d6b0`. With a selection that can act (`Group::can_activate`) and is not of buildings, it
  sets `selecting_spot` and the cursor. With its argument set, which is the key path, it picks at the cursor at once.
- **The pick.** `Options::picked_spot@00721c40`'s `OPTION_GARRISON` arm looks for an allied building under the
  pick, as `find_target(SEARCH_ALLIED, 2, FILTER_ALL)`. If it finds none it returns before `reset`, so the pick
  stands. Otherwise it calls `reset`, asks the building for a nonzero garrison limit
  (`BuildTypeData::get_garrison_limit`), and on `GroupData::test_garrison@0070b320` issues
  `issue_garrison(ox, whom, QUEUE_NEW)`. Failing the limit, it moves on to a second arm, for a selection holding type
  `0x136`.
- **`test_garrison`** refuses a group of buildings, an empty group and a target below 0. Otherwise it walks the
  members. The first member alive that `UnitData::can_garrison@006099a0` admits decides the answer. That test needs
  a building (`+8 & 1`), valid (`+0x20`), finished (`+0x4c`), whose type `UnitTypeData::can_garrison` admits the
  member's type. The member fits if `num_inside(0)` plus its slots is at most the limit. A decoy (`unit_masks & 1`)
  takes no slots; any other unit takes its type's `control_cost` (`+0x2f0`, named by the type record).

### 23.2 What the layer does

- **The scene** (`crates/sim/src/observe.rs`, reads only): `BuildingScene::garrison_limit` and `inside`
  (`Sim::garrison_limit`, `Sim::num_inside`). `UnitScene::garrison_cost` holds the slots, and `UnitScene::enters` the
  owner's buildings with a limit whose type admits the unit's (`Sim::can_garrison`). **This touches `crates/sim`.**
- **The HUD** (`hud::garrison_button`): with a unit selection one of whose members `enters` somewhere, one button,
  GARRISON, two rows above the bottom edge at the right. A press on it is `Event::Garrison`.
- **The layer** (`crates/client/src/input.rs`): `Event::Garrison` with a unit selection sets `Input::garrisoning`. The
  next left press is the pick. `View::own_building` takes the nearest of the slot's buildings within `PICK_RADIUS`,
  and none keeps the pick. On one, `input::garrisons` is `picked_spot`'s arm and `test_garrison` read as above. It
  mints the selection's `group` and `garrison(o, who, 2)`, or nothing, and the pick is spent either way. A right
  press drops the pick. `garrison` is added to `MINTS`.
- **The walk** (`crates/rondata/src/input.rs`): unchanged. The pump already takes `garrison` through
  `group_garrison`.
- **The script** (`crates/rondata/src/script.rs`): `garrisoned()` is the hot-keyed script and, on `GARRISON_FRAME`
  6750, the Citizen `GARRISON_CITIZEN` `0/2`'s group in full and `garrison(2000, 0, 2)`.

**Stage 0** (`minted_garrisoned_at_the_opening_camera`), on 6750 at the opening camera:
- the Citizen `0/2` (`TypeIndex` 50) stands at pixel (1369, 468), gathering at the farm `0/2007`; it takes 1 slot
  and `enters` `[2000]`;
- the capital stands at pixel (1127, 521), finished, with limit 10 and nobody inside;
- the GARRISON button's centre is (1822, 1010).

### 23.3 The counts and the file

- `INPUT_GARRISONED`: **25 of 25**. The events are the hot-keyed ones, then three presses on 6750: the Citizen, the
  button and the capital. Through the HUD and the layer they mint `script::garrisoned()`. Seen red pinned 24.
- `INPUT_GARRISONS`: **6 of 6** (seen red pinned (0, 0)), the package's orders whole without its camera. Each is
  minted from a fresh layer. Its selection is the package's group, or for an empty group the slot's last full one
  (`add_group`'s repeat, §20). Its units are admitted, and the building is finished with room. Then the button, and
  a pick on the building's anchor.
- `minted_garrison_edges` checks these cases:
  - the button only for a unit selection with a member admitted somewhere;
  - no pick for a building selection or no selection;
  - a pick on no building keeps the pick;
  - each of these spends the pick and mints nothing: a limit of 0, an unfinished building, a full building, a
    building that admits no member;
  - the first admitted member's slots decide;
  - a right press drops the pick.
- `INPUT_KINDS` (19, 26), `INPUT_KINDS_ORDERS` (2,360, 2,429); `NOT_MINTED` drops `garrison`.

**The file.** `~/ron-golden/recordings/item4273-garrisoned-greatlakes-24000.rcx`, 59,620 bytes, SHA-256
`913bfd801ff3c529af07420bed4c80997ef656d0f7aafedb0a3976f2cd4d38d2` (`the_garrisoned_minted_packages_round_trip`;
seen red pinned 0). It holds the hot-keyed file's packages, then the garrison's on 6750, stamped 26. The closing stamp
goes from 26 to 27. The client's events through the HUD write it byte for byte.

### 23.4 The playback, and the order's effect

**run1613** (`docs/RUNS.md`) is run1610's line with the garrisoned file and no whole dump. The receipt names the
file's SHA-256. **Draws agree on 7,000 of 7,000 frames**, count and sequence. Of the window's 300 records, **267 are
whole and 33 part**, from 6871 on (`GARRISONED_WALKED`, pinned before the read with none parted). The first parting
is the Scout `1/0`'s `damage`, ours 13 and theirs 16, and its `damage_frame`, ours 6837 and theirs 6870. Theirs is
`damage_o 7`, a blow of the Slinger `0/7` (the attacked script's) that lands in the original and not on our walk.
The order itself is whole. The parting is downstream of it, on a unit the garrison does not touch (parked 4273a, the
journal). run1610, the same window without the garrison, parts on no record.

**The order's effect.** The Citizen `0/2`'s record, read on both sides: position, `inside_up` and its orders by class,
front first (`garrison_effects_theirs`, `garrison_effects_ours`). Ours were pinned before the take was read and seen
red pinned empty. Ours without the order is the hot-keyed file's walk.

| frame | the original | ours | ours without the order |
| --- | --- | --- | --- |
| 6750 | (3576, 29688), outside, `gather` | the same | the same |
| 6751 | (3576, 29688), outside, `move`, `garrison`, `gather` | the same | `gather` |
| 6766 | (3456, 30048), outside, `move`, `garrison`, `gather` | the same | (3576, 29688), `gather` |
| 6767 | (3456, 30048), `inside_up 2000`, `gather` | the same | outside |
| 6999 | (3456, 30048), `inside_up 2000`, `gather` | the same | outside |

The walk compares `inside_up` on every unit of every record (`diff::harness`'s inside chain), so the Citizen inside
the capital is compared on all 233 records from 6767 to 6999.

### 23.5 Confidence, and what is not established

The issuers, the button, the pick and `test_garrison` are read from the decompile, one reading each. Their call
sites were checked. The playback backs the command's bytes and the Citizen's entry (§23.4).

- **The button's predicate.** When `make_options` offers GARRISON is read only as far as its tests. The HUD shows it
  for a member that `enters` somewhere.
- **The pick's second arm**, for a selection holding type `0x136`, is not minted.
- **An ally's building.** The scene names no alliance, so the pick names the slot's own buildings only.
- **Entered by a capture** (item 4378, run1671b; `rondata::blind::TRACES`): KEYMAP_OPTION_GARRISON over the Chariot enters `Options::do_garrison` on 924. Its pick
  is not read off that take.
- **The capital's `inside_down`** is written on its `BUILDDATA` record and not parsed (`gamelog::BuildDump`). The
  walk compares the Citizen's `inside_up` on every record.
- **The right press** with the profile's `0x200` set (§6) is not minted.
- **The Slinger's blow on 6870** (§23.4): run1613 parts 33 of 300 records from 6871 on, on the Scout `1/0`'s damage.
  ~~Where it begins is not read (4273a).~~ ~~The stone leaves on 6863 on both sides and lands a frame later on ours
  (§24.5, item 4276). Its flight time is not read.~~ Settled by §25 (item 4277): the stone is `0/9`'s of 6868, loosed
  from piece 384's planar row two units off the original's bay; run1613 is whole, 300 of 300.

**Ours, not the original's:**

- Where the GARRISON button stands, its label, and when it shows.
- A right press drops the pick.

## 24. A building's infinite queue: the buildmask (item 4276)

*Item 4276, 2026-11-15. The score: `INPUT_KINDS` 19 → 20 of 26, and 2,360 → 2,365 of 2,429 orders (97.1 % → 97.4 %).
The census's next kind by share after `leader_options` is `buildmask` (5). All five recorded
orders are slot 3's in the 2017 sample, each a `group` of `2019` (empty when it repeats the last one sent) and
`buildmask(64, 1)`. Slot 0 of the minted game holds the actor: its capital `0/2000` is a training building, finished,
whose queue is empty on 6760, so the script queues a Citizen there first and then presses the infinite-queue button.
The buildmasked script mints 27 of 27, and the recorded buildmasks mint 5 of 5. The original plays the file
(run1614).*

### 24.1 What the button issues, and what the order does

- **The button.** `IFaceSelected::on_button_clicked@00826e00`, the selected panel's buttons, sends
  `Options::exec(OPTION_INFINITE, o)` for four of its buttons, told apart by name. The keymap also binds
  `OPTION_INFINITE` (`keymap_strings[0xc1]`).
- **The arm.** `Options::exec@007188c0`'s case `0x40` (`OPTION_INFINITE`) tests only that the console's selection is of
  buildings (the select group's `buildings` byte). On that it flashes the group and calls
  `GroupOut::issue_buildmask@00708820(0x40)`. Any other selection falls through to the case below it, `do_formation`.
  `Options::set_air_repeat@0071c740` is the same issuer's other caller, with `0x80` for an airbase's repeat.
- **The issuer.** `issue_buildmask` writes nothing in a playback (`semaphore & 0x10`). Otherwise it writes the
  package's group (`add_group`, with its repeat, §20), then command `0x21`, `[mask][1]`, 9 bytes. `set` is always 1.
  `CommandManager::issue_buildmask@00941f80` is the same without that test.
- **What it does.** `CommandPackage::process_buildmask@00947680` calls `Group::action_buildmask@006fc9a0(mask, set)`
  on the package's group. It toggles and never reads `set`. Each member that is active and that
  `WallData::valid_buildmask@0063e2a0` admits gets the bit: set if it lacks it and every admitted member before it was
  set, cleared otherwise. For `0x40`, `valid_buildmask` admits a member whose `BuildData::can_infinite@0062d4d0`
  passes: a training building with a unit's train job queued (types `0x32` to `0x19d`) that its owner may build. The
  port has had this since item 877 (`sim::Sim::action_buildmask`, `docs/GOLDEN.md` §33), with the re-queue at a train
  job's finish (`Sim::requeue_infinite`).

### 24.2 What the layer does

- **The HUD** (`hud::infinite_button`): with a building selection one of whose members is a training building of the
  slot's own (`BuildingScene::trains`), one button, INFINITE, three rows above the bottom edge, left of RENAME. A
  press on it is `Event::Infinite`.
- **The layer** (`crates/client/src/input.rs`): `Event::Infinite` with a building selection mints the selection's
  `group` and `buildmask(INFINITE_MASK, 1)`, `INFINITE_MASK` being `0x40`. Any other selection, or an open entry
  line, mints nothing. Whether a member takes the bit is left to the walk, as the original leaves it to
  `process_buildmask`. `buildmask` is added to `MINTS`.
- **The walk** (`crates/rondata/src/input.rs`): the pump takes `buildmask` through `group_buildmask`, the golden
  harness's entry since item 877.
- **The script** (`crates/rondata/src/script.rs`): `buildmasked()` is the garrisoned script and two packages more:
  - on `BUILDMASK_TRAIN_FRAME` 6760, the capital's `group` in full and `queue_up(CITIZEN, 1)`;
  - on `BUILDMASK_FRAME` 6762, the `group` as no objects and `buildmask(BUILDMASK_INFINITE, 1)`.

**Stage 0** (`minted_buildmasked_at_the_opening_camera`), on 6760 at the opening camera:
- the capital stands at pixel (1127, 521). It is finished, a training building, and its queue is empty;
- with the capital selected, the Citizen's button centre is (128, 1054), and the INFINITE button's is (1634, 966).

### 24.3 The counts and the file

- `INPUT_BUILDMASKED`: **27 of 27**. The events are the garrisoned ones, then three presses: the capital and the
  Citizen's button on 6760, and the INFINITE button on 6762. Through the HUD and the layer they mint
  `script::buildmasked()`. Seen red pinned 0.
- `INPUT_BUILDMASKS`: **5 of 5** (seen red pinned (0, 0)), the package's orders whole. Each is minted from a fresh
  layer. Its selection is the package's group, or for an empty group the slot's last full one, and the press is the
  INFINITE button.
- `minted_buildmask_edges` checks these cases:
  - the button only for a building selection with a training building of the slot's own;
  - nothing minted for a unit selection, for no selection, or with the entry line open;
  - a building that takes no bit still mints;
  - the same selection again sends its `group` as no objects.
- `INPUT_KINDS` (20, 26), `INPUT_KINDS_ORDERS` (2,365, 2,429); `NOT_MINTED` drops `buildmask`.

**The file.** `~/ron-golden/recordings/item4276-buildmasked-greatlakes-24000.rcx`, 59,637 bytes, SHA-256
`5e5166341d5c4d503d0ff18cee38e123a95a40a4d35b9fe838abc8c7ceea1ecb` (`the_buildmasked_minted_packages_round_trip`;
seen red pinned 0). It holds the garrisoned file's packages, then the two on 6760 and 6762, stamped 27 and 28. The
closing stamp goes from 27 to 29. The client's events through the HUD write it byte for byte.

### 24.4 The playback, and the order's effect

**run1614** (`docs/RUNS.md`) is run1613's line with the buildmasked file. The receipt names the file's SHA-256.
**Draws agree on 7,000 of 7,000 frames**, count and sequence. Of the window's 300 records, **173 are whole and 127
part**, from 6871 on (`BUILDMASKED_WALKED`, pinned before the read with the garrisoned file's 33). Every parting is the
Scout `1/0`'s `damage` and `damage_frame`, and nothing else. The first is the garrisoned file's (4273a, §24.5): ours
13 and theirs 16 on 6871, `damage_frame` ours 6837 and theirs 6870. The blows after it drift: theirs land on 6900 and
6930, ours on 6871 and 6920. So more records part than in run1613, where the two sides met again from 6904.

**The order's effect.** The capital's `build_masks & 0x40` and its queue's job counters, front first, read on both
sides (`buildmask_effects_theirs`, `buildmask_effects_ours`). Ours were pinned before the take was read and seen red
pinned empty. Ours without the order is the same file without the button's package.

| frame | the original | ours | ours without the order |
| --- | --- | --- | --- |
| 6760 | bit clear, queue empty | the same | the same |
| 6762 | bit clear, `[200]`, the Citizen queued | the same | the same |
| 6763 | **bit set**, `[300]` | the same | bit clear, `[300]` |
| 6999 | bit set, `[1900]`, the Citizen re-queued at the first one's finish | the same | bit clear, queue empty |

The walk compares `build_masks & 0x40` against the queue's `infinite` on every building of every record
(`diff::harness`, item 877), so the bit is compared on all 237 records from 6763 to 6999.

### 24.5 Confidence, and what is not established

The button's arm, the issuer and `can_infinite` are read from the decompile, one reading each.
`process_buildmask`, `action_buildmask` and `valid_buildmask` were read and run under the emulator against the port by
items 877, 2443 and 3200. The playback backs the command's bytes, the bit and the re-queue (§24.4).

- **Which buttons send `OPTION_INFINITE`.** `on_button_clicked` tells four of its buttons apart by name, through
  `int_str_array`; which panel draws them, and when, is not read. The HUD shows INFINITE for a training building.
- ~~**The key** bound to `OPTION_INFINITE` (`keymap_strings[0xc1]`) is not minted.~~ Q by default, minted by item 4868
  (`docs/RENDERER.md` §6.28, "The keymap's keys").
- **The airbase's repeat**, `Options::set_air_repeat`'s `buildmask(0x80, 1)`, is not minted. No recording carries
  it.
- ~~**The Slinger's stone on 6863** (4273a): the garrisoned and buildmasked playbacks part on it. The stone leaves on
  6863 on both sides: the Slinger `0/7`'s `recharging` reaches 0 there, and every compared field agrees. It hits the
  Scout `1/0` on 6870 in the original and on 6871 on ours, a flight of 7 frames against 8.~~ **Settled by §25** (item
  4277): `damage_o 7` names the group's captain, not the shooter. The stone is `0/9`'s, loosed on 6868, and it flies
  4 frames in the original and 5 here, because piece 384's planar row put its launch two units off. Both playbacks
  are whole, 300 of 300. The sub-bullets below are this line's old reading, kept as written:
  - Ruled out: the units' cell-chain words (`up`, `down`, `down_who`, `up_who`), which the walk does not compare.
    Ours equal the take's on every unit of every record from 6700 to 6872.
  - Why the hot-keyed game does not part: its Scout takes other blows. There the original's Slinger reads `up -1`
    on 6786 to 6795, not `up 4`, and the Scout's damage parts from the garrisoned game's from 6837.
  - What is left: the round's flight time (`combat::flight_time`, `(int)(sqrtf(n) / d)`) at its launch. No dump
    prints it without `AMMO`.

**Ours, not the original's:**

- Where the INFINITE button stands, its label, and when it shows.
- The script queues a Citizen before the button, so that a member takes the bit.

## 25. The garrisoned file's blow: the Slingers' bays (item 4277)

*Item 4277, 2026-11-15. The score: `GARRISONED_WALKED` (run1613) **33 → 0** of 300 records parted, and
`BUILDMASKED_WALKED` (run1614) **127 → 0**. Both playbacks are now whole: draws on 7,000 of 7,000 frames and 300 of
300 records. Two packets named the round (run1615, run1615b). The original's own `get_position`, swept on the second
packet, replaced piece 384's three planar release rows with bays. **This item touches `crates/sim`**
(`data::launch`).*

### 25.1 Which stone it was

4273a read the parting as the Slinger `0/7`'s stone, from `damage_o 7` on the Scout `1/0`. But `damage_o` is the
captain of the striking group (`do_damage` step 2, `combat::fight::delivery`), not the shooter. Our walk's ammo pool,
printed frame by frame over 6840..6935 on the buildmasked script, holds no `0/7` round between 6852 and 6922. Two
rounds are aimed at `1/0` around the parting:

- **`0/9`'s**, born on 6868 from `CHAR_ATTACK2` frame 22, 5 frames. It lands first: `damage` 13 → 16 on 6872,
  `damage_frame` 6871.
- **`0/8`'s**, born on 6866 from `CHAR_ATTACK2` frame 22, 8 frames. It lands next: 16 → 19 on 6873.

In run1614's dump, `1/0` reads 16 from 6871 (`damage_frame` 6870) and 19 from 6873. So only the first stone, `0/9`'s,
lands a frame early in the original.

### 25.2 The packets

Both takes are run1614's line with a packet (`docs/RUNS.md`, run1615 and run1615b).

- **Take 1**, at 6865: the original's pool is empty, and so is ours. Ours is empty from 6852 to 6865. The brief named
  6862, which is earlier still. A round is in memory only while it flies, so the packet has to be taken during the
  flight.
- **Take 2**, at 6869 (`tools/recomp/ammo.py`): two live slots.

| round | the original | ours, before |
| --- | --- | --- |
| slot 0, `0/8` → `1/0` | (3679, **31773**, 684) → (2676, 32736, 623), 4 of 8 | (3679, **31775**, 684) → the same, 4 of 8 |
| slot 1, `0/9` → `1/0` | (**3389, 32212**, 686) → (**2733**, 32740, 633), 2 of **4** | (3391, 32213, 686) → (2702, 32740, 633), 2 of 5 |

**Why two units cost a frame.** `Ammo::init` times the flight on the straight line to the unled landing, then pushes
the landing along the moving target's heading by its `avg_speed` times that time (`lead_landing`). The unled landing
is the same on both sides, x 2857:

- ours is 2702 + 5 × 31;
- theirs is 2733 + 4 × 31.

From (3391, 32213) to (2857, 32740) is 750.26; from (3389, 32212), 749.54. Ours truncates to 5 and theirs to 4, and
`proj_speed` 150 is the only integer `d` that does both (749.54 / 5 < d ≤ 750.26 / 5). The lead then scales with the
time: 155 against 124.

### 25.3 The bays

`get_position.py … entries 384` reads three `AttachPos` rows off run1615b: node 0 at frame 21 of `CHAR_ATTACK1`, 22
of `CHAR_ATTACK2` and 16 of `CHAR_ATTACK3`, `RData +0x88` 1.0. A `sweep` of each at every whole degree, then
`fit_bay.py`, admits one `launch::Bay` lattice region per row, matching all 361 headings:

| row | lattice points | bay (centroid): right, fwd, dz |
| --- | --- | --- |
| `CHAR_ATTACK1` 21 | 1,696 | 69,764, 67,823, 178 |
| `CHAR_ATTACK2` 22 | 273 | 41,238, 117,982, 151 |
| `CHAR_ATTACK3` 16 | 592 | −42,142, 113,256, 177 |

Each bay's height is the planar row's. The planar rows came from chapter two's stones (`docs/COMBAT.md` §22) and
run1603's one stone (§15.1). They leave `launch::MEASURED`, and the bays enter `BAYS`. The sweeps sit outside git,
under `~/ron-data/lab-experiments/2026-11-15-item-4277/sweeps/`.

**The value diff** (our walk on the buildmasked script, against run1615b and run1614):

- On 6869, `0/9`'s round: launch (3391, 32213) → (3389, 32212); landing x 2702 → 2733; `total_time` 5 → 4.
  `0/8`'s launch y 31775 → 31773. The packet's, field for field (`the_buildmasked_game_s_round_in_flight_is_the_packet_s`,
  seen red on the planar rows).
- On 6871, `1/0`'s `damage`: ours 13 → 16, theirs 16; `damage_frame` ours 6837 → 6870, theirs 6870.
- `BUILDMASKED_WALKED` 127 → 0; `GARRISONED_WALKED` 33 → 0. Draws on 7,000 of 7,000 frames on both.
- run1603's round (§15.1) is unchanged, field for field (`the_rallied_game_s_round_in_flight_is_the_packet_s`).

### 25.4 Confidence, and what is not established

**Backed by a diff:** run1615b's two rounds; run1613's and run1614's 300 records each, whole. Every heading of
piece 384's three rows, against the original's `get_position` (`the_original_s_release_agrees_at_every_heading_for_piece_384`,
with `RON_BAY_SWEEPS_384`; seen red with `fwd` 117,982 → 117,000: 324 headings disagree).

**Not established:**

- The bay is the centroid of its lattice region. Every point of the region reproduces all 361 whole-degree headings.
  Between them the original's float path and the bay's truncation are not compared, and neither is a heading off a
  whole degree, because `whole_degrees` rounds the facing first.
- Other games' Slinger stones move with the bays wherever the planar rows stood off them. The booking gate's corpus
  says whether any floor moved. This lane ran the five widening families and `minted::` (§25's journal).


## 26. A garrisoned unit's icon: the come-out (item 4280)

*Item 4280, 2026-11-15. The score: `INPUT_KINDS` 20 → 21 of 26, and 2,365 → 2,369 of 2,429 orders (97.4 % → 97.5 %).
The six kinds left (§26.1) were listed first. `leader_options` cannot be minted from our lobby page. Of the three that
tie at 4 orders, `come_out` is the one whose actor slot 0 of the minted game holds: the Citizen `0/2`, inside the
capital `0/2000` from 6767 on the garrisoned and buildmasked walks (§23.4). The layer mints it from the building
panel's icon for that unit. The came-out script mints 28 of 28, and the recorded come-outs 4 of 4. The walk gains
the order's processor, which is a `command` door in `crates/sim`. The original plays the file (run1616, §26.4).*

### 26.1 The six kinds left, and their issuers

Every order of the six on disk, read off the recordings (a scratch test, not kept):

| kind | orders | where | issuer | slot 0's actor |
| --- | ---: | --- | --- | --- |
| `leader_options` | 50 | every file's frame-0 package, one each | `Game::run@00584590` → `LeaderOptionOut::update@006f1a60` → `CommandManager::issue_leader_option`, from `MiscAccess::my_leader_option` | the seat itself; no unit |
| `cheat_ai_toggle` | 4 | the bottle's, slot 0, on frames 6, 6, 101, 1507 | `ConsoleWin::run_cmd@007d6a70` case `0xc`, a cheat word | the console; no unit (§28: every computer seat's AI, not slot 0's) |
| `come_out` | 4 | the 2017 sample's, slot 3, `o` 59, 114, 92, 110 | `Options::exec@007188c0` case `0xaa` → `UnitOut::issue_come_out@00607be0` | **yes**: the Citizen `0/2` inside `0/2000` |
| `stance` | 4 | the 2017 sample's, slot 3, each `stance(−1)` on `2048` or a repeat of it | `GroupOut::issue_stance@0070b100`; no direct caller in the export | not read (§27: **yes**, the capital `0/2000`) |
| `disband` | 1 | the 2017 sample's, slot 3, `disband(0)` on `2008` | `IFaceSelected::on_button_clicked@00826e00`, `Options::do_disband@0071df20` → `GroupOut::issue_disband@0070a470` | not read (§29: **yes**, the Citizen `0/2`) |
| `unitmask` | 1 | the 2017 sample's, slot 3, `unitmask(0x100, −1)` on `0` | `Options::do_auto_explore@0071cbf0`, `Options::exec`, `Console::execute_at_cursor` → `GroupOut::issue_unitmask@00708880` | the Scout `0/0` (not taken) |

**`leader_options` is the profile's, not the lobby's.** `Game::init_rules_and_teams@00589bb0` resets
`my_leader_option` (`who` −1, the staging sentinel; `peasants` 0, `buildings` 0, `peasants_wait` 2; mask bits 1 and
3) and calls `LeaderOption::synch_with_prefs@006f1b50`. That copies `player_profile.prefs`' `peasants` and
`buildings`. It then turns five prefs bits into mask bits: `0x4000` → bit 1, `0x80000` → bit 3, `0x100000` → bit 4,
`0x8000` → bit 0, `0x800000` → bit 5. A set bit zeroes the word at `+0x18`, and a clear one sets it to 2 if it is
zero. `peasants_wait` becomes 2 when the prefs' own is nonzero, and 0 otherwise. The recordings fit this:
- The bottle's 49 carry `who` 0, mask `0x0a`, `+0x18` 2: prefs `0x4000` and `0x80000` set.
- The 2017 sample's carries `who` 3, mask `0x2a`, `+0x18` 0: `0x800000` set too.

Our lobby page holds what the `GAMEINFO` block prints, and nothing of the profile's. So it cannot mint the order as
it stands. Every file of ours carries a recording's value, `lo[0]`. That value changes nothing in the original:
`process_leader_options@009441d0` pushes onto units and buildings only the fields that differ from `init`'s. A minted
value other than that one reaches `Sim::process_leader_options` since item 5516 (§110.7).

**Item 4289: the layer mints it from its own prefs** (DECISIONS 136 §4). `rondata::prefs::Prefs` is the profile's
four fields the order reads (`prefs`, `peasants`, `peasants_wait`, `buildings`, the PDB's `PlayerPrefs_u_0_s_0`
names). `Prefs::FRESH` is what `PlayerProfile::default_profile@005ceca0` makes. `Input::leader_options(who)` mints it,
and no control is drawn. Every byte of the 0x21, by its writer:

| bytes | value (fresh) | writer |
| --- | --- | --- |
| 0 | `0x49` | `CommandManager::issue_leader_option@00942080`, `command_type` `'I'` |
| 1–4 `who` | 0 | the same, `MiscAccess::console->who` over the record's −1: the human's `who`, not the package's `play` |
| 5–8 `peasants` | 0 | `synch_with_prefs`, the prefs' `peasants`; `default_game@005d0220` writes 0 |
| 9–12 `peasants_wait` | 2 | `synch_with_prefs`, `-(prefs.peasants_wait != 0) & 2`; `default_game` writes 2 |
| 13–16 `buildings` | 0 | `synch_with_prefs`, the prefs' `buildings`; `default_game` writes 0 |
| 17–20 `bits` | 32 | `LeaderOption::LeaderOption@006f1db0` `0x20`, copied by `BitMask<8>::operator=@0042ef10` |
| 21–24 `size` | 4 | the same constructor; `operator=` copies it, then `size` bytes of `ptr` |
| 25–28 `flags` | 2 | `synch_with_prefs`: a set bit writes 0, a clear one 2 where it is 0, so 0 only when `0x800000` is set |
| 29 `ptr[0]` | `0x0a` | `synch_with_prefs`' five bits; bits 2, 6 and 7 stay as `init_rules_and_teams`' `memset` left them |
| 30–32 `ptr[1..3]` | 0 | the reset's `memset` of `(bits + 7) >> 3` = 4 bytes; nothing writes them after |

**The fresh profile is the original's default** (the first act). `PlayerProfile::load@005cb430` calls
`default_profile` when it finds no profile. That clears `prefs`, then `default_game` (`& 0xff6efefd | 0x0d0e4045`:
`0x4000` and `0x80000` set, `0x100000` and `0x800000` cleared, `0x8000` left at 0), the mouse lines, `default_video`
and `default_audio`. The word is `0x1f2e5055`. All three capture lanes' `PlayerProfile/Player.dat` hold `<PREFS
value="523128917"/>`, the same word whole, with `PEASANT_STANCE` 0, `PEASANTS_WAIT` 2 and `BUILDING_STANCE` 0. Those
are the struct's `+0x38`, `+0x3c` and `+0x40`, which the loader reads in field order. So the lanes' profile is the one
a fresh install makes. **The two values the recordings carry**: the bottle's 49 are `Prefs::FRESH` at `who` 0. The
2017 sample's is `who` 3 (its human slot is `who` 3 on play 0; its frame-0 package's `play` is 0, as every file's
is) with `0x800000` set as well. `minted_leader_options_equal_the_recordings` mints all 50 byte for byte
(`INPUT_LEADER_OPTIONS` 50 of 50, by profile fresh 49 and sample 1). Seen red three ways: pinned (0, 0), it read 50;
the first draft took the package's `play` for `who`, and the sample parted at 49; `size` perturbed to 5, it minted
0. `recgame`'s lobby recording (`start_walk::lobby_recording_with`) now builds frame 0 from `Prefs::FRESH` and holds
it to the donor's, so a minted file copies no package from a recording. The header is still the donor's
(`recgame::from_lobby`).

### 26.2 What the icon issues, and what the order does

- **The icon.** `Options::exec@007188c0` case `0xaa` names a unit, from the button. `ObjectData::get_inside` gives its
  container. If the container's vslot `0x18` answers 0, the container is not a unit but a building, and the arm calls
  `UnitOut::issue_come_out(unit)` and plays `S_EJECT_ACK`. Otherwise it calls `do_eject_all(−1)`, which is not minted.
- **The issuer.** `UnitOut::issue_come_out@00607be0`, under `check_accept_issue`, writes command `0x31` with the
  unit's own `who` (`+9`), `o` (`+0xa`) and `uid` (`+0x30`): `0xb` bytes, **with no group**.
- **What it does.** `CommandPackage::process_come_out@009465d0` takes `units[who][o]` when it is active and its `uid`
  is the command's, and calls `Unit::action_come_out@005e20b0`. That closes the unit's orders as
  `Group::action_return` does: `unit_masks &= ~0x4000000`, the path stack's length (`+0xc0`) to 0, `close_orders`,
  `clear_partial_path`, `update_action`. It then calls `come_out(this, 0)`, which this crate has carried since
  `docs/CITIES.md` §11 (`Sim::come_out`). A merchant arm comes in between: a unit of type index `0x34` or `0x35`
  inside a plain building of its own owner's that `is(0x1a4)` sets the leader's `0x2000000` bit and passes its trade
  route down its chain. That arm is not ported.

### 26.3 What the layer does, and the counts

- **The sim** (`crates/sim/src/units/come_out_order.rs`, **a `command` door in `crates/sim`**):
  `Sim::process_come_out(who, o, uid)` and `Sim::action_come_out(u)`, read as above, the merchant arm a SEAM. The
  order door forwards `process_come_out`. The scene gains `Scene::garrisons`, one `GarrisonScene` per squad captain
  inside a living building: the building's `o`, and the unit's `who`, `o`, `uid` and type index, in store and chain
  order. It is a read only.
- **The walk** (`crates/rondata/src/input.rs`): `come_out` goes to `process_come_out` on the order's own `who` and `o`.
  An order that names no live unit with that `uid` is a skip.
- **The HUD** (`hud::come_out_menu`): with a building selection, one icon, `OUT <o>`, per unit of the slot's own inside
  a selected building of its own (`input::garrisoned`), right to left, four rows above the bottom. A press on the
  `k`th is `Event::ComeOut(k)`.
- **The layer**: `Event::ComeOut(k)` with a building selection and the entry line closed mints `come_out(who, o,
  uid)` of the `k`th unit. It mints nothing for a unit selection, for an icon past the last, or for another slot's
  building. `come_out` is added to `MINTS`.
- **The script** (`crates/rondata/src/script.rs`): `came_out()` is the buildmasked script and one package more, on
  `COME_OUT_FRAME` 6780: `come_out(0, 2, COME_OUT_UID)`, the uid being 9.

**Stage 0** (`minted_came_out_at_the_opening_camera`), on 6780 at the opening camera:
- the capital stands at pixel (1127, 521);
- inside it, one unit: `0/2`, uid 9, type index 50;
- its icon's centre is (1822, 922).

**The counts.**
- `INPUT_CAME_OUT`: **28 of 28**. The events are the buildmasked ones, then two presses on 6780: the capital and the
  Citizen's icon. Through the HUD and the layer they mint `script::came_out()`. Seen red pinned 27.
- `INPUT_COME_OUTS`: **4 of 4** (seen red pinned (0, 0)), the package's orders whole without its camera. The command
  names no building, so each is minted from a selection of one building of the slot's own holding the unit (ours),
  and a press on its icon.
- `minted_come_out_edges` checks these cases:
  - one icon per unit of the slot's own inside;
  - none for another slot's building or a unit selection;
  - the second icon's order, carrying no group;
  - nothing minted for an icon past the last, another slot's building, a unit selection, or with the entry line
    open.
- `INPUT_KINDS` (21, 26), `INPUT_KINDS_ORDERS` (2,369, 2,429); `NOT_MINTED` drops `come_out`.

**The file.** `~/ron-golden/recordings/item4280-came-out-greatlakes-24000.rcx`, 59,649 bytes, SHA-256
`563fc717098372a61d7add8b1db4c42d84cc3d945fefd100e15e7620b3e57fc0` (`the_came_out_minted_packages_round_trip`;
seen red pinned 0). It holds the buildmasked file's packages, then the come-out's on 6780, stamped 29. The closing
stamp goes from 29 to 30. The client's events through the HUD write it byte for byte.

### 26.4 The playback, and the order's effect

**run1616** (`docs/RUNS.md`) is run1614's line with the came-out file. The receipt names the file's SHA-256. **Draws
agree on 7,000 of 7,000 frames**, count and sequence, and **all 300 of the window's records are whole**
(`CAME_OUT_WALKED`, pinned before the read with none parted). The walk compares `inside_up` on every unit of every
record, so the Citizen is compared out of the capital on all 219 records from 6781 to 6999.

**The order's effect.** The Citizen `0/2`'s record, read on both sides: position, `inside_up` and its orders by class,
front first (`garrison_effects_theirs`, `came_out_effects`). Ours was pinned before the take was read and seen red
pinned empty. Ours without the order is the buildmasked file's walk.

| frame | the original | ours | ours without the order |
| --- | --- | --- | --- |
| 6780 | (3456, 30048), `inside_up 2000`, `gather` | the same | the same |
| 6781 | (3432, 29880), outside, `gather` | the same | (3456, 30048), `inside_up 2000` |
| 6782 | (3432, 29880), outside, `gather` | the same | (3456, 30048), `inside_up 2000` |
| 6999 | (3576, 29688), outside, `gather` | the same | (3456, 30048), `inside_up 2000` |

The Citizen comes out on the frame after the order, south-west of the capital's centre. It keeps its gather order:
`come_out` closes what `close_orders` closes, and the gather survives it on both sides. By 6999 it is back at the
farm `0/2007`, at the point it stood on before the garrison (§23.4's 6750 row).

### 26.5 Confidence, and what is not established

- **One reading each**: the icon's arm, the issuer, `process_come_out` and `action_come_out`. The playback backs the
  command's bytes, `process_come_out`'s `uid` test on a live unit, and the Citizen's exit, its spot, its kept gather
  order and its walk back (§26.4). The `uid` test's refusal is not reached by any take.
- **The merchant arm** of `action_come_out` is not ported (parked 4280a, the journal).
- **The panel's icons.** Which garrisoned units the original's building panel lays out, in what order, and whether a
  selection of several buildings shows them all, is read only as far as `Options::exec`'s arm.
- **`do_eject_all`**, the arm for a unit inside a unit (a transport), is not minted.
- **Entered by a capture** (item 4378, run1671b; `rondata::blind::TRACES`): the console's `eval unit_eject_order(1, 7)` enters `UnitOut::issue_come_out` and
  `process_come_out` on 850, on the Hoplites inside a Barracks. That function's container test is the icon arm's.
  The icon itself is not pressed.
- ~~**`leader_options`** (§26.1): our lobby page holds no profile prefs, and the sim does not carry
  `process_leader_options`. A page row for the auto-manage prefs would mint the 50 through `synch_with_prefs`, but a
  file carrying any other value than the recordings' needs that processor first (parked 4280b).~~ Minted from the
  layer's own prefs, the fresh profile's, with no control (item 4289, §26.1). A value other than the fresh profile's
  is carried since item 5516 (§110.7). The sample's prefs word is known only in the five bits the
  order reads.
- ~~**`stance`'s issuer**: `GroupOut::issue_stance@0070b100` has no direct caller in the export. Its caller, and what
  `stance(−1)` on a building does, are not read.~~ Read in §27.1: `Options::do_stance@00721480` writes the order
  inline, and the building arm writes `Build +0x7e`.

**Ours, not the original's:**

- where the icons stand, their label and their order;
- the recorded come-outs' building, which their command does not name.

## 27. A building's stance: the STANCE button (item 4282)

*Item 4282, 2026-11-15. The score: `INPUT_KINDS` 21 → 22 of 26, and 2,369 → 2,373 of 2,429 orders (97.5 % → 97.6 %).
The four recorded stances are one person cycling a building's stance: `stance(−1)` on a full group `[2048]` (the
2017 sample, slot 3, frame 9189), then three repeats sent as no objects (9191, 9192, 15059). Slot 0 of the minted
game holds the actor: the capital `0/2000`, a finished training building whose stance kind is worker. The layer mints
the press from a STANCE button. The walk gains the building arm of `Group::action_stance`, and the sim stores
`Build +0x7e`, which it had computed. Both are in `crates/sim`. The original plays the file (run1617, §27.4).*

### 27.1 What the button issues, and what the order does

- **The button.** `Options::exec@007188c0` case `0x11` calls `Options::do_stance@00721480` with the button's own
  option, and case `0x12` calls it with −2. `do_stance` writes the order inline, under `check_accept_issue`: the
  selection's `group` (`add_group`, with its repeat, §20) and command `0x02`, `[stance]`, 5 bytes. That is why
  `GroupOut::issue_stance@0070b100`, the same bytes, has no direct caller in the export. The gate is
  `Group::can_activate(selection, 1, −1)` and then a negative option, or a selection whose stance kind is combat. It
  plays `S_CHANGE_STANCE`.
- **What it does.** `CommandPackage::process_stance@00949ed0` calls `Group::action_stance@0070d440` on the package's
  group.
- **The group's kind** is `GroupData::get_stance_type@0070d370`'s. For a group of buildings the leader is `list[0]`.
  When the leader's kind is none or caster, the first member of another kind wins. If none does, the result is caster
  when a caster was seen, and the leader's own kind otherwise.
- **The option.** Six options for combat, four for worker, two for caster or packer. A negative option steps from
  `GroupData::get_stance_option@0070bab0`: the modal byte over the live members of that kind, a tie going to the
  lowest option. −1 steps forward, `(cur + 1) % n`; −2 steps back, wrapping to `n − 1`.
- **The building arm** (`0070d440:79`–`:87`). Each live member of a building group whose kind matches, and for which
  `is_build` holds (never a wall), takes the option in `Build +0x7e`. The unit arm (`+0xb1`, the combat arms) has
  been ported since item 2165 (`docs/GOLDEN.md` §79).
- **What reads the byte.** `Build::train@0062f9b0` copies it into each unit it trains when the unit's stance kind is
  the building's own (`Sim::trained_stance`). So the press sets the stance of every Citizen a city trains from then
  on, and a worker's stance is what `orders/jobs.rs` reads.

The sim's `Sim::build_stance` comment named two writers of `+0x7e`, `process_leader_options` and
`set_auto_peasant_level`. It missed this third one, `action_stance`. It now names all three.

### 27.2 What the layer does

- **The sim** (**`crates/sim`**). `Building::stance_set` holds `+0x7e` once a press writes it.
  `Sim::build_stance` answers that byte, and `Build::init`'s computed one before it, so the builds checksum line, the
  dump diff and `train` all read the press. `Sim::action_stance_buildings(list, s)` is the building arm, read as
  above. The `command` door forwards it.
- **The walk** (`crates/rondata/src/input.rs`, `group_stance_any`). `stance` on the package's group: a group of
  buildings (every object 2000 and up) is pushed as `process_group` pushes one and takes the building arm; any other
  group takes `group_stance`, the unit arm. Before this item the walk skipped `stance` as "not mapped".
- **The HUD** (`hud::stance_button`). One button, STANCE, three rows above the bottom edge and third from the right.
  It shows for a selection of the slot's own units, or of buildings one of which is a training building of its own.
  A press on it is `Event::Stance`.
- **The layer.** `Event::Stance` with a selection and the entry line closed mints the selection's `group` and
  `stance(STANCE_CYCLE)`, −1. Whether a member takes the option is left to the walk, as the original leaves it to
  `action_stance`. `stance` is added to `MINTS`.
- **The script** (`crates/rondata/src/script.rs`). `stanced()` is the came-out script and one package more, on
  `STANCE_FRAME` 6790: the `group` as no objects (the capital is still the last group sent) and `stance(−1)`.

**Stage 0** (`minted_stanced_at_the_opening_camera`), on 6790 at the opening camera:
- the capital stands at pixel (1127, 521), finished and a training building;
- with it selected, the STANCE button's centre is (1446, 966).

### 27.3 The counts and the file

- `INPUT_STANCED`: **29 of 29**. The events are the came-out ones, then one press on the STANCE button on 6790, the
  capital still selected from the come-out's press. Through the HUD and the layer they mint `script::stanced()`.
  Seen red pinned 28.
- `INPUT_STANCES`: **4 of 4** (seen red pinned (0, 0)), the package's orders whole. Each is minted from a fresh layer.
  Its selection is the package's group, or for an empty group the slot's last full one, and the press is on the
  STANCE button.
- `minted_stance_edges` checks these cases:
  - the button for the capital, for a mixed pick holding it, and for a unit of the slot's own;
  - none for a farm (no training building), another slot's building or unit, no selection, or the entry line open;
  - the order is `group [2000]` and `stance(−1)`, and the same selection again sends its `group` as no objects.
- `a_stance_press_on_buildings_writes_their_byte_and_their_trainees_take_it` (sim): −1 and −2 with the wrap, a member
  of no stance kind left alone, and a unit trained afterwards taking the written byte.
- `INPUT_KINDS` (22, 26), `INPUT_KINDS_ORDERS` (2,373, 2,429); `NOT_MINTED` drops `stance`.

**The file.** `~/ron-golden/recordings/item4282-stanced-greatlakes-24000.rcx`, 59,661 bytes, SHA-256
`56c9882fe065b883c6b76931b5502c0c0db513df83dd9d8050fc2ebe4db879e4` (`the_stanced_minted_packages_round_trip`;
seen red pinned 0). It holds the came-out file's packages, then the press's on 6790, stamped 30. The closing stamp
goes from 30 to 31. The client's events through the HUD write it byte for byte.

### 27.4 The playback, and the order's effect

**run1617** (`docs/RUNS.md`) is run1616's line with the stanced file. The receipt names the file's SHA-256. **Draws
agree on 7,000 of 7,000 frames**, count and sequence, and **all 300 of the window's records are whole**
(`STANCED_WALKED`, pinned before the read with none parted). The walk compares the buildings' `stance` and the units'
on every record.

**The comparison can fail.** The came-out script, which has no press, walked against run1617 parts 209 of the 300
records. The first parting is on 6791: `0/2000` `stance`, ours 0 against theirs 1 (a scratch test, not kept).

**The order's effect.** The capital's `+0x7e`, and each unit of slot 0 from `0/10` on with its `+0xb1`, were read on
both sides (`stance_effects_theirs`, `stance_effects_ours`). Ours were pinned before the take was read and seen red
pinned empty. Ours without the order is the came-out file's walk.

| frame | the original | ours | ours without the order |
| --- | --- | --- | --- |
| 6790 | capital 0 | the same | the same |
| 6791 | **capital 1** | the same | capital 0 |
| 6866 | capital 1; `0/10` trained, stance 1 | the same | capital 0; `0/10` stance 0 |
| 6999 | capital 1; `0/10` 1, `0/11` 1 | the same | capital 0; `0/10` 0, `0/11` 0 |

The press steps the capital's worker byte from 0 to 1 on the frame after the package. Both Citizens its infinite
queue trains after the press (§24.4) take 1 from it. Their walk on stance 1 agrees with the original's to 6999.

### 27.5 Confidence, and what is not established

- **One reading each**: `do_stance`, `get_stance_type`'s building leader, `get_stance_option` and `action_stance`'s
  building arm. The playback backs the command's bytes, the step from the modal 0 to 1 on one worker building, and
  `train`'s copy into two Citizens (§27.4). Not reached by any take: the −2 arm, a group of several buildings, the
  none/caster leader scan, and the combat, caster and packer kinds on a building.
- **Which button carries −1.** Case `0x11` passes the button's own option. That the cycling button's option is −1
  is inferred from the recordings, which carry only −1. The panel's per-option buttons (an option ≥ 0) are not minted.
- **A unit selection** mints the same order and the walk takes it through `group_stance` (item 2165). No take of
  ours has played one minted from the button.
- **The key** (item 4868, `docs/RENDERER.md` §6.28): `KEYMAP_OPTION_STANCE` is shift T, `default_types` −3, a unit
  selection only. Under the fresh profile (`prefs & 2` clear) the original reaches a building's stance by neither
  cell nor key. The window's STANCE box goes beside the bar's cells, and a building's stance has no way in there.
- **`process_leader_options` and `set_auto_peasant_level`**, the other writers of `+0x7e`, are not ported
  (§26.1; parked 4280b).
- **Entered by a capture** (item 4378, run1671b; `rondata::blind::TRACES`): KEYMAP_STANCE_AGGRESSIVE (`keymap_options[177]` is OPTION_STANCE with 0) over the
  Hoplites enters `Options::do_stance`, `process_stance` and `action_stance` on 744. `GroupOut::issue_stance` was
  entered on 760, by the DLL's `@gstance` only, since nothing calls it (Loop 3473).

**Ours, not the original's:**

- where the STANCE button stands, its label, and when it shows (the original's gate is `can_activate`; the stance
  kind of the selection is not read by our HUD);
- the recorded stances' selection, which a repeated `group` does not carry.

## 28. The console's `ai off`: the AI toggle (item 4283)

*Item 4283, 2026-11-15. The score: `INPUT_KINDS` 22 → 23 of 26, and 2,373 → 2,377 of 2,429 orders (97.6 % → 97.8 %).
The four recorded toggles are the bottle's capture drivers' `ai off`, each alone in its package beside the frame's
camera (frames 1507, 101, 6 and 6 of four files of 2026-08-20 to 08-26). The brief's guess was that the toggle hands
slot 0 to the AI. **The reading kills it**: the order flips one global flag, `ai_off`, and the flag stops every
computer seat's AI and changes nothing a human's units do (`docs/INPUT.md` §11.4, §11.9). The sim already modelled
the flag and its three readers. What it lacked is the order: the walk skipped `cheat_ai_toggle` as "not mapped". The
layer mints it from a console line. The original plays the file (run1618, §28.4).*

### 28.1 What the console issues, and what the order does

The reading is one reader's, from the decompile.

- **The console.** `ConsoleWin::parse_cmd@007d6470` matches the line's first token against the command table and
  hands the rest to `ConsoleWin::run_cmd@007d6a70`. `run_cmd` has two switches: the console's, and the half the
  chat box's cheat line reaches. `ai` is case `0xc` of the console's alone, so no chat line can issue the toggle
  (`rondata::golden`'s `console_only`; `docs/ORACLE.md`, "The `~` console").
- **Case `0xc`.** With no argument it calls `CommandManager::issue_cheat_ai_toggle@00940fa0`. With an argument it
  compares three localised strings. The first goes to a debug arm. The second issues the toggle only while
  `*GameAccess::ai_off != 0`, and the third only while it is 0. Anything else is `invalid_use_msg(0xc)`. The
  second's guard turns the AI back on, so it is `on`; the third's turns it off, so it is `off`. That matches the
  console's own help, `ai on|off|debug`. The localised strings themselves were not read.
- **The command.** `issue_cheat_ai_toggle`, under `check_accept_issue`, adds command `0x40` with no body and no
  group (`docs/COMMANDS.md`).
- **What it does.** `CommandPackage::process_cheat_ai_toggle@00944d20` logs, then flips the flag when bit 2 of the
  game's first semaphore byte is clear: `ai_off = !ai_off`. `Game::action_cheat_ai_toggle` is the same
  statement and has no caller. Bit 2 is a multiplayer bit, so in a solo game the order always flips.
- **What reads the flag.** In a game, three readers: `Leader::production_ai@006c1960`'s head, `Leader::diplomacy
  @006bc950`'s head, and the computer block of `Unit::think@005f6e40:205` (`docs/INPUT.md` §11.4). The other two
  writers in the executable are `UnitBalance::init` and `UnitBalance::next`, the balance tool's, never a game's.

### 28.2 What the layer does

- **The sim** (**`crates/sim`**). `Sim::process_cheat_ai_toggle` (`crates/sim/src/ai/ai_toggle.rs`) flips
  `AiState::ai_off`, with the semaphore guard read as clear. The `command` door forwards it. The read door's
  `Scene::ai_off` copies the flag, because the console's `on` and `off` read it before they issue.
- **The walk** (`crates/rondata/src/input.rs`). `cheat_ai_toggle` calls the door. It used to be skipped as "not
  mapped". No walk on disk carries one: the four recorded toggles sit in files that no take pairs with a dump.
- **The console line.** `Event::Console` (the `~` key, under ours' `cheat_keys` since item 5472, §106) opens the entry line as the console's, which the HUD
  draws as `>` and the text. Return runs `Input::console_line`. It mints `cheat_ai_toggle` alone for `ai`, for
  `ai on` with the scene's flag set, and for `ai off` with it clear. Every other line mints nothing: the debug arm,
  an unknown argument, and every other console word. Escape closes the line. `cheat_ai_toggle` is added to `MINTS`.
- **The script** (`crates/rondata/src/script.rs`). `toggled()` is the stanced script and one package more:
  `cheat_ai_toggle` on `TOGGLE_FRAME` 6800, the console's `TOGGLE_TEXT`, `ai off`.

**Stage 0** (`minted_toggled_at_the_opening_camera`): on 6800 the scene reads the AI on, with two leaders, so
`ai off` issues. After the tick that consumes the package, the scene reads it off. The order has no pixel.

### 28.3 The counts and the file

- `INPUT_TOGGLED`: **30 of 30**. The events are the stanced ones, then on 6800 the console key, the six characters
  of `ai off`, and Return. Through the HUD and the layer they mint `script::toggled()`. Seen red with `ai on` typed:
  nothing mints, and the scene's flag stays clear.
- `INPUT_TOGGLES`: **4 of 4**, the package's orders whole. Each recorded toggle is the console's `ai off` typed by
  its slot with the AI on. Seen red with the scene's flag set: 0 of 4.
- `minted_console_edges` checks these cases:
  - `ai` toggles either way;
  - `ai off` only with the AI on, and `ai on` only with it off, without case;
  - `ai debug`, `ai maybe`, `human 1` and an empty line mint nothing;
  - the key inside an open line opens nothing, and Escape closes the line;
  - a line opened by Return is still chat's.
- `the_toggle_flips_the_flag_both_ways` (sim): the handler toggles and never sets, and the scene reads the flag.
- `INPUT_KINDS` (23, 26), `INPUT_KINDS_ORDERS` (2,377, 2,429); `NOT_MINTED` drops `cheat_ai_toggle`.

**The file.** `~/ron-golden/recordings/item4283-toggled-greatlakes-24000.rcx`, 59,670 bytes, SHA-256
`a8517d161243a7261e4c0206714061a6a20543bf7879b0092973f6495cbb8e83` (`the_toggled_minted_packages_round_trip`; seen
red pinned 0). It holds the stanced file's packages, then the toggle's on 6800, stamped 31. The closing stamp goes
from 31 to 32. The client's events write it byte for byte.

### 28.4 The playback, and the order's effect

**run1618** (`docs/RUNS.md`) is run1617's line with the toggled file. The receipt names the file's SHA-256. **Draws
agree on 7,000 of 7,000 frames**, count and sequence, and **all 300 of the window's records are whole**
(`TOGGLED_WALKED`, pinned before the read with none parted).

**The comparison can fail, both ways** (scratch tests, not kept). The stanced script, which has no toggle, walked
against run1618 parts 18 of the 300 records, and the toggled script against run1617 (the AI on) parts the same 18.
Draws part first on 6980 and records on 6982: `1/17`'s move `x`, 35640 with the AI on against 35448 with it off.
Between 6800 and 6980 the AI's decisions make no draw and no record difference on either side.

**The order's effect.** Slot 1's units whose current order carries a point were read on both sides with that point
(`toggle_effects_theirs`, `toggle_effects_ours`). The dump's `MOVEORDER`, `EXPLORETOORDER` and `ATTACKTOORDER` are
one move body on ours. Ours were pinned before the take was read and seen red pinned as the stanced walk's. Ours
without the order is the stanced file's walk, which our reader of run1617 agrees with on all four frames.

| frame | the original (run1618) | ours | the AI on (ours without the order = run1617) |
| --- | --- | --- | --- |
| 6800 | `1/0`, `1/4`, `1/23`, `1/28`, `1/29` at their points | the same | the same |
| 6801 | unchanged | the same | the same |
| 6982 | **`1/17` → (35448, 22968)** | the same | `1/17` → (35640, 22392) |
| 6999 | **`1/1` → (36408, 23928), `1/3` → (41784, 17016), `1/13` → (36792, 22776)**, `1/17` as on 6982 | the same | `1/1` → (36984, 23736), `1/3` holds no point, `1/13` → (36408, 22392), `1/17` → (35640, 22392) |

The other eight points on 6999 are the same in all three columns. **The handler on the original's side**
(`TOGGLE_ENTRIES`, pinned before the read): `CommandPackage::process_cheat_ai_toggle@00944d20` is first entered on
6799 in run1618, the tick that consumes 6800's package, and never in run1617.

### 28.5 What the playback can and cannot show

The toggle reaches every computer seat for the rest of the game. A take of 7,000 frames shows 200 of them, and it
shows them only through what the AI would have done in that span.

- **It shows** that the original enters the handler on the tick that consumes the package. It shows that the
  computer's next decisions stop: slot 1's Citizens keep the points their own gathering picks, where the AI on
  sends them elsewhere (`1/17` on 6982, three more by 6999). It also shows that nothing else parts: draws on every
  frame and all 300 records.
- **It cannot show** most of what the flag stops:
  - the AI's army, attacks and expansion, which this lobby does not reach before 7,000 in either case;
  - `Leader::diplomacy`'s head, which no diplomacy event in the window exercises;
  - `Unit::think`'s computer block, whose tail (`think_fish`, `think_scout`, the army join) no slot 1 unit reaches in
    the window. INPUT §11.10 reads that block as changing nothing for a computer's civilians.
  - `ai on` after `ai off`: the step machine left `Idle` by `production_ai`'s bail and entered again. No file of
    ours or the recordings toggles twice.
- **Slot 0 is the person's**, and the flag changes nothing its units do (INPUT §11.9, diff-backed on chapter seven).

### 28.6 Confidence, and what is not established

- **Backed by a diff**: the command's bytes (one byte, against the four recorded); the handler's entry on 6799; the
  effect on slot 1's pointed orders on four frames; lockstep over the window (§28.4).
- **One reading each**: case `0xc`'s three arms and which localised string is `on`. The playback plays `off` alone,
  and the recordings carry `off` alone. The semaphore guard is read as a multiplayer bit, not measured.
- **Not established**: the AI turned back on mid-game (§28.5), and the debug arm's effect (not minted).

**Ours, not the original's:**

- ~~the `~` key~~ (the original's entries 2 and 3 under ours' `cheat_keys` since item 5472, §106), the `>`
  prompt, and the console opening only while no line is open;
- the word and its argument compared without ASCII case and split on spaces; the original's tokenizer
  (`TokenString`) and `String::operator==`'s case rule are not read;
- the line's limit, which is the chat box's `0x80`; the console's own edit limit is not read;
- every other console word minting nothing.

## 29. A unit's disband: the DISBAND button (item 4287)

*Item 4287, 2026-11-15. The score: `INPUT_KINDS` 23 → 24 of 26, and 2,377 → 2,378 of 2,429 orders (97.8 % → 97.9 %).
The one recorded disband is the 2017 sample's, slot 3: `disband(0)` on its building `2008`. The first act read its
issuer and its handler. The actor is the selection's DISBAND (a panel button or the `OPTION_DISBAND` key, both through
`Options::exec`). The effect on a unit is a death that spends a draw. Slot 0 of the minted game disbands the
came-out Citizen `0/2`. The walk already held `Group::action_disband`'s two arms (items 3914, 3994; `docs/GOLDEN.md`
§161, §187); the recorded-order pump did not route `disband` to them. The original plays the file whole (run1623, §29.4).
This branch does not touch `crates/sim`.*

### 29.1 What the button issues, and what the order does

- **The actors.** `Options::exec@007188c0` case `0xf` calls `Options::do_disband@0071df20(0)`; case `0x10` calls it
  with 1. `OPTION_DISBAND` reaches `exec` from:
  - the command panel, which `UnitOut::make_options@00615fc0` offers for a unit only under a profile preference
    (`prefs & 2`), and `BuildOut::make_options@00629ed0` for a building;
  - the key map's `OPTION_DISBAND` and `OPTION_DISBAND_ALL` (`KeyMap::keymap_strings`), by default Delete and ctrl
    Delete; Delete is minted since item 4868 (`docs/RENDERER.md` §6.28);
  - the selected panel (`IFaceSelected::on_button_clicked@00826e00`);
  - a popup's confirmation (`Popup::on_modal_end@007c13f0` case 2), whose opener was not found in the export.

  The selected panel has a second arm that bypasses `exec`. It builds a one-object group and calls
  `GroupOut::issue_disband@0070a470` on it directly.
- **`do_disband`.** The gate is `Group::can_activate(selection, 0, −1)`. Then, while the game's first semaphore
  byte's `0x10` bit is clear and `GroupOut::validate_disband@0070a4a0` answers 0, it calls
  `CommandManager::issue_disband@00941ad0`. That call is the selection's `group` (`add_group`, with its repeat, §20)
  and command `0x15`, `[all]`, 5 bytes. A refusal mints nothing. Its feedback (`S_INVALID_ORDER` and a red line) is
  the console's alone.
- **`validate_disband`.** It answers 0 for a group of units (`+0x49` clear). For a group of buildings it refuses more
  than one building, and runs the city-centre, wonder and `is_castable` tests the walk ports as `disband_refused`.
- **What it does.** `CommandPackage::process_disband@00948660` logs, then calls `Group::action_disband@0070e260(all)`
  on the package's group. The walk runs from the last member down:
  - a unit, or an unfinished site, goes to `Object::disband(o, 0)`, and with `all` 0 the walk stops;
  - a finished building queues `DISBAND` (`Build::queue_up`) unless it holds one already.
- **On a unit**, `Object::disband@006455c0` disbands whatever the unit holds. Then it `die`s with `dtype`
  `(Random::get(0, 0xffff) % 3) + 1` (`Sim::disband_unit`, item 3914). So the order spends one draw on the tick that
  takes it, and the unit leaves its owner's living units.

### 29.2 What the layer does

- **The walk** (`crates/rondata/src/input.rs`, `Stream::pumped`). `disband` on the package's group goes to
  `group_disband`, the golden harness's `OPTION_DISBAND` entry. A group of buildings is pushed as `process_group`
  pushes one and takes the building arms behind `disband_refused`; any other group takes the unit arm. Before this
  item the pump skipped `disband` as "not mapped".
- **The HUD** (`hud::disband_button`). One button, DISBAND, three rows above the bottom edge and fourth from the
  right. It shows for a selection one of whose members is the slot's own, unit or building. A press on it is
  `Event::Disband`.
- **The layer.** `Event::Disband` with a selection and the entry line closed mints the selection's `group` and
  `disband(DISBAND_ONE)`, 0. `disband` is added to `MINTS`.
- **The script** (`crates/rondata/src/script.rs`). `disbanded()` is the toggled script and one package more, on
  `DISBAND_FRAME` 6810: `group [2]` and `disband(0)`.

**Stage 0** (`minted_disbanded_at_the_opening_camera`), on 6810 at the opening camera:
- the Citizen `0/2`, out of the capital since 6780, stands at pixel (1316, 471);
- with it selected, the DISBAND button's centre is (1258, 966).

### 29.3 The counts and the file

- `INPUT_DISBANDED`: **31 of 31**. The events are the toggled ones, then on 6810 a press on the Citizen and one on
  the DISBAND button. Through the HUD and the layer they mint `script::disbanded()`. Seen red pinned 30.
- `INPUT_DISBANDS`: **1 of 1** (seen red pinned (0, 0)), the package's orders whole: the 2017 sample's `group [2008]`
  and `disband(0)`, minted from a fresh layer with the building selected and a press on the button.
- `minted_disband_edges` checks these cases:
  - the button for a unit of the slot's own, a building of its own, and a mixed pick holding one;
  - none for another slot's unit or building, no selection, or the entry line open;
  - the order is `group [2]` and `disband(0)`, and the same selection again sends its `group` as no objects.
- `INPUT_KINDS` (24, 26), `INPUT_KINDS_ORDERS` (2,378, 2,429); `NOT_MINTED` drops `disband`.

**The file.** `~/ron-golden/recordings/item4287-disbanded-greatlakes-24000.rcx`, 59,681 bytes, SHA-256
`4f355a9187e527330322f2f55eafab9f63afc8edfc1cae9630dba9712d33d5b3` (`the_disbanded_minted_packages_round_trip`). It
holds the toggled file's packages, then the disband's on 6810, stamped 32. The closing stamp goes from 32 to 33. The
client's events through the HUD write it byte for byte.

### 29.4 The playback, and the order's effect

**run1623** (`docs/RUNS.md`) is run1618's line with the disbanded file and `DEATHS=1`; the receipt names the file's
SHA-256. **Draws agree on 7,000 of 7,000 frames**, count and sequence, and **all 300 of the window's records are
whole** (`DISBANDED_WALKED`, pinned before the read with none parted). The records now carry `DEATH_OBJS`, so the
corpse is compared too.

**run1622 first**, the same line without `DEATHS`. It parted in two places, and both were our instruments:
- **The draws**, on 6809. The original's trace files the disband's two draws, `Object::disband+0x415` and
  `Unit::close+0xcb6`, at the end of 6809. Our pump applies the package between ticks, after 6809's marks were
  named and before 6810's tick cleared them, so the draws were spent but never named. `walk_with` now names a
  command's marks into the frame before, as the golden harness's staged lines do. No earlier minted order drew
  between ticks.
- **189 of 300 records**, from 6811, `DeathDivergence { who: 0, o: 2, field: "extra" }`. run1622 printed no
  `DEATH_OBJS`, and the comparer reads a corpse of ours that a dump does not print as one the original does not hold
  (parked 4287b). run1623 printed the corpse, and it is ours.

**The comparison can fail.** The toggled script, which has no press, walked against run1623 parts 189 of the 300
records, with draws first on 6809. On 6811 the first parted record holds three things: our `0/2` alive, a corpse
missing, and the farm `0/2007`'s `gather_down` reading ours 2 against theirs −1 (a scratch test, not kept).

**The order's effect.** Slot 0's units on each record (`disband_effects_theirs`, `disband_effects_ours`). Ours were
pinned before the take was read. Ours without the order is the toggled file's walk, which the reader agrees with on
run1618.

| frame | the original | ours | ours without the order |
| --- | --- | --- | --- |
| 6810 | `0/0`–`0/9` | the same | the same |
| 6811 | **`0/2` gone**; a corpse, `first_frame` 6810, `cur_anim` 19, `gpiece` 352 | the same | `0/2` alive, no corpse |
| 6812 | `0/2` gone | the same | `0/2` alive |
| 6999 | `0/0`, `0/1`, `0/3`–`0/11` | the same | `0/0`–`0/11` |

`CommandPackage::process_disband` and `Object::disband` are first entered on 6809 in run1622 and run1623, and never
in run1618 (`DISBAND_ENTRIES`). `cur_anim` is `dtype · 2 + 0xd + roll % 2`: 19 is `dtype` 3 with an even
`Unit::close` roll. Both draws agree in value, not only in site.

### 29.5 Confidence, and what is not established

- **Backed by a diff**: the command's bytes (against the one recorded, and the client's file byte for byte); the
  handler's and `Object::disband`'s entry on 6809; the unit arm's death, its corpse record whole and both its draws;
  lockstep over the window (§29.4).
- **One reading each**: `do_disband`'s gate, `validate_disband`'s unit answer, and the actors' list.
- **Not reached by any take**: `all` 1 (`OPTION_DISBAND_ALL`); a group of buildings minted from the button (the walk's
  building arms are item 3994's, played by the golden harness, and the recorded `2008` is minted but not played);
  `validate_disband`'s refusals, which the layer does not consult.
- **A dump without `DEATHS`** reads every corpse of ours as one the original does not hold (`diff/harness.rs`'s
  `"extra"`); run1622 showed it (parked 4287b).
- **Entered by a capture** (item 4378, run1671b; `rondata::blind::TRACES`): `GroupOut::issue_disband` on 830, `process_disband` after it, through the DLL's
  `@gdisband`. Its one caller, the selected panel's one-object arm, is not pressed: no take has a point for it.
- **The popup's opener** (`popup_id` 2, which `on_modal_end` turns into `OPTION_DISBAND`) was not found by grep in
  the export. Whether a confirmation stands between a key and the order is not established; the panel's case `0xf`
  issues directly.

**Ours, not the original's:**

- where the DISBAND button stands, its label, and when it shows (the original's unit panel offers it only under a
  profile preference, and the key works without it);
- the layer minting for a selection `validate_disband` would refuse (a group of several buildings, or a city centre
  with buildings): the original issues nothing, and our walk refuses it at `disband_refused` instead.

## 30. A person's whole game, by recording (item 4285)

*Item 4285, 2026-11-15. The census of §11 counts kinds, one sample each. A recording is a person's whole game, and
the layer plays one only when it mints every order of it. The score: **`INPUT_WHOLE` 0 of 50**, the recordings on disk
whose every order a pinned test mints byte for byte. It is first counted here. Every recording carries
`leader_options`, which no button issues (§26.1), so the count stays 0 until the layer mints that order, however many
of the other orders it mints. That is the stop the item named: the census is the item, and nothing past it was built.*

### 30.1 The census

`input_whole_recordings_on_disk` (`crates/client/src/input.rs`) reads every package of every recording and gives it
one verdict, since the layer mints a package whole or not at all. Each order of the package, its `group` too, takes
the package's verdict:

- **shown**: a pinned test mints every recorded package of this form field for field, the package whole. The fourteen
  pins are `INPUT_UNQUEUES`, `INPUT_CITY_GATHERS`, `INPUT_TRADED`, `INPUT_CHEATED`, `INPUT_HOTKEYS`,
  `INPUT_GARRISONS`, `INPUT_RENAMES`, `INPUT_BUILDMASKS`, `INPUT_COME_OUTS`, `INPUT_STANCES`, `INPUT_TOGGLES`,
  `INPUT_SPELLS` (the button's ground craft, `ox` −1), `INPUT_DISBANDS` (§29), since item 4288
  `INPUT_UNITMASKS` (§31), since item 4290 `INPUT_ROSTER_QUEUES` (§32), every `queue_up` of one, and since item 4303
  `INPUT_SPY_SPELLS` (§37), a `spell` on an object at (0, 0). The census checks two things for each pin: it is n of n, and
  its n is the census's count of packages it names. A pause needs no scene, so the census mints each recorded
  `pause` itself through `Event::Pause`, with the layer's bit carried across the recording. All 24 are equal.
- **form**: the kind and its fixed fields are the layer's, but no test mints the recorded order from a scene.
  Concretely: `queued` 2 (any of the three queues since item 4293); `move_to` with `set_angle` 0, or 1 with an angle
  `find_angle` gives (item 4295, §34), `orders` 1, `disembark` 0, and `(form, width)` one of the
  layer's three; `attack` with `ignore` 0; `swarm_around` with `BUILD_AT` or `REPAIR`; `gather_point` actions 0 to 2, and 3 naming the
  recording's `who` (item 4301); a
  `build` type the layer's keys bind or the roster's build pages offer (§32). **Its point, its object and its group are not checked.**
- **missed**: the arm, and who reaches it. `Button` means a button, key or modifier of the original issues it.
  `Writer` means our file writer. `Profile` means the player's profile, with no button.

**The count** (on the merge of `966ef9843`, after item 4287's disband; first pinned on `be7a4f7dd` with the
disband missed, 359 shown and 994 missed):

- `INPUT_WHOLE` **0 of 50**; **42 of 50 since item 4289** (§26.1: `INPUT_LEADER_OPTIONS` 50 of 50 joins the shown
  pins). That is the 38 files that carry nothing else and four whose other orders are all shown: the pause pair of
  08-20 17'06'30, the chat lines of 08-20 22'03'58 and of 08-24 22'14'05, and the toggle of 08-24 23'41'51.
  `INPUT_WHOLE_CARRIED` (42 of 50, `leader_options` copied from a recording's frame 0) is now the score and is
  retired.
- `INPUT_WHOLE_ORDERS`: **361 shown, 1,076 form, 992 missed, of 2,429**; item 4288's `unitmask` (§31) moves its
  package's two orders from missed to shown, **363 shown, 990 missed**, and drops the `unitmask` row of §30.2.
  Item 4289's `leader_options` moves 50 more: **413 shown, 1,076 form, 940 missed**, and drops the `leader_options`
  row of §30.2. 38 of the 42 whole recordings carry no order but this one, so the orders' count is the one to steer
  by. Item 4290's roster (§32) moves the 432 orders of an unbound type out of missed and every recorded `queue_up`
  into shown: **927 shown, 994 form, 508 missed**; `INPUT_WHOLE` holds at 42. Item 4293's shift (§33) makes the queue
one of the layer's fields: **927 shown, 1,190 form, 312 missed**; `INPUT_WHOLE` holds at 42. Item 4295's right drag
(§34) makes `set_angle` 1 with an angle of `find_angle`'s image the layer's form: **927 shown, 1,330 form, 172
missed**; `INPUT_WHOLE` holds at 42. Item 4297's attack-move (§35) makes `orders` 2 with no facing and −1/−1 the
layer's form: **927 shown, 1,384 form, 118 missed**; `INPUT_WHOLE` holds at 42. Item 4301's rally point on an
object (§11.4) makes actions 1 to 3 the layer's form: **927 shown, 1,432 form, 70 missed**; `INPUT_WHOLE` holds at 42.
Item 4302's turn (§36) writes a turn's issues as one package and mints all nine recorded turns byte for byte: **965
shown, 1,432 form, 32 missed**; `INPUT_WHOLE` holds at 42. Item 4303's spy arms (§37) mint the 11 right-press spells:
**987 shown, 1,432 form, 10 missed**; `INPUT_WHOLE` holds at 42. Item 4304's placement on a drag (§38) makes the
press's point beside the release's the layer's form: **987 shown, 1,442 form, 0 missed**; `INPUT_WHOLE` holds at 42.
Item 4318 mints every form order from a person's events on a hand-made scene (§30.3): **2,429 shown, 0 form, 0
missed**; `INPUT_WHOLE` **42 → 50 of 50**.

**Seen red**: `INPUT_WHOLE_CARRIED` pinned 41 parted at 42. With every `spell` called shown, the pin check parted,
`INPUT_SPELLS against the census` 17 against 6.

**By recording.** 38 files carry `leader_options` alone. Of the twelve that carry more:

| recording | orders | shown | form | missed, by arm |
| --- | ---: | ---: | ---: | --- |
| seifer008 (2017) | 2,104 | 181 | 982 | 941: every arm of §30.2 (388 of `queue_up`'s 390) |
| 08-20 17'06'30 | 3 | 2 | 0 | 1 `leader_options` |
| 08-20 17'27'47 | 38 | 27 | 10 | 1 `leader_options` |
| 08-20 19'06'54 | 40 | 19 | 20 | 1 `leader_options` |
| 08-20 20'17'33 | 91 | 66 | 24 | 1 `leader_options` |
| 08-20 21'38'20 | 17 | 12 | 4 | 1 `leader_options` |
| 08-20 22'03'58 | 21 | 20 | 0 | 1 `leader_options` |
| 08-24 10'15'53 | 46 | 15 | 28 | 1 `leader_options`, 2 `queue_up` type unbound |
| 08-24 22'14'05 | 17 | 16 | 0 | 1 `leader_options` |
| 08-24 23'41'51 | 2 | 1 | 0 | 1 `leader_options` |
| 08-25 23'49'02 | 4 | 1 | 2 | 1 `leader_options` |
| 08-26 00'03'53 | 8 | 1 | 6 | 1 `leader_options` |

So, `leader_options` aside, ten of the eleven bottle captures miss nothing; their unshown orders are of the layer's
form (`group` and `move_to`, `swarm_around`, `guard`, `gather_point`, `queue_up` of a bound type). The 2017 sample
is where the arms are.

### 30.2 The misses, by arm (`INPUT_WHOLE_MISSES`)

| arm | orders | reached by | where §6 to §28 left it |
| --- | ---: | --- | --- |
| ~~`queue_up` of a type no key of ours binds~~ | ~~390~~ | Button: the building's train and research buttons | the roster's buttons since item 4290 (§32): every recorded `queue_up` shown, `INPUT_ROSTER_QUEUES` 257 of 257 |
| ~~`queued` 1, the shift held~~ | ~~200~~ | Button: the shift on any order | the issuers' queues since item 4293 (§33): 196 orders of the layer's form, and four `build` orders to the dragged line, now 10 |
| ~~`move_to` `set_angle` 1, the right drag's facing~~ | ~~140~~ | Button: a right drag | the layer's right drag since item 4295 (§34): of the layer's form, the point and the angle's release unchecked |
| ~~`move_to` `orders` 2, `ATTACK_TO`~~ | ~~54~~ | Button: the attack-move, ctrl on a right press | the layer's ctrl since item 4297 (§35): of the layer's form, each head minted on the minimap byte for byte, the point and the issuer unchecked |
| ~~`leader_options`~~ | ~~50~~ | **Profile**: `Game::run` from the prefs (§26.1) | minted from the layer's prefs since item 4289 |
| ~~`gather_point` on an object, actions 1 to 3~~ | ~~48~~ | Button: a right press on an object (§11.3) | the layer's gather arm since item 4301 (§11.4): of the layer's form, each head minted byte for byte, `GATHER_POINTS_MINTED` 24 of 24 |
| ~~`build` of a type no key of ours binds~~ | ~~42~~ | Button: the citizen's build buttons | the roster's build pages since item 4290 (§32): of the layer's form, the point unchecked |
| ~~two issues in one turn~~ | ~~38~~ | **Writer**: the original's one package a turn holds every issue of the turn | the layer's turn since item 4302 (§36): one package a turn, `INPUT_TURNS` 9 of 9, every order shown |
| ~~`spell` on an object, the right press's~~ | ~~22~~ | Button (§18) | the layer's spy arms since item 4303 (§37): every one shown, `INPUT_SPY_SPELLS` 11 of 11 |
| ~~`build` along a dragged line, `(x2, y2)` ≠ `(x, y)`~~ | ~~10~~ | Button: a placement whose cursor moved, a click or a drag | the layer's drag while placing since item 4304 (§38): of the layer's form, `(x2, y2)` the press's point, carried and never read; no line is built |

**The item's hypothesis, read against this.** All but two of the arms are reached by a button, key or modifier in the
original, so "minted again" holds for the orders. The score does not: no button reaches `leader_options`, and every
file carries it. 4282a's arms (the stance press's untaken forms) are not among the misses, since all four recorded
stances are shown.

### 30.3 Confidence, and what is not established

- **Backed by the disk**: every count in §30.1 and §30.2 is the test's, read off the 50 recordings. Each shown pin is
  held both to n of n and to the census's own count of its packages.
- ~~**"Form" is not "minted".** 1,076 orders are of the layer's form, but no scene mints the recorded one. Their
  points are unchecked: `ground_at` reaches a lattice of world points at a camera, and whether every recorded point
  lies on one is not measured. Their groups are unchecked too: no recorded selection was rebuilt from a press or a
  box. So the carried count's 42 rests on shown orders alone, and the form orders move no recording into it.~~
  Measured and minted by item 4318, below.
- **The form orders, by hand (item 4318).** The census of the 1,442 came first, 721 packages. By orders: `move_to` on the main view 336, `gather_point` 342 (action 0 294, 1 18, 2 6, 3 24), the
  minimap's `move_to` 250, `attack` 160, the right drag's 140, `build` 62 (26 clicks, 5 with two points),
  `swarm_around` 56, the attack-move 54, `gather` 22, `guard` 20. Every recorded main-view point is reached by a
  press at some camera: 428 of 428 packages, the pinned camera moved onto the point and corrected by the offset
  `ground_at` returns (about 3 units, a pixel holding some 45 lattice points). Groups: 449 packages repeat the
  last group, 164 hold one object, 108 several. Each kind is then minted byte for byte, `group` and order, from a
  selection made by hand (`select_by_hand`: a press on one object, a box over several, the repeat as §20 writes it)
  and the press the order names:
  - `INPUT_MAIN_MOVES` 168 of 168: a right press at a camera that reaches the point.
  - `INPUT_HAND_GATHER_POINTS` 171 of 171: a building selection, then a right press on the ground, on a building at
    the point (1, 2), or on one of the issuer's units with the recorded captain (3). It needs §7.1's second step,
    which the layer now takes: a box that takes no unit walks the issuer's buildings, sorted by type
    (`ty`, the `TypeIndex` less `BASE_BUILDTYPES`) and then by object. **Seen red**: 167 of 171 without it.
  - `INPUT_HAND_MOVES` 222 of 222: the minimap press (−1/−1); the attack-move, ctrl on a main-view press and on the
    minimap for `QUEUE_FIRST` (the main view's alt makes it a move); the right drag, its release found along the
    angle so `find_angle` returns the recorded one. **Seen red**: 152 of 222 with north and east swapped.
  - `INPUT_HAND_OBJECT_ORDERS` 129 of 129: a right press on the named object. **Seen red**: 125 of 129 with no
    modifiers held.
  - `INPUT_HAND_PLACEMENTS` 31 of 31: the type armed, then a click, or a release away from the press, at a camera
    that reaches both points (zooms from a fifth to twice the pinned one). The original's click and drag both give
    `picked_spot` the release and the press (§38.2), so even a one-pixel move with a pick armed
    carries both points. See CLIENT_FIDELITY §3. **Seen red**: 30 of 31 with the slop asked first.
  - **The value diff**: before, each of these 1,442 was "form", minted by no scene. Now, for example, frame 12022's
    Lumber Mill, whose two pixels are one apart, mints `group []` and `build(13761, 8198, 13757, 8202, 424, 1)`.
    Under the old window a press there wrote one point twice. `INPUT_WHOLE_ORDERS` 987 · 1,442 · 0 → **2,429 · 0 ·
    0**, and `INPUT_WHOLE` **42 → 50 of 50**.
- **Ours, not the original's** (item 4318): the scene is made by hand. Each run of ascending objects in a group is
  one soldier's type, so the box's sort gives the order back, and each member carries the recorded `form` and
  `width`. Targets stand where the press names them, away from the selection. The camera (its look point and zoom)
  is chosen per order. None of this is a reading of the recorded game's state.
- **Not established** (item 4318): the units' real types, places and formation bytes at each frame. No walk of the
  2017 sample exists, so a group whose real types the box would not keep in this order cannot be told from one it
  would. The default thresholds are measured in CLIENT_FIDELITY §3. No playback was owed: every minted package equals the recording's own, which the original wrote.
- **The arm labels are ours**: read from the fields against the layer's own constants, not from the issuers' code
  paths. ~~`orders` 2 as the attack-move is `sim::ids::order::ATTACK_TO`'s name, not a reading of its issuer.~~ Since
  item 4297 it is a reading of its issuers, and the 54 carry every field they write (§35.2).
- ~~**Not established**: whether `leader_options` should be minted from a field of our lobby page holding the
  profile's five bits and its two counts. That is an interface choice, not a reading. With such a field the carried
  count would become the score, 0 → 42, but it is a lobby page the cut list (`CLAUDE.md`, the `iface*` windows) does
  not name. That decision is the driver's.~~ Ruled by DECISIONS 136 §4: a prefs record of the layer's own, the fresh
  profile's, and no control. Built in item 4289 (§26.1); the score went 0 → 42.
- **Ours, not the original's** (item 4289): `Input::leader_options` takes the console's `who` as an argument, since
  the layer's `player` is the package's `play`. Our only prefs value is the fresh profile's. The original's prefs
  dialogs (the game options window's auto-manage settings, which call `synch_with_prefs` again) are not ported.
- **Not established** (item 4289): the 2017 sample's prefs word beyond the five bits the order reads.
  `peasants_wait` is read only as zero or not, so the sample's own count is one of the nonzero values.
- **Not established** (item 4289): whether the frame-0 package's `play` is always 0. It is 0 in all 50, the
  sample's too, where the human is on play 0 as well. `recgame::minted_packages` writes 0.

## 31. A unit's auto-explore: the AUTO EXPLORE button (item 4288)

*Item 4288, 2026-11-16. The score: `INPUT_KINDS` 24 → 25 of 26, and 2,378 → 2,379 of 2,429 orders. The one recorded
`unitmask` is slot 3's, on frame 7538: `group [0]` and `unitmask(0x100, −1)`. The first act read its issuer and its
handler. The actor is the selection's AUTO EXPLORE (a panel button or the `OPTION_AUTO_EXPLORE` key, both through
`Options::exec`). The effect is a toggle of the member's `unit_masks & 0x100`, the bit `Unit::think`'s human block
reads to call `think_scout`. Slot 0 of the minted game sends its Scout `0/0` exploring on 6820. ~~**Minted, not
played** (parked 4288a).~~ **Played in lockstep** (item 4291, §31.5): run1627 plays the file to 7500, and our walk
agrees on all 7,500 frames' draws and 700 of 700 records.*

### 31.1 What the button issues, and what the order does

- **The actors.** `Options::exec@007188c0` case `0x21` calls `Options::do_auto_explore@0071cbf0` with the option's
  object. `OPTION_AUTO_EXPLORE` reaches `exec` from:
  - the command panel, which `UnitOut::make_options@00615fc0` offers with object −1, for a unit that is not a plane
    (the type's `0x20` excepted) and, without the profile's `prefs & 2`, not a caravan;
  - the key map's `OPTION_AUTO_EXPLORE` (`KeyMap::keymap_strings`).
- **`do_auto_explore`.** The gate is `Group::can_activate(selection, 0, −1)` and a clear byte at the selection's
  `+1`. Then it flashes the selection and calls `GroupOut::issue_unitmask@00708880(0x100, object)`, and plays
  `S_AUTO_EXPLORE_ACK` or `S_AUTO_EXPLORE_OFF` by `GroupData::get_auto_explore@0070c1b0`; the flash and the sounds
  are the console's.
- **`issue_unitmask`.** While the game's first semaphore byte's `0x10` bit is clear and `check_accept_issue`
  answers, it writes the selection's `group` (`add_group`, with its repeat, §20) and command `0x20`,
  `[unitmask, set]`, 9 bytes.
- **What it does.** `CommandPackage::process_unitmask@00947790` logs, then calls
  `Group::action_unitmask@006fcb90(unitmask, set)` on the package's group. **It never reads `set`.** For a group of
  units (`+0x49` clear) it walks the members that are alive:
  - with mask `0x100`, a member whose vslot `+0xc0` answers (a plane, bar the type's `0x20`) is skipped;
  - the first member's bit decides: clear, it is set; set, it is cleared. A member after one that cleared is
    cleared too, so a mixed group ends all clear;
  - with mask `0x100`, each member also takes `flags |= 0x10` (the bit `think`'s cadence gate reads as
    `cant_reach`), `unit_masks &= ~0x4000000`, `+0xc0 = 0`, `close_orders(0)`, `clear_partial_path` and
    `update_action`, whichever way its bit went.
- **What the bit does** (`Unit::think@005f6e40`):
  - at the head, a unit with `0x100` skips the off-phase `near_o` arm and the auto-attack arm;
  - in the block a human leader enters (`leader_flags & 4`), a unit with `0x100` calls `think_scout(this, 0)`, ahead
    of the tail's once-in-thirty-two gate, where without it a scout takes the spellcaster turn and the idle message;
  - in `think_scout@005f6010`, `0x100` sends any unit down the city loop, and a unit without `0x40000` (a plain
    human's) walks every ring around every city, to 12 for the first and 8 after, and sets the city's `+0x4c` mark
    for its leader when it comes out at `(leader == who) · 4 + 8` (`docs/SCOUT.md` §6);
  - `Unit::think_civilian_transport@005f40d0` issues `EXPLORE_TO` for it where it would `MOVE_TO`, and calls
    `think_scout(this, 1)`;
  - `World::reveal_fog@006b3d30` has a unit with the bit take a goody box it reveals (`Unit::get_goody_box`);
  - `Unit::work@0060d180` clears it when the unit's current order is not an attack nor an `EXPLORE_TO` and carries
    order flag `4`; `Group::action_move_near@00704990` carries it across its own halt.

### 31.2 What the layer does

- **The HUD** (`hud::auto_explore_button`). One button, EXPLORE, three rows above the bottom edge and fifth from the
  right. It shows for a unit selection one of whose members is the slot's own. A press on it is
  `Event::AutoExplore`.
- **The layer.** `Event::AutoExplore` with a unit selection and the entry line closed mints the selection's `group`
  and `unitmask(AUTO_EXPLORE_MASK, AUTO_EXPLORE_SET)`, `0x100` and −1. `unitmask` is added to `MINTS`.
- **The script** (`crates/rondata/src/script.rs`). `auto_explored()` is the disbanded script and one package more,
  on `AUTO_EXPLORE_FRAME` 6820: `group [0]` and `unitmask(0x100, −1)`. The Scout's `TypeIndex` is 69,
  `sim::ids::ty::SCOUT`.
- ~~**The walk does not take it**.~~ Since item 4291 `Stream::pumped` takes `unitmask` through
  `input::group_unitmask` to `Sim::group_action_unitmask` (§31.5).

**Stage 0** (`minted_auto_explored_at_the_opening_camera`), on 6820 at the opening camera:
- the Scout `0/0`, `TypeIndex` 69, stands at (4399, 32004), pixel (1134, 699);
- with it selected, the EXPLORE button's centre is (1070, 966).

### 31.3 The counts and the file

- `INPUT_AUTO_EXPLORED`: **32 of 32**. The events are the disbanded ones, then on 6820 a press on the Scout and one
  on the EXPLORE button. Through the HUD and the layer they mint `script::auto_explored()`. Seen red pinned 31.
- `INPUT_UNITMASKS`: **1 of 1** (seen red pinned (0, 0)), the package's orders whole: slot 3's `group [0]` and
  `unitmask(256, −1)` on 7538, minted from a fresh layer with the unit selected and a press on the button.
- `minted_auto_explore_edges` checks these cases:
  - the button for a unit of the slot's own and a mixed pick holding one;
  - none for another slot's unit, a building, no selection, or the entry line open;
  - the order is `group [0]` and `unitmask(0x100, −1)`, and the same selection again sends its `group` as no
    objects.
- `INPUT_KINDS` (25, 26), `INPUT_KINDS_ORDERS` (2,379, 2,429); `NOT_MINTED` is `leader_options` alone.
- §30's census (`input_whole_recordings_on_disk`, merged from item 4285) takes `unitmask` as shown under
  `INPUT_UNITMASKS`: `INPUT_WHOLE_ORDERS` (361, 1,076, 992, 2,429) → (363, 1,076, 990, 2,429), and the misses lose
  their `unitmask: not minted` row. `INPUT_WHOLE` stays 0 of 50 on `leader_options`.

**The file.** `~/ron-golden/recordings/item4288-auto-explored-greatlakes-24000.rcx`, 59,692 bytes, SHA-256
`ec536de7659c161947f7f56dd2a72624a70df07c4856a6b09f759c81cf7b06f0`
(`the_auto_explored_minted_packages_round_trip`, seen red pinned 0). It holds the disbanded file's packages, then
the unitmask's on 6820, stamped 33. The closing stamp goes from 33 to 34. The client's events through the HUD
write it byte for byte.

### 31.4 Confidence, and what is not established

- **Backed by a diff**: the command's bytes, against the one recorded and the client's file byte for byte.
- **One reading each**: the actors' list, `do_auto_explore`'s gate, `action_unitmask`'s toggle and its tail, and
  every reader of the bit in §31.1.
- ~~**Not played.**~~ Played in lockstep by run1627 (§31.5). Still not built: `reveal_fog`'s goody box,
  `work`'s clear, `think_civilian_transport`'s `EXPLORE_TO` and `action_move_near` carrying the bit (parked
  4291a).
- **The selection's `+1` byte** that `do_auto_explore` also gates on is not named; the layer does not consult it.
- **`set` is not read** by `action_unitmask`. The recorded −1 and ours agree because the panel's object is −1,
  not because the walk uses it.

**Ours, not the original's:**

- where the EXPLORE button stands, its label, and when it shows (the original's panel refuses a plane and, without
  a profile preference, a caravan; ours shows for any unit of the slot's own);
- the layer refusing a building selection: `do_auto_explore` does not test it, and `action_unitmask` does nothing
  for a group of buildings.

### 31.5 The playback (item 4291)

*Item 4291, 2026-11-16. The score is `Recording:`, which gains the auto-explore's frames in lockstep:
`AUTO_EXPLORED_WALKED` is 7,500 of 7,500 frames' draws and 700 records, 0 parted. This branch touches `crates/sim`.*

- **The take.** run1627 (`docs/RUNS.md`) is run1623's line with this file, `--end-frame 7500` and `--log-window 6800
  7500`.
- **The first parting.** Before the build, our walk parted on 6820 at draw 0, with 679 of 700 records out. The
  original's draws there are `Guy::set_anim < Unit::do_idle` twice, then `Unit::think_scout+0x436` and `+0x458`.
  Those are `action_unitmask`'s tail, which closes the Scout's orders so it idles, and then the human block's
  `think_scout` rolling its rotation and phase. On 6821 the original's Scout stood at (4399, 32004) with one order,
  where ours stood at (4392, 32038) with two.
- **The build**, in the order the parting named it:
  - `Unit::auto_explore`;
  - `Sim::group_action_unitmask` (the toggle and its tail), through the `command` door from `input::group_unitmask`;
  - `think`'s head skip and the human block's `think_scout`;
  - `think_scout`'s branch, its citizen exit, its plain-human arm (step 1, cap 12 then 8);
  - `CityData::scouted`'s filter and mark (`City::scouted`, zeroed by `City::init`, copied by `City::capture`). The
    city record's `scouted` row now reads ours.
- **Each order's effect** (`what_the_auto_explore_does_on_both_sides`). Slot 0's Scout is read on 6819, 6820, 6821,
  6900, 7200 and 7499. Ours was pinned off our walk's print, then run1627's records were read; they equal ours on
  every frame:
  - 6821: (4399, 32004), bound for (5880, 27384), the bit set;
  - 6900: (6256, 30085);
  - 7200: (1450, 26481), bound for (504, 27384);
  - 7499: (3552, 34526), bound for (3576, 35064).

  The disbanded file's walk, the previous playback (run1623), has the Scout at (4392, 32038) on 6821, (2644,
  32962) on 6900 and (1752, 35448), with no order, on 7200 and 7499. It never sets the bit.
- **The handler's entry** (`UNITMASK_ENTRIES`): `process_unitmask` and `action_unitmask` are first entered on 6819
  in run1627, and never in run1623.
- **Backed by a diff**: the toggle, the tail, the head skip as far as the Scout reaches it (its type has no attack),
  the human block's call, and the plain-human ring walk; draws on every frame and the unit records whole. **One
  reading**: the `scouted` mark and its filter (no `CITIES` in the take), and the head skip for an armed unit.

## 32. The panel's whole roster: train, research and build (item 4290)

*Item 4290, 2026-11-16. Of the 940 orders the census of §30 missed, 432 were a `queue_up` (390) or a `build` (42)
whose type no key of the layer's binds: three train keys and two build keys stood for the original's whole panel.
The census of the recorded types against the panels the original offers came first, and found every one on a
panel. The HUD now draws the roster and a press on a button is the order. `INPUT_WHOLE_ORDERS` 413 · 1,076 · 940 →
**927 · 994 · 508** of 2,429; `INPUT_WHOLE` 42 of 50, unchanged.*

### 32.1 The census (`PANEL_ROSTER`)

`the_panel_roster_of_the_recordings_on_disk` (`crates/client/src/input.rs`) takes every package the census of §30
misses as "a type no key of ours binds" (the census's verdict with an empty roster, the keys alone), and sets its
type against the panels:

- **A `queue_up`'s panels** are the building types `b` for which `BuildTypeData::queue_here(b, t)` holds.
  `BuildOut::make_options@00629ed0` gates both of its loops with it: the train loop over the units `0x32..0x192` and
  the research loop over the technologies from the ages to `0x275`. `queue_here` is the sim's port
  (`sim::tech::TechTree::queue_here`), held to the original by the emulator's sweep.
- **A `build`'s page** is the citizen's: `UnitOut::make_options@00615fc0`'s `BUILD_OPTIONS` loop over
  `BASE_BUILDTYPES..=0x21e`, by its static predicates: `preq[0]` and `preq[1]` not disabled, and the line's base
  (no `FROM`) or a type with `BUILD_FLAGS & 4`.

**The count**: `PANEL_ROSTER` (82, 82, 15, 15): 82 of 82 `queue_up` types on a panel, 15 of 15 `build` types on
the citizen's pages; `PANEL_ROSTER_ORDERS` (390, 390, 42, 42); `PANEL_ROSTER_OFF` empty. So the item's stop (a type
on no panel) was not reached. Seen red pinned (0, 0, 0, 0). Since item 4293 (44, 44) and since item 4302 (398, 398):
the two turns of two `queue_up`s of type 69 (§36), which the writer's miss hid, their type already counted.

The census prints each type with its panels. Some of them:

- the Scholar at the University;
- the General, the Spy, Tactics and Fortification at the Fort's line;
- the Caravan and the Merchant at the Market;
- the Militia at the Tower's line;
- the units at the Barracks, the Stable (and Auto Plant), the Siege Factory (and Factory);
- the ages, the science, commerce and military lines at the Library;
- Religion at the Temple, Construction at the Lumber Mill, Herbal Lore at the Granary, Forage at the Smelter;
- Republic and Monarchy at the Senate.

The 2017 sample carries all of them but two Caravans of 08-24 10'15'53. The `build` types are 15 of the
sample's, among them the Castle and the Observation Post, which are on the page by `BUILD_FLAGS & 4`, not as
their line's base.

### 32.2 What the layer and the HUD do

- `input::Roster` holds, per building type, the `TypeIndex`es its panel queues, and the citizen's build pages.
  It is read once from the install (`hud::Names::new`), and the window hands it to the layer (`Input::roster`).
- `Input::panel` gives the selection's buttons. A building selected: the roster of the first of the slot's own
  buildings in it. Units selected: the build pages. Nothing while the entry line is open.
- **Two events**, the HUD's alone. `Event::Train(t)` writes the selection's `group` and `queue_up(t, 1)`, the order
  a `TRAIN_KEYS` key writes. `Event::Place(t)` chooses `t`, and the next press places it, as a `BUILD_KEYS`
  key's choice does.
- `hud::roster_menu` draws the buttons 150×24, six a row from the left edge, the rows stacked upward from above the
  menu's row, and left of the right-hand buttons' columns (x 932 against their 980 at 1920). `hud::event` asks it
  last, after every other button.

**The count**: `INPUT_ROSTER_QUEUES` **257 of 257**. Every recorded package whose order is a `queue_up` of one
is minted field for field, the package whole, by a press on its type's button. The package's group, or for an
empty group the slot's last full one, is selected as buildings of the first type whose panel queues it, and the
layer's last group sent is the recording's (§20). Seen red pinned (0, 0), and at 256 of 257: Levee en Masse at
frame 17231 pressed the DISBAND button, because the rows ran twelve a row under it. The census of §30 now calls
every `queue_up` of one shown under this pin. A `build` is of the layer's form, with its point unchecked as §30.3
says: the census's "form" now takes a type on the build pages as it took a type the keys bind.

`the_roster_follows_the_selection` holds the edges: no selection, the entry line open, another slot's building, the
first button's pixels, a press's `group` and `queue_up`, and a build page's choice. `no_scripted_press_falls_under_the_roster`
holds the longest panel's rows (118 types, 20 rows, `y` 468 to 1028) clear of every pixel the clicked and
right-pressed scripts press, so the window mints what the tests mint without a roster.

**The value diff**, the recorded package against ours, both sides the same commands. For example, the sample's
frame 17231 is `[Group { who: 3, objects: [2061] }, QueueUp { unit: 576, num: 1 }]`. At twelve a row, ours was
`[Group { who: 3, objects: [2061] }, Disband { all: 0 }]`. At six a row it is the recorded one.

### 32.3 Ours, not the original's

- **The leader's predicates are not read.** A panel here offers every type its building may ever queue, all
  nations' units at once: the Barracks 118. The original's panel shows a type under `type_eligible`, `type_avail`,
  the tribe's grafts (`tribe_can_type`), `check_predecessor` and the age, and greys some. A recorded order is one
  the original offered then, so the census and the count need only the static roster. Since item 4305 a row
  counts the gap, `PANEL_LEADER` (§32.4); since item 4315 `Roster::offered` reads `check_predecessor` for the
  walked row, since item 4321 the rest of the train loop, since item 4323 the research loop (§32.4),
  ~~and the HUD does not yet ask it~~ and since item 4334 the HUD draws it (§32.5).
- **The pages.** The original splits the citizen's buildings over three pages (`OPTION_BUILD`,
  `OPTION_BUILD_MILITARY`, `OPTION_BUILD_WONDER`, by `+0x14`). ~~Ours is one page. Any unit selection offers it,
  where the original offers it to a citizen.~~ Since item 4337, with the walk, the HUD draws the three pages'
  buttons at once, each its page as its option, to a selection holding a citizen (§32.6); without it, one static
  page to any unit selection, as before.
- **The building type in the count's scene** is ours: the first type whose panel queues the order's type, as §31's
  count makes every unit a Scout.
- Where the buttons stand, their size and their labels (the type's name, cut to twelve characters).

### 32.4 Confidence, and what is not established

- **Backed by the disk**: the census's counts and `INPUT_ROSTER_QUEUES` are read off the 50 recordings.
- **Backed by the sweep**: `queue_here`, the panels' gate, is the sim's port, which the emulator holds to the
  original row for row (`build_type_data_queue_here`).
- **Not established**: what a press on `OPTION_TRAIN` or `OPTION_RESEARCH` writes beyond what the keys' arm
  writes. `Options::exec`'s train and research arms are not read. The count shows the recorded orders are
  `queue_up(t, 1)` behind the selection's group, and that a held key's count past one never occurs on disk.
- **Not established**: the build pages' `objmask & 0x4000000` arm, the leader's mask at `+0x6d00`, and `has_tech`
  of `+0x4c`. All 15 recorded types pass without them.
- **Not established**: ~~the research loop's fallback through the building's `+0x44` (its upgrade)~~ (built
  from the reading in item 4323, below, and exercised by no packet), and the spells' research loop
  (`0x275..0x2ac`). No recorded `queue_up` is a spell.
- **Not played**: no playback was owed. A `queue_up` is a kind the original has played from a minted file since
  item 4195, and run1630 is unused.
- **The oracle of the panel, and its row** (item 4305). No logger prints a panel, so the original's is run:
  `tools/recomp/panels.py` enters `BuildOut::make_options@00629ed0` under `step4.py` on every building of a
  packet, the console's `who` poked to the building's owner, and reads each `Options::add@0072c290` at its entry
  (option, grid, type, `disable`, extra). `OPTION_TRAIN` is 47 and `OPTION_RESEARCH` 48. `PANEL_LEADER`
  (`the_panels_of_the_packets_on_disk`) sets each building's train and research types against ours: **0 of 77
  buildings equal; 295 types offered, all 295 on ours; ours 2,155** (run1591 at 6537, 9 buildings; run1640 at
  6079, 68). Seen red pinned at zeros. The value diff, run1640's Barracks: slot 1 (tribe 10) is offered
  `[77, 104, 127, 131, 141]`, slot 2's (tribe 13) `[77, 108, 127, 131, 141]`, and two of slot 2's three
  nothing. Ours offers each of them 118. So one type a line at the leader's age, the tribe's graft in place of
  the line's type, and the building's own state all show.
- **The row over the held packets** (item 4315; `docs/journal/2026-11-16-item-4315.md`). `panels.py` ran on all
  sixteen of the minted game's packets (TSVs `~/ron-data/panels/run1579-1.tsv` to `run1600-7195.tsv`; frames 1
  to 7195, `checksum_frames::MINTED_PACKETS`, every frame of which our walk holds). `PANEL_LEADER` is re-minted over
  them, **(0, 110, 1238, 1238, 1945)**, and run1640 counted apart as `PANEL_LEADER_UNHELD` (0, 68, 218, 218, 1938).
  `PANEL_LEADER_WALKED` (`the_panels_of_the_packets_on_our_walk`) sets the same buildings against
  `Roster::offered` on our walk at the packet's frame, each found by slot and object id, its type asserted.
- **The train loop** (items 4315 and 4321; `docs/journal/2026-11-16-item-4321.md`). For a unit over
  `0x32..0x192`, in `make_options`' order: `obj_masks & 0x4000000` never offered; a unit whose `FROM` (through
  `get_graft`) fails `LeaderData::check_predecessor` dropped, unless `unit_flags & 0x200` and `has_preq`; a
  Bombard Ship's line short of the Dreadnought dropped once the Aircraft Carrier is `type_avail`, and a Machine
  Gun's line without the Rifleman, the Infantry or the Mechanized Infantry owned; then `BuildData::can_make@0062db10`,
  for a unit on a finished building `type_avail(t, 1)`. Its 0 offers a greyed research button (`disable` 2) under
  `type_eligible(t, 1)`, unless researched (the unit not `unit_flags & 0x80` without a `FROM`), **and the type's
  age at most the leader's `ages + 1`** or the type `is` the Militia; its 2 offers research unless `researching`;
  its 4 training unless `unit_flags & 0x8000`. The age is `TechTree::age_in`, the sim's `get_age_slow@00661a00`:
  `UnitType`'s vtable slot `0xe8` holds `0x661a00`, and `Types::finalize_grafting@00669840`, the only writer of
  `+0x278`, caches its answer where `get_age@00661ac0` (slot `0xec`) reads it. **Both loops stand inside
  `make_options`' `is_active` block**: an unfinished building offers nothing. 4315 took ours 1,945 → 1,717; 4321
  **(0, 110, …, 1717) → (69, 103, 1238, 1238, 1373)**, every unit agreeing; with the age gate perturbed to
  `ages + 9`, (66, 103, …, 1376). The seven empties (4315a, 4305a's run1591 Barracks) are unfinished on our walk,
  and theirs offers each only option 51; the TSV does not print `is_active`, so that agreement is of the panels.
- **The research loop, and the panel whole on our walk** (item 4323; `docs/journal/2026-11-17-item-4323.md`). The
  loop over `BASE_AGETYPES..0x275` is three passes (`local_c` 0, 1, 2) that differ only in which flags each adds
  and in `disable`; every type reaching the add is added in exactly one, so the set is one pass. For a technology
  `t`: held (`has_tech`) and queued here, offered only for a government (`TypeData::is_gov_type@004706a0`, `0x26e <
  t < 0x275`); else `researching` drops it; else, with `avail = type_avail(t, 1)`, a `t` not queued here is offered
  only when the building's `upgrade` (`+0x44`, through `get_graft`) queues it, and at `avail` 0 only with
  `show[0]` or `show[1]` held; then `avail` under 2 asks `show[0]` or `show[1]` held or
  `BuildData::show_later_tech@0062d920` to depth 5, and of a government `type_eligible(t, 1)`. `show[2]` is the
  tech's `SHOW0`/`SHOW1` (`TechType::init@0066c7b0`, `+0x50` and `+0x54`), loaded as
  `rondata::load::Loaded::tech_show`. `show_later_tech` answers no when `ending_technology` is below the tech's
  `AGE` (`+0x1c8`), or a prerequisite (`get_preq(i, who)`) is disabled, or unheld and queued here or made at the
  Library, or unheld past the depth. **The Library's tail**: a building that `is(LIBRARY)` is given every age and
  epoch `0x220..0x243` not already on its panel, `disable` 1: the Library's 35, and not the finals (579 to 582).
  No sim change.
- **The count** (`PANEL_LEADER_WALKED`): **(69, 103, 1238, 1238, 1373) → (103, 103, 1238, 1238, 1238)**, every
  building's panel on our walk the original's, seen red at the old pin. The value diff: each Library `[544..=578]`
  on both sides, 579 to 582 gone; on 7195 the 439 (2017) `[66, 596]`, 597 to 599 gone, and the 420 (2018) `[52,
  615]`, 616 to 619 gone. Each arm perturbed alone: `show_later_tech` answering yes, (69, …, 1373), so its *no*
  drops all 34, and answering no changes nothing; without `show[2]`, (102, 103, 1237, 1238, 1237), the 420's 615
  lost; without the Library's tail, (71, 103, 265, 1238, 265); without the `avail < 2` gate, (69, …, 1373).
- **Not established**: run1640's two empty Barracks (4305a), which no walk reaches; `can_make`'s neutralized and
  unassimilated arms and its 3; `make_options`' `is_training_building`-or-Tower gate around the loops;
  `researching`'s same-line arm (4321a: units only, it asks `is_unit_type` of both types), ours the sim's queued
  count where the original walks active buildings' queues. Built and exercised by no packet: the Bombard Ship and
  Machine Gun arms, the research loop's `upgrade` arm, its government arms, `avail` 1 and `show_later_tech`'s
  *yes* (4323a); `is_gov_type` is taken as `TypeData`'s (no `TechType` override of vtable `+0x2c` read).
  ~~And `disable`, which the TSV carries and the row does not count~~ (item 4326, below).
- **`disable`, every button whole** (item 4326; `docs/journal/2026-11-17-item-4326.md`). `local_10` is the
  building's `is_neutralized` (vtable `+0x180`; `Build`'s slot is the `return 0` of `WallData::is_neutralized`),
  so it never greys here. The train loop: `can_make` 0 adds `OPTION_RESEARCH − free` (a unit `unit_flags & 0x80`
  without a `FROM` is `OPTION_TRAIN`) with `disable` 2, extra 1; 2 adds `OPTION_RESEARCH`, `disable` 0; 3 with the
  type unowned is research's arm, `disable` 1; else `OPTION_TRAIN`, `disable` 0 above 3, `| 0x20` on a building
  `is(0x208)` that cannot `can_carry` the type. The research loop gathers flags (`upgrade` 5, `avail` 1 8, `avail
  < 2` 3), its passes add 0, then 5, then any with 2, and a button is clear only with no flag: queued here at
  `avail` 2 or more. Governments and the Library's tail are 1. `Roster::offered` returns `input::Button` (type,
  option, `disable`). **The count** (`PANEL_DISABLE_WALKED`, beside `PANEL_LEADER_WALKED`): **(103, 103, 1238,
  1238, 1238)**, every button equal, seen red pinned at zeros; the value diff and each arm perturbed alone are
  the journal's. **Not established**, exercised by no held packet:
  `can_make` 3, the `0x20` arm (run1640's 520 greys 314 and 316 with it; `can_carry` is not in the sim), the
  `upgrade` arm's 5, and the train loop's second pass over `0x32..0x192` (a line's `+0x48` and `+0x44` offered
  as research a row under a trainable unit), which is not built: no held panel shows a type it alone adds.

## 32.5 The HUD draws the offered panel (item 4334)

*Item 4334, 2026-11-17 (`docs/journal/2026-11-17-item-4334.md`). The HUD now draws a selected building's buttons
as `Roster::offered` computes them, each greyed by its `disable`, and a press on a greyed one orders nothing.
**`HUD_PANEL_WALKED` (0, 110, 103, 1238, 1945) → (103, 103, 1238, 1238, 1238)** on the minted game's sixteen
packets. The Citizen's build page is stopped: `panels.py` has no oracle for it as it stands (below). No capture,
no packet, no `crates/sim` change.*

**What the HUD does.**

- `input::View` and `hud::paint` carry the walk, `sim: Option<&sim::Sim>`. The window hands both
  `FreeRunner::sim`.
- With a sim, `Input::panel` gives each button whole, as `(Event, input::Button)`: `Roster::offered` for the
  first of the slot's own buildings in the selection, on the building's type and its `active`.
- Without a sim (a scene built by hand, as every count over the 50 recordings builds one), the static roster is
  kept, each type a clear `OPTION_TRAIN`. So `INPUT_ROSTER_QUEUES` (257 of 257) and the census of §30 are
  unchanged.
- `hud::RosterButton` carries the button. `hud::paint` draws a greyed one (`disable` set) in a dimmed ink
  (`hud::GREYED`).
- `hud::event` takes a press on a clear button as its `Event::Train(t)`, the `queue_up(t, 1)` §32.2 writes, a
  research button as a train one. A press on a greyed button is consumed and orders nothing.
- The unit selection's build page is unchanged: the static `Roster::builds`, clear, under `OPTION_BUILD` (0).

**The count** (`the_panels_of_the_packets_on_our_walk`, beside `PANEL_DISABLE_WALKED`). For each of the 103
held buildings, the building alone is selected for its slot on the walk's own scene at the packet's frame.
`hud::roster_menu`'s buttons are set whole against the original's TSV rows.

- **`HUD_PANEL_WALKED`**: (buildings equal, buildings either side draws one on, buttons both whole, theirs, the
  HUD's). Seen red pinned at zeros.
- **`HUD_PANEL_PRESSED` (1238, 1238)**: every drawn button pressed at its centre through `hud::event` orders as
  its `disable` says. Seen red pinned at zeros.

**The value diff.** The static HUD drew 1,945 buttons, every one a clear `OPTION_TRAIN`, on 110 buildings: the
seven unfinished ones too. 103 were theirs, the clear train buttons. The 1,842 it drew that are not theirs
include, for example:

- each City (414) its 51;
- each Library (435) `[544..=578]` as train, where theirs is research, nearly all at `disable` 1 (on 7195 the 551 at 0);
- the Barracks' (436) 60 and 62.

Of theirs it drew none of the 1,135 research buttons: 998 at `disable` 1, 131 at 0 and 6 at 2. The HUD now
draws them all, and nothing else.

**Each arm perturbed alone:**

| perturbation | row | value |
| --- | --- | --- |
| a greyed button orders | `HUD_PANEL_PRESSED` | (234, 1238): the 1,004 greyed presses each `queue_up` |
| the building's `active` unread | `HUD_PANEL_WALKED` | (103, 110, 1238, 1238, 1257): the seven unfinished buildings draw 19 buttons |

**Ours, not the original's.**

- The greyed ink.
- That a press on a greyed button orders nothing, and on a clear research button a `queue_up(t, 1)`.
  `Options::exec`'s train and research arms are still not read (§32.4). The recorded research types (the ages at
  the Library, §32.1) are `queue_up`s of one.
- The panel asks for slot `Input::player`. That is the human's `who` on every lobby of ours. It is not on the 2017
  sample (§26.1).

**The Citizen's build page: no oracle as `panels.py` stood** (~~stopped~~: item 4337 built the unit mode named
below and the HUD draws the original's pages, §32.6). The pass's frame-600 still shows the HUD offering
a Citizen every building in the rules, the wonders at age 1. `tools/recomp/panels.py` cannot produce the
original's page:

- it enters `BuildOut::make_options@00629ed0` alone;
- it lists only the objects whose type is a building type;
- its hook keeps only `make_options@BuildOut`'s adds.

The page is `UnitOut::make_options@00615fc0`, and only in `BUILD_OPTIONS` mode. In `STANDARD_OPTIONS` (0) a
citizen's panel adds the three page buttons, `OPTION_BUILD`, `OPTION_BUILD_MILITARY` and `OPTION_BUILD_WONDER`
(the last unless the game's semaphore `& 2`), and none of their buildings. What an oracle needs, all read off the
export and none run:

1. **The entry `0x615fc0`**, `this` each citizen. That is a unit of type `0x32` or `0x33`, or one
   `ObjectData::is_peasant`, without `+0x68 & 1`.
2. **`MiscAccess::options` poked.** The map's `?options@MiscAccess@@2AAVOptions@@A` (`0xc06204`) holds a pointer,
   as the console's does. Poke `mode` (`+0x74`) to `BUILD_OPTIONS`, which is 1 in the PDB's `OptionMode`. Poke
   `mode_data` (`+0x78`) to the page, and run once for each of 0, 1 and 2.
3. **The hook kept for `make_options@UnitOut`.** The page's add is `Options::add(mode_data, grid_x +0x5c,
   grid_y +0x5d, type, disable, 0)`, with `disable` 1 when `type_avail(t, 1) < 4` or the leader is
   `at_city_limit`. Then `OPTION_BACK`, `OPTION_NEXT` and `OPTION_CANCEL` follow.

**What the page's loop reads**, which a row would measure over `BASE_BUILDTYPES..=0x21e`:

- the type's page by its vtable `+0x1c` and `+0x14` (page 2 asks `+0x14 == 2` and `get_queued`);
- the `objmask & 0x4000000` arm with `BUILD_FLAGS & 4` and `type_avail ≥ 4`;
- the leader's mask bit at `+0x6d00`;
- `has_tech` of the type's `+0x4c`;
- `BuildTypeData::already_built` for `0x20e..0x21e`;
- `at_city_limit`, but not for the Forbidden City.

~~**Not established:** whether the original's wonder page offers the Kremlin, the Eiffel Tower and the Space
Program at age 1 greyed or not at all. The mask and `has_tech` arms decide it, and no run has.~~ Greyed: every
held packet's wonder page offers all seventeen wonders, the three at `disable` 1 (item 4337, §32.6).

## 32.6 The citizen's build pages, against the original's (item 4337)

*Item 4337, 2026-11-17 (`docs/journal/2026-11-17-item-4337.md`). `tools/recomp/panels.py --citizens` runs
`UnitOut::make_options@00615fc0` in `BUILD_OPTIONS` mode on a packet's citizens. The HUD now draws a citizen's
three build pages as the original's. **`HUD_PAGES_WALKED` (32, 32, 1312, 1312, 1312)** on the minted game's
sixteen packets, where the static HUD scores (0, 32, 147, 1312, 1696). No capture, no new packet, no `crates/sim`
change.*

**The oracle.** §32.5's recipe, each address settled in the export and the listing before it was run:

- the entry `0x615fc0`, `this` a citizen, a unit of type `PEASANTS` (0x32) or `PEASANTSKOREAN` (0x33);
- `MiscAccess::options`: the map's `?options@MiscAccess@@2AAVOptions@@A` at `0xc06204` holds a pointer. The
  listing loads it (`mov 0xc06204, %ecx`) and compares `+0x74` with 0 and 1 (`0x61601b`). In the PDB's `Options`,
  `+0x74` is `mode` and `+0x78` `mode_data`. Mode 1 jumps to the page loop at `0x616044`;
- `mode` poked to 1, `mode_data` to the page, one run for each of 0, 1 and 2;
- `Options::add@0072c290` hooked at its entry, its adds kept when the caller is `make_options@UnitOut`.

Each add's first argument is `mode_data`, so a button's option is its page. The page ends with `OPTION_BACK`,
`OPTION_NEXT` and `OPTION_CANCEL`, which the row sets aside. ~~(65, 66, 67)~~ Added in that order, their values
are 66, 65 and 67 (§32.7).

**The sweep.** The 96 runs (16 packets, 2 slots, 3 pages) all returned. Their TSVs are
`~/ron-data/pages/run<N>.tsv`, with logs beside them. Only slots 0 and 1 hold citizens on the minted game.

In `BUILD_OPTIONS` mode the loop reads only the citizen's slot (`+0x9`), and its id (`+0xa`) for the
scenario's ignore list. So one citizen a slot is run. Measured: run1600's nineteen citizens of slot 1 give one
page set (`--every`).

**What theirs offers.** Page 0 has 15 buildings, page 1 nine, and page 2 the seventeen wonders, on every packet
and both slots. Only `disable` moves.

- Slot 0, the human's, which builds nothing: at 7195 it is as at 1. The City, the Mine, the University and nine
  others are greyed; the Farm, the Woodcutter, the Library and the Market are clear; every wonder is greyed.
- Slot 1 at 7195: ten of page 0 are clear, seven of page 1, and on page 2 the Pyramids, the Colossus and the
  Hanging Gardens. The other fourteen wonders, the Kremlin, the Eiffel Tower and the Space Program among them,
  are greyed.

**The page loop**, `Roster::build_pages`. For each building `TypeIndex` over `BASE_BUILDTYPES..=0x21e` whose
`preq[0]` and `preq[1]` are not disabled (`Roster::pages`, read once), in order:

1. **A type with a `FROM`** (`+0x3c`) is offered only if its `obj_masks` carries `0x4000000`, or it has
   `BUILD_FLAGS & 4` and `type_avail(t, 1)` is 4. The hero bit is what puts the Forbidden City and the Red Fort,
   each with a `FROM`, on page 2.
2. **The obsolete**: a type the leader's `obs_flags` (`+0x6cf4`, a `BitMask<806>` whose bytes start at `+0x6d00`)
   marks is not offered, nor one whose `obs` (`+0x4c`) the leader `has_tech`.
   - The loop's running bit starts at 0x40 for `BASE_BUILDTYPES` 0x19e, so the mask is `obs_flags[t]`, the
     sim's `PlayerTech::obs`.
   - `BuildType::init@00632340` reads `OBSOLETE` into `+0x4c` through `tech_key`. Every one of the 129 shipped
     records writes `disable`, and `LeaderData::has_tech@006e0c80` of that answers 0, so the `obs` arm hides
     nothing on the shipped data.
3. **A wonder `already_built`** (`BuildTypeData::already_built@0063ce10`, `0x20e..=0x21e`) is not offered.
4. **A type that `is(VILLAGE)`** (the City line, 0x19e), and neither `is(FORBIDDENCITY)` nor the Forbidden City
   itself, is greyed when the leader is `at_city_limit` (`LeaderData::at_city_limit@006e0d30`).
5. **The page** is the type's `cat` (`TypeData +0x14`). `BuildType::init` resolves `CAT` with
   `Categories::find_key(&build_cats, …)` against `rules.xml`'s `building_cats`: `E` 0, `M` 1, `W` 2.
   - Pages 0 and 1 take their `cat` and not a wonder (vtable `+0x1c`).
   - Page 2 takes `cat` 2, and a wonder only while `LeaderData::get_queued@006e0d50` is 0. For a wonder, that is
     its own `num_queued`: no site of it placed and unfinished.
   - The loader is `rondata::load::Loaded::build_cat`, in building-record order, held to 18, 93 and 18 records
     by `every_building_has_a_page`, seen red reading `unit_cats`.
6. **`disable`** is 1 when `type_avail(t, 1)` is under 4 or the limit greys the type, else 0.

**What the HUD does.** With the walk, `Input::panel` gives a unit selection the three pages' buttons at once,
each `(Event::Place(t), button)`, when the selection holds one of the slot's own citizens, and nothing
otherwise. Without the walk, it keeps the static page, clear, for any unit selection, so the counts over the 50
recordings are unchanged. A press on a greyed page button is consumed (§32.5's arm) and arms nothing.

**The count** (`the_pages_of_the_packets_on_our_walk`, `crates/client/src/input.rs`). For each held packet's
citizens, the citizen alone is selected for its slot on the walk's own scene at the packet's frame. The test
asserts that it is a citizen there. `hud::roster_menu`'s buttons are set whole (type, option, `disable`)
against the original's three pages.

| row | (equal, citizens, both whole, theirs, ours) |
| --- | --- |
| **`HUD_PAGES_WALKED`** | **(32, 32, 1312, 1312, 1312)**, seen red pinned at zeros |
| `HUD_PAGES_STATIC`, the HUD without the walk | (0, 32, 147, 1312, 1696) |
| **`HUD_PAGES_PRESSED`** (pressed as `disable` says, pressed) | **(1312, 1312)**, seen red pinned at zeros |

**The value diff.** The static HUD drew 53 buttons a citizen, every one `(t, 0, 0)`: 1,696 on 32 citizens. Of
theirs it drew only the 147 clear page-0 buttons. For example:

- it drew fourteen upgrades no page offers, on every packet: the Auto Plant (429), the Factory (431), the
  Anchorage and the Shipyard (433, 434), the Keep, the Stockade and the Bunker (440 to 442), the Castle, the
  Fortress and the Redoubt (444 to 446), and the Observation Post, the Air Defense, the Radar and the SAM (522 to
  525). They are on its page by `BUILD_FLAGS & 4`, which theirs asks only with `type_avail` 4;
- it lacked the Forbidden City and the Red Fort, which theirs offers by the hero bit;
- it drew theirs page 1 and 2 types under option 0;
- it drew every wonder clear. At 7195 theirs greys fourteen of slot 1's wonders and all seventeen of slot 0's.

**Each arm perturbed alone** (`HUD_PAGES_WALKED`, unless named):

| perturbation | value |
| --- | --- |
| the `FROM` gate dropped | (0, 32, 1312, 1312, 1824): the Town, the Metropolis, the Auto Plant and the other upgrades drawn greyed |
| the hero bit unread | (0, 32, 1248, 1312, 1248): the Forbidden City (531) and the Red Fort (534) lost |
| `type_avail` unread in the `FROM` arm | (0, 32, 1312, 1312, 1760) |
| the city limit unread | (0, 32, 1280, 1312, 1312): the City (414) drawn clear |
| `disable` from the limit alone | (0, 32, 251, 1312, 1312) |
| `hud::event`'s greyed filter dropped | `HUD_PAGES_PRESSED` (219, 1312): 1,093 greyed presses arm a placement |
| `obs_flags` and `has_tech(obs)` unread, `already_built` unread, the wonder sites unread, the limit always on | unchanged |

**Ours, not the original's.**

- ~~The three pages drawn at once. The original's citizen shows `OPTION_BUILD`, `OPTION_BUILD_MILITARY` and
  `OPTION_BUILD_WONDER` in `STANDARD_OPTIONS` mode, and one page after the press.~~ One page at a time since
  item 4339 (§32.7).
- A press on a greyed page button arms nothing. `Options::exec`'s build arm is not read.
- The panel's grid (`+0x5c`, `+0x5d`, which the TSV carries), the page's `OPTION_BACK`, `OPTION_NEXT` and
  `OPTION_CANCEL`, and the buttons' places.

**Confidence, and what is not established.**

- **Backed by the oracle**: every page button of the 32 citizen-pages on the minted game's walk, type, option
  and `disable`, and the press of each.
- **Exercised by no held packet** (each perturbation above changes nothing; where on our walk a packet would
  reach each one: §32.7):
  - the `obs` arms;
  - `already_built`;
  - the wonder-site arm of page 2;
  - a leader not `at_city_limit`, which every held packet's two slots are;
  - the `objmask`-without-`FROM` case.
- **Not built**:
  - `make_options`' `is_peasant` arm for a unit inside a carrier (`+0x2b4 & 0x10`);
  - the `+0x68 & 1` gate on the page buttons;
  - the scenario's `objects_ignoring_orders`;
  - the semaphore's `& 2`, which hides `OPTION_BUILD_WONDER`.

  The HUD offers the pages to type 0x32 or 0x33 alone.
- `at_city_limit`'s second argument is an unaffected register in the decompile, which the sim's
  `at_city_limit(who)` does not take; no packet tells them apart.

## 32.7 One page at a time, and where the idle arms are (item 4339)

*Item 4339, 2026-11-17 (`docs/journal/2026-11-17-item-4339.md`). The citizen's panel now pages as the
original's: the standard panel's page buttons, then one page with `OPTION_BACK`, `OPTION_NEXT` and
`OPTION_CANCEL`. **`HUD_PAGES_PAGED` (32, 32, 416, 416)**, seen red pinned at zeros. No packet on disk reaches
§32.6's four idle arms; our walk names the frames that would. No capture, no new packet, no `crates/sim` change.*

**The first act: no held packet reaches an arm.** `the_page_arms_on_our_walk` walks the minted script to frame
24,000. It records each frame where a slot's state for the idle arms changes: `at_city_limit`, `wonders_built`,
and the wonder types the slot has sited (`PAGE_ARMS_WALKED`).

| frames | slot 0 | slot 1 |
| --- | --- | --- |
| 1..383 | at its limit | at its limit |
| 383..577 | at its limit | **under its limit** |
| 577..7431 | at its limit | at its limit |
| 7431..12783 | at its limit | **under** |
| 12783..14312 | at its limit | **under**, the Pyramids (526) **sited** |
| 14312..24000 | at its limit, the Pyramids **built** | **under**, the Pyramids **built** |

No page type is obsolete for any slot on any frame (`PAGE_ARMS_OBS` 0). This agrees with §32.6's reading that
the `obs` arm hides nothing on the shipped data, and `obs_flags` is never set on this game.

- The packets on disk: 133 `frame-snapshot.bin` under `~/ron-golden`, none under `~/ron-data`. Those of the
  minted file are the sixteen held (frames 1 to 7195) and run1562 (91). The rallied and buildmasked files'
  run1603, run1615 and run1615b (6860, 6865, 6869) play other scripts, which this walk does not hold, and fall
  before 7431 in any case. The other 113 are other lobbies' games.
- **`PAGE_ARMS_HELD` 0**, seen red pinned at 1: no held citizen's slot stands under its limit or with a wonder
  built or sited at its packet's frame.
- **The game that would reach them** is the minted file's own playback (run1600's recipe, `RON_STATE_FRAME`
  moved):
  - a packet in 383..577 reaches the city limit (slot 1's City clear);
  - one in 12783..14312 reaches the wonder-site arm and the limit;
  - one from 14312 reaches `already_built`, for both slots, and the limit.

  Two packets, for example at 13000 and 14400, reach all three. No game on the walk reaches the `obs` arms.

**The standard panel's oracle.** `panels.py --citizens --standard` is §32.6's run with `mode` poked to 0
(`STANDARD_OPTIONS`). Its 32 runs on the sixteen packets all returned, to `~/ron-data/pages-standard/`. Every
citizen gets the same eleven adds. The three page buttons are `OPTION_BUILD`, `OPTION_BUILD_MILITARY` and
`OPTION_BUILD_WONDER` (0, 1, 2), each with type −1 at grid (k, 1), clear. Beside them are `OPTION_REPAIR` (3)
at (3, 1), `OPTION_ALARM_PEASANT` (27) at (4, 0), and six other standard adds of the unit.

**The paging**, `Options::exec@007188c0`'s cases, as `Input::event`'s `Event::Page` arm reads them:

- **0, 1, 2** (a page button with no type): `set_mode(BUILD_OPTIONS, option)`, when the group has a leader,
  `can_activate`, counts `COUNT_PEASANTS`, and the option is not `OPTION_BUILD_WONDER` under `semaphore[2] & 2`;
- **0x41, `OPTION_NEXT`**, in `BUILD_OPTIONS`: `mode_data` becomes `(mode_data + 1) % n`;
- **0x42, `OPTION_BACK`**, in `BUILD_OPTIONS`: `n − 1` from page 0, else `mode_data − 1`;
- **0x43, `OPTION_CANCEL`**, outside `DIPLO_OPTIONS` and `STANDARD_OPTIONS`: `set_mode(STANDARD_OPTIONS, 0, 0)`.

Here `n` is `~(semaphore[2] >> 1) & 1 | 2`: three pages, or two in a game with `semaphore[2] & 2`. That is the
sim's `Lobby::conquest`, read through `pages_of`, and in such a game `make_options` adds no
`OPTION_BUILD_WONDER` either.

- The page loop adds `OPTION_BACK` at grid (2, 3), `OPTION_NEXT` at (3, 3) and `OPTION_CANCEL` at (4, 3). Their
  values are 66, 65 and 67, from the TSVs' grid columns, and the sweep of `WallOut::make_options` names 0x42
  `OPTION_BACK` too.
- A new selection returns the panel to the standard mode: `SelectGroup::clear` and `update_info` call
  `Options::reset@0072c040`, which writes `STANDARD_OPTIONS`. `Input::press_select` and the box set
  `Input::page` to `None`.

**What the HUD does.** With the walk, a selection holding one of the slot's citizens is offered, while
`Input::page` is `None`, the page buttons alone, each `(Event::Page(k), (−1, k, 0))`. On page `k` it is offered
`Roster::build_pages`' buttons of option `k`, each `Event::Place`, then the page's three buttons. Without the
walk the static page is kept (§32.6). `hud::page_label` names the typeless buttons; the names are ours.

**The count** (`the_pages_of_the_packets_on_our_walk`). For each held citizen there are thirteen states, each
reached by presses at the buttons' centres through `hud::event`:

- the fresh standard panel;
- each page button pressed;
- from each page so reached, `OPTION_NEXT`, `OPTION_BACK` and `OPTION_CANCEL` pressed.

A state is equal when `Input::page` is the mode the reading sets and the drawn buttons are, whole, the
original's adds in that mode. In standard mode that is the page buttons; on page `k` it is page `k`'s adds with
its three buttons.

| row | value |
| --- | --- |
| **`HUD_PAGES_PAGED`** (citizens every state equal, citizens, states equal, states) | **(32, 32, 416, 416)**, seen red at zeros |
| `HUD_PAGES_WALKED`, the three pages drawn one at a time and joined | (32, 32, 1312, 1312, 1312), unchanged |
| `HUD_PAGES_PRESSED`, each page's buttons pressed on that page | (1312, 1312), unchanged |
| `HUD_PAGES_STATIC` | (0, 32, 147, 1312, 1696), unchanged |
| `HUD_PAGES_PAGED` with `OPTION_NEXT` turning backward, `(k + 2) % n` | (0, 32, 320, 416): the 96 next-states lost |

**The value diff.** Before this item the HUD drew a citizen's 41 page buttons at once, under no mode: its
standard state drew 41 buttons where the original's draws three, `(−1, 0, 0)`, `(−1, 1, 0)` and `(−1, 2, 0)`. Its
page states drew all three pages where the original's draws one, and it had no `(−1, 65, 0)`, `(−1, 66, 0)` or
`(−1, 67, 0)`.

**Ours, not the original's.**

- The page buttons' labels and places, and the HUD's single row for every mode.
- ~~The standard panel's other adds: `OPTION_REPAIR`, `OPTION_ALARM_PEASANT`, the stance, the halt and the rest.
  The HUD draws the page buttons alone.~~ Drawn whole since item 4346 (§32.9).
- A press that arms a placement leaves the page as it stands; `Options::exec`'s build arm, which sets
  `selecting_spot`, is still unread (§32.6).

**Confidence, and what is not established.**

- **Backed by the oracle**: the standard panel's page buttons and each page's adds, on the 32 held citizens.
- ~~**One reading**: the turns' arithmetic, `exec`'s cases 0 to 2 and 0x41 to 0x43. The count asserts our pages
  follow it, and each page it reaches is diffed, but no run of `exec` checks the turn itself.~~ Run on three
  packets, both page counts, 63 of 63 (§32.8).
- **Exercised by no held packet**: ~~the `semaphore[2] & 2` arm (two pages, no `OPTION_BUILD_WONDER`)~~ (its
  turns run under a poked flag, §32.8) and the `+0x68 & 1` gate, as well as §32.6's four arms, which the table
  above places on our walk. ~~Of those four,~~ the limit, site and `already_built` arms are held since §32.8;
  `obs` is not.
- `Options::reset`'s other callers (`Console::right_click`, `on_key_down` and the rest) are not read. A right
  press leaves our page as it stands.

## 32.8 The idle arms held, and the turns run (item 4343)

*Item 4343, 2026-11-17 (`docs/journal/2026-11-17-item-4343.md`). Two packets of the minted file's playback,
run1652 at 13000 and run1653 at 14400, reach three of §32.6's four idle arms, and the HUD's pages equal the
original's on them. `Options::exec`'s page turns are run on three packets. No `crates/sim` change.*

**The packets.** Each is run1600's recipe with `RON_STATE_FRAME` moved (`docs/RUNS.md`, run1652 and run1653), and
each packet's checksum stream equals the original's sums on every line. Both are wired into `diff::checksum_frames::MINTED_PACKETS`: our walk under the pump holds all twelve state lines
whole against each packet, and its hook set is run1578's on the same frame. Our walk holds every citizen of both
packets, by slot and id, as a citizen. At 13000 slot 1 stands under its city limit with the Pyramids (526) sited.
At 14400 both slots see the Pyramids built (`wonders_built` is the game's, not a slot's), and slot 1 is under
its limit. `PAGE_ARMS_HELD` **0 → 3**: run1652's slot 1 and run1653's two slots.

**The rows widened** over `panels.py --citizens` and `--standard` on both:

| row | item 4339 | item 4343 |
| --- | --- | --- |
| `HUD_PAGES_WALKED` | (32, 32, 1312, 1312, 1312) | **(36, 36, 1473, 1473, 1473)** |
| `HUD_PAGES_STATIC` | (0, 32, 147, 1312, 1696) | (0, 36, 175, 1473, 1908) |
| `HUD_PAGES_PRESSED` | (1312, 1312) | (1473, 1473) |
| `HUD_PAGES_PAGED` | (32, 32, 416, 416) | **(36, 36, 468, 468)** |

**Each arm perturbed turns the widened row red**, once each:

| arm perturbed | `HUD_PAGES_WALKED` | `HUD_PAGES_PAGED` | what the HUD drew that the original did not |
| --- | --- | --- | --- |
| `already_built` ignored | (34, 36, 1473, 1473, 1475) | (34, 36, 462, 468) | the built Pyramids, both slots at 14400 |
| `at_city_limit` always true | (34, 36, 1471, 1473, 1473) | (34, 36, 462, 468) | slot 1's two village buttons greyed, both packets |
| the site gate (`get_queued`) ignored | (35, 36, 1473, 1473, 1474) | (35, 36, 465, 468) | the sited Pyramids on slot 1's page 2 at 13000 |

**The turns, run** (`panels.py --turns`, `the_page_turns_of_the_packets`). `Options::exec@0072c4b0` is entered on
the options object with the press's option and object −1 (`TYPE_NONE`), and `mode` and `mode_data` are read back
after the frame returns.

- The console's `play` slot's selection is poked to its first citizen alone. Its address is the one `exec`
  reads: `imul $0x9f0, 0x2a0(%eax)` and `add 0xe8d444`, `select_groups+0x14`.
- Both page counts run, `Game::semaphore` byte 2's bit 2 cleared and set.
- From `STANDARD_OPTIONS`: the three page buttons. From each page: `OPTION_NEXT`, `OPTION_BACK`, `OPTION_CANCEL`.
- `GetKeyState` answers 0 under `step4.py`, a stub added for this, so no modifier is held.

**`PAGE_TURNS_RUN` (63, 63)**: 21 turns a packet on run1600, run1652 and run1653, each equal to [`turn`], the
`Event::Page` arm's arithmetic, now its own function. It was seen red pinned at (0, 0), and at (57, 63) with
`OPTION_BACK`'s wrap at 0 instead of `n − 1`. Under two pages, `OPTION_BUILD_WONDER` leaves the standard panel,
and the turns wrap modulo 2. With the packet's own selection (the capital, 0/2000) a page button leaves the mode
unchanged, so the run can tell.

**Ours, not the original's.** The poked selection and flag. A game whose own `semaphore[2] & 2` is set, the
sim's `Lobby::conquest`, is not run; that link is still the reading of §32.7.

**Confidence, and what is not established.**

- **Backed by the oracle**: the limit, site and `already_built` arms (the rows above). The turns 0 to 2 and 0x41
  to 0x43, from the modes our HUD reaches.
- **Not reached**: `obs` (no frame of this game), `+0x68 & 1`, and `exec` from other modes: 0x42 and 0x43 from
  the standard panel clear the selection in the original and leave our page alone (§32.7's
  `Options::reset` line).
- ~~Slot 1's standard panel at 14400 adds an option the held packets did not, option 4 with type 660
  (`TOARMSSPELL`) at (4, 1). The HUD draws no standard add but the page buttons (§32.7, parked 4339b).~~
  Drawn, at 13000 and 14400, from the unit's crafts (§32.9).

## 32.9 The standard panel's other buttons (item 4346)

*Item 4346, 2026-11-17 (`docs/journal/2026-11-17-item-4346.md`). The HUD draws a citizen's standard panel whole,
as `UnitOut::make_options@00615fc0` adds it in `STANDARD_OPTIONS` mode, and a press on each button orders what
the original's press does, or is named where the layer cannot. **`HUD_STANDARD_WALKED` (0, 36, 108, 398, 108) →
(36, 36, 398, 398, 398)**, `HUD_STANDARD_PRESSED` (290, 290), on the eighteen held packets' 36 citizens against
`~/ron-data/pages-standard/`. No capture, no packet, no `crates/sim` change.*

**What theirs adds**, every held citizen, in add order (the PDB's `OptionType` names the values):

| option | grid | type | `disable` | its press (`Options::exec@007188c0`) |
| --- | --- | --- | --- | --- |
| `OPTION_BUILD`, `_MILITARY`, `_WONDER` (0, 1, 2) | (k, 1) | −1 | 0 | the page (§32.7) |
| `OPTION_REPAIR` (3) | (`n`, 1), `n` the page count | −1 | 0 | `do_repair@0071ccb0`: a pick |
| `OPTION_ALARM_PEASANT` (27) | (4, 0) | −1 | 0 | `do_alarm@0071c3f0`: `group`, `alarm` |
| `OPTION_SPELL` (4), slot 1 at 13000 and 14400 | (4, 1) | 660 `TOARMSSPELL` | 0 | `do_spell` (§18) |
| `OPTION_GARRISON` (26) | (1, 3) | −1 | 0 | `do_garrison`: a pick (§23) |
| `OPTION_HALT` (25) | (0, 3) | −1 | 0 | `do_halt@0071c580`: `group`, `halt` |
| `OPTION_TRANSPORT` (14) | (1, 2) | −1 | **1** | `do_transport@0071c500`: `set_transport` |
| `OPTION_MOVE_TO` (9) | (0, 0) | −1 | 0 | `do_move_to(9)`: a pick |
| `OPTION_ATTACK_TO` (10) | (1, 0) | −1 | 0 | `do_move_to(10)`: a pick, under `COUNT_ATTACK` |
| `OPTION_AUTO_EXPLORE` (33) | (0, 2) | −1 | 0 | `do_auto_explore` (§31) |

`OPTION_TRANSPORT`'s `disable` is `level < transport_type`: the leader's level from `leader_flags` (`0x100` 3,
`0x200` 2, `0x400` 1, else 0) against `UnitData::transport_type`, the sim's `transport_level` and
`unit_transport_type`. No held packet's profile sets `prefs & 2`, so no `OPTION_DISBAND`, `OPTION_STANCE`,
`OPTION_GUARD`, `OPTION_PATROL` or `OPTION_ATTACK_GROUND` is added.

**What the HUD does** (`input::standard_panel`). With the walk and no page, a citizen's selection is offered
those adds, each `(event, button)`: the page buttons as before; `Event::Alarm` and `Event::Halt`, new, each the
selection's `group` and its one-byte command (`0x1b`, `0x0c`); an `Event::Spell` for each craft
`UnitScene::crafts` lists, typed with the craft; `Event::Garrison` and `Event::AutoExplore` as before; and
`Event::Unbuilt(option)` for the other four, consumed, ordering nothing. `hud::page_label` names the typeless
buttons.

**The stop: arms the client cannot issue.**

- ~~**`OPTION_MOVE_TO` and `OPTION_ATTACK_TO`** set `selecting_spot`, and the pick's spot
  (`Options::picked_spot@00721c40`) is `execute_at_cursor(0, 3)` or `(0, 1)`. That function's mode argument is
  not read (3,740 lines); §35.1 reads mode 1 on the ground only.~~ Read and built, §32.10 (item 4349).
- ~~**`OPTION_REPAIR`** sets `selecting_spot`; `picked_spot`'s repair arm issues `swarm_around(…, BUILD_AT)` on an
  allied site of the selection's own slot, and a longer arm on a finished building that is not read.~~ Read and
  built, §32.10 (item 4349).
- ~~**`OPTION_TRANSPORT`**'s clear press is `set_transport(can_transport == 0)`; `GroupData::can_transport` is not
  read. Greyed on every held packet, so its press orders nothing either side.~~ Read and built, and its order is the
  original's byte for byte, §32.12 (item 4357).

**The count** (`the_pages_of_the_packets_on_our_walk`):

| row | value |
| --- | --- |
| **`HUD_STANDARD_WALKED`** (equal, citizens, both whole, theirs, ours) | **(36, 36, 398, 398, 398)**; minted at the base's (0, 36, 108, 398, 108) |
| **`HUD_STANDARD_PRESSED`** (as the original's press, pressed) | **(290, 290)**; at the base (0, 0) |
| `HUD_PAGES_PAGED`, whose standard state is now the panel whole | (36, 36, 468, 468); at the base (0, 36, 324, 468) |

A press is counted when `OPTION_HALT` orders `halt`, `OPTION_ALARM_PEASANT` `alarm`, `OPTION_AUTO_EXPLORE` and
`OPTION_SPELL` their events' orders, `OPTION_GARRISON` arms its pick and orders nothing, and a greyed or
`Unbuilt` button orders and arms nothing.

**Each arm perturbed once** (the file restored in a `finally`):

| perturbation | `HUD_STANDARD_WALKED` | `HUD_STANDARD_PRESSED` |
| --- | --- | --- |
| the page buttons alone (the base) | (0, 36, 108, 398, 108) | (0, 0) |
| transport's `disable` unread | (0, 36, 362, 398, 398) | (290, 290) |
| the crafts unread | (34, 36, 396, 398, 396) | (288, 288) |
| `OPTION_HALT` as `Unbuilt` | (36, 36, 398, 398, 398) | (254, 290) |
| `alarm` writing `halt` | (36, 36, 398, 398, 398) | (254, 290) |

**The value diff.** Before, the standard panel drew three buttons a citizen, `(−1, 0..=2, 0)`, of theirs' eleven;
the 290 others (eight a citizen and two `TOARMSSPELL`s) were not drawn.

**Ours, not the original's.**

- The labels and places; the separate GARRISON, EXPLORE and craft buttons still stand beside the panel's.
- The craft's `disable` is 0: theirs greys a craft the leader lacks, a busy unit, or one casting it
  (`has_spell`, `is_busy`, `is_casting`). Every held one is clear.

**Confidence, and what is not established.**

- **Backed by the oracle**: the 398 adds of the 36 held citizens, whole; the transport's `disable`, greyed on
  all 36; `TOARMSSPELL` on slot 1 at 13000 and 14400 only.
- **One reading**: the halt and alarm orders' bytes (`do_halt`, `do_alarm`); no playback has run them.
- **Not built**: the `+0x68 & 1` gate (the sim's `Unit::decoy`), which drops the page buttons, `OPTION_REPAIR`,
  `OPTION_ALARM_PEASANT` and the crafts; no held citizen is a decoy, and `panels.py` has no byte poke to make
  one. The predicates of the last six adds for a unit other than a citizen, and the `prefs & 2` adds.
- The three picks and `set_transport`, above. ~~The three picks~~: §32.10 (item 4349). ~~`set_transport`~~:
  §32.12 (item 4357).

## 32.10 The pick buttons: Move, Attack and Repair on the map (item 4349)

*Item 4349, 2026-11-17 (`docs/journal/2026-11-17-item-4349.md`). The standard panel's three pick buttons now arm
their pick, and the next left press on the map mints the order `Options::picked_spot@00721c40`'s arm issues.
**`INPUT_PICKED` 0 → 24 of 24** (`minted_the_pick_buttons_as_the_original`); `HUD_STANDARD_PRESSED` stays
(290, 290), each pick button now counted as arming its own pick. No capture, no packet, no `crates/sim` change.
The stop is named below: the Move pick on a unit issues `follow`, which no recording on disk carries.*

### 32.10.1 What the original issues

Read off the export by this item's one reader: `Options::do_move_to@0071d260`, `Options::do_repair@0071ccb0`,
`Options::picked_spot@00721c40` (lines 536–727 and 888–899) and `Console::execute_at_cursor@007c6630`.

**The press arms.** Each asks a unit selection (`GroupData::buildings` clear) that `Group::can_activate`:

- `OPTION_MOVE_TO` is `do_move_to(9, 0)`: `selecting_spot`, cursor `0x28`.
- `OPTION_ATTACK_TO` is `do_move_to(10, 0)`. It asks `COUNT_ATTACK` first and arms nothing without it. A selection
  all of type `0x136` gets cursor `0x23`. One all in domain 2 is `do_airstrike` and arms no pick. Any other arms.
- `OPTION_REPAIR` is `do_repair(0)`. It asks `COUNT_PEASANTS`, then arms (`selecting_spot`, cursor 9).

**The spot.** `picked_spot` asks `can_activate(…, 1, …)`, then takes the option's arm:

- **Move and Attack** clear the message, and `reset` the pick unless shift is held. They write the spot to
  `drag_x2`/`drag_y2`, then call `execute_at_cursor(0, mode)`, mode 3 for Move and 1 for Attack. The queue is the
  dispatch's (§33.1): `QUEUE_NEW`, with shift `QUEUE_LAST`, and with shift and alt `QUEUE_FIRST`.
- **Repair** `reset`s unless ctrl or shift is held. It takes `find_target(SEARCH_ALLIED, buildings)`, and every
  order it issues is `QUEUE_NEW`:
  1. A building of the selection's own slot (`+0x4a`) that is not built (`flags & 4` clear):
     `swarm_around(ox, whom, QUEUE_NEW, BUILD_AT)`.
  2. Otherwise, alive (`SubObjectData::flags & 1`) and damaged (`ObjectData::damage`, `+0x24`): the cell's owner
     must be nobody, the viewer or an ally, then `swarm_around(…, REPAIR)`.
  3. Otherwise, a built gather building of one's own whose `num_gatherers` is below its maximum, for a selection
     with `COUNT_CAN_GATHER`: `gather(ox, QUEUE_NEW)`.
  4. Otherwise nothing.

  So a damaged camp with room is repaired by the pick but gathered at by the right press (§6.1). The test holds
  that difference.

**The modes in `execute_at_cursor`.** Every arm that tests `param_2 == 0` is skipped in modes 1 and 3. Those are
the ctrl attack-move (:372), the gather and worker arms (:453, :1293), the spy and Scout arms (:1660, :1843), the
garrison (:2152), and the resource and goods arms (:2223). Of the rest, for a land selection:

- **Mode 3 (Move).** `find_target(SEARCH_ALL, units)` (:1622) takes a unit of any slot and issues
  `issue_follow(ox, whom, queue)`. Otherwise, :2025 takes the non-attack path whatever `COUNT_ATTACK` says, and it
  reaches the ground (:2445): `issue_move_to(drag_x2, drag_y2, queue, 0, 0, MOVE_TO, drag_form, drag_form_mod, 0)`.
  One's own building, or another slot's, falls to the ground.
- **Mode 1 (Attack)**, with `COUNT_ATTACK`, takes the attack path (:2630). `is_over_enemy` or
  `find_target(SEARCH_NON_FRIENDLY, …)` look for another slot's object, which skips one's own buildings:
  - an enemy that is seen gets `issue_attack(ox, whom, 0, queue)` (:2734);
  - a neutral gets `tell_no_war`, and nothing is issued.

  With no enemy, the non-attack path's unit look (:2119) gives `issue_guard` on an ally (the slot itself among
  them), and `issue_follow` on any other unit. Otherwise it is the ground (:2574):
  `issue_move_to(…, ATTACK_TO, −1, −1, 0)`. That is §35.1's line.

**`drag_form` is the last right press's.** `Console::down@007cd8f0` writes `drag_form` and `drag_form_mod` only
when `param_3` is 1, which is `on_right_down`. `Console::clear@007cbc50`, run by `Game::init_console`, sets them
to (0, −1). So the Move pick's ground order carries the formation of the last main-view right press, of whatever
selection was held then, and (0, −1) before any right press.

### 32.10.2 What the layer does

- `Event::Pick(option)` arms `Input::picking` under the press's predicates. `View::attacks` stands for
  `COUNT_ATTACK`, and the unit scene's `is_peasant` for `COUNT_PEASANTS`. Arming any pick clears the others, the
  garrison, the craft and the placement, and the others clear it.
- `Input::picked_pick` is `picked_spot`'s three arms, taken before the garrison's. The Move pick's unit look is
  `View::any_unit`. The Attack pick's is `View::look` with one's own buildings skipped. The Repair pick's is
  `View::own_building`.
- `Input::drag_form` is written at every main-view right press and right drag, and `None` stands for
  `Console::clear`'s (0, −1).
- `standard_panel` hands the three buttons `Event::Pick`; `Event::Unbuilt` is now `OPTION_TRANSPORT`'s alone.

### 32.10.3 The count

`minted_the_pick_buttons_as_the_original`, at the pinned camera, uses a citizen of slot 0 (form 9, width 50), an
enemy unit, one's own unit, and six buildings: one's own site, a damaged one, a damaged camp with room, a whole
camp with room, and two of an enemy's, one of them on the whole camp's anchor. It has 21 pick cases and 3 arming
cases. Each order is held field for field and byte for byte through `rondata::commands::encode`, and the pick's
state after the press is held too. **`INPUT_PICKED` (24, 24)**. It was green at the first run, at 23 cases. The
24th, the enemy's building on one's own, was added when a perturbation did not part.

**Each arm perturbed once** (the file restored in a `finally`), each red by one case: the Repair pick asking room
before damage, and the right press writing no `drag_form`, both (22, 23) at 23 cases; the Move pick's look skipping
one's own units, and the Attack pick's look asking one's own buildings, both (23, 24).

**The orders against the recordings.** Every order the picks mint is a kind and form the layer already mints from
a right press (§6, §10, §35), and a recording carries every one of them but one:

- `move_to` `MOVE_TO` and `ATTACK_TO` (§35.2's 27);
- `attack`, `guard` (10), `swarm_around` (28) and `gather` (11), §11.1.

~~**The stop, named: the Move pick on a unit is `follow`**, and no recording on disk carries a `follow` (§11.1). Its
bytes are §10's, which the original played from the minted file (run1573, `INPUT_FOLLOWED`). It is built, since
nothing new reaches the bytes, but a recorded pick's `follow` is not on disk to check it against.~~ No recording
carries one still, but the original played a pick's `follow` from the minted file in lockstep (run1656, §32.11).

### 32.10.4 Ours, not the original's

- The cursors and the instruction messages are not drawn, and neither are the ping and the acknowledgement
  sounds.
- The Attack pick's all-plane arm (`do_airstrike`) and the all-`0x136` cursor are not read: the scene carries no
  domain.
- `drag_form` written at a right press on an empty selection is `View::formation`'s (0, 50). The original's
  `get_form_mod_option` on an empty group is not read.

### 32.10.5 Confidence, and what is not established

- **One reading**: every arm above. No recording carries a pick's order that can be told from the right press's.
  ~~No playback ran a pick (4349b).~~ The original played one order from each pick button: the Move pick's
  `follow`, the Repair pick's `gather` and the Attack pick's `attack` (run1656, §32.11), and the Move pick's
  ground, the Attack pick's `guard` and ground, and the Repair pick's `BUILD_AT` (run1663, §32.13). The Repair
  pick's `REPAIR` alone is still one reading (4361a).
- **Not built**:
  - the Repair pick's territory test (the cell's owner), as the right press's is not (§6.1);
  - an ally's building or unit, since the layer names no ally;
  - the ground's transport arm for a point in another region (:2486, `LeaderData::can_transport`);
  - mode 1's `+0x48` refusal (an unattackable enemy gets `MOVE_TO` with the press's form).
- **Not established**: whether the original's `find_target(SEARCH_ALL, units)` admits the selection's own members
  (the layer does).

## 32.11 The picks played by the original (item 4352)

*Item 4352, 2026-11-17 (`docs/journal/2026-11-17-item-4352.md`). The score is `Recording:`, which gains the picks:
**`PICKED_WALKED` is 7,500 of 7,500 frames' draws and 700 records, 0 parted**, and each pick's effect is equal on
both sides, 18 of 18 values. `INPUT_PICKED_FILE` is 35 of 35. No `crates/sim` change.*

- **The script.** `script::picked()` is the auto-explored script (§31) and three packages more, one per pick button,
  each from a citizen's selection (the HUD draws the standard panel for a citizen alone):

  | frame | selection | button | pressed on | order |
  | --- | --- | --- | --- | --- |
  | 6830 | Citizen `0/4` | MOVE | Slinger `0/8` | `group [4]`, `follow(8, 0, QUEUE_NEW)` |
  | 6840 | Citizen `0/5` | REPAIR | Farm `0/2007`, whole, 0 of 1 gatherers | `group [5]`, `gather(2007, QUEUE_NEW)` |
  | 6850 | Citizen `0/3` | ATTACK | slot 1's Scout `1/0`, seen | `group [3]`, `attack(0, 1, 0, QUEUE_NEW)` |

- **Stage 0** (`PICK_STAGE`), on each frame of the walk under the picked script, at the opening camera: the citizen at
  (886, 554), (795, 474) and (680, 530); the pick button's centre in the standard panel the HUD draws for it, MOVE
  (391, 984), REPAIR (545, 1012), ATTACK (545, 984); the object pressed at (1082, 631), (1338, 463) and (873, 692).
- **The count.** `minted_picked_at_the_opening_camera`: the auto-explored events and the nine presses, through the
  HUD and the layer, mint `script::picked()` field for field, **`INPUT_PICKED_FILE` 35 of 35**, seen red pinned
  34. Its views carry the walk's sim (`mint_with_sim`), as the window's do. Without it the HUD draws no standard
  panel, and the button presses mint nothing.
- **The file.** `~/ron-golden/recordings/item4352-picked-greatlakes-24000.rcx`, 59,729 bytes, SHA-256
  `0d4d570a69fcf86f87bb212785835b28d0e316cc6695596ae3898b37178f5edf`
  (`the_picked_minted_packages_round_trip`). It holds the auto-explored file's packages, then the three, stamped 34
  to 36. The closing stamp goes from 34 to 37. The client's events through the HUD write it byte for byte.
- **The take.** run1656 (`docs/RUNS.md`) is run1627's line with this file. The playback left no `.rcx` in the lane's
  `Logs\`, so none was removed (DECISIONS 140 §2).
- **Lockstep** (`PICKED_WALKED`, pinned before the read with none parted): draws agree on all 7,500 frames, count
  and sequence; 700 records compared (6800..7499), 0 part.
- **The comparison can fail.** The auto-explored file walked against run1656 parts 669 of 700 records from 6831,
  first on `0/4`'s position, ours (2616, 31800) against theirs (2640, 31797). Its draws part on 6856 at draw 30,
  where the original's is `Guy::set_anim < Unit::do_follow+0x32a` (a scratch test, not kept).
- **Each pick's effect** (`what_the_picks_do_on_both_sides`). Each picked unit's position and head order (`OrderIndex`:
  1 `MOVE_TO`, 7 `GATHER`, 10 `ATTACK`, 11 `FOLLOW`) on 6831, 6841, 6851, 6900, 7200 and 7499. Ours was pinned off
  our walk's print before run1656 existed. The original's records equal ours on all 18. The previous playback's
  walk, the auto-explored file's, is the third column:

  | frame | unit | the original, and ours | the auto-explored file |
  | --- | --- | --- | --- |
  | 6831 | `0/4` | (2640, 31797), `MOVE_TO` | (2616, 31800), `GATHER` |
  | 6851 | `0/5` | (2062, 31735), `MOVE_TO` | (1848, 31608), `GATHER` |
  | 6900 | `0/3` | (2568, 32520), `ATTACK` | (1656, 32376), `GATHER` |
  | 7200 | `0/4` | (1176, 30072), `FOLLOW` | (2424, 32376), `GATHER` |
  | 7200 | `0/5` | (3576, 29688), `GATHER` | (2424, 31416), `GATHER` |
  | 7200 | `0/3` | (1224, 29112), no order | (2040, 31992), `GATHER` |
  | 7499 | `0/3` | (4200, 28296), `GATHER` | (2040, 31992), `GATHER` |

  Through 6900 the follow's head is a `MOVE_TO`, and by 7200 it is `FOLLOW`. The Repair pick's gather walks to the
  Farm and gathers. The attack's target is gone by 7200, and the citizen is gathering again by 7499.
- **Backed by a diff**: the three orders' bytes (the client's file, byte for byte), their play in lockstep over the
  window, and every picked unit's records. ~~**One reading**, still: the arms in §32.10.1 the take does not reach (the
  Move pick on the ground with the right press's form, the Attack pick's `guard` and ground, the Repair pick's
  `BUILD_AT` and `REPAIR`).~~ All but `REPAIR` were played by the original from a minted file (run1663, §32.13).
- **Not established**: whether `Unit::do_follow` is first entered on the tick that takes the package. No entry
  table was kept, and the follow's draw site on 6856 is its only witness.

## 32.12 The transport press, against the original's (item 4357)

*Item 4357, 2026-11-17 (`docs/journal/2026-11-17-item-4357.md`). `OPTION_TRANSPORT`'s press writes the
original's order: **`INPUT_TRANSPORT` 0 → 4 of 4**, byte for byte against `Options::exec` run on run1236's
packet (`the_transport_press_as_the_original`). No capture, no playback, no `crates/sim` change.*

- **What the press writes** (`Options::do_transport@0071c500`). For a unit selection (`buildings` clear) that
  `Group::can_activate(…, 0, −1)`, `GroupOut::issue_set_transport@0070ad10(can_transport == 0)` writes `group`
  and `set_transport` (`0x0e`, `[flag i32]`). Then `S_TRANSPORT_ON_ACK` or `_OFF_ACK` plays. **It never reads the
  leader's level**: the greying (§32.9) is the panel's. `Group::action_set_transport` forces the flag to 0 at
  level 0 (`docs/TRANSPORT.md` §3.4).
- **`GroupData::can_transport@0070b5b0`** is a function over the members, not a field:
  - the `buildings` arm answers 0, and so does an empty group;
  - for each member that is active and on the map (vslots `+0x8`, `+0xbc`), or a plane (`+0xc0`): if it fails
    `UnitData::can_transport` (`unit_masks & 0x800000` unvetoed, or the type's `unit_flags & 0x10`;
    `docs/TRANSPORT.md` §3.2), the answer is 0 at once;
  - the answer is 1 if one member at least was asked and every one passed.

  So a mixed selection turns the bit on, and only a selection whose every member has it turns it off. Its only
  writers are the leader's (§3.4's list). Nothing on the panel's side caches it.
- **Who can press it.** `CommandManager::check_accept_issue@00940a70` asks
  `Player::is_active_connection` of the console's `play`. So the press issues from the human's seat alone, and a
  computer's seat writes nothing (run1236's who 1 at level 3: size 0).
- **The layer** (`input::Event::Transport`, `input::group_can_transport`). `standard_panel` hands the button
  `Event::Transport`, greyed as before. The press asks the walk's sim (`View::sim`) for each member's
  `alive() && on_map`, `Sim::is_plane` and `Sim::unit_can_transport`. Without the walk it writes nothing.
  `Event::Unbuilt`, which no button handed any more, is removed.
- **The original's order** (`tools/recomp/panels.py --transport`, `~/ron-data/transport-press/run1236.tsv`). On
  run1236's packet at 4179, from slot 0's seat: four selections of slot 0's citizens `0/1` and `0/2`, with each
  member's `+0x68` poked. Each run stops in `Sound::init@0053b590` under the ack, after the issue, and the bytes
  are read there:

  | selection | `0x800000` | the original's bytes, and ours |
  | --- | --- | --- |
  | `0/1` | set | `00 01 0001 00 0e 00000000`: `group [1]`, `set_transport(0)` |
  | `0/1` | clear | `… 0e 01000000`: `set_transport(1)` |
  | `0/1`, `0/2` | set, set | `00 02 0001 0002 00 0e 00000000` |
  | `0/1`, `0/2` | set, clear | `… 0e 01000000` |

- **The count.** Ours: the same ids on our walk's frame 1, each member's `auto_transport` set as the row pokes it,
  through `Event::Transport`. 4 of 4 equal. Each arm was perturbed once, the file restored after each. The arm
  writing nothing, the base, read (0, 4). The flag not negated read (0, 4). "Any member" for "every member" read
  (3, 4).
- **The packet where it is live.** None on disk is live for the human's seat. I scanned all 133 packets' gamelogs
  for a `leader_flags` with `0x100`. Fifteen hold one (run785 to run959, run1236, run1385p, run1608, run1640,
  run1655, run1655b), each on a computer's slot, and a computer's seat cannot issue. On run1236 at 4179, who 1
  reads `0x80703`, and its citizen carries the bit (`0x840008`). So the order is checked from the human's seat with
  the button greyed, theirs run at `exec` and ours at the layer, past the greying on both sides.

**Ours, not the original's.** The two acks are not played.

**Confidence, and what is not established.**

- **Backed by the oracle**: the order's bytes for one and two members, both arms of the bit, and the
  every-member rule (the mixed row).
- **One reading**: the on-map and plane predicates. Every member checked was a citizen on the map. The
  `unit_flags & 0x10` arm (no citizen carries it). ~~`action_set_transport`'s effect played from a minted file.
  The original played the command from its own issuer in chapter twenty (run249, `docs/GOLDEN.md` §28), never
  from a file.~~ Played from a minted file at level 0 on run1668 (§32.14); the level-3 arm is still run249's alone.
- **Not established**: a live press, which needs the human's level at 3 (a Dock and `TRANSPORT_BONUS`). No
  script of ours builds that.

## 32.13 The picks' other arms, played by the original (item 4361)

*Item 4361, 2026-11-18 (`docs/journal/2026-11-18-item-4361.md`). The score is `Recording:`, which gains the picks'
other arms: **`ARMS_WALKED` is 7,500 of 7,500 frames' draws and 700 records, 0 parted** (run1663), and each arm's
effect is equal on both sides, 40 of 40 values. `INPUT_ARMS_FILE` is 40 of 40. No `crates/sim` change.*

- **The script.** `script::picked_arms()` is the picked script (§32.11) and five packages more, each from one
  citizen's selection at the opening camera:

  | frame | selection | button | pressed on | order |
  | --- | --- | --- | --- | --- |
  | 6860 | Citizen `0/1` | MOVE | bare ground, (1500, 640) | `group [1]`, `move_to(5148, 30423, MOVE_TO, 0, 50)` |
  | 6870 | Citizen `0/6` | ATTACK | Slinger `0/9`, one's own | `group [6]`, `guard(9, 0, QUEUE_NEW)` |
  | 6880 | Citizen `0/10` | ATTACK | bare ground, (800, 700) | `group [10]`, `move_to(3306, 33036, ATTACK_TO, −1, −1)` |
  | 6890 | Citizen `0/4` | the Farm's key | ground, (1010, 700) | `group [4]`, `build(3994, 32387, Farm, QUEUE_NEW)` |
  | 6900 | Citizen `0/5` | REPAIR | the site `0/2009`, unfinished | `group [5]`, `swarm_around(2009, 0, QUEUE_NEW, BUILD_AT)` |

  The placement is not a pick. It lays the site the Repair pick's first arm needs, since no building of slot 0's
  is unfinished on the walk after 940.
- **Stage 0** (`ARM_STAGE`), on each frame of the walk under the arms' script: each citizen's pixel, the pick
  button's centre in the standard panel the HUD draws for it (MOVE (391, 984), ATTACK (545, 984), REPAIR
  (545, 1012)), and the object pressed or the bare ground. A ground press is held to name no unit and none of one's
  own buildings, and its inverse is held to be the script's point.
- **`drag_form` is the last right press's** (§32.10.1). The Move pick's ground order carries `form` 0 and
  `width` 50, which the last main-view right press of the events wrote for a citizen's selection. With
  `Console::clear`'s (0, −1) pinned, the count read red at 39 of 40.
- **The count.** `minted_arms_at_the_opening_camera`: the picked events and the fifteen presses and key, through
  the HUD and the layer (`mint_with_sim`), mint `script::picked_arms()` field for field. **`INPUT_ARMS_FILE` is 40
  of 40.**
- **The file.** `~/ron-golden/recordings/item4361-arms-greatlakes-24000.rcx`, 59,813 bytes, SHA-256
  `9a410084c5328cff5bd5a6f710508dcb8f75c9dc8de431d377980598f77d5311` (`the_arms_minted_packages_round_trip`). It holds
  the picked file's packages, then the five, stamped 37 to 41. The closing stamp goes from 37 to 42. The client's
  events through the HUD write it byte for byte.
- **The take.** run1663 (`docs/RUNS.md`) is run1656's line with this file. The playback left no `.rcx`, so none
  was removed (DECISIONS 140 §2).
- **Lockstep** (`ARMS_WALKED`, pinned before the read with none parted): draws agree on all 7,500 frames, count
  and sequence; 700 records compared (6800..7499), 0 part.
- **The comparison can fail.** The picked file walked against run1663 parts 639 of 700 records from 6861, first on
  `0/1`, ours (4920, 29016) with `GATHER` at its head against theirs (4923, 29041) with `MOVE_TO`. Its draws part
  on 6900 (a scratch test, not kept).
- **Each arm's effect** (`what_the_arms_do_on_both_sides`). Each armed unit's position and head order
  (`OrderIndex`: 1 `MOVE_TO`, 2 `ATTACK_TO`, 6 `BUILD_AT`, 7 `GATHER`, 11 `FOLLOW`) on 6861, 6871, 6881, 6891, 6901,
  7000, 7200 and 7499. Ours was pinned off our walk's print and committed (`7b9f933c6`) before run1663 was
  launched. The original's records equal ours on all 40. A selection of the rows, with the picked file's walk as
  the third column:

  | frame | unit | the original, and ours | the picked file |
  | --- | --- | --- | --- |
  | 6861 | `0/1` (Move, ground) | (4923, 29041), `MOVE_TO` | (4920, 29016), `GATHER` |
  | 7000 | `0/1` | (5148, 30423), no order: at the script's point | |
  | 6871 | `0/6` (guard) | (4710, 29038), head 2 | |
  | 7499 | `0/6` | (5178, 26534), head 2 | |
  | 6881 | `0/10` (Attack, ground) | (2643, 31870), `ATTACK_TO` | |
  | 7000 | `0/10` | (3306, 33036), no order: at the script's point | |
  | 6891 | `0/4` (the Farm's builder) | (3261, 31718), `MOVE_TO` | |
  | 7000 | `0/4` | (3768, 32040), `BUILD_AT` | |
  | 7000 | `0/5` (Repair, site) | (3576, 32136), `BUILD_AT` | |
  | 7200 | `0/4`, `0/5` | (3768, 31992) `GATHER`; (1908, 32124) `MOVE_TO` | |

  The two ground orders end at the script's points. The guard's head is order index 2 on both sides from 6871
  to 7499. Both builders hold `BUILD_AT` on 7000, and the builder gathers at the finished Farm by 7200.
- **Backed by a diff**: the five orders' bytes (the client's file, byte for byte), their play in lockstep over
  the window, and every armed unit's records. That covers the Move pick's ground arm with the right press's
  `drag_form`, the Attack pick's ally and ground arms, and the Repair pick's first arm.
- **One reading, still: the Repair pick's `REPAIR` arm** (parked 4361a). No building of slot 0's is damaged on the
  walk, from frame 0 to 24,000 at every twentieth frame and from 7,400 at every tenth. A building's disband is a
  timer, not a wound (`docs/GOLDEN.md` §165). So no person's events on this game make the arm's target.
- **Entered by a capture** (item 4381, run1675; `rondata::blind::TRACES`): the REPAIR press, `Options::do_repair`,
  on 724 in a live game of this lobby, `tools/gamelog/coverage/blind4381-repair.cmd`. F13 is bound to
  KEYMAP_OPTION_REPAIR (392, the PDB's KeyMap enum). `KeyMap::keymap_options[392]` in the PE is (3, −1),
  OPTION_REPAIR. The key, over the selected Citizen `0/6`, enters `Console::exec_keymap`, `Options::exec` and
  `do_repair` on 724, and it **arms** the pick: `MessageWin::add_instructions` is first entered on 724, and
  `picked_spot` is entered nowhere in the trace. Both `I_KEY` records (724, 764) map key 124 to 392. The Barracks
  `0/2007` beside it is wounded by the console's `eval damage_object(1, 2007, 40)` on 640 (`ScenarioFuncSet::
  damage_object@009f5bd0`). Its `damage` is 480 from 690 to 1000. The DLL's `@repair 0 2007 0 6` on 800 issues
  the REPAIR swarm (`process_swarm_around` 800, `Unit::add_repair_order` 800). The Citizen is still walking on
  1000, so `Unit::do_repair` is not entered in the window. The arm's effect on both sides is still one reading:
  no minted file wounds a building of slot 0's, and the console's eval is no order a file carries (4381a). A minted
  file now wounds one, through a `play` 1 attack, and the original plays the arm from it (run1679, §32.15). The
  values wait on 4383a.
- **Not established**: the guard's head order. It is index 2 in both dumps, which is `ATTACK_TO`'s number. Whether
  `issue_guard`'s order is stored as an `ATTACK_TO` or the reader names it so is not read here.

## 32.14 A minted `set_transport`, played by the original (item 4375)

*Item 4375, 2026-11-18 (`docs/journal/2026-11-18-item-4375.md`). The score is `Recording:`, which gains the transport
press: **`TRANSPORT_WALKED` is 7,500 of 7,500 frames' draws and 700 records, 0 parted** (run1668). The press's
effect is equal on both sides, 5 of 5 frames: none. `INPUT_TRANSPORT_FILE` is 41 of 41. No `crates/sim` change.*

- **The script.** `script::picked_transport()` is the arms' script (§32.13) and one package more: on 6910, Citizen
  `0/10` (on its way to the Attack pick's ground point), `group [10]`, `set_transport(1)`.
- **Stage 0**, on 6910 of the walk under the arms' script, at the opening camera: the citizen at (833, 638). In
  the standard panel the HUD draws for it, `OPTION_TRANSPORT` stands at (237, 984) with `disable` 1, because slot
  0's level is none and the citizen's `transport_type` is `Civilian`. A press on it through the HUD mints nothing.
  So the order is minted at the layer past the greying, `Event::Transport`, as §32.12's count is.
- **The flag.** No slot-0 unit carries `0x800000` (run1663 on 6901, run1668 on 6911: `0/10`'s `unit_masks` is 8).
  So `GroupData::can_transport` answers 0 and the press writes `set_transport(1)`.
- **The count.** `minted_transport_at_the_opening_camera`: the arms' events, a press on the citizen and
  `Event::Transport`, through the HUD and the layer (`mint_with_sim`), mint the script field for field.
  **`INPUT_TRANSPORT_FILE` is 41 of 41**, seen red at 40 with the script's flag at 0.
- **The file.** `~/ron-golden/recordings/item4363-transport-greatlakes-24000.rcx` (named before the item was
  renumbered), 59,825 bytes, SHA-256 `7eea12c243d18cc9635d8c56241c586d70ad70cb4d4be2c134740b10a21f894f`
  (`the_transport_minted_packages_round_trip`). It is the arms' file's packages, then the one stamped 42; the
  closing stamp goes from 42 to 43. The client's events write it byte for byte.
- **Our stream.** `Stream`'s pump now takes `set_transport` (`input::group_set_transport`, item 803's entry). It
  was skipped as "not mapped" before. No recording on disk carries the command (`KINDS_ON_DISK`), so no other
  walk changes.
- **The take.** run1668 (`docs/RUNS.md`) is run1663's line with this file. The playback was not refused. It left
  no `.rcx` but the run's own `input.rcx` symlink, so none was removed.
- **Lockstep** (`TRANSPORT_WALKED`, pinned before the read with none parted): draws agree on all 7,500 frames,
  count and sequence; 700 records compared (6800..7499), 0 part.
- **What the original does with the order** (`TRANSPORT_ENTRIES`, off each take's trace by `Trace::first_entry`).
  `CommandPackage::process_set_transport@00948f60`, `Group::action_set_transport@007024b0` and the member walk's
  `UnitData::can_ever_transport@0046f290` are first entered on 6909, the tick that takes the 6910 package
  (`process_guard` reads 6869 for 6870's on both takes). None of the three is entered on run1663. So the original
  processes the order and walks the member, and at level 0 the flag is forced to 0 (§32.12, `docs/TRANSPORT.md`
  §3.4).
- **Its effect** (`what_the_transport_press_does_on_both_sides`). `0/10`'s `0x800000` (ours `auto_transport`), its
  position and its head order on 6910, 6911, 6912, 7000 and 7499. Ours was pinned off our walk's print and committed
  (`7a8746e06`) before run1668 was launched. It equals the arms' file's walk on every row, and the original's
  records equal it on all five:

  | frame | `0x800000` | position | head |
  | --- | --- | --- | --- |
  | 6910 | clear | (2991, 32508) | `ATTACK_TO` |
  | 6911 | clear | (3003, 32530) | `ATTACK_TO` |
  | 6912 | clear | (3015, 32552) | `ATTACK_TO` |
  | 7000 | clear | (3306, 33036) | none |
  | 7499 | clear | (4248, 28296) | `GATHER` |

- **The comparison can fail.** With `Sim::set_transport`'s level-0 force removed (a scratch edit, reverted), ours
  sets the bit on 6911 and holds it to 7499, and the pinned row reads red. The take's records cannot tell this file
  from the arms' file, because the order writes nothing at level 0. The trace's entries are what tell them apart.
- **Backed by a diff**: the order's bytes (the client's file, byte for byte), its play in lockstep, the functions
  it enters on the original's side, and the bit on both sides at level 0.
- **Not established**: the level-3 arm from a minted file, where the bit is set or cleared. It needs the human's
  level at 3 (a Dock and `TRANSPORT_BONUS`), and no script of ours builds that (§32.12).

## 32.15 The Repair pick's `REPAIR`, on a building the computer wounds (item 4383)

*Item 4383, 2026-11-18 (`docs/journal/2026-11-18-item-4383.md`). **`INPUT_REPAIR_FILE` is 42 of 42**, and the original
plays the file (run1679, not refused), but **the walk parts**: `REPAIR_WALKED` reads draws to 7274 of 8500 and 1,337
of 1,600 records parted, first on 7163 (parked 4383a). The arm's effect plays on both sides, ten frames apart. No
`crates/sim` change.*

- **The script.** `script::picked_repair()` is the transport script (§32.14) and two packages more:

  | frame | play | selection | order |
  | --- | --- | --- | --- |
  | 6920 | 1 | slot 1's Bowmen `1/24` to `1/26`, idle at (30900, 21000) | `group [24, 25, 26]`, `attack(2000, 0, 0, QUEUE_NEW)` |
  | 8200 | 0 | Citizen `0/12`, REPAIR, a press on the Capital `0/2000` | `group [12]`, `swarm_around(2000, 0, QUEUE_NEW, REPAIR)` |

  The attack is no person's order. It is the script's, and the count injects it beside the events
  (`mint_with_sim_beside`), because slot 0's client mints nothing for slot 1. The original takes it.
  `RecordGame::read_package@00952d90` is called with `param_3` −1 on playback, which reads any `play`.
  `process_group@0094a0c0` compares the group's `who` with `info.player[play].who`. Slot 1's Scout cannot be
  the wounder (`ATTACK` 0). On our walk the Capital is first wounded on 8190, the earliest of slot 0's buildings.
- **Stage 0**, on 8200 at the opening camera: the citizen at (916, 476), REPAIR at (545, 1012), and the Capital at
  (1127, 521), `hits` 1200 and `health` 1199. The Capital is built, alive and damaged, so the pick takes arm 2
  (§32.10.1).
- **The count.** `minted_repair_at_the_opening_camera`: 43 orders, the 42 of slot 0's minted from the events
  field for field. **`INPUT_REPAIR_FILE` is 42 of 42**. It read red at 41 with the script's swarm made `BUILD_AT`.
- **The file.** `~/ron-golden/recordings/item4383-repair-greatlakes-24000.rcx`, 59,862 bytes, SHA-256
  `d3e5662832136b00a4828ff6dd93f5e7b54dc6ae79d812c78f5aeac5b6b7de04` (`the_repair_minted_packages_round_trip`).
  The stamps 43 and 44 are the two packages, `play` 1 and 0, and the closing stamp goes from 43 to 45. The events
  write it byte for byte.
- **The take.** run1679 (`docs/RUNS.md`) is run1668's line to 8500, with the window 6900..8500.
- **The walk parts** (`REPAIR_WALKED`, pinned at 8500 and none parted before the read, and then re-pinned as
  measured). The first record parts on 7163: slot 1's new Longbowman `1/30` heads `GROUP_ATTACK_TO` (21) on ours
  and `ATTACK_TO` (2) on theirs, and `1/31` stands at (33592, 21949) against (33602, 21946). The draws part on
  7274. The transport file walked whole to 7500 (§32.14), so the parting is the computer's answer once its
  Bowmen are taken: its new archers' attack-move is a group order on ours and a plain one on theirs.
- **The effects** (`what_the_repair_does_on_both_sides`, ours pinned and committed before the take). Equal on
  6920, 6921, 6922 and 7500, which covers the Bowmen standing, their march's first two ticks and their march at
  (22740, 27052). After the parting each side is read by when things happen:

  | | first damage | the Citizen heads `REPAIR` | the Capital whole again |
  | --- | --- | --- | --- |
  | ours | 8190 | by 8250 | by 8350 (2 on 8325) |
  | the original | 8200 | by 8250 | by 8300 (2 on 8250) |

  The transport file's walk wounds nothing. So the Repair pick's `REPAIR` is played from a minted file, and on
  the original it takes the Citizen to the Capital and makes it whole. **The values are not equal on both sides**,
  because the walk parted 1,000 frames before the press.
- **Backed by a diff**: the two orders' bytes (the client's file, byte for byte) and the march to 7500.
  **One reading, still**: the REPAIR arm's values on both sides, waiting on 4383a.
- **Not established**: whether the original gives `GROUP_ATTACK_TO` to any member when the group is the AI's own
  (4383a).

## 33. The shift's queue: the modifiers each issuer reads (item 4293)

*Item 4293, 2026-11-16. Of the 508 orders the census of §30 missed, 200 carried `queued` 1, where every arm of the
layer wrote `QUEUE_NEW`. The census of the 200 came first: all are `QUEUE_LAST`, the shift alone, of four kinds the
layer already issues. The layer now takes the modifiers from the window, and every arm writes the queue its
original issuer writes. `INPUT_WHOLE_ORDERS` 927 · 994 · 508 → **927 · 1,190 · 312** of 2,429; `INPUT_WHOLE` 42 of
50, unchanged. Four `build` orders of the 200 fall to the dragged line, so the missed count fell by 196, not 200; they are the layer's form since item 4304 (§38).*

### 33.1 What each issuer reads

`QueuePos` is `QUEUE_FIRST` 0, `QUEUE_LAST` 1 and `QUEUE_NEW` 2 (`Options::exec@007188c0` writes `~QUEUE_FIRST` for
−1). Each issuer reads shift, ctrl and alt with `GetKeyState` (`0x10`, `0x11`, `0x12`) at the press, and the issuers
do not agree on alt.

| issuer | its queue | ctrl |
| --- | --- | --- |
| `Console::execute_at_cursor@007c6630` (the right press: §6's arms and the ground) | `QUEUE_NEW`; with shift, `alt ^ 1`: `QUEUE_LAST`, or `QUEUE_FIRST` with alt too. Alt is read only while `prefs & 0x400` is clear | with a unit selection (`GroupData +0x49` clear), the attack-move, asked before any object: `move_to(…, ATTACK_TO, −1, −1)`; with alt read too, `MOVE_TO` with the drag's form (§35.1) |
| `WorldMap::on_right_up@008c7050` (the minimap) | `QUEUE_LAST` with shift, else `QUEUE_FIRST` with alt, else `QUEUE_NEW` | `ATTACK_TO` in place of `MOVE_TO` |
| `Options::picked_spot@00721c40`, the build arm (the placement) | as the minimap's; then, unless the type is a wonder (`TypeData::is_wonder_type`, vtable `+0x1c`), with shift or ctrl held the placement stays armed and its queue is `QUEUE_FIRST` with ctrl, overruled by `QUEUE_LAST` with shift | as the queue's column says |
| `Options::do_formation@007215b0` | as the minimap's | not read |
| the ground's gather point in `execute_at_cursor` | no queue: `add_to_end` 1 with ctrl or shift | as the queue's column says |

So shift alone gives `QUEUE_LAST` in every issuer, and the 200 recorded orders say no more than that. Alt alone is
`QUEUE_FIRST` on the minimap and in the placement, and nothing in the dispatch. With a unit selection, alt alone
without shift sends the dispatch to `issue_siege_attack` when the group counts siege (`COUNT_SIEGE`) and an enemy is
under the cursor.

The garrison's queue is a literal `QUEUE_NEW` in the dispatch (both `issue_garrison` calls), so §23's arm is right to
ignore the modifiers. The city's gather writes 2 whatever the keys (§17).

### 33.2 The census (`QUEUED_ORDERS`)

`the_queued_orders_of_the_recordings_on_disk` (`crates/client/src/input.rs`) takes every package on disk whose head
carries a queue other than `QUEUE_NEW`, and counts its orders (the `group` with them) by kind, queue and the census's
verdict. The first act's census, on the base:

| kind | queue | orders | the verdict with the queue set to 2 |
| --- | ---: | ---: | --- |
| `move_to` | 1 | 186 | form |
| `build` | 1 | 6 | form 2, a dragged line 4 |
| `gather` | 1 | 4 | form |
| `swarm_around` | 1 | 4 | form |

No order carries `QUEUE_FIRST`. Twelve more `move_to` orders carry `QUEUE_LAST` in packages of two issues, which
stay the writer's miss. Every kind is one an arm of the layer issues, so the item's stop was not reached.

### 33.3 What the layer does

- `input::Mods` holds shift, ctrl and alt. The window sets `Input::mods` on every `ModifiersChanged`.
- `Input::dispatch_queue` is the dispatch's queue, with alt read under the prefs' `0x400`. It feeds `on_object`'s
  five arms and the ground's `move_to`.
- `Input::map_queue` is the minimap's.
- `Input::placed_queue` is the placement's queue, and whether the placement stays armed after the press.
- The ground's gather point writes `add_to_end` from shift or ctrl.
- ~~**Ctrl on a unit's right press, in the main view or on the minimap, mints nothing.** The original's arm there is the
  attack-move, which the layer has not built (4293a). Minting a `MOVE_TO` would be an order the original does not
  issue.~~ Built in item 4297: ctrl mints the attack-move (§35.3).

**The census's verdict** now takes any of the three queues as the layer's (`QUEUES`). That moves the 196 orders from
missed to form, not to shown: the census does not mint them from a scene (§30.3).

**The count**: `minted_shift_edges` mints every arm under each modifier the issuers read. That is the five object
arms, the ground and the minimap under none, shift, shift with alt, and alt; alt under `prefs & 0x400`; ctrl's
nothing; the placement's queue and its armed state for a Farm and a wonder under six modifiers; and the gather
point's `add_to_end`. **Seen red**: with `QUEUE_LAST` and `QUEUE_FIRST` swapped in the dispatch, it parted at
`Some(0)` against `Some(1)`. `QUEUED_ORDERS` pinned empty parted at the six rows. `INPUT_WHOLE_ORDERS` pinned at the
base parted at `(927, 1190, 312, 2429)`.

**The value diff**, the `queued` field of each kind, recorded against ours before and after (the other fields are of
the layer's form and unchanged):

| kind | recorded | ours before | ours, shift held |
| --- | ---: | ---: | ---: |
| `move_to` | `queued` 1 | 2 | 1 |
| `build` | `queued` 1 | 2 | 1 |
| `gather` | `queued` 1 | 2 | 1 |
| `swarm_around` | `queued` 1 | 2 | 1 |

`PANEL_ROSTER_ORDERS` moved 42 → 44 of builds. The one shifted `build` package of a type no key binds was hidden by
the queue's miss until now. Its type was already on the pages.

### 33.4 Ours, not the original's

- The modifiers are the window's (`winit`'s `ModifiersChanged`), not a `GetKeyState` at the press. A modifier
  pressed between the last change and the press is the same in both. One released without an event is not.
- ~~Ctrl's nothing on a right press (§33.3).~~ The attack-move since item 4297 (§35).

### 33.5 Confidence, and what is not established

- **Backed by the disk**: the census, `QUEUED_ORDERS`, and the counts of §30.1. Every recorded queue is
  `QUEUE_LAST`, which the shift alone gives in every issuer.
- **One reading**: the alt and ctrl arms of §33.1 (`QUEUE_FIRST`, the placement's ctrl, `prefs & 0x400`, the
  gather point's `add_to_end`). No recording carries one, so no score rests on them. Read off the decompile of the
  four issuers by this item's one reader.
- ~~**Not established**: the attack-move (ctrl on a right press). Its `move_to` is `orders` 2 with `−1`/`−1`, the
  54 orders of §30.2's attack-move row if those are the ctrl's; this was not checked (4293a).~~ Checked and built in
  item 4297 (§35): the 54 carry every field the issuers write.
- **Not established**: the siege attack under alt alone. The layer counts no siege, so a selection with siege under
  alt mints an `attack` where the original mints `siege_attack`. No recording carries one.
- **Not established**: whether shift changes anything in the dispatch past the queue. Its other reads (`local_40`)
  are the gather point's `add_to_end`, `ping_dest`'s flag, and the arguments of `issue_flight` and
  `issue_launch_patrol`, none of which the layer issues.
- **Not played**: no playback was owed. Every kind is one the original has played from a minted file, and the queue
  is a field the sim reads (`sim::orders`, `QUEUE_LAST`). Run1631 is unused.

## 34. The right drag's facing: `move_to` `set_angle` 1 (item 4295)

*Item 4295, 2026-11-16. Of the 312 orders the census of §30 missed, 140 were `move_to` orders that carry `set_angle`
1, and the layer had no right drag. The census of the 140 came first: 70 packages, all in the 2017 sample, all of the
layer's fields but the angle, and every angle one `find_angle` gives. The original's issuer was read, and the layer
now takes a right drag and mints its order. `INPUT_WHOLE_ORDERS` 927 · 1,190 · 312 → **927 · 1,330 · 172** of 2,429;
`INPUT_WHOLE` 42 of 50, unchanged. No angle on disk is one the reading does not explain, so the item's stop was not
reached. This section does not touch `crates/sim`: the angle is `sim::movement::find_angle`, already ported and
diff-backed by the emulator's sweep (`crates/sim/tests/sweep/find_angle.rs`).*

### 34.1 What the original's drag issues

- **The press** (`Console::down@007cd8f0`, `param_3` 1): with `dragging` 0, the press's pixel goes through
  `find_cam_vec` and `TerrainOut::convert_mouse_to_terrain` into `drag_x`/`drag_y`, and `drag_x2`/`drag_y2` start equal
  to them. `dragging` takes bit 2. `drag_form` is `GroupData::get_form` clamped up to 0 and `drag_form_mod` is
  `get_form_mod_option`, the same `(form, width)` as a right press's (§7.4). A left press during the drag cycles
  `drag_form` to `(drag_form + 1) % 5` (`is_dragging_formation@007c62c0`). The layer does not cycle.
- **The move** (`Console::on_mouse_move@007cef20`): `drag_x2`/`drag_y2` follow the cursor. Once
  `vector_dist(|select_x2 − select_x|, |select_y2 − select_y|)`, in screen pixels (`+0x328` to `+0x334`, read at the
  listing `7cf15a`..`7cf17f`), passes `click_drag_right_sensitive` (`+0x1d00`), `clicking` is cleared. The constructor
  (`Console::Console@007cbf60`) sets 6. `System::init@00599700` then reads a profile value over it; four runs' packets hold 6, and the fresh profile's fallback is a reading (CLIENT_FIDELITY §3).
- **The release** (`Console::on_right_up@007cd3c0`): the release's pixel is converted into `drag_x2`/`drag_y2`. With
  `clicking` still set, it is `right_click`, the press of §6. With `dragging` exactly 2 and a selection that
  `Group::can_activate`:
  1. A Caravan (`COUNT_TYPE 0x3b`) or a Merchant Fleet (`0x13e`) in the selection looks for a market
     (`find_first_target(SEARCH_NON_ENEMY)`). If it finds one, it issues `issue_trade` and nothing else.
  2. `find_angle@0092d130` with `ecx = drag_x2 − drag_x` and `edx = drag_y2 − drag_y`. This is settled at the listing,
     `7cd6e6`..`7cd70a`; the decompiler prints `find_angle(unaff_EDI, unaff_ESI)`.
  3. The leader: `list[0]` for a building selection, else `GroupData::find_leader`. Its vtable `+8` must answer yes.
  4. With no plane (`COUNT_DOMAIN 4`), `GroupOut::issue_move_to(drag_x, drag_y, queue, 1, angle, MOVE_TO, drag_form,
     drag_form_mod, 0)`. With a plane, it is `issue_patrol(drag_x, drag_y, queue)`.
- **The point is the press's**, `drag_x`/`drag_y`. The release gives only the angle.
- **The queue** is the minimap's (§33.1): shift → `QUEUE_LAST`, else alt → `QUEUE_FIRST`, else `QUEUE_NEW`. Alt is
  read whatever `prefs & 0x400` holds. Ctrl is not read, so a ctrl drag is no attack-move.
- **`CommandManager::issue_move_to@00941720`** writes the angle into the command's `angle` unchanged. It writes
  `form` and `width` as their low bytes.
- **`find_angle`** is a 32-bit binary angle. A turn is `2^32`, 0 is north (−y), and `0x40000000` is east. It is an
  integer arctangent: `t = short · 0x4000 / long`, then `((0x2800 − (|0x1333 − t| · 0xb00 >> 14)) · t & 0xffffc000) <<
  2`, placed in its octant. On an axis it is exact, and `(0, 0)` gives south, `0x80000000`. So every angle it gives has
  its low sixteen bits 0. One step of `t` moves the scaled value by under the mask's `0x4000`, so every multiple of
  `0x10000` is reached (`of_find_angle_reads_the_image`).

### 34.2 The census (`RIGHT_DRAG_*`)

`the_right_drags_of_the_recordings_on_disk` (`crates/client/src/input.rs`) takes every recorded `move_to` with
`set_angle` nonzero:

- **Where**: 70 packages, all in the 2017 sample (`seifer008`), play 0. Each package is one issue with its `group`, so
  140 orders. No bottle capture carries a right drag.
- **`set_angle`**: 1 on every one.
- **The other fields** (`RIGHT_DRAG_FIELDS`), `(form, width, queued, orders, disembark)`: `(0, 50, 2, 1, 0)` 58,
  `(9, 50, 2, 1, 0)` 12. These are the right press's fields. No drag is shifted, none is an attack-move.
- **The angles** (`RIGHT_DRAG_ANGLES`): 70 of 70 in `find_angle`'s image (the low sixteen bits are 0). 13 are exactly
  south, `0x80000000`: no move, or one straight down the world's y axis.
- **By octant** (`RIGHT_DRAG_OCTANTS`, `angle >> 29`): 0: 6, 2: 2, 3: 7, 4: 35, 5: 12, 6: 7, 7: 1. Most face south
  to south-west.
- **By selection** (`RIGHT_DRAG_GROUPS`, the objects the `group` lists): 0 (the last selection again, §20) 28, 1: 19,
  2: 8, 3: 4, 7: 2, 11: 3, and one each of 21, 28, 33, 35, 36, 38.

**Seen red**: `RIGHT_DRAG_FIELDS` pinned with `queued` 1 parted; `RIGHT_DRAG_ANGLES` pinned with 12 south parted.

### 34.3 What the layer does

- **The window** holds a right press until its release (`main.rs`). If any move passed `right_dragged` it sends
  `Event::RightDrag` from the press to the release. Otherwise it sends `Event::RightPress` at the release, where the
  original's `right_click` also reads the release's point (`drag_x2`).
- **`Event::RightDrag`** mints nothing for an empty selection or a building. It mints nothing for a Caravan or a
  Merchant Fleet whose press names an object (`View::trades_drag`): that is the trade route, which is not built.
  Otherwise it mints the `group` and `move_to(ground_at(press), set_angle 1, find_angle(ground_at(release) −
  ground_at(press)), orders 1, map_queue, View::formation, disembark 0)`.
- **The count**: `minted_a_right_drag_faces_as_the_original`, at the pinned camera from `(900, 500)`. A drag right,
  down, left and up the screen mints `0x204d0000`, `0x5fbc0000`, `0x9fc50000` and `0xe0440000`; the camera's turn puts
  screen-right near north-east. No move mints `0x80000000`. Each angle is held against `find_angle` of the two ground
  points, and the point against the press's. The queue is the minimap's, and ctrl mints the drag. A trader's press on
  an object mints nothing, and on the ground it mints the drag. **Seen red**: with the legs swapped (release − press
  reversed), it parted at `0xa04d0000` against `0x204d0000`. With the dispatch's queue for the minimap's, it parted at
  `[1, 2, 0, 2]` against `[1, 0, 1, 2]`.
- **The census's verdict**: `set_angle` 1 with an angle in `find_angle`'s image is of the layer's form, and the rest is
  read as for `set_angle` 0. The 140 move from missed to form, not to shown. The sample's camera and cursor are not
  on disk, so the press's point and the release behind each angle are not checked (§30.3).

**The value diff**, the recorded fields against ours before and after (the point is of the layer's form both times):

| field | recorded | ours before | ours, a right drag |
| --- | --- | --- | --- |
| `set_angle` | 1 | 0 (a right press; no drag) | 1 |
| `angle` | `find_angle(release − press)`, low sixteen bits 0 | 0 | `find_angle(release − press)` |
| `to_x`, `to_y` | the press's point | the press's point | the press's point |

### 34.4 Ours, not the original's

- ~~The slop is tested once at release.~~ A return to the press stays a drag (CLIENT_FIDELITY §3).
  Custom profiles remain open.
- A right press is now minted at its release, not at its press, at the release's pixel.
- ~~The trade arm's test is the press naming any object, not `find_first_target`'s market.~~ The search and
  `verify_trade` are built, §74. The traders are matched by `TypeIndex`, not by lineage.
- ~~`drag_form`'s cycling by a left press during the drag is not taken.~~ Taken and run on a packet, §82 (item 5418).

### 34.5 Confidence, and what is not established

- **Backed by the disk**: the census (`RIGHT_DRAG_*`) and the counts of §30.1. Every recorded drag carries the right
  press's fields and an angle `find_angle` can give.
- **Backed by a diff**: `find_angle` itself, through the emulator's sweep against `sim::movement::find_angle`.
- **One reading**: which pixel gives which point (the press's for the point, the release's for the angle), and the
  queue's modifiers. Read off `on_right_up`, `down` and `on_mouse_move`, with the call's registers at the listing. No
  recording holds the cursor, so no angle on disk is matched to its drag.
- ~~**Not established**: the plane's patrol. With a plane in the selection, the original issues `patrol` where the layer
  mints this `move_to`.~~ Built, §74. The scene carries no domain. No recording carries a dragged `patrol` (4295a). The original's
  bytes are measured on a packet in §72.2, with the trader's arms. Not built (5370a).
- **Not established**: the leader's vtable `+8` test was not named. The layer mints for any unit selection.
- **Measured** in four packets, `click_drag_right_sensitive` 6 (CLIENT_FIDELITY §3).
- **Not played**: no playback was owed. `set_angle` and `angle` are fields the sim reads (`group_action_move_to`,
  `sim::command`), and the original has played them from the 2017 sample. Run1632 is unused.

## 35. The attack-move: ctrl on a right press (item 4297)

*Item 4297, 2026-11-16. Of the 172 orders the census of §30 missed, 54 were `move_to` orders that carry `orders` 2,
`ATTACK_TO`, and since item 4293 the layer minted nothing under ctrl (4293a). The census of the 54 came first: 27
packages, all in the 2017 sample, and every field one the issuers write. The layer now mints the attack-move in the
main view and on the minimap. `INPUT_WHOLE_ORDERS` 927 · 1,330 · 172 → **927 · 1,384 · 118** of 2,429;
`INPUT_WHOLE` 42 of 50, unchanged. No recorded field is one the issuers do not write, so the item's stop was not
reached. This section does not touch `crates/sim`.*

### 35.1 What the original's ctrl issues

- **The main view** (`Console::execute_at_cursor@007c6630`, the right press, `param_2` 0). It reads ctrl (`0x11`) and
  shift (`0x10`), and alt (`0x12`) only while `prefs & 0x400` is clear. With a unit selection (`GroupData +0x49`
  clear) and either ctrl, or alt without shift, it takes this arm before it looks at any object:
  - ctrl without alt: `GroupOut::issue_move_to(drag_x2, drag_y2, queue, 0, 0, ATTACK_TO, −1, −1, 0)`;
  - ctrl with alt: `issue_move_to(drag_x2, drag_y2, queue, 0, 0, MOVE_TO, drag_form, drag_form_mod, 0)`. A debug
    flag (`gamec->semaphore` byte 1, bit 8) takes this arm without alt too;
  - alt alone: the siege attack (§33.5, 4293b).

  The point is `drag_x2`/`drag_y2`, the release's ground point, as for a right press (§34.3). The queue is the
  dispatch's (§33.1).
- **The minimap** (`WorldMap::on_right_up@008c7050`): with no plane in the selection, `ctrl_key()` gives
  `issue_move_to(x, y, queue, 0, 0, ATTACK_TO, −1, −1, 0)` and then `ping_dest`. Without ctrl it is the same call with
  `MOVE_TO`. Alt changes only the queue (the minimap's, §33.1), never the order. With a plane it is `issue_patrol`
  whatever the keys.
- **The panel's button**. `UnitOut::make_options@00615fc0` adds `OPTION_ATTACK_TO` for a unit whose type data has
  `+0x1e8` set, and the keymap names it. Its spot (`Options::picked_spot@00721c40`) sets `drag_x2`/`drag_y2` and calls
  `execute_at_cursor(0, 1)`. On the ground, that issues the same `ATTACK_TO` with −1/−1 and the dispatch's queue. The
  layer has no such button (4297a).

All three write `(set_angle 0, angle 0, ATTACK_TO, form −1, width −1, disembark 0)`. They differ only in the queue
under alt (the dispatch's `QUEUE_NEW`, the minimap's `QUEUE_FIRST`) and in the point's source.

### 35.2 The census (`ATTACK_MOVE_*`)

`the_attack_moves_of_the_recordings_on_disk` (`crates/client/src/input.rs`) takes every recorded `move_to` whose
`orders` is not `MOVE_TO`:

- **Where**: 27 packages, all in the 2017 sample (`seifer008`), play 0. Each is one issue with its `group`, so 54
  orders. No bottle capture carries one.
- **The fields** (`ATTACK_MOVE_FIELDS`), `(orders; set_angle, angle, form, width, queued, disembark)`: `(2; 0, 0, −1,
  −1, 2, 0)` on all 27. No other `orders` value is recorded, so every one is `ATTACK_TO` with no shift and no alt.
- **Minted** (`ATTACK_MOVE_MINTED`): the minimap reaches any world point, so each recorded head is minted there under
  ctrl at its recorded point. 27 of 27 are equal byte for byte through `rondata::commands::encode`.
- **By selection** (`ATTACK_MOVE_GROUPS`): 0 (the last selection again, §20) 4, 1: 3, 2: 1, 5: 1, 7: 1, 8: 3, 10: 1,
  11: 1, 17: 1, 20: 2, 21: 3, 23: 1, 32: 3, 37: 2.
- **Which issuer is not on disk.** With `QUEUE_NEW` the three issuers write the same bytes, and the sample's cursor
  and camera are not recorded. The packages at frames 12337 and 12341 name the same point, `(15315, 21207)`.

**Seen red**: `ATTACK_MOVE_FIELDS` pinned with `queued` 1 parted. With the minimap's ctrl minting `MOVE_TO`,
`ATTACK_MOVE_MINTED` parted at 0 against 27.

### 35.3 What the layer does

- **`Event::RightPress`** with ctrl, a unit selection and the ground point found: the `group` and `attack_to(ground_at
  (release), dispatch_queue)`, before any object under the press. With alt too, and alt read under `prefs & 0x400`,
  it is `move_to` with `View::formation`. A building's selection keeps its gather point (`add_to_end` 1 under ctrl,
  §33.3).
- **`Event::MapRightPress`** with ctrl: `attack_to(the map point, map_queue)`, alt or not.
- **The count**: `minted_an_attack_move_as_the_original`, at the pinned camera, the press at `(900, 500)` on an enemy
  unit and one of one's own. Without ctrl it mints the `attack`. With ctrl it mints `ATTACK_TO` with `QUEUE_NEW`, and
  `QUEUE_LAST` with shift. Ctrl with alt mints `MOVE_TO` with the formation `(9, 50)`, and `QUEUE_FIRST` with shift
  too. Under `prefs & 0x400` alt is not read, so it is `ATTACK_TO` again. Each is held byte for byte. On the minimap,
  ctrl mints `ATTACK_TO` with `QUEUE_NEW`, `QUEUE_LAST` and `QUEUE_FIRST` under none, shift and alt.
  `minted_shift_edges` holds the queues beside the other arms. **Seen red**: with the minimap's queue in the main
  view's arm, it parted at ctrl with alt, `queued` 0 against 2.
- **The census's verdict**: `orders` 2 with `(set_angle, angle, form, width, disembark)` `(0, 0, −1, −1, 0)` is of
  the layer's form. Any other `orders` stays missed. The 54 move from missed to form, not to shown, since the press's
  point is not checked (§30.3).

**The value diff**, the recorded head against ours before and after:

| field | recorded | ours before (ctrl) | ours, ctrl |
| --- | --- | --- | --- |
| the package | `group` and `move_to` | nothing | `group` and `move_to` |
| `orders` | 2 | — | 2 |
| `set_angle`, `angle` | 0, 0 | — | 0, 0 |
| `form`, `width` | −1, −1 | — | −1, −1 |
| `queued` | 2 | — | 2 (the dispatch's and the minimap's, no shift or alt) |
| `to_x`, `to_y` | the point | — | the release's ground point, or the map point |

### 35.4 Ours, not the original's

- The debug flag that turns the main view's ctrl into `MOVE_TO` is not read.
- The minimap's `ping_dest` after the order is not drawn.
- The selection's `can_activate`, and the leader's vtable `+8` test on the minimap, are not read; the layer mints for
  any unit selection.

### 35.5 Confidence, and what is not established

- **Backed by the disk**: the census (`ATTACK_MOVE_*`) and the counts of §30.1. Every recorded attack-move carries
  the fields the issuers write, and each head is minted byte for byte at its point.
- **One reading**: ctrl with alt as `MOVE_TO` with the drag's form, and the alt and shift queues under ctrl. No
  recording carries ctrl with shift or alt, so no score rests on them. Read off `execute_at_cursor` and `on_right_up`
  by this item's one reader.
- **Not established**: which issuer made each recorded order (§35.2).
- ~~**Not established**: the panel's `ATTACK_TO` button (4297a). It writes the same order on the ground. On an object
  it goes through the dispatch's object arms with `param_2` 1, which were not read.~~ Read and built, §32.10 (item
  4349): `attack` on an enemy, `guard` on one's own unit.
- **Not established**: the minimap's plane patrol under ctrl. The scene carries no domain, so the layer mints
  `ATTACK_TO` for a selection with a plane (4295a).
- **Not played**: no playback was owed. `ATTACK_TO` is an order the sim runs (`sim::orders::index::ATTACK_TO`,
  which the AI's armies issue), and the original played these 27 from the 2017 sample. Run1633 is unused.

## 36. Two issues in one turn: one package a turn (item 4302)

*Item 4302, 2026-11-16. Of the 70 orders the census of §30 missed, 38 were packages that hold two issues or more,
which the census called the writer's. The recorded bytes were read first: 9 packages, all in the 2017 sample. In
each, one issue is repeated within one turn behind §20's empty `group`. The layer now writes a turn's orders as one
package, and the minimap gives a building's selection its gather point. All nine mint byte for byte, and the census
calls their 38 orders shown. `INPUT_WHOLE_ORDERS` 927 · 1,432 · 70 → **965 · 1,432 · 32** of 2,429; `INPUT_WHOLE`
holds at 42 of 50. This section does not touch `crates/sim`.*

### 36.1 What the original writes in a turn

- **The issue.** Every `CommandManager::issue_*` (for example `issue_move_to@00941720`, `issue_queue_up@00941be0`)
  asks `check_accept_issue@00940a70`. Then it calls `CommandPackage::add_group@0094bb60` and, if that succeeds,
  `add_command@0094bae0`, both on `command_manager.local_package`. `add_command` appends the bytes and refuses past
  0x200.
- **The turn.** The single-player arm of `CommandManager::process_turn@0093ef10` (semaphore byte 0, bits 0x10 and 4
  clear) checks `local_package.size`. If it is not zero, it stamps the package with the console's `play`, writes it
  to the recording under bit 8, and processes it. So a package is every issue since the last turn, in order. A second
  issue's `group` repeats the first one's, so `add_group` writes it with no objects (§20.1).
- **A turn is not a frame.** Frame 101 holds a `camera` package and then the turn's package. During the pause at
  frame 3839, 24 packages share the frame, one a turn, and two of them hold two issues each.

### 36.2 The recorded turns, and the arms that mint them

`minted_turns_equal_the_recordings` (`crates/client/src/input.rs`) takes every recorded package with two heads or
more (`TURN_KINDS`):

| frames | kind | issues | each issue |
| --- | --- | ---: | --- |
| 101, 3839, 3839 | `move_to` | 2 | `queued` 1 (`QUEUE_LAST`), −1/−1, `orders` 1, the same point twice |
| 7207 | `queue_up` | 3 | type 50, `num` 1 |
| 19159, 19175 | `queue_up` | 2 | type 69, `num` 1; 19159's first `group` is full, `[2041, 2008]` |
| 9094, 14928, 19865 | `gather_point` | 2 | `action` 0, `add_to_end` 0; two points up to 17 units apart, or the same one |

Every package is one kind, play 0, slot 3. 9094's package carries the client's `camera` first, which is not the
layer's.

- **The `move_to`** is the minimap's (§35.1, `MOVE_TO` with −1/−1), pressed twice with the shift held.
- **The `queue_up`** is the roster's button (§32), pressed two or three times.
- **The ground `gather_point`** is the minimap's building arm, which the layer did not have.
  `WorldMap::on_right_up@008c7050`, with a building selection that counts no `TypeIndex` `0x1bf` or `0x208`, calls
  `issue_gather_point(x, y, 0, shift || ctrl)`. With either type selected it calls `issue_launch_patrol`. The main
  view's ground arm (§11.2) would reach these points only on its lattice (§30.3).

### 36.3 What the layer does

- **`input::one_package`**: a turn's orders, which share its frame and seat, as one `Order`, each order's commands
  appended in issue order. **`hud::turn`** runs each of a turn's events through `hud::event` and gives what they
  minted as one package. `Sent` is carried across the turn, so a repeat writes an empty `group`.
- **`Event::MapRightPress`** with a building selection: the `group` and `gather_point(x, y, 0, shift || ctrl)`.
  Nothing with a patrol's launcher selected (`PATROL_LAUNCHERS`, the two types as building indices), and nothing off
  the map.
- **The census** (§30.1): a package with two heads or more gives each issue (each `group` with the orders behind it)
  its own verdict. If any issue is missed the package is missed by that arm. Otherwise it is shown under
  `INPUT_TURNS`, whose test mints every such package.

### 36.4 The counts

- **`INPUT_TURNS` 9 of 9.** Each turn is minted from a scene built for it: the package's group, or for an empty
  group the slot's last full one, with `Sent` the slot's last before it. Each is equal to the recording field for
  field and through `rondata::commands::encode`, and the eight without a camera are equal to the recorded payload
  byte for byte. **Seen red**: with `one_package` keeping only the first order, (0, 9).
- **`TURNS_WRITTEN` 9.** The minted turns are written by `recgame::minted_packages` over the sample's own header,
  the paused pair inside a pause on 3839. They are read back through `recgame::write` and `parse`, and each turn's
  package is on its frame with the recording's bytes.
- **`minted_a_minimap_gather_point_as_the_original`**: `add_to_end` 0, 1 under shift, 1 under ctrl, 0 under alt;
  nothing for either launcher or off the map; two presses in one turn are one package with the second `group`
  empty; a turn with no events is nothing. `minted_an_attack_move_as_the_original` now holds a building's minimap
  press to the gather point, `add_to_end` 1 under ctrl, where it held nothing.
- **Knock-on pins**: `PANEL_ROSTER_ORDERS` 390 → 398 (§32; the 19159 and 19175 turns' type 69 was hidden behind the
  writer's miss); `QUEUED_ORDERS` names the three shifted `move_to` turns `INPUT_TURNS`.

**The value diff**, per turn, recorded against ours before and after:

| turn | recorded | ours before | ours |
| --- | --- | --- | --- |
| 101 | `group []`, `move_to (20090, 12409)`, `group []`, the same `move_to` | two packages on one frame, which `minted_packages` refuses | the recording's 50 bytes |
| 7207 | three `group []` + `queue_up 50` | three packages on one frame | the recording's 36 bytes |
| 19159 | `group [2041, 2008]`, `queue_up 69`, `group []`, `queue_up 69` | two packages | the recording's 28 bytes |
| 9094 | `camera`, `group []`, `gather_point (32214, 33402)`, `group []`, `gather_point (32214, 33419)` | no order: the minimap minted nothing for a building | the recording's two issues, 40 bytes after the camera's 10 |

### 36.5 Confidence, and what is not established

- **Backed by the disk**: the nine turns' bytes and the layer's mint of each.
- **One reading**: the single-player arm of `process_turn` and the minimap's building arm, read off the decompile.
  Neither has had a blind second reading. The score rests on the bytes, not on the reading.
- **Ours, not the original's**:
  - which events share a turn. The original's turn boundary is its clock (`process_turn`, frame 101's two
    packages), and the layer's caller names the turn by the events it passes `hud::turn`;
  - the window (`App::input`) still issues each event's order to the walk as it comes. The walk applies a frame's
    orders in order either way, and the window writes no file;
  - the launcher test reads the scene's building type, where the original counts `COUNT_TYPE` over the selection.
- **Not established**:
  - `add_command`'s 0x200 refusal inside a turn: the layer appends without a cap, and `minted_packages` refuses the
    package whole;
  - `add_command`'s `Random::get` padding under semaphore bit 4, as in §20.5;
  - the minimap's arm under `prefs & 0x400`, which skips the whole press. The layer does not read it there.
- **Not played** (4302a): no playback of a two-issue package from our file was made. The original played these nine
  from the 2017 sample, and each issue is an order the sim runs. Run1637 and run1638 are unused.

## 37. The right press's spy arms: Bribe, Informer, Sniper, Sabotage (item 4303)

*Item 4303, 2026-11-16. The 22 orders §30.2 called "`spell` on an object, the right press's" are 11 packages: a
`group` and a `spell` each, at the point (0, 0). The right press of a Spy or a Commando issues them. The layer now
mints them from `Console::execute_at_cursor`'s two spy arms. **`INPUT_SPY_SPELLS` 11 of 11**, and
`INPUT_WHOLE_ORDERS` 965 · 1,432 · 32 → **987 · 1,432 · 10** of 2,429. `INPUT_WHOLE` holds at 42 of 50. **This
section touches `crates/sim`**: a read-only `SpyMarks` on the scene, and `ids::ty::COMMANDO`.*

### 37.1 The census

Every package is the 2017 sample's, play 0, slot 3. Every spell is at (0, 0), so §18.1's pick (which writes the
pressed point) issued none of them.

| frames | craft | group | target |
| --- | --- | --- | --- |
| 17050, 17059, 17067 | Bribe (`0x275`) | `[135, 153, 156]`, then the repeat twice | slot 2's units 48, 101, 71 |
| 17088, 17093 | Bribe | `[61, 91]`, then the repeat | slot 2's units 85, 44 |
| 18595 | Informer (`0x27f`) | the repeat of `[153]` | slot 0's building 2016 |
| 20891, 20902, 20932 | Sniper (`0x281`) | seven objects, then the repeat twice | slot 2's units 105, 56, 71 |
| 20949, 20954 | Sabotage (`0x280`) | the repeat | slot 2's unit 46, twice |

None is a dragged `build`, so none is 4304's.

### 37.2 What the dispatch issues

`Console::execute_at_cursor@007c6630` (§6; `param_1` 0 executes, 1 only sets the cursor; `param_2` 0 is the plain
right press) has two arms that call `GroupOut::issue_spell(t, ox, whom, 0, 0)`. Both come after the ctrl
attack-move and before §6's object arms. Each finds the object with `find_target(SEARCH_ALL, 3, …)`.

- **The Scout-line arm** (`:1651`, selection `COUNT_TYPE 0x45`, `param_2` 0):
  - on one's own infiltrated object (`is_infiltrated`, vslot `+0xdc`): Counterintelligence;
  - on an enemy that `is(SPY)` (the listing pushes `0x3a`): Counterintelligence;
  - otherwise, with a member `COUNT_TYPE 0x49` (COMMANDO):
    - on a building (`is_wallbuild`, `+0x1c`): Sabotage;
    - on a unit (`is_unit`, `+0x18`): Sabotage on a vehicle (`has_objmask(0x200000)`, `+0x148`), else the Sniper
      when `SpellTypeData::is_valid_target(SNIPER)` passes;
  - on an ally's object that is infiltrated, in a game with teams: Counterintelligence.
- **The Spy arm** (`:1835`, selection `COUNT_TYPE 0x3a`, `param_2` 0), on an enemy:
  - `is(SPY)`: Counterintelligence;
  - a unit: the Informer (`DOUBLE_AGENT`) on a citizen (`ObjectData::is_peasant`), else Bribe when
    `is_valid_target(BRIBE)` passes;
  - a building (`is_build`, `+0x20`): Bribe when `WorldData::get_whose` of the cell under it is the issuer, else the
    Informer.

  On an ally under locked teams it has Bribe and Counterintelligence arms of its own. They are not minted here.
- **Where the dispatch stops.** An arm that has taken the object sets `local_34`, issued or not: the Spy arm for any
  enemy unit or building; the Scout line for an enemy Spy, or with a Commando for any enemy building or unit. A
  selection that cannot attack then returns at `7c9ee9`. The Scout line's issue falls through to the Spy arm
  (`7c9458` → `7c945f`), so a selection holding both issues two spells in one turn.

The vslot names come from the PDB's `SubObjectData` and `ObjectData` field lists (`LF_ONEMETHOD vftable offset`), not
from `vtables.txt`, whose names are COMDAT-folded there.

### 37.3 What the layer does

- **The scene** (`crates/sim/src/observe.rs`, reads only): `SpyMarks` on each unit and building:
  - `spy`, `scout_line` and `commando`: `Sim::unit_is` lineage;
  - `peasant`: `is_peasant`;
  - `vehicle`: the profile's `obj_masks & VEHICLE`;
  - `bribe` and `sniper`: `Sim::spell_valid_target` for the viewer;
  - `viewer_ground` on a building: `World::owner` of its cell is the viewer.
- **`Input::spy_arms`**, asked in `Event::RightPress` after ctrl and before `on_object`, on `Hit::Enemy`: the two
  arms as §37.2 has them, each issue a `group` (the repeat for the second) and `spell(t, ox, whom, 0, 0)`. An arm
  that took the object and refused mints nothing, and the press ends. Neither arm taking the object goes on to §6.
- **The census** (§30.1): a `spell` at (0, 0) of the five crafts is shown under `INPUT_SPY_SPELLS`.

### 37.4 The counts

- **`INPUT_SPY_SPELLS` 11 of 11** (`minted_spy_spells_equal_the_recordings`). Each recorded package is minted from a
  right press on its target, its `Sent` the slot's last full group (§20). The 2017 game is not walked, so the scene
  is built from the craft:
  - the casters are Spies for Bribe and the Informer, a Scout line with a Commando for the Sniper and Sabotage;
  - the target is a unit below object 2000 and a building from 2000 on;
  - the target carries the mark its arm asks.

  **Seen red**: with the arm's point (1, 1), (0, 11).
- **`minted_spy_arms_as_the_original`**:
  - each arm's craft on its object;
  - both arms in one package, the second `group` the repeat;
  - an arm that refused mints nothing;
  - a selection neither arm counts, or a Scout line without a Commando on a unit that is not a Spy, draws §6's
    attack.
- **`INPUT_WHOLE_MISSES`**: one row left, the dragged `build`'s 10 (item 4304); empty since item 4304 (§38).

**The value diff**: before, all 22 orders were missed. No right press of the layer minted a `spell`: on another
slot's unit it drew §6's `attack`, or §10's `follow` for a selection that cannot attack. Now each package is the recording's: 17050's `group [135, 153, 156]`,
`spell(48, 2, 0x275, 0, 0)`; 18595's `group []`, `spell(2016, 0, 0x27f, 0, 0)`; 20954's `group []`,
`spell(46, 2, 0x280, 0, 0)`.

### 37.5 Confidence, and what is not established

- **Backed by the disk**: the 11 packages' bytes, and the layer's mint of each from a scene.
- **One reading**: the two arms, off the decompile and the listing (the `is` and `has_objmask` arguments, the flag,
  the fall-through). No blind second reading. The score rests on the bytes: the marks the pin gives each target are
  chosen from its craft, so the pin shows that the arm's form mints the recording, **not** that the 2017 targets
  passed the predicates.
- **Ours, not the original's**:
  - `Hit::Enemy` (another slot's object) stands in for `is_enemy`;
  - `View::target`'s look stands in for `find_target`'s;
  - a wall is not told from a building.
- **Not established**:
  - after a Commando's issue, the selection can attack (`COUNT_ATTACK`), so the dispatch reaches the attack branch at
    `7c9904`. Whether that also issues an `attack` is unread. The recordings carry the spell alone, and the layer
    stops (4303b);
  - the Counterintelligence arms on one's own or an ally's infiltrated object, and the Spy arm's allied arms: not
    minted, and no recording carries one;
  - `Sim::spell_valid_target` as the stand-in for `is_valid_target` is the crate's reading (`spells/cast.rs`), not
    rewired onto `spell_valid_target_view`'s whole walk.
- **Not played** (4303a): no take plays a file of ours carrying one of these spells. §18.3's caster problem stands:
  slot 0 of the minted game holds no Spy or Commando. Run1642 and run1643 are unused.

## 38. The placement on a drag: `build`'s press point (item 4304)

*Item 4304, 2026-11-16. The census's last ten misses were `build` orders whose `(x2, y2)` is not their `(x, y)`.
The census of the ten came first: five packages, all the 2017 sample's slot 3, each a `group` and a `build` of a
type the citizen's pages offer, the two points 7 to 67 world units apart. The issuer was read, and **the item's
hypothesis, a dragged line of buildings, is not the original's**: no line is laid. `(x2, y2)` is the press's point,
carried in the order and read by nothing. The layer now places on a left drag as the original does.
`INPUT_WHOLE_ORDERS` 987 · 1,432 · 10 → **987 · 1,442 · 0** of 2,429. `INPUT_WHOLE` holds at 42 of 50.*

### 38.1 The census (`DRAGGED_PLACEMENTS`)

`the_dragged_placements_of_the_recordings_on_disk` (`crates/client/src/input.rs`) lists every recorded package
whose `build` carries two points:

| frame | type | queue | release `(x, y)` | press `(x2, y2)` |
| ---: | --- | ---: | --- | --- |
| 6300 | 428 Stable | 1 | (8344, 12485) | (8280, 12506) |
| 7259 | 419 Mine | 2 | (9720, 7611) | (9702, 7594) |
| 7950 | 437 Temple | 2 | (14466, 20010) | (14475, 20020) |
| 10057 | 419 Mine | 2 | (16191, 17703) | (16198, 17711) |
| 12022 | 424 Lumber Mill | 1 | (13761, 8198) | (13757, 8202) |

The four with queue 1 are the shift's (§33). All are now "form".

### 38.2 What the original issues

- `Console::down@007cd8f0`, with no drag under way, writes the press's terrain point (`convert_mouse_to_terrain`)
  to both `drag_x/drag_y` and `drag_x2/drag_y2`.
- Every `Console::on_mouse_move@007cef20` rewrites `drag_x2/drag_y2` with the cursor's terrain point, unconditionally.
- On the release, `Console::on_left_up@007cde90` sends a click (`clicking` still set) to
  `Console::left_click@007c3bc0`. A drag goes to the `selecting_spot` arm, which is ahead of the box and recomputes
  `drag_x2/drag_y2` from the release. Both call
  `Options::picked_spot@00721c40(drag_x2, drag_y2, drag_x, drag_y)`: the cursor's point, then the press's.
- `picked_spot`'s build arm (`OPTION_BUILD`, `_MILITARY`, `_WONDER`) hands all four to `GroupData::validate_build`
  and then `GroupOut::issue_build`, as `x, y, x2, y2`.
- `CommandPackage::process_build@00948110` logs the four and calls `Group::action_build@00707510`. In the listing,
  `action_build`'s only reads of its `+0x10`/`+0x14` arguments are the two pushes at `7075cc`/`7075d1` into
  `validate_build@00708620`, which never reads its own (no `0x10(%ebp)`/`0x14(%ebp)` in it). The decompile's
  `param_3` in `add_feedback`'s string is the stack slot reused.

So a placement whose cursor moved between press and release, by any amount, writes two points. The press's point
changes nothing in the game.

### 38.3 What the layer does

- `Input::picked_spot` is the press arms of §23 (garrison), §18 (spell) and §33 (placement), moved out of
  `Event::Press`. It takes the release's pixel and the press's.
- `Event::Press` calls it with one pixel twice. `Event::Drag` calls it before the box, with `(x1, y1)` and
  `(x0, y0)`. An armed pick takes the drag, and the selection stands.
- The build arm writes `build(ground_at(release), ground_at(press))`. The queue and the armed state are §33's.
- The census's verdict no longer reads `(x2, y2)` (§30.1).

### 38.4 The counts

- **`DRAGGED_PLACEMENTS`**: 5 packages, 10 orders, all form. **Seen red**: with 6300's row pinned at the old miss,
  it parted at "form".
- **`minted_dragged_placements_as_the_original`**, on the lobby's ground at the pinned camera:
  - a drag from (900, 500) to (960, 530) with a Farm armed mints `group [5]` and
    `build(2694, 31406, 2313, 31407, 417, 2)`;
  - with shift held, queue 1 and the Farm still armed;
  - a click writes one point twice;
  - with no pick, the drag boxes;
  - a garrison pick with no building under the release stands.

  **Seen red**: with the two points swapped, `build(2313, 31407, 2694, 31406, …)` against the pin.
- **`INPUT_WHOLE_ORDERS`** 987 · 1,442 · 0 of 2,429. `INPUT_WHOLE_MISSES` is empty, and `QUEUED_ORDERS`' build is
  one row, form 6.
- **Knock-on**: `PANEL_ROSTER` 15 → 16 build types, and `PANEL_ROSTER_ORDERS` builds 44 → 54 (§32). The ten are of
  types no key binds, which the dragged line's miss hid. The Temple is placed only by a drag.

**The value diff**: before, a left drag with a type armed dropped the placement and boxed (`placing = None`). No
order was minted, and the census missed all ten. Now the drag mints the recording's form: the release's point, then
the press's.

### 38.5 Ours, not the original's

- ~~A click writes its press's point twice. The original writes the cursor's last point, then the press's, so a
  click that moves under the window's `DRAG_SLOP` writes two points there and one here.~~ Since item 4318 a release
  that moved writes both here too (§30.3). See CLIENT_FIDELITY §3 for the default movement thresholds.

### 38.6 Confidence, and what is not established

- **Backed by the disk**: the census, and the five packages' verdicts.
- **One reading**: §38.2's chain, off the decompile and the listing. No blind second reading. No score rests on it
  beyond "form", which the census gives every recorded `build` without minting its points (§30.3).
- **Not established**: whether each of the five was a drag or a click that moved. The offsets of 7 to 67 world units
  suit either. Both arms write the same form, and the layer mints it only on a drag.
- **Not played**: no playback was owed. `build` is a kind the original has played from a minted file (run1561). Per
  the listing, the press's point reaches only `process_build`'s log line. Run1642 and run1643 are unused.

## 39. A citizen's build in a live window: the arm and the ghost (item 4695)

Ramon played the gated tip on 2026-11-25 (DECISIONS 158 §11) and could not place a Farm or a Barracks, by the panel
or by F or B. He saw no ghost while placing and no site after. His recording, `spin-1125.rcx`, holds four build
orders.

### 39.1 The recording, walked

`placing::the_recording_s_builds_walked` plays the recording on the harness lobby (seed 12345, Nubians against the
British, his header's) through the turn pump. Every group in it is object 0 until frame 7193: `[0]` on 294, then 40
empty groups repeating it. **Object 0 is the Scout** (TypeIndex 69). The citizens are objects 1 to 5. His right
presses moved the Scout, which he took for his citizens.

Each build, read on its own frame with the selection the Scout (`SPIN_1125_WALKED`):

| frame | type | our walk |
|---|---|---|
| 1637 | Farm (417) | placed: site 2007 at (5376, 31488), building record 3, never started |
| 2180 | Barracks (427) | `type_avail` 0, the site under a building |
| 2714 | Farm | outside the city's radius |
| 6790 | Barracks | `type_avail` 0, the site on forest |

**The sim is faithful here.** `Group::action_build@00707510` places a site for any group with a live member:
`GroupData::num_valid@0070d7e0` counts members whose object is valid, and `validate_build@00708620` asks the type
and the ground, not the members. So the Scout's first Farm stands and nobody builds it. At 7460 it is the only
unfinished building of slot 0. The Barracks waits on its `PREQ0`, Art of War, researched at the Library (the
Barracks script's `ART_OF_WAR`, 572). He queued that on 7304, after his last Barracks.

**The client was not.** The original offers a build only on a citizen's panel (`UnitOut::make_options@00615fc0`'s
build pages, §32.6), greyed where `type_avail(t, 1)` is under 4. Our `BUILD_KEYS`, the HUD's menu buttons and
`Event::Place` armed for any unit selection, and armed a greyed type. Nothing drew the armed placement.

### 39.2 What the layer does now

- **The arm** (`Input::may_place`): with the walk, a `BUILD_KEYS` key or a `Place` arms `ty` only when the selection
  holds one of the slot's own live citizens (`Input::citizen`, the panel's own test since item 4337), and `ty` is on
  `Roster::build_pages` with `disable` 0. Without the walk, as in the scripts' hand-built views, every unit selection
  arms, as before. A roster read from no install has no pages, and the citizen alone is asked.
- **The ghost** (`Input::ghost`, `hud::paint_ghost`): while a build is armed, the window draws the armed type's
  footprint (`x_size` × `y_size` tiles) at the ground point under the cursor (`Input::hover`, the last
  `CursorMoved`). The point is moved as `action_build` moves its site (`snap_center_placed`). The outline is in the
  owner's unit colour where `blocked_site` clears the site, and red where it does not.

**The row** (`placing::a_citizen_builds_in_one_live_session`, `PLACED_LIVE`) runs one session on the harness lobby:

1. The Scout selected: F and the Farm's button arm nothing.
2. Citizen 0/1 selected by its press: B (the greyed Barracks) arms nothing, and F arms the Farm.
3. The ghost stands clear under the cursor at the site's pixel.
4. The press mints the `group` and the `build`, and the walk takes them through `FreeRunner::issue`.
5. The site stands at the ghost's point one frame later, and the citizen starts it on the 51st.

Seen red with the gate removed (`a Scout arms no build`, `Some(417)`).

**The value diff**: before, the Scout selected, F set `placing` to `Some(417)` and the press minted
`[Group [0], Build 417]`, his recording's 1637 package. Now F leaves `placing` at `None` and the press selects.
Before, no ghost was drawn. Now, at (4224, 30144) on the row's walk, `Ghost { ty: 417, clear: true }`.

### 39.3 Ours, not the original's

- The ghost is the footprint's outline. The original draws the type's model, translucent, at the point. Its colour
  for a refused site is not read.
- The menu's F and B buttons stand for any unit selection. A press on one for a selection with no citizen is refused
  by the arm, not hidden.

### 39.4 Confidence, and what is not established

- **Backed by a walk**: §39.1's four verdicts and the Scout. Both are read off our sim on the recording's frames, and
  they rest on the harness lobby being his start. His header's seed and nations are that lobby's.
- **One reading**: `action_build` asking nothing of its members. No score rests on it. Our sim has carried it since
  item 4059.
- **Not established**: whether he pressed the Scout or the pick took it where he pressed a citizen. The file holds
  orders, not events. At the start the Scout stands at (3480, 31896), about 800 world units from the nearest citizen (0/3 at (2712, 32136)).
- **Not established**: whether the 1637 Farm site was drawn on his screen. `WallOut::draw` draws an unfinished Farm's
  piece (`PlacedBuilding::drawn`), and where his camera stood is not recorded.
- **Not played**: no capture. The arm and the ghost mint nothing the original has not played (`build`, run1561).

## 40. The play clock, and Escape (item 4696)

Ramon's play read as fast-forwarded, and his game ended on Escape (DECISIONS 158 §11). The window stepped the sim
once a presented frame: 60 a second on a 60 Hz display. Escape quit the window.

### 40.1 The original's rate

**What paces a solo game.** `TurnControl::check_new_frame_solo@00956320` answers whether the frame loop steps.
With no pause bit and no fast-forward, it reads `timeGetTime` (plus the `time_sync` offset) in milliseconds and
compares it with `frame_counter × target_frame_time + frame_base_time`:

- short of it (while rendering): 0, no frame;
- more than `target_frame_time + 2000` past it: rebase, so `frame_counter` is 1 and `frame_base_time` is the time.
  A stall is not made up;
- otherwise: `frame_counter` steps, and the frame is due.

`target_frame_time` is `TurnControl::timings[speed]` (`TurnControl::init@00957e20`).
`speed` is the lobby's `GAME_SPEED`, an index into `rules.xml`'s `gamespeeds`: Very Slow, Slow, Normal, Fast,
Hyper Fast. **`timings` is `int[5]` at VA `0xafc4a4`** (`S_GDATA32 TurnControl::timings`, `0002:226468`), and it
holds **200, 125, 67, 50 and 1 ms**. Normal is index 2, `PlayerProfile::default_profile`'s `gs_game_speed`, and the
harness lobby's `GAME_SPEED`. So **Normal steps a frame every 67 ms, 14.93 a second.**

**The photographs agree.** The bar's clock is `Game::tick`, `frame / 15` (item 4203, `docs/HUD.md` §6). The
photographs read `00:03:38` on 3279 (run1559b, run1564) and `00:03:41` on 3327 (run1570); 3279 / 218 and
3327 / 221 are each 15.0 frames to the bar's second. At 67 ms, fifteen frames last 1,005 ms, so the bar's second is
the wall's within 0.5 %. The queue's "15.1 a second" divided the packet's frame (3294) by the photograph's
seconds. The photograph's frame is 3279.

### 40.2 What the window does now

- **The clock** (`pace::PlayClock`, new module): `check_new_frame_solo`'s three fields and its two rules, the
  milliseconds passed in. Before each present the window steps the frames `steps(now)` answers due, `now` being
  milliseconds since the window opened. The speed is `pace::speed_of` the choices the world was opened from, and
  Normal when it was opened from none. A resume (Space, the pause lifted, the page closed) rebases the clock.
- **Escape** (`Input::event`'s `Escape`): `Console::on_key_down@007cc210` looks Escape up as
  `KEYMAP_OPTION_CANCEL` (107). With the selection empty, and the fresh profile's `esc_key_goes_to_menu` set, it
  becomes `KEYMAP_OPTION_MENU` (86). Both reach `Options::exec` through `KeyMap::keymap_options` (VA `0xae7770`,
  `short[2]`): 107 is option 67, `OPTION_CANCEL`, and 86 is option 89. `Options::exec@007188c0` clears
  `selecting_spot` and `drop_type` before any option, so a placement, a craft, the garrison and a pick all go.
  Then `OPTION_CANCEL` (case 0x43) works by panel mode:
  - in `BUILD_OPTIONS`, or in `STANDARD_OPTIONS` with an arm standing: `set_mode(STANDARD_OPTIONS)`. The page
    closes and the selection stays;
  - in `STANDARD_OPTIONS` with no arm: `SelectGroup::clear`, so the selection goes.

  No order is minted. An open entry line still closes first (item 4250).
- **The menu** (`Input::menu`): Escape with nothing selected opens it, and so does F10, the original's own
  key for `KEYMAP_OPTION_MENU` (86, option 89, `MainMenu::go`). The HUD draws a notice (`hud::MENU_TEXT`).
  Escape closes it.
- **Q, and Start on the page, are the original's** (item 5298, `docs/PLAY.md` P6; Ramon's word, DECISIONS 189
  §7: the keys follow the original's bindings and this section follows them). The original's default key map
  (`KeyMap::default_keys`, read at test time by `play::keys`) binds plain Q to no quit: only to entries scoped
  to a selection (`OPTION_INFINITE` on a building, item 4868; a Library's age, a Citizen's call to arms).
  **Q quits nothing here**, in play, in the menu, paused or over. The quit is **ctrl Q**,
  `KEYMAP_OPTION_QUIT` (106, option 88): `Options::exec@007188c0` opens `Popup` 4, a question, and its
  answer `issue_quit` leaves the game. Ours asks (`hud::QUIT_TEXT`, `Input::quitting`), Enter leaves the
  game for the page as RETURN TO LOBBY does (the recording saved), and Escape stays. **Start runs the
  game**: the page's Start sets the window playing whatever `--play` says, as a game the original starts
  runs from its first frame with no order to unpause it. P is `KEYMAP_OPTION_PAUSE2` (90), the Pause key's
  `issue_toggle_pause`; PageDown and PageUp are `_ZOOM_IN` and `_ZOOM_OUT` (141, 142).
- **`=` and `-`, and the keypad's `+` and `-`, are the speed** (item 5299; `_FASTER`, `_FASTER2`, `_SLOWER`,
  `_SLOWER2`, 93, 94, 91, 92). `TurnControl::issue_speed_up@00956bf0` and `_down@00956b90`, outside a playback,
  add a one-byte `speed_up` (0x35) or `speed_down` (0x36) to the local package whatever the speed (`Input::event`'s
  `SpeedUp`, `SpeedDown`). `CommandPackage::process_speed_up@009461a0` raises the speed only below Fast (3,
  `pace::FASTEST_LIVE`), `process_speed_down@00946290` lowers it only above Very Slow, and
  `TurnControl::set_new_target_time@009563d0` moves the base past the frames counted (`PlayClock::set_speed`).
  The window applies the clamp when it issues the order. The zoom keeps PageDown, PageUp and the wheel.
- **Home is `_ALL_CURRENT`** (220, option 120): `Options::do_all_current@00721190` selects every one of the
  leader's own, active and on the map (`UnitData::is_on_map`), of a type the selection holds, in index order
  (`playfeel::all_current`, cut at the group's cap). The camera stays. Held by
  `driven::the_speed_keys_and_home_do_what_the_original_s_do`, whose saved file carries the four speed orders.

**The row** (`pace::tests::a_minute_at_normal_steps_the_original_s_frames`, `PLAY_CLOCK` (895, 60000)): a 60 Hz
window presenting at whole milliseconds for 60 s steps 895 frames at Normal (`60000 / 67`). A 144 Hz window steps
the same 895, and no present steps two. **The value diff**: before, every present stepped one, 3,600 over the span,
4.02 times Normal. Seen red with `steps` answering 1 (`left: 3600, right: 895`).
`the_timings_are_the_executable_s` reads `TIMINGS` and the two keymap entries off `riseofnations.exe` (red with
Normal at 66). `input::tests::input_escape_cancels` covers the five arms, the page, the selection, the menu and the
line (red with the arm's Escape clearing the selection).

### 40.3 Ours, not the original's

- At most `STEPS_PER_PRESENT` (4) frames before one present. The original's loop steps one frame a pass. The cap
  binds only at Hyper Fast or behind a slow step, and past 2 s the clock rebases as the original's does.
- The rebase on a resume. The original's pause path (`toggle_pause@00957ab0`) is not read.
- The menu is a notice. The original opens its menu window (option 89, not read), and whether that pauses a solo
  game is not read. Ctrl Q's question is a notice, where the original's is `Popup` 4 on a string of its own,
  and its answer opens our page, where the original's leaves for its own screens (not read).
- The clickable menu's buttons (Neon's, 2026-12-16) take the release of the press that hit them. A button let go
  under the menu ends what its press began: no box, no right drag, no middle pan. RETURN TO LOBBY ends the game:
  a live recording is settled and saved then, `--record` is spent and the page says so, and Start opens a new
  world even on the same choices, with the person's input forgotten (selection, groups, pause, arms). A key let
  go under the console, the chat line or the page still stops its arrow's pan. The double click keys on the unit
  the press picked (`Input::picked`), never a selection a press on the panel left standing, and a press that
  picks nothing ends the pair (item 5292; `docs/PLAY.md` P2 to P5 and P10, the tests in `driven`).
- A gather point on a unit (action 3, `(o, who)` in its point) is drawn to that unit, and its order's ping
  stands on it. A point naming an object the scene does not hold breaks the rally line there, and an "inside"
  point (`(−1, −1)`, any other action) is drawn at its building (`playfeel::gather_point_at`). The selection's
  rings and the rally lines read the scene as drawn (`World::as_drawn`): each figure at the blended point
  `draw_list` draws it at, and a unit's own point moved with its first figure. The ghost, the tooltip and every
  pick still read the frame's own scene (item 5296; `docs/PLAY.md` P8 and P9, the tests in `driven`).
- `--headless` still steps once a drawn frame. It is a measurement of the frame, not a game.
- ~~Home on an empty selection takes the camera to the capital~~: since item 5309 it selects nothing, as the
  original's `_ALL_CURRENT`; the way to the city is `_CYCLE_VILLAGE` on C (§43, `docs/PLAY.md` P19).
  `speed_set`'s red message and `S_GAME_SPEED_CHANGE` are not drawn or played; the window prints `SPEED n`
  (item 5299).

### 40.4 Confidence, and what is not established

- **Backed by the executable's bytes**: `timings` and the two keymap entries, read by a test. **Backed by the
  photographs**: fifteen frames to the bar's second (item 4203's pins).
- **One reading**: `check_new_frame_solo`'s rules, and `OPTION_CANCEL`'s arm. No score rests on either beyond the
  row, which pins our clock to its own rule.
- **Not established**: the `render_phase == 0` arm, in which `check_new_frame_solo` answers 1 without the time test.
  How the frame loop calls it between renders is not read.
- ~~**Not established**: the speed keys (`issue_speed_up`, `issue_speed_down`). Ours has none, and `+` and `-`
  zoom.~~ Answered by item 5299, §40.2.
- **Not established**: whether `do_all_current`'s pass over the three object lists matches a building to a unit
  type of the same index; ours matches each kind to its own. The keypad's `3` and `9` (`_ZOOM_IN2`, `_ZOOM_OUT2`)
  are not bound: the key arms see a keypad digit as a digit, as the original's do (§113.6).
- **Not established**: whether the original's `draw_unit_circles` and its picks read a guy's point blended by
  `graphic_percent` or the frame's own. Ours draws the rings at the blended point and picks at the frame's own,
  which can miss a moving figure by up to a tick's travel (item 5296, parked 5296a).
- **Not played**: no capture. Escape mints nothing, and the clock changes when frames are stepped, not what they
  hold.

## 41. The original's train keys, and the building cycles (item 5307)

Item 5299 parked the building cycles (5299b): the original binds C, S and nine more keys to `_CYCLE_*`, and C, A
and S were our train keys. This section answers which wins in which selection, and moves the train keys to the
original's.

### 41.1 Which entry a key reaches

`Console::on_key_down@007cc210` calls `KeyMap::lookup@007d4780` with the panel's mode (`Options::mode`) whatever the
selection holds, an empty one included, and `exec_keymap` runs what it answers. `lookup` walks the 461 entries in
enum order and returns the first whose `active_mode` is the mode, whose key (with a `dependent`'s key or'd in) is the
key pressed, and whose `type_selected` the selection passes: −1 any selection; −3 units (−3 with option 34,
`ATTACK_GROUND`, also asks the group's leader `can_attack_ground`); −4 buildings; −5 and −6 units by domain; a
`TypeIndex` a selection member holds (`GroupData::count(COUNT_TYPE, …)` of the tribe's graft). In a mode other than
0 that finds nothing, it walks the mode-0 entries again.

The tables (`default_keys`, `default_types`, `default_modes` and `keymap_options`, read off the executable by a
scratch probe; nothing of its output is in the repo), on the keys in question:

| key | mode 0, in enum order | mode 1 (the build page) |
|---|---|---|
| C | 222 `_CYCLE_VILLAGE` (−1, option 101, 414) | 208 `_BUILD_VILLAGE` |
| L, N, K, S, O, D, I, X, U, `[` | 225, 228, 231, 234, 237, 240, 243, 246, 249, 445: the cycles of the Library, Market, Barracks, Stable, Siege Factory, Dock, Airbase, Silo, University, Senate (−1, option 101) | 211, 204, 205, 206, 207, 215, 214, 216, 199, 217: their `_BUILD_*` |
| V | 273 `_VILLAGE_PEASANT` (414, option 47, the Citizen 50) | — |
| G | 283 `_ARMORY_LIGHT` (427, option 47, 82) | — |
| W | 184 `_LIBRARY_MILITARY` (435, option 48, 572); 278 `_VILLAGE_GATHER_WOOD` (414) | — |
| A | 155 `_ATTACK_TO` (−6), 160 `_AIRSTRIKE` (−5), 280 `_VILLAGE_GATHER_ALL` (414), then typed upgrades and trains; none of the Library's | 194 `_BUILD_AIRDEFENSE` |
| F | 156 `_FORWARD` (−3), 277 `_VILLAGE_GATHER_FARM` (414), … | 195 `_BUILD_FARM` |
| B | 159 `_ATTACK_GROUND` (−3), …, 387 `_BUILD` (the Citizen, 50) | 218 `_NEXT` |

**So in the panel's standard mode every cycle key wins in every selection**, an empty one too: no mode-0 entry
comes before the cycle on any of the eleven keys, and the only earlier entry on each is the build page's. Each cycle
has a ctrl twin (`_NOZOOM`, option 116) and a shift twin (`_ALL`, option 109), keyed `0x20000` and `0x10000` with
the plain entry as `dependent`. **Our C and S, which trained at any building, were the original's cycles.** The
original trains a city's Citizen on V, the Barracks' light infantry on G and the Library's The Art of War on W, each
only on a selection holding its type. Our A, on a Library, was nothing of the original's: no Library entry is on A.
**Our F and B on units are still ours**: the original's F on units is `_FORWARD`, and its B is the attack on the
ground for a leader that can, else the Citizen's build page, on which F is the Farm and K the Barracks.

### 41.2 What the cycle does (read; not built)

`Options::exec@007188c0` reads ctrl, shift and alt with `GetKeyState` and calls
`Options::do_cycle_buildtype@0071f440(type, 0, !ctrl, shift)` for option 101, `(type, 0, 0, 1)` for 109 and
`(type, 0, 0, 0)` for 116. With shift up the press level is `get_cycle_level@00721120`'s: 1, or one more than the
last when the last cycle press was under 400 ms ago (`timeGetTime`) on the same option and object. Level 1 selects
the next building of the type and leaves the camera; level 2 selects the next and puts the camera on it
(`Camera::set_loc`); level 3 and on, and the shift, select every one. The walk starts after the selection's leader
when it is the console's own and an active build, else after index 2000, so with nothing selected the first
building looked at is 2001 and 2000 is the last. It takes an object active (`+0x8 & 1`), passing two virtual
checks (`+0x20`, `+0x4c`, not named here) and of the type; a Library, Market or Temple must also stand in a city of
the console's own. The press plays `S_CONTROL_GROUP_ACTIVATED`, and pings the building when the camera is zoomed in.
Built for every type but the University's in item 5309 (§43); the University's in item 5313 (§45).

### 41.3 What the window does now

- **V, W and G train, typed** (`input::TRAIN_KEYS`, `TRAIN_KEY_TYPES`, `holds_type`): the Citizen at a city (any
  `village` building), The Art of War at a Library, the Slingers at a Barracks, each a `queue_up` of the same bytes
  the scripts carry. On a building not of its type the key mints nothing. W on a city stays the gather of wood. The
  scripts' presses moved with the keys. The menu's buttons show the same rows under the new keys.
- **C, A and S train nothing**: A is nothing of ours; ~~C and S wait for their cycles~~ C and S are their cycles
  since item 5309 (§43), and Home on an empty selection selects nothing from the same landing (DECISIONS 191 §4).
- Held by `input::tests::the_original_s_train_keys_are_typed` and `play::keys::the_original_s_keys_are_answered_k_of_m`
  (24 of 416, `TRAIN_ENTRIES` 273, 184 and 283).

### 41.4 Confidence, and what is not established

- **Backed by the executable's bytes**: the three entries' keys and types, read by the test.
- **One reading**: `lookup`'s walk and its type arms, `do_cycle_buildtype`'s levels and walk. No score rests on them
  beyond P21's count.
- **Not established**: ~~whether a later age's light infantry is queued as 82 or as its upgrade (option 47's param is
  82; the exec path is not read)~~ (its upgrade, through `get_key_type`: §58.3). Whether a graft (`get_graft`) makes another nation's Barracks or Library answer
  its key; ours matches the index, and the city by `village`. What vslots `+0x20` and `+0x4c` of the cycle's walk
  check.
- **Not played**: no capture presses V, W, G or a cycle key.

## 42. The pointer's cursor (item 5308)

`docs/PLAY.md` P22. **The original chooses its cursor with the right press's own dispatch.** `Console::on_mouse_move
@007cef20` calls `Console::execute_at_cursor@007c6630` with `param_1` 1 when no pick is pending, the left button is
not dragging, and the profile's `prefs & 0x400` is clear or alt is held; otherwise it shows −1. In that preview each
arm sets a cursor where a press would issue, through `Cursors::set@007d06e0`, which shows `max(n, 0)`.

**The table** is the one file `Cursors::init@007d0270` reads, every element in file order, so a cursor's number is
its position. The file, element and attribute names are `internal_strings.xml` slots 2602, 2603, 201, 743 and
359, 360, 2604 to 2609, and a negative first or second number is rewritten `1 − (size + 1)·n`. `Cursor::init
@00526a30` makes the pointer from the element's image (`Texture::init`); the `.cur` files beside the executable are
not what it shows. `rondata::cursors` reads it by those slots.

**The arms answered** (`client::cursor::chosen`):

- the ground, and one's own unit: no arm sets a cursor in the preview (the guard and follow arms issue only at
  `param_1` 0), so the dispatch reaches `LAB_007cb347`, −1;
- ctrl: the attack-move's arm returns at once in the preview, −1;
- an enemy, under a selection with `COUNT_ATTACK`: `0xe` (`LAB_007c71b0`) when a member's `ObjectData::is_in_range`
  answers yes, else `0x1b` (`LAB_007c9dae`); an ally skips the arm, −1;
- a selection that cannot attack, or none: −1.

**The count, `INPUT_CURSOR` (7, 7)** (`the_pointer_s_cursor_is_the_original_s_k_of_m`): seven cases of selection and
pointer, each cursor ours shows equal to the arm's. The expected number is read off the executable: the `push imm8`
before each `call Cursors::set` at the three labels, checked to call `0x7d06e0`. Each image is the table's, on
disk. Seen red: the enemy arm answering −1 gives (5, 7); every other answering `0xe` gives (3, 7).

**Ours, not the original's**: ~~`is_in_range` is not read (a member that attacks counts as in reach)~~ (read off the
walk in §48; a scene built by hand still counts it in reach); another slot is
an enemy as the press's `Hit::Enemy` takes it, with no `is_enemy` test; the look is `View::target`'s.

**Not established**: ~~the gatherers' resource arms~~ (answered in §44: the type is the Woodcutter, not a Lumber
Mill), a building selection's gather arm, one's own gather buildings, and the spy, craft, transport and air arms. Each shows −1 here. No capture:
the counts read the executable's bytes, not a played pointer.

## 43. The building cycles, and Home on nothing (item 5309)

Parked 5307a: the building cycles waited on the window. This section builds ten of the eleven, their ctrl and
shift twins, and moves P19's way to the city from Home to C (DECISIONS 191 §4).

### 43.1 The entries

`KeyMap::keymap_options` (a `short[2]` per entry: the option and its param) and `default_dependent` (a byte flag)
read off the executable beside the three tables §41.1 names. `KeyMap::close@007d5de0` sets a flagged entry's
`dependent` to the last entry before it that is not flagged, and `lookup` matches the two keys or'd, so a twin's
key is `0x20000` or `0x10000` on the plain entry's.

| key | plain (101) | ctrl twin | shift twin (109) | type |
|---|---|---|---|---|
| C | 222 | 223 (116) | 224 | 414, the city |
| L | 225 | 226 (116) | 227 | 435, the Library |
| N | 228 | 229 (116) | 230 | 436, the Market |
| K | 231 | 232 (116) | 233 | 427, the Barracks |
| S | 234 | 235 (116) | 236 | 428, the Stable |
| O | 237 | 238 (116) | 239 | 430, the Siege Factory |
| D | 240 | 241 (116) | 242 | 432, the Dock |
| I | 243 | 244 (116) | 245 | 447, the Airbase |
| X | 246 | 247 (116) | 248 | 520, the Silo |
| `[` | 445 | 446 (101) | none (447 is unbound, 101 on 437) | 438, the Senate |
| U | 249 | 250 (116) | 251 | 420, the University: ~~not built~~ built in item 5313 (§45) |

All are for any selection (`default_types` −1). `Options::exec@007188c0` calls `do_cycle_buildtype(type, 0, !ctrl,
shift)` for 101, `(type, 0, 0, 1)` for 109 and `(type, 0, 0, 0)` for 116, ctrl and shift read with `GetKeyState`.
The third argument is read only when the fourth is set, and then only on the branch that never moves the camera,
so the ctrl twin does what the plain press does; it differs only in its option, which `get_cycle_level` compares.

### 43.2 The walk, read

`do_cycle_buildtype@0071f440` (§41.2), for a type other than the University's (`0x1a4` goes to
`do_cycle_university@0071ede0`):

- **The start**: the selection's leader (its first member for buildings, `find_leader` for units) when the group
  is the console's own and the leader is `ObjectData::is_active_build@0046fb40`: active (`+0x8 & 1`), vslot `+0x20`
  (on a building `Buffer::is_pending_load`, folded; on a unit `Window::get_button`, folded: a unit is never an
  active build) and vslot `+0x4c`, on a building `WallData::is_active`, finished. Else index 2000.
- **The order**: indices `(start − 3999 + k) mod (n − 2000) + 2000` for `k` from 2000 to `n − 1`: the one after
  the start first, wrapping, the start itself last. With no start the first is 2001 and 2000 is last.
- **A member**: `is_active_build` again, then the type (vslot `+0xb8` of the type data, or a `Build`'s own at
  `+0x60`), then a Library, Market or Temple (`0x1b3` to `0x1b5`) in a city (`+0x72 ≥ 0`) only if ~~that city is the
  console's own (`+0x5f`)~~ that city's `race` (`+0x5f`) is the console's: a captured city not yet assimilated is
  skipped (item 5320, §47).
- **Level 1** (`param_4` 0, `get_cycle_level` 1): clear, add the first member, no camera. **Level 2**: the same,
  and `Camera::set_loc` to the group's place. **Level 3 and on, or the shift twin**: clear, then add every member
  in the walk's order. A level 1 or 2 that finds no member leaves the selection as it was; the shift's clear stands.

### 43.3 What the window does now

- **C, L, N, K, S, O, D, I, X and `[`**, in any selection, with ctrl or alone, step the level
  (`playfeel::CycleClock`: under 400 ms after the last press of the same option and type, one more; else 1) and run
  `playfeel::cycle_buildtype`: the player's own finished, living buildings of the type (`input::is_of_type`, the
  city any `village` building) by index from 2000, after the selection's first member when it is one of them, and
  the camera on the one taken at level 2. With shift, every one (`Every`), cut at the group's cap. The press drops
  the placement in hand and marks the selection a building's. The keys reach the window before the input layer, so
  in no selection does C, S or any cycle key reach `Event::Key`; none of the layer's keys is one of them.
- **Home on an empty selection selects nothing**, as the original's (DECISIONS 191 §4). `playfeel::capital_pos` is
  gone. **P19's second half is C**: `playfeel::tests::a_busy_citizen_is_skipped_and_c_finds_the_city` presses C
  twice and asserts the city selected, then the camera on it. ~~Its name still says Home: the row's cell is the
  driver's to rename.~~ Renamed, with its cell, in item 5313 (§45).
- **P21: 53 of 416** (`the_original_s_keys_are_answered_k_of_m`, `play::keys::CYCLE_ENTRIES`): the 29 entries
  above, each checked against the executable for its resolved key, its selection kind (−1) and its option and
  type (`keymap_options`). The lister now resolves dependents (`resolve_dependents`); no entry counted before is a
  dependent, and no dependent is unbound, so `M` stays 416.
- Held by `playfeel::tests::the_building_cycles_walk_as_the_original_s` (the start, the wrap, 2001 first, the
  unfinished, dead and foreign skipped, `Every`, the levels).

### 43.4 Ours, not the original's

- No sound (`S_CONTROL_GROUP_ACTIVATED`, `S_SELECT`) and no ping: `audio.rs` is not this lane's.
- Ctrl and shift together is nothing here; in the original no entry is keyed `0x30000` on these keys, and what
  `lookup` then answers is not read.
- The level's clock is the window's own milliseconds (`epoch`), not `timeGetTime`; the 400 ms is the original's.
- The camera goes to the building's own point. The original's is `GroupData::get_loc` of a group of one, not read
  further.

### 43.5 Confidence, and what is not established

- **Backed by the executable's bytes**: the 29 entries' keys, kinds, options and types, read by the test.
- **One reading**: the walk, the levels and the twins' arguments (`exec`, `do_cycle_buildtype`, `get_cycle_level`).
  No score but P21's count and P19's half rests on them.
- **Not established**: the type check's vslot (`+0xb8`) against a graft or a city's size: ours takes the type's
  index, and the city by `village`, as `holds_type` does. ~~The Library, Market and Temple's own-city check: not
  built, since our scene does not carry a building's city; a building of one's own in another's city is the case
  it would answer.~~ Built in item 5320 (§47), and it is the city's race, not its owner. ~~The University's cycle, which orders by scholars (`do_cycle_university`, 5309a).~~ Built in
  item 5313 (§45). Whether the
  group's cap cuts `Every` where ours does.
- **Not played**: no capture presses a cycle key.

## 44. The gatherers' resource cursors (item 5310)

`docs/PLAY.md` P22, its resource. **Read from the listing** (`execute_at_cursor@007c6630`, `0x7c81af` to `0x7c85a0`),
the decompile's cross-checks named. A selection with `GroupData::count(COUNT_CAN_GATHER)` nonzero (a member
`is_peasant`, TypeIndex `0x32`/`0x33`, or one that can cast `CIVILIANSPELL`), `param_2` 0, and no object under the
pointer (`find_target` of an enemy, then of the allied: either found leaves this arm) reaches the terrain test at the
ground point: the tile's forest (`is_tree_at@0046f930`, `mask & 0x30 == 0x30`), else its mountain
(`is_mountain_at@0046f900`, `mask & 3 == 2`), else the cell's oil (`is_oil_at@00472af0`, `flags & 0x800`) with
`LeaderData::type_avail(OIL, 1)`; none of them, or `was_seen@006b53f0` of the viewer false on the half-cell grid, and
the dispatch goes on (−1 here). In the preview, then:

- **a tree**: `ObjectsData::find_building@0065d260(x, y, 1, who, 0x600, 0, FILTER_TYPE, 0x1a2)`, the nearest of
  one's own (`valid_search` case 1) live, `is_active` buildings that `is(WOODCUTTER)` (`valid_filter`'s first arm is
  vslot `+0xb8`) with `vector_dist ≤ 0x600`; found with `num_gatherers(0, 0) < gather_max` (`BuildData +0x80`, a
  signed char): `0x13` (`0x7c7d81`), else `0x2d` (`0x7c83b1`);
- **oil** (tested before the mountain here, after it in the qualification): `find_building_at@0065ab40` of an
  `OILWELL` (`0x1a5`) on the point's tile, else `find_building(x, y, 1, who, 1, 0x1a6, FILTER_ALL)`, any of one's own
  buildings within 1 (the `0x1a6` lands in the flags argument, where only `0x200` is read); found with room: `0x16`
  (`0x7c7edc`), else `0x2f` (`0x7c84ff`);
- **a mountain**: as the tree with `MINE` (`0x1a3`): `0x15` (`0x7c7e1a`), else `0x2e` (`0x7c85a0`).

The room arms' sites are shared with the one's-own-building arm (`0x7c7d07`), which jumps to them.

**The count, `INPUT_CURSOR_RESOURCE` (10, 10)** (`client::cursor`, `the_gatherers_resource_cursors_are_the_original_s_
k_of_m`): a citizen over a tree with no camp, a camp near with room, near and full, far with room, and a Mine near;
over a mountain with a Mine near with room, near and full, and none; over the plain ground; a soldier over a tree.
Each expected number is the site's `push imm8`, read off the executable at test time and checked to call
`Cursors::set@007d06e0`. Seen red: the range gate widened to `0x6000` gives (9, 10); the room test always yes gives
(8, 10).

**Ours, not the original's**: the building's own TypeIndex (`0x19e + ty`) stands for `is`'s lineage; the nearest
camp's tie goes to the lower object, where `find_building`'s `<=` keeps the last found; `num_gatherers` is the
scene's gather chain (§6's `room`); the oil well on the point's tile stands for `find_building_at`'s footprint walk,
and its any-building-within-1 fallback is not read; `type_avail(OIL)` is the walk's `holdings.available` (~~false in
a scene built by hand, so the oil arm is not counted~~: `LeaderScene::available` since §48); `CIVILIANSPELL` is not read.

**Not established**: ~~the oil arm's count; the enemy arm's reach (`0xe` against `0x1b`)~~ (both answered in §48:
`INPUT_CURSOR_RESOURCE` 14 of 14, `INPUT_CURSOR_REACH` 8 of 8). No capture.


## 45. The University's cycle (item 5313)

Parked 5309a: U, `KEYMAP_OPTION_CYCLE_UNIVERSITY` (249, with its ctrl twin 250 and shift twin 251), was not built
because its walk is not `do_cycle_buildtype`'s. `do_cycle_buildtype@0071f440` plays its sound and, for type
`0x1a4`, calls `Options::do_cycle_university@0071ede0(param_2, param_3, param_4)` before anything else: the zoom
flag (0 from every cycle entry), `!ctrl`, and shift. Read to the end, from the decompile and, for the sort, the
listing.

### 45.1 The walk, read

- **The level**: with shift up, `get_cycle_level`; level 2 looks, level 3 and on is shift's path. The levels and the
  twins are §43.1's.
- **The leader** (`local_20`): the selection's first member (buildings) or `find_leader` (units), kept only when the
  group is the console's own and the leader is `is_active_build`, as in §43.2. Else none.
- **The members**: every index from 2000 of the console's own objects, active (`+0x8 & 1`), vslots `+0x20` and
  `+0x4c` (§43.2), `is(0x1a4)` (vslot `+0xb8`), in a city (`BuildData +0x72 ≥ 0`), and with vslot `+0x180` no.
  That slot is `WallData::is_neutralized@0063ed30`, which returns 0, so it never refuses one. **There is no own-city
  check here**: a University in another player's city is walked.
- **Shift, or level 3 and on**: the selection is cleared before the walk and each member is added to it in index
  order (vslot `+0x18` of the select group). No sort, no camera.
- **Level 1 and 2**: the members go to a local group. **None clears the selection and returns**, where
  `do_cycle_buildtype` leaves it. Otherwise the list is sorted by an exchange sort (`0x71f100` to `0x71f1d0`): each
  slot `i` against every later `j`, the two exchanged when `weight(i) > weight(j)` (`jle` at `0x71f1a0` skips the
  exchange). The fewest come first, and ties do not keep index order: weights 1, 1, 0 come out as the third, the
  second, the first. **The weight** is `BuildData::count_queue(2, 0)` (vslot `+0x190`, the pushes at `0x71f144`
  and `0x71f159`) plus `BuildData::num_gatherers@00630450(0, 0)` (`0x71f16c`, `0x71f186`). Mode 2 is
  `QUEUE_COUNT_UNITS`, the arm at `0x62df38`: a queued entry whose type is a unit (`0x32 ≤ t < 0x19e`) and whose bit
  is set in the owner's `+0x6c18` (`Leader` is `LeaderData` behind an 8-byte head, so this is `tech`, `+0x6c0c`, past
  its count). `num_gatherers` on a University counts the Scholars (`0x34`) inside (`COUNT_TYPE`, decoys too) and the
  gather chain's members gathering there.
- **The pick**: when there is a leader, of the console's own and active, its place `p` in the sorted list; the pick
  is `p + 1`, or 0 past the end or when it is not in the list. The selection is cleared and the pick added; level 2
  puts the camera on the group's place (`Camera::set_loc`, or `zoom_to` for a nonzero zoom flag, which no entry
  passes). Then `S_SELECT`, and a ping when zoomed in.

### 45.2 What the window does now

- **U, ctrl-U and shift-U** run `playfeel::cycle_university` (`CYCLE_KEYS`' eleventh, `UNIVERSITY` 0x1a4) through
  the same `App::cycle` arm and `CycleClock` as §43.3. The weight is `sim::Sim::university_cycle_weight`, a read
  over `count_queue_by` (mode 2; a tech or `DISBAND` entry is no unit) and the ported `num_gatherers(b, false,
  false)`. The scene's `university` and `in_city` are the type and city tests.
- **P21: 56 of 416** (`play::keys::CYCLE_ENTRIES`, `ORIGINAL_KEYS`): entries 249 (`0x55`, option 101, 420), 250
  (`0x20055`, 116) and 251 (`0x10055`, 109), each checked against the executable's tables by
  `the_original_s_keys_are_answered_k_of_m`.
- **P19's test is renamed** `a_busy_citizen_is_skipped_and_c_finds_the_city`, its `docs/PLAY.md` cell with it (the
  play-list guard reads the cell's name). The row's status and count are unchanged.
- Held by `playfeel::tests::the_university_cycle_walks_as_the_original_s` (the sort's order on a tie, the pick after
  the leader, the wrap, the city and finished tests, `Every`'s index order, none clearing) and
  `economy::holdings::tests::a_university_s_cycle_weight_is_its_queued_units_and_scholars` (the weight's arms).

### 45.3 Ours, not the original's

- No sound and no ping (`audio.rs` is not this lane's), as §43.4.
- The camera goes to the University's own point, as §43.4.
- The tech bit is read as our `PlayerTech::tech` at the unit type's tree id.

### 45.4 Confidence, and what is not established

- **Backed by the executable's bytes**: the three entries' keys, kinds, options and types (the keys test).
- **One reading**: the walk, the pick and the weight's arguments. The sort's direction and its arguments were read
  off the listing, not only the decompile. No score but P21's count rests on them.
- **Not established**: whether `+0x6c18` is `tech` (inferred from the layout, not from a writer); whether any
  University ever has a gather chain (the term is counted as ported, and in the scenes built so far it is empty);
  the group's cap on `Every` (cut at ours, as §43).
- **Not played**: no capture presses U.

## 46. A game saved and loaded from the menu (item 5318, `docs/PLAY.md` P25)

The shape is ruled (DECISIONS 192 §5): a save is the recording so far, the
start and every order to the frame; a load replays that file to its last
frame and hands the window back. No second format: a saved game is a file
the original plays.

### 46.1 What the menu and the recording held before this item (the reading)

- **The Escape menu** (`playfeel::escape_menu_buttons`) is four buttons in
  a column: RESUME (ESC), PAUSE/UNPAUSE (F3), RETURN TO LOBBY, QUIT.
  `main.rs` answers a click through `escape_menu_hit`; there is no save and
  no load, and no file dialog anywhere in the client.
- **A recording exists only under `--record PATH`** (`recording::Recording`).
  `Recording::open` builds the header from the install (item 4834: no donor
  `.rcx`), and refuses a path that exists. Without the flag the window keeps
  no orders at all, and the leader-options package of frame 0 is issued to
  the runner only when recording (`main.rs`, the page's Start).
- **What it carries**: the header (lobby, rules section), the leader's
  `leader_options` as frame 0's package, then every order the turn pump
  accepted (`Recording::event` → `accept`: orders between two ticks share one
  package, up to 0x200 bytes; a paused frame may carry several), and the
  closing empty package on the last frame (`recgame::minted_packages`).
- **When it is written**: once, at the end — RETURN TO LOBBY
  (`close_recording`), the window's close, and `--record --headless`'s idle
  game. `save` consumes the recording; orders on the unstepped frame are
  dropped (`finish` keeps `order.0 < last`). Nothing writes mid-game.
- **What replays one**: nothing in the client. The parts exist apart:
  `rondata::recgame::read` parses the file, `diff::sample::header_lobby`
  reads the header back as a `GAMEINFO` block, `lobby::events_for` turns a
  block into the page's events, `FreeRunner::issue` takes a package as the
  turn pump does. The original plays our files (`docs/RECGAME.md` §8.3).

### 46.2 What this item builds

- `Recording` keeps the game's orders whatever the command line: a window
  game is always recorded in memory, and `--record` only names a file to
  write at the end.
- `Recording::save_to` writes the recording so far to a new file without
  ending it: the menu's SAVE GAME. `recording::load` reads a file back:
  the header's lobby as the page's choices, the world opened on them, every
  package issued, run to the file's last frame, and a recording that holds
  the same orders, so a loaded game saved again carries its whole history.
- **The menu** (`playfeel::escape_menu_buttons`) is six buttons: RESUME,
  PAUSE, SAVE GAME, LOAD GAME, RETURN TO LOBBY, QUIT. SAVE GAME writes the
  recording through the current frame (an order on the unstepped frame is
  not in it) and the game goes on; LOAD GAME replays the newest save and
  hands the window back on its last frame, the page's choices set to the
  file's. A `--record` game a load replaces is written to its file first,
  as RETURN TO LOBBY writes it.
- **Held by** `recording::tests::a_game_saved_and_loaded_is_the_live_game_on_its_frame`
  (the file, three worlds) and `driven::a_game_saved_from_the_menu_loads_on_its_frame`
  (the menu's own clicks through the headless driver), each seen red on a
  load that drops an order (item 5318's journal).
- **Ours, not the original's**: the saves' directory (`--saves DIR`, else
  `$RON_SAVES_DIR`, else `~/Library/Application Support/attrition/saves`)
  and the file names (`game-NNNN.rcx`, the next free number), LOAD GAME
  taking the newest file there, and the save's word printed to the console
  rather than drawn. The original's own load screen is a list; ours is one
  slot until a person asks for more.

### 46.3 What is not established

- **The original's own saved game is not this file.** Its save writes the
  game's state, ours the orders that make it; that the original plays our
  file is `docs/RECGAME.md` §8.3's, and no save written from the menu has
  been played by the original yet.
- **A load's cost grows with the game**: every frame is replayed. A 150-frame
  game loads in well under a second; a two-hour game has not been timed.

## 47. The Library, Market and Temple's city test (item 5320)

Parked 5309b: §43.2 read the walk's third test as "a Library, Market or Temple in a city only if that city is the
console's own", and §43.5 left it unbuilt. Read again to the field, it is **not an owner test: it is the city's
race**, and our scene now carries it.

### 47.1 The test, read

In `do_cycle_buildtype@0071f440`, after the type test, a member passes when any of three holds:

- its `BuildData::city` (`+0x72`, a `short`, named by the type record) is negative: a building in no city is walked;
- the cycle's type (`param_1`, the option's param, not the member's lineage) is none of `0x1b3`, `0x1b4` and `0x1b5`,
  the Library, Market and Temple;
- `(char) city[+0x5f] == console->who`, where the city is `citiesc->lists[who].list[city]` (`CitiesData` is
  `PtrArray<City>[8]`, stride `0x1c`, its `list` at `+0x10`; the decompile's `field_0x10 + who * 0x1c`).

`CityData +0x5f` is **`race`** in the type record (`+0x5e` is `who`, `+0x60` `founder`). The same two loads, the
owner's list and `+0x5f` against the owner, are `BuildData::is_unassimilated@0062d470`'s; `IFaceLibrary::
options_disabled@00806b50` compares `+0x5f` against `+0x5e` of the same record. The list is the console's own and the
walk's members are the console's own buildings, so the record is the member's own city's: a city is in its owner's
list. **So a Library, Market or Temple standing in a city whose race is not its owner's, a captured city not yet
assimilated, is skipped**; in one's own founded or assimilated city it is walked. "Another player's city" in §43.2
was the reading of `+0x5f` as an owner; a building of one's own in a city another player owns does not occur, since
the city's buildings change hands with it.

What it does not test: the city's `city_flags & 1` (a dead record is read as it stands), the member's own
`flags & 0x20` and the leader's tech bit that `is_unassimilated` adds, and anything for a type outside the three.
No default key reaches the Temple's arm: entry 447 (`KEYMAP_OPTION_CYCLE_TEMPLE`, option 101, 437) is unbound, so
only a rebound key would. L (225 to 227) and N (228 to 230) reach the Library's and the Market's.

### 47.2 What the window does now

- `sim::observe::BuildingScene::city_race_own` (new): in a city whose `race` is `Some(owner)`
  (`Sim::cities.cities[c].race`, the field `building_unassimilated` reads). False in no city.
- `playfeel::cycle_buildtype` keeps a member of type `0x1b3`, `0x1b4` or `0x1b5` only when it is in no city or
  `city_race_own`, keyed on the cycle's `ty` as the original keys on `param_1`. `Every` passes the same test, since the
  original's walk applies it before the level's branch.
- Held by `playfeel::tests::a_library_in_an_unassimilated_city_is_not_cycled`.

### 47.3 Ours, not the original's

- None new: the race is the sim's own field, read as `building_unassimilated` reads it.

### 47.4 Confidence, and what is not established

- **One reading**, the field named by the type record and the loads matched against two other readers of the same
  field. No score rests on it but P21's count, which it does not move: L and N were counted at item 5309.
- **Not established**: whether our `race` ever stays `Some(other)` past a capture long enough for a person to press L
  in that window (`docs/CITIES.md` owns the assimilation clock); a city record that has died with a building still
  naming it.
- **Not played**: no capture presses L or N in a captured city.

### 47.5 The row's denominator is 403 (the pass of 2026-12-17, fourth; parked 5320a)

Item 5320 parked that thirteen of the 416 entries the lister called bound resolve to a bare `0x10000` or `0x20000`:
111, 268 and 269, 440 and 441, 443 and 444, 448 and 449, 451 and 452, 454 and 455, each a dependent whose plain
entry (110, 267, 439, 442, 447, 450, 453) has key 0. The pass read it at the address and against the executable's
tables, and rules **M is 403: an entry is bound when its resolved key holds a virtual key** (`play::keys::pressable`).
**M is 360 since item 5379** (§76): the script editor's 40 and the three cut screens' keys left it, by the same rule.

- **No key press reaches them.** `KeyMap::lookup@007d4780` compares the pressed key with the entry's key or'd with
  its plain entry's, and the mouse argument with the plain entry's `mouse`. `Console::on_key_down` passes the
  virtual key with its modifier bits and mouse 0; a press has a virtual key, so a bare modifier never equals it.
- **No button reaches them either.** The mouse handlers (`Console::map_click`, `on_extra_down`, `on_middle_down`)
  call the same lookup with the modifier bits alone as the key and a button code: 1 and 2 from the wheel, 3 the
  middle button, 4 and 5 the extra buttons. All thirteen plain entries hold `default_mouse` 0 (read from the
  executable, as the keys are), and no caller in the export passes 0. `Console::map_mouse`, which passes its
  argument through, has no caller in the export.
- **Three entries are bound by the mouse and no key**: 102 (`default_mouse` 5), 145 (1) and 146 (2), each with key
  0. They are in neither K nor M: the row is the keys'. What the wheel and the fifth button do in the window against
  these three is not read here.

The lister's unit test holds the rule (a bare-modifier twin of an unbound entry is neither bound nor answered);
seen red with `pressable` put back to `key > 0`: `left: (2, 3)`, `right: (1, 1)`, and the install's count `(56, 416)` against the pin. **One reading at the address
beside the tables' bytes**; the entries' names for 102, 145 and 146 were not looked up.

## 48. The enemy arm's reach and the oil arm's count (item 5312)

`docs/PLAY.md` P22, held. **Read from the listing** (`execute_at_cursor@007c6630`, `0x7c70d1` to `0x7c71b0`): with
an enemy under the pointer and `COUNT_ATTACK` nonzero, the arm walks every member of the group (`+0xc` the count,
the member's slot index at `+0x8cc`, the object off the owner's table at `0xc0ab84`). A member whose `flags & 1` is
set and whose vslot `+0x120` (`UnitData::attack`) answers nonzero is asked `ObjectData::is_in_range@00648d70` on
itself, with the target's `o` and `who`: that function passes its own position (the `^ 0x63637` coordinates at
`+0x10`, `+0x14`) to the eight-argument overload with no margin, so the member is measured from where it stands.
Any yes pushes `0xe` (`0x7c71b0`); none, or an empty group, jumps to `0x1b` (`0x7c9dae`).

That is the simulation's `is_in_range_struck` (the slot, not the health; `docs/COMBAT.md` §13.2). **The client
reads it through `sim::Sim::reaches(attacker, target)`** (`crates/sim/src/observe.rs`, a `&self` read that changes
no state): the attacker a unit on the map of that owner and index whose type's `attack` is nonzero, the target a
live unit or building; `client::cursor::reach` asks it of every member behind `View::sim`.

**The oil arm's count**: `LeaderData::type_avail(OIL, 1)` is now `LeaderScene::available`, the walk's holdings
written into the leader's record by `Sim::observe`, so a scene built by hand can say it. The arm itself is §44's.

**The counts** (`client::cursor`): `INPUT_CURSOR_REACH` (8, 8), `the_enemy_arm_s_reach_is_the_original_s_k_of_m`:
a walk of two slots at war on open land, ours an archer (`max_range` 5, so a reach of `5 · 0xc0 + 6` = 966), a melee
soldier (`0x66`) and a citizen that does not attack, against enemies a tile, six tiles and 60 units away; each
selection and pointer gives the arm's number by the geometry, read off the `push imm8` at each site.
`INPUT_CURSOR_RESOURCE` (10, 10) → (14, 14): an Oil Well on the oil tile with room, full, none, and the same well
with oil not available (the plain ground's −1).

**Seen red** (`tools/mutate.py --timeout 1500 --edit … -- zsh tools/check.sh test -p client --release -- cursor::`),
each exit 101:

| mutation | count |
|---|---|
| `reach` asks no member: `.any(\|&m\| sim.reaches(m, target))` → `.any(\|&_m\| true)` | `INPUT_CURSOR_REACH` (4, 8) |
| `Sim::reaches` skips the attack test: `.is_none_or(\|t\| … attack == 0)` → `.is_none_or(\|_t\| false)` | `INPUT_CURSOR_REACH` (7, 8) |
| oil always available: `.is_some_and(\|l\| l.available[OIL_GOOD])` → `true` | `INPUT_CURSOR_RESOURCE` (13, 14) |

**Ours, not the original's**: a scene with no walk behind it (`View::sim` `None`) answers in reach, as §42 did; the
member's test is its type's `attack` field where the original calls vslot `+0x120`; a member not on the map is
not asked (the original's `flags & 1` is the slot's own, and the struck test then asks `is_on_map` of a unit
target only).

**Not established**: the forest under a member (the world-cell test answers no) is not among the cases; an enemy
building as the target is resolved and not counted; no capture: the counts read the executable's bytes and the
walk's own `is_in_range_struck`, which the parity batteries hold, not a played pointer.

## 49. The unit cycles: `do_cycle_unittype` (item 5324, `docs/PLAY.md` P21)

The nineteen entries the queue booked as unit cycles are three functions in the listing, not one:
`Options::do_cycle_unittype@0071f8a0` takes eleven (256, 257, 261 to 266, 270 to 272), `do_cycle_military`
takes `,` (252 to 254, options 97, 112, 105) and `do_cycle_general@00720930` takes `/` (258 to 260, options 98, 113,
106) and the Patriot's `]` (437 and 438, options 325 and 326, its last argument 1). This item builds the first.

### 49.1 The arguments, read off the listing

`Options::exec@007188c0` reads `GetKeyState` for ctrl, shift and alt at its head; the decompile's argument lists at
these calls are mangled (the two unused arguments are a `sub esp, 8`), so the pushes were read with `llvm-objdump`
(`0x7194d6` to `0x7196d3`, and the arm table at `0x71bbe8`; options above `0x13f` switch on `option − 0x140` through
`0x71bd8c`). The arguments that matter are `param_1` the type, `param_5` (ask the level; a level-1 pick moves the
camera), `param_6` (idle only) and `param_8` (every one). `param_4` (zoom, not set) is 1 only where `param_8` is, and
`param_7` is unread.

| entry | key | option | type | p5 | p6 | p8 |
|---|---|---|---|---|---|---|
| 255 | `.` | 95 | Citizen `0x32` | 1 | 1 | 0 |
| 256 | ctrl `.` | 110 | `0x32` | 0 | 1 | 0 |
| 257 | shift `.` | 103 | `0x32` | 1 | 1 | 1 |
| 261, 262, 263 | `'`, ctrl, shift | 96, 111, 104 | Scout `0x45` | 1, 0, 1 | 0 | 0, 0, 1 |
| 264, 265, 266 | `;`, ctrl, shift | 99, 114, 107 | Spy `0x3a` | 1, 0, 1 | 0 | 0, 0, 1 |
| 270, 271, 272 | alt `.`, shift alt, ctrl alt | 117, 118, 119 | `0x32` | 1, 0, 0 | 0 | 0, 1, 0 |

The keys and options are the executable's tables (the keys test). `p6` is the alt state for 96 and 100 and its negation
for 95 and 110; on its own entry each is the constant above.

### 49.2 The walk, read

- **The mode** (`local_14`): 1 with `p8`; else with `p5`, `get_cycle_level` (the option and its object, -1 here):
  level 2 is 1, level 3 and on is 2; else 0. The idle test holds only below 2. So `.` twice is every idle Citizen and
  three times every Citizen.
- **The start**: the selection's leader when the group is the console's: a unit's own index, a building's placed after
  every unit slot; none is slot 0, which is then walked last. The walk is the owner's slots, units then buildings,
  wrapping.
- **A unit is taken** when active, alive (vslot `+0x8`), on the map (`+0xbc`), `is(type, 0)` and, with the idle test,
  `order_type` none.
- **Mode 0** takes the first: the selection becomes it, and with `p5` the camera goes to it. None found leaves both.
  **Modes 1 and 2** clear the selection first and add each in the walk's order; the camera stays.

### 49.3 What the window does now

`.`, `'` and `;`, read by winit's `key_without_modifiers` with the held modifiers as the map's bits, run
`playfeel::cycle_unittype` from `UNIT_CYCLES` (`App::unit_cycle`); a combination the map binds to none does nothing.
The lineage is `Sim::unit_cycle_is` (`crates/sim`, a pub read of the AI's `unit_is`). **P21: 67 of 403**: the eleven
new entries, and 255 moved from `WINDOW_ENTRIES` to the table, its levels now the original's (it had been level 1
only). Held by `playfeel::tests::the_unit_cycles_walk_as_the_original_s` and the keys test.

### 49.4 Ours, not the original's

- No sound and no ping, as §43.4. The selection's leader is its first member (`GroupData::find_leader` is not ported
  here).

### 49.5 Confidence, and what is not established

- **Backed by the executable's bytes**: the twelve entries' keys and options. **One reading**: the arguments (off the
  listing) and the walk.
- **Not ported**: the type's `+0x2b8` bit 4, under which an idle unit also needs its own `+0x68` bit `0x80000`; the
  branch where a unit whose type has `+0x2b4` bit 4 (and the cycle's type `+0x218` zero) is taken by
  `count_inside(COUNT_TYPE, type)` rather than `is`; and, in mode 0, a building (not a University, not `0x1a6`) holding
  one of the type (`COUNT_TYPE_SAME_WHO`), which the original picks. None of the three fields is named here by its type
  record. The selection's cap in modes 1 and 2 is ours.
- **Not played**: no capture presses these keys.

## 50. Peace, war and alliance: the reading (item 5325, `docs/PLAY.md` P26)

The first act of P26, a reading and no code. **It finds the row is more than one landing** (§50.4): the
window offers nothing, and the turn pump our window issues through maps none of the nine diplomacy orders.

### 50.1 What the original offers, and which orders it mints

Two screens, read from their click handlers to the `CommandManager::issue_*` call each one reaches.

- **The overview** (`IFaceDiplo`, one row per other leader). Its button handler (`IFaceDiplo::on_button_clicked`)
  routes a row's buttons four ways: one opens the negotiation screen for that leader
  (`Options::set_mode(DIPLO_NEGOTIATE_OPTIONS, whom)`); two reach `Options::do_declare_war(whom)`; one sets the chat
  target (`CommandManager::issue_chat_set`, code `0x45`, an order already in our vocabulary); the rest fall to
  `IFaceDiploBase` (chat and cancel).
- **`Options::do_declare_war` mints nothing itself.** It refuses (a feedback line, no order) when a scenario blocks
  the war, when the lobby's team style forbids it against a non-neutral leader, when an alliance is younger than
  `ally_to_war_delay` frames, or when the game does not yet allow war (`Game::war_allowed`); it warns when the cost
  (`LeaderData::afford_dow`) cannot be paid. Otherwise it opens a confirmation popup, one kind for breaking a mutual
  alliance and one for declaring war, the target in `extra_data`. **The popup's yes is `Options::exec`'s
  `OPTION_DECLARE` arm**: `issue_declare(whom, 1)` when the two are allies (the alliance broken to peace),
  `issue_declare(whom, 0)` when they are at peace (war). The route from the popup's yes to that arm is inferred
  from the arm's shape and not traced call by call.
- **The negotiation screen** (`IFaceDiploNeg`, one other leader `whom`):
  - its treaty spots and checks (`on_spot_left_click`, `on_check_clicked`) mint `issue_treaty(whom, w)` with `w`
    1 (peace), 2 (alliance) or −1 (the ask withdrawn); `Options::exec`'s `OPTION_TREATY` arm mints the same, −1
    when the treaty clicked is the one already asked;
  - its mutual-attack checks mint `issue_propose_attack(whom, whose, onoff)`, the toggle's new state;
  - its goods buttons mint `issue_tribute(whom, good, amount)` and `issue_demand_tribute(whom, good, amount)`
    (`Options::exec` passes 100);
  - its three buttons mint `issue_accept(whom)`, `issue_reject(whom)` and `issue_clear_all(whom)`;
    `issue_clear_tributes(whom)` is minted by `Options::exec` alone.

**The nine orders, as the wire carries them** (`CommandManager::issue_*`, each checked against
`rondata::commands`' decoder, which already carries all nine and round-trips them by `encode`):

| order | code | payload (after the code byte) | ours' decoder |
|---|---|---|---|
| treaty | `0x25` | who, whom, treaty (`i32` each; 13 bytes in all) | `Command::Treaty` |
| declare | `0x26` | who, whom, treaty (13 bytes) | `Command::Declare` |
| clear_tributes | `0x27` | who, whom (9 bytes) | `Command::ClearTributes` |
| clear_all | `0x28` | who, whom (9 bytes) | `Command::ClearAll` |
| accept | `0x29` | who, whom (9 bytes) | `Command::Accept` |
| reject | `0x2a` | who, whom (9 bytes) | `Command::Reject` |
| tribute | `0x2b` | who, whom, good, amount (17 bytes) | `Command::Tribute` |
| demand_tribute | `0x2c` | who, whom, good, amount | `Command::DemandTribute` |
| propose_attack | `0x2d` | who, whom, whose, onoff (17 bytes) | `Command::ProposeAttack` |

The codes of treaty, declare, clear_tributes, clear_all, accept and reject, and every size the table gives, were
read off the issuers' own `command_type` (printed as a character: `'%'`, `'&'`, `'\''`, `'('`, `')'`, `'*'`) and
`add_command` length; the codes of tribute, demand_tribute and propose_attack, and demand_tribute's size, are ours'
decoder's, which has read the original's packages since item 4249, and were not re-derived here. The issuers check
both leaders are live and refuse (an `Error::report`, no order) otherwise.

### 50.2 What ours' sim takes

The leader-level actions exist and are diff-backed by the diplomacy takes, which apply the original's own
`process_*` lines straight to them (`rondata::diff::diplomacy_take`, run1078 and the coverage pair; items 4159,
4206, 4298): `Sim::action_declare` (`leaders/declare.rs`), `Sim::action_treaty` and `Sim::action_attack`
(`leaders/diplomacy/offers.rs`), `Sim::action_offer`, `Sim::action_clear_all` and `Sim::action_respond`
(`leaders/tribute.rs`). `action_treaty(me, p, w)` writes `w` into both leaders' records and withdraws both
agreements; `action_attack(me, p, whose, onoff)` writes `onoff` into both records' `attacks[whose]`. ~~Which code
`process_reject` hands `action_respond`, and whether `demand_tribute` is `action_offer` with a negative amount as
`command.rs`' note says, are not re-read here.~~ Both read at item 5326 (§51.1).

**The order stream does not reach them.** `rondata::input::Stream::one`, the turn pump `FreeRunner::issue`
feeds, has no arm for any of the nine: each falls to `done.skip(…, "not mapped")`. So an order the window minted
today would be written to the file, played by the original, and skipped by ours.

### 50.3 What the recordings on disk carry

None of the nine. The corpus census (`rondata::input::KINDS_ON_DISK`, the bottle's 49 and the 2017 sample, held
to the disk by `the_order_kinds_on_disk`) counts 26 kinds and no diplomacy kind among them. The diplomacy that the
diffs hold comes from gamelog dumps (the `process_declare`, `process_treaty`, `process_accept` and
`process_propose_attack` lines), not from a recording's packages. The other recordings under
`~/ron-golden/recordings/` (ours, minted and played) were not scanned.

### 50.4 The row is more than one landing

What P26 needs, in the order the method takes it (§1's six steps):

1. **The stream's arms**: the nine orders mapped in `Stream::one` to the sim's actions, with a test that a minted
   treaty, declare and accept move the leaders' records as the diplomacy take's lines do. A `crates/rondata`
   change, no `main.rs`.
2. **The window**: a diplomacy screen that offers war, peace and alliance per leader, and accept and reject on an
   offer, minting the orders of §50.1. `main.rs`, so after 5312's landing.
3. **The file and the playback**: the minted orders round-tripped by `recgame::minted_packages` and played on the
   click-free lane, each order's effect equal on both sides.

**Ours, not the original's**: the screen's layout, look and wording will be our own; only the orders it mints
and the refusals of `do_declare_war` (§50.1) are the original's. The refusals' order of checks and the cost of a
declaration (`afford_dow`) are named here and not read.

### 50.5 Confidence, and what is not established

One reading at the address, no diff. The order codes and payloads are checked twice (the issuers and ours'
decoder agree); the screens' routing is one reading of their handlers. Not established: the popup's yes to
`OPTION_DECLARE` (inferred), `afford_dow`'s cost, ~~`process_reject`'s code to `action_respond`~~ (§51.1), the help and
feedback text, and whether a computer answers within the frame or on its next `Leader::diplomacy` pass in the
window (the offers arm's note says the latter for an accept).

## 51. Peace, war and alliance in the order stream (item 5326, `docs/PLAY.md` P26)

§50.4's step 1: the nine diplomacy orders are taken by ours' order stream. No window yet, no score moved.

### 51.1 The arms

`rondata::input::Stream::one` hands each of the nine to `input::diplomacy`, which makes the one `Leader` call
the original's `CommandPackage::process_*` body makes, on `leaders[who]` (the order's own `who`, as the market's
orders, not the package's slot) with `whom` its partner. Each body was read at its address for this item:

| order | body | call |
|---|---|---|
| treaty | `process_treaty@009473c0` | `action_treaty(whom, treaty)` |
| declare | `process_declare@009472b0` | `action_declare(whom, treaty, 0, 0)` |
| clear_tributes | `process_clear_tributes@009471b0` | `action_clear_tributes(whom)` |
| clear_all | `process_clear_all@009470b0` | `action_clear_all(whom)` |
| accept | `process_accept@00946fb0` | `action_respond(whom, 1)` |
| reject | `process_reject@00946e90` | `action_respond(whom, 0)` when `dip[whom].agree == 1`, else `action_respond(whom, 2)` |
| tribute | `process_tribute@00946d70` | `action_offer(whom, good, amount)` |
| demand_tribute | `process_demand_tribute@00946c50` | `action_offer(whom, good, -amount)` |
| propose_attack | `process_propose_attack@00946b30` | `action_attack(whom, whose, onoff)` |

This settles two of §50.5's open points: **reject's code** is 0 (the commitment withdrawn) on a record `who` has
committed and 2 (refused, both records cleared) otherwise, the test at `+0x692c + whom·0x5c`, which the type
record names `LeaderData::dip[whom].agree`; and **demand_tribute is `action_offer` with the amount negated**, as
`command.rs`' note said. The original indexes `leaders.list` unchecked; ours refuses a leader or a good out of
range and counts the order skipped.

**`Leader::action_clear_tributes@006d1690` is new to the sim** (`Sim::action_clear_tributes`,
`leaders/tribute.rs`): both sides' `clear_agree`, then `Diplomacy::clear_offers@0047dfd0` on both records, which
zeroes `offers[6]` and nothing else. The treaty, the attack requests and `dows` stand; that is where it parts from
`action_clear_all`. Its console line ("tributes withdrawn", when any offer stood) is the interface's. The command
door (`sim::command`) gained `action_clear_all` and `action_clear_tributes`; the other five were on it already.
**This is a `crates/sim` change.**

### 51.2 The test, and its red

`input::tests::minted_diplomacy_moves_the_leaders_as_the_take_does`: fourteen orders, all nine kinds, on a
three-seat fixture at peace. Each is pushed through `Stream::pump_empty` (the client's pump), and the same call is
made straight on a twin as `diff::diplomacy_take` stages the dump's lines (declare, treaty, accept, propose_attack,
tribute) and as the bodies above read (the other four). After each order the two sides' `LeadersState` and purses
are equal, the twin's moved, and the stream skipped nothing. The sequence opens on run1575's shape (war declared,
peace asked, accepted) and closes with who=2's record cleared. Two mutations, each red at its own order: the
accept arm removed (red at `Accept { who: 0, whom: 1 }`) and the reject's code fixed at 2 (red at
`Reject { who: 0, whom: 2 }`). `leaders::tribute::tests::clearing_tributes_keeps_the_treaty_and_the_attacks` holds
the new sim function on its own.

**What this test is and is not.** It compares the stream to the take's own mapping, which is diff-backed for
declare, treaty, accept, propose_attack and tribute (the diplomacy takes, items 4159, 4206, 4298). For
demand_tribute, reject, clear_tributes and clear_all no dump has a line, so those four rest on this item's one
reading of their bodies.

### 51.3 What the disk carries

`KINDS_ON_DISK` stays as it is. It is a census of the recordings on disk, and none carries a diplomacy order
(§50.3); a kind is added there only when a recording carrying it is filed.

### 51.4 What step 2 (the window) needs

From `main.rs`, after 5312's landing: a screen per other leader that mints §50.1's orders through
`FreeRunner::issue`. The orders are built with `who` set to the console's own leader, as the stream reads `who`
from the order. War and peace come from the overview's declare (`declare`, `treaty` 0 from peace and 1 from an
alliance, behind `do_declare_war`'s refusals, §50.1). Peace and alliance come from the negotiation screen's treaty
(`treaty` 1 or 2, −1 to withdraw), and an offer is answered by accept or reject. The tribute buttons offer 100
a click, 500 with shift held, and the whole stock with alt (`IFaceDiploNeg::on_button_clicked`, item 4298). A
computer's answer arrives on its next `Leader::diplomacy` pass, so the screen shows the outcome on a later tick,
not on the click. P26's cell moves at step 3, the file and its playback.

### 51.5 Confidence, and what is not established

The nine calls are one reading each at the address. The table's mapping is checked against the take's for five
of them, and those five are diff-backed. Not established: a diff of demand_tribute, reject, clear_tributes or
clear_all against a dump that prints them (no capture has one), and `action_clear_tributes`'s console line.

## 52. Peace, war and alliance in the window: the screen (item 5329, `docs/PLAY.md` P26)

§51.4's step 2, its first half: the screen's state and its click handlers, in `crates/client/src/diplomacy.rs`,
with its tests. **Not wired into the window yet**: `main.rs` was item 5324's when the module landed, so `main.rs`
gains only the module's declaration. No score moved; P26's cell moves at step 3.

### 52.1 The handlers, read

A [`Click`] on one other leader `whom`, by the console's leader `me`, gives an `Outcome`: an order
`(frame, me, [cmd])` with `who = me`, a confirmation, a refusal, or nothing. Read for this item from the export,
by name (the addresses are the export's index):

| click | the original's handler | the order |
|---|---|---|
| peace check, alliance check | `IFaceDiploNeg::on_check_clicked` | `treaty(whom, t)`, `t` 1 or 2; −1 when `dip[whom].treaty == t` already (the listing: each arm compares `+0x6934` and returns after its issue) |
| treaty spot 0, 1, 2 | `IFaceDiploNeg::on_spot_left_click` | `treaty(whom, −1 / 1 / 2)` unless that is the ask already, then nothing |
| attack check on `whose` | `on_check_clicked`'s third arm | `propose_attack(whom, whose, dip[whom].attacks[whose] == 0)` |
| give a good | `IFaceDiploNeg::on_button_clicked` | 100, 500 with shift, the stock (`bucket[good]`, read through the record's mask) with alt; then `LeaderOut::issue_tribute` clamps to `bucket[good] − dip[whom].offers[good]`, and to 0 when that or the amount is negative; an order of 0 is still minted |
| demand a good | the same | 100, 500 with shift, **1000 with alt** (unclamped) |
| accept | the same, then `LeaderOut::issue_accept` | `accept(whom)`; **`reject(whom)` when `dip[whom].agree == 1`** (the console's own commitment withdrawn) |
| reject | the same | `reject(whom)` when `reject_concept` is 1 or 2, else `clear_all(whom)` (the listing at `008044dd`: each arm returns after its issue) |
| clear the tributes | `Options::exec` only | `clear_tributes(whom)` |
| declare | `Options::do_declare_war`, then `OPTION_DECLARE` | below |

**The declaration.** `do_declare_war(whom)` mints nothing; in order: the scenario's `war_blocked` (not carried, no
scenario is); the level, 1 when the two are allied both ways and 0 otherwise, and at level 0 a refusal while
`frame − max(broke_alliance) < ally_to_war_delay` (−1, so never for a past stamp); outside team styles 0, 8 and 11,
a refusal unless the console's leader or `whom` is neutral (`LeaderData::is_neutral`: team style 7, team 8);
`afford_dow` refused; at level 0, `Game::war_allowed` refused. Then a confirmation: break the alliance (allied
both ways), declare war (at peace), or nothing (at war either way). The yes is `OPTION_DECLARE`, read against the
records at the yes: `declare(whom, 1)` when `is_ally`, `declare(whom, 0)` when `is_peace`; then
`LeaderOut::issue_declare` asks `afford_dow` again. Every `CommandManager::issue_*` mints only when both leaders are
in play; ours reads `!defeated`. The playback bit (`semaphore[0] & 0x10`) and `check_accept_issue`'s network
tests are moot in a live solo client.

### 52.2 The tests, and their red

`diplomacy::tests::a_click_mints_the_order_the_original_s_handler_mints`: nineteen clicks by who=0 on item 5326's
three-seat fixture, each compared with the order its handler mints, the values written from §52.1 and not from the
module. Each order is pushed through `Stream::pump_empty` (the pump `FreeRunner::issue` feeds) on
`rondata::diff::Built::bare` (new, item 5326's test helper made public) and applied, so each click reads what the
last one moved, and the stream must skip none. Beside it: the reject on a committed deal, the declaration's
confirmation and yes (the war then taken by the stream, `is_enemy(0, 1)`), the four refusals and the liveness
test, and the lines. Three mutations, each red at its own assertion: the accept's toggle removed (red at step 15,
`Accept` against `Reject`), the give's clamp removed (red at step 8, 5000 against 4400), the team lock dropped
(red, `Confirm` against `Refused(TeamsLocked)`).

### 52.3 Ours, not the original's

The screen's layout, look and wording (`Diplomacy::lines`); a screen state of overview, negotiation and an open
confirmation or refusal; every check and button offered where the original's `update_visibility` hides some (the
alliance check at war, for one), since a hidden button's click mints what a shown one's does.

### 52.4 Confidence, and what is not established

One reading of each handler at its address, the two control-flow questions the decompile garbles settled by the
listing; no diff. Not established: `reject_concept`'s full predicate (`update_visibility` also sets 0 when the
table is empty, read as three locals not named here; ours reads the other's `agree` alone), the seat's
`flags & 1` in `is_neutral`, the wording of the refusals, and the window's wiring (keys, clicks to [`Click`], the
lines drawn), which waits on item 5324's landing.

## 53. The general cycles: `do_cycle_general`, built and not wired (item 5332, `docs/PLAY.md` P21)

`/` (258 to 260) and the Patriot's `]` (437, 438) run `Options::do_cycle_general@00720930`. The walk is built and
held by a test; ~~**the window does not run it yet** (`main.rs` was item 5333's), so **P21 stays 67 of 403** and the
five entries are not in `play::keys::answered`~~ (wired, P21 73 of 403: §55). `,` (252 to 254, `do_cycle_military`)
is read below and not built.

### 53.1 The arguments, read off the listing

`exec`'s head stores `GetKeyState(0x11)` (ctrl) at `-0x30` (its high byte) and `-0x18` (a bool), and
`GetKeyState(0x10)` (shift) at `-0x14`. The arms (table `0x71bbe8` through the index bytes at `0x71bcd4`; options
above `0x13f` through `0x71bd8c`), pushes right to left, on each entry's own key:

| entry | key | option | arm | p1 every | p2 zoom | p3 look | p4 patriot |
|---|---|---|---|---|---|---|---|
| 258 | `/` | 98 | `0x71966a` | shift, so 0 | 0 | !ctrl, so 1 | 0 |
| 259 | ctrl `/` | 113 | `0x7195b5` | 0 | 0 | 0 | 0 |
| 260 | shift `/` | 106 | `0x71950a` | 1 | 1 | 1 | 0 |
| 437 | `]` | 325 | `0x719d20` | 0 | 1 | 1 | 1 |
| 438 | ctrl `]` | 326 | `0x719d28` | 0 | 0 | 0 | 1 |

`,`'s arms push `(shift, 0, !ctrl)` for 97 (`0x71960a`), `(0, 0, 0)` for 112 (`0x719578`) and `(1, 1, 1)` for 105
(`0x7194c4`). The keys and options are the executable's tables (the keys test).

### 53.2 The walk, read

- **The mode**: `p1`; with `p3` and not `p1`, `get_cycle_level`: 2 and on sets it. A set `p1` clears the selection.
- **The start** (`local_c`): the selection's leader when it is the console player's (`GroupData::find_leader`, a
  building group's first), else 0. Then, after the clear, the selection's members in order: the first alive
  (vslot `+0x8`), on the map (`+0xbc`) and `UnitData::is_hero` (the type's `unit_flags2`, `+0x2b8`, `& 0x20`)
  becomes the start.
- **The passes**: with no hero held and a single pick, two: the first takes only `is_gov_hero` (`unit_flags`,
  `+0x2b4`, `& 0x4000000`), the second any hero. Otherwise one, gov-only with `p4`.
- **The walk**: slot `(start + 1 + i) % count` over the owner's slots, alive, on the map, `is_hero`. A single pick
  clears the selection, adds the hero, and when `GroupsData::find_group_const` finds a group of the player (`0..46`)
  whose list holds it, `SelectGroups::select_group` takes that group; the camera goes to the selection with `p3`
  (`zoom_to` with `p2`). `p1` adds each.

**`,`, ~~not built~~ (built and wired, §57)**: `do_cycle_military` takes a unit alive, on the map, not carried (`is_captain`, `o_up <
0`), and, when its type's `attack` (`+0x1e8`) is 0 or it has objmask 4 (`CIVILIAN`), `is(GENERAL)` or
`is(SUPPLYWAGON)`; an air type (`domain` `+0x218` 2) must be `is(HELICOPTER)`; a sea type is never added by `p1`.
A single pick takes only a unit whose `group` (`+0x80`) is −1. When the leader has a group, the groups after it
(`0..0x2e`) come first, the first one not holding the leader whose normalized copy counts `COUNT_MILITARY` becoming
the selection; then the units, then the groups before. That group half is the next word.

### 53.3 What is built

`playfeel::GENERAL_CYCLES`, `general_cycle_mode` and `cycle_general`, with two pub reads in `crates/sim`
(`ai/transport.rs`): `Sim::unit_cycle_hero` (`is_hero`, and `is_gov_hero` as `Sim::type_is_hero`) and
`Sim::unit_cycle_group` (the first pool record, by index, whose list holds the unit: an army's, then a pushed
slot's). Held by `playfeel::tests::the_general_cycles_walk_as_the_original_s` and the keys test's check of the five
entries' keys and options.

### 53.4 Ours, not the original's

- The camera goes to the picked hero, not to `GroupData::get_loc` of the group; no zoom, no sound, no ping. The
  selection's leader is its first member, as §49.4.

### 53.5 Confidence, and what is not established

- **Backed by the executable's bytes**: the five entries' keys and options. **One reading**: the arguments (off the
  listing) and the walk.
- ~~**Not read**: what `SelectGroups::select_group` does beyond making the group the selection.
  `unit_cycle_group` takes an army's list or a pushed slot's as the original's group list, by the pool index; a stale
  seat beside a live one on an index (`docs/GROUPS.md` §23) is not distinguished.~~ (read, and the pick asks
  `Sim::pool_list`: §57.1).
- ~~**Not wired**: no key in the window runs the walk~~ (§55). **Not played**: no capture presses these keys.

## 54. Peace, war and alliance in the window: the wiring (item 5333, `docs/PLAY.md` P26)

§50.4's step 2, its second half: §52's screen wired into the window. **No score moved**: P26's cell and
`play::PLAY_ROWS` move at step 3's playback, which needs a take of the original (§54.4).

### 54.1 What the window does

- **F9 opens and shuts the screen.** F9 is the original's default key for `KEYMAP_OPTION_DIPLO` (entry 100,
  virtual key `0x78`, option 163), read from `default_keys` and `keymap_options` in the install's executable
  at the linker map's addresses, as `play::keys::default_tables` reads them. Escape, while the screen is open,
  answers no to an open confirmation and otherwise shuts the screen. It does not open the menu.
- **The panel** is `Diplomacy::drawn`: `Diplomacy::lines`, then `Diplomacy::buttons`, each line with an
  `Act` (negotiate, back, close, a `Click` on one leader, yes, no). It is drawn over the HUD by
  `overlay::triangles_at` at `diplomacy::origin`, scale 2. A left press inside the panel is its line's act,
  read back by `overlay::line_at`, and the press's release is the panel's too. A press off the panel goes to
  the game.
- **A give or a demand takes the press's shift and alt** (`input::Mods`), as the original reads
  `GetKeyState` at the click (§52.1).
- **The order** (`Diplomacy::act`, an `Outcome::Order`) goes through `App::issue_minted`: into the
  recording's turn (`Recording::order`, the input layer's `accept`, so it is in the menu's save and in a
  `--record` file), then `FreeRunner::issue`. It is not `hud::event`'s path, because no input event mints it.
- A new game from the page shuts the screen (`forget_the_last_game`).

### 54.2 The tests, and their red

`driven::a_diplomacy_click_in_the_window_mints_the_handler_s_order` runs the harness game through the window's
own event path (`Driver`). F9 is pressed, then presses at the centres of the drawn lines: the negotiate line
for the first other leader, the peace check, and the food give with shift held. The two orders issued are
compared with §52.1's handlers, written in the test from that reading (treaty 1 when peace is not the ask;
500, clamped to the stock less what is on the table). Next, the console's record is read after the next frame
stepped: `(treaty, offers[food])` is `(1, 200)` on the harness game, from `(−1, 0)`, with a stock of 200 food.
Last, the recording is saved and read back, and the file carries both orders in their turn's one package.
Two mutations were run, each restored from a copy (`grep -c MUTATION` 0):

- **The issue removed** (`self.world.runner.issue(&order)` commented out): red at the record, `left: (-1, 0)`,
  `right: (1, 200)`.
- **The recording's take removed** (`&& false` before `rec.order`): red at the file, `left: []`,
  `right: [(5, 0, [Treaty { who: 0, whom: 1, treaty: 1 }, Tribute { who: 0, whom: 1, good: 0, amount: 200 }])]`.

`diplomacy::tests::the_buttons_act_as_their_clicks` (no install): the overview's buttons, the give's shift
taken at the press, and an open confirmation's yes and no alone, the yes minting `declare(whom, 0)`.

### 54.3 Ours, not the original's

The key's toggle (F9 shuts the screen as well as opening it), Escape's answer, the panel's place, scale and
button wording, and a leader named `Player N` (the slot counted from one). The press inside the panel is
taken by the panel, and the game under it gets none. The original's screens are full windows with their own
art. F9 is the original's key. **It is not yet in `play::keys::WINDOW_ENTRIES`**: P21's count is item 5332's.

### 54.4 Confidence, and what is not established

The wiring is held by the test above, through the window's own event path. Each order's values rest on
§52.1's one reading. ~~**Step 3 is not done.** The file now carries the orders, but the original has not played
them: a take on the click-free lane (`tools/explore/unattended_capture.py`) of a recording the window minted,
with a diplomacy order in it, read against ours on the diplomacy lines, is the next word, and it needs a
reserved run.~~ Done at item 5336 (§56, run2523). Not established: whether the original's F9 also shuts the screen (`IFaceDiploBase::on_key_click`
tests `KEYMAP_OPTION_DIPLO`, not read past that test), and a computer's answer on its next
`Leader::diplomacy` pass as the window shows it.

## 55. The general cycles in the window: the wiring (item 5335, `docs/PLAY.md` P21)

§53's walk, run by the window. **P21 moves 67 → 73 of 403**: the five general-cycle entries, and F9
(`KEYMAP_OPTION_DIPLO`, entry 100, virtual key `0x78`, §54), which ran since item 5333 and is counted now.

### 55.1 What the window does

- **`/` and `]` with the held modifiers** (`App::general_cycle`, beside §49's `App::unit_cycle`): the bare key
  (`key_without_modifiers`) is `0xbf` or `0xdd`, or'd with `0x10000` shift, `0x20000` ctrl and `0x40000` alt
  (`App::map_key`, which the unit cycles now share), and looked up whole in `playfeel::GENERAL_CYCLES`, as
  `KeyMap::lookup` matches the whole key. A combination no entry binds (alt `]`, shift `]`) does nothing.
- **The mode** is `general_cycle_mode` with the window's `CycleClock` asked for the option and object −1, as the
  unit cycles ask it; **the walk** is `cycle_general` with `Sim::unit_cycle_hero` and `Sim::unit_cycle_group`.
- **The pick** (`App::take_cycled`, shared with the unit cycles): the selection, `building` cleared, a placement
  dropped, and the camera on the pick when the walk looks, clamped to the map. `None` leaves both.

### 55.2 The tests, and their red

`driven::the_general_cycles_run_in_the_window` runs the harness game through the window's own key path
(`Driver`, with the bare key set as `window_event` sets it). No early game has a hero, so slot 0's first two
units by index are made a general and a Patriot through `FreeRunner::sim_mut_for_a_test` (rondata, a test's
setter; the types found by the cycle's own two tests), after asserting none of slot 0's units is a hero at the
start. Then: `/` on no selection is the Patriot, the camera on it; ctrl `/` is the general, the camera still;
ctrl `]` is the Patriot, and from the Patriot stays on it; `]` from the general is the Patriot; shift `/` from the
general is `[Patriot, general]`; alt `]` changes nothing. The keys test counts the five and F9: `keys: 73 of 403`.
Four mutations, each applied and restored by a scratch script, `RON_INSTALL` set:

| # | fault | red |
|---|---|---|
| 1 | `]` read as `0xdc` | driven, `ctrl ]: the Patriot alone`, `left: [ObjId { who: 0, o: 0 }]  right: [ObjId { who: 0, o: 1 }]` |
| 2 | `c.patriot` passed as `false` | survived the first test (from the general the Patriot is next either way); with the Patriot held: `ctrl ]: the general is no Patriot`, `left: [ObjId { who: 0, o: 0 }]  right: [ObjId { who: 0, o: 1 }]` |
| 3 | the five dropped from `answered()` | keys, `left: (68, 403)  right: (73, 403)` |
| 4 | F9's entry as `0x79` | keys, `entry 100: the client answers 0x79, the original binds 0x78` |

### 55.3 Ours, not the original's

As §53.4: the camera goes to the picked hero, not to the group's `GroupData::get_loc`; no zoom, no sound, no
ping. The level's clock is the window's wall clock (§49).

### 55.4 Confidence, and what is not established

The wiring is held by the test above through the window's key path. The walk rests on §53's one reading. Not
established: ~~a hero the harness made by its type alone is not one the game trained (no army, no
`unit_cycle_group`), so the group branch is held only by §53's unit test~~ (the window holds it with a group the
game pushed: §57.3); no capture presses these keys. ~~Next on P21: `,` (`do_cycle_military`, 252 to 254), §53.2,
its group half first (5332a).~~ (§57).

## 56. Peace, war and alliance played back on both sides (item 5336, `docs/PLAY.md` P26)

§50.4's step 3: the orders the window's diplomacy screen mints, written into a file, played by the original on
the click-free lane, and each order's effect read on both sides. **P26 is held** (`Play:` 24 → 25 of 28).

### 56.1 The script, and the count

`rondata::script::negotiated` holds the two orders §54.2's presses mint, in one package on `NEGOTIATE_FRAME` (5),
slot 0 to slot 1: `treaty(0, 1, 1)`, peace asked, and `tribute(0, 1, food, 200)`, the shift-held give. A shift-held
give asks 500 and is clamped to the stock less what is on the table, which is the start's 200 food. The driven
test (`driven::a_diplomacy_click_in_the_window_mints_the_handler_s_order`) now asserts that the orders the saved
file carries equal the script, field for field. So the window and the file the original played are one list.

### 56.2 The file

`diff::negotiated::the_negotiated_minted_packages_round_trip` mints the script into run53's lobby
(`diff::minted::minted`, the lobby every earlier playback of a window's orders used): the frame-0 leader options
(stamp 1), the window's package on 5 (stamp 2), the closing package on 24,000 (stamp 3). The file re-writes byte
for byte, each package decodes as the script, and its gzip length is `NEGOTIATED_RCX_BYTES` (59,234). The file is
`~/ron-golden/recordings/item5336-negotiated-greatlakes-24000.rcx`.

### 56.3 The playback, and each order's effect

run2523 (`docs/RUNS.md`): the file played to 1,000 on the click-free lane, with `cover=1`, `LEADERS=9` on frames
1 to 60 and `COMMANDMANAGER=1`. `diff::negotiated::the_original_s_playback_of_the_negotiated_file_is_ours` holds
it:

- **The walk**: the built start under the pump on the file. Draws agree on all 1,000 frames, count and sequence.
  The 60 records are all whole (`NEGOTIATED_WALKED`).
- **The functions**: `CommandPackage::process_treaty`, `Leader::action_treaty`, `CommandPackage::process_tribute`
  and `Leader::action_offer` are each first entered on the trace's frame 4, the tick that consumes the package of
  5 (`NEGOTIATE_ENTRIES`). The record prints `process_treaty 1 1 5` and `process_tribute 1 0 5`.
- **The effect**: each seat's six buckets, and its whole `DIPLOMACY` record toward the other (`agree`,
  `any_offer`, `treaty`, `offers[6]`, `attacks[8]`). They are read off the take's records and compared with
  ours on 5, 6, 7 and 60. The two sides agree on all four frames, and the values equal `negotiated_effects`,
  which was pinned before the take was read. **The value diff**: from 5 to 6, `treaty` goes −1 → 1 on both
  records, and `offers[food]` goes 0 → +200 on slot 0's record and 0 → −200 on slot 1's. The buckets do not move
  (a tribute is paid only when both sides commit). On 60 the buckets are slot 0's 204, 203, 101 and slot 1's 5,
  29, 50, with the records as on 6. Without the orders (the leader options alone) the records stay cleared, so
  an original that ignored them would part here (the test's last assertion).

**Seen red**: the stream's tribute arm removed (`input::diplomacy`'s `action_offer` call commented out). The test
went red at `the two sides' records`: on 6 the original held `offers` `[200, …]` and `[-200, …]`, and ours held
`[0, …]` and `[0, …]`. The draws did not part, since an offer draws nothing. The script's food changed to 199 turned the
driven test red at `the window minted the negotiated script` (left 200, right 199).

### 56.4 Confidence, and what is not established

Diff-backed: the treaty and the tribute minted by the window, their arms and leader actions entered, and both
records and buckets equal on both sides over the window. Not established:

- **A computer's answer.** Slot 1 never commits in either game over the 60 frames read. On our walk it never
  commits to 7,000 either: its `Leader::diplomacy` pass skips a partner whose `treaties` bit 1 is clear, and
  this lobby sets none. The original's record past 60 was not printed. An accept, and the exchange it pays,
  need a lobby that allows diplomacy (run1575's, `TEAM_STYLE 0`).
- **The other seven orders on a playback.** Declare, accept, reject, demand_tribute, propose_attack,
  clear_tributes and clear_all are minted by the window (§52, §54) and taken by the stream (§51). No take has
  played them from a file.

## 57. The military cycle: `do_cycle_military`, built and wired (item 5338, `docs/PLAY.md` P21)

`,` (252 to 254) runs `Options::do_cycle_military@0071fde0`. Its group half is read first, with 5332a's two questions
about the general cycle's group. **P21 moves 73 → 76 of 403** (`ORIGINAL_KEYS` re-pinned): the three entries, each
key checked against `default_keys` and each option against `keymap_options` in the install's executable.
**`crates/sim` is not touched.**

### 57.1 The group, read (5332a)

- **`SelectGroups::select_group@00716120`** copies the record `groups[gid]` raw into the console's selection with
  `SelectGroups::copy_group@00716220` (ECX the selection `0xe8d444 + play·0x9f0`, EDX the record `0xe85f20 +
  gid·0x9d4`, at `0x7161f1`–`0x71620a`). Past the selection it does three things: it sets `Options::rebuild`, sets the
  scene's `recalc_minimap`, and stamps the copy's frame. `Options::reset` runs when the group is the console's. It
  issues no order and makes no sound.
- **`GroupsData::find_group_const@007084c0`** walks the player's indices `0..0x2e` and returns the first whose one
  record has the player's `who` (`+0x4a`), the unit's slot open, and the unit in its `list` (`+0x8cc`). The original
  has one record per index. Ours can hold a stale seat beside it (`docs/GROUPS.md` §28), and `Sim::pool_list` is ours'
  record of an index: the linked army's list, else the non-empty push. It is what the `GROUPDATA` diff compares.
  **`playfeel::pool_group`** walks `pool_list` over `0..46`, and `/` and `]` now ask it, so the stale seat is not
  read. `Sim::unit_cycle_group`, which took the lowest index over every seat, is no longer called. Removing it
  touches `crates/sim` and is left for another item.

### 57.2 The walk, read

The mode is `/`'s (§53.2): `param_1`, else with `param_3` the level, where 2 and on means every unit. The arms push
`(shift, 0, !ctrl)` for 97, `(0, 0, 0)` for 112 and `(1, 1, 1)` for 105 (§53.1). In order:

- **The leader** (`local_1c`) is the selection's leader when the selection is the console player's, else object 0.
  An empty selection's leader is 0, as `find_leader` is never reached. `local_24`, the walk's start, is the leader,
  or −1 under a building selection.
- **A unit is walked** when alive (vslot `+0x8`), on the map (`+0xbc`) and `is_captain` (vslot `+0xe8`, `o_up`'s
  sign bit, so a squad's followers are not walked). It must also be `COUNT_MILITARY`'s kind: an `attack` (type
  `+0x1e8`) and not `has_objmask(4)` (vslot `+0x148`; bit 4 is ours' `mask::CIVILIAN`, `1 << 2`), or else
  `is(GENERAL)` (`0x36`) or `is(SUPPLYWAGON)` (`0x3f`). An air type (`domain` `+0x218` 2) must also be
  `is(HELICOPTER)` (`0x136`). A sea type (`domain` 1) is walked by a single pick and never added by `param_1`.
  **A single pick takes only a unit whose `group` (`UnitData +0x80`, the type record's name) is −1**: it clears
  the selection, adds the unit, and with `param_3` moves the camera to `GroupData::get_loc`.
- **A group is taken** (index `i` of the player's `0..0x2e`) when its record has members and
  `GroupData::member(leader, who, 1)` is 0 (the leader's slot is open and listed; inline in the second walk, the same
  three tests). Then `Groups::copy_group@006fa690` copies it into a local `Group`. Its `id` is set to the record's
  (`+0x4`), and `Group::normalize@00711540` prunes it. The copy's `priority` (`+0x30`) is 0 from `Group::clear`, and
  `copy_group` does not copy it, so a member stays only when it is open and its `+0x80` names the index
  (`docs/GROUPS.md` §4.3, ours' `Sim::seat_normalize`). The group is taken when `GroupData::count(COUNT_MILITARY)` of
  the copy is not 0. **The selection is that normalized copy**: `SelectGroups::copy_group` at `0x720717` is handed
  EDX `ebp−0x9f4`, the local `Group`, and not the record. `COUNT_MILITARY` (`GroupData::count@00711720`) is the walk's
  first test without the captain, air and sea tests.
- **The order.** A single pick (`local_c` 0) whose leader is a unit with `group` ≥ 0, in a selection of units,
  walks three ways in turn. First, the groups from the leader's own index to `0x2e`. Second, the units from the first
  (`local_24` −1). Third, the groups before the leader's (`local_20`). Otherwise the walk is: the units after
  `local_24`; then, on a single pick, every group (`local_20` is `0x2e`); then the units up to `local_24`.
  `param_1` clears the selection first and adds every walked unit but a sea one, in that order, with no camera. Its
  tail is the leader's select sound.

Built as `playfeel::MILITARY_CYCLES`, `military_cycle_mode`, `military_of` (the three type tests, off the type's
`combat` profile and `Sim::unit_cycle_is`) and `cycle_military`. It is run by `App::military_cycle` (`,` is `0xbc`,
or'd with the held modifiers by `App::map_key`) through `App::take_cycled`, with `Sim::pool_list` as each index's
record.

### 57.3 The tests, and their red

- `playfeel::tests::the_military_cycle_walks_as_the_original_s` (no install) checks the three modes. It also covers
  the single pick past a grouped unit to an ungrouped one and to a ship, a follower and a civilian left out, the
  groups after the units, and a group's normalized copy (a record listing a unit whose `+0x80` names none is
  empty). It covers the leader's group skipped and the next group taken, the units after the groups, the groups
  before the leader's taken last, a building's start, another player's selection, and every without the ship.
- `driven::the_military_cycle_runs_in_the_window` uses the harness game through the window's key path. Three of
  slot 0's units are made two of an armed land type and a general, after asserting that none of slot 0's units is
  military or a hero. The second and third are moved by one right click, which pushes their group through the
  game's own order path. One frame later, both name one index and its `pool_list` lists the two. Then: `,` from
  the first is the group's record, with the camera on its first; ctrl `,` from the group's member is the first, the
  camera still; shift `,` is every one from after the leader; alt `,` changes nothing. Ctrl `/` on nothing is the
  general's group (57.1).
- The keys test counts the three: `keys: 76 of 403`.

The mutations and their reds are in the journal (`docs/journal/2026-12-17-item-5338.md`).

### 57.4 Ours, not the original's

- The camera goes to the pick's first member (ours' leader, §49.4), not to `GroupData::get_loc`. That is the
  original group's `find_leader` position, or its formation origin when near. There is no zoom (`param_2`), sound or
  ping.
- The level's clock is the window's wall clock (§49).

### 57.5 Confidence, and what is not established

- **Backed by the executable's bytes**: the three entries' keys and options (the keys test), and the two copies'
  arguments (the listing at `0x7161f1` and `0x720701`). **One reading**: the rest of the walk.
- A unit's "open" slot is ours' `alive()`. The original's `flags & 1` admits an open slot past its hits (item 5330's
  four readers), and the walk, the member test and `normalize` all read it.
- A building's object number never sits in a unit record here. A building group (`GroupData::buildings`) is
  `pool_list`'s empty list, so `,` never takes one. The original's `normalize` keeps a building member through slot
  `+0x20`, which is not read.
- With an empty selection, the leader is object 0. The original reads `units[who][0] +0x80` even when slot 0 is a
  building (the City), and what a `BuildingData` holds there is not read. Ours takes the group half only when
  object 0 is a unit.
- **No test builds a stale seat.** That `pool_group` and `,` do not read one rests on `Sim::pool_list` being the
  index's record, which the `GROUPDATA` diff holds; the client's tests hold only that the window asks it.
- **Not played**: no capture presses `,`.

## 58. The unanswered keys by option, and the train keys built (item 5341, `docs/PLAY.md` P21)

A lister of the 327 bound entries no test answered, each under the option it reaches, read from the install at
test time. Then the train branch of the queue-up arm is built. **P21 moves 76 → 104 of 403** (`ORIGINAL_KEYS`
re-pinned): the 28 `OPTION_TRAIN` entries the client did not answer. **`crates/sim` is not touched.**

### 58.1 The lister

`play::keys::the_unanswered_entries_by_the_option_each_reaches` reads the four tables as the keys test does
(§47.5). It also reads each entry's name and each option's name, so the print is the table:

- **The entry's name** (`play::keys::entry_names`): `KeyMap::keymap_strings`' dynamic initializer
  (`??__E?keymap_strings@KeyMap@@2PAVString@@A@@YAXXZ`, `0x4062e0`) stores each entry's wide string with
  `mov [abs], imm32` (`C7 05`) into `keymap_strings + entry · sizeof(String)`. It is scanned from its address in
  the linker map to the map's next function, with `sizeof(String)` (`0x14`) read from the PDB. 382 of the 461
  entries read; the rest are stored another way and print `?`.
- **The option's name**: `OptionIndex`'s enumerators from the PDB (`rondata::pdb::Types::enumerators`, new; it
  reads an `LF_ENUM`'s field list of `LF_ENUMERATE`).

The groups at the first act, the five largest of 47: no option (−1) 114, the `SYSTEM_*` debug keys and the
message keys, which `Console::exec_keymap@007c2ce0` answers by entry number; `OPTION_RESEARCH` (48) 40;
`OPTION_TRAIN` (47) 28; `OPTION_BUILD` (0) 15; `OPTION_SPELL` (4) 13; then `OPTION_BUILD_MILITARY` 11,
`_STANCE` and `_FORM` 6 each, `_BUY`, `_SELL` and `_TOGGLE_HELP` 4 each, and 36 more of one or two. The pin,
`UNANSWERED`, holds the five largest groups and the total. After this item they are −1 114, research 40, build 15,
spell 13, build military 11, with 299 in all.

### 58.2 The handler, read

Every entry with an option reaches `Options::exec@007188c0` through `exec_keymap`'s default arm. The object it
hands is not the entry's param but `LeaderData::get_key_type@006d6ac0(console's leader, option, param)`.
Options 47, 48 and 50 share one arm of `exec`: `GroupOut::issue_queue_up(selection, object, n)` and a flash, with
`n` 5 for 47 with shift held, else 1. So train and research are one handler, the 68 entries split by
`get_key_type`'s branch:

- **A unit type (`0x32..=0x19d`) under option 47**: `current_upgrade(get_graft(param))`, the nation's variant of
  the line at the newest it has. This is the 28 entries built here, and the three of §41.
- **A unit type under option 48** (the ctrl `_UPGRADE` entries): the first of the panel's `Options` list with option
  48 whose type passes the unit type's vslot `+0x60` with `(param, 0)`, else −1. Not built: the vslot is not named.
- **A tech type (`0x220..=0x274`) under 48**: age, epoch and line branches through vslots `+0x34`, `+0x38` and `+0x2c`,
  a walk of eight types for a tech not had, and a `WEALTH` offset. Not built.
- **A building type (`0x19e..0x21f`)**: `current_upgrade(param)`; for `OPTION_BUILD`, not built.

### 58.3 What is built

- **`input::TYPED_TRAINS`**: the 28 rows `(key, building type, unit)`, in enum order. Their entries are
  `play::keys::TYPED_TRAIN_ENTRIES`, each row's key, type, option and param checked against the install by the keys
  test.
- **The walk**: a key on a building selection takes the first row, `TRAIN_KEYS` then `TYPED_TRAINS`, on that key
  whose type the selection holds. This is `KeyMap::lookup`'s first match in enum order. Every `TRAIN_KEYS` entry
  sharing a key with a typed row comes before it in the enum (V 273 before 282 and 351, G 283 before 294 and 333,
  W 184 before 304). Before this item, V at a University matched the city's row, failed its type, and answered
  nothing.
- **`input::trained_as`**: the train branch, `current_upgrade(get_graft(·))` of the player's tree. A unit's
  `TypeIndex` goes to its tree id through `unit_types[ti − 50].tree` and back by the same field. It also runs for
  `TRAIN_KEYS`' two unit rows, which answers §41.4's question: a later age's G queues the line's newest. A game
  with no sim queues the param.
- **Not on the menu**: `hud::menu` draws a button per `TRAIN_KEYS` row; the typed rows are keys only.

### 58.4 The tests, and their red

- `input::tests::the_original_s_train_keys_are_typed` (no sim): each typed row queues its param at its building
  and nothing at a Library. A key two buildings bind takes the selection's: H is 132 at a Barracks and 227 at a
  Stable; V is 52 at a University and 50 at a city.
- `input::tests::a_train_key_queues_the_nation_s_unit_at_its_newest` (the script's lobby, the sim in the view): at
  the start, slot 0's Stable A queues 191 (param 187) and slot 1's Airbase B queues 307 (param 304), each its
  nation's variant; slot 0's Barracks G queues 82. With every type owned, G queues 104, a member of 82's line as
  the tree's `JUMP` and `upgrade` links walk it.
- The keys test counts the 28: `keys: 104 of 403`.

| # | mutation | red |
|---|---|---|
| 1 | the typed table not walked | `v at 420`: `left: None`, `right: Some(QueueUp { unit: 52, num: 1 })`; the lobby test panics at its first key |
| 2 | `trained_as` returns the param | `the nation's variant`: `left: Some(187)`, `right: Some(191)` |
| 3 | the typed entries dropped from `answered()` | keys: `left: (76, 403)`, `right: (104, 403)`; the lister's pin too |
| 4 | entry 285's key as J | `entry 285: the client answers 0x4a, the original binds 0x48`; the typed test at H on a Barracks |

### 58.5 Ours, not the original's

- Shift with a train key queues one. The original's arm queues five for 47 with shift held. Its lookup matches the
  whole key, so a shifted letter reaches another entry or none, and ours reads the typed character (a shifted
  letter is a capital, which no row binds).
- The selection's building type is matched by index (§41.4), not through `get_graft`.

### 58.6 Confidence, and what is not established

- **Backed by the executable's bytes**: the 28 entries' keys, types, options and params (the keys test), and every
  name the lister prints.
- **One reading**: `exec_keymap`'s hand-off through `get_key_type`, the shared queue-up arm, and the train branch.
  The tree functions `trained_as` calls are the sim's, and the sim's diffs hold them.
- **Not established**: ~~the research branches~~ (built, §61) and ~~the build branch (58.2)~~ (built, §63). Whether `n` 5 is reached from a key at
  all. A train key on a selection that holds two buildings of one key's types is ours' first row in enum order,
  which is the reading of `lookup` and is not driven.
- **Not played**: no capture presses a train key.

## 59. A group's voice: the original's `find_leader` (item 5342, `docs/PLAY.md` P28)

An order a group answers plays the acknowledgment of one member: `GroupData::play_sound@0070d060` takes
`list[0]` for a building group and `GroupData::find_leader@0070ccb0` otherwise, and plays that member's sound
through `SubObjectData::play_sound_nonlocal@00662600` when its slot is open. **P28 moves open → held, `Play:` 26 →
27 of 28** (`play::PLAY_ROWS` re-pinned). **`crates/sim` is not touched.**

### 59.1 The walk, read

`find_leader` walks `list` twice. A member passes on three virtual calls on `objects[who][o]`. Each slot is named by
`Unit::vftable@00b417d0` in `vtables.txt`, and each body is one line:

| slot | name | body | ours |
|---|---|---|---|
| `+0x8` | `SubObjectData::is_active@0046cda0` | `flags & 1` | `Unit::alive()` in the sim's walk (59.5) |
| `+0xe8` | `UnitData::is_captain@0046ceb0` | `o_up < 0` | `Unit::captain` |
| `+0xbc`, first pass only | `UnitData::is_on_map@0046ce30` | `inside_up`'s sign bit | `Unit::on_map` |

The key is `FormData::type_cat@0072dfc0` of the member's type, with the walk's `who`. The winner test is `local_8 < 0
|| cat < best`, so the first member that passes leads and only a strictly lower key displaces it. The second pass
runs only when the first found nobody, and a walk that finds nobody twice returns −1, which plays nothing. Nothing in
the walk reads a type's speed or a unit's hit points.

That walk is already ours: `Sim::group_find_leader` (`docs/GROUPS.md` §4.4), built for `Form::compute` and read by
the attack and formation views. The client kept a second copy, `audio::group_leader_unit_ty`, which skipped a type
with `moves <= 0` on its first pass and a unit at `health <= 0` on both. It asked neither `is_captain` nor
`is_on_map`, and it keyed every type as a human's. It now builds a stack `Group` (`Group::stack`) from the order's
object numbers and asks `Sim::group_find_leader`. Each number is `objects[who][o]`: the newest unit given it, alive
or not, which is `Sim::object_holding`'s answer between ticks. The walk, not the lookup, decides who is active.

### 59.2 The test, and its red

`audio::tests::a_group_answers_in_the_voice_of_the_leader_the_original_picks` (no install) uses four synthetic
types: a commander (`FORM_CAT_COMMAND`), a swordsman that does not move and a spearman (both `FORM_CAT_FOOT`), and a
citizen (`FORM_CAT_CIVILIAN`). The keys are asserted first. Each group below is one order, and the test checks the
file the recording player was handed:

- a garrisoned spearman beside a commander on the map: the commander;
- a spearman figure under a captain (`captain` false, `o_up` set) beside the captain: the captain;
- the swordsman that does not move beside a citizen: the swordsman;
- every member garrisoned: the second pass, the spearman;
- a dead spearman beside a citizen: the citizen;
- a tie on the key, either way round: the first.

Against the old copy, the first case was red:

```
a garrisoned member beside one on the map: expected commander_move.wav, got "-v\t0.75\t…/wavs/spear_move.wav"
```

### 59.3 P24's test, mended

The reader of `neon/client-audio` found two faults in P24's test,
`a_unit_answers_in_its_own_voice_and_a_fight_is_heard`. It indexed the played lines before checking how many there
were, and no test ran the engine's second death path, a `sim.combat.deaths` record with no hit beside it
(`Objects::kill_guy@00659410` for a unit closed by attrition or a disband). Each line is now read through
`nth_line`, which names the sound it expected when the log falls short. Both halves, the install's and the synthetic
one, push a death record for a unit no hit killed. They hear its `DEATH` once, and a second poll plays nothing. With
the deaths loop switched off, the synthetic half is red on the length and not on an index:

```
a death no hit reports: expected at least 4 played sounds, got 3 ([… horse_move.wav, … sword_hit.wav, … die.wav])
```

### 59.4 Ours, not the original's

- The voice is chosen when the window mints the order, from the sim as it stands then. The original plays it from
  the console's handlers (`Console::execute_at_cursor`, `Options::exec`, …); whether a frame can pass between the
  two in either is not read.
- An order whose `Group` names no members repeats the last group's members (`AudioEngine::last_group`), unchanged by
  this item.

### 59.5 Confidence, and what is not established

- **One reading, at the address**: the three predicates and the walk, which the pass of 2026-12-17, fourth, had read
  at the same address (`docs/FORMATS.md`, the sound tables). No diff reaches a voice; the original writes no record
  of the sound it played.
- ~~**`is_active` is `flags & 1`, and the sim's walk asks `alive()`**~~ (the walk asks `open()` since item 5401; §89 runs it): an open slot past its hits passes the original's
  walk and fails ours (item 5330's four readers; §57.5 says the same of the military cycle). Mending it touches
  `crates/sim`, where `group_find_leader` also leads a formation, so it is parked (5342a).
- **No throttle.** `SoundType::play@009805b0` picks a file with `Random::get` and calls `SoundRef::play@0097fb30`. That
  function sets the volume and calls the buffer's vslot `+0x10` with the ref's `priority`, one buffer a file. What
  that call does with a buffer already sounding, and so whether a large fight is one hit at a time, is not read
  (5342b). Ours starts one `afplay` a sound and cuts at eight.
- ~~**Not played**: no capture puts a mixed group's voice beside the original's.~~ The original's `play_sound` names
  the speaker on run1164's packet, and ours agrees on 28 of 28 (§89, item 5438).

## 60. Which object a left click picks: the figures' bounding spheres (item 5345, `docs/CLIENT_FIDELITY.md` F05)

Until this item a left press selected the issuing slot's object whose projected anchor lay nearest the pixel, within
`PICK_RADIUS` (24 px). The original does not test a radius on the screen. It scores each drawn figure along the
pixel's line of sight against the bounding volumes its graphic piece declares in the XML. This section reads that
test, holds it with two tests that the anchor pick fails, and builds it for figures whose piece declares a sphere.

### 60.1 The test, read

From the decompile, with the listing where the decompiler loses a float:

- **The click.** `Console::on_left_up@007cde90` sends a click to `Console::left_click@007c3bc0`. That function calls
  `find_cam_vec@007c63a0` at the release pixel and sets the pick pixel to the midpoint of the press and the release
  (`select_x2 = select_x + select_x2 >> 1`). It walks the drawn objects (the render tree, then the unit list) and keeps
  the least score below `__real_47c35000` (`0xb69758`, 100000.0, read from the PE). The comparison is strict
  (`fVar30 < fStack_50`), so on a tie the first object in the walk wins.
- **A unit.** `UnitOut::distance_to_bounding_volume@00608c00` returns the least of its figures' scores (`minss`,
  listing `608df3`) over `0xb5` figures. Before the loop it applies the alive/drawn vslots (`+8`, `+0xbc`) and a
  detection gate for another slot's hidden units.
- **A figure.** `GuyOut::distance_to_bounding_volume@005dbe30` builds a `GraphicChad` from the figure's point and its
  angle (+180). It asks the piece's `RData` packet `0x14`, a `BoundingVolumePacket`, with scale 1.0.
- **The packet keeps the last hit, not the least.** `BoundingVolumePacket::distance_to_bounding_volume@00918b20`
  calls each volume's vslot `+4`. It overwrites its result with any answer below 100000.0 (`comiss` and `jbe`,
  listing `918bac`–`918bb6`). Its `internal_scale` is the 1.0 written by `BoundingVolumePacket::BoundingVolumePacket
  @004ad650` and has no other writer in the export.
- **A sphere.** `BoundingSphere::distance@00545630` takes the line's distance from the sphere's centre (the figure's
  point plus the offset, not turned by the facing) as `|(c − p) × v|`. Past the radius it returns a miss. Below half
  the radius it halves the distance (the caller's `0.5, 0.5`).
- **A box.** `BoundingBox::distance@005440e0` first tests the same distance against the box's bounding radius. It then
  projects the box's corners (turned by −angle, scaled by the three widths) to the screen. If the pick pixel falls
  inside any projected face, it returns that distance. Otherwise it returns a miss.
- **The volumes are XML.** `GraphicPieces::init_bounding_volumes@00904380` reads each `<UNIT>`'s `<BOUNDINGVOLUMES>`:
  every `<SPHERE x y z rad>`, then every `<BOX x y z x_width y_width z_width>`. Each attribute is
  `get_attrib_num(…, -1)` times 3 (`lea (%eax,%eax,2)`, listing `90463f`–`904696`). The machine gunner's
  `<SPHERE x="5" y="0" z="30" rad="55"/>` is a centre (15, 0, 90) world units from the figure and a radius of 165.
- **Buildings** take `WallOut::distance_to_bounding_volume@0063dab0` (the render tree's vslot `+0x1c` arm). Resources
  take `GoodOut`'s, items `ItemOut`'s. None of these was read here.

So the original tests a volume in world units, not a radius in pixels. On the screen its reach grows and shrinks with
the zoom. On overlap, the figure whose sphere centre the sight passes nearest wins, and that figure's score is
halved when the sight passes inside half its radius.

### 60.2 The tests, and their red

The data test is `rondata::artdata::tests::a_unit_entrys_bounding_volumes_are_read`. On the install, the gunner's
entry carries exactly that one sphere. Of the 1,441 unit entries, 767 carry a sphere, 213 a box, none both, and 461
neither (`UNIT_VOLUMES`, seen red on a zero pin).

The pick tests are in `client::input::tests`. Each one also presses with the volumes emptied, which is the anchor
pick every press took before this item, and asserts that it answers differently. That is the red on ours, kept
inside the test:

- `a_press_picks_the_sphere_the_sight_passes_nearest`: two overlapping gunners at zooms 1 and 2. The pointer is on
  B's sphere centre. A stands on the ground under that same pixel, so A's anchor is the pixel and B's lies 18 px
  (zoom 1) or 35 px (zoom 2) below it. The anchor pick takes A. The spheres take B.
- `the_pick_reaches_the_sphere_at_every_zoom`: one gunner, pressed along the screen's horizontal from its centre.
  Zoomed out (`parallel_distance × 2`), a press 180 units away (past 165) lies inside 24 px of the anchor: the anchor
  pick took it and the sphere misses. Zoomed in (`/ 2`), a press 150 units away (inside) lies about 66 px out: the
  anchor pick missed it and the sphere takes it.

Measured on the pinned camera: about 0.11, 0.22 and 0.44 px per world unit at the three zooms. The sight rises at
30° (`View::sight`'s direction z is 0.5).

### 60.3 What is built, and ours

- `artdata::Volume` and `UnitArt::volumes` hold the XML. `World::volumes` keys them by piece, and the window copies
  them to `Input::volumes`.
- `View::sight` is the line of sight through a pixel: our projection's inverse solved at heights 0 and 1000.
- `figure_score` and `unit_score` follow §60.1 for spheres: the centre offset ×3 and unturned, the halving inside
  half the radius, the last hit in a packet, and the least over a unit's figures.
- `press_select` takes the least-scored of the slot's units that carry a sphere. Failing one, it takes the anchor
  pick over the slot's buildings and its units that carry no sphere.

**Ours, not the original's:**

- The sight is our matrix's own line. ~~`find_cam_vec` builds the original's from the near plane, and whether its
  vector has unit length was not settled.~~ Its vector is unit length and the same for every pixel: §62.1.
- The pick pixel is the press, not the midpoint of the press and the release. They are equal for a click, which
  moves at most 20 px (§3 of `CLIENT_FIDELITY.md`).
- ~~A box is not scored. A unit whose piece declares only boxes (213 entries), every building, and a resource keep the
  24 px anchor pick.~~ Boxes and buildings are scored: §62. A resource is still not a candidate (§62.3).
- ~~Scored units win over anchored objects outright.~~ Units and buildings are compared in one score (§62.3). An
  object that declares no volume still loses to any scored one.
- A tie goes to the lower object id, not to the first object in the walk.
- Only the issuing slot's objects are candidates, as before. The original's walk takes any slot's object that is
  seen (with a condition on later candidates' owner, read but not ported).
- The alive/drawn vslots and the detection gate are not applied. Every scene unit of the slot is a candidate.

### 60.4 Confidence, and what is not established

The formula rests on one reading, not a blind second. The four places the decompile loses a float (the radius ×3,
the packet's last hit, the unit's least, the miss value) were each settled from the listing or the PE. No diff backs
the pick. No capture or packet holds the original's pick over two figures, and F05 stays **Divergent** until one does
and the box and building arms are built.

Not established:

- ~~the length of `find_cam_vec`'s vector, and whether the original's sight under the parallel camera is
  parallel;~~ settled from the listing: §62.1;
- ~~`BoundingBox`'s corner and face tables (`box_verts`, `box_faces`), and `WallOut`, `GoodOut` and `ItemOut`'s
  scorers;~~ read: §62.1;
- the walk's order; ~~and the owner condition on later candidates (`iStack_54 < 0 ||` the selection group's byte)~~ (§91.2: the select group's `who` byte, run on the packet);
- the figure's point as `GuyOut` reads it (the decompile's three `_padding_` fields): assumed to be the `FigureScene`
  point at its own `z`.

## 61. The research keys: `get_key_type`'s two research branches (item 5347, `docs/PLAY.md` P21)

The 40 `OPTION_RESEARCH` entries of the default map are built and wired through the window's key path.
**P21 moves 104 → 144 of 403** (`ORIGINAL_KEYS` re-pinned); the lister's groups are −1 114, build 15, spell 13,
build military 11, stance 6, with 259 in all (`UNANSWERED`). **`crates/sim` is not touched.**

### 61.1 The vslots, named by the type record

`LeaderData::get_key_type@006d6ac0` calls its predicates through vslots. The PDB's `TypeData` field list
(`LF_ONEMETHOD`, `vftable offset`) names them: 40 `is_tech_type`, 44 (`+0x2c`) `is_gov_type`, 52 (`+0x34`)
`is_age_type`, 56 (`+0x38`) `is_epoch_type`, 64 (`+0x40`) `is_plain_tech_type`, 96 (`+0x60`) `is`.
`TechTypeData` and `TechType` override none of the five; `ObjectTypeData` overrides `is` (offset −1, an
override), `ObjectTypeData::is@0065f7d0`, which the sim's `TechTree::is` twins. Each predicate is a `TypeIndex`
range: an age `0x220..=0x226`, an epoch `0x227..=0x242`, a government `0x26f..=0x274`, a plain tech a tech that is
neither. `vtables.txt` prints the same slots on `TypeData::vftable@00b43e48`; it has no vtable for a unit type,
so the type record settles `+0x60`.

### 61.2 The branches, read

The listing settles the two registers the decompile garbles (`6d6c6c..6d6c9c`) and the two enum constants it
uses as numbers (`NUM_ITEMTYPES` 1, `WEALTH` 2, from `enums/TypeIndex.txt`). With option 48:

- **A unit type**: the first of `MiscAccess::options` (`0xc06204`, stride `0x14`, option at `+0`, type at `+4`)
  with option 48 whose type is a unit type and `unittypes[type]->is(param, 0)`; else −1.
  `GroupOut::issue_queue_up@00708c90` returns on `TYPE_NONE` and issues nothing.
- **An age**: `min(0x220 + ages, 0x226)`, `ages` the leader's (`+0xdc`, xored with `0x62766`).
- **An epoch**: `cat` is the tech's `+0x14`, `level` the leader's `epoch[cat]` (`+0xe8 + 4·cat`, xored with
  `0x63187`). While `level < 7` the answer is `get_epoch_base@006d6ff0(cat) + level`: military (0) `0x23c`,
  civic (1) `0x235`, commerce (2) `0x22e`, science (3) `0x227`. Otherwise it is `0x243 + cat`, the line's final.
- **A government**: the param when `type_avail(t, 1)` and not `has_tech`, else `t + 2` on the same test, else
  `t + 4`.
- **Any other tech**: of `t .. t + 7`, the first below `0x275` that is a plain tech the leader does not have and
  either is `t` or has `t` in its prerequisite closure (`TechType::is_ultimate_preq@0066c410(techtypes[t], x)`,
  the sim's `is_ultimate_preq(t, x)`); else `t`.

### 61.3 What is built

- **`input::TYPED_RESEARCHES`**: the 40 rows `(key, ctrl, building type, param)`, in enum order. Their entries
  are `input::TYPED_RESEARCH_ENTRIES`, and the keys test checks each row's key, type, option and param against
  the install. The train entries moved beside them (`TRAIN_ENTRIES`, `TYPED_TRAIN_ENTRIES`, which `play::keys`
  re-exports) because the window walks all three by entry.
- **The walk, `input::typed_rows`**: every typed row merged in enum order. A key on a building selection takes
  the first row on the whole key, ctrl included, whose type the selection holds. Alt matches no typed row. So
  ctrl G at a Barracks is entry 284's upgrade and never 283's Slingers, which it trained before this item. At a
  University and a Barracks together, A is 281's research; at a Granary and a Barracks, 287's train.
- **`input::key_type`**: the client's twin of `get_key_type` for options 47 and 48. Under 47 a unit type goes to
  `trained_as` (§58). Under 48 a unit type takes the panel walk over `Input::panel`'s buttons, and a tech goes to
  `input::researched_as`, the four arms of 61.2. An answer below 0 mints nothing. A tech's tree id is the first
  tech's id plus `ti − 0x220`, the client's `tree_id` and the harness's `group_queue_up` map.
- **`main.rs`**: with ctrl held, a character key goes out as winit's `key_without_modifiers`, so ctrl G is `g`
  and not a control character.

### 61.4 The tests, and their red

- `input::tests::the_original_s_research_keys_are_typed` (the lobby's building record, no sim): Q at a Library
  queues 544 (red first: `left: None`). Each tech row queues its param at its building. Each unit row answers
  nothing, because the static panel offers no research. Ctrl G at a Barracks answers nothing, and plain G there
  is still 82. Ctrl Q at a Library answers nothing, and plain Q at a Granary is entry 193's `Buildmask`. The
  enum order holds across tables.
- `input::tests::a_research_key_queues_get_key_type_s_answer` (the script's lobby, the sim in the view, the
  install's roster):
  - At the start: Q 0x220, E 0x235, T 0x227, Granary A 612, ctrl G 83 and ctrl H 133 (the panel's greyed research
    of each line's next), Senate A 627 and B 628.
  - With `ages` 3, civic level 2 and Agriculture had: Q 0x223, E 0x237, T 0x227, Granary A 613.
  - With `ages` 9 and civic level 7: Q 0x226, E 0x244.
  - With every tech below `0x26f` had: Senate A 623, B 624, Granary A 612. With Empire had as well: A 625, B 626.
- The keys test counts the 40: `keys: 144 of 403`.

| # | mutation | red |
|---|---|---|
| 1 | the research rows not walked (`take(0)`) | Q at a Library: `left: None`, `right: Some(QueueUp { unit: 544, num: 1 })`; the lobby test at its first Q, `left: None` |
| 2 | `typed_rows` not sorted by entry | University and Barracks, A: `left: Some(QueueUp { unit: 170, .. })`, `right: … 615` |
| 3 | ctrl not matched | ctrl G at a Barracks: `left: Some(QueueUp { unit: 82, .. })`; the lobby test `left: Some(82)`, `right: Some(83)` |
| 4 | the civic base as commerce's (`0x22e`) | `City-State`: `left: Some(558)`, `right: Some(565)` |
| 5 | the government's step 1, not `WEALTH` 2 | `Monarchy`: `left: Some(627)`, `right: Some(625)` |
| 6 | the panel walk by equality, not `is` | `the Slingers' next`: `left: None`, `right: Some(83)` |

### 61.5 Ours, not the original's

- The panel the `_UPGRADE` walk reads is `Input::panel`'s: the first of the slot's own buildings in the selection,
  with its buttons sorted by type. The original's `MiscAccess::options` is in its add order. The unit loop adds
  in `TypeIndex` order, so the unit buttons the walk reads stand in the same order.
- Alt with a typed key answers nothing. The original's whole-key match agrees (`0x40000` is on no typed entry),
  but no capture presses one.

### 61.6 Confidence, and what is not established

- **Backed by the executable's bytes**: the 40 entries' keys, types, options and params (the keys test), and the
  vslot names (the PDB's type record).
- **One reading**: the four tech arms and the panel walk (61.2), with the listing for the epoch arm's registers.
  The sim's `has_tech`, `type_avail`, `is` and `is_ultimate_preq` are the twins the sim's diffs hold.
- **Not established**: `issue_queue_up`'s own refusals, `can_pay_cost` (`+0x84`) and `researching`, are not
  modelled on the client for any key (parked 5347a). ~~The building arm of `get_key_type` (`current_upgrade` of a
  building type) is not built; only `OPTION_BUILD`'s entries reach it.~~ Built, §63.
- **Not played**: no capture presses a research key.

## 62. Which object a left click picks: boxes and buildings (item 5349, `docs/CLIENT_FIDELITY.md` F05)

§60 scored a unit's spheres. This section reads the box, the building, the good and the item scorers, and settles
`find_cam_vec`'s vector. It builds the box for units and buildings, and compares units and buildings in one score.

### 62.1 The read

From the decompile, with the listing or the PE wherever the decompiler loses a float:

- **The sight.** `Console::find_cam_vec@007c63a0` turns two camera-space points, `(sx·x_tan·d, sy·y_tan·d, 0)` and
  the same `(x, y)` at `z = 100.0`, through the camera. Their difference is the camera's axis for every pixel, so
  the sight under the parallel camera is parallel. It then normalises: `sqrt` of the squared length, `1/` it, and
  times each component (listing `7c65e7`–`7c661e`). So the vector has unit length, and §60.1's distance is a
  distance. Its `y` divides by `scaled_screen_ys`, where `world_to_screen` multiplies by `scaled_screen_ys ×
  natural_ratio`. The two agree while `natural_ratio` is 1.
- **The packet's arguments.** `BoundingVolumePacket::distance_to_bounding_volume@00918b20` hands each volume the
  chad's point, its angle (`xmm2`, saved at `918b35`), the sight, the pick pixel, the scale, and the caller's
  trailing pair (listing `918b5a`–`918b9a`).
- **A box.** `BoundingBox::distance@005440e0` takes the sight's distance from the centre (`point + at × scale`,
  not turned). It misses when that distance is past `radius`, which `BoundingBox::init@00543e50` writes as
  `√Σ(w/2)²`. It then turns the corners. `init` appends them once (`box_verts`): `x`, `y` and `z` each in `{−½, +½}`
  times the widths, `z` fastest, so corner `i` is `(i>>2&1, i>>1&1, i&1)`. It then adds twelve faces (`box_faces`):
  `0 1 3`, `0 3 2`, `4 5 1`, `4 1 0`, `6 7 5`, `6 5 4`, `2 3 7`, `2 7 6`, `3 1 5`, `3 5 7`, `0 2 6`, `0 6 4`.
  `Transform::rotate_z(-(int)angle)` builds a quaternion through `Quat<float>::set@00420c70` (`w = cos(a/2)`
  at `+0xc`, listing `420cb6`–`420cfc`). `set` brings a negative `a` to `359 − (−a mod 360)` (listing
  `420c7e`–`420c8f`). That is one short of the circle: −90 becomes 269. The decompile's expanded vertex transform
  takes `(x, y)` to `(x cos a + y sin a, −x sin a + y cos a)`. Each corner, offset by the centre, is projected
  with `to_screen_matrix` unrounded. The pick pixel is solved in each face as `s·e1 + t·e2`. It is a hit when
  `s ≥ 0`, `t ≥ 0` and `s + t ≤ 1`, and the hit returns the centre distance, never halved.
- **The trailing pair** is `BoundingSphere::distance@00545630`'s `(param_8, param_9)`: inside `radius × param_8`,
  the distance times `param_9`. `left_click` passes `0.5, 0.5` for a unit and `0.0, 0.0` for a herd. A wall, a
  good and an item pass `0.0, 0.0` (`WallOut` listing `63dc08`–`63dc18`). So only a player unit's sphere is halved.
- **A building.** `WallOut::distance_to_bounding_volume@0063dab0` scores the point `(+0x10, +0x14, +0xc)` at angle
  0. It returns a miss (100000.0, `63dae9` and `63dc33`) when the building is off screen or its piece has no
  packet. While the building is not active, or `is_force_construction`, it uses
  `GraphicPieces::get_construct_gpiece@00907840`'s piece. The `<BUILD>`s carry boxes only: 909 pieces carry
  1,828 of them and none carries a sphere (`BUILD_VOLUMES`). The construction entries declare no volumes.
  `GraphicPieces::init_construct_data@008ee2e0` gives each one a synthesised box instead. It sits 25.0 over the
  point (`8ee9ca`) and is 50.0 high (`0xb6967c`). Slot `i` is `(i+1) × 192.0` on both sides (`0xb696c4`), except
  slot 8 (960 × 1728), slot 9 (768 × 768) and slot 10 (576 × 1152), read from the PE (listing `8ee507`–`8ee57c`).
- **A good.** `GoodOut::distance_to_bounding_volume@0066dcf0` returns a miss for a herd type. Otherwise it scores
  the good's point at angle 270 against piece `first_good_piece + type`. `effects_graphics.xml`'s `<GOOD>`s each
  declare one sphere of radius 120, and Knowledge declares none. **An item**
  (`ItemOut::distance_to_bounding_volume@006773e0`) does the same at angle 270, with its height read from the
  terrain (`TerrainOut::find_data_z`).
- **The walk** (`Console::left_click@007c3bc0`). First the render tree: a unit (vslot `+0x1c` zero) through
  `UnitOut` with `0.5, 0.5`, and a building through `WallOut`. Then the unit list. Both keep the least score
  below the miss. The goods come next, then the herds (slot 8, `0.0, 0.0`, only units with a herd record), then
  the items, each against the same best. These run only when no ctrl, alt or shift is held and the selection group
  is empty, which a plain click has just made it. A good of type 5 is skipped once the best is an object of type
  `0x1a5` or `0x1a6`.

### 62.2 The tests, and their red

- `rondata::artdata::tests::a_building_pieces_bounding_volumes_are_read`: the age-0 Default village's first box as
  written, and the counts `BUILD_VOLUMES` `(909, 0, 1828)`, red first on a zero pin.
- `client::input::tests::a_press_picks_a_building_by_its_box`: a building whose piece has one box, 90 × 90 × 360
  world units. It runs at zooms ½, 1 and 2, and each arm also presses with no volumes, which is the anchor pick
  this item replaces. A press on the box's upper part (300 units up, 29, 58 and 116 px over the anchor) takes the
  building; the anchor pick missed it. Zoomed out (½ and 1), a press 20 px beside the anchor lies outside the box
  and takes nothing; the anchor pick took it. Zoomed in, the box is ±28 px wide and that press is inside, which
  went red on the test's own geometry first. Unfinished, the same building takes construction slot 0's box: the
  upper press misses it, and a press on the anchor takes it. The test also pins `box_turn` at 0, 90, 180, 270 and
  −90: 0, 269, 179, 89, 90.

### 62.3 What is built, and ours

- `artdata::build_volumes` reads every building piece's `<BUILD>` volumes. `World::build_volumes` holds them and
  the window copies them to `Input::build_volumes`. On every press, the window gives `Input::set_buildings` each
  building's `BuildKey` from `World::placed_buildings`: its piece while active, its foundation slot while not.
- `View::project` projects without rounding. `box_score`, `box_turn`, `construction_box`, `packet_score`,
  `figure_score` (now with boxes, at the facing + 180) and `building_score` follow §62.1.
- `press_select` compares the slot's scored units and keyed buildings in one score. The 213 box-only unit entries
  are now scored.

**Ours, not the original's:**

- A building whose piece declares no volume, and an unfinished farm (no foundation slot), keep the anchor pick.
  By the reading the original returns a miss for both. An object that declares no volume loses to any scored one.
- Goods, herds and items are not candidates. The client has no selection for a resource, so this is a missing
  path, not a scorer.
- ~~`is_force_construction`~~ (built, §112.8) and `WallOut`'s `is_on_screen` are not read. As before, only the issuing slot's objects
  are candidates. A tie goes to the lower object id.
- The corners are turned with `f64` trigonometry, not the original's half-degree tables.

### 62.4 Confidence, and what is not established

This rests on one reading, not a blind second. The listing settled the sight's normalisation, the packet's
arguments, the trailing pair, the angle's normalisation and the construction box. The PE settled the box's
constants. No diff backs the pick, and F05 stays **Divergent**: goods, herds, items and the other slots' objects
are not candidates, and no capture or packet holds the original's pick.

Not established:

- that `WallOut`'s `+0xc` is the building's `z` (`SubObjectData::z_internal` assumed);
- whether a `<BUILD>` with no `<BOUNDINGVOLUMES>` gets an empty packet or none (a miss either way, by the reading);
- that an unfinished building really cannot be clicked except within its construction box, which a capture could
  show in a minute.

## 63. The build keys: the page's entries and `get_key_type`'s building arm (item 5351, `docs/PLAY.md` P21)

The 23 building entries of the citizen's build page, its two turns, and four of the six keys that open it, built
and wired through the window's key path. **P21 moves 144 → 173 of 403** (`ORIGINAL_KEYS` re-pinned); the lister's
groups are −1 114, spell 13, stance 6, form 6, buy 4, with 230 in all (`UNANSWERED`). **`crates/sim` is not
touched.**

### 63.1 The modes, read off the executable

`play::keys::default_modes` (new) reads `KeyMap::default_modes` from the install as `default_tables` reads the
others. Mode 1 is `BUILD_OPTIONS`, the citizen's page. It holds exactly entries 194 to 219: the 23 bound
`KEYMAP_OPTION_BUILD_*` (209 is unbound), `_NEXT` on B and `_BACK` on shift B. Every one is `default_types` −1. Six
mode-0 entries open the page for a selection holding a citizen (`default_types` 50, which `KeyMap::lookup@007d4780`
counts as `COUNT_PEASANTS` for options 0 to 3): 387 B the economic page, 388 Y and 389 shift B the military, 390 W and
391 ctrl B the wonders', 392 V `OPTION_REPAIR`. `lookup` walks the panel's mode first and mode 0 after (§41.1), so
with the page open K is the Barracks and never the Barracks' cycle.

### 63.2 The arms, read

- **`LeaderData::get_key_type@006d6ac0`'s first arm**: a type whose vslot `+0x14` (`TypeData::is_build_type`, which
  the decompile compares the slot against; `0x19d < t < 0x21f`) holds answers `current_upgrade(this, param)`, under
  any option and with no graft. It comes before the unit and tech arms of §58.2 and §61.2.
- **`Options::exec@007188c0`'s cases 0 to 2 with a type** (`0071ae5b..0071b26f`): the group must have a leader and
  a citizen (`COUNT_PEASANTS`), and a scenario's wonder is refused. Then `preq[1]` must not be disabled,
  `type_avail > 3`, the type not masked obsolete (`+0x6cf4`) nor obsoleted by its `+0x4c` tech. Under the city
  limit a city is refused with `S_CITY_LIMIT_REACHED`, and without the cost (vslot `+0x84`) `warn_resources`. Else
  `drop_type` is the object and `selecting_spot` 1: the placement is armed. With no type the case opens its page
  (`set_mode(BUILD_OPTIONS, option)`, §32.7).

### 63.3 What is built

- **`input::PAGE_KEYS`**: the 25 mode-1 rows `(key, shift, option, param)` in enum order, and
  **`input::PAGE_OPENERS`**: the four openers `(key, shift, ctrl, option)`. Their entries are
  `play::keys::PAGE_KEY_ENTRIES` and `PAGE_OPENER_ENTRIES`. The keys test checks each against the install: key,
  kind, mode, option and param. It also checks that no earlier mode-0 entry on an opener's key is one a citizen's
  selection passes.
- **`Input::page_key`**: with a page open on a unit selection, the row on the whole key (shift as typed, no ctrl or
  alt). A building row arms `key_type`'s answer where `may_place` admits it, the same test a page button's press
  takes (`Event::Place`). `_NEXT` and `_BACK` turn the page through `turn`. `Input::page_opener`: a mode-0 opener
  on a selection holding the slot's citizen (any unit selection with no sim) opens its page.
- **`input::built_as`**: the building arm, `current_upgrade` of the leader's tree through
  `build_types[ti − 0x19e].tree` and back. `input::key_type` takes it first for any building param.
- **`main.rs`**: the building cycles yield to `page_key`, so C, L, N, K, S, O, D, I, X, U and `[` are the page's
  while it is open. `play::keys::virtual_key` maps `[` to `VK_OEM_4` (`0xdb`).

### 63.4 The tests, and their red

- `input::tests::the_original_s_build_keys_arm_the_page_s_placement` (no sim): each building row arms its param on
  every page (red first, before the wiring: Z on page 0, `left: (None, Some(0))`). B turns 0 → 1 and wraps 2 → 0,
  shift B turns 0 → 2. With the page shut, Y and shift B open 1 and W and ctrl B open 2. B and F still arm 427 and
  417 (ours), and K arms nothing. Ctrl K on the page answers nothing.
- `input::tests::a_build_key_places_get_key_type_s_answer` (the script's lobby, the sim, the install's roster),
  slot 0's citizen selected:
  - At the start the five the page offers clear arm their param (A 521, F 417, W 418, N 436, L 435), and the rest
    arm nothing.
  - Y opens the military page for the citizen and nothing for another unit.
  - With every technology had and `ages` 9, each line arms its newest: A 521 → 525, S 428 → 429, O 430 → 431,
    R 443 → 446, T 439 → 442, D 432 → 434, the rest their param. C arms nothing, because the city limit greys the
    City.
- The keys test counts the 29: `keys: 173 of 403`.

| # | mutation | red |
|---|---|---|
| 1 | no page walk (before the wiring) | Z on page 0: `left: (None, Some(0))`, `right: (Some(421), Some(0))` |
| 2 | `built_as` without `current_upgrade` | `every technology`: `left: [('a', 521, Some(521)), …`, `right: [('a', 521, Some(525)), …` |
| 3 | the opener without its citizen | Y on another unit: `left: (None, Some(1))`, `right: (None, None)` |
| 4 | `[` as its ASCII code | `entry 217: the client answers 0x5b, the original binds 0xdb` |

### 63.5 Ours, not the original's

- ~~**B on a citizen with the page shut is ours, the Barracks** (`BUILD_KEYS`), and so is F (the original's
  `_FORWARD`, 156, for units). The original's B there is 387, the economic page, and it stays unanswered.~~ Both are
  the original's: F since item 5411 (§80.6), B since item 5506 (§113.4).
  With the page open, B is the original's `_NEXT`. Ctrl and alt now reach no ours' build key, because ctrl B is
  the original's wonders page.
- A key's placement is admitted by `may_place`, the page's own test (the page offers the type, clear). That is not
  `exec`'s list of 63.2. Every answer the lobby test reaches is a button of the page, and the cost test
  (`+0x84`, `warn_resources`) is not modelled for a key or a button (as parked 5347a for `issue_queue_up`).
- `OPTION_REPAIR` (392, V on a citizen) is not built.

### 63.6 Confidence, and what is not established

- **Backed by the executable's bytes**: the 29 entries' keys, kinds, modes, options and params (the keys test).
- **One reading**: `get_key_type`'s building arm, `exec`'s build arm, and `lookup`'s mode walk. The sim's
  `current_upgrade` is the twin the sim's diffs hold.
- **Not established**: whether the original leaves the page open after a key arms a placement. Ours leaves it, as
  a page button's press does. 387 and 392.
- **Not played**: no capture presses a build key.

## 64. Which units a box includes: the volumes' centres (item 5352, `docs/CLIENT_FIDELITY.md` F06)

Until this item a box took a unit when its projected anchor lay within `BOX_MARGIN` (30 px) of the dragged rectangle
(§7.1). §7.1 had already named the original's test, a figure's bounding box centre, and left it unbuilt. This section
reads the test down to the volume, holds it with two tests that the anchor box fails, and builds it on the volumes
§60 and §62 read.

### 64.1 The test, read

From the decompile, with the listing and the PE wherever the decompiler loses a float or an argument:

- **The rectangle.** `Console::on_left_up@007cde90` packs `select_x`, `select_x2`, `select_y`, `select_y2` as
  `RectTemplate<short>` halves `+0`, `+2`, `+4`, `+6` and sorts them. That is the same rectangle §7.1 names.
- **A unit.** `UnitOut::around_bounding_volume@00608a30` applies the alive and drawn vslots (`+8`, `+0xbc`) and
  the detection gate for another slot's hidden units. Then it returns true at the first of its `0xb5` figures that
  `GuyOut::around_bounding_volume@005dbd20` takes. A unit is in the box when any one of its figures is.
- **A figure.** `GuyOut::around_bounding_volume` builds a `GraphicChad` from the figure's point (`+0xc`, `+0x10`,
  `+0x14`, listing `5dbd54`–`5dbd80`) and its angle + 180. It asks the piece's `RData` packet `0x14`, which is §60's
  `BoundingVolumePacket`. A piece with no packet answers false. The scale it passes is the float at `0xb69514`, 1.0,
  read from the PE (listing `5dbde7`). The decompile prints an unaffected register there.
- **The packet** (`BoundingVolumePacket::around_bounding_volume@00918860`) calls each volume's vslot `+8` with
  `internal_scale × 1.0` (listing `91888a`–`9188a2`). It returns at the first true.
- **One function for both kinds.** `vtables.txt` puts `BoundingBox::around_bounding_volume@00544860` at slot `+8`
  of both `BoundingBox::vftable` and `BoundingSphere::vftable`. The linker folded two identical bodies. It reads
  `BoundingVolume::offset` (`+4`, `+8`, `+0xc`, which both classes inherit; listing `544870`–`5448a9`), adds it ×
  scale to the point, unturned, and projects the result through `to_screen_matrix` unrounded. A volume is around
  the box when `−30 < x − select_x`, `x − select_x2 < 30`, `−30 < y − select_y` and `y − select_y2 < 30`. The bounds
  are `0xc1f00000` and `0x41f00000`, compared strictly. **The radius and the widths play no part:** a sphere and a
  box are tested by their centre alone.
- **A building** (`WallOut::around_bounding_volume@0063d920`) returns false off screen (vslot `+0x70`). It takes the
  point `(+0x10, +0x14, +0xc)` and the render piece. While the building is not active, or `is_force_construction`, it
  takes the construction piece instead (§62.1). The packet is then asked with the same scale (listing `63da6d`).
- **The walk** (the loop that calls them). It runs the kinds from units on. It stops before the buildings once the
  group holds units (`+0x49` clear), as §7.1 says. The slots are walked from the console's own, `who + i & 7`. A
  slot is walked while the group is empty or the slot is the group's owner (`+0x4a`). An object is a candidate when
  it is alive (`+8 & 1`) and drawn (`+0xbc`), and when the game is over or the object passes vslot `+0x48`
  (`console->who`, 0). So another slot's seen units are taken when the box holds none of the console's own.

So the original tests each volume's centre against the rectangle grown by 30 px, in pixels. A tall unit is taken
by its body, not by its feet: its centre stands as many pixels over the anchor as the zoom gives the offset's
height.

### 64.2 The tests, and their red

Both are in `client::input::tests`. Each drags through `Input::event` after a `Stroke` has crossed the 64 px
threshold. Each also drags with the volumes emptied, which is the anchor box every drag took before this item,
and asserts that it answers differently. That is the red on ours, kept inside the test, as in §60.2.

- `a_box_takes_a_tall_unit_by_its_volume_centre`: one unit on a piece with the gunner's sphere (centre 90 up, 15
  across) or the tower's box (centre 180 up). It runs at zooms 1 and 2. Box A's grown lower side lies 2 px over the
  anchor: the centre is inside and the unit is taken, where the anchor box took nothing. Box B's grown upper side
  lies 2 px under the centre: the anchor box took the unit, and the centre leaves it out.
- `a_box_takes_a_building_by_its_volume_centre` (the lobby's building record): a box whose grown lower side lies
  midway between the tower's centre (180 up) and construction slot 0's (25 up). The finished building is taken,
  and the selection is a building's, where the anchor box took nothing. Unfinished, it is left out. The test was
  red first on its own geometry: with the side 2 px over the anchor, the construction centre, a pixel or two over
  the anchor at zoom 1, was inside.

**Made to fail:** with the offset dropped from the centre (`0.0 × k`), both tests went red at zoom 1 on their
first arm: `left: []`, `right: [ObjId { who: 0, o: 2 }]` and `[… o: 5 }]`.

### 64.3 What is built, and ours

- `around_point`, `packet_around`, `unit_around` and `building_around` follow §64.1. `View::boxed` and
  `View::boxed_buildings` take a `Volumes` (`Input::volumes`, `Input::build_volumes`, `Input::buildings`). The
  window now keys the buildings on a drag as well as a press (`main.rs`, `App::input`).
- The script's box (`minted_boxed_at_the_opening_camera`, `INPUT_BOXED` 6 of 6) and the civilian rule's test are
  unchanged. They run with no volumes, so they still take the anchor box.

**Ours, not the original's:**

- (Amended by §97.3: only in a scene with no volume loaded at all.) A unit whose figures declare no volume, and a building whose piece declares none or that has no key, keep the
  anchor test. By the reading the original never boxes either. Of the unit entries that are drawn pieces, six
  declare no volume: `BIPED`, `BIPED2`, `CAMEL`, `CREW`, `HORSE` and `SHEEP`. That was a one-off probe over
  `artdata::unit_art`, not kept.
- **Only the issuing slot's objects are candidates.** The original takes another slot's seen units when the box
  holds none of its own (§64.1, the walk). The client has no selection of another slot's objects, for a press or
  a box. This is the same missing path as F05's.
- The alive and drawn vslots and `WallOut`'s `is_on_screen` are not applied. ~~The detection gate~~ is built (§97.2).
- The projection is `f64`, where the original's is `f32`. A centre within a rounding error of a grown side can
  fall either way.

### 64.4 Confidence, and what is not established

This rests on one reading, not a blind second. The listing settled the scale and the offset fields. The PE settled
the scale's constant. The vtable export settled that a sphere shares the box's test. No diff backs the box. No
capture or packet holds the original's selection after a drag. F06 stays **Divergent** because another slot's
units are not taken.

Not established:

- ~~the figure's point as `GuyOut` reads it, assumed to be the `FigureScene` point at its own `z`, as in §60.4~~ (§97.2:
  3,010 boxes on run1164's packet agree, so the point stands for every unit the grid met);
- what vslot `+0x48` tests (seen by `console->who` is assumed; it is not named here). The packet runs under the reveal,
  which skips the arm (§97.4);
- ~~that a box over an enemy's units alone selects them on the unmodified game~~ (§97.2: seat 0's boxes over slot 1's
  units take them on run1164's packet, the stealthy ones it has not detected excepted).

## 65. The stance and form keys: `do_stance` and `do_formation` with an object (item 5354, `docs/PLAY.md` P21)

The six stance keys and the six form keys, built and wired through the window's key path. **P21 moves 173 → 185 of
403** (`ORIGINAL_KEYS` re-pinned); the lister's five largest groups are now −1 114, spell 13, buy 4, sell 4, help 4,
with 218 in all (`UNANSWERED`). **`crates/sim` is not touched**: its `group_action_stance` already took an explicit
option (`docs/GROUPS.md` §8), and `group_action_form` a formation.

### 65.1 The entries, read off the executable

All twelve are mode 0 (`STANDARD_OPTIONS`) and `default_types` −3, units: `KeyMap::lookup@007d4780` passes them for
a group whose `buildings` byte (`+0x49`) is clear.

- **Stance, 177 to 182, option 17 (`0x11`)**: shift A, E, G, R, Z and H, params 0 to 5: aggressive, defensive,
  stand ground, raid, raze and hold fire (`CombatStanceIndex`'s order). No other entry of any mode is on these keys
  before them, and no mode-1 entry is on them at all, so the page open or shut changes nothing. The mode-0
  `OPTION_TRAIN` arm matches a key with its shift bit masked (`0x2f`, `& 0xfffeffff`). Its entries on A, E, G and H
  come later (283 and on), and each has a building's kind.
- **Form, 170 to 175, option 19 (`0x13`)**: alt F the cycle (−1), alt N line (0), alt V refused (1), alt W envelop
  (2), alt shift R envelop right (3) and alt shift L envelop left (4). **One entry comes before**: 164, alt F, kind
  351 (the Aircraft Carrier), option 42. A selection that counts one (`count(COUNT_TYPE, get_graft(351))`) reaches
  164 and never the form cycle.
- **`LeaderData::get_key_type@006d6ac0`** hands each param back unchanged. −1 is its first test. Params 0 to 5 are
  goods types (`FOOD` to `OIL`), and `TypeData`'s vslots `+0x14`, `+0xc` and `+0x28` claim none of them as a
  building, a unit or a technology. So the object `Options::exec@007188c0` receives is the param.

### 65.2 The arms, read

- **Case `0x11`, `Options::do_stance@00721480(object)`**: `can_activate(1, −1)`. Then, for a non-negative option,
  `GroupData::get_stance_type@0070d370` must be `STANCE_COMBAT`: the leader's type, or the first member's that is
  neither none nor caster. If so it writes the `group` and `stance(option)`, command 2, 5 bytes. The button's −1
  (§27) passes the test.
- **Case `0x13`, `Options::do_formation@007215b0(object)`**: the queue is read off the keys held at the press
  (`GetKeyState`): shift gives `QUEUE_LAST`, else alt `QUEUE_FIRST`, else `QUEUE_NEW`. The group must
  `can_activate` and its `buildings` byte must be clear: `cmpb $0x0, 0x49(%ecx)` at `00721623`, read in the listing
  because the decompile prints `&_padding_ + 1`. It writes the `group` and `form(form, 0, queue)`
  (`GroupOut::issue_form@0070b090`, command 3, 13 bytes). A form key holds alt, so it queues first, or last with
  shift.

### 65.3 What is built

- **`input::STANCE_KEYS`**, `(key, option)`, and **`input::FORM_KEYS`**, `(key, shift, form)`, in enum order. Their
  entries are `play::keys::STANCE_KEY_ENTRIES` and `FORM_KEY_ENTRIES`, and `answered()` counts them. The keys test
  checks each against the install (key, kind, mode, option and param) and walks every other entry on its key.
- **`Input::stance_key`**: on a unit selection holding one of the slot's own, the shifted key (or a capital typed),
  with no ctrl or alt. It is asked after the defaults (176, shift T) and before every later entry. It fires
  **`Event::StanceTo(option)`**, which mints `group` and `stance(option)`. With the walk, it mints nothing unless
  `Sim::group_stance_type` over the selection is `Combat`.
- **`Input::form_key`**: on a unit selection with alt and no ctrl, the row on the key and shift
  (**`input::form_row`**). Alt F gives way to a selection holding a `CARRIER` (`type_index` 351). It fires
  **`Event::Form(form)`**, which mints `group` and `form(form, 0, queue)` with 65.2's queue. `"form"` joins `MINTS`.
- **`main.rs`**: with alt held, no ctrl, and a form row on the bare key (`key_without_modifiers`), the bare key goes
  to the layer before any arm reads the composed one. macOS hands alt F over as `ƒ`, and alt N as a dead key.

### 65.4 The tests, and their red

- `input::tests::the_original_s_stance_keys_set_the_stance` (no sim): each row mints its stance, whether on shift or
  a capital, with the page shut or open. A building selection, ctrl, alt or the plain letter mints none. **Red
  first, before the wiring**: shift A, `left: None`, `right: Some(Some(Stance { stance: 0 }))`.
- `input::tests::a_stance_key_asks_do_stance_s_combat_test` (the script's lobby and its sim): slot 0's soldier takes
  shift R, `stance(3)`. Its citizen, a worker, takes nothing, and the cycle (−1) passes the citizen. **Red first**,
  as above, on the soldier.
- `input::tests::the_original_s_form_keys_set_the_formation` (no sim): each row mints `form(form, 0, QUEUE_FIRST)`,
  or `QUEUE_LAST` with shift. A building, ctrl, no alt or the other shift mints none. A carrier's alt F mints
  nothing, and its alt N still forms. Written after the build, so its reds are mutations (rows 2 to 4).
- The keys test counts the 12: `keys: 185 of 403`.

| # | mutation | red |
|---|---|---|
| 1 | no `do_stance` combat test | `a worker`: `left: Some(Some(Stance { stance: 3 }))`, `right: None` |
| 2 | `form_key` unwired | alt F: `left: None`, `right: Some(Some(Form { form: -1, rotate: 0, queued: 0 }))` |
| 3 | no carrier yield | `alt F, a carrier`: `left: Some((6718, 0, [Group …, Form { form: -1, … }]))`, `right: None` |
| 4 | alt not read for the queue | alt F: `left: … queued: 2 }`, `right: … queued: 0 }` |

### 65.5 Ours, not the original's

- With no walk (a scene built by hand), a stance key does not ask the combat test, as the page openers ask no
  citizen there (§63.3).
- Entry 164 (option 42, the carrier's) is not built: a carrier's alt F answers nothing.
- The scene's `type_index` stands in for `get_graft(351)`: a nation that grafts the carrier is not asked.

### 65.6 Confidence, and what is not established

- **Backed by the executable's bytes**: the 12 entries' keys, kinds, modes, options and params, and entry 164 before
  170 (the keys test). The `buildings` byte of `do_formation` comes from the listing.
- **One reading**: `do_stance`'s combat test, `do_formation`'s queue, and `get_key_type` on goods types. The sim's
  `group_stance_type` is the twin the sim's diffs hold.
- **Not established**: whether any nation grafts type 351. Also not established: the masked train arm, which a shift
  on a typed train key reaches in the original and not in ours (parked 5354a).
- **Not played**: no capture presses a stance or form key.

## 66. Double-click recognition: the host's rule (item 5356, `docs/CLIENT_FIDELITY.md` F16)

Until this item, `playfeel::DoubleClick` took two releases inside 380 ms and 8 px, both on the same unit. The
original has no rule of its own. It asks the host for doubles, and the host decides by message, time and point,
never by target. This section reads that chain, sweeps the host's own decision on the oracle, and holds ours to
the sweep.

### 66.1 The original's chain, read

- **The class asks for doubles.** `d3dgl.dll` registers its window class twice (listing `1000b970`, `1001e639`),
  both times with style `0x2b`: `CS_VREDRAW | CS_HREDRAW | CS_DBLCLKS | CS_OWNDC`. Its window procedure is
  `MessageHandler::window_proc`, at the DLL's `100120b0` (`sglmessage.obj`, from `sbl/d3dgl.map`). The executable imports
  neither `RegisterClassW` nor `DefWindowProcW`, so the decompile export has none of this.
- **The flag is forwarded, not made.** `window_proc` switches the mouse messages through the table at
  `100125b0` (read from the PE): `WM_LBUTTONDOWN` calls the DLL's `OnLButtonDown` (`10012810`) with `edx = 0`,
  and `WM_LBUTTONDBLCLK` calls it with `edx = 1`. The right button's down and double call the handler's `+0x28`
  with 0 and 1, and the middle's call `+0x18` likewise. `OnLButtonDown` passes the flag as the first argument of `SysMessageHandler::OnLButtonDown`
  (the game's slot `+0x20`). That function hands it to the window under the cursor's
  `Window::on_l_button_down@00a54e20` (`+0x3f4`), which calls `left_down_event` and then, for a double,
  `left_double_click_event`.
- **The double acts at the press, on what that press picks.** `Console::on_left_double_click@007cd1d0` is
  `left_click(this, 1, 0)`. With the flag set, `Console::left_click@007c3bc0` sets `suppress_click` and
  `suppress_click_start_tick`, then picks at the second press's own point (`find_cam_vec` at `select_x2`,
  `select_y2`). It never compares that pick with the first press's. `Console::on_left_up@007cde90` then drops
  the release's single click when it comes within `half_double_click_time` of that tick. That field is
  `GetDoubleClickTime() >> 1`, read once in `Console::Console@007cbf60`.

So a press is a double when the host says so, and what it acts on is whatever it hits.

### 66.2 The host's rule, read and run

On the oracle the host is Wine 11.0 (`Wine Stable.app`, `winelaunch.sh`). The decision sits inline in
`win32u.so`'s `NtUserPeekMessage`, in the listing at `a7123`–`a7219`:

- Only a button-down is a candidate: `WM_LBUTTONDOWN`, `WM_RBUTTONDOWN`, `WM_MBUTTONDOWN` and `WM_XBUTTONDOWN`
  (one bit mask at `a7136`). A client-area press is
  paired only when the class has `CS_DBLCLKS` (`a7166`).
- It pairs with the stored press when the message, the hwnd and the whole `wParam` are equal (`a7171`–`a719c`).
  The `wParam` is the `MK_*` state: the buttons held, this one among them, and Shift and Ctrl.
- **The time** is `(t − t₀) < NtUserGetDoubleClickTime()`, unsigned (`a71b5`, `jae`).
- **The drift** is `|dx| < SM_CXDOUBLECLK / 2` and `|dy| < SM_CYDOUBLECLK / 2` (`a71e4`, `a7213`, `jge`). The
  metrics are 0x24 and 0x25, and each is halved by `sar`.
- A double becomes `message + 2` and clears the stored message (`a7229`). Any other down replaces the stored
  press (`a7259`). A move, a release or a key leaves it.

The prefix's `user.reg` holds `DoubleClickSpeed` 500, `DoubleClickWidth` 4 and `DoubleClickHeight` 4, which are
Windows' defaults. So a double is a second press sooner than 500 ms, and no more than 1 px off on each axis.

**Run, not only read.** `tools/emu/wine_dblclk.py` maps `win32u.so`'s segments under unicorn. It lays the
stored press at its globals (`1b9d90`…) and the candidate in the frame, then runs from `a716e` to the first exit.
`a7219` means double; `a7238`, `a7524` and `a75fa` mean plain. The two calls are answered from the prefix's
registry. It prints 1,173 rows: every `dt` from 0 to 1,000 ms, every drift from −6 to 6 on both axes, and each
identity broken alone. 509 rows are doubles (`dt` 0–499, and the 3 × 3 square). **Made to fail:** with the
registry perturbed to 300 ms and 8 px, the block accepts `dt` < 300 and `|dx|` ≤ 3, so it reads its inputs.

### 66.3 The tests, and their red

- `playfeel::tests::a_double_click_agrees_with_the_hosts_own_block_on_every_row` runs the sweep, or reads
  `RON_DBLCLK_TABLE`, and asserts `host_pairs` on every row, with 509 doubles pinned. It skips, and says so,
  where Wine or `uv` is absent. The hwnd row is asserted to be no double and is not replayed, because ours has
  one window.
- `a_double_click_is_the_hosts_window_and_rectangle`: 499 ms pairs and 500 does not; 1 px pairs and 2 px do not.
- `a_double_click_pairs_messages_not_targets`: Shift on one press, a right press between, a third press after a
  double, and a held right button on one press each break a pair. Shift on both, a right double, and a held
  right on both each pair.
- `driven::a_double_click_is_the_hosts_from_press_to_press`, through `App::on_mouse`: a first press held 300 ms
  and a second 499 ms after it take the type, while 500 ms or 2 px take the unit alone.

**Red on ours:** the first act put the new tests on the recogniser with the old rule still in it (380 ms
inclusive, 8 px). Two went red: `499 ms is a double`, and the sweep's row `381 0 0 1 1 1 -> 1`, with `left:
false`, `right: true`. With 380 ms put back for one run, the driven test went red too: `499 ms press to press took
[ObjId { who: 0, o: 1 }]`.

### 66.4 What is built, and ours

`playfeel::host_pairs` is §66.2's test. `DoubleClick::down` and `DoubleClick::up` take every press and release
the window sees, whatever then takes it (`App::on_mouse`, before the page and the menu). They keep the held
buttons for the `wParam`. A left press's answer waits in `take_left` for the release that makes it an
`Event::Press`. There the selection takes the visible units of the type the second press picked, whatever the
first press was over. `DOUBLE_CLICK_MS` is 500 and `DOUBLE_CLICK_RECT` is (4, 4).

**Ours, not the original's:**

- The constants are the oracle prefix's. The original reads the host's settings, so a person who has changed
  theirs gets their own.
- Ours acts on the double at the release, and the original at the press. Theirs then suppresses the release's
  click inside 250 ms. A second press held longer than that ends, in theirs, with the release's single click.
  Ours keeps the type.
- Ours acts only on a plain press with no order minted. The original also doubles under Shift or Ctrl (equal
  `wParam`). Under Shift, `left_click` skips the clear and adds the type; Ctrl's arm is not read. By the
  reading it also doubles on a building and takes the buildings of its type.
- The hwnd identity has no counterpart: ours is one window.

### 66.5 Confidence, and what is not established

The host's rule is diff-backed: its own instructions run on 1,173 rows, with the prefix's values. The chain in
§66.1 rests on one reading of the listing and the decompile, not a blind second. No capture holds a double click
on the unmodified game.

Not established:

- Windows' own block. Its rectangle may be centred differently, and Wine's halving is what the oracle runs;
- that `SM_CXDOUBLECLK` is unscaled at the oracle's DPI (the sweep answers the registry's 4 as the metric);
- the effect's arms under Shift, Ctrl and on buildings, which are P2's and not swept;
- ~~why a press on the opening's first unit at its pixel picks building 2001 once a frame has been drawn with the
  unit selected (parked 5356a; the driven test moves only the clock).~~ The frames walk the citizen off its pixel,
  selected or not; the original's walk is the same: §68.

## 67. The 114 entries with no option, by what `exec_keymap` does with each (item 5358, `docs/PLAY.md` P21)

The first act of DECISIONS 197 §5: the unanswered bound entries of option −1, split by the arm
`Console::exec_keymap@007c2ce0` runs for each in a retail game. **P21 does not move** (185 of 403): the act is the
split, held by a lister; no entry is answered by it. **`crates/sim` is not touched.**

### 67.1 The path, read

`Console::on_key_down@007cc210` hands every entry `KeyMap::lookup@007d4780` finds to `exec_keymap(entry, 0)`.
`lookup` walks the entries in enum order in the panel's `Options::mode`, then in mode 0. `exec_keymap` switches on
the entry's number: `cmp esi, 0x6f; ja` the default; a byte table at `0x7c37a0` indexes a jump table at `0x7c3718`.
The lister reads all three from the bytes at the map's address for the function, not from this page. It sorts each
arm into one of five:

- **Nothing**: the target is the function's epilogue (`0x7c3705`). 36 entries.
- **Cheat**: the arm opens on `cmp [ecx + 0x1cf0], 0; je` (`Console::cheat_keys`, the offset the PDB's field list
  gives; the test reads it), or on `semaphore[0] & 4`'s `jne` and then that. 21 entries. `System::init@00599700`
  sets `cheat_keys` from `prefs2_get`, and `ConsoleWin::run_cmd`'s case `0x11` and a CtW chat line set it. In a game
  where neither has run, the press does nothing.
- **Acts**: any other arm. 11 entries: 5 (the multiplayer stats window), 9 (scene flag `0x12`, `SCREENSHOT`), 73
  (`END_SCENARIO_TEST`, inside a scenario test only: `semaphore[1] & 0x40`), 74 (the script editor, opened unless
  `semaphore[0] & 4`), 75 (the script log window), 83 and 84 (the selection's hilite index, `+0x9e8`), 103 and 104
  (the save and load screens), 108 and 109 (`MessageWin::next_event(1)` and `(0)`).
- **Default**: the `ja` target (`0x7c3651`). 6 entries: 31, 51, 53, 80, 459, 460. It plays `S_FEEDBACK` (`0x25`),
  bumps the player's `accum_hotkeys` (`Player +0x84`), and calls `Options::exec@0072c4b0(−1, get_key_type(−1, −1) =
  −1, 0)`. From the listing, option −1 sets `rebuild` and clears the feedback line. It falls out of the first
  switch's range to `0x71908a`, which stores the option as the panel's own (`+0x7c`) and calls `Cursors::set(−1)`.
  It falls out of the second switch's range to `0x719d37` and the third's to `0x71a24a`, then out of the fourth's
  (`cmp 0xaa; ja`) to the return. Before any of that, `Options::exec` issues `unitmask(0x40000, 1)` for a unit
  selection when `info.flags & 0x10` and the owner's `LEADER_COOP_SOLO` (`leader_flags & 8`), which no game on
  disk sets (`docs/AI.md`).
- **The script editor's**: mode 4, `SCRIPT_IDE_OPTIONS` (`OptionMode` in the PDB). 40 entries, 397 to 436, the
  `KEYMAP_MENU_*` entries. No `Options::set_mode` caller in the export passes the mode. `DropButton::find_key_map
  @007d31e0` reads these entries' names for the editor's menus, and that is all. A game's press never reaches one.
  18 of the 40 share their key with a mode-0 entry, which takes the press. Of the other 22, ctrl 1 to 5, F1 to F5
  and F8, and ctrl F5 reach `on_key_down`'s hot-key fallback once `lookup` finds nothing.

**Masked matches** (parked 5354a), listed once: the masked arms run only in mode 0. They are `OPTION_TRAIN`'s with
shift masked and `OPTION_QUEUE`'s with shift and ctrl masked. Neither takes the key of any of the 114. **Behind an
entry on its own key**: one. 61 (`TOGGLE_SCENE_REGIONS`, alt F3) comes after 27 (`TOGGLE_PROFILE_RUNNING`), both
mode 0 and kind −1, and both are Nothing.

### 67.2 The test, and its red

`play::keys::tests::the_no_option_entries_by_exec_keymap_s_arm` reads the four tables, `default_modes`, the switch
(`play::keys::exec_keymap_arms`), `cheat_keys`' offset, and the `KeyMapType` and `OptionMode` enumerators. It
prints each arm's entries by name and key and asserts the following: no masked match; `[(61, 27)]` behind; 18 of
the script editor's bound in mode 0; and the counts, `NO_OPTION_ARMS`. Seen red with the classifier's
semaphore-first clause dropped:
`left: [(Nothing, 36), (Cheat, 18), (Acts, 14), (Default, 6), (ScriptIde, 40)]`,
`right: [(Nothing, 36), (Cheat, 21), (Acts, 11), (Default, 6), (ScriptIde, 40)]`.

### 67.3 What the split leaves for the build

- **Nothing, 36**: each counts in K once a test holds that the press mints no order and changes no state here. The
  window takes none of these keys by entry today. It reads a bare letter with ctrl held as the letter (the final
  `Key::Character` arm of `main.rs`'s `key`), and with alt held it drops only alt's composed glyph. So ctrl alt D
  (22, Cheat) can reach `Input::event` as `d` with the modifiers set, and ctrl alt P (21, Nothing) can reach
  the `p` arm, the pause. The build
  item gives the window's key a pure function from the whole key (virtual key and modifier bits, as `map_key`
  writes it) to an action, and holds each Nothing entry's key to no action. Not built here: the context
  stopped the act (DECISIONS 134 §9). Built by item 5366 (§70).
- **Cheat, 21**: nothing in a game with the switch off. ~~Whether they count in K with the client as the switch off
  is the pass's to rule.~~ Ruled by the driver; 19 counted by item 5366, 2 and 3 ours' console (§70.1).
- **Default, 6**: the feedback sound and the panel's option cleared, but no order (outside `LEADER_COOP_SOLO`).
- **The script editor's, 40**: the 22 whose key reaches no mode-0 entry are 10 with no fallback either (399, 402,
  403, 409, 412, 413, 414, 416, 420, 433) and 12 the hot-key fallback takes.
- **Acts, 11**: each a build of its own. The message keys (108, 109) and the hilite keys (83, 84) are the nearest. Five built by item 5369 (§71).

### 67.4 Confidence, and what is not established

- **Backed by the executable's bytes**: each entry's arm, which the test reads (the jump table, the epilogue, the
  `cheat_keys` test), and its mode.
- **One reading**: what each Acts arm does, the default arm's path through `Options::exec`, and that no caller sets
  mode 4. The fallback's F1 to F8 without ctrl recalls hot-key groups 10 to 17. Ours answers F1 to F8 only with
  ctrl held (parked 5358a).
- **Not established**: `prefs2_get`'s key ~~and default~~ for `cheat_keys` (the decompile prints a null string).
  The default is 0 (§70.1).
  Whether the window layer in front of `on_key_down` (`d3dgl.dll`'s `window_proc`) takes any of these keys first.
  Whether `accum_hotkeys` is in any state a dump prints.

## 68. A second press at a unit's pixel after frames step: the walk, not the pick (item 5364, parked 5356a)

Item 5356 saw this in the driven harness and did not diagnose it. At the opening, a press at (1465, 362) selects
slot 0's citizen `(0, 1)`. Once a frame is presented with it selected, a press at the same pixel selects the town
center `(0, 2001)`, and `Input::picked` is `None`. With no present between the two presses, the second press picks
the unit again. The comparison this item owed is the original's pick on that second press against ours.

### 68.1 What answers the second press

The citizen has walked off the pixel. Neither the selection nor the present changes the pick. Measured in the
driven harness, on the opening camera (`parallel_distance` 10429.4), at the pixel (1465, 362):

| frame | `(0, 1)` at | its sphere's score | `(0, 2001)`'s box | the press takes |
|---|---|---|---|---|
| 1 | (4248, 28680, 496) | 26.57 (53.1, halved) | 103.72 | `(0, 1)` |
| 3 | (4248, 28680, 496) | 26.57 | 103.72 | `(0, 1)` |
| 6 | (4206, 28617, 496) | 91.72 | 103.72 | `(0, 1)` |
| 10 | (4151, 28533, 496) | miss | 103.72 | `(0, 2001)` |
| 14 | (4099, 28449, 496) | miss (196.7 past a radius of 165) | 103.72 | `(0, 2001)` |

- **Selection does not matter.** The same walk runs with nothing selected, and the press at frame 14 takes
  `(0, 2001)` either way.
- **A present does not matter.** The driver's first tick only rebases the clock and steps no frame. That is why
  "no present between the presses" and "a tick that stepped nothing" both pick the unit. Item 5356's tick moved the
  clock 10 s at once, and the ticks after it stepped frames.
- **What is under the pixel.** The town center's `<BUILD>` box contains the pixel at every frame, at a centre
  distance of 103.72 world units. From frame 1 to 6 the citizen's sphere scores less and wins (one score with the
  buildings, §62.3). From frame 10 the sight misses the sphere, and the box is the only hit.

### 68.2 The original's answer

The original picks the building too. The citizen's walk belongs to the simulation, not the client. The harness
lobby (Great Lakes, seed 12345) is the game the original plays in lockstep with ours for 24,000 of 24,000 frames
(run1560, `docs/RECGAME.md` §8), so the citizen stands where ours does on every frame. The pick the original makes
from there is §60.1 and §62.1's: the sight misses the citizen's sphere and hits the town center's box, so
`left_click` keeps the box's score.

So nothing is mended, and no row is added to `docs/PLAY.md`. The row the item proposed would have held the client to
a pick the original does not make.

### 68.3 The test, and its red

`client::driven::a_press_follows_the_citizen_off_its_pixel` runs the two presses on the window's own event path:

- the first press takes `(0, 1)`;
- after a tick that steps no frame, a second press takes it again;
- the citizen's walk is pinned from frame 1 to frame 14, (4248, 28680) to (4099, 28449);
- at frame 14 the citizen's `unit_score` at the old pixel is a miss, and the press takes `(0, 2001)` as a
  building, with `picked` empty;
- a press at the citizen's new pixel takes `(0, 1)` again.

Red first, in the form the item booked, with the second press after the walk expected to take the unit:
`left: [ObjId { who: 0, o: 2001 }]`, `right: [ObjId { who: 0, o: 1 }]`. As a mutation, a sphere that reaches twice
its radius keeps the citizen at the old pixel: `left: Some(Some(196.69780020735453))`, `right: Some(None)`.

### 68.4 Confidence, and what is not established

The walk is diff-backed: run1560's lockstep covers every unit's position on the harness lobby. The pick on top of it
is §60's and §62's single reading, and F05 stays **Divergent** for the reasons those sections give. No capture holds
the original's press at this pixel on frame 14.

Not established:

- the position the original's `GuyOut` reads for a figure between frames. Ours picks at the simulation's current
  frame while the window draws a blend (§60.4). Here the citizen has moved 176 units by frame 10, and one frame's step is about 25, so no
  blend can bring it back. For a figure at the edge of a volume the two can part.

## 69. Another slot's objects in a selection (item 5365, `docs/CLIENT_FIDELITY.md` F05, F06)

§60, §62 and §64 scored the click and the box on the issuing slot's objects alone. The original takes any slot's
object the console's slot sees. This section reads what decides that on each side, builds it for the click and the
box, and reads what the original does with such a selection: no panel, and no order that acts.

### 69.1 What decides, on each side

- **The original's click.** `Console::left_click@007c3bc0` walks the render tree and then the unit list of every
  slot (the list's `slot < 8`). An object is a candidate when the game shows everything (`semaphore & 0x42`), or the
  console's player is out (`player.flags & 0x100` or `& 0xd0`, outside a tournament's `semaphore & 4` with
  `info.flags & 0x80`), or the object answers vslot `+0x48` with `(console->who, 0)`. `vtables.txt` names that slot
  `UnitData::is_seen`, `WallData::is_seen` and `BuildData::is_seen`. No test of the owner stands before the
  score. A plain click then clears the group and adds the best through `SelectGroup::add` (vslot `+0x18`) with its
  own slot, so the group's owner byte (`+0x4a`) becomes that slot.
- **Ours, before this item.** `Input::press_select` kept `u.id.who == self.player` and `b.id.who == self.player`.
- **The original's box.** `Console::on_left_up@007cde90`'s walk runs the kinds outermost (units, then buildings once
  the group holds no units), and inside a kind the slots `who + i & 7` from the console's own. A slot is walked when
  its leader is alive (`& 1`) and the group is empty or the slot is the group's owner. The candidate test is the
  click's, with `Player::is_over` outside a tournament for the player's flags. So the first slot in that order that
  the box takes anything of fills it, and no other slot is walked after it.
- **Ours, before this item.** `View::boxed` and `View::boxed_buildings` took the issuing slot's alone.
- **The panel.** `SelectGroup::make_options@00716320` returns before it lays a button when the group's owner is not
  `console->who` (outside `semaphore & 0x40`), unless the group is one object that the console has infiltrated
  (`ObjectData::is_infiltrated`, vslot `+0xdc`) or holds the console's units (`count_inside(COUNT_WHO_INSIDE)`).
- **An order.** No issuer read here tests the group's owner before it issues. `CommandPackage::add_group@0094bb60`
  writes the group's own owner byte, not the console's. The receiver, `CommandPackage::process_group@0094a0c0`,
  compares that byte with the sender's slot (`game.info.player[play].who`). When they differ it reads `is_team` and
  skips `Groups::push_group`, so the command behind it finds no group and does nothing
  (`process_attack@00949c30` acts only on `group > −1`). Some issuers do refuse first: `Options::do_disband`,
  `do_stance`, `target_spell`, `GroupOut::validate_spell` and `issue_queue_up` compare `+0x4a` with `console->who`.

### 69.2 The tests, and their red

All three are in `client::input::tests`.

- `a_press_selects_another_slots_seen_unit`: slot 1's gunner under the pixel is taken. With `seen` false, the press
  takes nothing. Red first: `left: []`, `right: [ObjId { who: 1, o: 7 }]`.
- `a_box_takes_another_slots_seen_units`: slot 2's and slot 1's gunners in one box. Slot 1, first after the console's
  own, is taken alone. With slot 0's gunner in the box too, only it is taken. With slot 1's hidden, slot 2's is taken.
  Red first: `left: []`, `right: [ObjId { who: 1, o: 9 }]`.
- `another_slots_selection_mints_no_order`: with slot 1's unit selected, a right press on the ground mints nothing,
  keeps no group as sent, and the panel is empty. With slot 0's own unit selected, the same press mints. Red first,
  and the red shows the hazard: `left: Some((0, 0, [Group { who: 0, objects: [7] }, MoveTo { … }]))`. Ours writes
  the issuing slot as the group's owner, so the order would have moved slot 0's own object 7.

### 69.3 What is built, and ours

- `press_select` scores any slot's units and buildings that are the issuing slot's or whose scene `seen` is true.
  The scene's `seen` is `Sim::target_seen_by` and `Sim::build_is_seen` of the viewer (item 4202).
- `View::boxed_seen` and `View::boxed_buildings_seen` take one slot's objects, and only the seen ones unless the slot
  is the issuing one. The drag walks each kind over the slots from the issuing slot's own and keeps the first slot
  that gives anything. They replace `boxed` and `boxed_buildings`, whose callers pass `true`.
- `Input::foreign` is whether the selection holds another slot's object. `Input::panel` lays nothing for one.
  `Input::event` drops any order a foreign selection mints with a `group`, and restores `Sent`.

**Ours, not the original's:**

- The original may write a package for such a group, which its receiver drops. Ours mints none. The effect is the
  same: nothing acts. A recording made from ours lacks the package the original's might carry.
- The panel's two exceptions, an infiltrated object and a building holding the slot's units, are not ported. Ours
  lays no button for either.
- The candidate test's other arms are not ported: everything shown (`semaphore & 0x42`), and a player who is out.
- Only an object that declares a volume is a candidate from another slot. Another slot's objects are not anchor
  candidates. The anchor stays ours for the slot's own (§62.3).
- The click's walk order and its owner condition on later candidates (`iStack_54 < 0 ||` the slot is the group's
  owner) are not ported. The group is cleared only after the walk, so once a candidate stands, a later one must be
  the previous selection's owner's. Ours takes the least score over every candidate, and the lower id on a tie.
- The box does not read the leader's alive bit, and a held shift does not keep a previous group's owner.
- A double click on another slot's unit is not read here (P10 keys on `Input::picked`).

### 69.4 Confidence, and what is not established

This rests on one reading, not a blind second. No capture or packet holds the original's selection after a press or
a drag on another slot's objects. F05 and F06 stay **Divergent**. F05 still lacks goods, herds and items as
candidates. Both rows still keep the anchor for objects that declare no volume, and neither is compared on the
unmodified game. The `Client fidelity:` count did not move.

Not established:

- whether `UnitData::is_seen` answers yes for the console's own cloaked unit (its `param_2 == 0` arm reads
  `is_detected`). Ours keeps the slot's own units as candidates regardless;
- that a press on an enemy's unit selects it on the unmodified game, which a capture could show in a minute.

## 70. The whole key: the 36 entries that do nothing and 19 behind the cheat switch (item 5366, `docs/PLAY.md` P21)

The build §67.3 left: a pure function from the whole key, virtual key and modifier bits as `KeyMap::lookup@007d4780`
matches it, to the window's action (`crate::wholekey`), run before any arm of `main.rs`'s `key` reads the logical
key. **P21 moves 185 → 240 of 403**: the 36 Nothing entries and 19 of the 21 Cheat entries. **`crates/sim` is not
touched.**

### 70.1 What the window does

`wholekey::virtual_key` takes a named key's virtual key, or the bare character's (`key_without_modifiers`, which
alt and shift do not compose), and `whole` adds `0x10000` shift, `0x20000` ctrl and `0x40000` alt. `action` answers
`Nothing(entry)` for the first entry of `DOES_NOTHING` (the 36) or `CHEAT_OFF` (the 19) on the whole key, and
`Window` for every other key, which the window's arms take as before. `key` returns on `Nothing` after the lobby page
and the chat line, which take every key as before. `map_key`, the unit and general cycles' whole key, is `whole`.

**The cheat switch is off in a retail game.** `System::init@00599700` stores `prefs2_get`'s answer into
`Console::cheat_keys` (`mov [ecx + 0x1cf0], eax` at `0x59980c`), and passes it `edx = 0` (`xor edx, edx` at
`0x5997e1`). `prefs2_get@00a2b2a0` hands `edx` to `Prefs::get@00a2ab50` as its second argument, which `_itow`s it as
the default the profile string is read over. The oracle's `rise.ini` names no such key. The switch's other writers are
`ConsoleWin::run_cmd`'s case `0x11` (a typed console command) and a CtW chat line; neither runs in a game no one typed
into. Entries 2 and 3 (`SYSTEM_TOGGLE_DEBUG_CONSOLE`, `` ` `` and shift `` ` ``) are left out: their key is ours'
console's (`play::keys::CONSOLE_KEY`, in `OURS`), and ours opens its line on it.

### 70.2 The tests, and their red

- `driven::keys::the_original_s_empty_keys_change_nothing_here` presses each of the 55 through the window's own key
  path (the bare key, the modifiers, then the logical key; `self.ctrl` too, which the hot keys read) on a started
  game with one of slot 0's units selected, and asserts no event reaches `Input::event` (the path every order of a
  key takes), no order is issued, and the pause, the menu, the quit question, the diplomacy screen, the line, the
  viewer's play, the selection and the camera are as they were. Seen red with `main.rs`'s return disabled: 36 of 55
  acted. Ctrl alt P (21) and alt F3 (27, 61) and alt P (20) paused; alt and ctrl alt PageUp and PageDown (13 to 16)
  zoomed; alt F10 and ctrl alt F10 (67, 78) opened the menu; ctrl alt F9 and alt F9 (79, 69) the diplomacy screen;
  ctrl alt Q (34) asked to quit; shift alt O, shift alt D, ctrl alt L and shift alt S (39, 48, 19, 72) cycled the
  selection; the other 19 fed an event.
- `play::keys::tests::the_no_option_entries_by_exec_keymap_s_arm` now also holds `DOES_NOTHING` to the install's
  Nothing arm, entry and key, and `CHEAT_OFF` to its Cheat arm but the two on `CONSOLE_KEY`. For each of the 55 it
  asserts that `action` names the first mode-0 entry on the key and that this is one of the 55. It asserts that no
  entry of another mode a game reaches (1 to 3) is on the key, and that the window answers no other entry on it.
  The 114 stay pinned as `NO_OPTION_ENTRIES`.
- `play::keys::tests::the_whole_key_answers_the_original_s_empty_entries`, with no install: ctrl alt P is 21's, P and
  ctrl P the window's, alt P cheat 20's, alt F3 27's, a composed alt W by its bare key.
- `the_original_s_keys_are_answered_k_of_m`: `ORIGINAL_KEYS` (240, 403); `UNANSWERED` option −1 at 59, 163 in all.

### 70.3 The script editor's 40

A game reaches none of them (§67.1): mode 4 is set by no `Options::set_mode` caller in the export. Of the 40, 18
share their key with a mode-0 entry, which takes the press. 12 reach `on_key_down`'s hot-key fallback, and 10 reach
nothing. They are not counted in K, and the window gives them nothing of their own.

### 70.4 Confidence, and what is not established

- **Backed by the executable's bytes**: each of the 55's arm and key (the test reads both), and the default 0 at
  `0x5997e1`.
- **One reading**: that `Prefs::get`'s second argument is the default (its `_itow_s` into the profile read's
  default string), and that no retail path writes `cheat_keys` before a game.
- **Not established**: `prefs2_get`'s key name for `cheat_keys`. It is the `String` at `+0x1eff0` of the object at
  `0xc06378`'s `+0x10`, which no dump prints. Also whether `d3dgl.dll`'s `window_proc` takes any of the 55 first.
  The keypad's keys are not told apart (winit's logical key; §67.4), and no entry of the 55 is on one.
- **Ours, not the original's**: ~~entries 2 and 3's key opens ours' console~~ (behind ours' `cheat_keys` since
  item 5472, §106). ~~The 11 that act, the default arm's 6
  (the feedback sound) and entries 2 and 3 stay unanswered, 59 with the script editor's 40, at 163 in all.~~ Five
  of the 11 answered by item 5369 (§71): 54 with the script editor's 40, 158 in all.

## 71. Five of the 11 that act: the hilite keys, the message keys and the scenario test's end (item 5369, `docs/PLAY.md` P21)

The 11 entries of §67.1's Acts arm, each read from its arm of `Console::exec_keymap@007c2ce0`, and five built.
**P21 moves 240 → 245 of 403.** **`crates/sim` is not touched.**

### 71.1 The arms, read

- **5, shift alt N**: `mp_stat_win` shown or hidden. **9, ctrl alt S**: the scene's flag `0x12` toggled
  (`SCREENSHOT`). **74, ctrl alt Z**: the script editor made and opened, unless `semaphore[0] & 4`. **75, ctrl alt
  X**: `ScriptLogWin::exec`. **103, alt S** and **104, alt L**: the save and load screens, behind their semaphore
  and `info.flags` tests. Ours has none of these windows; the six stay unanswered.
- **73, ctrl alt F12**: `ScenarioEditor::end_test` only under `semaphore[1] & 0x40` (a scenario test). In a game,
  nothing.
- **83, alt Up** and **84, alt Down**: `SelectGroup::hilited` (`+0x9e8`, the PDB's field) of the console's own
  selection. Up adds one, and at or past the length (`+0xc`) writes −1; down takes one, and below −1 writes the
  length less one. `SelectGroup::clear@00717270` writes −1. Its readers: `UnitOut::draw_underlays@00614100` draws a
  second ring, by `draw_unit_circles`, round the member at the index, of the type's ring radius plus `0x60`, or
  plus `0x30` while `graphic_tick & 4`; and `Scene::draw_text@008b7960`, behind `draw_flags` bit 19, writes the
  member's numbers. **The arrows do not pan while alt is down**: `Camera::check_scroll@008440f0` reads the held
  arrows only while `keystate[0x11]` (ctrl) and `keystate[0x12]` (alt) are both up. Ours panned on any arrow held,
  whatever the modifiers.
- **108, Space** and **109, shift Space**: `MessageWin::next_event@007e9190(1)` and `(0)`. `add_event@007e9b70`
  links each event in as the list's head (`LinkListBase::add@00498050`), so index 0 is the newest; past 200 it
  drops the oldest; it sets `cur_event` to the length. `add_message@007e9fb0` adds an event for each message with a
  place. `next_event` with `cur_event` −1 takes the oldest. Otherwise it takes the node at `cur_event` (the oldest
  when `cur_event` is past it) and steps: 1 to the next older, with `cur_event + 1` wrapping to 0; 0 to the next
  newer, with `cur_event − 1` wrapping to the last. It stops at an event with a place (`loc_used`, `x != −1`) or
  back where it began, and pans the camera there unless `scroll_lock_flags & 1`. The two counts part once: from
  `cur_event` at the length, a step newer lands on index `n − 2` while `cur_event` reads `n − 1`, so the next shift
  Space lands there again. Ours' Space toggled the window's `playing`, a local stop with no order.

### 71.2 What is built

`wholekey::ACTS` holds the five, `(entry, key, action)`, and `action` answers them as it does the 55 (§70.1).
`crate::hilite::Hilite` is the index, stepped as the arms step it. `hud::rings` draws the second ring. The window
holds the arrows off while ctrl or alt is down (`CameraFeel::arrows_held_off`). `crate::event_walk` is
`next_event`, over the alerts the sim told the console (`observe::alerts`, newest first, the 200 newest). `Walk::sync`
is `add_event`'s write of `cur_event`, made at the press when more alerts have been told than the walk has seen.
Entry 73 answers nothing.

### 71.3 The tests, and their red

- `driven::acts::the_original_s_acting_keys_act_here`, on a started game with two of slot 0's units selected:
  alt Up and alt Down held across a present walk `[0, 1, −1, 1, 0]`, the camera does not move, and the second ring
  is drawn. With two alerts told to slot 0, Space puts the camera on the newest's place, Space again on the older,
  and shift Space back on the newer, with `playing` unchanged. Ctrl alt F12 changes nothing. No event is fed and
  no order issued. Seen red three ways on ours' old path. With the arms falling to the window, the walk read
  `[−1, −1, −1, −1, −1]`. With the arrows' gate off, `a held arrow under alt panned`. With Space the old toggle,
  the camera stayed at `(3168, 30816)` against the event's `(4164, 28554)`.
- `hilite::tests::the_hilite_keys_walk_as_exec_keymap_s_arms` and `event_walk::tests::next_event_walks_newest_first`
  hold the two walks with no game, the parting of §71.1 among them.
- `play::keys::tests::the_no_option_entries_by_exec_keymap_s_arm` holds each of `ACTS` to the install's Acts arm on
  its key, and holds it as the first mode-0 entry there with the window answering no other entry on it.
  `ORIGINAL_KEYS` (245, 403); `UNANSWERED` option −1 at 54, 158 in all. Space leaves `OURS`.

### 71.4 Ours, not the original's

- The camera is put on the event's place, not panned there. There is no `scroll_lock_flags`.
- The hilite index rides with the selection it was stepped on: ours writes the selection at many sites and has no
  one clear, so a selection that does not begin with that one reads −1. A member appended keeps it, as an add
  without a clear does. The index walks ours' selection order, which is not established equal to the
  `SelectGroup` list's.
- Ours' events are the alerts the sim carries (`observe::alerts`' writers), not every caller of `add_message`.
- A stopped viewer's Space (no `--play`, no page Start) starts it. Once playing, Space is entry 108's.

### 71.5 Confidence, and what is not established

- **Backed by the executable's bytes**: each entry's arm and key (the arm test reads them).
- **One reading**: each arm's effect, `next_event`'s walk, `add_event`'s head insertion and cap, and
  `check_scroll`'s ctrl and alt test.
- **Not established**: whether `MessageWin::tell` is on in every game. ~~Whether the keypad's arrows (`0x62` to `0x68`,
  which `check_scroll` also reads) pan ours.~~ They do since item 5384, §77. Whether `draw_text`'s bit 19 is set in a retail game. ~~The six windows
  (5, 9, 74, 75, 103, 104) stay unanswered: ours has no stats window, screenshot flag, script editor, script log,
  or save and load screens on a key.~~ Answered at §75: 9, 103 and 104 built, 5, 74 and 75 cut from v1.

## 72. A plane's and a trader's right drag: the original's bytes (item 5370, CLIENT_FIDELITY F10)

*Item 5370, 2026-12-18. This is the first act only: the comparison that moves F10, measured and red on ours. Nothing
is built and no state moves. F10 stays Divergent. No capture, no `crates/sim` change.*

### 72.1 The oracle

`tools/recomp/right_drag.py` runs `Console::on_right_up@007cd3c0` under `step4.py` on a packet's own state.
`dragging` is poked to 2 and `clicking` to 0. The seat is slot 1, because every held packet's console is slot 0,
which owns no plane and no trader. The tool's docstring lists the pokes. Two stubs are its own:

- **`SoundRef::play@0097fb30`** answers 0 at once. The ack `on_right_up` plays before each issue reaches DirectSound,
  which no packet holds, and the handler ignores the status.
- **`find_first_target@007c5870` and `find_second_target@007c57b0`** are patched to answer a chosen object
  (`ret 0x24`, read at the listing). ~~The pick itself cannot run on a packet.
  `BoundingVolumePacket::distance_to_bounding_volume@00918b20` calls through a volume whose vtable leads outside the
  image, which is renderer state.~~ It runs (§86): the fetch outside the image is `_Init_thread_notify`'s, not a
  volume's. Which object a press names is F05's question (§60), not F10's. So the trade arm is
  measured from what the search answers, and the search's slot gate is measured on its own:
  `Search::valid_search@0067daa0(who, SEARCH_NON_ENEMY, slot)`, the gate of `find_target_daemon`'s slot loop.
  `SEARCH_NON_ENEMY` is 7, the `push 7` at `7cd602`.

`step4.py` now answers `_crt_atexit` with 0. The pick's path registers a static's destructor there.

### 72.2 The original's bytes, run1164's packet (frame 4528, slot 1)

The member is a Bomber (object 45, `0x130`) or a Caravan (object 26, `0x3b`). The press is (500, 400), the release
(540, 425), `GetKeyState` 0 (`QUEUE_NEW`), and `drag_form`/`drag_form_mod` are 0/50. Each row is the package after
its size:

| case | `find_first_target` | the original's package | ours, the same gesture |
| --- | --- | --- | --- |
| a plane's drag | not asked | `group(1: 45)`, `patrol(36842, 16523, queued 2)` | `move_to(…, set_angle 1, angle)` |
| a trader, nothing found | −1 | `group(1: 26)`, `move_to(38414, 13722, set_angle 1, 0xac020000, orders 1, queued 2, form 0, width 50, disembark 0)` | the same `move_to` on the ground, **nothing** where the press names any object |
| a trader, its own METROPOLIS (2000, `0x1a0`) | 2000, slot 1 | `group(1: 26)`, `trade(2000, 1, −1, −1, queued 2)` | **nothing** |
| a trader, its own Market (2018, `0x1b4`) | 2018, slot 1 | **nothing** (`verify_trade` answers 1) | nothing |

`valid_search(1, SEARCH_NON_ENEMY, slot)` answers 0 for slot 0, the enemy, and 1 for slot 1. So a press on an
enemy's Market finds nothing, and the original's drag falls through to the facing move. Ours mints nothing there.
The search's flags (`find_first_target`, bit 0 clear) take buildings only (`obj_base[1]`), so a press on a unit also falls
through. That part is one reading.

**Red on ours, three ways.** A plane's drag mints `move_to` where the original issues `patrol`. A trader's press on
an enemy building, or on any unit, mints nothing where the original issues the facing move. A trader's press on its
own city mints nothing where the original issues `trade`. The press on its own Market, the ineligible market, agrees:
neither side issues anything.

### 72.3 What is not established

- The hit test: which object a press names (F05). Here it is patched, not run.
- `verify_trade`'s other arms: an ally's building, a second target at the release (`FILTER_NOT_ME`),
  `CityData::get_empty_trade_routes`, and `has_preq`. Only one own city and one own Market were run.
- ~~The minimap's plane patrol (§35.1, `WorldMap::on_right_up`) was not run.~~ Run, §77.7 (item 5399).
- ~~The build is open: patrol for a selection with a plane (`Sim::is_plane`), the fall-through, and the trade arm.
  It is parked 5370a, with the comparison above as its test.~~ Built, §74 (item 5373).

## 73. The spell keys: the 13 `OPTION_SPELL` entries (item 5372, `docs/PLAY.md` P21)

The thirteen bound entries of option 4, the largest group §71 left with an option, built. **P21 moves 245 → 258 of
403.** The six windows (5, 9, 74, 75, 103, 104; parked 5369a) are not reached: the context stopped the item at the
spell keys (DECISIONS 134 §9). **`crates/sim` is not touched.**

### 73.1 The path, read

`Console::on_key_down@007cc210` hands `KeyMap::lookup@007d4780`'s entry to `exec_keymap(entry, 0)`. Its default arm
takes `keymap_options[entry]`, here `(4, spell)`, passes the spell through `LeaderData::get_key_type@006d6ac0` (a
spell type is neither a building, a unit nor a technology under option 4, so it is itself), and calls
`Options::exec@0072c4b0(4, spell, 0)`. That builds an `Option` whose `disable` is the panel's own button's for
`(4, spell)` when the panel holds one, else 0, and runs `Options::exec@007188c0`, whose `OPTION_SPELL` arm is
`do_spell(spell, 0)`: the craft button's path (§18). With `param_2` 0, a targeted craft sets `selecting_spot` and an
untargeted one is `target_spell(t, −1, −1, 0, 0)`.

`lookup`'s mode-0 walk takes, for an entry whose kind is a type (`≥ 0`), `GroupData::count(COUNT_TYPE,
get_graft(who, kind))`: each member's `is(type, 0)`, the lineage. The entries, `(entry, key, caster, spell)`:

| entry | key | caster | spell |
|---|---|---|---|
| 377 | B | Spy (`0x3a`) | Bribe (`0x275`) |
| 378 | W | Spy | Counterintelligence (`0x277`) |
| 379 | Y | Spy | Informer (`0x27f`) |
| 380 | Q | General (`0x36`) | Forced March (`0x27c`) |
| 381 | V | General | Ambush (`0x27b`) |
| 382 | Y | General | Decoy (`0x27a`) |
| 383 | B | General | Entrench (`0x27d`) |
| 384 | W | Scout (`0x45`) | Counterintelligence |
| 385 | B | Commando (`0x49`) | Sabotage (`0x280`) |
| 386 | V | Commando | Sniper (`0x281`) |
| 394 | Q | Citizen (`0x32`) | To Arms (`0x294`) |
| 395 | Q | Scholar (`0x34`) | To Arms |
| 396 | Q | Militia (`0x42`) | the Militia's return (`0x293`, `CAST_CIVILIAN`) |

**Ahead on the same key**, of the entries a unit selection can reach: three ours does not build.
`OPTION_ATTACK_GROUND` (159, B, kind −3) matches a unit selection whose `find_leader` member's type answers
`UnitTypeData::can_attack_ground@0061db20`. `OPTION_RETURN` (162, Y, kind −5) matches when the selection counts an
air unit (`COUNT_DOMAIN` 2) less the helicopters (`0x136`). `OPTION_CARRIER_RECALL` (165, Y) matches on a carrier
(351). Every other entry on the five keys is a building type's, a buildings-only kind, a mode-1 page key (walked
first, only with a citizen's page open, and already the window's), or after the rows: the citizen's openers (387 to
392).

### 73.2 What is built

`input::SPELL_KEYS` holds the 13 rows. `Input::spell_key` is `lookup`'s walk over them: no modifier, a unit
selection holding one of the slot's own, the first row whose caster the selection counts (with the sim:
`Sim::unit_cycle_is` on the tree's `get_graft`; without one, the scene's type). The answer is `Event::Spell(t)`, the
button's event, so the craft, the arming and the order are the button's. `Event::Key`'s unit arm walks it after the
page keys and before the openers. It answers nothing when an entry of `play::keys::SPELL_KEYS_YIELD_TO` may be the
original's (§73.4). `play::keys::answered` counts the 13 on their plain keys.

### 73.3 The tests, and their red

- `driven::spells::the_original_s_spell_keys_cast_here`: on a started game with every technology in the last age, a
  unit of each caster placed for slot 0. Each of the 13 is pressed through the window's key path with its caster
  alone selected. A targeted craft arms (`casting`), and an untargeted one mints the button's `spell(t, −1, −1, 0, 0)`.
  Then: Y on a General and a Spy arms the Informer (379 before 382); B on a citizen and a Spy arms the Bribe and not
  ours' Barracks; shift Q casts nothing; B on a General beside a Catapult, and Y beside a Bomber, cast nothing. Seen
  red with the walk's call filtered out: all 13 listed, `[(377, 'b', None), … (396, 'q', None)]`. Seen red with the
  yield off: `B beside a Catapult` minted `Spell { spell: 637 }`.
- `play::keys::tests::the_original_s_keys_are_answered_k_of_m` holds each row's key, caster, mode 0 and `(4,
  spell)` to the install, and holds that the only entries a unit selection reaches ahead of a row are other rows and
  `SPELL_KEYS_YIELD_TO`, whose keys, kinds and options it pins. Seen red with 165 dropped from the list: `entry 165
  (mode 0, kind 351, option (46, -1)) is ahead of spell entry 379`. `ORIGINAL_KEYS` (258, 403).
- `the_unanswered_entries_by_the_option_each_reaches`: option 4 leaves the groups; `UNANSWERED` 145.

### 73.4 Ours, not the original's, and what is not established

- ~~**The three yields are tested on every member**, where the original asks `find_leader`'s one member for 159.~~
  Since item 5417 (§80.8) 159 is answered by `find_leader`'s member and is no yield; the two left (162, 165) are
  still tested on every member. ~~So ours answers nothing wherever theirs might attack the ground instead. The
  member test is the four object masks `can_attack_ground` reads (`EXPLOSIVE`, `SIEGE`, `NAVAL`, `BOMBARD`) or
  `is(0x7b)`. Its attack, flags and rush-rule gates are not applied, which only widens the yield. A Bomber yields on
  B.~~ B's test is now `Sim::can_attack_ground`, the whole type test, and a packet runs it (§80.8). That the
  decompile's masked words are the type's object masks is one reading: the decompiler printed them as `_padding_`.
- **The disable**: the key's `Option` takes the panel button's `disable`. Ours' crafts are the castable ones
  (`Sim::spell_castable`, §18), which stands in for both the button's disable and `do_spell`'s
  `get_valid_spellcaster`. Not established equal.
- `exec_keymap`'s `S_FEEDBACK` and the player's `accum_hotkeys` count are not played or kept.
- **Not established**: whether any nation grafts one of the seven caster types. The walk takes the graft, and the
  test runs one nation. ~~The six windows stay unanswered (§71.5, parked 5369a).~~ Answered at §75.

## 74. A plane's and a trader's right drag, built (item 5373, CLIENT_FIDELITY F10)

*Item 5373, 2026-12-18. The build of §72's comparison. `Event::RightDrag` now follows `Console::on_right_up@007cd3c0`
past the selection's gate in the original's order: the trader's search, then the facing or the patrol. Each case was
red on the base against §72.2's table, then built. F10 moves from Divergent to Provisional (`COUNTS`). This item
touches `crates/sim`: `UnitScene::plane` and `Sim::verify_trade`.*

### 74.1 What the layer does

- **A trader** (`View::trades_drag`, unchanged) asks `View::trade_target` at the press: the nearest seen building
  within `PICK_RADIUS` whose slot is the player's own or not at war with it (`valid_search(SEARCH_NON_ENEMY)`, §72.2).
  With one found, it asks again at the release for a second, not the first (`find_second_target`, `FILTER_NOT_ME`).
  Then `View::trade_refused` asks the walk, and the drag mints `trade(first.o, first.who, second.o or −1, second.who
  or −1, the minimap's queue)` or nothing. With none found, it falls through to the facing move of §34.3.
- **`Sim::verify_trade`** (`crates/sim/src/economy/caravan.rs`) ports `Console::verify_trade@007c4fa0`, refusal
  being its 1:
  1. each end's slot is the player's, or one whose `diplos` (`LeaderData +0x74`, the PDB's field list) toward it
     and back are both nonzero, not war: `!is_enemy`;
  2. an end that is not the player's wants `has_preq(BASE_BONUSTYPES)` (`ally_caravan_preq_held`);
  3. with one end, `valid_filter(first, −1, −1, 0x11)` (pushed at `7c52ab`). Index 17 of the table at `0067e57c`,
     read from the PE, is `0067e204`, the `FILTER_CAN_TRADE` arm `docs/CARAVAN.md` §3 reads. Its head (`67e21f`)
     asks `SubObjectData +0x8 & 0x20`, is a city (`docs/CITIES.md` §1.2), then takes `BuildData +0x72`. So a Market
     is refused by its flag whatever its city, which is §72.2's fourth row; a city passes when `city_can_trade`;
  4. with two ends, one is the player's, and two ends both in a city are refused when a route already joins them
     (`get_empty_trade_routes@007395c0` 0).
- **A plane**: a selection with a member `UnitScene::plane` (`UnitData::is_plane`, the `count(COUNT_DOMAIN, 4)` arm)
  mints `patrol(ground_at(press), the minimap's queue)`. The release is not read.

### 74.2 The comparison, red then green

`minted_a_plane_and_a_trader_drag_as_the_original` (`crates/client/src/input.rs`), at the pinned camera, holds
§72.2's rows: a plane's drag is `Patrol { to_x, to_y, queued 2 }` at the press's point (shift 1); a trader on an
enemy's building, and on a unit, mints the facing `move_to`; on the lobby's walk, slot 0's capital alone is refused
(it pairs with nothing) and the capital to another of slot 0's buildings mints `Trade { capital, 0, second, 0, 2 }`.
`a_trader_s_drag_is_verified_as_the_console_verifies_it` (`crates/sim/src/cities_tests.rs`) holds the one-end arms
on a built world: its own city accepted with an ally's city under Trade, refused without; a Market of the same city
refused; an enemy's city refused; an ally's city wants Trade. `minted_a_right_drag_faces_as_the_original`'s trader on
a unit now falls through.

**Seen red.** With the base's drag arm restored, the new test parted at the plane: `MoveTo { to_x: 1656, to_y: 30749, set_angle: 1, angle: 0x443e0000, … }` against `Patrol { to_x: 1656, to_y: 30749, queued: 2 }`, and `minted_a_right_drag_faces_as_the_original` parted at the trader on a unit (nothing, where the fall-through mints the move). With `verify_trade`'s city flag dropped, the sim test parted at "a Market is no city".

### 74.3 Ours, not the original's

- ~~The search is the anchor's radius, not the ±5 px box and the volumes (F05).~~ The volumes and the city flag
  since item 5429 (§86).
- A view with no walk (a scene built by hand) refuses every trade.
- ~~`has_plane` reads the members on the map; the count asks every alive one.~~ With a walk, every open one (§77.10).
- The ack sounds, the pings and the feedback lines are not taken.

### 74.4 Confidence, and what is not established

- **Backed by the packet** (§72.2), held by the tests: the plane's patrol, the fall-through for an enemy's building
  and a unit, its own city's trade, its own Market's nothing.
- **One reading**: the second end and its arms (`FILTER_NOT_ME`, both-foreign refusal, the route test, which ours
  asks both ways where `get_empty_trade_routes` reads the first city's `vans`), the ally arm, and the search's flags (bit 0 clear) taking
  buildings only. No packet ran a second end.
- ~~**Not built**: the minimap's plane patrol (5370b; `WorldMap::on_right_up`, §35.1). Ours still mints `move_to`.~~
  Built and run on a packet, §77.7 (item 5399).

## 75. The six windows, and the Market's keys (item 5376, `docs/PLAY.md` P21)

The six windows §71 left (parked 5369a), each read from its arm of `Console::exec_keymap@007c2ce0`: three built,
three a screen v1 cuts. Then the largest group left with a game behind it, the Market's eight sell and buy keys.
**P21 moves 258 → 269 of 403**, 3 and 8. **`crates/sim` is not touched.**

### 75.1 The six windows, read

- **9, ctrl alt S** (`SYSTEM_SCREENSHOT`): `BitMask<256>::toggle(scene->flags, 0x12)`. `Game::loop_render@005917e0`
  reads the bit (`flags.ptr[2] & 4`) after a drawn frame, calls `Game::action_screen_shot@00588f00` (a file under
  `.\ScreenShots`, named by `String::time_stamp`), and toggles the bit back. Two presses before a frame cancel.
- **103, alt S** (`SYSTEM_SAVE_GAME`): `SaveGame::save_game_screen(&save_game, 0, "SVX", "")` while
  `semaphore[0] & 0x50`, `info.flags & 0x800` and `semaphore[2] & 8` are clear and `iface_current` is visible.
- **104, alt L** (`SYSTEM_LOAD_GAME`): `LoadGame::load_game_screen(&load_game, 0, "SVX")` while `semaphore[0] & 0x14`
  and `semaphore[2] & 8` are clear. `0x10` is the playback bit and `4` the multiplayer one (§47, §67.1).
- **5, shift alt N** (`SYSTEM_TOGGLE_MP_STAT_WIN`): `mp_stat_win` shown or hidden. **74, ctrl alt Z**
  (`SYSTEM_SCRIPT_EDITOR`): a `ScriptEditor` made once, then `exec`, unless `semaphore[0] & 4`. **75, ctrl alt X**
  (`SYSTEM_SCRIPT_LOG`): `ScriptLogWin::exec`. The multiplayer meta and the trigger system's editor are cut from v1
  (CLAUDE.md, "Cut from v1"). **The three are not counted** in `ORIGINAL_KEYS`.

### 75.2 The Market's keys, read

Entries 353 to 360, `OPTION_SELL_FOOD` to `OPTION_BUY_OIL`: F, T, M and G sell food, timber, metal and oil, and with
shift buy them. Each is kind `0x1b4` (the Market), option 60 (`OPTION_SELL`) or 57 (`OPTION_BUY`), and the good as
the object, all three held to the install by the lister. `lookup` counts the console's selection by `is(get_graft(who,
0x1b4))`, asking no owner. `exec_keymap`'s default arm passes the good through `LeaderData::get_key_type@006d6ac0`
unchanged, because a good (types 0 to 5) is no building, unit or technology type. Then `Options::exec@0072c4b0` builds
the `Option`, taking `disable` from the panel's own `(option, good)` button when the panel holds one, else 0.
`Options::exec@007188c0` returns on a `disable`, and otherwise its `OPTION_SELL` and `OPTION_BUY` arms call
`LeaderOut::issue_sell` and `issue_buy(good, 0)` on the console's leader (§16.1). **So the key is the button where
the panel has one, and where it has none the key still issues the order**, which `process_sell` and `process_buy`
then refuse in the sim without the ability or a market. The entries ahead of each row on its key, in mode 0 or
through the train and queue masks, are unit kinds (−3, −5, −6, each asking `lookup`'s `+0x49` clear), the city
(`0x19e`, 277 to 280) or another building type's typed rows.

### 75.3 What is built

- `wholekey::ACTS` takes 9 (`Action::Screenshot`), 103 (`Action::Save`) and 104 (`Action::Load`). `wholekey::CUT`
  holds 5, 74 and 75 (`Action::Cut`), whose keys the window takes and does nothing with, so the arms below that read
  the logical key never see them (shift alt N had reached ours' N arm and changed the selection).
- The window: ctrl alt S toggles `App::shot_owed`. The next drawn frame is drawn again off-screen
  (`gpu::Gpu::still`) and `write_screenshot` writes it to the next free `shot-NNNN.bmp` under `--screenshots DIR`
  (else `RON_SHOTS_DIR`, else `ScreenShots` beside the saves), then the flag is cleared. Alt S is the menu's SAVE GAME
  (`App::save_game`) and alt L its LOAD GAME (`App::load_game`), item 5318's.
- `input::MARKET_KEYS` holds the eight rows. `Input::market_key` walks them with no ctrl or alt, on the row's shift,
  over a selection holding a Market (`BuildingScene::market`, `is(MARKET)`), and the building arm of `Event::Key`
  takes the row ahead of a typed row only when its entry is the lower. `Input::market_press` sends the button's
  `Event::Sell` or `Event::Buy` where `input::market` offers the good. Otherwise it mints `sell` or `buy(who, good,
  0)` itself, in a package of its own with no group.

### 75.4 The tests, and their red

- `driven::windows::the_original_s_window_keys_act_here`: on a started game with `--saves` and `--screenshots` in a
  temporary directory. Shift alt N, ctrl alt Z and ctrl alt X change nothing and write nothing. Ctrl alt S owes the
  shot and a second press clears it. `write_screenshot` writes `shot-0001.bmp`, then `shot-0002.bmp`, with the
  pixel in BGR. Alt S writes `game-0001.rcx` and the game goes on, and alt L stands on the saved frame with the
  saved scene. Seen red three ways. With 103 falling to the window, `alt S wrote …/game-0001.rcx` failed (no
  file). With a cut key falling to the window, shift alt N left the selection `[ObjId { who: 0, o: 2006 }]`
  against `[0, 1]`. With the toggle a set, `a second ctrl alt S toggles it back`.
- `input::tests::minted_the_market_keys_as_the_original`, on `market_scene` with no city: F mints `sell(0, 0, 0)`,
  and shift F (or a capital F) mints `buy(0, 0, 0)`. T and shift T do the same for timber. M (no metal button)
  mints `sell(0, 4, 0)` and shift G mints `buy(0, 5, 0)`. A disabled sale or purchase mints nothing, and so do ctrl
  F, alt F and a building that is no Market. Another slot's Market mints the console's sale. Seen red twice. With
  the walk's call replaced by `None`, F gave `None` against `Some([Sell { who: 0, good: 0, flags: 0 }])`. With the
  no-button arm sending the button's event, M gave `None` against `Some([Sell { who: 0, good: 4, flags: 0 }])`.
- `play::keys::tests::the_no_option_entries_by_exec_keymap_s_arm` holds the Acts arm as `ACTS` and `CUT`, entry for
  entry on the install's keys, and holds each cut entry first on its key and not answered.
  `the_original_s_keys_are_answered_k_of_m` holds the Market rows' keys, kind, mode and options, and the kinds ahead.
  `ORIGINAL_KEYS` (269, 403). `UNANSWERED`: option −1 51 (the console's two, the three cut, the default arm's six,
  the script editor's 40), then 126 4, 24 2, 34 2, 36 2; 134 in all. Since item 5379 (§76): (269, 360), and 91.

### 75.5 Ours, not the original's

- There are no save and load screens: alt S writes the next numbered save and alt L loads the newest, as the menu
  does. The semaphore tests are not applied, because ours has no multiplayer and no playback window.
- The shot is a numbered BMP, not a time-stamped file under the working directory.
- The cut keys do nothing, where the original opens a window.

### 75.6 Confidence, and what is not established

- **Backed by the executable's bytes**: each entry's arm and key, and the Market rows' keys, kinds and options (the
  lister reads them).
- **One reading**: the six arms' effects. The panel's `disable` taken only when it holds the button, and the order
  issued otherwise, which no capture has played. That `lookup` asks no owner, so another slot's Market sells for
  the console's leader.
- **Not established**: a panel of several Markets (ours' `market` offers buttons for one finished building alone,
  so two selected Markets issue the order unchecked); whether a nation grafts the Market; a mixed selection where
  a typed row ours does not build would come first; whether alt S's `info.flags & 0x800` is set in any solo game.

## 76. The count's two exclusions: M is 360 (item 5379, `docs/PLAY.md` P21)

`docs/DECISIONS.md` entry 198 §5 ruled that two groups of bound entries leave P21's M once a test seen red holds
each. This section is that act: M was 403 (§47.5) and is 360, K stays 269, and the unanswered count falls from 134 to
91 with them. Nothing the window does changed.

### 76.1 The script editor's 40

Forty bound entries have `default_modes` 4, the PDB's `SCRIPT_IDE_OPTIONS` (§67.1's fifth row). `KeyMap::lookup@007d4780`
walks the panel's mode and then mode 0, so an entry of mode 4 is found only while `Options::mode` is 4. The mode is
written by `Options::set_mode@0072bca0` (`this->mode = param_1`). The export shows 29 calls of it: 14 in
`Options::exec@007188c0`, 13 in `Options::exec_editor` (the scenario editor's, cut from v1, named here without its
address: no game's trace enters it), and one each in `IFaceDiplo::on_button_clicked@00800160` and
`IFaceDiploBase::on_key_click@008017f0`. Each passes an enumerator, and none is `SCRIPT_IDE_OPTIONS`. So a game's
press never reaches one of the forty: it goes to a mode-0 entry on the same key (18 of the 40 share a key with one),
to the hot-key fallback, or nowhere. §47.5's rule covers them: a key no press reaches is not a key.

### 76.2 The three that open a screen v1 cuts

Entries 5, 74 and 75 (`wholekey::CUT`, §75.1): the multiplayer stats window, the script editor and the script log.
The window takes each key and does nothing (§75.4's test). They are named in the row's cell as the wheel's three
are, counted in neither K nor M.

### 76.3 What is built

- `play::keys::script_ide` lists the entries of mode 4, `cut_screens` the entries of `CUT`, and `left_out` both.
  `count` and `unanswered_by_option` take the list and count no entry of it as bound, answered or unanswered.
- `ORIGINAL_KEYS` (269, 360). `LEFT_OUT` (40, 3), the bound entries of each group. `UNANSWERED`: option −1 8 (the
  default arm's six and the console's two), then 126 4, 24 2, 34 2, 36 2; 91 in all. `SET_MODE_SITES` 29.
- `docs/PLAY.md`'s cell reads 269 of 360 and names the two groups.

### 76.4 The tests, and their red

- `the_original_s_keys_are_answered_k_of_m` holds that the install binds 40 entries of mode 4 and the three of `CUT`,
  that the client claims none of them, that no cut entry is of mode 4, and the count four ways: with nothing left
  out (269, 403), with the editor's alone (269, 363), with the cut alone (269, 400), and with both the pin.
- `the_no_option_entries_by_exec_keymap_s_arm` holds that every bound entry left out has no option, so item 5358's
  114 still stand as the left-out, the answered and what is left; that the exclusion by mode is the `ScriptIde` arm
  entry for entry; that what stays unanswered with no option is the default arm's six and entries 2 and 3; and that
  the executable reaches `Options::set_mode` from 29 sites (`rondata::pe::Pe::references`, the address from the
  linker map), the number of calls the reading above covered.
- `the_key_lister_reads_a_map_and_counts`, with no install: an entry left out is neither bound nor answerable, and
  is in no unanswered group.
- **Seen red three ways.** With the editor's entries dropped from `left_out`: `left: (269, 400)`, `right: (269,
  360)`; the no-option group 48 against 8; the unanswered `([(-1, 48), …], 131)` against `([(-1, 8), …], 91)`; and,
  with the cell put back to 403, `the_play_list_s_keys_cell_is_the_pin` gave `Some((269, 403))` against
  `Some((269, 360))`. With the cut entries dropped: `(269, 363)` against the pin, the group 11 against 8, 94 against
  91. With `SET_MODE_SITES` at 28: `left: 29`, `right: 28`.

### 76.5 Confidence, and what is not established

- **Backed by the executable's bytes**: the forty's mode and keys, the three's arm and keys, and the number of sites
  that reach `Options::set_mode` (the lister reads them on every run).
- **One reading**: that none of the 29 calls passes mode 4. The test holds how many sites there are, not what each
  pushes: the calls take their mode on several instruction shapes, and one site is reached by a jump from two pushes.
  `Pe::references` sees no call through a register and no rel8 jump.
- **Not established**: that nothing writes `Options::mode` but `set_mode` (the field's other writers were not
  grepped); what the original does in a game on the 22 of the forty's keys no mode-0 entry binds (the hot-key
  fallback, or nothing), and whether ours does the same there.
- ~~**Still unanswered, 91**: the default arm's six (the feedback sound and the armed option cleared, this item's next
  act), the console's two (Ramon's, DECISIONS 198 §5), and 83 with an option.~~ The six answered at §76.6: 85, the
  console's two and 83 with an option.

### 76.6 The default arm's six (item 5397)

P21 moves **269 of 360 → 275 of 360**. The six entries `Console::exec_keymap@007c2ce0` sends to its switch's default
with no option are answered: 31 `SYSTEM_TOGGLE_GAME_CONSOLE` (ctrl alt G), 51 `SYSTEM_INCREASE_NET_RATIO` (ctrl alt
`=`), 53 `SYSTEM_DECREASE_NET_RATIO` (ctrl alt `-`), 80 `SYSTEM_SCRIPT_EDITOR_EDIT_MODE` (ctrl alt E), 459
`SYSTEM_MARWAN_START` (ctrl alt `[`) and 460 `SYSTEM_MARWAN_STOP` (ctrl alt `]`). Their names are debug switches,
but the switch's byte table sends them to the default and not to an arm of their own (§67.1), so a retail press does
what any keyed option's press does with option −1.

**The arm, read.** The default runs for every entry of the map's 461 (`play::keys::ENTRIES`) the byte table does not send elsewhere, so every keyed option's press takes it, these six
among them. With `param_2` 0 (a key press) it plays `SoundGlobal::play(S_FEEDBACK)`. It bumps the player's
`accum_hotkeys` byte under the leader's flag 2, the player not over, and no message set. Then it calls
`Options::exec@0072c4b0(keymap_options[e][0], get_key_type(…), 0)`. That wrapper builds an `Option` and looks the
pair up among the panel's buttons for its `disable`. `Options::add@0072c290` refuses an option below 0 with "Invalid
Option Added", so no panel holds −1: the lookup misses and `disable` is 0. `Options::exec@007188c0` sets `rebuild`
and clears the feedback line. It issues `unitmask(0x40000, 1)` only under `info.flags & 0x10` and
`LEADER_COOP_SOLO`, which no game on disk sets. Its first switch has no case −1, so it falls through to the common
block that stores the option as the panel's own (`opt`). That block sets `selecting_spot` 0, clears the
instructions message, calls `Cursors::set(−1)`, sets `drop_type` −1 and sets the camera's `follow` 0. No later
switch has a default arm, so −1 reaches the return. It calls no `set_mode` and touches no selection.

**`S_FEEDBACK` is the global sound `FEEDBACK`.** `SoundGlobal::init@0097f390` keys each `<GLOBAL>` of
`Data/soundglobals.xml` by its `<KEY>` through `SoundGlobal::lookup_cat_index@0097f1f0`, which matches the
names `dynamic_initializer_for_'sound_global_cat_names'@00410fc0` writes, and slot `0x25` is `"FEEDBACK"`
(`interfacefeedback` in the shipped file).

**What is built.**

- `wholekey::DEFAULT`, the six `(entry, key)`, and `Action::Default(e)`, which `wholekey::action` gives a key of
  theirs in enum order with the other tables.
- `Input::exec_no_option`: `placing`, `casting`, `garrisoning` and `picking` cleared, which are ours' `drop_type`
  and the three spots `selecting_spot` arms. The page (`mode_data`) and the selection stay.
- `main.rs`'s whole-key arm: `Action::Default` runs `exec_no_option` and `App::play_feedback`, which plays
  `FEEDBACK` through the audio engine and, under test, counts the play. It then returns, so no arm below reads the
  bare letter.
- `play::keys::answered` takes the six. `ORIGINAL_KEYS` (275, 360). `UNANSWERED`: 126 4, then option −1 2 (the
  console's two), 24 2, 34 2, 36 2; 85 in all.

**The tests, and their red.**

- `driven::keys::the_default_arm_s_keys_clear_the_armed_option_here`, on a started game: one of slot 0's units
  selected, page 0 open, a placement (424), a Move pick, a craft and a garrison armed. Each of the six, pressed
  through the window's own key path, leaves the armed four cleared, the page and the selection as they were, no
  event fed, no order issued and no other window state moved, and asks for one feedback sound. **Red on ours first**,
  before any build: the four lettered keys fed their bare letter to `Input::event` (`changed [fed]`), and all six
  left `armed (Some(424), Some(9), Some(0), true)`; `left: [31, 51, 53, 80, 459, 460]`, `right: []`. With
  `exec_no_option`'s call taken out, the same six left armed. With `play_feedback`'s call taken out, `feedback 0`
  on each.
- `play::keys::tests::the_no_option_entries_by_exec_keymap_s_arm` holds the Default arm as `DEFAULT` entry for
  entry on the install's keys. It holds each as optionless, the first mode-0 entry on its key, with no entry of
  another mode a game reaches on it, `action` its own, and answered once. What stays unanswered with no option is
  `[2, 3]`. With the six dropped from `answered`, the three key tests went red: `left: (269, 403)`, `right: (275,
  403)`; the no-option group `Some(8)` against `Some(2)`; and `([(-1, 8), (126, 4), …], 91)` against `([(126, 4),
  (-1, 2), …], 85)`. With 460's key written `0x600dc`, the map's own key check and the counts went red
  (`(-1, 3)`, 86).

**Ours, not the original's.** Ours has no camera follow to clear, no instructions message and no cursor that
`Cursors::set` names apart from the pick's. The `accum_hotkeys` byte is not kept: no dump this repo reads prints
it, and nothing in ours shows a player's statistics. `S_FEEDBACK` is played for these six only. The original plays it
on every keyed option's press, because every keyed option takes the same default arm. Ours' other keys do not play
it, and it names no score (parked 5397a).

**Confidence, and what is not established.** The arm assignment and the keys are the executable's bytes, read on
every run. The path through `Options::exec` for −1 is one reading of the decompile, checked against the absence of
a `default:` in either of its later switches. No packet was taken, because nothing a dump prints moves. That no
panel holds option −1 rests on `Options::add`'s refusal; a writer of the panel's array other than `add` was not
grepped.

## 77. The scroll's keys and its gates (item 5384, `docs/CLIENT_FIDELITY.md` F15)

Item 5369 held ours' arrows off under ctrl and alt from a reading of `Camera::check_scroll@008440f0` (§71.1),
and parked that the check also reads four keys of the keypad. This item runs the check itself, on a packet, over
every state of what it asks, and holds ours' gate to its answers row for row.

### 77.1 What the check asks, in the listing

`Game::loop_render` calls it each present. After its early returns (no `iface_current`; the camera `panning`;
`graphsys`'s slot `+0x48` answering 0; bit 0 of `scroll_lock_flags`) it has two halves:

- **The keys** (`844307` to `8443b9`). Entered only where `Window::modal_count` is 0, `Window::key_capture` is
  null or `MiscAccess::console`, and `gamec->keystate[0x11]` and `[0x12]` are each under `0x80`. Then four tests
  in this order, each `keystate[a] >= 0x80 || keystate[b] >= 0x80`, each calling `Camera::scroll_dir@00842f60`
  with a direction: `0x25` or `0x64`, direction 4; `0x27` or `0x66`, 2; `0x26` or `0x68`, 1; `0x28` or `0x62`,
  3. Left, right, up, down, on an arrow or on the keypad's 4, 6, 8, 2.
- **The edges** (`8443be` on). The pointer against `scroll_edge` on each side. None of the keys' four
  conditions is read again here. What the left and right edges do ask (the console `dragging`, the panel's top
  less 40, `last_scroll`, a frame static) is F12's and is not this section's.

### 77.2 The sweep: the check run on a packet

`tools/recomp/scroll_gate.py <install> <packet> <out.tsv>` enters the check under unicorn on a packet's own
camera, once a row, and hooks `scroll_dir` at its entry: a row's answer is the directions it was entered with,
in call order. Each field is poked at the address the listing reads it. What a packet cannot answer is stubbed,
and a stub answers what it says, not what Windows said: `graphsys`'s vtable is in a library a packet's code
cannot run, so slot `+0x48` answers 1 and slot `+0x38` (the pointer) the row's point; `timeGetTime` answers the
camera's `scroll_clock` plus 16. The camera's `panning`, `follow` and lock bit and the console's `dragging` are
poked to 0, and the camera and the check's two statics are restored before every row.

On run1164's packet (frame 4528, screen 1920 × 1080, `scroll_edge` 2), 816 rows, exit 0:

| rows | pointer | swept | the original's answer |
|---|---|---|---|
| 768 | mid screen | ctrl, alt, shift × `modal_count` 0, 1 × `key_capture` null, console, other × 16 key sets | 40 rows pan: `modal_count` 0, capture null or console, ctrl and alt up, a key of the eight held. Shift changes no row |
| 48 | the left edge, x 0 at mid height | the same states, no key | all 48 scroll, direction 4 |

The 16 key sets are none; each arrow; each of `0x64`, `0x66`, `0x68`, `0x62`; each of the keypad's `0x61`,
`0x63`, `0x65`, `0x67`, `0x69`, which pan no row; the four arrows together and the keypad's four together, each
answering `4,2,1,3`. The pin is one hex digit a row, the last line the tool prints.

**The first run of the edge rows was wrong, and answered 0 on all 48**: the pointer's stub was rewritten between
calls, and unicorn kept the block it had compiled, so every row saw the first row's point. The answer
contradicted the listing, which is how it was caught; the stub now reads its point from data.

### 77.3 What is built

- `playfeel::KeyScroll`: the check's four conditions as a value, `keys(arrows, keypad)` the keys that pan a
  present, `edges()` whether an edge may scroll. `CameraFeel::advance` asks `keys`; the window's present asks
  `edges`. `CameraFeel::arrows_held_off` (item 5369) is gone, its two conditions inside the gate.
- `CameraFeel::keypad`: the keypad's 4, 6, 8 and 2 held as left, right, up and down. The window's key event now
  carries `pad`, the keypad's digit of the physical key (`pad_digit`, off winit's `PhysicalKey`, so NumLock
  does not change it), and `App::on_pad` holds it under the arrows' own rule of who takes a press (§P5).
- The present sets the gate: ctrl, alt, and `captured` where the chat line is open. **An arrow held when the
  line opens pans no more** (it did), and **the pointer on an edge scrolls under the line** (it did not: the
  edges were held off there, a condition the check never asks of an edge).
- A drive names the keypad: `down Numpad4` (§78.1).

### 77.4 The tests, and their red

- `playfeel::tests::the_scroll_gate_is_the_original_s_on_every_swept_row`: the 816 rows enumerated in the
  tool's order, ours' `keys` and `edges` against the pin. **Red first, ours as it stood: 76 of 816 rows part**,
  the keypad's 20, the arrows under a capture or a modal count 40, the edges under a capture 16. The first:
  `keys 64, ctrl false alt false shift false modal false capture null: the original 8, ours 0`.
- `driven::scroll::the_keypad_pans_and_a_capture_holds_the_keys_and_no_edge`: through the window's door on a
  started game. Each keypad key moves the camera exactly as its arrow, and stops when let go; the other five
  digits and ctrl with keypad 6 move nothing; a line opened over a held arrow stops it; the left edge scrolls
  under the line.
- `drive::tests::a_line_is_the_window_s_events` holds `down Numpad4`.

### 77.5 Ours, not the original's

- **Which of ours' windows is a capture.** Ours' chat line is taken for one. ~~No window of ours is taken for a
  modal one~~: the line, the diplomacy screen and the menu are, since items 5399 and 5408 (§77.8, §77.9).
  ~~The page stops the whole advance as before.~~ The page is never over a game (§77.9).
- **Who takes a press.** A keypad key pressed under the line or the page is not held, as an arrow is not (P5).
  The original's `keystate` holds every key and the check alone decides.
- The pan's rate and the edges' own conditions are untouched (F11, F12).

### 77.6 Confidence, and what is not established

- **Backed by the original's own run**: the gate's 816 rows, on one packet. The key half reads no state but the
  swept fields, so one packet answers it.
- **One reading**: that the check's early returns are no part of ours' question.
- **Not established**: ~~which windows raise `Window::modal_count` while a game shows~~ (§77.8 reads the
  chat box's and the diplomacy screen's, §77.9 every caller; ~~whether ours' page, standing for the original's
  options window, should hold the keys off and not the edges is still open, parked 5384b~~: it stands for none, §77.9). Which of the original's windows take `key_capture`, its chat entry among them: no writer of it is cited here,
  because none is traced (parked 5384d). Who writes
  `keystate[0x11]` and `[0x12]`, so whether either ctrl key and AltGr set them. ~~What a keypad digit does besides
  panning (parked 5384a)~~: it is the top row's digit in both, §113.6 (item 5525). The right, top and bottom edges were not swept, and the listing's edge
  conditions under a drag (the console `dragging` passes an edge at once, ours holds every edge off while the
  left button is down; parked 5384c). ~~The minimap's plane patrol (5373a) is not built.~~ Built, §77.7.

### 77.7 The minimap's plane patrol, run on a packet (item 5399, F10)

`WorldMap::on_right_up@008c7050` is the minimap's right release. Past its gates (the selection's
`Group::can_activate`, the point inside the map, no spot being picked) it reads shift, ctrl and alt, sets the
minimap's queue (§33.1), and for a unit selection takes three arms in order: a trader's search (a leader that is a
caravan; ours does not take it, parked 5399a), then `GroupData::count(COUNT_DOMAIN, 4)`: **with a plane in the
selection `issue_patrol(x, y, queue)`, whatever the keys**; without one the attack-move under ctrl and the move
without (§35.1).

**The oracle.** `tools/recomp/minimap_right.py <install> <packet> <out.tsv>` runs it under `step4.py` on a packet
from slot 1's seat, the seat and the group poked as `right_drag.py` pokes them (§72.1). One function is patched:
`WorldMap::get_mouse_loc@008d26a0` writes the row's world point and answers 1, because which point a minimap pixel
names goes through the minimap's own camera, which is renderer state (F23's question). `step4.py`'s `GetKeyState`
answers held for the virtual keys `STEP4_KEYS` lists, so six key sets run: none, shift, ctrl, alt, ctrl and alt,
shift and ctrl.

On run1164's packet (frame 4528), at the point (36842, 16523), 18 rows, exit 0:

| selection | the original's package, every key set |
|---|---|
| a Bomber (45, `0x130`) | `group(1: 45)`, `patrol(36842, 16523, queued)`; queued 2, 1 under shift, 0 under alt; ctrl changes nothing |
| a land unit (0, `0x4b`) | `group(1: 0)`, `move_to(36842, 16523, 0, 0, orders, queued, −1, −1, 0)`; orders 1, 2 (`ATTACK_TO`) under ctrl |
| the Bomber ahead of the land unit | `group(1: 45, 0)`, the Bomber's `patrol` on every row |

**Built.** `Event::MapRightPress` asks `View::has_plane` before ctrl and mints `Patrol { x, y, the minimap's queue
}`. `input::tests::minted_a_minimap_press_as_the_original_on_every_row` pins the 18 packages as `MINIMAP_RIGHT` and
encodes ours' (`rondata::commands::encode`) against each. **Red first: 12 of 18 parted**, every plane and mixed row,
ours minting `move_to` (the first: `plane none: the original 0001012d000aea8f00008b40000002, ours
0001012d0007ea8f00008b40000000000000000000000102ffff00`). The six land rows agreed before and after.

**Ours, not the original's**: ~~`has_plane` reads the members on the map (§74.3)~~ none (§77.10). **Not established**: ~~the trader's
arm on the minimap (5399a)~~ (built, §77.10), and every gate before the keys (a picked spot, the `prefs & 0x400` arm, a selection
that cannot activate): one reading.

### 77.8 Which of ours' windows is modal (item 5399, F15)

`Window::modal_count` has one incrementing writer, `Window::set_modal@00a55460`: a window that is not already the
modal one is pushed and counted before its flags are read, so flag 2 (no blocking loop) counts it as surely as a
blocking call. `Window::release_modal@00a552c0` uncounts it. The windows a game shows that reach it through their
vtable's slot `+0x3c0` (`Window::set_modal` in each one's table, `vtables.txt`):

- **the chat box**: `ChatBox::exec@0093cf80` ends `set_modal(2)`; `ChatBox::on_key_click@0093d760` releases it;
- **the diplomacy screen**: `IFaceDiploBase::update_visibility@00801d00` shows it and calls `set_modal(2)`, and
  hides it after `release_modal`;
- the options window (`OptionsWin::exec@0082a6e0`, flag 2 while playing), the objectives (`ObjectivesDlg::exec
  @007bec20`) and a pulldown (`PullDown::show@005289b0`), which ours does not have as windows. ~~Ours' page stops
  the whole advance, edges too (parked 5384b).~~ Ours' page is never over a game, and the menu, which this list
  missed, is modal too: §77.9.

**Built.** The present's gate counts ours' line and ours' diplomacy screen modal. The line was held off already as
the capture; **the diplomacy screen was not: an arrow held under it panned**, and does not now. An edge still
scrolls under it, as the check asks no modal count of an edge (§77.2's 48 rows).
`driven::scroll::the_keypad_pans_and_a_capture_holds_the_keys_and_no_edge` opens the screen with F9 and holds the
arrow: red on ours as it stood (`a held arrow panned under the screen`), green now; the edge scrolls under it, and
the arrow pans again once it is shut.

**Confidence.** The check's answer under a modal count is the packet's (§77.2). That these two windows raise the
count is one reading, of their openers and of `set_modal`; no packet holds either open.

### 77.9 Every caller of `Window::set_modal`, against ours' windows (item 5408, F15)

**The lister.** All 156 vtables in `vtables.txt` with a slot `+0x3c0` name it `Window::set_modal`, and the
three overloads (`@0041b680`, `@0043c6f0`, `@0043c750`) each forward to that slot, so its callers are the 51
call sites through `+0x3c0` in the export (a grep of `+ 0x3c0))`: 52 functions, less `ConquestRewardWin::init
@00758e60`, whose `+0x3c0` is a field) and 15 direct calls in 13 functions (`Window::set_modal(`).

| the original's window, opened over a game | its flag | ours | held by |
|---|---|---|---|
| the chat box, `ChatBox::exec@0093cf80` | 2 | the line | (1), (2) |
| the diplomacy screen, `IFaceDiploBase::update_visibility@00801d00` | 2 | the diplomacy screen, F9 | (1), (2) |
| **the game menu**, `MainMenuBase::exec@0059ac80` (`MainMenu::go@00599e20`, option 89) | 3 | the menu, Escape and F10 | (1), (3) |
| the end window, `EndGameWin::exec@0083bcc0` (`Game::process_end_game@00591ce0`) | 2 | ~~no window: a banner~~ the end window, at the game's end (item 5416) | §81's (1), (2) |

**Over a game, and no window of ours**: the options (`OptionsWin::exec`), achievements (`AchieveWin`),
credits (`CreditsWin`) and workshop (`WorkshopWin`) windows, each flag 2 while `playing`; the objectives
(`ObjectivesDlg`, 2), a pulldown (`PullDown::show`), the load window (`LoadWin::exec`, 0, and 3 by its direct
call; `LoadWin::on_key_click`), the tip window (`IFaceTipWin`, 2), the report (`GameReportWin`, 2, off the end window), a popup
(`BasePop::exec`, `Popup::on_modal_end`) but the two in §85.1's rows, the tutorial's two (`TutorialWin`, `TutorialPromptWin`) and the
multiplayer drop (`DropControl::process_need_syncs`). **Never over a game**: the frontend and its loading
(`SetupWin`, `TopMenuSelection`, `Game::run`'s two, `AboutBox`, `SkillTestWin`), Conquer the World (17), the
editor and the script debugger (`IFaceEditorTypeEditor`, `TerrainWin`, `ScriptEditor`'s two, `ScriptLogWin`,
`WatchEditBox`, `TriggerFuncBrowser`, `ParamRegisterWindow`, `SectionProfWin`), GameSpy (8) and the
workshop's three. **Ours' page is never over a game**: it opens at launch and at `return_to_lobby`, which ends
the play, so it stands for the frontend and for no window of this list (5399b's premise).

**Built.** The present's gate counts the menu modal. **Red first**: (3) with ours as it stood, `a held arrow
panned under the menu (F10)`, `loc_x` 3168 to 3684; (1) 2 of 32 states parted, the menu's with ctrl and alt up.

- (1) `driven::scroll::every_window_of_ours_holds_the_keys_as_the_original_s_and_no_edge`: none and the three
  windows, each opened by its own key, × ctrl, alt and shift as the window delivers them. A held arrow pans
  across a present only with no window and ctrl and alt up; the left edge scrolls under all 32. This drives the
  present's own edge path, where the sweep's 48 edge rows read `KeyScroll::edges` (`pass-1225-reader-c.md` F2).
- (2) `driven::scroll::the_keypad_pans_and_a_capture_holds_the_keys_and_no_edge` (§77.4, §77.8).
- (3) `driven::scroll::the_game_menu_holds_the_keys_and_no_edge`: by F10 and by Escape, an arrow and keypad 6
  held pan nothing, the edge scrolls, and shut, the arrow pans.

**Confidence.** That the edge scrolls under a modal window: `Game::loop_render@005917e0` calls `check_scroll`
whenever `render_phase` is over 0, outside its `modal_idle` branch; a reading. Which window shows over a game
is a reading of each opener's name and caller, traced only for the four in the table. **Not established**:
whether `render_phase` stays over 0 while the menu pauses a game. ~~The end window's hold on the keys is F38's:
ours paints a banner with no window and none of its four buttons (its `on_button_clicked`:
achievements, close, the report, quit), and only its close releases the count.~~ Built by item 5416 (§81). The
four buttons are Examine Map, Game Stats, View Playback and Quit; the report has no button.

### 77.10 The minimap's trader arm (items 5407, 5410, F10; parked 5399a)

For a leader that `is_caravan`, the arm asks `find_building(x, y, 0, −1, 0xc00, 0, 2, 0x19e, 0)` at the press's
and the release's points: any slot, `circle_radius[4]` cells, live and built, **a city** (`is(VILLAGE, 0)`). One
found: `verify_trade` refuses, or `issue_trade(first, who, second or −1, the second's slot, queue)`; none: §77.7's
move. `minimap_right.py --traders` ran it on run1164's packet, 40 rows (item 5407). **Built** (item 5410):
`View::leads_caravan`, `View::city_near`, the arm ahead of `has_plane`; `MapRightPress` carries both points. On
ours' walk of run1164's game at the packet's frame: **40 of 40** (`MINIMAP_TRADER_AGREED`; the arm off, 8). Ours:
~~the window still sends a minimap drag as the main view's (`main.rs`)~~ none. Item 5413: the press's window owns the
release (each takes the capture), so `MapRightPress` carries both points, or nothing off the minimap
(`driven::map_right`); `has_plane` counts a plane off the map: §77.7's rows on the walk, 18 (6 before). The story:
the journals.

## 78. A drive: the window's events read off a file (item 5389)

*2026-12-19, the night row `night-drive`. An instrument, ours: the original has no such flag and nothing here is
read from it. No score line moves; `Play:` and `Client fidelity:` hold rows a drive can now put under an eye.*

The binary's still is an idle game's, the tests' driver (`driven::Driver`, item 5292) draws nothing, and a real
window wants a hand and a display. `client --drive FILE` is that hand: FILE's lines are the events a window
delivers, steps of its clock and stills' names, run with no window, no grant and no display.

### 78.1 The grammar

One act a line, its fields split on blanks. A line whose first character is `#` is a comment; there are no
trailing comments (`#` is a key). The whole file is parsed before any of it runs, and a line that does not parse
refuses the file with its number (`drive::parse`, `drive::line`).

| line | what is delivered |
|---|---|
| `key K [C]` | K down, then K up. K is a name (`Enter`, `Escape`, `Space`, `Tab`, `Backspace`, `Delete`, `Insert`, `Home`, `End`, `PageUp`, `PageDown`, `Up`, `Down`, `Left`, `Right`, `F1` to `F12`, `Shift`, `Control`, `Alt`; `Numpad0` to `Numpad9`, `NumpadDecimal`, the keypad's digit, delivered as its character with the digit beside it, §77) or one character, as winit names the key under the modifiers held. C is its character without them (winit's `key_without_modifiers`, which the unit cycles key on, §55): `key > .`. Left out, it is K's own character in lower case, and none for a named key |
| `down K [C]`, `up K [C]` | one half of it |
| `mods [shift] [ctrl] [alt]` | the modifiers held from here on, the window's `ModifiersChanged`; `mods` alone lets them go. It presses no key: a drive that wants the Shift key's own event writes `down Shift` |
| `move X Y` | the pointer at a pixel of the window |
| `press B`, `release B` | a button down or up where the pointer stands: `left`, `right`, `middle` |
| `click B X Y` | `move X Y`, `press B`, `release B` |
| `drag B X0 Y0 X1 Y1` | `move X0 Y0`, `press B`, eight moves in equal steps along the line (`drive::DRAG_MOVES`), `release B`. No time passes; a drive that wants the box drawn writes the press, the moves, a `still` and the release itself |
| `wheel N` | N lines of the wheel, signed |
| `resize W H` | the window's inner size |
| `focus on`, `focus off`, `enter`, `leave` | the window's focus, and the pointer entering or leaving it (the edge scroll reads both) |
| `tick MS` | the clock on by MS milliseconds, a present every 16 ms (`drive::PRESENT_MS`) and one on the last |
| `resign` | the seat's player resigns (§111.4) |
| `still NAME` | a present at the clock as it stands, and the frame it would draw written to `NAME.bmp`. NAME is letters, digits, `-`, `_` and `.` |
| `where` | prints what stands where and delivers nothing: on the page each line's row at its middle; in a game the end window's buttons, the menu's, the bar's cells, the plain boxes, and every unit and building on the screen with its pixel. The pixels a drive's author needs |

`client --drive FILE [--drive-out DIR]` opens as a window does: with `--lobby` on the page, without it on the
pair's game at `--frame`. `--size` is the window's size. The stills go under `--drive-out`, else beside FILE.
`--drive` refuses `--still`, `--headless`, `--silhouette` and `--page-still`. The run prints each line as
`DRIVE <number> <text>` before what it caused, so the client's `ORDER`, `LOBBY` and `SAVED` lines follow the
line that made them; each still prints `STILL <path>: <state>`: the page or the frame, the window's size and
clock, the pointer's pixel and its cursor's number (P22: no pointer is drawn into a still), the camera and
the selection. A drive stops where the window would close. A drive that saves should name `--saves`, or the
menu's SAVE GAME writes among the person's own.

### 78.2 Where a line enters, and what a still is

**One door.** `window_event` now takes winit's fields off its event and does nothing else with it: it makes a
`Delivered` (the resize's size, the key with its bare character and its state, the modifiers' state, the
pointer's position, the button and its state, the wheel's delta, the focus, the redraw) and hands it to
`App::deliver`, which holds every arm `window_event` held. A drive's line makes the same `Delivered` and calls
the same function. Three things stay in `window_event` because they need the event loop: the close, the
pointer's image (`show_pointer`; its number is `App::pointer_number`), and the present's surface.

So a drive enters above the tests' driver, which calls `on_key`, `on_mouse`, `on_moved` and `tick` and sets
the modifiers and the bare key on the fields: the arms for the modifiers, the wheel, the resize, the focus
and the pointer's entering had no caller but winit. A drive walks them.

**One frame.** `App::compose` is the frame the window shows: the page's lines while the page is up, else the
game under its HUD and its live overlay (the marquee, the order's mark, the tooltip, the menu, the end's banner,
the diplomacy screen). The present draws it onto the surface, ctrl alt S's shot (§75) reads it back, and a
drive's `still` reads it back: one call, three callers. A `still` first delivers a redraw at the clock as it
stands, as every frame a window draws follows its tick (the pause's clock and the panel's tick are set there).

**The seat** (`drive::seat`). With no window the client holds a device on no surface (`App::off`), the minimap
is laid on it as `resumed` lays it, `--size` answers for the window's size and the clock starts at 0 ms and moves
only on a `tick` line (`Bare`, item 5292's). `adopt_world` lays a new game's minimap on that device, as it does
on a window's. Nothing is delivered that the file does not say: a drive that wants the edge scroll says
`focus on` and `enter`.

### 78.3 The tests, and their red

`drive::tests`, with an install (they print `skipping:` and pass without one):

- **`a_line_is_the_window_s_events`**: each line of §78.1 is the `Delivered`s it names; ten malformed lines are
  refused; a bad line refuses the file by its number; a line keeps its number past blanks and comments.
- **`a_drive_of_three_events_is_held_to_its_stills`**: `key Up`, `key Enter`, `click left 960 437` on the
  harness lobby's page, a still after each. The page's still (the list, the cursor on Start) is pinned by
  FNV-1a of its file, `0xeadd1b2cdcc8b228` (`0xc3d4d3646a8473f4` until §78.6's mend of the page reworded
  it); each still is a whole 1920 × 1080 picture (6,220,854 bytes); each event changed the picture; a second
  run of the same text writes the same bytes, still for still. **Seen red**: with `key Down` for `key Up` the
  page's still read `0x93b4fc7adcf48c18` against the first pin. The pin moves when the page's text or the
  overlay's font does, and on nothing the renderer's rows count: the two game stills are held to each other
  and to the second run, never to a number.
- **`a_drive_mints_the_tests_driver_s_orders`**: one walk, twice. The tests' driver by its own methods (Up,
  Enter, a second of ticks, a press on the Scout, a right press on the ground, a press on the city, a press on
  the first cell of its bar that trains) and the same events as a drive's text through `drive::run`. Both mint
  2 orders on the same frames, the orders print the same, and the recording each would save
  (`Recording::save_to`) is the same file, 59,256 bytes, byte for byte. **Seen red**: the drive's right press
  one pixel lower gave "the drive's recording (59256 bytes) is not the tests' driver's (59256 bytes)". The test
  keeps a second arm that moves the press forty pixels and demands the files part: the comparison can fail on
  every run.

### 78.4 The first drive, and the pass's

`tools/drives/first.drive` walks what the night row could not: the page at two sizes and scrolled, Start by the
mouse, a selection, a move order, a Farm placed, a box, the menu, a save, the diplomacy screen, the wheel, an
arrow, a pause, the edge, a load, another size; 26 stills. `zsh tools/pass_look.sh <pass dir> --drive FILE` runs a drive beside the
pass's eight stills: `look/drive/<name>.bmp`, `look/png/drive-<name>.png`, the client's lines in
`look/drive.txt`. What its stills showed a person is the journal's (`docs/journal/2026-12-19-item-5389.md`).

### 78.5 Confidence, and what is not established

- **Backed by a test**: the grammar; that a drive's events mint what the tests' driver mints for them; that a
  drive is repeatable to the byte on one machine.
- **By construction, no test**: that `window_event`'s translation is field extraction alone. winit's `KeyEvent`
  cannot be built outside winit, so no test hands `window_event` a key.
- **Not established**: that a real window delivers what a drive's author writes. A real pointer sends a move
  for every pixel, a real key repeats while held, and a real window opens with a resize and a focus; a drive
  sends what it is told. The stills are this machine's GPU's, and the byte equality of two runs was seen here
  only.
- **Not drawn**: the pointer (a still's caption carries its cursor's number). No sound: a drive opens no
  audio engine.
- **Not reached by the first drive**: the end of a game said on screen (P17), a fight, a double click, a
  rally point, the chat line and the console, the 269 keys. Each is a drive someone writes.

### 78.6 What the first drive found, mended or left (the item's second landing)

Of the ten things the first drive's stills showed (the journal's D1 to D10), four were taken up the same
night, each held by a drive in `drive::tests` seen red before its mend.

**The opening page (D1), mended. The page is ours: the rule was its own last two lines.** It drew 50 of the
harness lobby's 52 rows at 1920 × 1080, not "Remove the last seat" and not "Start"; Enter on a setting row
and the wheel did nothing; and a press moves the cursor and steps the row's value, so a mouse reached Start
only by changing a setting. Now:

- **Start is not scrolled.** It stands in the list's last line whatever the window shows (`Page::window`,
  `Page::lines`, `Page::row_at_line`), so every page a window opens on draws it, at any size.
- **A 1080-line window has room for the harness lobby whole** (`lobby::room`: the text lines less seven, 53
  rows at 1080 and 33 at 720; it was less ten).
- **The wheel scrolls the list** a row a line and holds it there (`Page::scroll`; the window's `MouseWheel`
  arm, which was the game's alone). It moves neither the cursor nor a setting. A key that moves the cursor
  lets the list follow it again. When rows stand outside the window, the line under the title counts them
  (`N ROWS ABOVE AND M BELOW: WHEEL OR UP/DOWN`).
- **A press leaves the rows under the pointer** (`Page::hold`, in `page_click`): the list no longer jumps to
  centre the row pressed.
- **Enter plays from any row** but "Add a seat" and "Remove the last seat", where it is the row's act, as
  before; the page's last line says both. `keys_for` presses Enter on those two rows only, so no replay
  of a lobby changes.

Held by `the_opening_page_does_what_its_last_lines_say`, at 1920 × 1080 and 1280 × 720: a press where the
opening page draws Start starts the game the page opened on (`App::opened` equals the page's choices as it
opened); Enter on the opening row starts it; `wheel -100` draws "Remove the last seat" with Start still
drawn, the cursor on row 0 and the choices untouched, and `wheel 100` comes back to the first row; Down walks
the cursor through all 52 rows and each is drawn. **Red before the mend**: "at 1920 x 1080: the opening page
draws no Start".

**The frame a window's game starts on (D10), mended.** `--frame` defaults to 3294, the photographs' frame,
for a still; the page's Start read the same field, so `client --lobby` with no `--frame` ran 3,294 frames
before handing the game over. Start now reads `--frame` only when the command line gave one
(`Args::frame_named`), else the game's start: frame 1 under a recording, which every window game has, frame
0 where the lobby cannot be recorded. Held by `a_window_with_no_frame_named_starts_at_the_start` (Up and
Enter: frame 1; with `--frame 40`, frame 40). **Red before the mend**: frame 3294.

**The placement (D3), mended, on two addresses.** §39's ghost drew the footprint's outline in the owner's
unit colour on a clear site and in red on a refused one, and slot 0's unit colour is red, so a person in the
first seat saw one ink on both; and a press on a refused site minted a `build` the sim then dropped.

- **The colour.** `BuildTypeOut::draw_template@00634250`, which `Options::draw_cursor_follows@00723c00`
  calls for the type under the cursor, fills a table of eleven colours from the named constants (in order:
  `YELLOW`, `DARK_GREEN`, `GREEN`, `WHITE`, `RED`, `GREEN`, `GREEN`, `ORANGE`, `ORANGE`, `RED`, `RED`) and
  draws each tile of the footprint in one entry. It asks `BuildTypeData::blocked_site` once for the site.
  With no verdict a plain tile takes entry 5 or 6 by its parity, both `GREEN` (a gather type's tile takes 0
  to 3 by what it would gather). With a verdict every tile takes entry 7, `ORANGE`, when the verdict is one
  of eight (`BLOCKED_CITY_RADIUS`, `_ONE`, `_ONE_OTHER`, `_FARM`, `_CITY_DISTANCE`, `_FORT_DISTANCE`,
  `_FORT_CITY_DISTANCE`, `_WONDER`), and entry 4, `RED`, otherwise. Ours draws the outline, not the tiles
  (`hud::ghost_colour`): green on a clear site, orange for those eight verdicts, red for every other.
- **The press.** `Options::picked_spot@00721c40`'s cases for the three build options call
  `GroupData::validate_build@00708620` and return when it answers 0, before anything is issued and before
  the pick is reset. `validate_build` snaps the point (`snap_center` with the group's owner), asks
  `blocked_site` with that owner, and on a verdict plays `S_INVALID_BUILD_LOCATION`, adds `say_blocked`'s
  line to the feedback in red, and answers 0. Ours (`Input`'s build arm): with the walk in view, a press
  whose snapped site `Sim::blocked_site` does not clear mints nothing and leaves the build armed.

Held by `the_placement_tells_refused_ground_and_a_press_there_places_nothing`: a Citizen selected and the Farm
armed by F; over open grass the still holds green ink within 150 px of the pointer and no red, over the
capital's own buildings red and no green; a press over the capital mints nothing and the Farm stays armed;
the next press, on the grass, mints the `build`. **Red before the mend**: "over open grass the footprint is 0
green pixels and 1016 red".

*One reading, no second reader, and no capture has played a refused press.* Not built, each the original's:
the tiles and the type's model over them; the gather types' entries; the sound and the feedback line. The
three inks are ours: the constants' bytes were not read.

**The build page (D2), built the same night as item 5392: §79.** The second landing left it with its cause
(a build page laid no cells, `docs/RENDERER.md` §6.28's own words; the text roster stood in).

### 78.7 A site the leader cannot pay for (item 5395)

`GroupData::validate_build@00708620` has a second 0. On a site `blocked_site` clears it calls the type's
vtable `+0x84`, `TypeData::can_pay_cost@00667570`, and answers 1 only where that pays; else it calls
`LeaderOut::warn_resources` and answers 0, and `Options::picked_spot@00721c40` returns as it does for a
refused site: nothing issued, the pick standing. Ours minted the `build` and the sim dropped it
(`PlaceFail::Cost`). Now `Input`'s build arm asks `Sim::place_building`'s own test (`building_price`,
`cost::can_pay`) after the site's, mints nothing where it fails and leaves the build armed. Held by
`a_site_the_leader_cannot_pay_for_places_nothing`, by a drive on an emptied stockpile; **red before**: the
press minted `Build { build: 417 }`. *One reading. Not built: `warn_resources`' line and sound.*

## 79. A citizen's build page as the bar's cells (item 5392)

*2026-12-19, the night row `night-drive`, on `steer`'s word. The page's content was §32.6's; this section is
where each button stands and what a press on it sends. `docs/RENDERER.md` §6.28 points here: that section has
no room under its ceiling.*

Until this item a build page open laid no cells: `Input::bar_selection` handed the bar no selection, and the
page's buttons were the text roster's boxes, six a row across the bar, the minimap and the unit's panel
(§78.6, D2). Now the page is the bar's cells, each building's picture in its cell, and no box stands.

### 79.1 The layout, and what on disk gives it

**The pages on disk give every cell.** `~/ron-data/pages/*.tsv` is `panels.py --citizens` over 18 packets
(run1579 on), two citizens each: for each citizen and each of its three pages, every add with the cell
`Options::add` was passed (columns 7 and 8). Over the 18 files, 36 citizens and 108 pages:

- **A building's cell is its type's, one cell a type.** 41 building types appear, each at one cell on every
  page that holds it, and that cell is the record's `GRID_X`/`GRID_Y` in `buildingrules.xml` (the Farm (0, 1),
  the Library (0, 0), the University (4, 0), the Barracks (0, 0) on its own page). The rules' own comment
  says what the field is: "Column in which building's button appears on build menu".
  `frame::slots::SlotArt::build_grid` reads the rules.
- **The three turns stand at three cells on every page**: `BACK` (2, 3), `NEXT` (3, 3), `CANCEL` (4, 3), added
  after the buildings in that order (`frame::slots::TURN_CELLS`).
- **The adds come in the roster's order** (`Roster::build_pages`, §32.6), buildings by type, and two may name
  one cell: the Oil Well and the Oil Platform are both (3, 1) on the first page.

`input::tests::a_build_page_s_cells_are_the_original_s_k_of_m` holds it: every add of every page on disk
against ours, **`HUD_BUILD_PAGE_CELLS` 1,797 of 1,797** (seen red on its unset pin).

**No photograph with a build page open was found** (`docs/RUNS.md` names none). The cells are the bar's own
grid (`num_x_slots` × `num_y_slots`, 5 × 4), the one a citizen's standard cells stand in and three photographs
hold, so nothing here is laid by guess; what no photograph holds is the pictures as drawn (§79.4).

### 79.2 What is built

- **The page's slots** (`frame::slots::page_arm`): page `k`'s buttons, each `(option k, type, disable)` at its
  type's cell, then the three turns, placed by `frame::slots::place`, `IFaceOptions::setup_selected@008165b0`'s
  three loops as every other panel is placed: the first add of a cell stands, so the Oil Platform is not drawn
  where the Oil Well is offered. A building whose record writes no cell is added at (−1, −1) and takes the
  first free cell (no type on disk is one).
- **Which page** (`Input::bar_page`): the open page, for a unit selection holding one of the slot's own
  citizens, the selection `Input::panel` offers the pages to.
- **One door for the window** (`frame::laid_slots`, `frame::laid_cells`): the slots and cells the window
  draws, presses and hovers. The draw, the press and a drive's `where` call it; the three had each asked
  `bar_cells` with `bar_selection` and added the skull.
- **A cell's press** (`hud::Cell::event`): a building's cell sends `Event::Place(type)`, what its roster box
  sent and what its key sends where it has one; a turn's sends `Event::Page`. A greyed cell (`disable`)
  sends nothing, as every greyed cell.
- **No box stands** (`hud::page_laid`): with the page's cells laid the roster's rows, the menu's F and B
  boxes and the plain EXPLORE and GARRISON boxes stand down, drawn and pressed alike. The keys stay.

### 79.3 The test, and its red

`drive::tests::a_build_page_is_the_bar_s_cells_and_a_cell_arms_as_its_key_does`, by a drive. A Citizen
selected, the Build cell pressed: the Farm's cell is laid at (0, 1) and the turns at their three cells; no
roster box stands; then a press on the Farm's cell and a press on the grass, against F and the same press on
a second client. Both mint one `build` on the same frame, and the two recordings are one file, byte for byte.
**Red before the build**: "the Farm's cell: []", no cell laid.

### 79.4 Confidence, and what is not established

- **Backed by the disk**: each building's cell and the turns' cells (the K of M above). The files hold the
  adds, the cells `Options::add` was passed.
- **One reading**: that `setup_selected` places a build page as it places any panel. The files do not hold
  the placed panel, so the Oil Platform's absence is the loops' word, not a packet's.
- **Not established**: the pictures as drawn. A building's picture is cut from its page as an upgrade's cell
  is (`SlotArt::picture`); no photograph holds a build page, so no pixel is compared. A greyed cell's picture
  is the bar's, moved (−1, −1); **ours**: where that move leaves the page (a picture in its page's first row or
  column, six of the first page's fourteen) a build page's cell is drawn unmoved on that axis, where the bar
  elsewhere draws nothing. What the original samples at −1 is not read.
- **Not established**: `options_disabled`, which `place` does not build; a page with more buildings than
  cells (none on disk); whether a nation's page differs (the 36 packets are the lobbies on disk).
- **Ours**: the page stays open after a placement, as it did; what the original shows then is not read.

## 80. The help keys, option 126 (item 5400, `docs/PLAY.md` P21)

P21 moves **275 of 360 → 279 of 360**. The four bound entries of option 126 `OPTION_TOGGLE_HELP` are answered. They
are 114 `OPTION_TOGGLE_HELP` (ctrl Z) and 116 to 118 `OPTIONS_HELP_LOW`, `_MEDIUM` and `_HIGH` (ctrl alt 1 to 3). The
unanswered count falls from 85 to 81. Their groups now lead with the console's two, then 24, 34, 36 and 44 at two
each. ~~The three other groups with an option (24, 34, 36) are not begun.~~ Option 24, and option 23's one entry, at
§80.6 (item 5411): 282 of 360. Option 34 at §80.8 (item 5417): 284 of 360.

### 80.1 The arm, read

- **`Console::exec_keymap@007c2ce0`** sends the four to its switch's default (114 to 118 are past the byte table's
  `0x6f`). On a key press it plays `S_FEEDBACK`, as for §76.6's six. It then calls `Options::exec@0072c4b0` with
  `keymap_options[e][0]`, 126, and `LeaderData::get_key_type@006d6ac0(126, keymap_options[e][1])`. That function
  returns a negative object as it is, so 114's object is −1. 116 to 118 carry 1, 2 and 3: no type the function
  rewrites, so they pass through unchanged (the lister prints them in its last column).
- **`Options::exec@007188c0`**. Its first switch has no case for 126. Its common block stores the option as the
  panel's own and sets `selecting_spot` 0. It also clears the instructions message, calls `Cursors::set(−1)`, sets
  `drop_type` −1 and sets the camera's `follow` 0. Its second switch takes `case 0x7e` (shared with `0x7f`, which
  steps down). With a negative object, `prefs.verbosity` becomes `(v + 1) & 3` (the decompiler's sign fix-up does not
  apply to a level that is never negative), and 0 is then read as 1. So ctrl Z walks low, medium, high, low. With an
  object, the level is that object, 3 at most. The arm then writes `loc_str_array +0xead8` and the level's name
  (`+0xd930`, `+0xdb4c`, `+0xdb60`, `+0xdb74`) through `MessageWin::add_message` in `RED`, and plays
  `S_PREF_CHANGE`. Those strings are `translated_strings.xml`'s `Help Text Detail: ` and `OFF`, `LOW`, `MEDIUM`,
  `HIGH`, the offset over `0x14` counted from 1, as `Sell:` at `+0xa014` is. The tail of the function issues only the
  market, treaty and diplomacy orders, so the press mints none.
- **What the level governs that ours draws.** `Scene::set_help_type@008be140` returns under verbosity 2 before it
  writes a line, so a typed button shows no help at low. `Scene::load_help_key@008bd7f0`'s third read takes the high
  suffix (`int_str_array +0x1b97c`, `rondata::help::SLOT_V`) at 3 and the other (`SLOT_NV`) under it. A new profile's
  level is 2 (`rondata::help::DEFAULT_VERBOSITY`).
- **The sounds.** `SoundGlobalCat`'s `S_FEEDBACK` is 0x25 and `S_PREF_CHANGE` is 0x60.
  `dynamic_initializer_for_'sound_global_cat_names'@00410fc0` writes `FEEDBACK` and `PREF_CHANGE` there, which are
  `Data/soundglobals.xml`'s keys.

### 80.2 What is built

- `wholekey::HELP`, the four `(entry, key, object)`, and `Action::Help { entry, object }`, which `wholekey::action`
  gives in enum order with the other tables. `wholekey::next_verbosity` is the arm's arithmetic.
- `App::verbosity`, a new profile's 2. It is a profile's, so `forget_the_last_game` leaves it. `main.rs`'s whole-key
  arm handles `Action::Help` in four steps: `Input::exec_no_option` (the common block), `App::play_feedback`, the
  level, then `App::play_pref_change` (`PREF_CHANGE`). It then returns, so no arm below reads ctrl Z or ctrl alt 1 as
  a letter or a hot key.
- `hud::Names::help_high`, the typed help at 3 (`hud::help_by_type` now takes the level). `Names::help_at` gives none
  under 2, `help` at 2 and `help_high` at 3. `playfeel::tooltip_for_hover` takes the level, which the window passes
  through `LiveOverlay::verbosity`.
- `play::keys::answered` takes the four. `ORIGINAL_KEYS` is (279, 360). `UNANSWERED` is −1 2, 24 2, 34 2, 36 2 and
  44 2, 81 in all. `OPTION_TOGGLE_HELP` is 126.

### 80.3 The tests, and their red

- `driven::keys::the_help_keys_set_the_help_s_level_here` runs on a started game. One of slot 0's units is selected,
  page 0 is open, and a placement (424), a Move pick, a craft and a garrison are armed. Seven presses go through the
  window's own key path: ctrl Z three times from medium (high, low, medium), ctrl alt 1, 3 and 2, then ctrl Z. Each
  press must leave the four arms cleared, the page and the selection as they were, no event fed, no order issued
  and nothing else moved. It must ask once each for `FEEDBACK` and `PREF_CHANGE`, and leave the level the original's.
  **Red on ours first**, before the arm was built: all seven fed their key to `Input::event` (`changed [fed]`) and
  left `armed (Some(424), Some(9), Some(0), true)` with `sounds (0, 0)` and the level unmoved; `left: [0, 1, 2, 3,
  4, 5, 6]`, `right: []`.
- `play::keys::tests::the_help_keys_by_exec_keymap_s_arm` checks `HELP` against the install's option-126 entries,
  entry for entry with their keys and objects. Each entry must take `Arm::Default`, be the first mode-0 entry on its
  key with no entry of another mode a game reaches there, map to `Action::Help` with its object, and be answered
  once. The test also holds the PDB's `OPTION_TOGGLE_HELP` 126, `S_FEEDBACK` 0x25 and `S_PREF_CHANGE` 0x60.
- `playfeel::tests::a_hover_s_help_is_read_at_the_help_s_level` hovers every `TypeIndex` of the three tables (578)
  at each level. Low shows no help. Medium and high equal `help_by_type` at that level. Medium has help on 350
  types, and high differs from it on 21.
- The key-count tests (`the_original_s_keys_are_answered_k_of_m`, `the_unanswered_entries_by_the_option_each_reaches`,
  `the_play_list_s_keys_cell_is_the_pin`) hold the new pins.
- **Seen red by mutation**: the item's journal quotes each red (`docs/journal/2026-12-19-item-5400.md`).

### 80.4 Ours, not the original's

- **No message window.** Ours draws no `MessageWin` line, so `Help Text Detail: MEDIUM` is not shown. The press is
  heard (`PREF_CHANGE`) and seen in the next tooltip.
- **The level is not saved.** The original's lives in the player profile and is written with it. Ours starts each
  run at a new profile's 2.
- **Only the typed help reads the level.** Many other readers of `prefs.verbosity` change text ours does not draw or
  draws its own way. They are `Options::describe` (a button's name and description), `MouseOver::describe` and
  `Scene::prepare_mouseover_text` (the mouse-over lines, none under 1), `Scene::render_mouseover_text`,
  `BuildTypeOut::draw_template` and `GoodTypeOut::say_income_bonus`. Ours' tooltip title and cost line do not change
  with it.
- `S_FEEDBACK` is played here as for §76.6's six (parked 5397a still names the rest). No camera follow, instructions
  message or cursor is cleared beyond the pick's, as in §76.6.

### 80.5 Confidence, and what is not established

- **Backed by the executable's bytes** (read on every run): the four entries, their keys, their objects, their arm,
  and the option and sound enumerators.
- **One reading**: the arm's arithmetic (`case 0x7e`), that the common block precedes it, and that
  `set_help_type`'s early return leaves no help line at low. It was not checked whether the scene's help list holds a
  previous button's lines there: the caller (`Options::describe`) was read only as far as its call. No packet was
  taken. The level is a preference no dump prints, and the press mints no order.
- **Not established**: what the 21 types whose high help differs look like in the original's window, and ~~what reaches
  `Options::exec`'s `0x7f` (a step down): no key entry was checked for it~~ (answered by §84.2: entry 115, ctrl
  shift Z).

### 80.6 `OPTION_ADVANCE` and `OPTION_ABOUT`: F, ctrl Up, ctrl Down (item 5411)

P21 moves **279 of 360 → 282 of 360**: 156 `OPTION_FORWARD` (F) and 157 `OPTION_FORWARD2` (ctrl Up), option 24,
and 169 `OPTION_DOWN` (ctrl Down), option 23, whose arm is the same. `UNANSWERED` is 78. **`crates/sim` is touched**:
two public functions, no rule changed.

**Which selections reach the entries** (`KeyMap::lookup@007d4780`, read). A kind of −3 matches a select group that
holds no building (`+0x49`) and whose `SelectGroup::get_num` (vtable `+4`, by `vtables.txt`) is not zero; option
34 adds the leader's `can_attack_ground`. −5 matches when the group's air units less its helicopters (`0x136`) are
not zero. −6 matches a group with a land or sea unit, else one with a helicopter. A kind of −1 always matches. So on
plain F, 156 is the first mode-0 entry for **every selection of units**, a citizen's included: no earlier entry
binds plain F. With the page open, mode 1 is walked first and F is the Farm's (195). **Ours' F Farm key is
retired**: F leaves `play::keys::OURS`; the HUD's Farm button stays, and a press on a unit's build button is now
`Event::Place` rather than its key. On B, 159 reaches only a group whose leader attacks the ground (§73.1). On A,
155 `OPTION_ATTACK_TO` (kind −6, option 10) is ahead of 160 for every group but one of planes alone. 163 (ctrl A)
is the Carrier's (351).

**The arm** (`Options::exec@007188c0`, `case 0x17`, `0x18`, read). It steps `0x480` for 24 and `−0xc0` for 23. It
returns unless `Group::can_activate(1, −1)` holds, `get_num` is not zero and the group holds no building. The
leader is `find_leader`. When the leader's `UnitData +0x80` (group) is not negative and
`GroupData::equals_group_const` holds (one player, one count, the lists equal in order), the point and angle are
`GroupData::get_loc@0070e030` and `GroupData::get_angle` of that group; else the leader's own `+0x10`,
`+0x14` (each xor `0x63637`) and `+0x50` (`UnitData::angle`). `project` steps the point along the angle. The arm
flashes the selection, copies it, drops each live unit that `is_worker` and `is_gathering` (`Group::kill`), plays
`S_MOVE_ACK`, and with members left issues `issue_move_to(x, y, queue, 1, angle, ATTACK_TO, −1, −1, 0)`, the queue
`QUEUE_LAST` under shift, else `QUEUE_FIRST` under alt, else `QUEUE_NEW`.

**What is built.** `sim::Sim::group_advance_from` is the point and angle: `group_loc` and `group_leader_bearing`,
which were already `get_loc` and `get_angle`, or the leader's `pos` and `movement.heading`.
`sim::Sim::worker_is_gathering` is `is_worker` and `is_gathering`, and `gathering_non_flat` now calls it.
`input::Event::Advance { back }` and `Input::advance` are the arm, with `input::ADVANCE` and `ABOUT`; F reaches it
after the page's keys. `wholekey::ADVANCE` is ctrl Up and ctrl Down; the window plays `FEEDBACK`, then the event.
(Item 5427, §84.1: ctrl Up is kind −3, and the window takes it only on a unit selection.)

**The test.** `driven::keys::the_advance_keys_step_the_selection_here` presses F, ctrl Up and ctrl Down on each of
slot 0's units alone at 100 ms. The Scout mints the group and `MoveTo { to: (4479, 32475), set_angle: 1, angle:
0x55555555, orders: ATTACK_TO, queued: QUEUE_NEW, form: −1, width: −1 }` from `(3480, 31896)` (ctrl Down:
`(3313, 31800)`), the step computed in the test from the unit's own record. The five citizens are gathering and mint
nothing. With the page open F arms the Farm; shift F mints nothing. The reds are in the item's journal.

**Ours, not the original's.** The flash and `S_MOVE_ACK` are not played; F plays no `S_FEEDBACK` (ctrl Up and ctrl
Down do). `can_activate` is read as the slot's own selection with a live member on the map or of the air (§80.7):
its pause gate is not applied. `equals_group_const` compares the whole lists, where the original counts
`get_num_const`.

**Not established.** ~~The order's values against the original's own: no packet ran the arm.~~ Run on a packet
at §80.7: 42 of 42. That a fresh unit's `+0x50` is ours' heading is the type record's name, not a diff. ~~Options 34 and 36 are not
begun~~ (option 34 at §80.8): option 36 needs its pick arm (`do_airstrike`) and its spot (`picked_spot`).

### 80.7 The arm on a packet: the original's 42 rows (item 5415)

**Run.** `tools/recomp/advance_keys.py` enters `Options::exec@0072c4b0(option, −1, 0)` under `step4.py` on
run1164's packet (frame 4528). It pokes the seat and select group as `right_drag.py` does, and holds shift or alt
through `STEP4_KEYS`. There are seven cases, options 24 and 23, and three key sets: 42 rows. On slot 0, the Scout is
dead on the packet (`+0x8` bit 0 clear) and the citizen gathers: both mint nothing. On slot 1: one member of army
group 64 alone, the Scout as its group's one member, the first plane in no group, that member with a gathering
citizen, and group 64 whole (76 members, in its list's order: the moved group).

**The value diff.** `input::tests::the_advance_keys_against_the_original_s_packet` presses each row on ours' walk
of the same game (`run1164_walk`, item 5410). `ADVANCE_AGREED` went **30 → 42 of 42**. Before:

| row | the original | ours |
|---|---|---|
| army, 24, none | group of 0x28, `MoveTo { to: (7792, 30870), angle: 0xbcfc0000, queued: 2 }` | group of 0x4c, the same `MoveTo` |
| plane 45, 24, none | group `[45]`, `MoveTo { to: (34930, 14374), angle: 0x03220000 }` | nothing |

The army's point and angle (`get_loc`, `get_angle`; ctrl Down `(9133, 30770)`) agreed to the byte before any change.
So did every lone, one-member and gatherer row.

**What was built.** Two fixes, each read and then diffed:

- `CommandPackage::add_group` writes only live members, and a unit only when `is_captain` holds (`+0x8e` bit 15).
  The army's other 36 are its squads' figures. Ours' arm now filters its copy so.
- `Group::can_activate` refuses only when `count(COUNT_ON_MAP)` and `count(COUNT_DOMAIN, 2)` are both 0. A plane in
  no group with no member on the map still activates. `sim::Sim::unit_is_air` (no rule changed) is that count's
  test, and ours' arm now takes it.

**Seen red.** Each mutation was run once, 36 of 42 each: the captain filter off (the army's six rows part), and the
air alternative off (the plane's six rows part).

**Not established.** Whether ours' other arms that build a group from a selection (`Input::group`) need
`add_group`'s filter: a person's box takes captains only (§57.2), so no row has shown one. The pause gate of
`can_activate`.

### 80.8 `OPTION_ATTACK_GROUND`: B on units and on the Missile Silo (item 5417)

284 of 360: 159 (B, kind −3) and 330 (B, the Silo `0x208`), option 34; the reading and the value diff are
`docs/journal/2026-12-19-item-5417.md`. **Reach** (`KeyMap::lookup`): 159 takes units whose `find_leader` member
`can_attack_ground`, else B is a spell row, 387, or nothing; 330 a held Silo after typed 302, 307, 320. **Arm**:
`do_attack_ground` arms a pick; `picked_spot`'s arm: `is_valid`, else the pick stands; `reset`; an all-Silo or
missile group refuses a shielded or peaceful owner; `issue_attack_ground` refuses an owner at peace; command 9 with
the minimap's queue. **Built**: `Input::attack_ground_reach`, `arm_attack_ground`, `picked_attack_ground`;
`SPELL_KEYS_YIELD_TO` is 162 and 165. **Diff-backed** (`tools/recomp/attack_ground_keys.py`, run1164's packet):
`ATTACK_GROUND_REACH_AGREED` 22 of 22, `ATTACK_GROUND_AGREED` 30 of 30. **Not established**: the ocean ring and
both refusals (one reading), the pause gate, the effect (3425a); ~~option 36 not begun~~ (§80.9).

### 80.9 `OPTION_AIRSTRIKE`: A on planes (items 5419, 5421)

Journals 5419, 5421. **Reach**: 160 takes planes alone once 155 (kind −6: a land, sea or helicopter member) fails;
163 a Carrier's. **Pick**: `drag_x2`/`_y2`, then `execute_at_cursor(0, 2)`: a plane group with no target mints
`patrol`, any other `launch_patrol(x, y, q, 0, 0, 0)`; no `is_valid`; the dispatch's queue. **Built** (5421):
`Input::airstrike_reach`, `arm_airstrike`, `picked_airstrike`. **Diff-backed** (`airstrike_keys.py`, run1164):
`AIRSTRIKE_REACH` 24 of 24, `AIRSTRIKE_PICK` 36 of 36. **Not built**: 155, 163 (no loaded Carrier). **Not
established**: a target found, the island refusal, the sounds.

## 81. The end window over a game (item 5416, `docs/CLIENT_FIDELITY.md` F38)

Item 5408 cut this out of F15 (§77.9): the original opens a modal window when the game ends, and ours painted a
banner with no window, so a held arrow panned under it.

### 81.1 The window, read

- **When it opens.** `Game::check_victory@005926b0` ends the game with `semaphore[2] |= 0x40` (ours'
  `Sim::game_over`, `docs/LEADERS.md` §10.2): when no seated human lives, or when every live leader is allied.
  `Game::do_frame@00591ef0` ends each frame by running `Game::process_end_game@00591ce0` while that bit is set.
  That hides the game menu and the load, options and tip windows and the popup, opens `EndGameWin::exec@0083bcc0`,
  and clears the bit, so the window opens once. `Leader::defeat@006ecb00` has a second path: the console's own
  defeat in a network game. v1 cuts multiplayer.
- **What `exec` does.** It releases every modal window first, which shuts the chat box and the diplomacy screen
  (§77.8). It lays out the `ENDGAMEWIN` element of `Data/interface.xml`, 248 × 308, with `ENDGAMEWINRANKED` for a
  ranked game, centres it, and ends `set_modal(2)`. `Window::modal_count` then counts it, and
  `Camera::check_scroll@008440f0` pans on no key and on every edge (§77.2).
- **Its four buttons.** The element's `POSITIONING` is `x` 0, `y` 168, `inc_y` 35, with each button 250 × 32.
  `EndGameWin::on_button_clicked` handles each as follows:

| button (`name`, `title`) | what the original does | ours |
|---|---|---|
| `examine_map`, Examine Map | hides the window, `release_modal`, closes; the game stays on screen | the same: shut, the arrow pans again |
| `achievements`, Game Stats | `AchieveWin::exec(1)`, the statistics window, over this one | drawn and disabled: ours has no statistics window |
| `view_playback`, View Playback | releases, closes, `CommandManager::issue_quit(play, 1, 0)`; enabled only under the profile's `record_games` (`EndGameWin::update_visibility`) | enabled as the profile has it (§111.3), the press refused by name: ours has no viewer |
| `quit`, Quit | releases, closes, `game->playing = 0`: the game ends for the frontend | `return_to_lobby`: the page |

  `EndGameWin::on_key_click` sends Enter to Quit and Escape to Examine Map. It answers 1 for every key, so no
  other key reaches the game. The handler also has an arm for `game_report` (`GameReportWin::exec`). Neither
  layout has a button by that name, so no press reaches it. 5408 listed "the report" among the four, and the
  layout says otherwise. The ranked layout titles `achievements` "Achievements", and its buttons start at `y`
  212.
- **How the names were read.** Each `int_str_array` offset ÷ 20 indexes `Data/internal_strings.xml`, but the
  shipped file runs four to five entries behind the executable's table. Each name was therefore settled by its
  arm's own act: `achievements` opens `AchieveWin`; `quit` lies next to the log line `EndGameWin ended via quit
  button.`; and `root/EndGameWin` and `root/EndGameWinRanked` are the two elements `exec` looks up by the ranked
  flag. The layout's `BUTTON` names agree with all four.

### 81.2 What is built

- `crates/client/src/endwin.rs`: `EndWin` (`watch`, opened once per game; `key`; `press`), the layout
  (`frame`, `buttons`, `hit`, the element's numbers) and `paint`. The window says what the banner said
  (`playfeel::endgame_headline`), with the clock at the element's `time` rect. The banner is gone, because the
  original draws none once Examine Map shuts the window.
- `main.rs`, the wiring: the present's `tick` watches `Sim::game_over` and, when the window opens, shuts the
  menu, ctrl Q's question, the line and the diplomacy screen. The scroll gate counts it modal. `key` gives it
  every key, and `on_mouse` gives it every press (`end_mouse`). The overlay paints it.

### 81.3 The tests, and their red

**Red first**: `driven::endwin::the_end_window_holds_the_keys_and_no_edge` failed on ours as it stood. With the
human resigned (`Sim::resign`, which ends the harness game through `check_victory`), a held Right panned under the
banner: `loc_x` 3168.0 → 3684.229, `loc_y` 30816.0 → 30299.771. After the build it pans nothing, and the left
edge still scrolls.

- (1) `driven::endwin::the_end_window_holds_the_keys_and_no_edge`.
- (2) `driven::endwin::the_end_window_holds_the_keys_under_every_modifier_and_no_edge`: 8 states (ctrl, alt and
  shift, as the window delivers them). The key never pans and the edge always scrolls. With the gate's
  `end.open` taken out, 2 of 8 part (the ctrl- and alt-up rows), and (1) parts.
- (3) `driven::endwin::the_game_s_end_opens_the_window_once_over_every_other`: the diplomacy screen, the menu
  and the line, open at the end, are shut. F10, F9 and a letter open nothing under it. Escape examines the map,
  and the window does not open again on the same game.
- (4) `driven::endwin::the_end_window_s_buttons_act_as_the_original_s`: Game Stats, View Playback and a press
  off the buttons leave the window open with no marquee begun. Examine Map shuts it and the arrow pans again.
  Quit, and Enter on a second game, each reach the page with the play stopped.
- `endwin::tests`: the routing, and the layout at 1920 × 1080 (frame at (836, 386), buttons 35 apart from
  168). `playfeel::tests::the_end_of_a_game_is_said_to_each_side` (P17) paints the window in place of the
  banner.

### 81.4 Ours, not the original's

- Game Stats and View Playback are drawn disabled, so a press does nothing. ~~This is F38's divergence.~~ F40's, cut
  from F38 by item 5458 (§98.4).
- Quit's frontend is ours' page (§77.9: the page stands for the frontend).
- An open line is dropped when the window opens; the original's release sends it unless the last line was closed
  with Escape (item 5428, §85.4). F41's, cut from F38 by item 5458. The `~` console's line is not dropped (§98).
- The window's art: the element's numbers stand, but ours draws flat panels and text where the original draws
  `iface_resources2.tga`'s banner and trophy and the TEX_DIPLO buttons.
- The window opens at the present's tick after the frames it stepped, where the original opens it at the tail of
  the frame that ended the game.

### 81.5 Confidence, and what is not established

The check's answer under a modal count of one is the packet's (§77.2). That the end window raises the count is
one reading, of `exec`'s last call. When it opens is a reading of `do_frame`, `process_end_game` and
`check_victory`, and ours' `game_over` is the bit `check_victory` sets (diff-backed under `LEADERS.md`). The
buttons' layout is the install's, read by hand and not by a test against the file. **Not established**: whether
the game's frames keep stepping under the window (ours steps them); ~~the default of `record_games` in a new
profile, which decides whether the original's View Playback is enabled~~ (on: §111.1); and what `issue_quit(play, 1, 0)` does
after it.

## 82. A left press during a right drag cycles the formation (item 5418, `docs/CLIENT_FIDELITY.md` F09)

*Item 5418, 2026-12-19. The original's arm was read at the address and run on run1164's packet, and ours was built
to answer each of its rows. Each was red on the base first. F09 moves from Missing to Provisional (`COUNTS`). No
capture is taken, and `crates/sim` is not touched.*

### 82.1 The arm, read

- **The press** (`Console::down@007cd8f0`, `param_3` 0) with `dragging` exactly 2, the right button's drag alone,
  asks `Console::is_dragging_formation@007c62c0`. When that answers yes, it writes `drag_form = (drag_form + 1) % 5`
  and returns before `dragging |= 1`, `Cursors::set(−1)` and `clicking = 1`. When it answers no, it falls through:
  `dragging` becomes 3. The press's pixel is not converted, because `dragging` is not 0.
- **`is_dragging_formation`** answers yes when all of these hold: the editor is off; the profile's `prefs & 0x400`
  is clear; `dragging` is 2; the select group's `buildings` byte (`+0x49`) is 0 and its count (vtable `+4`) is
  nonzero; `Group::can_activate(group, 1, −1)`; and `clicking` is 0 (the drag has passed
  `click_drag_right_sensitive`) or `cursors.cursor` is −1.
- **The width is kept.** Only the mouse wheel moves `drag_form_mod`, ±5 in 0..100, under the same gate
  (the console's wheel handler, not traced and not cited here by address). `Console::on_key_down@007cc210` asks the gate too. Neither is F09's.
- **The left release** (`Console::on_left_up@007cde90`) returns at once on `dragging` 2. After the right release has
  cleared `dragging` to 0, it returns at `LAB_007ce2ba`. Either way, a press that cycled selects nothing.
- **The right release** (`on_right_up`, §34.1) mints `drag_form` in its `move_to`. With `clicking` still set it is
  `right_click`, and `execute_at_cursor`'s ground arm also reads `drag_form`. With `dragging` 3 it issues nothing.

### 82.2 The original's rows, run1164's packet (frame 4528, slot 1)

`tools/recomp/drag_form.py` pokes slot 1's seat and a one-unit select group (object 0, type `0x4b`), as
`right_drag.py` does (§72.1). It then chains, with `step4.py --then` on one machine, `down` the row's number of
times and then `on_right_up`. The press is (500, 400), the release (540, 425), and `drag_x`/`drag_y` are
(30000, 20000). `Window::update_cursor@00a502e0` answers `ret`: a press that falls through shows the pointer through
it, which is renderer state, and it faulted at `00a5030f` before the stub. Each row gives `drag_form`/`drag_form_mod`
at the press, then the console's `drag_form` and `dragging` after the presses, then the release's `move_to` fields
(`set_angle`, `form`, `width`):

| case | presses | at the press | `clicking` | cursor | `prefs & 0x400` | after | the release |
| --- | --- | --- | --- | --- | --- | --- | --- |
| none | 0 | 0/50 | 0 | −1 | 0 | 0, 2 | 1, 0, 50 |
| one | 1 | 0/50 | 0 | −1 | 0 | 1, 2 | 1, 1, 50 |
| two | 2 | 0/50 | 0 | −1 | 0 | 2, 2 | 1, 2, 50 |
| four | 4 | 0/50 | 0 | −1 | 0 | 4, 2 | 1, 4, 50 |
| five | 5 | 0/50 | 0 | −1 | 0 | 0, 2 | 1, 0, 50 |
| six | 6 | 0/50 | 0 | −1 | 0 | 1, 2 | 1, 1, 50 |
| from three | 2 | 3/50 | 0 | −1 | 0 | 0, 2 | 1, 0, 50 |
| from nine | 1 | 9/50 | 0 | −1 | 0 | 0, 2 | 1, 0, 50 |
| the width kept | 1 | 2/70 | 0 | −1 | 0 | 3, 2 | 1, 3, 70 |
| before the slop, −1 | 1 | 0/50 | 1 | −1 | 0 | 1, 2 | 0, 1, 50 (`right_click`'s move at the release's point) |
| before the slop, 14 | 1 | 0/50 | 1 | 14 | 0 | 0, 3 | **nothing** |
| past the slop, 14 | 1 | 0/50 | 0 | 14 | 0 | 1, 2 | 1, 1, 50 |
| `0x400` | 1 | 0/50 | 0 | −1 | set | 0, 3 | **nothing** |
| one, the left release, then the right | 1 | 0/50 | 0 | −1 | 0 | 1, 2 | 1, 1, 50, alone; the group still 1 |
| one, the right release, then the left | 1 | 0/50 | 0 | −1 | 0 | 1, 2 | 1, 1, 50, alone; the group still 1 |

Every run returned. The package is `group(1: 0)` and the `move_to`, the form byte its third from last. The fifteen
rows are the tool's pins since item 5489 (`FORM_ROWS`): a run whose form, `dragging`, size or package parts exits 1,
where before only a run with no dump did, and `tools/explore/test_drag_form_pins.py` holds the pins to this table.

### 82.3 What is built, and its red

- **The window** (`main.rs`): a left press while the main view's right stroke is held, with no left stroke and the
  right stroke not the minimap's, is `Event::FormPress { dragged, cursor }`. `dragged` is the stroke's slop and
  `cursor` is `pointer_number`, the number §42's preview shows. A press the layer cycled leaves no left stroke, and
  its release feeds nothing. A press it did not cycle starts the left stroke as before. If that stroke is still held
  at the right release, its release feeds nothing either. A right press clears both counts.
- **The layer** (`input.rs`): `Input::cycles_form` is the gate of §82.1, minus the editor. `FormPress` counts a
  cycle in `form_presses` or sets `right_spoiled`. `RightPress` and `RightDrag` refuse while `right_spoiled` is set.
  Otherwise `press_form` takes `View::formation`, applies `(form + 1) % 5` once a cycle, keeps the width, and
  stores the result as `drag_form`. The drag's facing `move_to`, the click's ground `move_to` and ctrl-alt's
  `move_to` all mint it.
- **The count**: `a_left_press_in_a_right_drag_cycles_the_formation_as_the_original` (`DRAG_FORM_ROWS`) feeds §82.2's
  13 rows through the layer, 13 of 13. **Seen red** with the cycle taken out: 9 rows parted (`one` minted form 0
  against 1). With the refusal taken out: 2 rows (`before the slop, 14` minted `(0, 0, 50)` against nothing). The
  base has neither, so 11 of 13 part there.
- **Driven** (`driven::drag_form`): the harness game, one of slot 0's units (form 4, width 50), the right stroke on
  bare ground. The drag alone mints `(1, 4, 50)`. Then 1, 2 and 6 presses, and one held across the right release,
  mint `(1, (4 + n) % 5, 50)`, feed only `FormPress`, and keep the selection. Before the slop, one press gives
  the click's `(0, 0, 50)`. Under `0x400` the release mints nothing, and a left release before it is the click.
  **Seen red** with the window's arm off: the left release was a `Press` on the ground, which emptied the
  selection, and the right release minted nothing against `(1, 0, 50)`.

### 82.4 Ours, not the original's

- The left press goes to the console whatever window it lands in only when no earlier arm takes it. The menu,
  the end window and the diplomacy panel are asked first. The original's `mouse_capture` routes it to the console.
- `form` is cycled at the release on `View::formation` there; the original takes it at the right press.
- A right press while the left stroke is held (`dragging` 1 | 2 = 3; the release issues nothing) is not taken (5418a).

### 82.5 Confidence, and what is not established

- **Backed by the packet** (§82.2), held by both tests: the cycle, its wrap, the start form clamped and above 4,
  the width kept, the slop and the cursor gate, `0x400`, the refusal at `dragging` 3, and the left release's
  nothing.
- **One reading**: `can_activate` and the group's count. Ours treats a non-empty unit selection as active. The
  editor's test is not ours.
- **Not established**: ~~what a left release that did not cycle does with `dragging` 3 under `clicking` (ours: the
  left click it would be anyway)~~ the threshold is run and built, §87.3 (item 5430); its origin and the box's
  stay one reading each. The wheel's and keys' arms under the same gate (5418b).
- **Not played**: no capture holds both buttons. `form` is a field of the `move_to` the sim already reads. The
  recorded drags hold only forms 0 and 9 (§34.2), so no recording holds a cycled form 1 to 4 played back.

## 83. The mouse thresholds a profile loads (items 5420, 5422, `docs/CLIENT_FIDELITY.md` F04)

*Item 5420, 2026-12-19. The loader was read at the address. Its value conversion and the move decision it feeds were
run on run1164's packet with one field varied at a time, and ours was built to answer every row. Each part was red on
the base first. F04 moves from Missing to Provisional (`COUNTS`). No capture is taken, and `crates/sim` is not
touched.*

### 83.1 The loader, read

- **The file is `rise2.ini`, not the player's profile.** `System::init@00599700` (listing 599807–5998ab) calls
  `prefs2_get@00a2b2a0` four times, each with the key in `ecx`, the fallback in `edx` and a write-back flag of 1.
  It stores the answers in the console's `click_drag_timing`, `click_drag_low_sensitive`,
  `click_drag_high_sensitive` and `click_drag_right_sensitive` (`+0x1cf4` to `+0x1d00`, by the type record). The
  fallbacks are 5, `0x14`, `0x40` and 6. `prefs2_get` opens `Prefs` on `prefs2_file`/`prefs2_key`, the
  `[RISE OF NATIONS]` section of `rise2.ini`, where `LogStartFrame` also lives (`docs/ORACLE.md`).
- **The keys are `ClickDragTiming`, `ClickDragLowSensitive`, `ClickDragHighSensitive` and
  `ClickDragRightSensitive`** (`int_str_array` `+0x1f004`, `+0x1f018`, `+0x1f02c`, `+0x1f040`). Item 5416's warning
  applies, so the names are not settled by index. They are settled by the oracle prefix's `rise2.ini`: the game
  wrote back the four lines in the loader's order, and each carries one of the four distinct fallbacks.
- **The value** (`Prefs::get@00a2ab50`): the fallback is printed with `_itow_s`, then
  `String::read_profile_string` reads the key with the printed fallback as its default, the string is written back
  with `WritePrivateProfileStringW`, and the result is `String::convert_int@00a15fc0`. `convert_int` takes
  `0b`/`0B` to `String::binary` and `0x`/`0X` to `String::hex@00a16060`, the game's own code, each reading
  digits to the first other character and wrapping at 32 bits. `0d`/`0D` is skipped. Everything else goes to the
  host's `_wtoi` (`api-ms-win-crt-convert-l1-1-0.dll`, the IAT slot at `0xac54ac`). Nothing clamps a value: a
  negative or zero threshold is kept.
- **Nothing else writes the four fields.** `Console::Console@007cbf60` sets placeholders that `init` overwrites,
  and `Console::on_mouse_move@007cef20` is their only reader (grep over the export). The thresholds are fixed from
  start-up to exit; no options window changes them.

### 83.2 The oracle, run

`tools/recomp/click_drag.py <install> <packet> <out.tsv>` runs on run1164's packet (frame 4528, whose console holds
5, 20, 64, 6):

- **31 strings** through `convert_int`. The host's `_wtoi`, `isxdigit`, `isdigit` and `towupper` are stubbed (the
  UCRT's documented rule, and ASCII in the C locale), so the decimal rows are the stub's. The prefix branches and
  `hex`/`binary`'s arithmetic are the game's: `0xffffffff` is −1, `0x100000005` wraps to 5, `0b1012` stops at 5,
  `0x1F2G` is 498, `0d-5` is −5, and `0d0x10` is 0 (the hex prefix is not seen after `0d`).
- **12,012 moves** through the slice `7cf111`–`7cf1a1` on the packet's own console. The fallback profile is run,
  then each field alone at five values: timing −1, 0, 2, 9, 100; low −1, 0, 10, 35, 200; high −1, 0, 30, 100, 300;
  right −1, 0, 2, 15, 40. Per profile the left button runs at ten elapsed ticks (0 to 101) and the right at one,
  over 26 distances, along x and the diagonal. Of these moves 6,416 crossed. The compares are signed (`jle` at
  `7cf141`, `7cf18a`): a threshold of −1 crosses on a move of 0, and a timing of −1 holds every move to the low
  threshold.

### 83.3 Ours, built

- **`input::ClickDrag`** holds the four fields, with `FALLBACKS` and `KEYS`. `ClickDrag::from_prefs` reads a
  `rise2.ini`'s text through `profile_string` and `convert_int`, and `ClickDrag::load` reads a file, giving the
  fallbacks when it cannot. **`Stroke::under`** carries a profile, and `Stroke::new` is the fallbacks' stroke.
- **The window loads it once**, as `init` does: `--prefs FILE` (or `RON_PREFS`) names the file, and `App::new`
  keeps the result for every left and right stroke.
- **Held by three tests, each seen red.** `a_profile_s_thresholds_decide_a_stroke_as_the_original_s` checks all
  12,012 rows against `ORIGINAL_CLICK_DRAG`. With `Stroke::under` ignoring its profile, 1,233 rows part: timing 306,
  low 380, high 500, right 47, and every varied value parts at least once.
  `a_profile_value_converts_as_the_original_s` checks the 31 answers and the prefix's own lines. The driven test
  `a_profile_s_thresholds_reach_the_window_s_strokes` sends a 30-pixel left move and a 5-pixel right move through
  the window, under the fallbacks and under a file with high 10 and right 2. With the window's two strokes built on
  the fallbacks, it parts at the loaded left drag.
- **Ours, not the original's:** where the file is (`--prefs`; with none, the fallbacks, as a missing `rise2.ini`
  gives); ours writes nothing back; `profile_string`'s lexing (the first key in the first matching section, names
  without case, the value trimmed and unquoted) and `wtoi` follow the host's documentation, not a sweep.

### 83.4 What is not established

- ~~**The host's half.** `GetPrivateProfileStringW`'s lexing and `_wtoi`'s decimal rule are Wine's or Windows', and
  neither was swept, so the cell is held at Provisional (DECISIONS 200 §5).~~ Run on the oracle host for one form of
  each kind, §83.5 (item 5422). Wine's, not Windows': a Windows host is not run. ~~A form §83.5 did not write
  (an inline `;`, a duplicate key, a key with no `=`) is ours by documentation alone.~~ Run, §87.1 (item 5430,
  run2820); what no launch has written is F39's (§87.2).
- ~~**An empty value is 0, not the fallback, by reading.**~~ Shown by run2817 (§83.5): `ClickDragHighSensitive=`
  loads 0, and the host writes back an empty value.
- **`ESCKeyGoesToMenu` and `cheat_keys`**, loaded beside these, are not mouse thresholds and are outside F04.
  `half_double_click_time`, which `on_left_up` tests, is the host's `GetDoubleClickTime() >> 1` (F08's suppression),
  not a profile field.

### 83.5 One launch with a varied `rise2.ini` (item 5422, run2817)

*Item 5422, 2026-12-20. F04 moves from Provisional to Verified (`COUNTS`). No `crates/sim` change.*

- **The take.** `unattended_capture.py --rise2-lines tools/explore/rise2-clickdrag-5422.txt` wrote the four lines
  verbatim in place of the lane's fallback lines: `ClickDragTiming=<tab>  -12   ` (white space either side and a
  sign), `ClickDragLowSensitive="0x1E"` (double quotes around hex), `ClickDragHighSensitive=` (empty), and
  `  clickdragrightsensitive = '+9'` (an indented key in lower case, spaces round the `=`, single quotes and a plus
  sign). A fresh game on map 14, the packet at logger frame 2 (`docs/RUNS.md` run2817). The runner keeps the file
  as the game left it, before the restore, as `rise2-after.ini`.
- **The original's side.** `click_drag.py <install> <packet> --held` reads the console (`00e8d568`) at `+0x1cf4`:
  **(−12, 30, 0, 9)**. The host's own lexing is the write-back, `Prefs::get`'s `WritePrivateProfileStringW` of the
  string it read: `-12`, `0x1E`, an empty value and `+9`. Wine trims the value, strips one pair of either kind
  of quote, matches the key without case, and keeps the file's own spelling of the key when it writes back.
- **Ours.** `a_varied_rise2_loads_as_the_original_s_console_held` runs `ClickDrag::from_prefs` on the same lines
  (`include_str!` of the take's file) and checks the four against the console and each `profile_string` against the
  write-back. Both agree on every field. Red once: with `profile_string` stripping double quotes only, `right` reads
  0 against the console's 9.
- **What this does not show.** One form of each kind, on Wine. `_wtoi` on a value with a sign and no prefix
  (`-12`, `+9`) and `hex` on `0x1E` are run here inside the original; the empty value through `_wtoi` gives 0, as
  §83.4 read.

## 84. The reader's four on the keys: ctrl Up's reach, ctrl shift Z, the advance keys' kinds (item 5427)

The pass of 2026-12-20's reader C (`pass-1226-reader-c.md`, F-1, F-2, F-5, F-7) read the tranche's keys at the
address. Three of its findings are built here. P21 moves **285 of 360 → 286 of 360**, and `UNANSWERED` is 74. Its
F-4 (A's pick with a target under the pointer) and the citizen's V (392) are not built: §84.4 is what was read for
them. `crates/sim` is not touched.

### 84.1 Ctrl Up is kind −3 (F-1)

- **Original**: the install's `default_types[157]` is −3, and `[169]` is −1. `KeyMap::lookup@007d4780` takes kind −3
  only when the select group's `get_num` is not zero and its `+0x49` (buildings) is clear. No other entry binds
  `0x20026` in any mode. So on a building or an empty selection `lookup` answers `KEYMAP_NONE`, and
  `Console::on_key_down@007cc210` never runs `exec_keymap`. There is no `S_FEEDBACK`, and `Options::exec`'s common block
  never clears the armed spot.
- **Ours, before**: `wholekey::ADVANCE` answered 157 on every selection. The window played `FEEDBACK`, and
  `Input::advance`'s common block dropped the pick. Play reaches it: a Missile Silo, B (the attack-ground pick armed,
  §80.8), then ctrl Up.
- **Built**: `wholekey::ADVANCE` carries each entry's kind, `wholekey::UNITS` (−3) or `wholekey::ANY` (−1). The
  window's `Action::Advance { back, kind }` takes kind −3 only where `Input::units_selected()` holds (members, no
  building), and otherwise the press does nothing. The arrow pans as it held (`feel.arrows`), as it did before.
- **Red first**: `driven::keys::ctrl_up_is_a_unit_selection_s_alone_here` makes slot 0's first building a Missile
  Silo, presses B through the window (which arms option 34), then ctrl Up. On the base tree: `ctrl Up on the Silo:
  changed [fed], picking None for Some(34), feedback 1 for 0`, and the same on nothing. Now the pick stands and
  nothing is fed or played. Ctrl Down on the Silo and on nothing plays the feedback once, feeds the one event and
  clears the pick, both before and after.

### 84.2 Ctrl shift Z is option 127, the help's step down (F-5)

- **Original**: entry 115, `KEYMAP_OPTION_PREV_HELP` (the PDB's `KeyMapType`), is ctrl shift Z (`0x3005a`), kind −1,
  mode 0, option 127 `OPTION_PREV_HELP` (the PDB's `OptionIndex`), object −1. It is the first mode-0 entry on its key,
  and its `exec_keymap` arm is the default. `Options::exec@007188c0`'s `case 0x7e`/`0x7f` is shared. For 127 it
  takes none to high, and otherwise one down, none read as high: 3, 2, 1, 3. It reads no object, and it sends the same
  message and `S_PREF_CHANGE` as 126.
- **Ours, before**: ctrl shift Z was `Action::Window` and fell to the letter arms as `Event::Key('z')`.
- **Built**: `wholekey::HELP` is `(entry, key, option, object)` with a fifth row, `(115, 0x3005a, 127, −1)`.
  `wholekey::help_level(verbosity, option, object)` is the shared arm, and 126's half is `next_verbosity`, unchanged.
  `Action::Help` carries the option.
- **Red first**: `driven::keys::the_help_keys_set_the_help_s_level_here` now presses ctrl shift Z four times after
  its seven, from high, medium, low and from none (`0x3005a`, the install's key, not `HELP`'s row). On the base tree
  presses 7 to 10 were `Window 0x3005a: changed [fed] … sounds (0, 0), level 3 for 2`. Now each walks the level and
  plays both sounds. `play::keys::the_help_keys_by_exec_keymap_s_arm` reads options 126's and 127's bound entries
  from the install, entry for entry against `HELP`, with kind −1 and mode 0 asserted, and the three PDB names.

### 84.3 The advance keys' kinds, asserted from the install (F-2)

`the_original_s_keys_are_answered_k_of_m` now asserts, from the install, F's (156) key and kind (−3) and its mode and
option (0, `(24, −1)`). For each `wholekey::ADVANCE` row it asserts the key and kind against the row's own and mode 0
with `(24, −1)` or `(23, −1)`. It also asserts the two as `[(157, −3, 24), (169, −1, 23)]`. B's, A's and F's keys in
`answered()` are no longer literals: `input::ATTACK_GROUND_KEY`, `AIRSTRIKE_KEY` and `FORWARD_KEY` are the
characters the reach reads, and the count takes `virtual_key` of them. **Seen red**: with 157's kind set to `ANY`,
`entry 157's key and kind` parts (`(0x20026, −3)` against `(0x20026, −1)`), and so does §84.1's test.

### 84.4 What was read for the two not built

- **A's pick on a target (F-4)**, `Console::execute_at_cursor@007c6630:1475-1620` in mode 2 (with `param_1` 0, the
  pick). A group with a plane asks `find_target(SEARCH_ALL, 3, FILTER_ALL)`. That is units and buildings in the
  console's box widened ±5 px, and `find_target_daemon` takes the ray through it. With none found it patrols, which is
  what ours builds. With a target found, the arm reads ObjectData vslot `+0x1c`, **`is_wallbuild`** (the PDB's
  `LF_ONEMETHOD vftable offset = 28`; the export's vtable names it `Window::get_button`, a COMDAT fold), and
  `ObjectData::is_map_unit@0046ffa0` (vslot `+0x8` and `+0xbc`, `is_on_map`). When either holds:
  - an ally (`LeaderData::is_ally`, the slot itself included) goes to `LAB_007cb253`;
  - an enemy plays `S_ATTACK_ORDER_ACK` and `S_MOVE_ACK` and issues
    **`GroupOut::issue_flight(obj, who, ATTACK, 0, 0, 0)`** (`LAB_007cb2ec`, `LAB_007cb303`), which is ours'
    `Command::Flight { ox, whom, shift: 0, ctrl: 0, alt: 0, orders: ATTACK }`;
  - neither (a truce) runs `tell_no_war` and issues nothing.

  `LAB_007cb253`: a target that is off the map, not an ally, or with the group holding `COUNT_MISSILES` patrols to the
  ground point. Otherwise an ally plays `S_PATROL_ACK` and takes the same `issue_flight(…, ATTACK, …)`.
- **The oracle owed** (run: §88.1 and §88.3, ~~where slot 0 is at truce with the seat~~ at war, §88.3): an `airstrike_keys.py` pick row whose select box is an enemy's screen point under the packet's
  own camera, on run1164, red on ours first. Ours' look would be the nearest anchor within `PICK_RADIUS`, as the
  other picks take it.
- ~~**V on a citizen (392, `OPTION_REPAIR`)**: not read.~~ Read and built: §88.2.

### 84.5 F-7: the test still's bar

`still_minimap` (`#[cfg(test)]`) laid `frame::bar_slots(world, CONSOLE, selection)`. It now builds the console seat's
`Input` holding the selection and lays `frame::laid_slots(world, &input)`, the window's own. The limit is named at
the function: that `Input` has no page open, so a still never shows a build page. `frame::tests` and the minimap
stills are green, 50 of 50.

### 84.6 What is not established

- Ctrl Up's reach is the kind's predicate as read (`get_num`, `+0x49`), and no packet runs `lookup` on 0x20026. The
  driven test is ours against the reading. `KeyMap::lookup` on a packet (5417's line) would make it an oracle.
- Whether the panel's advance button (`make_options:465`) reaches a building selection: not read.

## 85. Ctrl Q's question holds the scroll (item 5428, `docs/CLIENT_FIDELITY.md` F15)

Reader D of the pass of 2026-12-20 (`pass-1226-reader-d.md` D1) found the popup row of §77.9's list filed under
"no window of ours" while ours has two of it: ctrl Q's question and the rename box. The question was not counted,
so a held arrow panned under it. The same reader's D3 rides here: the end window shut ours' line and left its
console flag set.

### 85.1 The two popups, read

- **Ctrl Q's question**: `Options::exec@007188c0`, case `OPTION_QUIT`: `Popup::init(&popup, 0x1000040)`,
  `popup_id = 4`, `BasePop::exec(&popup, 0, 0)`. **The rename box**: the same function's option `0x117` arm:
  `Popup::init(&popup, 0x1000044)`, `BasePop::edit`, `popup_id = 6`, `BasePop::exec`. `Popup::init@007c1c10`
  reaches `BasePop::init@0052c870`, which stores its argument as `popup_flags` and sets bit 1.
- `BasePop::exec@0052d970` calls slot `+0x3c0` (`Window::set_modal`) when `(popup_flags & 0x4100) == 0` and
  `work == this` (decompile line 614). Neither popup's flags hold `0x4100`.
- **The flag it passes**, which the decompiler prints as `extraout_EDX`: the listing at `0x52e96c`–`0x52e9d4`
  computes `((popup_flags >> 21) & 1) | 2` when `popup_flags & 0x1000000` is set, else bit 21 alone. Both popups
  carry `0x1000000` and not bit 21, so both pass **2**: counted, no blocking loop, as the chat box (§77.8).
- `Camera::check_scroll` then pans on no key and the edge still scrolls (§77.2's rows under a modal count of one).

§77.9's table, continued: the two popups against ours' windows.

| the original's window, opened over a game | its flag | ours | held by |
|---|---|---|---|
| ctrl Q's question, `Popup` 4 (`Options::exec@007188c0`, `BasePop::exec@0052d970`) | 2 | the question, ctrl Q | §77.9's (1) |
| the rename box, `Popup` 6 (`Options::exec`, option `0x117`) | 2 | the line, with `renaming` | §77.9's (1) |

Every other popup over a game (the Resign, `Popup` 3, among them) stays under §77.9's "no window of ours".

### 85.2 What is built

The present's gate counts `input.quitting` modal (`main.rs`, the `modal:` line). The rename box was counted
already: ours draws it as the line, so `line.is_some()` holds it. `end_opened` now shuts the line whole: the
console flag and the rename go with it. ~~The console's line too~~: item 5458 keeps it, the original's capture (§98).

### 85.3 The tests, and their red

- `driven::scroll::every_window_of_ours_holds_the_keys_as_the_original_s_and_no_edge` takes two windows more:
  ctrl Q's question (opened by ctrl Q) and the rename box (option `0x117` on an own city building), 48 states.
  **Red first** with ours as it stood: `2 of 40 states part`, the question's with ctrl and alt up (shift either
  way), `the key panned true`. The rename's 8 agreed on ours as it stood.
- ~~`driven::endwin::the_end_window_shuts_the_console_s_line_whole`~~ (replaced by item 5458's
  `the_game_s_end_leaves_the_console_s_line_open`, §98.3): `~` opens the console's line, the human
  resigns, the end window opens and Escape examines the map; the console flag and the rename are clear, the first
  Escape opens the menu, and the next Enter opens a line that is not the console's. **Red first**: `the end window
  left the console's line set`.

### 85.4 Ours, not the original's

- The end window drops an open line. The original's release is not silent: `EndGameWin::exec` loops
  `release_modal` (slot `+0x3c4`), which calls slot `+0x3cc`, `ChatBox::on_modal_end@0093d560`, and that sends the
  edit box's text whenever `ChatBox::result` is 0 (`pass-1226-reader-d.md` D3). `result` is written only by
  `ChatBox::on_key_click@0093d760` (Enter 0, Escape and F10 −1), so a line open at the game's end is sent if the
  last line before it was closed with Enter. Ours sends nothing. ~~This is F38's (§81.4).~~ F41's (item 5458, §98.4).
- The question's keys: ours answers Enter and Escape; the original's popup has its own buttons and keys, not read.

### 85.5 Confidence, and what is not established

That both popups raise the modal count is a reading of `Options::exec`'s two arms, of `BasePop::exec`'s
predicate and of its listing for the flag; no packet holds either open. **Not established**: whether
`work == this` holds for each (D1 read it for the question); ~~`ChatBox::result`'s value before any line is
closed, which decides whether a first-ever line is sent at the end~~ (0, and it is sent: §109.1, §109.2); the original's Resign (`Popup` 3, the same
flags), which ours does not have.

## 86. Which building a trader's press finds (item 5429, `docs/CLIENT_FIDELITY.md` F10)

*Item 5429, 2026-12-20. The trader's two searches, run unstubbed on a packet and built. F10 moves Divergent to
Provisional (`COUNTS`). `crates/sim` is not touched.*

### 86.1 The search, run

`tools/recomp/right_drag.py --search X0,Y0,X1,Y1,STEP` runs `Console::find_first_target@007c5870` from a seat at
every pixel of a grid, or with `--second ID,SLOT` `find_second_target@007c57b0` with that first end, on the
packet's own state and camera. Nothing in the search is stubbed. §72.1's stop was not the volumes:
`BoundingBox::distance@005440e0` builds its static `screen_verts` under the CRT's thread-safe guard, and the
guard's footer, `_Init_thread_notify@0055d3c1`, wakes waiters through `WakeAllConditionVariable`, a host pointer the
packet does not hold (`step4.py --find` named the instruction). The tool answers it `ret`. The volumes, their
vtables and `RData` are all in the packet.

What the run and the listing settle:

- **The flags are `0x802`** (`push $0x802` at `7c5904`). Bit 0 clear starts the daemon's object classes at the
  buildings, and bit `0x800` admits only a building whose `is_trade` answers (`WallData::is_trade@006424e0`,
  `is(0x19e)`, the Village lineage): a city. The run bears it out: on slot 0's screen of seven buildings, the
  search names its capital and no other, its Market included.
- **The `±5` px box is read only for its centre.** `find_target_daemon@007c5930` takes the rectangle's midpoint
  as the pixel and passes it, with `find_cam_vec`'s sight, to each building's `WallOut::distance_to_bounding_volume`.
- **The volume, not the anchor.** At run1164's frame 4528, slot 0's capital (2000, at (6240, 30048)) projects
  its height-0 anchor to (1130, 541). The search does not find it there. It finds it over x 960 to 1260 and y 240 to
  480 on the 30 px grid, the box over the building.
- `valid_search` and `FILTER_NOT_ME` as §72.2 read them: from slot 1's seat (slot 0 its enemy) nothing; the
  second search with the capital as the first end, nothing (this camera holds one city).

### 86.2 What is built

`Input::trade_pick` is the daemon: of the seen buildings with `village` (`is(VILLAGE)`), not `except`, whose slot
is the player's or not at war with it, the least `building_score` along the pixel's sight (§62's scorer, the
left click's), and failing one, of those with no `BuildKey`, the anchor within `PICK_RADIUS`. The drag asks it
for both ends. Item 5373's `View::trade_target` stays in the tests as the comparison's red.

### 86.3 The comparison, and its red

`a_trader_s_search_against_the_original_s_volumes` walks run1164's game to the packet's frame
(`run1164_walk`), stands ours' view at the packet's camera (`run1164_camera`: the pinned camera with the packet's
`loc_x`/`loc_y` and `far_plane`), keys the buildings from the install's pieces (`keyed_input`), and asks
`trade_pick` at every pixel of three maps the tool wrote: slot 0's first search (609 pixels at 30 px), slot 1's
(165 at 60), and slot 0's second with its capital first (165 at 60). `TRADE_SEARCH_AGREED` `(939, 881, 939)`:
ours agrees at 939. Item 5373's anchor search agrees at 881. The value diff, field by field, is the object named
at a pixel. 55 pixels inside the capital's box are 2000 in the original and nothing in the anchor search. Three
presses on slot 0's 2001, which is no city, are −1 in the original and 2001 in the anchor search. **Seen red**:
with the city flag dropped, 933 (2001's box answers where the original's search passes over it).

`minted_a_plane_and_a_trader_drag_as_the_original` changes with it. A release on a building of slot 0's that is
no city finds no second end, so the one-city drag is refused. The two-end `Trade` is held with that building
marked a city in the scene, a hand-built row.

### 86.4 Ours, not the original's, and what is not established

- ~~A building with no volume (or an unfinished farm) is found by its anchor, as §62.3's left click; the
  original's answer there is a miss, by the reading.~~ Built as the miss (item 5447, §94.3).
- ~~A tie goes to the lower id; the daemon keeps the first met, slots from the seat's on.~~ Built as the first met
  (item 5447, §94.3); the gate's reveal is built too.
- ~~`WallOut`'s `is_on_screen` is not read (an off-screen box cannot hold an on-screen pixel, but a building the
  renderer culled can).~~ Read (item 5456, §96.1). The byte is `sort_all`'s drawn-and-explored cell set. On
  run1164's view it parts on no building. On another view it is open (5456b).
- **Not established**: the search's other object class (`uVar10` 2: the daemon walks classes 1 and 2), which
  no pixel on this camera named; the second end found on a packet (one city of one slot is on this camera:
  reader D's D7, parked 5429b); whether a class overrides `is_trade` (only `WallData`'s is in the export).

## 87. The forms no host had parsed, and both buttons down (item 5430, `docs/CLIENT_FIDELITY.md` F04, F39)

*Item 5430, 2026-12-20. F04 moves from Provisional to Verified on the oracle host, and the part it cuts out is
F39 (`COUNTS`). Reader D's D12 is run and built. No `crates/sim` change.*

### 87.1 One launch with the forms run2817 left (run2820)

- **The take.** `--rise2-lines tools/explore/rise2-clickdrag-5430.txt` now takes a key's several lines,
  written together where its one line stood. The six lines: `ClickDragTiming=99999999999` (past 32 bits),
  `ClickDragLowSensitive=11` and then `=22` (a key twice), `ClickDragHighSensitive=40;7` (an inline `;`), and
  `ClickDragRightSensitive` with no `=`, then `ClickDragRightSensitive=9`. A fresh game on map 14, the packet
  at logger frame 2 (`docs/RUNS.md` run2820).
- **The original's side.** `click_drag.py --held` reads the console at `+0x1cf4`: **(2147483647, 11, 40,
  6)**. The write-back (`rise2-after.ini`) lands on the first line of each key: `99999999999`, `11`, `40;7`,
  and `ClickDragRightSensitive=6` written over the line with no `=`.
- **What the host does.** It is Wine's `GetPrivateProfileStringW` and `_wtoi`:
  - `_wtoi` clamps past the range to `INT_MAX`; it does not wrap.
  - The first of two lines of a key wins.
  - An inline `;` is text, so `_wtoi` stops at it.
  - A line with no `=` is the key with no value. The caller's default (`Prefs::get`'s printed fallback) is
    answered, and the later `=9` is never read.
- **Ours.** `the_forms_run2817_left_load_as_the_original_s_console_held` runs `ClickDrag::from_prefs` on the
  same lines (`include_str!`), against the console and each `profile_string` against the write-back.
  - **Red first**: on the base, ours skipped the line with no `=` and read the next line's 9 against the
    console's 6.
  - `profile_string` now ends the search at a key's first line, `None` when it has no `=`.

### 87.2 What the host has now run, and what it has not

- Run on the host: `_wtoi` with a sign (`-12`, `+9`), digits to a stop character (`40;7`), an empty value,
  and past `INT_MAX`; the lexing of white space, both quotes, case, a duplicate, an inline `;` and a key with
  no `=` (§83.5 and here). `hex` on `0x1E`, inside the original.
- **Not run on any host**, and cut to F39: a value below `INT_MIN` (`-99999999999`), white space inside quotes
  (`" 9"`, the one way `_wtoi` meets leading white space from this file), and a value with no digit (`abc`).
  Also cut to F39: a Windows host's lexing.
- `click_drag.py`'s decimal rows of the 31-string sweep stay a stub's (`wtoi` from the UCRT documentation). They
  are not evidence for the host's half, and F04's cell no longer cites them for it.

### 87.3 Both buttons down: which threshold decides `clicking` (reader D's D12)

- **Run.** `click_drag.py --both` runs `Console::on_mouse_move`'s slice `7cf111`–`7cf1a1` on run1164's packet
  with `dragging` 3, a left press under a held right drag that did not cycle. It uses three profiles: the
  fallbacks, (5, 10, 30, 40) and (5, 100, 200, 2). Each runs at elapsed 0 and 100 over the 26 distances, 156
  rows. In every profile and at both ticks, `clicking` clears first at `right + 1` (7, 41, 3). So bit 2 of
  `dragging` selects the right threshold, and the elapsed tick and the left thresholds are not read.
- **Built.** `Stroke::left_press` takes the held right stroke when `right_spoiled` stands and the right press
  was on the main view.
  - The left stroke is then measured from the right press's pixel under the right threshold.
  - The window moves it with the right stroke (`Stroke::anchored`).
  - A crossed release boxes from `Stroke::box_origin`, the right press's pixel.
  - With no move, it is the click at the left press's pixel, as before.
- **The tests.** `a_left_stroke_under_a_held_right_drag_crosses_as_the_original_s` answers the 156 rows.
  - With the left stroke built as before, 82 of 156 part.
  - `driven::drag_form` now presses the left button after a 40-pixel right drag, moves it one pixel and lets
    it go. That gives a box from the right press, where the window gave a click at the left press before the
    window moved the anchored stroke.
- **Run since** (item 5448, the `counted` rows below): under `dragging` 3 the left press leaves `select_x`/`select_y`
  at the right press's (500, 400) and `drag_x`/`drag_y` at its ground point (4035, 31849).
- **One reading**: that `on_left_up@007cde90` boxes from `drag_x`/`drag_y`, which ours takes as the right press's pixel
  under an unmoved camera. F09's cell names it.
- ~~**Not established**: a second left press under the same right drag (ours anchors it too); a left press
  before the right (ours measures only the right, as before).~~ Each was a line of the handler: §95.1 rows 7
  and 5, 9, 14, 21, 31, built in §95.2 (item 5455).
- **A right press over an empty selection starts no drag** (item 5448, the ledger's A-13; F09 from Divergent).
  `Console::down@007cd8f0`'s arms, in order:
  1. a left or right press with no `mouse_capture` takes it;
  2. `param_3` 3, or a left press under `OPTION_PING` with `selecting_spot`, starts the ping's spline (`dragging` 4);
     any other `param_3` 3 returns;
  3. `suppress_click` is cleared;
  4. the body runs on a left press, a right press over a select group whose count (`+0xC`, the `cmpl` at `7cda06`)
     is not 0, or the editor's `semaphore[1] & 8`; otherwise it returns, and `dragging` is untouched.

  The body writes `drag_x`/`select_x` from `dragging` 0, sets the right's bit 2 and its `drag_form`, or the left's
  cycle or bit 1, then the editor's grab and `clicking`. `drag_form.py --empty` chains the presses on run1164's
  packet (frame 4528, slot 1; `step4.py --then HEX@x,y,button` carries each link's `param_3`), the words poked to
  sentinels first (`drag_x` 30000, 20000; `select_x` 111, 222). Seven rows, all returned:

  | case | chain | `dragging` | `clicking` | `drag_x`, `drag_y` | `select_x`, `select_y` |
  | --- | --- | --- | --- | --- | --- |
  | right | right press (500, 400), group 0 | 0 | 0 | as poked | as poked |
  | right, left | then a left press (620, 470) | 1 | 1 | 4920, 31970 | 620, 470 |
  | right, release | right press, `on_right_up` | 0 | 0 | as poked | as poked |
  | right, left, release | right, left, `on_right_up` | 0 | 0 | 4920, 31970 | 620, 470 |
  | counted, right | right press, group 1 | 2 | 1 | 4035, 31849 | 500, 400 |
  | counted, right, left (`0x400`) | right, left | 3 | 1 | 4035, 31849 | 500, 400 |
  | counted, release | `on_right_up` alone over `dragging` 0 | 0 | 0 | as poked | as poked |

  No row wrote a package. `on_right_up` takes its move only from `dragging` 2. The left release under `dragging` 1
  is the left click's own arm. On this packet it faults in `XMLNode::get_element`, a lazy load, so it is not a row.
  **Built** (`main.rs`): a right press on the main view over an empty selection is `right_idle`. A left press under
  it is the left's own stroke: no `FormPress`, no anchor, the left thresholds from its own pixel, and a box from it.
  The right release then feeds nothing, and a left stroke still held loses its release. `cycles_form`'s empty test
  stays, and the window no longer reaches it. **Seen red**
  (`driven::drag_form::a_right_press_over_an_empty_selection_starts_no_drag`): on the base, one pixel of move after
  the right drag's 40 fed `FormPress` and a box from the right press (200, 200), where the original's click is at
  the left press (240, 200). The §82 driven test's last right stroke had run over the selection its `0x400` click
  had emptied, so it reselects. The editor's arm is not ours.

  The three questions (`docs/LOOP.md`, "The stop rule"). **A reading:** the left release under `dragging` 1 and
  `on_left_up` on `dragging` 0 after the right release cleared it; that ours' selection is the group's count.
  **Not run:** the capture's arm, the ping's, a right press over an empty selection while the left is held (ours:
  the left keeps its thresholds), and the camera moving under the stroke. **Cut out:** nothing.

## 88. A's pick on an object, run; V on a citizen, built (item 5433)

P21 moves **286 of 360 → 287 of 360**, and `UNANSWERED` is 73 (option 3 leaves the top five; option 6 enters it).
`crates/sim` is not touched. A's target arm is run on the packet and pinned as found, and it is not built (§88.1).

### 88.1 A's pick with the select box on an object (the first act)

- **The oracle**: `tools/recomp/airstrike_keys.py … target` on run1164's packet (frame 4528, slot 1's seat):
  `Options::exec@0072c4b0(36, −1, 1)` with the console's select box (`+0x328`) at one point, the object's
  `world_to_screen` at height 0 on the packet's camera (`right_drag.pixel`), and `mouse_stroke` at the object's
  position. It covers five selections (`45`; `45, 68, 105`; `156`; `88`; `45, 88`) under none and shift, on six
  objects. All 60 runs returned and the exit was 0. `AIRSTRIKE_TARGET`'s rows are the TSV's.
- **What the original issued**:
  - On slot 1's own Artillery `88` (pixel 1588, 890), the box found object **98**, not 88. The groups holding a plane
    issue `0x1c` flight `(ox 98, whom 1, 0, 0, 0, orders 10)`, `ATTACK`, the §84.4 ally arm, and shift changes
    nothing. The groups with no plane (`156`, `88`) issue `0x1f`, `Guard (98, 1, queue)`.
  - ~~On slot 0's unit `5` and city `2000`, every group issues **nothing**: the `tell_no_war` arm (neither `is_ally`
    nor `is_enemy`). On this packet, slot 0 is not slot 1's enemy.~~ Those 20 runs faulted and issued nothing because
    they stopped; slot 0 is at war with slot 1. On 5 the box names slot 1's 31, and on 2000 it names nothing (§88.3).
  - On slot 0's unit `0`, building `2005` and slot 1's unit `110`, the box found nothing. The plane groups patrol
    and the others launch-patrol to `mouse_stroke`, as §80.9's rows do.
- **Ours, as found**: `AIRSTRIKE_TARGET_AGREED` is **0 of 60**. Ours has no target arm, so it patrols on 88 (where
  the original flies on 98) and patrols on 5 and 2000 (~~where the original issues nothing~~ §88.3). Its patrol point also
  parts on every no-target row. On `0/0`, the original has (5784, 31128) and ours (2836, 32006), because ours reads
  the ground under the pixel and the row's pixel is the height-0 projection, which is not the object's ground point
  on a hill. That is the instrument's limit, not a finding about ours.
- **Why it is not built**: which object the box names is `find_target_daemon`'s bounding-volume pick. It named 98
  for 88's anchor and nothing for 110's. Ours' nearest anchor within `PICK_RADIUS` would name 88 and 110. Two more
  things are not established. ~~The enemy arm (`S_ATTACK_ORDER_ACK`, flight `ATTACK`) has no row: slot 0 is at truce
  with slot 1 here.~~ The enemy arm has eight rows on this same packet (§88.3). And the non-plane groups' `0x1f` arm on a target was not read. ~~The next act needs a packet
  where a slot is at war with the seat~~ (§88.3: run1164 is one), and ours' press at the object's own pixel (`View::pixel` with its height).

### 88.2 V on a citizen: entry 392, `OPTION_REPAIR`

- **Read**: entry 392 is V (`0x56`), kind `0x32`, mode 0, option `(3, −1)`. `KeyMap::lookup@007d4780`'s typed arm
  takes a kind of `0x32` with options 0 to 3 as `GroupData::count(COUNT_PEASANTS)`, with no owner and no `+0x49`.
  The mode-0 entries before it on V are 273 (`0x19e`), 282 (`0x1a4`) and 351 (`0x1b4`), which are building kinds,
  and 381 (`0x36`) and 386 (`0x49`), which are spells. `exec_keymap`'s default arm runs `Options::exec`'s common
  block, then `Options::do_repair@0071ccb0(0)`. That takes `can_activate(0, −1)`, units, and `COUNT_PEASANTS`, and
  arms the pick.
- **The oracle**: `airstrike_keys.py … repair`. `lookup(0, V, 0)` and shift V on eight selections, 16 rows, exit 0.
  Plain V answers 392 on the citizen of slot 1 and of slot 0 (each its own seat), and on the citizen with the
  Artillery in both orders. It answers −1 on the plane, the Artillery, the Airport and the helicopter. Shift V
  answers −1 everywhere.
- **Built**: `input::REPAIR_KEY`, `Input::repair_reach` (no modifier, units, a selected citizen of any slot) and
  `Input::arm_repair` (the common block, then the pick on the slot's own selection). They are placed after the spell
  rows in the unit branch. `play::keys::REPAIR_ENTRY` is counted, and the keys test asserts 392's key, kind, mode
  and option and the five entries ahead of it, from the install.
- **Red first**: `v_reaches_the_repair_pick_where_the_original_s_lookup_does` went 12 of 16 with the dispatch off.
  The four plain-V-on-a-citizen rows parted as `lookup 392, ours armed false`. It is now 16 of 16
  (`REPAIR_REACH_AGREED`).
- **Not established**: V on a selection with an enemy's citizen (the reach holds, and `can_activate` refuses: one
  reading), and whether the panel's Repair button runs the common block when it refuses.

### 88.3 A's pick at war: run1164 is at war, and §88.1's twenty dead rows (item 5435)

P21 stays at **287 of 360**: this is the first act, with no build. `crates/sim` is not touched.

- **No new packet was needed.** `LeaderData::is_enemy@006ebaa0` is `diplos[whom] == 0` on either side
  (`Leader` is `LeaderData` at offset 0, `diplos` at `+0x74`; `leadersc` at `0x00c061e0`). On run1164's packet
  (frame 4528) slots 0 and 1 hold `diplos` 0 toward each other, so they are at war. §88.1's truce was a misreading.
- **§88.1's "nothing" was a fault.** All 20 rows on `0/5` and `0/2000` stopped at `UC_ERR_FETCH_UNMAPPED` at
  `0x7bf77de0`. step4's `--find 0x7bf77de0` named `_Init_thread_notify@0055d3c1`: a function-local static's first
  init calls the CRT's encoded `WakeAllConditionVariable`, a DLL pointer that no IAT slot holds. The tool counted
  them as returned because it tested the package size, which its own poke had set to 0. `airstrike_keys.py` now
  pokes a `ret` at `0x55d3c1` (one thread, nothing waits) and counts any stop other than `the frame returned`.
- **The corrected `target` rows** (`… target`, 60 rows, 0 dead, 5:09): the 40 live rows are byte-identical to
  §88.1's. On the 20 that had died, the value diff runs from nothing issued to:
  - `0/5` (pixel 1522, 680): the box names **slot 1's 31**. A plane group issues
    `0x1c (ox 31, whom 1, 0, 0, 0, orders 10)`; the heli and the Artillery issue `0x1f Guard (31, 1, queue)`.
  - `0/2000` (pixel 1130, 541): the box names nothing. The planes issue `0x0a` patrol to (6240, 30048), the
    others `0x0b` launch-patrol there, with shift `01` and none `02`.
  `AIRSTRIKE_TARGET`'s 20 rows are re-pinned to these. `AIRSTRIKE_TARGET_AGREED` stays **0 of 60**.
- **The enemy arm** (`… war`, the box at each of slot 0's 21 on-view objects, plane `45` and Artillery `88`, no
  modifier, 42 rows, 0 dead, 4:18). The box names an enemy on four pixels:

  | pixel of | box names | plane `45` | Artillery `88` |
  |---|---|---|---|
  | 0/6 | 0/7 | `0x1c (7, 0, 0, 0, 0, 10)` | `0x07 move_to (3720, 27960), orders 1, queue 2, form 0, width −1` |
  | 0/12 | 0/10 | `0x1c (10, 0, …, 10)` | `0x04 attack (10, 0, ignore 0, queue 2)` |
  | 0/13 | 0/2000 | `0x1c (2000, 0, …, 10)` | `0x04 attack (2000, 0, 0, 2)` |
  | 0/2006 | 0/2000 | `0x1c (2000, 0, …, 10)` | `0x04 attack (2000, 0, 0, 2)` |

  On three pixels the box names slot 1's own (3 → 54, 5 → 31, 2002 → 54): the flight and `0x1f` guard of the
  ally arm. On the other 14 it names nothing: patrol and launch-patrol to the stroke point. The plane's enemy
  flight has the same shape as its ally flight; only `ox` and `whom` differ. `execute_at_cursor@007c6630`'s air arm takes
  `is_ally` before `is_enemy` and plays `S_ATTACK_ORDER_ACK` only on the enemy. A non-plane group on an enemy
  reaches `issue_attack`. On 7 the target's vtable `+0x48` answers no, and the group takes the `S_INVALID_ORDER`
  arm: `issue_move_to(drag_x2, drag_y2, …, MOVE_TO, drag_form, drag_form_mod, 0)` to the stroke point.
  `AIRSTRIKE_WAR` holds the 42 rows. `AIRSTRIKE_WAR_AGREED` is **0 of 42** as found: ours patrols on every row.
- **What is not established**: ~~what `+0x48` asks of object 7 and not of 10 (both are citizens, `0x32`)~~ (§88.4:
  `is_seen`, and slot 1 does not see 7). ~~Also which object the box names for a given pixel: that is still
  `find_target_daemon`'s bounding-volume pick, and it is what the build needs (§88.1). Ours' nearest anchor would
  name 6, 12, 13 and 2006 where the original names 7, 10, 2000 and 2000.~~ Built and diffed in §88.4.

### 88.4 A's pick on an object, built (item 5437)

P21 stays at **287 of 360**: A's entry was already counted, and this builds what its pick does on an object.
`crates/sim` is not touched, and run2822 was not used: the packet that 5435 read answered every question.

- **The search, read**: `Console::find_target@007cba20` widens the select box by ±5 px and hands its centre, with
  `find_cam_vec`'s line of sight, to `find_target_daemon@007c5930`. Flags bit 0 set starts the classes at the units,
  and bit 1 adds the buildings. Within a class the slots run from the seat's own (`(who + k) & 7`), each in index
  order. A slot passes `Search::valid_search@0067daa0` (`SEARCH_ALL` any; `SEARCH_NON_FRIENDLY`, 6, any but the
  seat's). An object passes when it is on the map (vslot `+0xbc`, `is_on_map`) and either `semaphore & 0x42` holds
  or it `is_seen` (vslot `+0x48`) by the seat. It is scored as the left click scores it (§60, §62), and the least
  wins: a tie keeps the first met. Player flags `0x100`/`0xd0` open the same gate; no row here has them.
- **The gate, on the packet**: `gamec` (`0x00c061e8` → `0x00e37ec0`), `semaphore.ptr[0]` (`Game +0x820`) reads
  `0x0a`, so `& 0x42` is 2: the pool lane's `StartReveal=1`. `info.flags` is 0, and `player[0..7].flags` is
  `7, 1, 0, …`. So the box names 7, which slot 1 does not see.
- **The arms, read** (`execute_at_cursor@007c6630(0, 2)`):
  - **The plane arm** (`count(COUNT_DOMAIN, 4)`) takes `find_target(SEARCH_ALL, 3)`. An object of an ally (the
    seat included) or an enemy takes `flight(ox, whom, 0, 0, 0, ATTACK)` with no queue, and shift changes nothing.
    An ally's object falls to the patrol where the group counts `COUNT_MISSILES`. An object of neither is
    `tell_no_war`, and nothing is issued.
  - **The ground arm** takes `find_target(SEARCH_NON_FRIENDLY, 3 | 0x20)` first; the daemon never reads `0x10` or
    `0x20`. On an enemy's object, the object's own `+0x48` is asked with no reveal gate: if seen,
    `attack(ox, whom, 0, queue)`; if not, `S_INVALID_ORDER` and `move_to(x, y, queue, 0, 0, MOVE_TO, drag_form,
    drag_form_mod, 0)`. Otherwise it takes `find_target(SEARCH_ALL, 1)`, units alone: an ally's unit gets
    `guard(ox, whom, queue)` and another's `follow`. Else `launch_patrol`.
- **Built**: `Input::find_target` (the daemon) and `UNITS_AND_BUILDINGS`, `UNITS_ONLY`; the two arms in
  `Input::picked_airstrike`; `Input::counts_missile`; `View::seen`; and `Input::reveal`, which the window sets from
  its fog (`World::fog` `None`, the pool lanes' reveal; `main.rs`, `App::new` and `forget_the_last_game`). The test
  harness now carries the window's unit and building volumes, the seat's scene, and the packet's camera
  (`run1164_camera`).
- **The value diff** (`AIRSTRIKE_WAR`, `AIRSTRIKE_TARGET`, run1164's walk, frame 4528):
  - `AIRSTRIKE_WAR_AGREED` goes **0 → 13 of 42**. On every pixel where the box names an object, ours now names the
    same one (3 → 54, 5 → 31, 6 → 7, 12 → 10, 13 → 2000, 2002 → 54, 2006 → 2000). The rows go from ours' patrol
    to the original's, for example `plane 0/6`: `0a 9e19… patrol` → `1c 07000000 00000000 … 0a000000`, and `u88 0/12`:
    `0b … launch_patrol` → `04 0a000000 00000000 00000000 02000000`.
  - `AIRSTRIKE_TARGET_AGREED` goes **0 → 20 of 60**: the ten rows on `0/5` (flight on 31, guard 31) and the ten on
    `1/88` (flight on 98, guard 98).
  - **The harness's camera was the first parting.** The rows' pixels are on the packet's camera, and the test
    projected them on `pinned_camera`, about 3,600 world units off in `loc_x`. With the wrong camera, a build that
    named the right object still read 0 of 42.
- **What still parts: the point, and only the point.** All 63 distinct rows still parted, across both tables,
  differ in the command's eight point bytes alone; their kind, group, queue and target agree. That includes
  `u88 0/6`'s `move_to`, which is the unseen arm, built and agreeing in everything but `(x, y)`. The tool pokes
  `mouse_stroke` with the object's position, and the pixel is that position projected at height 0. Ours reads
  the ground under the pixel. On `0/0` that is the original's (5784, 31128) against ours' (6558, 31903), which
  is the terrain's height along the view (§88.1). A press at the object's own pixel with its height, on both
  sides, is the next act's (5437a).
- **Seen red**: before the build, both counts were 0, and they stayed 0 under the wrong camera with the build in.
- **Ours, not the original's**: the anchor fallback for an object that declares no volume (§62.3);
  `MouseOver::is_over_enemy`, which the ground arm asks before its search (a hover record ours does not keep);
  the ground arm's allied-building look (`find_target(SEARCH_ALLIED, 3)`, garrison), not built; a helicopter
  alone that is not on the map (`bVar65`), which takes the plane block and is not built; and `is_map_unit`, taken
  as true for every unit on the scene.
- **What is not established**: the heli's one-member air branch (`has_air_units && one_member`) on an enemy; no
  row has it. The player flags' `0x100`/`0xd0` gate. `GroupData::valid_target` on that branch.

## 89. The voice a mixed group answers in, run on a packet (item 5438, `docs/CLIENT_FIDELITY.md` F34)

`Client fidelity:` divergent 8 → 7, provisional 10 → 11: F34 is Provisional. `crates/sim` is not touched. §59's walk
was held by a test written from the reading; it now has the original beside it, and the speaker's other arm (a
building group's `list[0]`) is built.

### 89.1 The oracle

`tools/recomp/find_leader.py <install> <packet> <out.tsv>` on run1164's packet (frame 4528). For each case it pokes
the slot's select group (`num` `+0xc`, `buildings` `+0x49`, `who` `+0x4a`, `list` `+0x8cc`) and nothing else, then
runs, under `step4.py`:

- `GroupData::find_leader@0070ccb0` with a null out-pointer, which gives the leader's object number;
- `GroupData::play_sound@0070d060`, with `SubObjectData::play_sound_nonlocal@00662600` patched to `mov eax, ecx;
  ret 8`. `play_sound` tail-jumps there with the speaker in `ecx` (`70d0a8`), so `eax` is the object whose voice
  plays, or 0 (`SOUND_INVALID`) when none does.

Every member's `flags` (`+0x8`), `inside_up` (`+0x82`) and `o_up` (`+0x8e`) are the packet's own. The three slots are
one instruction each in the listing (`46cda0`, `46ceb0`, `46ce30`), and each row prints the bits they read. The
cases, off the packet:

- slot 0's dead Scout `0` and citizen `3`: open slots, bit 0 clear;
- slot 1's citizen `14`, inside 2006;
- planes `45`, `50` and `68`, parked inside their airfields;
- figures `20` and `21`, under the captain `19`;
- a spread of twelve types in both orders, for the key;
- three building groups.

All 56 runs returned, and the exit was 0 (`28 rows …; stopped: 0 run(s) that did not return`). Each row's leader and
speaker agree, except the building groups, where `find_leader` answers −1 and `play_sound` speaks through `list[0]`
(2006, 2000 and slot 0's 2001).

### 89.2 Ours, against it

`audio::group_speaker` replaces `group_leader_unit_ty`. A building group answers in `list[0]`'s voice when the
building's slot is open (`Building::alive`, `flags & 1`), through `SoundBank::build_sound_tags`. Any other group
answers in `Sim::group_find_leader`'s voice, with `open()` asked again before it plays.
`a_group_s_speaker_against_the_original_on_run1164` runs ours' walk of the same game at the packet's frame
(`input::tests::run1164_walk`) and compares the 28 rows, in `FIND_LEADER_RUN1164`, row for row.

- **The value diff**: the field is the object whose voice plays. Ours agrees on 28 of 28 (`FIND_LEADER_AGREED`).
- **Red with the building arm off** (the old code): 25. The three building groups part: the original 2006, 2000 and
  2001, ours −1.
- **Red with `group_find_leader`'s first pass dropped** (the `on_map` test, a scratch edit, reverted): 26.
  `[14, 1]` parts (the original 1, ours 14), and so does `[45, 115]` (the original 115, ours 45).

### 89.3 The three questions (`docs/LOOP.md`, "The stop rule")

1. **Each part of the cell that is a reading:**
   - **A building group.** The order carries no `buildings` byte, so ours takes a group whose first object number is
     a building's (`[2000, 3000)`) as one. It is a reading that the original's select group never mixes units and
     buildings.
   - **When the voice is chosen.** Ours chooses it from the sim as it stands when the window mints the order (§59.4).
     Which frame the original's handler reads is not read.
2. **Each window, arm or form of ours inside the question that the comparison does not run:**
   - a unit open past its hits (`Unit::open_past_hits`). No member on the packet is one: slot 0's dead ones have the
     bit clear;
   - a dead building at `list[0]`;
   - a unit group with a building's number in it. Ours drops it. The original would ask the building's own slots;
   - the repeated group (`AudioEngine::last_group`, §59.4), which is ours;
   - another packet's types. The key's spread is twelve types of one game.
3. **What it cut out, with the row that took it.** Which category an order plays (`voice_cat_for_order`) belongs to
   F32. So does what `play_sound_nonlocal` does with the speaker: its own gates, the file it picks, and the fallback
   to `MOVE_ACK` that ours takes for an empty category. A building's voice table being empty is also F32's.

### 89.4 Ours, not the original's

- A building group is recognised by its first object number (89.3, 1).
- An empty category falls back to the speaker's `MOVE_ACK` for a building as for a unit, as ours did for units
  before this item.

## 90. Y and E on the air: options 44, 45 and 46, read, run and built (items 5439, 5442)

Item 5439 took the head of the unanswered list (`play::keys::UNANSWERED`):
options 44 (`OPTION_REPEAT`) and 46 (`OPTION_RECALL`), two entries each. This
section is the first act, the reading and the oracle. ~~**Nothing is built
yet**: the context passed 200 k before the build began (DECISIONS 134 §9).
§90.4 is the build, specified for the next session.~~ Built by item 5442
(§90.6).

### 90.1 The entries, from the install

Every entry bound on 0x45 (E) and 0x59 (Y), read from the install's
`default_keys`, `default_types`, `default_modes` and `keymap_options`. Kind is
`default_types`. "Building" means a `TypeIndex` of `0x19e` and up.

| entry | name | key | kind | mode | option |
|---|---|---|---|---|---|
| 162 | `OPTION_RETURN` | Y | −5 | 0 | 45 |
| 165 | `OPTION_CARRIER_RECALL` | Y | 351 (Aircraft Carrier) | 0 | 46 |
| 166 | `OPTION_CARRIER_REPEAT` | E | 351 | 0 | 44 |
| 185 | `OPTION_LIBRARY_CIVIC` | E | 435 | 0 | 48 (research) |
| 210 | `OPTION_BUILD_TEMPLE` | E | −1 | 1 | 0 |
| 274 | `OPTION_VILLAGE_ALL_CLEAR` | Y | 414 (the city) | 0 | 29 |
| 276 | `OPTION_VILLAGE_RENAME` | E | 414 | 0 | 279 |
| 292, 313 | the Barracks' and the Dock's trains (§92.3, reader C's F-9) | E | 427, 432 | 0 | 47 |
| 324 | `OPTION_AIRBASE_RECALL` | Y | 447 (`0x1bf`, the Airport) | 0 | 46 |
| 325 | `OPTION_AIRBASE_REPEAT` | E | 447 | 0 | 44 |
| 379, 382 | the Spy's and the General's spell | Y | 58, 54 | 0 | 4 |
| 388 | an opener | Y | 50 | 0 | 1 |

The shifted keys are 135 (shift Y, `OPTION_TOGGLE_ADVANCED`, kind −1) and
180 (shift E, `STANCE_DEFENSIVE`, kind −3). Entry 162 is option 45, not 46.
It is in the unanswered list's single-entry tail, but it shares 46's arm, so
the build answers it too: five entries in all.

### 90.2 The arms, read

`Options::exec@007188c0`'s selection switch has `case 0x2c:
set_air_repeat(this)` and `case 0x2d: case 0x2e: recall_aircraft(this)`.
Each panel that adds these options adds them with `disable` 0:
`UnitOut::make_options@00615fc0` for the Carrier and `OPTION_RETURN`, and
`BuildOut::make_options@00629ed0` for the Airport. So the key's
`Options::exec@0072c4b0` always runs the arm.

- **`Options::recall_aircraft@0071c670`**: where `Group::can_activate(0, −1)`
  holds and the semaphore's `0x10` bit is clear, the selection's `group` and
  `recall` (0x23). The sound is `S_RECALL_AIRCRAFT_ACK` (0x9e) on a building
  group (`GroupData::buildings`, `+0x49`; the listing's `cmpb $0x0,
  0x49(%ecx,%eax)` at `0071c707`). Otherwise it is `S_RETURN_TO_BASE_ACK`
  (0x9d).
- **`Options::set_air_repeat@0071c740`**: where `can_activate(0, −1)`
  holds, the leader's sound is `S_REPEAT_ORDERS_ON_ACK` or `_OFF_ACK`, by
  vslot `0xf0` (`has_repeat_air`). It then flashes. A building group
  (`+0x49`, `0071c813`) runs `GroupOut::issue_buildmask@00708820(0x80)`,
  which writes `group` and `buildmask(0x80, set 1)`; `set` is the
  function's own 1, never its argument. Any other group writes `group`
  and `unitmask(0x200000, 1)`, 9 bytes.

### 90.3 The oracle: run1164's and run1484's packets

`tools/recomp/airstrike_keys.py … recall` (item 5439) runs
`KeyMap::lookup@007d4780(0, key, 0)` on Y, shift Y, E and shift E. It then
runs `Options::exec@0072c4b0` of 44, 45 and 46 on each selection. On
run1164's packet (frame 4528) there were ten selections and 70 rows. On
run1484's (frame 676, `… recall carrier`), the Carrier `1/18`, 7 rows. Every
run returned (`0 run(s) that did not return`, exit 0 both times).

| selection | Y | shift Y | E | shift E |
|---|---|---|---|---|
| Carrier 18 (run1484) | 165 | 135 | 166 | 180 |
| plane 45; planes 45, 68, 105 | 162 | 135 | −1 | 180 |
| plane with heli 45, 156; plane with Artillery, both orders | 162 | 135 | −1 | 180 |
| heli 156; Artillery 88 | −1 | 135 | −1 | 180 |
| citizen 1 (slot 1, slot 0) | 388 | 135 | −1 | 180 |
| Airport 2022 | 324 | 135 | 325 | −1 |

These are the packages after their size. 45 and 46 are byte-identical on
every row:

| selection | exec 44 | exec 45, 46 |
|---|---|---|
| Carrier 18 | `0001011200` `20 00002000 01000000` | `0001011200` `23` |
| plane 45 | `0001012d00` `20 00002000 01000000` | `0001012d00` `23` |
| planes 45, 68, 105 | `0003012d00440069 00` `20 00002000 01000000` | `0003012d0044006900` `23` |
| Airport 2022 | `000101e607` `21 80000000 01000000` | `000101e607` `23` |

The exec rows mint on every selection of the slot's own, whatever the key's
reach. For example, the Artillery's exec 44 is `group` and `unitmask`. The
key's reach is `lookup`'s alone.

### 90.4 The build owed (built, §90.6)

1. **The reach on units.** On plain Y with no modifier on a unit selection:
   - 162 takes the selection when its air units less its helicopters are not
     zero (`GroupData::count` over every live member, a plane in its Airport
     included, as `Input::airstrike_reach` counts). There is no −6 entry
     ahead of it on Y, so a mixed selection takes it too.
   - Otherwise 165 takes it when the selection counts a Carrier
     (`count(COUNT_TYPE, get_graft(351))`, the lineage test
     `Input::spell_key` uses).
   - Either answers `group` and `recall`, ahead of the spell rows. Today
     `spell_key` yields to both and answers nothing. They are
     `SPELL_KEYS_YIELD_TO`, which this build retires.

   On plain E, 166 takes a selection counting a Carrier, and the answer is
   `group` and `unitmask(0x200000, 1)`. A build page open (mode 1) is
   walked first, so 210, the Temple's placement, comes ahead of 166.
2. **The reach on buildings.** On plain Y, 324 takes a selection that
   holds an Airport (`0x1bf`), unless the city (274) is held. On plain E,
   325 takes it, unless the city (276) or a typed row ahead of it (185,
   292, 313) is held. Each answers `recall`, or `buildmask(0x80, 1)`. Both
   come ahead of the Market's rows (353 and up).
3. **The arm's common block** (`Input::exec_no_option`) runs first, as
   for V (§88.2).
4. **The count.** `ORIGINAL_KEYS` goes from 287 to 292, and `UNANSWERED`
   goes from 73 to 68. The head becomes `[(-1, 2), (0, 1), (6, 1), (8,
   1), (9, 1)]` by `unanswered_by_option`'s order, which the test prints.
5. **The test.** §90.3's rows are pressed through `Event::Key` on ours'
   walk of run1164 (`run1164_walk`), and the Carrier on a hand-built scene.
   Each row is red first on the base tree: 162, 165 and 324 answer
   nothing there, and 166 and 325 answer nothing or another entry.

### 90.5 What is not established

The build (§90.6) stands on the same three:

- **The Carrier's repeat bit is not carried by the sim.**
  `Sim::group_action_unitmask` carries `0x100` alone and returns 0 for
  `0x200000`. `Group::action_unitmask@006fcb90` toggles any other mask on
  every active member by the first member's bit, with no plane skip
  (`Unit::unit_masks`, `UnitData::has_repeat_air@0046cec0`). The order
  will be minted as the original mints it, but ours' walk will not apply
  it. That needs a `crates/sim` change, which is not booked.
- The two sounds and the flash are the console's and are not built.
- No packet holds a Carrier with planes aboard, or a Carrier beside an
  Airport in one selection.
- The Carrier's rows run on a scene of ours with no walk (run1484's
  packet has no walk of ours behind it), so 165's and 166's lineage test
  falls back to the type itself (`Input::counts_type`); no nation's
  Carrier variant is pressed.
- ~~Shift E (180, `STANCE_DEFENSIVE`) on the Artillery and the citizen
  mints no `stance` here, where `lookup` answers 180.~~ Run in §92.2: the
  original's `do_stance` mints none there either. ~~The original's exec
  of 180 on them was not run (item 5442's journal, 5442a).~~

### 90.6 The build (item 5442)

**P21 moves 287 of 360 → 292 of 360**, and `UNANSWERED` 73 → 68: options
44 and 46 leave the top five, whose head is now `[(-1, 2), (0, 1), (6, 1),
(8, 1), (9, 1)]` (`the_unanswered_entries_by_the_option_each_reaches`).
The entries are `input::AIR_KEY_ENTRIES`: 162, 165 and 324 on Y (0x59),
166 and 325 on E (0x45). `crates/sim` is not touched.

- **The reach, `Input::air_key`.** Plain Y or E, no modifier. On units,
  Y takes 162 where `Input::air_counts` (the live members' kinds, which
  `airstrike_reach` now shares) counts an air unit that is no helicopter,
  else 165 where `Input::counts_type(CARRIER)` holds (the lineage test,
  lifted out of `spell_key`); E takes 166 on the Carrier. It runs after
  the page's mode 1 (`page_key`, so 210 comes first) and ahead of the
  spell rows and the opener 388. On buildings, Y takes 324 and E 325
  where `holds_type(AIRPORT)` holds and the city does not; the typed rows
  win by entry (`typed.is_none_or(|r| entry < r.0)`), and the Market's
  rows come after.
- **The arms.** `Input::arm_recall` (45, 46) and `Input::arm_air_repeat`
  (44) each run `exec_no_option` first, then, on the slot's own selection
  with members and no line open, mint `group` with `recall`, or with
  `buildmask(0x80, 1)` on buildings and `unitmask(0x200000, 1)` on units.
- **The spell walk's yield is retired.** `spell_key` now returns the
  row's spell or none. `SPELL_KEYS_YIELD_TO` is gone. The keys test now
  pins the mode-0 entries ahead of each air entry on its key: none before
  162 and 166, 162 before 165, and on a building the city's 274 and 276
  and the typed 185, 292 and 313.

**The test, `y_and_e_on_the_air_against_the_original_s_packets`, agrees on
77 of 77 (`RECALL_AGREED`).** It holds §90.3's 44 lookup rows (Y, shift Y,
E and shift E on eleven selections) and 33 exec rows. A lookup row whose
answer is one of the five agrees when ours' press mints the matching
arm's package byte for byte. Any other row agrees when ours mints neither
arm's package. An exec row agrees when the arm, run on the selection,
mints the original's package. **Red first**: with `air_key` answering
none, as on the base tree, it read 68 of 77. The nine rows that parted
were 162 on five selections, 324, 325, 165 and 166, so each of the five
entries was red.

**The value diff** (run1164 frame 4528; run1484 frame 676), ours on the
base tree against ours now, the original's beside it:

| selection | key | the original | ours, base | ours, now |
|---|---|---|---|---|
| plane 45 | Y | `0001012d0023` | nothing | `0001012d0023` |
| planes 45, 68, 105 | Y | `0003012d004400690023` | nothing | the same |
| plane 45, heli 156 | Y | `0002012d009c0023` | nothing | the same |
| plane 45, Artillery 88 (both orders) | Y | `0002012d00580023`, `00020158002d0023` | nothing | the same |
| Airport 2022 | Y | `000101e60723` | nothing | the same |
| Airport 2022 | E | `000101e607218000000001000000` | nothing | the same |
| Carrier 18 | Y | `000101120023` | nothing | the same |
| Carrier 18 | E | `0001011200200000200001000000` | nothing | the same |

**One pin a walk read moved.** `driven::spells`' Y beside a Bomber, with
the General: the base yielded and answered nothing. Ours now mints
`group [general, bomber]` and `recall`, which is 162's answer, as the
oracle's plane-and-Artillery rows give it.

**Every frame**: nothing. The reach runs on a key press only.

## 91. Which object a click picks, run on the packet (item 5441, `docs/CLIENT_FIDELITY.md` F05)

`Client fidelity:` stays as it stands: F05 is still **Divergent**, now on a measured counterexample rather than a
reading's. `crates/sim` is not touched. This is the first act. It runs the original's click pick and sets it beside
ours. It builds no part of the pick.

### 91.1 The oracle

`tools/recomp/left_click.py <install> <packet> <out> --search 1000,100,1800,900,20 --who N --group-who W --mode M`
on run1164's packet (frame 4528, the packet's camera, `run1164_camera`). It runs `Console::left_click@007c3bc0(0, 0)`
under `step4.py` with no stub on the pick. The only pokes:

- the seat (`right_drag.Seat.seat`);
- the press and the release, both at the pixel (`select_x`..`select_y2`, `+0x328`);
- the slot's select group, empty (`num` 0), with its `who` byte (`+0x4a`) `W`;
- `_Init_thread_notify` answered `ret` (item 5429);
- a `jmp` to the function's epilogue (`0x7c3d3b`) at the stop, where `--hook` reads the walk's best off the
  stack: `[esp+8]` its slot, `[esp+0xc]` its index, `[esp+0x10]` its score.

`units` stops at `0x7c4159`. There the render tree's walk (units through `UnitOut`, buildings through `WallOut`)
and the drawn unit list's walk have met, and the goods gate begins. `herds` stops at `0x7c45ca`, where every path
meets. It runs with the goods tree's count (`0xc0ae70`) poked 0, so the herd and item walks run and the good walk
does not. Each map is 1,681 pixels, every run reached its stop, and every exit was 0:

| map | seat | `who` byte | objects found |
|---|---|---|---|
| `run1164-seat0-who0-units` | 0 | 0 | 23 |
| `run1164-seat1-who0-units` | 1 | 0 | 59 |
| `run1164-seat1-who1-units` | 1 | 1 | 67 |
| `run1164-seat0-who0-herds` | 0 | 0 | 23, every pixel equal to the `units` map |

The maps are under `~/ron-data/left-click/`, and `input::tests::LEFT_CLICK_MAPS` holds the three `units` maps. Each
map takes an enemy's units and buildings: slot 1's are seat 0's enemies, and slot 0's are seat 1's.

### 91.2 What the original's run showed, read at the listing

- **The owner condition on later candidates** (§60.4's open question, answered). Once a best exists (`[esp+0xc] ≥
  0`, listing `7c3de3`), a later candidate is scored only if its slot equals the select group's `who` byte
  (`movzbl 0x4a(…)`, `7c3dfe`–`7c3e05`). The drawn-list walk does the same. `Group::clear@00713e80` writes that byte
  0, so after any clear, a first hit is replaced only by slot 0's objects. The `who` 0 and `who` 1 maps of seat 1
  part on many pixels.
- **The goods cannot run on any packet on disk.** The good walk's first good runs
  `GraphicPieces::verify_load@00906550` on piece `first_good_piece + type`. Its `loaded`
  flag (`+0x744`'s array) is 0, so `init_good_data@008efa60` reads the piece's XML node, at `0x7887af14`, past the
  packet's ranges. Across 216 packets under `~/ron-golden`, no packet has more than 3 of the 50 good pieces loaded.
  A good's volume is loaded the first time a click scores it, so only a packet taken after a click on each
  resource type would hold it. `step4.py` gained a `towupper` stub on the way.
- **The herds and items change nothing on this view.** The `herds` map equals the `units` map on every pixel.

### 91.3 Ours, against it

`a_left_click_s_pick_against_the_original_s_walk` presses ours' `Input::press_select` at every pixel of the three
`units` maps on ours' walk of run1164's game at the packet's frame (`run1164_walk`), with the window's volumes
(`unit_volumes`, `keyed_input`). It compares the object ours selects with the one the original keeps.

- **The value diff**: the field is the selected object (slot, index), or none. Ours agrees on **4,919 of 5,043**
  (`LEFT_CLICK_AGREED`). It was red as found: 124 pixels part.
- **What parts, by kind** (the test prints each pixel; 20 + 88 + 16):
  - **The owner condition.** At seat 1 with `who` 0, on 73 pixels the original keeps a first-met own object and
    ours takes another own object with a lower score. On 3 more, it keeps slot 0's 0/1 where ours takes 0/2001. At
    seat 0 with `who` 0, on 16 pixels both name an enemy and they differ: the original keeps 1/34, 1/88, 1/80 or
    1/71, and ours takes 1/28, 1/99, 1/108 or 1/21. When the byte is 0, a slot-1 first hit cannot be replaced
    by slot 1's objects. Ours takes the least.
  - **The reveal.** At seat 1, under both `who` values, there are 9 pixels where the original names slot 0's 1, 7 or
    10 and ours names nothing. Ours admits another slot's object only if the seat sees it (`u.seen`). The packet's
    reveal (`semaphore & 0x42`, §88.4) admits every object, and ours' `press_select` does not read
    `Input::reveal`, which `find_target` does.
  - **Named by the original, nothing by ours, not read.** At seat 0: 1/110 (1080, 480), 1/34 (1500, 700), 1/88
    (1620, 720), and its own 0/10 (1000, 600). At seat 1, under both `who` values: 1/110, 1/40 and 1/41.
  - **Own against own at seat 1 with `who` 1**, where the owner condition does not bite: four pixels (44/52,
    87/47, 55/16, 16/55). This is the render tree's walk order or the scores. Not read.
- **The comparison can fail**: it fails on 124 pixels, and every one prints both sides.

### 91.4 The three questions (`docs/LOOP.md`, "The stop rule")

1. **Each part of the cell that is a reading:**
   - which candidates are goods, herds and items, and their scorers (`GoodOut`, `ItemOut`, a herd's `0.0, 0.0`):
     §62.1's reading. The run has no good: the walk was stopped before it (`units`) or skipped (`herds`);
   - the select group's `who` byte in the window's own states. The maps take 0 (after a clear) and the seat (a
     selection of its own); which one a person's click meets is read from `Group::clear`, not measured.
2. **Each window, arm or form of ours inside the question that the comparison does not run:**
   - the anchor fallback for an object with no volume (§62.3): every object the maps name has a volume on both sides;
   - a press and a release apart (the midpoint pick pixel, §60.3);
   - ctrl, alt and shift: the maps hold no modifier, and with one held the goods gate and the selection arms differ;
   - the `prefs & 0x400` arm (`execute_at_cursor` on a click with members);
   - the 0x1a5/0x1a6 rule that skips a good of type 5;
   - another packet's view, and any zoom but the packet's.
3. **What it cut out, with the row that took it.** The goods, herds and items as candidates: F05's own question
   names them, so it is not cut. The row stays Divergent on them until a packet holds a good's volume (91.2).

### 91.5 Ours, not the original's, as measured

- ours takes the least score over every candidate, where the original keeps a first hit unless a later one is of
  the group's `who` slot;
- ours admits only the seen objects of another slot under the pool lanes' reveal;
- a tie goes to the lower id, where the original walks its render tree in order;
- goods, herds and items are not candidates.

### 91.6 What is not established

- the render tree's order (`objects +0x224`), which decides a first hit;
- why 1/110, 0/10, 1/40 and 1/41 score in the original and not in ours;
- a good's volume as the original loads it: no packet holds one;
- ~~the `who` byte a person's click meets in the window: ours keeps no such byte~~ ours keeps it since item 5446
  (§93.1); which byte a person's click meets is still a reading.

## 92. Option −1's two and shift E's stance, run on the packet (item 5445)

**P21 stays 292 of 360**, and `UNANSWERED` stays 68. Both halves of the
item were run on run1164's packet (frame 4528), and neither answer was the
one the booking expected. `crates/sim` is not touched.

### 92.1 Option −1's two: entries 2 and 3

The two are `SYSTEM_TOGGLE_DEBUG_CONSOLE` on `` ` `` (0xc0) and shift
`` ` `` (0x100c0), kind −1, mode 0, option −1 (§70.1; the keys test
holds them to the install). `tools/recomp/airstrike_keys.py … stance`
runs `KeyMap::lookup@007d4780(0, key, 0)` on eleven selections, the
empty one too: it answers 2 and 3 on every one, every run on the
`stopped: the frame returned` line (22 of 22).

`Console::exec_keymap@007c2ce0`'s case 2, 3 and 4 toggles the console
window (`console_win`'s show or hide slot) only where `cheat_keys` is set
and `semaphore[0] & 4` is clear. The packet's `Console::cheat_keys`
(`+0x1cf0`) reads **0**, the retail default (§70.1). So in the original's
game the key does nothing; the console comes only from `StartConsole=1`
at launch (`Game::solo_checks`, `docs/ORACLE.md`), and once open,
`ConsoleWin::on_key_down` takes 0xc0 itself.

~~**Not built.** Ours opens its console on the key, and §70.4 lists that
as ours, not the original's.~~ Built by item 5472 (§106), on DECISIONS
205 §4's ruling. Answering 2 and 3 means ours' console moves
behind a switch of ours, as the original's sits behind `cheat_keys` and
`StartConsole`. That reverses a recorded choice of ours' interface, so it
is the driver's word, not this item's.

### 92.2 Shift E's stance on the Artillery and the citizens

Item 5442 parked (5442a) that ours mints no `stance` for shift E (180,
`STANCE_DEFENSIVE`) on the Artillery 88 and the citizen 1, where `lookup`
answers 180. The same mode runs `Options::exec@0072c4b0(0x11, 1, 0)`,
which is `Options::do_stance@00721480(1)`, on the same eleven selections.
**The original mints nothing on them either.** `do_stance` takes a
non-negative option only where `GroupData::get_stance_type@0070d370` is
`STANCE_COMBAT`, and the Artillery, the citizens and the plane beside
the Artillery are not:

| selection | lookup, shift E | the original's package | ours |
|---|---|---|---|
| plane 45 | 180 | `0001012d000201000000` | the same |
| planes 45, 68, 105 | 180 | `0003012d00440069000201000000` | the same |
| heli 156 | 180 | `0001019c000201000000` | the same |
| plane 45, heli 156 | 180 | `0002012d009c000201000000` | the same |
| Artillery 88; citizen 1 (slot 1, slot 0); plane 45 and Artillery 88, both orders | 180 | nothing | nothing |
| Airport 2022; empty | −1 | nothing | nothing |

**The test, `shift_e_s_stance_against_the_original_s_packet`, agrees on
11 of 11 (`STANCE_AGREED`).** It presses shift E through `Event::Key` on
ours' walk of run1164. **Red**: with ours' combat test dropped it read
6 of 11, and the five rows that parted are the five the original refuses
(the Artillery `00010158000201000000`, the citizens, the plane with the
Artillery both ways). So 5442a was ours agreeing. No value moved.

### 92.3 The client's fix-afters (the pass of 2026-12-20, second)

- **Reader C's F-11.** `AIR_KEY_ENTRIES` holds the characters the reach
  reads (`RECALL_KEY`, `REPEAT_KEY`). The count takes `virtual_key` of
  them, and the keys test asserts each against the install with the
  layer's `CARRIER` and `AIRPORT`. Red: with Y drifted to U the keys
  tests read `UNANSWERED` 71 and the count 89, not 68 and 85.
- **Reader D's D1.** Ours' `~` console line is filed as the key capture,
  not modal (`main.rs`'s `KeyScroll`). `ConsoleWin::show` sets
  `key_capture` and never `set_modal`. The scroll sweep
  (`every_window_of_ours_holds_the_keys_as_the_original_s_and_no_edge`)
  gains the console as a seventh window, 56 states, and asserts each
  window's modal and capture terms. It was red first, `(true, true)`
  against `(false, true)`. The keys and the edges answer as before: off
  and on.
- **Reader D's D2, D3, D7 and D8**, each pointed at from its row's cell
  (`docs/CLIENT_FIDELITY.md` F12, F38, F39, F34), all readings:
  - D2 (F12): ours holds every edge off while ~~the left button,~~ (gone,
    item 5517, §115.10) the minimap or a middle drag is held (`main.rs`, `allow_edge`).
    `Camera::check_scroll@008440f0` reads none of the three, and passes
    the left and right edges at once under the console's `dragging`
    (parked 5384c).
  - D3 (F38, Divergent): ours' end window shuts the `~` console line
    (`end_opened`). `ConsoleWin` is a key capture, and neither
    `EndGameWin::exec@0083bcc0`'s release of the modal stack nor
    `Game::process_end_game@00591ce0`'s hides shut it, so the original's
    keeps the keyboard over the end window. ~~What the dispatch does with an
    Escape the console declines is not traced.~~ The console takes Escape
    itself and hides (item 5458, §98.1 row 8), and ours is built so.
  - D7 (F39): not run, an absent key for the timing, low and high
    thresholds (`System::init@00599700`'s fallbacks, listing
    `599807`–`5998ab`; run2820 ran only `right`'s), and a repeated
    `[RISE OF NATIONS]` section, which ours' `profile_string` scans past.
  - D8 (F34, Missing): a selection's voice,
    `SelectGroup::selection_sound@007162c0` (the same leader rule with no
    `flags & 1` re-check). Ours parses `SoundTypeCat::Select` and never
    plays it.
- **Reader C's F-9.** §90.1's 292 is the Barracks' (427), not the Siege
  Factory's.
- **Reader C's F-4** (the pick's fogged gate, never compared) is not
  taken. It needs `target`'s rows rerun with `semaphore[0] & 0x42`
  cleared on the packet, against ours' `find_target` with `reveal`
  false.

### 92.4 What is not established

- `do_stance` on a Carrier, a Spy, a General or a mixed caster group: no
  row selects one.
- That `StartConsole` and `cheat_keys` are the original's only roads to
  its console in a game (§70.4: `prefs2_get`'s key name is not read).
  Ours builds those two and no other (§106).
- The fogged pick (F-4, above).

## 93. The click's owner byte, built; the reveal, measured and not taken (item 5446, `docs/CLIENT_FIDELITY.md` F05)

`Client fidelity:` stays as it stands: F05 is **Divergent**. `crates/sim` is not touched. §91's maps were not
re-run in the original: the build is scored against the maps item 5441 took.

### 93.1 What is built

- **The byte** (`Input::group_who`, `SelectGroup +0x4a`). A left press's selection sets it to the picked object's
  slot, or 0 on none. The box selection sets it to the slot it took, or 0. Escape's clear sets 0. The window's other
  selection writers (`main.rs`: the cycle, `playfeel::all_current`) do not set it yet.
- **The owner condition** (§91.2) in `Input::walk_pick`: the first scored candidate is the best. After that, a
  candidate replaces it only when its slot is the byte and its score is strictly less.
- **The order** (ours): the buildings by `x + y` (the render tree's key, `ObjectsOut::sort_all@00657320`), a tie to
  the lower id. Then the units by `y`, then `x`, then the lower id. The original's units come from the drawn list,
  which follows the screen's tile list (`TerrainOut::render@008558b0`), and that is not read.
- **The gate** stays the seat's own or a seen object (§69).

### 93.2 How the order was chosen

The order is a fit, not a reading. With the owner condition on, these are the counts of 5,043 for the unit
orders tried:

| order | count |
|---|---|
| id | 4,906 |
| `x + y` | 4,924 |
| `y − x` | 4,933 |
| `y`, then `x` | **4,940** |
| 32-unit cells by row | 4,943 |
| 64-unit cells | 4,940 |
| 128- and 256-unit cells | 4,929, 4,928 |
| 512- and 1024-unit cells | 4,912, 4,917 |

The plain row order was taken over the 32-unit cell, which scores 3 more, because nothing read names a cell size.

### 93.3 The value diff, each term alone, each map apart

`a_left_click_s_pick_against_the_original_s_walk` now prints each term switched on alone, on the scored walk
without the anchor fallback. The terms are the reveal (`find_target`'s `semaphore & 0x42` arm: every object
admitted) and the owner condition. Each map is a separate history (reader B's F3), so each is scored apart.

| map | neither | reveal | owner | both | the press |
|---|---|---|---|---|---|
| seat 0, `who` 0 | 1,661 | 1,478 | 1,674 | 1,503 | 1,674 |
| seat 1, `who` 0 | 1,593 | 1,604 | 1,601 | 1,612 | 1,601 |
| seat 1, `who` 1 | 1,665 | 1,670 | 1,665 | 1,673 | 1,665 |
| all | 4,919 | 4,752 | 4,940 | 4,788 | **4,940** |

`LEFT_CLICK_AGREED` goes from 4,919 to **4,940** of 5,043. "Neither" is item 5441's count, red as found. The owner
condition moves only the `who` 0 maps. At `who` 1 at seat 1, the byte is the seat's own slot, and the condition
changes no pixel.

**The reveal is not taken.** At seat 0 it costs 183 pixels: the original keeps nothing, and ours, with every object
admitted, names an enemy. At seat 1 it gains 11 and 5. So the original's walk admits by seat, and on this packet
`semaphore & 0x42` (2, §88.4) does not admit everything at seat 0. The press keeps the seen gate. What the walk's
gate reads is parked (5446a).

What still parts, with the press (103 pixels):

- own against own: 65 at seat 1 with `who` 0, and 4 at `who` 1;
- the original names another slot's object and ours names none: 9 in each seat-1 map (§91.3's reveal pixels), and
  3 at seat 0;
- the original names its own object and ours names none: 1, 3 and 3;
- other's against other's: 3 at seat 0, and 3 at seat 1 with `who` 0.

### 93.4 The three questions (`docs/LOOP.md`, "The stop rule")

1. **What is a reading:** the byte's writers (`Group::add`, `Group::clear`), and the render tree's key. The
   units' order is a fit (93.2).
2. **What the comparison does not run:** the window's other selection writers and the byte they leave, a press apart
   from its release, the modifiers, the `prefs & 0x400` arm, the anchor fallback, and another view.
3. **What it cut out:** nothing. The goods, herds and items stay inside F05's question (§91.4).

### 93.5 What is not established

- the drawn unit list's order (the screen's tile list) and the render tree's order on equal keys;
- the walk's gate on this packet: seat-dependent, and not the reveal (5446a);
- the drawn-objects term and the observer arm (reader D's D10). Neither is switched off in the original's run here;
- the 69 own-against-own pixels at seat 1.

## 94. The trader's search through the daemon's own gate (item 5447, `docs/CLIENT_FIDELITY.md` F10)

*Item 5447, 2026-12-20. §86's `trade_pick` is rebuilt as `find_target_daemon@007c5930` walks: its gate, its
first met, and no anchor. The ledger's A-13 trader row is built. F10 moves Divergent to Provisional. `crates/sim`
is not touched.*

### 94.1 The handler's arms, read

Read from the decompile export of `find_target_daemon` and its two callers, both passing flags `0x802`:

- **Classes**: from `~flags & 1` to `flags & 2`, so 1 and 2 under `0x802`. Within a class, the slots are
  `(who + k) & 7` for k 0..7 (no `0x80`). Each slot needs a live leader (`list[slot] & 1`), and
  `valid_search(who, SEARCH_NON_ENEMY, slot)` must pass when `who >= 0`. Within a slot, objects go in index order.
- **The gate (:78 to :86)**: an object must have `+8 & 1` and vslot `+0xbc`. It then passes on any one of:
  - `semaphore.ptr[0] & 0x42`, the display reveal;
  - the observer arm: `player[play].flags & 0x100` or `& 0xd0`, with `semaphore & 4` or `info.flags & 0x80` clear;
  - vslot `+0x48(who, 0)`, `is_seen`.
- **The arm**: vslot `+0x1c` zero is the unit arm (flags `0x100`, `0x400`, `0x4000`, `0x8000`, and
  `UnitOut::distance_to_bounding_volume` halved). Nonzero is the building arm: `0x800` `is_trade`, `0x1000`
  `is_sea_trade`, then `WallOut::distance_to_bounding_volume`. A building whose distance is the `1e5` miss is
  skipped (:180). Nothing falls back to an anchor.
- **The keep**: the filter (`FILTER_ALL` for the first end, `FILTER_NOT_ME` for the second), then `d < best`,
  strictly. The first met keeps a tie.

### 94.2 The oracle: run1645's packet

`tools/recomp/right_drag.py --search 450,150,1350,810,30` ran on run1645's packet (frame 1000, the console slot 1),
713 pixels a map, with every run returning. `--semaphore B` (new) pokes the reveal byte. A grep of every held packet
(212) found one where a non-enemy slot's city stands on the camera: run1645. Its slots 0 and 1 are allied
(`diplos` 2), and slot 2 is at peace with both (`diplos` 1). The packet's semaphore byte is `0x0a`.

| seat | slot 1 to it | semaphore | pixels naming slot 1's capital 2000 |
|---|---|---|---|
| 1 | its own | `0x0a` held | 56 |
| 0 | ally | `0x0a` held | 56, the same pixels |
| 2 | peace | `0x0a` held | 56, the same pixels |
| 2 | peace | `0x08` (`0x42` cleared) | **0** |

The maps are `~/ron-data/trade-search/run1645-*.map`. Seat 2 does not see slot 1's base, and the reveal admits the
city there. The cleared map also rules out the observer arm on this seat (it would admit under `0x08`).

### 94.3 What is built, each red first

`Input::trade_pick` (`a_trader_s_search_through_the_daemon_s_gate`, seat 3, slots 1 and 5 not at war with it):

- **The gate**: `reveal || id.who == who || seen`, as `find_target` (§88.4) has it. Red on the base: an unseen city
  under the reveal named nothing, where run1645's seat 2 names 2000.
- **The first met**: a tie keeps the lower `((id.who − who) & 7, id.o)`. Red on the base: slot 1's city, where the
  daemon meets slot 5's first from seat 3.
- **No volume, no find**: §86.4's anchor fallback is gone. Red on the base: a city with no key was found by its
  anchor. `minted_a_plane_and_a_trader_drag_as_the_original` now keys its buildings with a box, as the window keys
  every building with its pieces.

`TRADE_SEARCH_AGREED` holds at `(939, 881, 939)`. No pixel of run1164's three maps crossed any of the three arms.

### 94.4 The three questions (`docs/LOOP.md`, "The stop rule")

1. **The readings**: the handler's arms (§94.1) and the strict keep. The gate is run on a packet (§94.2). The order
   and the miss are each one reading, tested on a hand-built scene.
2. **Not run**: ours' walk of run1645 at the packet's camera, so the 56 pixels are not counted on ours (5447a). Also
   not run: the observer arm (ours seats no observer), class 2, and the second end on a packet (5429b).
3. **Cut out**: nothing.

### 94.5 What is not established

- Ours' map on run1645: ours walks run1645 whole (`diff::diplomacy_take`), but the client has no walk of it yet
  (5447a).
- The observer arm, `flags & 0x1d0`: no client seat is an observer.
- The class `uVar10` 2 (§86.4).

## 95. The window holds `dragging` as the original's two bits (item 5455, `docs/CLIENT_FIDELITY.md` F09)

DECISIONS 203 §3: a row whose question is one field of the original's is built as that field. `Console::dragging`
is bits 1 (the left) and 2 (the right) for the main view, 4 for the ping's spline, 8 and `0x10` for the editor. Ours
held it as three latches (`Input::right_spoiled`, the window's `right_idle` and `left_swallowed`); reader C found
four arms where they part (`gates/pass-1228-reader-c.md` C1, C2, C6, C7). This section is the table first, read at
the address on the export, then the build.

### 95.1 Every arm that reads or writes `dragging`, ours beside it

"As found" is the base `376056f7`; "built" is this item's window. **Parts** is a counterexample inside F09's
question; **out** is another row's or cut from v1 (the editor, the scenario, CtW's own `dragging` fields).

| # | the original's arm (line of the export) | as found | built |
| --- | --- | --- | --- |
| 1 | `down@007cd8f0` :40-53: `param_3` 3, or a left press under `OPTION_PING` with `selecting_spot`: 4, the ping's spline | out (F26) | out |
| 2 | `down` :65-68: a right press over a select group whose count is 0, outside the editor: returns, `dragging` untouched | `right_idle` (run, §87.3) | the field untouched |
| 3 | `down` :69-83: from 0, `select_x`/`select_x2` and `drag_x`/`drag_x2` at the press | the stroke's origin; under 3 the anchor (run) | the same |
| 4 | `down` :85-88: from 0, `drag_stamp` the graphic tick | the stroke's tick | the same |
| 5 | `down` :89-90: a right press ORs 2 (0 → 2, 1 → 3) | 0 → 2; **1 → 3 parts** (C1): ours never read the held left, and its release moved | 1 → 3; the release issues nothing |
| 6 | `down` :103-107: a left press on exactly 2 that `is_dragging_formation` answers: the cycle, return (2 kept, `clicking` untouched) | `FormPress` through `cycles_form` | the same, the window asking `cycles_form` |
| 7 | `down` :109: any other left press ORs 1 (0 → 1, 2 → 3) | 0 → 1, 2 → 3 anchored (§87.3); **after a first non-cycling left's release parts** (C2): `right_spoiled` still stood, so the second was anchored | the first release wrote 0, so the second is 0 → 1, the left's own |
| 8 | `down` :114-145: the editor's grab, bits 8 and `0x10` | out (editor) | out |
| 9 | `down` :150: `clicking` 1 after every body that did not return | a new stroke undragged; **under a held left the right press re-arms it: parts** (C1) | the held left is re-armed, measured from its own press under the right threshold |
| 10 | `is_dragging_formation@007c62c0` :13-16: `dragging` exactly 2, the editor off, `prefs & 0x400` clear | asked only under a counted right press | the same |
| 11 | `is_dragging_formation` :17-19: the group's `+0x49` 0 and its count not 0 | `!building`, non-empty | the same |
| 12 | `is_dragging_formation` :21, `Group::can_activate@00708290(1, −1)`: the group's `+0x4a` the console's `who` (listing `708331`, else 0 after `is_team`), `semaphore[0] & 0x40` clear, the count, and not every member off the map with none of domain 2 | **parts** (C6): none asked | the selection the slot's own (`Input::foreign`), and a member alive on the map or of the air, as ours' `picked_attack_ground` reads `can_activate(1, −1)`; `0x40` not ours (F10's C3) |
| 13 | `is_dragging_formation` :23: `clicking` 0, or `cursors.cursor` −1 | `dragged`, or the pointer `MAIN` (run, §82) | the same |
| 14 | `on_right_up@007cd3c0` :84: `dragging` not 2 (or `semaphore[0] & 0x40`): the clear, nothing | 3 from the right, and 0 or 1 over an empty group, refused; **3 from the left issued: parts** (C1) | every value but 2 issues nothing |
| 15 | `on_right_up` :87: the player's flags `& 1`, `0x100`, `0xd0` | none | none (F10's C3, not this field's) |
| 16 | `on_right_up` :90-92: `can_activate(1, who)` | `Input::event` drops a foreign group's order | the same |
| 17 | `on_right_up` :100-103: `clicking`: `right_click`; else the drag's arms | `RightPress` or `RightDrag` by the right stroke (F02, §82) | the same |
| 18 | `on_right_up` :211-213: 0, and `clicking` 0, on every path | the latches taken; a held left's release lost (`left_swallowed`) | the field 0; a held left stroke dropped |
| 19 | `on_left_up@007cde90` :118: 2: returns, 2 kept | `left_swallowed` after a cycling press (run, §82) | the field 2 |
| 20 | `on_left_up` :126-136: `suppress_click` inside half the double-click time: to the end, 0 | out (`left_click` :124 writes it; the double click's row) | out |
| 21 | `on_left_up` :138-143: 0: returns | `left_swallowed` from the right release; **from a left-first 3 not set: parts** (C1) | the field 0 |
| 22 | `on_left_up` :144-150: `mouse_selection_disabled`: the clear, 0 | out (scenario) | out |
| 23 | `on_left_up` :162-169: 4: the ping's spot, 0 | out (F26) | out |
| 24 | `on_left_up` :171-177: `clicking`: 0, then `left_click`, whose ray is at `select_x2` and whose 2-D point is `(select_x + select_x2) >> 1` (`left_click@007c3bc0` :141-144, passed to every walk's score at :191, :237, :314, :337, :390) | `Press` at the stroke's origin, ray and point; **under 3 from the right the point is the midpoint with the right press: parts** (C7) | `Event::Click`: the ray at the cursor, the point the midpoint of the stroke's `select_x` and the cursor |
| 25 | `on_left_up` :195-238: the cheat's `set_view` under scene flag `0x10` | out | out |
| 26 | `on_left_up` :241-253: `selecting_spot`: 2 resets and returns (the field kept), else `picked_spot` and 0 | the armed pick (§38) at the release | the same; the field 0 (2's kept field not run) |
| 27 | `on_left_up` :254-700: the box from `select_x`, then 0 | `Drag` from `box_origin` | the same |
| 28 | `on_mouse_move@007cef20` :104-110: 0: `select_x` follows the cursor; `select_x2` always | no stroke measured; a press's origin its own pixel | the same |
| 29 | `on_mouse_move` :111-115: 4, the spline | out (F26) | out |
| 30 | `on_mouse_move` :117-134: bits 8 and `0x10` | out (editor) | out |
| 31 | `on_mouse_move` :142-167: not 0: the right threshold under bit 2, else the left's by `drag_stamp`; past it, `clicking` 0 | 1 the left's (F01, F04), 2 the right's (F02), 3 from the right anchored (156 rows, §87.3); **3 from the left froze the left stroke: parts** (C1) | the stroke bit 1 owns moves while bit 1 stands |
| 32 | `on_mouse_move` :169-181: bit 1 clear and (`0x400` clear or alt): `execute_at_cursor`; else the cursor −1 | `pointer_number` | the same (row 13 reads it only under 2 with `0x400` clear, where both are the target's) |
| 33 | `on_mouse_move` :338-341: not 0: returns before the mouseover | the hover follows the cursor | the same; not this row's (the mouseover's) |
| 34 | `Camera::check_scroll@008440f0` :86, :118, :126: under not 0 the left and right edges pass at once; the top and bottom ask nothing of it | ~~every edge held off under a left stroke (`allow_edge`)~~ asks nothing of it (item 5517, §115.10) | the same: F12's (D2, §92.3), named in its cell |
| 35 | `Camera::update_transforms@008430a0` :73: under `& 3`, outside a spot, `drag_x` projected back to the screen as the camera moves | the box's origin a pixel | the same; not run (the camera under a stroke) |
| 36 | `MouseOver::describe@007d09b0` :124, :148: 1: the drag's tip after 15 ticks; 2: the editor's | none | none; the mouseover's row |
| 37 | `Options::mouse_move@007238c0` :60, `Options::picked_spot@00721c40` :308, :316: a spot's drag, the editor, the ping | the armed pick | the same |

The four that part are C1 (rows 5, 9, 14, 21, 31), C2 (row 7), C6 (row 12) and C7 (row 24). No arm reads bit 1
and bit 2 apart except row 31's threshold and row 6's exact 2.

### 95.2 Run on the packet: C1 and C6

`drag_form.py --empty` gains four cases on run1164's packet (frame 4528, slot 1, the words poked to sentinels as
in §87.3), and every row is now pinned in the tool (`EMPTY_ROWS`): a row that parts from its pin is counted bad and
the exit is 1. Seen red once: with `foreign_right_left` pinned at 2, that row parted and the exit was 1. Eleven
rows, all returned, exit 0 (`~/ron-data/drag-form/empty-1164.tsv`):

| case | chain | `dragging` | `clicking` | `drag_x`, `drag_y` | `select_x`, `select_y` | package |
| --- | --- | --- | --- | --- | --- | --- |
| counted, left, right | left press (620, 470), right press (500, 400), group 1 | 3 | 1 | 4920, 31970 | 620, 470 | none |
| counted, left, right, release | then `on_right_up` | 0 | 0 | 4920, 31970 | 620, 470 | none |
| counted, right, left | right press, left press, `0x400` clear, the slot's own group | 2 | 1 | 4035, 31849 | 500, 400 | none |
| another slot's, right, left | the same, the group's `+0x4a` slot 0 | 3 | 1 | 4035, 31849 | 500, 400 | none |

So C1 is a run: under a held left a right press over a counted group leaves 3 with `select_x` at the left press,
and its release writes 0 and no package. C6 is a run: the one byte turns the cycle (2 kept) into `dragging` 3.

### 95.3 The build (item 5455)

- **One field.** `App::dragging` (`main.rs`) holds bits 1 and 2 in place of `Input::right_spoiled` and the window's
  `right_idle` and `left_swallowed`. The four handlers write it as the table's rows do:
  - A right press on the main view, or under the console's capture, ORs 2 over a non-empty selection. Over a held
    left it calls `Stroke::rearm_right`: undragged, measured from its own press under the right threshold.
  - A left press on exactly 2 asks `Input::cycles_form` in the window and feeds `FormPress` only when it cycles.
    Any other left press ORs 1, anchored to the right press when the field was 2.
  - A left release returns on 0 and 2 and writes 0 on every other path.
  - A right release issues `RightPress` or `RightDrag` only from 2, writes 0 on every path, and drops a held left
    stroke. A press that began on the minimap with bit 2 clear is `WorldMap`'s, as before.
  - The left stroke is measured while bit 1 stands.
- **`cycles_form`** asks `can_activate(1, −1)`: not another slot's selection (`Input::foreign`), and a member alive
  on the map or of the air, read as `picked_attack_ground` reads it.
- **The click's two pixels.** `Event::Click { x, y, px, py }` is `left_click`'s ray at the cursor and its 2-D point
  at `(select_x + cursor) >> 1`, `select_x` being `Stroke::box_origin`. `Input::walk_pick_at` and `press_select_at`
  take both. An unmoved plain click, whose two are one, is still `Event::Press`. A plain click that moved under the
  threshold now carries the midpoint too, which is F05's term 1 (the original's own, `left_click` :143).
- **Seen red** on the base, each of `driven::drag_form`'s four:
  - C1 `a_right_press_under_a_held_left_issues_nothing`: the right release minted a move (1 against 0).
  - C2 `a_second_left_press_after_one_that_did_not_cycle_is_the_left_s_own`: the first release fed `Press` at the
    left pixel, not the midpoint.
  - C6 `another_slot_s_selection_does_not_cycle_the_formation`: `FormPress`, and the release swallowed.
  - C7 `an_unmoved_click_under_dragging_3_picks_at_the_midpoint`: `Press { 320, 230 }` against the midpoint (260, 215).
  - C6's test also holds a member off the map, and the slot's own on the map as the control that cycles.
- **The layer's test** (`a_left_press_in_a_right_drag_cycles_the_formation_as_the_original`) feeds `FormPress` only
  where `cycles_form` answers, as the window does. The §82, §83 and 5448 driven tests now name the `Click` their
  sub-threshold moves feed.
- The drawn marquee runs from `box_origin`, as the box does.

### 95.4 The three questions (`docs/LOOP.md`, "The stop rule"), and what is not established

- **A reading** inside F09's cell:
  - The left release writes 0 on every path but 2's (`on_left_up` :166, :174, :250, :699). That makes C2 a reading
    of four writers; the release faults on the packet (§87.3).
  - `left_click`'s 2-D point is the midpoint (C7, :143). The same fault holds it.
  - `can_activate`'s arm for a group wholly off the map, and the box from `select_x` (:261-262) under 3.
- **Not run** (ours' windows inside the question that no comparison runs):
  - ~~A press over the minimap under the console's capture: ours gives it to the minimap.~~
  - ~~A press while a minimap right stroke holds `WorldMap`'s capture: ours gives it to the console.~~ Each run
    on the original's routing, §107.2 (item 5474): the console's and the minimap's, as reader C's C-3 read.
  - The menu's release clearing its button's bit.
  - `selecting_spot` 2's release, which keeps the field.
  - The camera moving under a stroke (row 35).
- **Cut out**: the edges under `dragging` (row 34, D2) go to F12, named in its cell; the mouseover (row 33, 36) and
  the ping (rows 1, 23, 29) are not this row's question.

## 96. The building score's gate on the screen, read on the packet; the click's terms pinned (item 5456, `docs/CLIENT_FIDELITY.md` F10, F05)

`Client fidelity:` does not move: F05 stays **Divergent**, F10 **Provisional**. No count moved:
`LEFT_CLICK_AGREED` holds at 4,940 of 5,043. `crates/sim` is not touched, and no run number was used.

### 96.1 The gate is a byte the render's sort writes, and on run1164 it parts nothing

The ledger's A-14 row C9 named `BuildTypeData::is_on_screen@00636600` as the gate. That function is not the
score's. Its one caller that draws is `BuildTypeOut::draw@00634060` :38, which draws a build *type* at a point
(the placement preview), not a building. The score's gate, read at the address:

- `WallOut::distance_to_bounding_volume@0063dab0` asks vslot `+0x70`, `SubObjectOut::is_on_screen@00662670`,
  which returns the byte `on_screen` (`SubObjectOut +0x1c`, the type record). When it is 0, the score is `1e5`,
  and both `left_click@007c3bc0` (:199-:200) and `find_target_daemon@007c5930` skip it (listing `63dad1`-`63daff`,
  reader C's first clause, agreed).
- **The byte's one writer is `ObjectsOut::sort_all@00657320`** (grep of the export for `+ 0x1c) = `). Each
  frame it clears the byte on every object it set the frame before. Then it walks the cells of
  `TerrainData::terrain_fog_x`/`terrain_fog_y` (the list `TerrainOut::render@008558b0` fills), each cell's object
  list (`World +0x134`), and sets the byte to 1 on what it inserts. In its sections pass it also tests a building's
  anchor cell `(x >> 8) / 3, (y >> 8) / 3` against bit 0 of `TerrainOut +0x47e8`.
- **That map** is per-cell, `worldc` wide. `TerrainOut::render` clears it each frame, then writes each cell its
  walk draws: 3 when `was_seen_wcoord(who)` or the reveal or observer arm admits it, else 2 (`| 4`). Only the
  3 cells enter `terrain_fog_x`. So bit 0 means *drawn this frame, and explored or revealed*.
  `BuildTypeData::is_on_screen` reads the same bit over a footprint, which is why reader C met it.

**The first act, run on the packet** (`~/ron-golden/run1164/map-7/frame-snapshot.bin`, frame 4528; a scratch
read of the packet's memory, no emulation needed, because the byte and the map are data the last render left):

| what | the packet |
|---|---|
| the map `TerrainOut +0x47e8` (60 × 60 cells) | 228 cells hold 3, 3,372 hold 0, none hold 2: a screen diamond, cells x 0..18, y 30..50, cut by the map's west edge; every drawn cell is explored or revealed (`semaphore & 0x42` is 2) |
| buildings | 58 live (`objscan.walk`): slot 0's 2000 and 2001, and slot 1's 2000 to 2055 |
| `on_screen` 1 | **0/2000** (cell 8, 39) and **0/2001** (cell 5, 36), both on a 3 cell |
| `on_screen` 0 | all 56 of slot 1's, every anchor cell at x ≥ 35, outside the diamond |

**Ours, beside it**: `the_buildings_ours_scores_on_screen_are_the_packet_s_on_screen_set` scores every one of
ours' 58 buildings (the packet's 58) at each pixel of the 1920 × 1080 screen (step 20) at run1164's camera. Ours scores 0/2000
and 0/2001 and no other, the set pinned as `RUN1164_ON_SCREEN`. It was seen red with 0/2001 dropped from the pin.
**So on this view the parting set is empty.** No building ours scores has its byte clear, so no pixel of
`LEFT_CLICK_MAPS` or `TRADE_SEARCH` can move on the term, and the term is not built (§96.4).

### 96.2 The right release's two leaves (reader C's C3), read

`Console::on_right_up@007cd3c0` :84-:87, on the `dragging` 2 release: it leaves when `semaphore[0] & 0x40`, and
when the console player's flags have `& 1` clear, or `0x100`, or any of `0xd0`. These are the flags the daemon's
observer arm reads (`find_target_daemon` :81-:83), so **the observer arm is unreachable through the trader's
search**: whenever it would admit, the release has already left. F10's cell is amended. Ours has neither leave.
Building them needs a seat's player flags and the semaphore's `0x40` bit in `Input`, which only the window
(`main.rs`, item 5455's) can set. Not built (5456a).

### 96.3 The click's terms, pinned (reader C's C4)

`LEFT_CLICK_TERMS` pins item 5446's per-map counts (§93.3), re-measured on this tree and unchanged:

| map | neither | reveal alone | owner alone | both |
|---|---|---|---|---|
| seat 0, `who` 0 | 1,661 | 1,478 | 1,674 | 1,503 |
| seat 1, `who` 0 | 1,593 | 1,604 | 1,601 | 1,612 |
| seat 1, `who` 1 | 1,665 | 1,670 | 1,665 | 1,673 |

The reveal costs **152** against the press as built (owner on: 4,940 → 4,788). The 167 that §93 and the cell
quoted is its cost against neither term (4,919 → 4,752). Both comments and F05's cell now say 152. The pin was
seen red with one count moved by one.

### 96.4 The three questions

1. **Readings**: the byte's writer and the map's values (above), each at the address. The sort's cell walk
   decides which buildings are set. The run reads its result and does not run it.
2. **Not run**: a view where a building's box reaches the screen while its anchor cell is outside the drawn
   diamond, or where its cell is drawn but unexplored. Such a view is the only kind on which the term can part.
   Ours has no drawn-cell set to ask: our terrain draw is not `TerrainOut::render`'s walk, whose row and column
   bounds (`local_a4`, `local_a8`, `local_14`) come from the camera and are not read. The reveal and observer
   arms of the map's 3, and `sort_all`'s per-unit `+0x48(who, 1)` gate, are not run either.
3. **Cut out**: nothing. The term stays inside F10's and F05's questions, named here and in both cells.

### 96.5 What is not established

- `TerrainOut::render`'s drawn-cell bounds as a function of the camera, and so the term on any other view (5456b).
- Whether a building is linked into one cell's list (its anchor) or every footprint cell. The sections pass tests
  the anchor; the main walk's lists are not read.
- `semaphore[0] & 0x40`'s meaning (one leave of §96.2).

## 97. The box run on the original's walk: the reveal, the stealth gate and the squad (item 5457, `docs/CLIENT_FIDELITY.md` F06)

`Client fidelity:` does not move: F06 stays **Divergent**, now on one named arm (§97.4). A new count,
`BOX_WALK_AGREED`, stands at 3,010 of 3,010. `crates/sim` is not touched, and no run number was used.

### 97.1 The oracle

`tools/recomp/box_walk.py` runs `Console::on_left_up@007cde90` under `step4.py` on run1164's packet
(`~/ron-golden/run1164/map-7/frame-snapshot.bin`, frame 4528) at its own camera. It pokes the seat (`right_drag.Seat`),
`dragging` 1, `clicking` 0, `suppress_click` 0 and the four corners (`+0x328`..`+0x334`). It stops at `0x7cea13`, where the
cull's path (`prefs & 0x200000`, set on the packet: `0xecd064` holds `0x1f2e5055`) and the no-cull path meet before
`SelectGroup::selection_sound`, with the function's own epilogue poked in (as at `7ce2ba`). It then dumps the seat's select
group: `num`, the owner byte `+0x4a`, and the members at `+0x8cc`. Two grids, from seat 0 and seat 1: 80 × 80 boxes at a
40 px step over the screen, and 240 × 160 boxes at a 100 px step. That is 3,010 boxes. Every run reached the stop, and 627
took something (`crates/client/src/box_walk_run1164.tsv`). The packet runs under the display reveal (`semaphore & 0x42` = 2).

### 97.2 The value diff, and the build

`a_box_s_take_against_the_original_s_walk` drags ours (`Event::Drag`) at every box on ours' walk of run1164's game at the
packet's frame, beside the original's group. Before the build, 2,650 of 3,010 agreed. The 360 partings were of three kinds:

| kind | the original | ours, before | the term |
|---|---|---|---|
| seat 1 over slot 0's units 1, 2, 6, 7 | `[0/2, 0/6]` at (960, 0)–(1040, 80) | `[]`; nearby boxes `[0/2001]` | the walk's `semaphore & 0x42` admits an unseen object; ours' drag never read `Input::reveal` |
| a squad | `[1/108, 1/109, 1/110]` at (1000, 400)–(1080, 480), seat 0 | `[1/110]` | `SelectGroup::add@00716c10`: a figure with `o_up` set adds its captain instead, and a captain's add follows `o_down` (`UnitData +0x8e`, `+0x90`), each member whose slot bit is set, wherever it stands |
| a stealthy unit under the reveal | `[]` at (1560, 520)–(1640, 600), seat 0 | `[1/40, 1/41, 1/42]` (with the reveal built) | `UnitOut::around_bounding_volume@00608a30`'s gate: another slot's unit with `unit_masks & 0x800` (or a cloaked type, `unit_masks2 & 0x8000`, or an idle stealth type), not blown (`& 0x1000`), not allied and not `is_detected` by the console's slot, answers false. The reveal does not lift it |

On the packet, 54 of slot 1's units carry `unit_masks & 0x800`. Seat 0 takes the 13 it detects and never the 41 it
does not. Ours answers this gate with `Sim::unit_stealth_hides`.

**Built** (`input.rs`): the drag passes `own` under `Input::reveal` to both kinds; `View::boxed_seen` takes the viewer, and
with the walk at hand asks `unit_stealth_hides`. Each taken unit adds its squad, captain first and then the `o_down` chain,
in the walk's order. **3,010 of 3,010**, in order, pinned as `BOX_WALK_AGREED`. Each term red alone: the squad off, 2,675; the
stealth gate off, 2,861; the reveal off in the test's input, 2,985.

### 97.3 The anchor where no volume is declared

§64.3 kept the anchor for a unit or building that declares no volume. On this view no slot 0 or slot 1 unit lacks a volume:
12 of 184 do, all slot 9's types 402 and 403, which the walk (`& 7`) never visits. No building lacks a key, and the
comparison holds at 3,010 with the fallback mutated off. The original's `GuyOut` and `WallOut` answer false for a piece with
no packet, so ours now does the same whenever any volume is loaded. The anchor stands only in a scene with none loaded at
all, which is a scene built by hand (ours: the script's box and the tests that empty the volumes).
`a_box_leaves_a_unit_with_no_volume_when_volumes_are_loaded` holds it. It went red with the old fallback.

### 97.4 The three questions (DECISIONS 201 §5)

1. **Readings inside the cell**: ~~the walk's `is_seen` arm (vslot `+0x48`) with the reveal off~~ (run since, §112.7);
   the modifiers' culls and shift's add; an ally's unit (`is_ally` in the stealth
   gate; the packet's two slots are at war); `Player::is_over` and the tournament; the volume-less arm (§97.3).
2. **Arms of ours inside the question that the comparison does not run**: a held shift, ctrl or alt; a previous group
   kept by shift (the walk's `+0x4a` condition); the buildings walk after a group that holds units.
3. **Cut out, and the row that took it**: nothing. **The empty box's item and good walks** stay inside F06 and hold it
   Divergent. After the walk, with no modifier and an empty group, `on_left_up` walks the items (`ItemOut::around_bounding_volume`,
   the goody box) and then the goods. The run stops before them, and ours has neither (5457a).

### 97.5 What is not established

- The item and good walks of an empty box, unrun and unported (5457a).
- Whether a squad member whose captain is dead is taken: the add climbs `o_up` with no liveness test, and ours climbs the
  same links. No box on the packet met one.
- The member order across two squads of one type when a later squad's captain sorts before an earlier one's members. The
  insertion is by the walk, and ours follows it; the packet agreed on every row it met.

## 98. The console keeps the keys over the end window (item 5458, `docs/CLIENT_FIDELITY.md` F38, F40–F42)

*Item 5458, 2026-12-20. Pass 1227's reader D (D1, D3) read that the console window is a key capture the end window
never releases. The routing was run on run1164's packet, ours was built to answer each row, and each was red on
the base first. F38 moves from Divergent to Provisional. Three parts of its question are cut to rows of their own.
No capture is taken, and `crates/sim` is not touched.*

### 98.1 What the end window releases, and where a key goes, ours beside each

`run` marks a row the packet ran (§98.2); `listing` one read at the instructions; the rest are read in the
decompile.

| # | the original | how known | ours, as found | ours, built |
|---|---|---|---|---|
| 1 | `EndGameWin::exec@0083bcc0` l.70–74 loops `release_modal` (`+0x3c4`) and `hide` (`+0x1c`) over `Window::modal` until it is empty | read | shuts the menu, ctrl Q's question, the rename box, the chat line and the diplomacy screen | the same, except the console's line |
| 2 | `exec` hides `objectives_menu`, clears the help box, closes `AchieveWin` if shown, and ends `set_modal(2)` (`+0x3c0`) | read | the gate counts it modal | the same |
| 3 | `Game::process_end_game@00591ce0` l.74–88 hides the main menu and the load, options and tip windows and the popup | read | the menu shut | the same |
| 4 | No function on that path writes `Window::key_capture`. Its writers in the export are `ConsoleWin::show`, `on_key_down` and `hide`, `Game::close_console` and `close`, `TerrainWin::exec`, the options and workshop panes, `get_key_window` (a disabled capture) and `Window::release_key_capture`, which `Window::hide` calls for the hidden window alone | read (grep) | the console's line shut | **kept** (`end_opened`) |
| 5 | `ConsoleWin::init@007e6550` passes no parent to `GraphicWin::init`, so no hide above reaches it, and `Window::is_enabled@0042a390` reads only its own flags | read | — | — |
| 6 | `Window::get_key_window@00a4f5b0` names a shown, enabled `key_capture` ahead of `modal`, `focus` and `BasePop::current_popup`; `focus` wins only as a descendant of the capture | **run** | the end window first | **the console's line first** (`key`) |
| 7 | `SysMessageHandler::OnKey@00549450` calls the key window's `on_key` (`+0x3ec`); `SysMessageHandler::OnChar@00549510` asks `get_key_window` again and calls its `on_char` (`+0x3f0`) | read; the second ask **run** | — | — |
| 8 | Escape: `ConsoleWin::on_key_down` declines `0x1b` and the console has no parent; `on_char` reaches `ConsoleWin::on_key_click@007d5fb0`, case `0x1b`, which calls its own `hide`: the capture is released, and the end window hears nothing | **run** | Examine Map | **the line shut; the end window open**; a second Escape examines the map |
| 9 | Enter: case `0xd` runs `parse_cmd` and opens a new line; the console stays | **run** to the arm; the arm read | Quit | the line's word; ours' line shuts (F42) |
| 10 | A letter: appended | **run** to the arm | the end window's | typed in the line |
| 11 | `~` (`0xc0`, and `0x100c0` shifted): `on_key_down` hides the console; the character then falls to the end window, which answers it and does nothing | **run** | the end window's | **the line shut** (`key`); ctrl or alt `~` is not the console's |
| 12 | A key with no character (F1, F10, Right): `key_down_event` asks `key_click_event` first; `on_key_click` declines it and forwards it to `MiscAccess::console`'s `on_key_down` (listing `7d6281`–`7d628a`, ESI the virtual key), which answers 1 on every path (its one `ret` follows `movl $0x1, %eax` at `7cc758`). F1 never reaches `on_key_down`'s `0x70` arm | **run**; listing | the end window's | dropped by the line (F42) |
| 13 | A press: `set_modal` releases `mouse_capture`; the capture holds keys alone, so a press goes to the end window | read | the end window's | the same (not run) |
| 14 | The scroll gate: the modal count 1 and the capture the console: no key pans, every edge scrolls | packet, §77.2 | modal and captured | the same |
| 15 | The console shut, `get_key_window` names `modal`: `EndGameWin::on_key_click` sends Enter to Quit and Escape to Examine Map | **run** to the handler; its arms §81.1 | the same | the same |

### 98.2 The run: `tools/recomp/key_window.py` on run1164's packet

`uv run --locked --project tools/emu python tools/recomp/key_window.py <install>
~/ron-golden/run1164/map-7/frame-snapshot.bin ~/ron-data/key-window/run1164.tsv` exited 0, 28 rows: four states
(no window, the console, the end window, both: `key_capture` and `Window::modal` poked, each window's shown bit
set or cleared) over Escape, Enter, A, `~`, F1, F10 and Right. It runs `get_key_window`, then `Window::on_key` on
the window named, then the second ask and `Window::on_char`, which is the dispatch's own order. These are answered
and recorded, never run: `EndGameWin::on_key_click`, the game console's two handlers, `Window::hide`,
`ConsoleWin::parse_cmd`, and `ConsoleWin::on_key_click` for Enter and A (their arms reach an allocator).
`MapVirtualKeyW` answers each key's character. The console window's bytes are restored before every row. The pin,
one code a row (the window each ask named, then the capture after):

    gg0 gg0 gg0 gg0 g00 g00 g00 cc0 ccc ccc cg0 c0c c0c c0c ee0 ee0 ee0 ee0 e00 e00 e00 cc0 ccc ccc ce0 c0c c0c c0c

It is `ORIGINAL_KEY_WINDOW` in `driven::endwin`. The value diff against ours as found, under both windows (the
original's first, ours' second):
- Escape: the console's `hide`, the capture `0`, against the end window's Examine Map with the line open.
- Enter: the console's case `0xd`, against the end window's Quit.
- `~`: the console's `hide`, then `EndGameWin::on_key_click(0x60, 0xc0)`, against the end window's, with the
  line open.
- Under the console alone, `~`: the console hid, the capture `0`, against ours' line open with a `~` typed.

The first faults were the run's own: `fs:0` (page 0, which `hooks.py` maps) and Enter's allocation, each named
by the fault's address.

### 98.3 What is built, and its red

- `main.rs`:
  - `end_opened` keeps an open console line. A chat line and the rename box are still released.
  - `key` asks the console's line ahead of the end window.
  - `~` and shift `~` on the console's line shut it.
- `driven::endwin::the_console_s_line_keeps_the_keys_over_the_end_window` stands each of the 28 rows in ours. The
  end window must act where the original's row reaches `EndGameWin::on_key_click` with Escape or Enter, and ours'
  console line must be open after where the original's capture is the console. Two kinds of row are excepted:
  Enter on the console (F42), and the seven rows the game's own stubbed handler takes. **Red on the base**: 5 of
  28, the four above and Enter under both windows (the end window acted).
- `driven::endwin::the_game_s_end_leaves_the_console_s_line_open` runs `~`, then the resign, then A, then Escape
  twice, then Enter. **Red on the base**: `the end window shut the console's line`. It replaces
  `the_end_window_shuts_the_console_s_line_whole` (§85.3), which pinned ours'.

### 98.4 The three questions (`docs/LOOP.md`, "The stop rule")

1. **What in F38's cell is a reading?**
   - That `exec` raises the modal count (its last call).
   - When it opens.
   - The release loop and the hides (no packet holds the end window or a modal window open).
   - The buttons' acts (§81.1).
   - The list of the capture's writers (a grep of the export).

   F38 is **Provisional**, not Verified.
2. **Which window, arm or form of ours inside the question does no comparison run?**
   - A press under the console and the end window together (row 13).
   - The routing keys under ctrl, alt or shift.
   - The rename box open at the game's end.
   - What the end window does with a character it is handed but has no arm for (row 11; its `on_key_click` is
     answered, not run).
3. **What was cut out, and which row took it?**
   - Game Stats and View Playback: F40, Missing.
   - The chat line's release, which the original may send (§85.4): F41, Divergent.
   - The console window's own keys: F42, Divergent. These are rows 9 and 12, the history on Up, Down and F2, and
     ctrl C, V and X.

### 98.5 What is not established

- Whether `ConsoleWin::parse_cmd` hides the console for any word, which would decide row 9 for that word.
- What the game console's `on_key_down` does with F10 under the end window: its keymap's `exec_keymap` is not
  traced past the forward.
- Whether the original's game console reopens the console on the `~` character that follows its `hide` without
  the end window (row 11): its `on_key_click` was answered in the run. Ours drops that character.
- The `~` key's opener in the original: §92.4.

## 99. The empty box's item, good and herd walks: the oracle on run1164 (item 5462, `docs/CLIENT_FIDELITY.md` F06)

No score moves: the first act landed alone (DECISIONS 134 §9), and F06 stays **Divergent** on this arm. The oracle is
built and run, and its table is on disk for the build (§99.4).

### 99.1 What the original does after the walk

`Console::on_left_up@007cde90`, past `SelectGroup::selection_sound`, when ctrl, shift and alt are all up and the group
is empty (vslot `+4`), runs three walks. Each walk stops at its first hit: `SelectGroup::clear(-1)`, the field, and a sound.

1. **The items** (`items`, `PtrArray<Item>` at `0xc0a100`): live (`+8 & 1`), on screen (`+0x1c`), admitted (the display
   reveal `semaphore & 0x42`, or `Player::is_over` and not a tournament, or `ItemData::is_seen(who, 0)`, vslot `+0x48`),
   `type_avail(who, type, 1)`, **the cell's `WData.flags & 0x8000` still set** (the `short < 0` at `worldc +0x134`, the goody
   bit), and `ItemOut::around_bounding_volume@00677260`: the piece `first_item_piece − 0x21f + type` at the item's point,
   its z `TerrainOut::find_data_z` there. The hit writes `item_ox` (`SelectGroup +0x9dc`, the store at `7cebe2`) and plays
   `S_GOODY_BOX_SELECT`.
2. **The goods** (`goods` at `0xc0a0e0`, the count `0xc0acc4`): live, on screen, admitted as the items are (with
   `GoodData::is_seen@0066e4c0`) **or the editor's `semaphore[1] & 8`**, `type_avail` or the editor, and
   `GoodOut::around_bounding_volume@0066dba0`: false for a herd type (`GoodTypeData::is_herd_type`); otherwise the piece
   `first_good_piece + type` at the good's own `(x, y, z)` (`+0x10`, `+0x14`, `+0xc`), angle 270. The hit writes `good_ox`
   (`+0x9e0`, the store at `7cee29`) and plays `S_RARE_RESOURCE_SELECT`.
3. **The herds' animals** (slot 8's units, `units +0xf0`, the count `0xc0acec`): on the map, on screen, admitted, and
   `UnitOut::around_bounding_volume`, with a herd (`+0x86` ≠ −1) whose good (`HerdData +0x14`) is not −1 and is
   `type_avail` (or the editor). The hit writes **the herd's good** into `good_ox`.

The box arm's own `SelectGroup::clear` writes `hilited`, `good_ox` and `item_ox` −1 first, so a box that takes nothing
leaves both −1. A good's and an item's volumes are `effects_graphics.xml`'s: `GraphicPieces::init_good_data@008efa60`
finds the `<GOOD>` whose `name` is the type's name, and `init_bounding_volumes` multiplies each attribute by 3. ~~Every
`<GOOD>` of the install declares one sphere at the origin, `rad="120"`.~~ 44 of the 50 do; six do not
(§101.2). The goody box's `<ITEM>` declares one box,
`x="15" y="9" z="0"`.

### 99.2 The oracle: `box_walk.py --walks --donor`

`--walks` runs the box arm on to `0x7cee34`, where the three walks' ends and `SoundGlobal::play@0097f770` meet before
`Options::reset`. `selection_sound@007162c0` is answered `ret` and `SoundGlobal::play` `ret 4`, the same epilogue is poked
in, and `item_ox` and `good_ox` are dumped with the group.

**The stop it met, and the way round.** A good's piece is loaded the first time something asks for it
(`get_rdata@00907740` → `verify_load`, which reads the XML from disk). run1164's packet never drew its Oil (type 5;
`data_pieces[first_good_piece + 5]` is null, the billboard draws by another path, `docs/RENDERER.md` §3.24). So every
empty box's run stopped in `XMLNode::get_element@00a28090` (an unmapped read at `7887af14`), since the walk asks every
seen, available good on the screen. `--donor <packet>` grafts each good piece the packet lacks from another packet of the
same install. The graft is an `RData` shell whose `packets[0x14]` is a copy of the donor's `BoundingVolumePacket` and its
volumes. It sits at `0x7d000100`, the foot of `step4.py`'s stack, which no run reaches. `GoodOut::around_bounding_volume`
reads nothing else of the piece. Donor run1165 (frame 3719) gives Oil one `BoundingSphere` (`vftable 0xb67788`) at
`(0, 0, 0)`, radius 360.0. That is the XML's `rad="120"` × 3, and the same shape as run1164's own loaded Gems
(`0x32842034`: one sphere, origin, 360.0).

### 99.3 The run, and the value diff

Both seats ran the 5457 grids (`--boxes '0,0,1880,1040,40,80,80;0,0,1800,1000,100,240,160'`), 1,505 boxes each. Both exited
0 with `0 run(s) that did not reach the stop 0x7cee34`. **Every group agreed with `box_walk_run1164.tsv`**, all 3,010. On the
packet's screen are two goods, good 1 (Oil, `(1152, 29568, 511)`) and good 11 (Gems, `(3456, 31872, 525)`). There is no
live item (15 live of 22, none with `+0x1c`) and no slot 8 unit (8, none on screen). So only the goods walk is run:

| seat | boxes | the original | ours |
|---|---|---|---|
| 0 | 6, e.g. (320, 0)–(400, 80) | `good_ox` 1 (Oil) | nothing: no good selection |
| 0 | 15, e.g. (320, 280)–(400, 360) | `good_ox` 11 (Gems) | nothing |
| 1 | the same 6 and 15 | 1 and 11 | nothing |

No box that took a good also took a unit or a building, as the walk's empty-group gate requires. The 42 rows are
`crates/client/src/box_walk_goods_run1164.tsv`. Ours has no `item_ox` or `good_ox` (`Input` keeps `selection` alone), so
ours parts on all 42 and agrees on the other 2,968 only by taking nothing.

### 99.4 What the build owes (item 5462's next word)

Each piece below was built red first in `input.rs` against the table:

- `Input`'s `item` and `good` (`item_ox`, `good_ox`), cleared by every box and click that clears the group.
- The drag's three walks after an empty units-then-buildings walk, with no modifier held. The goods walk reads
  `sim::Sim::world`'s goods in the original's order (`World::goods`, which is the original's index). `Sim::type_avail(who,
  t)` serves a good's `TypeIndex` (the tree is in `TypeIndex` order for goods, `ids.rs`). The volume is the `<GOOD>`'s
  sphere through `packet_around`, at the good's own z.
- A loader for the `<GOOD>` and `<ITEM>` volumes in `rondata::artdata`, keyed by the goods' names.

### 99.5 What is not established

- **The item walk and the herd walk are unrun.** No packet ours can walk holds a goody box or a herd animal on its screen.
  run2538's (frame 2, a goody box and three goods, every piece loaded) is the nearest, but ours' walk of row 19's game and
  that packet's camera are not built (5462a).
- **`type_avail` of the goody box** (`0x21f`, which ours' tree has no entry for, `ids.rs`) is not read.
- ~~**`GoodData::is_seen` and `ItemData::is_seen` with the reveal off**~~ (5462b, as 5457b): run with it poked off, §112.7.
- **Whether every good's `RData` agrees with its `<GOOD>`.** Two were read (Oil from the donor, Gems in place), both
  one sphere of radius 360 at the origin. The other types rest on the XML.
- **Whether the graft is the load.** The live game would load Oil's piece on this box. The graft is the same install's
  loaded piece from another game, and the loader takes no game state.

## 100. The client as an app: `Attrition.app`, started with no terminal (item 5463)

*DECISIONS 204 §1, Ramon's word. Nothing in this section is the original's: it is how our client is opened, and
every line of it is ours. Its row is `docs/PLAY.md` P29.*

### 100.1 What is built

- **`tools/build_app.py`** runs `cargo build --release -p client` and assembles `target/Attrition.app`:
  `Contents/MacOS/client` (the release binary), `Contents/MacOS/Attrition` (a launcher), `Info.plist`
  (`local.attrition.client`, the crate's version) and `Resources/Attrition.icns`. The icon is drawn by the script
  itself, a ring on dark ground with three figures inside it and one outside it, so nothing from an install is in
  the bundle. `Resources/commit.txt` is the commit it was built from, `-dirty` after it when the tree was not clean
  (§114.5 reads it); a `--binary` bundle has none, because nothing says what that binary was built from.
  `--binary PATH` bundles a client that has already been built and does not run cargo; this is how the
  P29 test calls it. The bundle is not signed or notarized, and it has no updater. To put it on another Mac,
  `rsync` the app and the install.
- **The launcher** runs the client with the arguments the system gives it. Its output goes to
  `~/Library/Application Support/Attrition/Logs/client.log`, which is rotated to one old copy at 1 MiB.
- **No argument is the app's start** (`client::app`, `is_app_start`). An older Finder's `-psn_…` also counts as no
  argument. Any flag starts the command line's client, as before. A run with no flags used to open the pair's
  game, which needs the captures; that game is now reached only with flags.

### 100.2 The install, found (`app::find_install`)

The sources are tried in this order:
1. **Remembered**: the path in `<support>/install.txt`, taken only if it is still an install.
2. **Steam**: under the Mac Steam client's own `steamapps/common`, then under each library that its
   `steamapps/libraryfolders.vdf` names.
3. **Wine**: `~/.wine`, every `~/wine*` folder, then every CrossOver bottle. In each prefix the search covers
   `drive_c/Program Files (x86)` and `drive_c/Program Files` (each with its `Steam/steamapps/common` and its
   `Microsoft Games`) and `drive_c/GOG Games`.

In every place the search tries the child folders, in name order, so the game's folder name is never guessed. **An
install is a folder that holds `riseofnations.exe` and `Data/rules.xml`.** Whichever folder is used is remembered.
Each source has a unit test: `the_remembered_install_is_found_first`, `an_install_in_a_steam_library_is_found`,
`an_install_in_a_wine_prefix_is_found` and `a_home_with_no_install_finds_none`.

With none, **the no-install page** opens. It is the system's dialog (`osascript`). Our own pages are drawn in the
install's face, and without an install there is no face to draw them in. The dialog says:
- that Attrition plays with the files of Rise of Nations: Extended Edition, sold on Steam;
- that it needs the folder holding `riseofnations.exe` and `Data`;
- that it looked in the Steam libraries and the Wine prefixes and found none.

It then asks for the folder, and asks again with the reason when the chosen folder is not an install. Quit ends
the start. This page is not run by any test, because it needs a person.

### 100.3 Where things go

The support directory is `~/Library/Application Support/Attrition`. It holds:
- `install.txt`;
- `saves/`, which is where `recording::saves_dir` already put them (the volume is case-insensitive);
- `ScreenShots/`;
- `Logs/client.log`;
- `Logs/session.json`, the session's trace (`--trace`).

The app's start is `--lobby` with these paths, so the window opens on the lobby page. A start that cannot go on
says why in the system's alert, and the log keeps the reason too.

### 100.4 The test (P29)

`a_game_starts_from_the_built_bundle_with_no_argument` (`crates/client/tests/app.rs`):
1. Builds the bundle with the script from this build's client, in a scratch directory.
2. Starts its launcher with no argument, under a scratch `HOME` whose support directory remembers the test install.
3. Sets `ATTRITION_DRIVE` (`app::DRIVE_ENV`) to a drive (§78) of `key Up`, `key Enter`, `tick 2000`.

It asserts that the launcher exits 0, that the log's last `drive:` line is a game past frame 1 and not the page,
and that the trace is under the support directory. A machine with no install, or with no GPU device for the drive's
frames, prints `skipping:` and the reason.

`ATTRITION_DRIVE` is the test's stand-in for a person's hand. A person's start never sets it. While it is set the
start never asks for a folder and never raises an alert.

### 100.5 What is not established

- **No person has opened the bundle from the Finder.** The test starts the launcher as a process. It has not run
  Launch Services' start, the Dock icon, or the window being brought to the front.
- The no-install dialog has not been seen by a person, and no test reaches it.
- Steam's folder for Rise of Nations: Extended Edition is not named anywhere. The search tries every child folder.
  Whether the Mac Steam client can install the Windows depot at all is not read, and the page does not claim it can.
- The Air has not been tried.

## 101. The empty box's good walk, 42 of 42 (item 5465, `docs/CLIENT_FIDELITY.md` F06)

`Client fidelity:` does not move: F06 stays **Divergent**, now on the item and herd walks alone (§101.3). A new count,
`BOX_GOODS_AGREED`, stands at 42 of 42 rows and 3,010 of 3,010 boxes. `crates/sim` gains one public door
(`Sim::good_z`); no rule of the simulation changes, and no run number was used.

### 101.1 The test, red first

`an_empty_box_s_good_against_the_original_s_walk` drags ours (`Event::Drag`, no modifier, under the packet's display
reveal) at every box of `BOX_WALK_GRIDS` from seats 0 and 1, on ours' walk of run1164's game at the packet's frame and
camera, and reads `Input::good` beside the `good_ox` of `box_walk_goods_run1164.tsv` (§99.3; −1 for a box the table does
not list). It asserts that no row sets `item_ox`, as §99.3 found. Before the build ours had no good selection: **0 of 42
rows, 2,968 of 3,010 boxes**.

### 101.2 The build

- **`rondata::artdata::good_volumes`**: each good type's `<BOUNDINGVOLUMES>`, keyed by its `TypeIndex` (its record in
  `resourcerules.xml`). `GraphicPieces::init_good_data@008efa60` matches the `<GOOD>` of `<GOODS>` whose `name` equals the
  type's name (`String::operator==` against `types +0x60`), and `init_bounding_volumes` reads it as a unit's is read (×3).
  **§99.1's "every `<GOOD>` declares one sphere at the origin, radius 120" is not the install's whole**: of the 50
  types, five declare a sphere off the origin (Papyrus `(30, 0, 50)` r 170, Salt `(25, 10, 0)` r 130, Rubber
  `(10, 0, 30)` r 130, Cotton `(15, 10, 0)` r 135, Uranium `(30, 0, 15)` r 160), and Knowledge declares none (no entry;
  its good is never taken). The two goods on the packet's screen, Oil and Gems, are spheres at the origin, so the
  offsets ride on `packet_around`'s reading (§64.1) and on no count here.
- **`Input::good`** (`good_ox`, `+0x9e0`) and **`Input::good_volumes`**. The drag's own clear, a click
  (`press_select_at`) and Esc's clear write `None`, as `SelectGroup::clear` writes −1.
- **`View::boxed_good`**, run by the drag after the units and buildings when the group is empty and shift, ctrl and alt
  are up: the first good in `World::goods`' order (the original's `goods` array, its index the `good_ox`) that is live,
  admitted (the reveal, or `Sim::good_is_seen`, the sweep-backed `GoodData::is_seen@0066e4c0`), `type_avail != 0`
  (`LeaderData::type_avail(type, 1)`, the walk's own test, not `== 4`), not a herd good (`GoodTypeData::is_herd_type`,
  `sim::mapgen::herd_of_good`), and whose volumes, at the good's `(x, y)` and `Sim::good_z` (the `z`
  `Terrain::refresh_good_z@00850b60` writes, the one the checksums' goods line diffs), are `packet_around` the box. The
  angle (270) does not enter: `packet_around` reads each volume's centre unturned (§64.1).

**42 of 42 rows, 3,010 of 3,010 boxes**, pinned as `BOX_GOODS_AGREED`. With the walk's call switched off, 0 of 42 and 2,968 of 3,010 (the red). The
z at 0 rather than `good_z`: 24 of 42, 2,944. **The reveal off in the test's input still gives 42 of 42**: ours'
`Sim::good_is_seen` admits Oil and Gems from both seats on this frame, so the packet cannot tell the reveal arm from
`is_seen`, and neither arm is held by this count (§101.3).

### 101.3 The three questions (DECISIONS 201 §5)

1. **Readings inside the cell**: the `is_seen` arm with the reveal off (ours is `Sim::good_is_seen`, its arms
   sweep-backed, but no box of this packet runs it with the reveal off: 5462b); `Player::is_over` and the tournament; the
   herd-type gate (no herd good, Fish or Whale, is on the packet's screen); a good whose `type_avail` is 0.
2. **Arms of ours inside the question that the comparison does not run**: a held shift, ctrl or alt (the walk is skipped
   and `good` stays `None`); a good under a box that also takes a unit (the walk's empty-group gate, met on no box of the
   packet as §99.3 found); a type with no `<GOOD>` volume.
3. **Cut out, and the row that took it**: **the item walk** (the goody box, `item_ox`) and **the herd walk** (slot 8's
   animals, the herd's good into `good_ox`) are not built. No packet ours can walk holds either on its screen (5462a), so
   either would be a reading with no count. They hold F06 Divergent. The live window does not yet load
   `Input::good_volumes` (5465a), so ours' game selects no good until it does; the test sets it from the install.

**Ours, not the original's:** the good walk asks no on-screen byte (`+0x1c`), as the unit walk asks none (§96.1). A good
just off the screen's edge whose centre lies within `BOX_MARGIN` of a box at that edge would be taken by ours and not by
the original. No box of the grids met one. The editor's `semaphore[1] & 8` is not ours.

### 101.4 What is not established

- The item walk and the herd walk, unrun and unported (5462a).
- `GoodData::is_seen` with the reveal off on a box (5462b): the sweep holds its arms, and no packet runs the walk without
  the reveal.
- The on-screen byte against ours' margin at the screen's edge (§101.3).
- Whether `String::operator==` in `init_good_data` is case-sensitive. Each of the 50 `resourcerules.xml` names has a
  `<GOOD>` of exactly that spelling, so either reading gives the same table on this install.
- The five off-origin spheres (§101.2) on a box: no good of those types is on a packet's screen.

## 102. The console window's own keys, run on a packet (item 5467, `docs/CLIENT_FIDELITY.md` F42)

*Item 5467, 2026-12-21, the first act. Every arm of `ConsoleWin::on_key_click@007d5fb0` was run on run1164's
packet and ours stood beside each row; 29 of 38 rows part, pinned as found. No arm is built yet, F42 stays
Divergent, no capture is taken, and `crates/sim` is not touched.*

### 102.1 The arms, ours beside each

A key reaches the console as §98.1 row 12 says: `SysMessageHandler::OnKey` ORs shift `0x10000`, ctrl `0x20000`
and alt `0x40000` into the virtual key, and `Window::key_down_event@00a50920` sends a key whose
`MapVirtualKeyW` is 0 to `key_click_event(0, key)` at once; a key with a character comes on `WM_CHAR` as
`on_key_click(ch, key)`, the key being `Window::latest_virtual`. "Forwards" is the game console's
`on_key_down(key)` (`MiscAccess::console`, slot `+0x11c`). Every row was **run** (§102.2).

| # | the key (`key` with its bits) | the original | rows | ours, as found |
|---|---|---|---|---|
| 1 | a character `ch >= 0x20`, alt clear, not Space on an empty line | appended; the line has no limit | `type`, `shift_letter`, `space` | appended under ours' chat limit |
| 2 | Backspace `0x08` | the last character off; on an empty line nothing | `back`, `back_empty` | the same |
| 3 | Enter `0x0d`, the line not empty | the line stored into the history's head node, a new empty head added, `parse_cmd`, then a new empty entry line: **the console stays open** | `enter*`, `up_enter` | the word run and the line shut |
| 4 | Enter on an empty line | nothing at all; no history, no `parse_cmd` | `enter_empty` | the line shut |
| 5 | Escape `0x1b` | its own `hide`; the capture `0`; the line kept, and `ConsoleWin::show@007d6350` opens a new empty one under it | `escape` | the line shut, then opened empty |
| 6 | Up `0x26` | `next` along the history (head first, newest next, wrapping to the head); the line becomes that node's | `up*` | dropped |
| 7 | Down `0x28` | `prev` along it, wrapping from the head to the oldest | `down`, `up_down` | dropped |
| 8 | F2 `0x71` | the line becomes `previous`, the last line `parse_cmd` matched (below) | `f2*` | dropped |
| 9 | ctrl C `0x20043` | `Clipboard::copy@00a426b0` of the line, `CF_UNICODETEXT` | `copy` | a `c` typed |
| 10 | ctrl X `0x20058` | copied, then the line emptied | `cut` | an `x` typed |
| 11 | ctrl V `0x20056` | `Clipboard::paste@00a42590` appended; nothing on an empty clipboard | `paste*` | a `v` typed |
| 12 | Space on an empty line | forwarded (`0x20`) | `space_empty`, `enter_spaced` | a space typed |
| 13 | a character `< 0x20` under `key` past `0x71` (shift Enter, shift Back, ctrl and a letter) | forwarded | `shift_enter`, `shift_back`, `ctrl_other` | Enter's, Backspace's, the letter typed |
| 14 | alt and a character | forwarded | `alt_letter` | the letter typed |
| 15 | a key with no character: F1, F10, the arrows under a modifier, Left, Right, Home, End, Delete, Tab, ctrl F2 | forwarded | `forwarded`, `shift_up`, `ctrl_f2` | dropped |
| 16 | `~` | `on_key_down` hides (§98.1 row 11) | — | the same (item 5458) |

What the run showed that the decompile did not settle: the arms of rows 6 to 8 test `key` whole, so shift Up and
ctrl F2 are row 15's; the history is a circular list whose `ConsLinkList::add@007e6040` drops the oldest past 20
nodes (`ConsLinkList::ConsLinkList@007e60d0`'s `max_lines`), its empty head and the 19 newest (`history_cap`);
the same line entered twice is two nodes (`up_enter`); and an unknown word adds reply lines to the text list
(`enter_unknown`: 4 lines, against 2).

**`previous`** (`0xe801bc`) is written by `ConsoleWin::parse_cmd@007d6470` alone, at :69 for a line whose
first character is `?` and at :109 when the first token equals one of `commands` (`ConsoleWin +0x53c`): 102
words on the packet, matched without case (`enter_upper`), the whole line kept (`enter_arg`: `ai on`). An
unknown word leaves it (`f2_unknown`). The two parsers `parse_cmd` asks first (`command_objects`, `+0x520`)
claimed none of the rows' lines; what lines they claim is not established. Ours runs one word, `ai` (§28).

### 102.2 The run: `tools/recomp/console_keys.py` on run1164's packet

`uv run --locked --project tools/emu python tools/recomp/console_keys.py <install>
~/ron-golden/run1164/map-7/frame-snapshot.bin ~/ron-data/console-keys/run1164.tsv` exited 0, 38 rows, each a
sequence of keys typed into the console alone, delivered in `OnKey`'s and `OnChar`'s order. Unlike
`key_window.py` nothing of the console window is answered: the string pool's `malloc` is step4's bump
allocator, the clipboard's Win32 calls are one cell in the harness, and `parse_cmd` runs. Answered and
recorded: the game console's two handlers, `run_cmd` (the command itself) and `Window::hide`; unrecorded,
`TerrainOut::get_mouse_coords`, `parse_cmd`'s first call. An undo log of every write puts the packet back
between rows. The packet's own `previous` is a constant string on a page the packet did not take (6
characters). The first faults were the run's own: `run_cmd`'s stub popping five arguments where `retl $0x10`
pops four, and a `?` sent as virtual key `0x3f`, which no keyboard sends.

The pin is `ORIGINAL_CONSOLE_KEYS` in `driven::console`, each row's entry line after (or none, the capture
released). `the_console_window_s_keys_row_by_row` types each row into ours' `~` line and compares the line
and whether it is open. **Red**: 29 of 38 rows part, the 29 above, pinned as `PARTING_AS_FOUND`. Emptying
the pin fails it on 29 of 38. What ours cannot show is the TSV's: the history's nodes, `previous`, the
clipboard, and what each forward does in the game.

### 102.3 What the next item builds

*Built by item 5470, §104.*

Each arm in place, its rows off the pin: Enter keeps the line open (rows 3, 4), the history and its cap (6,
7), F2 and `previous` (8), the forwards to ours' game keys (12 to 15), the clipboard (9 to 11). Ours'
clipboard is an interface choice (the system's, or the client's own) and is listed under "Ours, not the
original's" when built. Row 1's limit is ours' and goes with it.

### 102.4 What is not established

- ~~What lines the two `command_objects` parsers claim, which decides `previous` for those lines.~~ Three words,
  none the table's (§104.5).
- ~~The 101 words ours does not run: F2 after one recalls it in the original.~~ Ours still runs none of them, and
  F2 recalls each (§104.5).
- Whether the game's window procedure delivers alt and a letter as `WM_CHAR` (row 14 sends it so).
- The reply lines ours does not draw: the console's scrollback (`text`) is the window's drawing, not its keys.

## 103. The empty box's item and herd walks on run2538: the first act (item 5468, `docs/CLIENT_FIDELITY.md` F06)

No score moves: the first act landed alone (DECISIONS 134 §9), and F06 stays **Divergent**, now on the item walk
alone as measured. A new count, `BOX_WALK_RUN2538_AGREED`, pins the oracle and ours side by side. No run number was
used, and `crates/sim` is not touched.

### 103.1 The two takes

- **Ours** (`input::tests::run2538_walk`): row 19's file (`item5350-row019-24000.rcx`, the run's `input.rcx`) opened
  as the client opens a saved game. Its header goes through `recording::choices_of` to `FreeRunner::from_choices`, its
  packages are pumped, and the walk runs to frame 2. The held-out harness walks the same file from the same header,
  whole to its pin. The camera (`run2538_camera`) is `MiscAccess::camera` read off the packet. Every field is the
  pinned camera's, `far_plane` `0x470da61b` included, except `loc_x`/`loc_y`, `0x473a6000`/`0x469cc000`
  (47712, 20064), and the two adjustments, which are +0.0 where the pinned camera holds −0.0. The same reader gives
  run1164's pinned `run1164_camera` bit for bit.
- **The original**: `box_walk.py --walks --who 0|1` on run2538's packet (frame 2), the 5457 grids, 1,505 boxes a
  seat, with no donor: every piece the walks ask for is loaded. The table is `crates/client/src/box_walk_run2538.tsv`.

### 103.2 The value diff

`a_box_s_three_walks_against_the_original_s_on_run2538`, under the packet's display reveal, with no modifier held:

| | boxes | the original | ours |
|---|---|---|---|
| the group | 2,754 of 2,754 run | slot 0's units and buildings from seat 0 | the same, in order |
| the goods walk | 16 (8 a seat) | `good_ox` 32 (6 a seat), 26 (2 a seat) | the same |
| **the item walk** | **78 (39 a seat)** | `item_ox` 6 (9), 7 (15), 50 (15) | −1: no item walk |
| the herd walk | every empty box the item and goods walks miss | no hit | no walk; no hit |
| unrun | 256 (52 both seats, 204 seat 1 alone) | stopped: an unmapped fetch at `7beae394` | not compared |

`BOX_WALK_RUN2538_AGREED` `(2754, 2676, 2754, 2676, 2754, 256)`: the group, the item, the good, all three, the boxes
run, and the boxes unrun. **The red is the item walk's 78 boxes.**

### 103.3 Which arms a box reaches

- **The item walk** is reached by every empty box with no modifier, and it takes on 78. That is the first packet to
  run it. Its terms (`Item` live, on screen, admitted, `type_avail(who, 0x21f, 1)`, the cell's `WData.flags & 0x8000`,
  `ItemOut::around_bounding_volume`) are read in §99.1. Ours holds the boxes in `Sim::gaia.goody_items`, in the start's
  order (`diff::start`, sorted by `down_who`). Whether that order is the original's `items` index is not established.
  Items 6, 7 and 50 name it.
- **The herd walk** is reached by every empty box the item and goods walks miss, and it takes on none. Neither good
  this packet takes is a herd's, since ours takes both through the goods walk, which refuses a herd good. So no box
  reaches the herd's good arm. Whether any slot 8 animal is on this screen is not read.
- **Arms no box reaches**: the herd hit (`HerdData +0x14` ≠ −1 and available); the item walk with the reveal off
  (`ItemData::is_seen`, 5462b); an item whose cell has lost `0x8000` (a box taken); a held modifier.

### 103.4 The stop

Seat 1's run stops on every box where seat 0's took slot 0's objects: a box that takes another slot's group. The 52
both seats stop on are not read. run1164's packet stopped on none (§99.3). The fetch at `7beae394` is in no image
the packet maps (5468a).

### 103.5 What the build owes (the next word)

~~`Input::item` exists and is cleared wherever `Input::good` is, but nothing writes it yet.~~ Built by item 5471
(§105.1), all but the herd walk (§105.4). Owed as it stood: the `<ITEM>`
volume (`effects_graphics.xml`, one box `x="15" y="9" z="0"`, ×3, §99.1) in `rondata::artdata`; a walk
`View::boxed_item` before `boxed_good`, over `goody_items` (live, admitted, the cell's goody flag, the volume at the
item's point and `find_data_z`); and the herd walk after it. Each is built red first against this table.

### 103.6 What is not established

- ~~Whether `goody_items`' order is the original's `items` index (§103.3).~~ It is, for boxes 6, 7 and 50 (§105.2);
  the others are not reached.
- ~~The 256 unrun boxes, and what stops them (5468a).~~ The playback's seat switch (§112.5, item 5493).
- The herd walk's hit: no packet on disk is known to put a herd animal under a box.
- `type_avail` of the goody box (`0x21f`), still unread (§99.5).

## 104. The console window's keys, built against the packet's table (item 5470, `docs/CLIENT_FIDELITY.md` F42)

*Item 5470, 2026-12-21. Every arm of §102.1 built in `crate::console` (ours' `ConsoleWin`), and all 29 rows
item 5467 pinned as parting came off at once: `PARTING_AS_FOUND` 29 → 0, 38 of 38 rows agree. F42 Divergent →
Provisional. No capture is taken and `crates/sim` is not touched.*

### 104.1 What was built

`App::console_key` (`crates/client/src/main.rs`) hands each key on the `~` console's line to
`ConsoleWin::key` as the original's `on_key_click(ch, key)` takes it: the character the key types (Space,
Enter, Backspace, Tab and Escape their codes; ctrl and a letter its control code; a key with no character 0)
and the whole virtual key (`wholekey::whole`, the modifier bits of §98.1 row 12). The arms run in the
decompile's order: past `0x71`, ctrl C, X and V and `~`; at `0x71`, F2; under it Backspace, Enter, Escape, Up
and Down; every other key the default arm, which appends a character, or forwards Space on an empty line, a
control character and alt with any character.

- **Enter** on a line that is not empty stores the line in the history's head node (a first node made when the
  history is empty), adds a new empty head, drops the oldest past 20 nodes, and stands the history on the new
  head. It then writes `previous` (below), and the caller runs the line through `Input::console_line` and opens
  a new empty line. **The console stays open.** Enter on an empty line does nothing.
- **Up and Down** step the history's circular list, Up from the head to the newest, Down from the head to the
  oldest, each wrapping; with no history the line is left.
- **F2** sets the line to `previous`. `previous` is written when a line starts with `?` or its first token
  equals one of ours' words without case (`console::WORDS`, `ai` alone), the whole line kept.
- **The forwards** are ours' game keys (`App::game_key`, the arms with no line open), run with the line held
  aside and put back after, so a game key that opens or edits a line never reaches the console's.
- **The line has no limit** (row 1): `CHAT_LIMIT` is the chat line's alone.
- **The clipboard**: ctrl C copies the line, ctrl X copies and empties it, ctrl V appends the clipboard's text.

### 104.2 The comparison

`driven::console::the_console_window_s_keys_row_by_row`: each row starts on a fresh window, as the run's undo
log restores the packet between rows, and the `paste` row starts on ours' clipboard holding `xy`, as the
original's did. **Red**: with the arms built and the pin still 29, the test failed with none parting. The pin
is now empty. `console::tests` pins what the line cannot show: the history keeps its head and the 19 newest
(Down from the head after 22 words is `w03`, red with the cap off: 23 nodes against 20), `previous` across an
unknown word, the clipboard's three keys, and a line past `CHAT_LIMIT`.

### 104.3 Ours, not the original's

- **The clipboard's mechanism.** The original's is the system's (`Clipboard::copy@00a426b0`,
  `Clipboard::paste@00a42590`: `CF_UNICODETEXT`, else `CF_OEMTEXT` on a paste, the text whole). Ours reaches
  the system's through `pbcopy` and `pbpaste` on macOS and keeps the window's own text elsewhere and under test
  (`console::Clipboard`).
- **The character of a key under ctrl**: ours takes a letter's control code, as Windows' `WM_CHAR` gives it,
  `0x7f` for Backspace, and no character to any other key, which then does nothing (§104.5; ~~so it is
  forwarded~~).
- ~~**`previous` before any matched line**: ours' is empty; the packet's was a constant string of 6 characters.~~
  Both are empty: `ConsoleWin::init@007e6550` writes it, and the packet's six were the capture's own line.
- ~~**The console's line after a forward that opened another line**: ours keeps the console's line and drops the
  other.~~ Both stand (§104.5). Where the other is drawn, over the console's line, is ours'.

### 104.4 What is not established

- What each forwarded key does in the original's `Console::on_key_down`: ours' game keys answer for it, and
  their fidelity is their own rows'.
- Keys no row ran: ctrl Enter, shift Space on a line, alt Space, shift Escape, a character with no virtual key.
  Each takes the arm the decompile gives it.
- Whether the history and `previous` outlive a hide and a show in the original: ours keeps them in the window,
  which outlives its lines.
- §102.4's last two still stand.

### 104.5 Every column compared, and A-16's four rows built (item 5495)

*2026-12-22. The ledger 6 → 2. F42 stays Divergent, the pass's to move. `crates/sim` is not touched.*

**The comparison** reads all eight columns the original answers, where it read two (`driven::console`). **Red**: 17
of 38 rows part, sixteen on `calls` (the matched word's index, 12 in the original's table and 0 in ours' of one
word) and `escape` on `text`. The `lines` column has no field of ours and is said unread (`UNREAD`).

**The run** is `console_keys.py` with fourteen more rows, on the same packet, into
`~/ron-data/console-keys/run1164-5495.tsv`: 52 rows, exit 0, item 5467's 38 unchanged but for `previous`, which the
tool now starts empty as `ConsoleWin::init` leaves it.

| row | keys | the original | ours before | ours now |
|---|---|---|---|---|
| `f2_word` | `ai`, `WAR x`, F2 | `WAR x` | `ai` | `WAR x` |
| `f2_claimed` | `ai`, `wireframe`, F2 | `ai` | `ai` | `ai` |
| `f2_first` | F2 | empty | empty | empty |
| `ctrl_back`, `_empty` | ctrl Backspace | `0x7f` appended | forwarded | `0x7f` appended |
| `f1`, `shift_f1`, `alt_f1` | | forwarded, the console kept | the same | the same |
| `alt_f1_through` | the game's own handler run, `cheat_keys` 0 | entry 4, nothing | nothing | nothing |
| `alt_f1_cheat_through` | the same, `cheat_keys` 1 | entry 4, hidden | nothing | hidden |
| `tilde`, `shift_tilde` | | hidden | hidden | hidden |
| `ctrl_tilde`, `ctrl_digit` | no `WM_CHAR` | nothing | forwarded | nothing |

- **Plain F1 does not hide the console.** Reader C's C11 read `ConsoleWin::on_key_down@007d5f50`'s `0x70` arm as a
  fourth way out. `Window::key_down_event@00a50920` hands a key whose `MapVirtualKeyW` is 0 to `on_key_click` first,
  which forwards it, and the forward answers 1, so neither F1 arm is reached (§98.1 row 12, run again here). F1 under
  the console is the game's F1, whatever that is; ours forwards it.
- **`previous`** is written for each of the table's 102 words. `ConsoleWin::init_cmds@007e1340` takes them from
  `int_str_array` by slot, so ours reads them from the install's `internal_strings.xml` (`console::words`); they
  equal the packet's 102.
- **`command_objects`** are `GraphicPieces` and `Cliffs` on the packet. `GraphicPieces::parse_cmd@008fe640` takes
  two words and `Cliffs::parse_cmd@008a98d0` one, when its file opens. None is in the table, so being asked first
  decides no write of `previous`. The scenario editor registers a third (`ScenarioEditor::init`), cut from v1.
- **A line a forward opens** stands under the console (`Input::under`): the box is modal and holds the mouse, the
  console's capture keeps the keys, and the console hidden, the keys are the box's.
- **A character's key with no `WM_CHAR`** is `on_key_down`'s alone and does nothing. No ledger row named it.

What parts still, declared (`PARTING`): a hidden console's line is kept in the original's text list, and `show`
opens a new empty one under it.

Not established: what the original draws with the chat box and the console both up; whether a second shift Enter
empties the box under the console (ours replaces it); `Cliffs`' word and `GraphicPieces`' second on the packet (read,
not run).

## 105. The empty box's item walk, 2,754 of 2,754 on run2538 (item 5471, `docs/CLIENT_FIDELITY.md` F06)

`Client fidelity:` does not move: F06 stays **Divergent** (DECISIONS 205 §5; reader D's D1, D2 and D4 are inside its
question). `BOX_WALK_RUN2538_AGREED` moves from `(2754, 2676, 2754, 2676, 2754, 256)` to
`(2754, 2754, 2754, 2754, 2754, 256)`: the 78 boxes of §103.2 now agree. `crates/sim` gains one public door
(`Sim::item_is_seen`); no rule of the simulation changes, and no run number was used.

### 105.1 The build

- **`rondata::artdata::item_volumes`**: the `<BOUNDINGVOLUMES>` of the `<ITEM>` element at the root of
  `effects_graphics.xml`, the one `GraphicPieces::init_item_data@008ef6a0` loads into the single piece at
  `first_item_piece` and hands to `init_bounding_volumes@00904380`. The install declares one `<ITEM>` outside a
  comment, with one box at `x="15" y="9" z="0"`; the test asserts exactly one volume.
- **`Input::item_volumes`**, empty until the window sets it (as `good_volumes`, 5465a).
- **`View::boxed_item`**, run by the drag before `boxed_good` when the group is empty and shift, ctrl and alt are up;
  the goods are walked only when it takes nothing, as the original's walk stops at its first hit. The first goody box,
  in `Sim::gaia.goody_items`' order, that is live, admitted (the reveal, or `Sim::item_is_seen`), whose cell still
  carries the goody bit (`flags & 0x8000`), and whose `<ITEM>` volumes are `packet_around` the box at the item's
  `(x, y)` and `World::data_z(x, y)`. That z is `TerrainOut::find_data_z@00866560` with its fourth argument 0
  (`pushl $0x0` at `6772ce`), the live ground, not `Sim::good_z`'s refreshed z.
- **`Sim::item_is_seen`** (`ItemData::is_seen@00677850(who, 0)`): `ever_seen` against the ally mask; failing that,
  `was_seen` at the half-cell when the leader holds tribe bonus 9 and the cell is its territory; else
  `WorldData::is_seen` there (`Sim::world_is_seen_fog`). A reading: §105.2's count is taken under the reveal.

### 105.2 The value diff, and each term alone

`a_box_s_three_walks_against_the_original_s_on_run2538` (§103.2), the 2,754 boxes run from seats 0 and 1:

| ours | group | item | good | all three |
|---|---|---|---|---|
| **built** | 2,754 | **2,754** | 2,754 | **2,754** |
| the walk off (the red, the old pin) | 2,754 | 2,676 | 2,754 | 2,676 |
| z at 0, not `data_z` | 2,754 | 2,748 | 2,754 | 2,748 |
| the box's offset dropped (a point at the item's own `(x, y, z)`) | 2,754 | 2,748 | 2,754 | 2,748 |
| the test's input with the reveal off | 2,754 | 2,676 | 2,738 | 2,660 |

The item taken on each of the 78 is the original's: goody box 6 on 9 boxes a seat, 7 on 15 and 50 on 15. So
`goody_items`' order is the original's `items` index on these three (§103.6's first question, for them). With the
reveal off, ours' `item_is_seen` admits none of the three on frame 2, and `good_is_seen` drops the 16 goods rows. The
original's `is_seen` admits none of them either, run with the reveal poked off (5462b, §112.7).

### 105.3 The three questions (DECISIONS 201 §5)

1. **Readings inside the cell**: `type_avail(who, 0x21f, 1)`. Ours' tree has no entry for the goody box, and the walk
   takes it as available. The packet's 78 hits show it nonzero for seats 0 and 1 on frame 2, and nothing more.
   `ItemData::is_seen` with the reveal off; `Player::is_over` and the tournament.
2. **Arms of ours inside the question that the comparison does not run**: a held modifier; a box over a cell whose
   goody bit is cleared (a taken box: every box on this packet is untaken); an item under a box that also takes a
   unit (the empty-group gate); an empty `item_volumes` (the live window, 5465a).
3. **Cut out, and the row that took it**: the herd walk (§105.4). D1, D2 and D4 hold F06 Divergent (DECISIONS 205
   §5).

**Ours, not the original's:** the item walk asks no on-screen byte (`+0x1c`), as the good walk asks none (§101.3).

### 105.4 The herd walk, unreached

No box of run2538's packet reaches the herds' good arm. Every good this packet takes is taken by the goods walk, which
refuses a herd good. Every row of the table now agrees with ours on `good_ox`, and ours has no herd walk, so no
original hit came from a herd. The herd walk stays unported: it would be a reading with no count. No packet on disk
is known to put a slot 8 animal with an available herd good under a box.

### 105.5 What is not established

- `type_avail` of the goody box (`0x21f`) beyond the packet's two seats on frame 2 (§105.3).
- ~~`ItemData::is_seen` with the reveal off on a box~~ (5462b, 5471a): none of the three on frame 2, on both sides (§112.7).
- `goody_items`' order against `items` for any box but 6, 7 and 50.
- The herd walk (§105.4). ~~The 256 boxes whose runs stop (5468a): 52 boxes on both seats, 152 on seat 1 alone.~~
  The playback's seat switch (§112.5, item 5493).

## 106. Option −1's two behind the original's two switches (item 5472; DECISIONS 205 §4)

*Item 5472, 2026-12-21. **P21 292 → 294 of 360**; `UNANSWERED` 68 → 66, option −1 holds none. No capture is
taken and `crates/sim` is not touched.*

### 106.1 What the original does (§92.1, read again)

`Console::exec_keymap@007c2ce0`'s case 2, 3 and 4 shows or hides `console_win` only where `Console::cheat_keys` is
not 0 and `semaphore[0] & 4` is clear; at 0 the case breaks and the key does nothing. A retail game holds 0 (§70.1:
`System::init@00599700` reads it over the default 0). The window comes otherwise from `Game::solo_checks@00588110`,
which, outside a scenario test (`semaphore[0] & 4` clear), reads `StartConsole` from `rise2.ini` and calls the
window's show slot (`+0x18`) when it is not 0. Once the window is open, `ConsoleWin::on_key_down` takes `` ` ``
itself (§102, §104). Entry 4, alt F1, is the same case; ours answers it since item 5495 (§104.5).

### 106.2 What was built

- **`Args::cheat_keys`**, ours' `Console::cheat_keys`. Entries 2 and 3 (`` ` `` `0xc0`, shift `` ` `` `0x100c0`)
  join `wholekey::CHEAT_OFF`, now all 21 of the Cheat arm, and `wholekey::CONSOLE` names the two. `App::game_key`
  opens the console's line on them under the switch, and does nothing at 0. The logical `~` arm, a `~` with no
  bare key, takes the same switch. `play::keys::OURS` drops `0xc0`, four keys.
- **`Args::start_console`**, ours' `StartConsole`. `App::play_from`, where a game starts from the page or a load,
  opens the console's line under it.
- **The roads**: `--cheat-keys` and `--start-console` on the command line; the app's start reads
  `~/Library/Application Support/Attrition/settings.ini` (`app::SETTINGS`), where `CheatKeys` and `StartConsole`
  at a value not 0 turn each on. Both are off in the app.
- **The drives that type a console line pass `--cheat-keys`** (`driven::Driver::game_with`): P5's arrow under the
  console, the end window's console line, and the scroll test's console row. No `tools/drives/*.drive` file types
  one.
- **Item 5465a rides**: `World` reads the goods' and the goody box's volumes (`rondata::artdata::good_volumes`,
  `item_volumes`), and `App::new` and `forget_the_last_game` hand them to `Input`, as `build_volumes`. Ours'
  window could select no good and no item before.

### 106.3 The tests, and their red

- `driven::keys::option_minus_one_s_two_answer_only_under_cheat_keys`: `` ` `` and shift `` ` `` through the
  window's key path with the bare key, and `` ` `` and `~` with none, on a started game. At 0 nothing changes; at 1
  each opens the console's line. **Red first**, with the two out of `CHEAT_OFF` and no switch: `` ` `` at 0 acted,
  `fed, line`.
- `driven::keys::start_console_opens_the_console_at_the_game_s_start`: the page's Start opens on the console's
  line under `--start-console`, and on no line without it.
- `app::tests::the_settings_file_turns_the_switches_on`: the file's two keys to the flags, and both off with none.
- `driven::keys::the_window_loads_the_good_and_item_volumes` (5465a). **Red first** without `main.rs`'s lines:
  `(true, true)`, both empty on the page's `Input`.
- `the_original_s_empty_keys_change_nothing_here` presses all 57, the console's two among them, with no switch.
- `the_no_option_entries_by_exec_keymap_s_arm` holds the Cheat arm whole to `CHEAT_OFF` and the two on the console's
  key to `CONSOLE`.

### 106.4 Ours, not the original's

- **The switches' road.** The original reads both from its profile (`prefs2_get`, `Prefs::get` on `rise2.ini`).
  Ours reads a flag, or the app's `settings.ini`. `StartConsole` is the original's key name; `CheatKeys` is ours,
  as the original's is not established (§70.4).
- **The other 19 of the Cheat arm do nothing under ours' switch too.** Their acts are not built; under the
  original's `cheat_keys` 1 they act.
- **The scenario test's guard** (`semaphore[0] & 4`): ours has no scenario test, and takes it as clear.
- **`StartConsole` on a load**: ours opens the line at every `play_from`, a load among them. Whether the original's
  `solo_checks` runs on a load is not read.

### 106.5 What is not established

- Whether `solo_checks` runs on a loaded game, and on a game started from the multiplayer lobby.
- §70.4's key name for `cheat_keys`, still unread.

## 107. Who holds the mouse: `Window::mouse_capture`, read and run on the routing (item 5474, `docs/CLIENT_FIDELITY.md` F09)

DECISIONS 205 §5: the mouse's capture is built as the original's field, as `dragging` was (§95), and its
instrument runs the window's routing, never a handler alone. Reader C's C-1 and C-3
(`gates/pass-1229-reader-c.md`) are the counterexamples. **Item 5474's first act is the table and the run;
item 5482 built both fields (§107.3)**, and the ten chains route through ours' window as the original's.

### 107.1 Every taker and dropper, ours beside it

`grep -rn mouse_capture` and `release_mouse_capture` over the export: 39 functions. The field is one static
pointer, `Window::mouse_capture`; `nc_mouse_capture` beside it is cleared by every taker. **Beside it stands a
second field no row had named, `Window::internal_capture`**: `Window::on_l_button_down` and `on_r_button_down` set
it to the window that receives every press, and `on_l_button_up` and `on_r_button_up` clear it at either release.

| # | the original's site (export line) | what it does | ours as found |
| --- | --- | --- | --- |
| 1 | `Console::down@007cd8f0` :34-37 | a left or right press takes the capture when none stands, before the ping's arm and the empty selection's return | none: the window routes a release by its press |
| 2 | `Console::on_left_up@007cde90` :90-102 | drops it at the head, before the `dragging` 2 return at :118 | none |
| 3 | `Console::on_right_up@007cd3c0` :41-52 | drops it at the head | none |
| 4 | `WorldMap::on_right_down` :8-13 | takes it when none stands; its own `dragging` 1, `down_x`/`down_y` the press's pixel | none; the right stroke's origin |
| 5 | `WorldMap::on_left_down` :54-59 | takes it when none stands, after the armed spot's arms return; `moving_cam` 1, the camera jumps | `minimap_held` |
| 6 | `WorldMap::on_left_up` :18-29 | drops it under `moving_cam` | `minimap_held` cleared |
| 7 | `WorldMap::on_right_up@008c7050` :35-50 | its `dragging` 0, drops it; the move at `get_mouse_loc`, the trader at `down_x`/`down_x2` | the release fed to the minimap only when its press was |
| 8 | `Window::get_mouse_window@00a4ede0` :12-26 | a disabled holder is dropped | none |
| 9 | `get_mouse_window` :29-60 | a press: `internal_capture`, then `mouse_capture`, then the hit test; a release or a move: `mouse_capture`, then the hit test; a holder whose `check_mouse_accept` refuses the pixel falls to the hit test | the press's pixel decides both |
| 10 | `Window::set_modal@00a55460` :47-49 | opening a modal window drops any other holder | the menu's arm clears the drag bits at a release |
| 11 | `Window::release_mouse_capture` (from `Window::hide` :58, `Window::close` :48, `IFaceMiniMap::hide` :58) | a hidden or closed holder | not run |
| 12 | `WorldMap::check_mouse_accept` :16-24 | under the open interface, the holder accepts every pixel | none |
| 13 | `SysMessageHandler::OnMouseMove` :18-19 | a move leaves the last window only when no other holds the capture | not ours (the mouseover) |
| 14 | the buttons, sliders, scrolls, edit boxes and pull-downs (`Button::on_left_down` :17-19 and 21 more sites) | take it at their press, drop it at their release | the menu's `menu_press`, the diplomacy panel's; another window's, out |

No handler a move reaches writes either field.

### 107.2 Run on the routing: `tools/recomp/mouse_capture.py`

The instrument enters at the message handlers the window procedure calls, `SysMessageHandler::OnLButtonDown`,
`OnLButtonUp`, `OnRButtonDown` and `OnRButtonUp`, on run1164's packet (frame 4528, slot 1, one land unit
selected or none), every capture clear at the start. `get_mouse_window`, the four `Window::on_*_button_*`, the
console's and the minimap's handlers all run. Answered: the sounds, the cursor's image, the minimap's camera
(`BaseCamera::select`, `update_world_map`, recorded as `cam`) and `get_mouse_loc` (a point on the map over the
minimap's pixel, one off it elsewhere, as `minimap_right.py`), and `Console::left_click` (F05's walk, recorded as
`click`). `--scan` printed the hit test's layout: the console over the whole field above y 900, the minimap at
(480, 1000). Ten chains, 38 events, every run returned, pinned in the tool (`PINNED`, exit 1 on a part; seen red
with C-1's pinned as ours reads it). `~/ron-data/mouse-capture/routes-1164.tsv`.

Each event is its button, `+` press or `-` release, the window it reached (`c` the console, `m` the minimap) and
the holder after it; then the console's `dragging` and the package's size after the chain. Ours is **read** from
`App::on_mouse` at the base, not run:

| chain | the original | ours as found, read |
| --- | --- | --- |
| C-1: right drag, a left click that cycles, the right released on the minimap | `R+cc L+cc L-c- R-m-`, 2, 27 bytes: the minimap's move | the console's formation move; `dragging` 0 |
| the same, then a left click on the main view | `… L+cc L-c-`, 2: the click cycles again | a selection click |
| the same, released on the main view (control) | `R+cc L+cc L-c- R-c-`, 0, 27 | the same |
| C-1's second: the right pressed still, a left click under 3, released on the minimap | `R+cc L+cc L-cclick- R-m-`, 0, 27 | nothing issued |
| C-3: nothing selected, right held, a left click on the minimap | `R+cc L+cc L-cclick- R-m-`, 0, 0 | the minimap's camera jump |
| C-3: nothing selected, left held, a right click on the minimap | `L+cc R+cc R-c- L-m-`, 0, 0 | `dragging` 1 kept; the left release a selection click |
| a minimap right press released on the main view | `R+mm R-m-`, 0, 0 | the same |
| a main-view right press released on the minimap | `R+cc R-c-`, 0, 27 | the same |
| a minimap right press, a left click on the main view | `R+mm L+mcamm L-m- R-c-`, 0, 0 | a selection click on the main view |
| a minimap left press, a right click on the main view | `L+mcamm R+mm R-m- L-c-`, 0, 0 | the console's move at the right release |

So six of ten part as read. The last two are `internal_capture`'s: a second button's press goes to the first's
window wherever the pointer is.

### 107.3 Built: the two fields in ours' `App` (item 5482)

`App::mouse_capture` and `App::internal_capture` are each none, `MouseWindow::Console` or
`MouseWindow::Minimap`. `App::mouse_window` asks them as `get_mouse_window` does: a press asks internal, then
mouse, then the hit test, and a release asks mouse, then the hit test. The hit test is the minimap over its
quad and the console everywhere else. `on_mouse` writes `internal_capture` as `Window::on_l_button_down` and
`on_r_button_up` do, then calls the receiver's handler. Each handler takes and drops the capture at rows 1 to
7: `console_down`, `console_left_up`, `console_right_up`, `map_left_down`, `map_left_up`, `map_right_down` and
`map_right_up`. The arms are those ours already held, and the routing now picks among them:

- **The minimap keeps its own `down` pixel** (`App::map_down`, row 4). A right release it did not press
  searches the trader at its last press. A press pixel off the quad, or none yet, searches at −1/−1 (ours).
- **The console's right press under a standing 2 keeps its stroke** (`down` :69-83 writes `select_x` only
  from 0). `clicking` is 1 again (:150) over a counted group. Such a 2 stands only when another window took
  the right release, as in C-1.
- **A modal window drops both fields**: the menu and the end window (row 10, a reading).
- **The hit test asks the minimap's `check_mouse_accept`** (§107.4, a reading). A press, a release or a move
  that no holder takes, over a pixel off the minimap's quad, writes `moving_cam` 0. ~~So in the last chain the
  camera stops following once the left is let go over the main view.~~ **Refuted by the run** (§115.2):
  the minimap is asked only inside its own window's rect, so the original's goes on following, and so does ours
  (item 5505).

**The driven test** (`driven::capture::the_ten_chains_route_as_the_original_s`; since item 5505
`the_chains_route_as_the_original_s`, these ten and §115's 72) runs the instrument's ten
chains through `App::on_mouse`. It records each event's receiver, its calls (`cam` when the camera moved,
`click` when the console fed a press, a click or a box) and the holder after it. It then records `dragging`
and the minted orders' bytes (`rondata::commands::encode`). The minimap's pixel is its middle and the main
view's is bare ground. As in the instrument, the moves between events are not run, except `D`, which ours
measures on four moves. `K` is the pointer poked to 14. A `click` puts back the selection, which the
instrument's stub never changed, and the last group sent starts fresh, as `+0x49` is poked. **10 of 10
equal `PINNED`.**

**Red first on the base** (`3a808347`): the test projected onto what the base can show, each event's calls,
then `dragging` and the bytes. **7 of 10 parted**: the six §107.2 counted and the ninth chain, whose
selection click on the main view §107.2's table also lists. The value diff, ours on the base against the
original:

| chain | ours on the base | the original |
| --- | --- | --- |
| `cycle_release_on_map` | `… R- 0/27` | `… R- 2/27` |
| `cycle_release_on_map_then_click` | `… L+ L-click 0/27` | `… L+ L- 2/27` |
| `still_click_release_on_map` | `… R- 0/0` | `… R- 0/27` |
| `empty_right_held_left_on_map` | `R+ L+cam L- R- 0/0` | `R+ L+ L-click R- 0/0` |
| `empty_left_held_right_on_map` | `L+ R+ R- L-click 0/0` | `L+ R+ R- L- 0/0` |
| `map_right_left_on_main` | `R+ L+ L-click R- 0/0` | `R+ L+cam L- R- 0/0` |
| `map_left_right_on_main` | `L+cam R+ R- L- 0/27` | `L+cam R+ R- L- 0/0` |

### 107.4 The three questions (DECISIONS 201 §5), and what is not established

- **Readings**: rows 8 and 10 to 14. Row 10 is the modal's drop, which ours writes at the menu's and the end
  window's events. Row 12 is `check_mouse_accept`. Its acceptance of every pixel by the holder is run;
  its refusal off the quad without the capture, which writes `moving_cam` 0, is a reading, since the run
  poked `moving_cam` and never read it after. Also a reading: the minimap's `down_x` before its first
  press (ours −1/−1).
- **Not run**: a capture held across a modal window's opening (row 10); a hidden minimap (row 11); the
  armed spot's minimap press, which takes no capture; the moves between events, poked (`clicking` 0,
  `cursor` 14); another seat's packet; the diplomacy panel's press, which ours asks ahead of the routing
  and which leaves both fields.
- ~~**Cut**: the other windows' captures (row 14)~~ run, §115.8. **Cut**: the menu's and the diplomacy panel's, which
  ours asks first (§82.4). The wheel and the keys under a formation drag (C-2) are another row's.

## 108. The end window's focus, and Space on its button (item 5475, `docs/CLIENT_FIDELITY.md` F38)

*Item 5475, 2026-12-21. Reader C's C-8 (pass 1229): under a modal window Space clicks the focused button, and
`tools/recomp/key_window.py` (§98.2) set `Window::focus` to 0, so it could not see that. This item runs the end
window's own opening on a packet and builds the focus as the original's field (DECISIONS 205 §5). F38 stays
**Divergent**: C-5, Enter on the console's empty line, is item 5470's and decides who holds the next key.*

### 108.1 The focus, read

- **The opening sets it.** `EndGameWin::exec@0083bcc0` ends `set_modal(2)` (`+0x3c0`). `Window::set_modal@00a55460`
  :57–59 calls `set_focus(this, default_focus, 0)` when the focus is not already inside the window. No caller sets
  the end window's `default_focus`: `set_default_focus` is called only by `Window::close` and `SetupWin::exec`.
  With 0, `Window::set_focus@00a53ac0` :11–34 takes the first shown, enabled child whose style has `0x10000` and
  not `0x800`. Reader C's own C-7 note says no button takes the focus, and its C-8 says one does. The run settles
  it for C-8.
- **The children are the four buttons.** `GraphicWinXML::process_element@005145a0` builds a `BUTTON` as a plain
  `Button`. `Button::init@00524e60` gives it style `0x90120`, which has `0x10000`. The element's
  other entries (`IFACERECT`, `IFACETEX`, `IFACEBORDER`) are descriptors, not windows (a reading of
  `process_element`). The order is the element's: Examine Map, Game Stats, View Playback, Quit.
- **The enabled set.** `exec` disables Game Stats under `semaphore[2] & 0x88`. `EndGameWin::update_visibility`
  enables View Playback only under the profile's `record_games` (`prefs & 0x1000000`).
- **Space.** `get_key_window@00a4f5b0` :17–18 returns `focus` under a modal window when no capture holds the keys.
  `on_char` → `key_click_event@00a509d0` → `Button::on_key_click@00525400` :11 (a modal window and `0x20`) → the
  parent's `+0x2ac` with the button's `id_string` (`leal 0x10(%esi)` at `5254f6`): `EndGameWin::on_button_clicked`
  with the button's name.
- **Tab.** `key_click_event` :36–44 calls `pass_focus(this, 0)` on 9, and `pass_focus(this, 1)` on `0x10009`
  (shift is `0x10000` on the key, `SysMessageHandler::OnKey@00549450`). `Window::pass_focus@00a52240` takes the
  next shown, enabled child with `0x10000`. Past the last one, the end window is the modal window, so it calls
  `set_focus(this, 0, back)` and starts again from the first (going back, from the last).
- **Enter and Escape** are declined by the button's `on_key_click` and bubble up to `EndGameWin::on_key_click`:
  Quit and Examine Map from any focus, as §81.1 has it.

### 108.2 The run: `tools/recomp/end_focus.py` on run1164's packet

`uv run --locked --project tools/emu python tools/recomp/end_focus.py <install>
~/ron-golden/run1164/map-7/frame-snapshot.bin ~/ron-data/end-focus/run1164.tsv` exited 0 with 45 rows. No packet
holds the end window laid out, and step4 has no disk to lay it out with. So the run builds the window as `exec`'s
layout leaves it: `flags` 4 (`Window::init@00a52f70`'s last write: created, not shown), and four `Button`s as
`process_element` builds them, created and shown, as its `children` (`+0xa0` the count, `+0xac` the list, from the
listing). It then runs `set_modal(2, {}, 0)` whole, with `modal` and `modal_count` 0 and `focus`, `default_focus`
and `mouse_capture` as the packet holds them (all 0). `Window::show` runs inside it. `flush_input`,
`Window::update_cursor`, `SoundGlobal::play` and `EndGameWin::on_button_clicked` are answered and recorded. The
button's arm is named by the address it hands over, or by the `int_str_array` offset `on_key_click` passes. The
first take named no focus and no arm, because a never-created window does not show; the created bit was the fix.
The pin: one code a row, the focus after the opening and after each key, then the arm:

    xx=x xx=q xx=x xx=0 xxx=x xxx=x xss=s xsqq=q xsqxx=x xsqxss=s xqq=q xqss=s xsxx=x xss=q xss=x
    xx=x xx=q xx=x xx=0 xxx=x xxx=x xss=s xspp=p xspqq=q xspqxx=x xqq=q xqpp=p xsxx=x xss=q xss=x
    xx=x xx=q xx=x xx=0 xxx=x xxx=x xqq=q xqxx=x xqxqq=q xqxqxx=x xqq=q xqxx=x xqxx=x xqq=q xqq=x

The three lines are `record_games` off, on, and Game Stats off. The fifteen sequences on each line are: Space,
Enter, Escape, A, F1 Space, A Space, Tab Space, Tab ×2 Space, Tab ×3 Space, Tab ×4 Space, shift Tab Space, shift
Tab ×2 Space, Tab shift Tab Space, Tab Enter, Tab Escape. It is `ORIGINAL_END_FOCUS` in `endwin::tests`. The
value diff against ours as found: ours had no focus (`-` where the original has `x`), and Space, Tab and shift Tab
reached nothing. On the first line, Space reached nothing where the original's reaches Examine Map, and Tab Tab
Space reached nothing where the original's reaches Quit.

### 108.3 What is built, and its red

- `endwin.rs`: `EndWin::focus`, set at the opening (`opened`) to the first focusable button. `EndKey`, and
  `EndWin::arm`: Enter is Quit's and Escape is Examine Map's from any focus, Space is the focused button's, and Tab
  and shift Tab walk with a wrap. `Button::focusable` uses the original's enabled set with `RECORD_GAMES` false
  (since item 5492 the profile's own bit, §111.3).
- `main.rs`, `App::key`'s end-window arm: Space, Tab and shift Tab are handed to `EndWin::key`.
- `endwin::tests::the_focus_and_space_walk_as_the_original_s` stands each of the 45 rows. **Red on ours as
  found**: 45 of 45 part (a probe putting back no focus and no Space or Tab arm).
- `driven::endwin::space_clicks_the_end_window_s_focused_button`: through the app, Space examines the map, Tab Tab
  Space leaves for the page, and Space on Game Stats leaves the window open (F40).

### 108.4 The three questions (DECISIONS 201 §5)

1. **What in the cell is a reading?** That the end window's windowed children are the four buttons alone
   (`process_element`'s descriptors), and that their order is the element's. That no caller sets the
   `default_focus`, from a grep of `set_default_focus`'s callers. The run builds the window and does not lay it
   out.
2. **Which of ours' windows, arms or forms inside the question does no comparison run?** The console over the
   end window with the focus set: `get_key_window` asks the capture first, and the focus wins only as the
   capture's descendant, so §98's rows stand, but the run did not take them again (it has since, §111.2). A press that moves the focus
   (`Button::on_left_down`). The focus box drawn on the button. ~~Space under ctrl or alt~~ (§111.2).
3. **What was cut, and which row took it?** Game Stats' and View Playback's acts (F40). Enter on the console's
   empty line (C-5) is item 5470's, under F42, and F38 waits on it.

### 108.5 What is not established

- ~~The default of `record_games` in a new profile, which decides whether View Playback is in Tab's walk. Ours
  takes it as off (`RECORD_GAMES`; "Ours, not the original's").~~ It is on: §111.1.
- Whether a mouse press on a button takes the focus, so that Space after a click on Game Stats would press it.
- What `semaphore[2] & 0x88` is. Ours never disables Game Stats.
- How the original draws the focus. Ours draws none.

## 109. The chat line open when another window releases the modal stack: the first act (item 5477, `docs/CLIENT_FIDELITY.md` F41)

*Item 5477, 2026-12-21. §85.4 said the original's release of the modal stack may send an open chat line where ours
drops it, a reading. This item runs that release on a packet, through the windows' own routing (DECISIONS 205 §5).
The send is not built yet: F41 stays **Divergent**, now on a comparison.*

### 109.1 What releases the stack, read

- `Window::release_modal@00a552c0` calls the released window's `on_modal_end` (slot `+0x3cc`) only when that window
  is the top of the stack. A window lower down is taken out in silence.
- Two functions empty the whole stack from the top: `EndGameWin::exec@0083bcc0`'s loop at `0x83bd40`–`0x83bd75`,
  and `Console::on_sys_close`'s loop, which runs once `quit` is set. With `quit` 0, `on_sys_close` opens
  the quit popup (`Popup` 5) instead. Its yes (`Popup::on_modal_end@007c13f0` case 5) sets `quit` and asks the
  console again. Those are the only two loops over `Window::modal` with slot `+0x3c4` in the export.
  `Window::set_modal` releases only its own window, and `Window::hide` only a hidden window that is `modal`.
- `ChatBox::result` (`+0x590`) is written by `ChatBox::on_key_click@0093d760`: Enter 0, Escape and F10 −1.
  ~~Only there.~~ `Options::exec` is a second writer (§109.7).
  The constructor and `ChatBox::exec` leave it alone. The packet holds 0 (`chat_box` never opened, `flags` 0), so a
  first line is sent too. This answers §85.5's question about `result` before any line is closed.

### 109.2 The run: `tools/recomp/chat_release.py` on run1164's packet

`python3 tools/resource_budget.py --cpu 1 --memory-mib 2048 -- uv run --locked --project tools/emu python
tools/recomp/chat_release.py <install> ~/ron-golden/run1164/map-7/frame-snapshot.bin
~/ron-data/chat-release/run1164.tsv` exited 0 with 36 rows. The tool's docstring has the method. In short:

1. Each row opens the chat box with `ChatBox::exec(0)`, run whole: `GraphicWin::init`, `EditBox::init` and
   `set_modal(2)`.
2. It types the row's line key by key through `get_key_window`, `on_key` and `on_char`.
3. It releases the stack by the row's window: `end` (`exec`'s loop, entered at its head), `close`
   (`on_sys_close` with `quit` 1), or the line's own `enter` or `escape` as controls.

`earlier` is a first line `a`, opened and closed with Enter or Escape the same way, or none.

These are answered, never run:

- `on_modal_end`'s three send arms: `LeaderOut::issue_chat`, `CommandManager::issue_chat` (the cheat arm) and
  `ConsoleWin::parse_cmd`.
- The game console's key handlers.
- `update_cursor`, `flush_input` and `EditBox::text_fits` (1).
- `graphsys`, its surfaces and its IME, which live in a module the packet did not take: each slot the path calls
  is named in the tool.

The pin, one code a row: `c` a chat sent by the release, `k` the cheat arm, `0` none. Each line of the pin is one
releasing window. Each group of three is one `earlier` state (none, Enter, Escape), with the texts `hi`, the empty
line and `cheat hi`:

    end     c0k c0k 000
    close   c0k c0k 000
    enter   c0k c0k c0k
    escape  000 000 000

Every send is `chat('hi', 0)` (`special_flags` 0) or `cheat('cheat hi')`, the edit box's text untrimmed. Each
release leaves `Window::modal` 0. `result` after the row is 0 or −1, exactly as the last key wrote it.

### 109.3 The value diff, and the rows that part

Ours (`main.rs`, `App::end_opened`) sets `input.line` to `None` when the end window opens and sends nothing. The
line's own Enter and Escape are ours' `Event::Enter` and `Event::Escape` (§12), held by `input::tests`.

| row (release / earlier / text) | the original | ours |
|---|---|---|
| end / none / `hi` | `chat('hi', 0)` | dropped |
| end / none / `cheat hi` | `cheat('cheat hi')` | dropped |
| end / Enter / `hi` | `chat('hi', 0)` | dropped |
| end / Enter / `cheat hi` | `cheat('cheat hi')` | dropped |

The end window's other five rows agree: the empty line, and every line after an Escape. The controls agree on
all eighteen rows. **The count is the end window's 4 of 9.** The `close` rows part the same 4 of 9, but they are not
counted. Ours' window close exits at once, with no quit popup and no release. Whether a chat the original issues at
`quit` 1 ever reaches a turn or the recording is not established (5477a).

### 109.4 What is not established

- The `parse` arm (`semaphore[0] & 4`): no row's packet has it set.
- ~~F10 inside the line, which writes `result` −1 like Escape. Ours' line does not close on F10.~~ Built from
  the reading (§109.6); no packet row runs it.
- A popup on the stack above the line. The end window's loop releases the top first, so a popup over the line
  would run its own `on_modal_end` before the line's. No key of ours opens one over the line.
- What the original does with an issued chat after the game's end. The instrument names the call and not the
  order's fate.
- The turn the original's release issues on. Ours mints it on the frame the window stands on when the end window
  opens, after the step that ended the game: the frame an input event there takes (§109.6).

### 109.5 The next word

~~The send, built red first on the four rows: an `Input` field for the original's `result` (0 at the start, 0 on
the line's Enter, −1 on its Escape), and `end_opened` minting the line through `Input::chat` when it is 0. The test
runs the 27 rows of `end`, `enter` and `escape` against the pin above.~~ Built by item 5480 (§109.6).

### 109.6 The send, built (item 5480)

*Item 5480, 2026-12-21. F41 moves from **Divergent** to **Provisional**. The comparison agrees on all 27 rows. Two
parts of the row stay readings: F10, and `result` having one writer.* ~~Both~~: F10 is run, and there are two writers (§109.7).

- **`Input::chat_result`** is `ChatBox::result`. It is 0 at the start. The chat line's own Enter writes 0 and its
  Escape writes −1, in `Input::event`. The rename box's and the `~` console's keys never write it, because those
  are other windows.
- **`Input::release`** is the line's `on_modal_end` under `EndGameWin::exec`'s loop. It takes the line and the
  rename box. When `chat_result` is 0 it mints the line through `Input::chat`, the same path as Enter, cheat arm
  included. The `~` console's line is not modal, so it stays (§98).
- **`App::end_opened`** (`main.rs`) issues that order through `issue_minted`, the diplomacy screen's door. The order
  goes into the recording's package for its frame and then to the runner.
- **F10**: `ChatBox::on_key_click@0093d760` takes the whole key `0x79` into Escape's arm: `result` −1,
  `release_modal`, `pending_close`. Ours' line arm in `main.rs` maps bare F10 to Escape on the chat line. F10 with
  a modifier is a different whole key. It goes to the edit box's handler and is not ours to type. This is a
  reading: the packet's rows do not press F10.

The pin is §109.2's, as `INPUT_RELEASE` in `input::tests::minted_chat_line_released_by_the_end_window`. It ran red
first with 16 of 27 rows parting: the end window's 4 sends, plus 12 rows where `result` stayed 0 after an Escape.
It is now 0 of 27. `driven::endwin::the_end_window_s_opening_sends_the_open_line` was red on the base's `main.rs`,
which issued nothing. It runs `hi` typed into the window's line, the game resigned, and the end window's opening
issuing `chat('hi')` with bits 3 and `taunt` −1 on frame 3. The saved file, read back, carries that order alone in
frame 3's package. After an Escape, and after an F10, the next line sends nothing.

### 109.7 Two games, the second writer and the edit box (item 5496)

*Item 5496, 2026-12-22. A-16's row on F41 and reader C's C10. `chat_release.py` runs 121 sequences more on run1164's
packet, `Console::on_key_down` to `Options::exec` whole, into `~/ron-data/chat-release/run1164-5496.tsv` (exit 0; the
36 rows come out the same). `driven::chat` types each into ours' window over seven columns.*

- **`result` outlives a game.** A first game's last line closed with Escape or F10, the second game's line released by
  its end window: nothing sent, and nothing in a third game. Enter's 0 sends again. The executable holds one write of
  `0xeb0e90` by address, `0x719142`; `on_key_click`'s two are the others. Ours keeps the field in
  `forget_the_last_game`; `the_next_game_s_line_is_held_after_an_escape` goes through the end window and the page.
- **The second writer is reached with the box open**, against the reading that no key does. The `~` console's capture is
  asked ahead of the modal window, and it forwards shift, ctrl and alt Enter to the keymap. The first opens the box
  under the console; the next finds it visible: `result` −1, the box closed, nothing sent (`under_*`). With no console
  the keys are the edit box's and do nothing (`open_*`). With the box shut nothing is written. `Input::chat_again`.
- **Enter, Escape and F10 are whole keys.** A modifier leaves the box open and the line as it is.
- **The four keys open four boxes**: `special_flags` 0, and 1, 2, 3 for shift, ctrl and alt; shift and ctrl together
  open none. Ours keeps the flag and mints nothing for a plain line at 1 to 3, where it minted the plain chat. The
  cheat arm ignores the flag on both sides. ~~These are the three cells that part~~: built, §117.1 (item 5497).
- **The edit box** (`crate::editbox`): a caret, a selection, Left, Right, Home, End, Delete, ctrl A, C, V, X, 128
  characters. Backspace and Delete with shift or ctrl do nothing. Two of its answers are odd and are ours too:
  - ctrl Left looks for a space from a place counted from the text's end, so it can land past the caret (`words_1`:
    from 1 to 6 in `a bc d ef`).
  - Typing over two or more characters selected backwards takes one character past them (`edit_shift_home_type`).
  - ~~The keypad's 4 and 6 move the caret and type nothing (`edit_pad`).~~ **They type `4` and `6`** (item 5525): the
    box's arms on `0x64` and `0x66` are dead, since the keys arrive folded (§113.6, `docs/GOLDEN.md`'s run1057). The row is re-run on the packet with
    the key as `OnKey` has it: `ab cd` then 4, 4, 6, 5 is `ab cd4465`, the caret 9 (`ab c5d` and 5 on the raw keys).

**The value diff**, before the build and after: 211 cells of 119 rows, then 3 of 121. Among them, the original against
ours before:

| sequence | the original | ours before |
|---|---|---|
| `two_games_escape` | nothing sent, `result` −1 | `chat('hi',0)`, 0 |
| `under_shift` | `result` −1 | 0 |
| `open_shift` | the box open on `hi` | `chat('hi',0)`, shut |
| `edit_left_type` | `ab cxd` | `ab cdx` |

**Not established.** The key's `WM_CHAR` is dropped when `set_modal` calls `flush_input`: a reading, the instrument's.
Alt Enter reaching the window procedure at all (5495a). A character too wide for the box (`text_fits` is answered 1).
The original's beeps, which ours has not. The rename box's own keys: ours still appends and pops there. The caret's
drawing is ours'.

## 110. An order the window mints reaches the game: the halt (item 5490, `docs/PLAY.md` P30)

*Item 5490, 2026-12-21, the first act. Run, not read: the panel's HALT was clicked in the window on a walking unit
and the unit walked on. The halt and the resignation are built. Items 5498 (§110.3), 5499 (§110.5), 5508 and 5515 (§110.6)
and 5516 (§110.7) follow.*

### 110.1 The drive, and what it found

Item 5490's; the text is item 5520's journal, moved over the ceiling.

### 110.2 What is built

- **`halt`**: `CommandPackage::process_halt@00949140` is `Group::action_halt@0070d0c0(0)` on the package's group.
  `input::group_halt` pushes the group and calls `Sim::process_halt`, the swept walk (`groups/halt_view.rs`) with
  its last write carried: `unit_masks & ~0x100`, the AUTO EXPLORE mark. The sim's own callers still leave that
  mark, because with the clear the 2017 sample parts on 12663 (`docs/RECGAME.md` §19.1, 4973a). Without it a
  halted Scout explored on: (43761, 15604) to (45186, 16873) in 60 frames, and now stays.
- **`resign`**: `process_resign@009438c0` is `Player::resign(play, 0)`. The pump calls `Sim::resign` on the slot's
  leader. No key or button of the client mints it; a `--drive` line does since item 5492 (`drive.rs`).
- **No file on disk carries either.** All 679 `.rcx` under `~/ron-golden/recordings` (623), `~/ron-data` (55) and
  the install (1) were decoded. None holds a `halt`, a `resign`, or any kind of §110.3's table but `chat` and
  `pause`, which were skipped before and still are. So mapping these kinds moves no recorded game.

### 110.3 The kinds, counted by their effect (item 5498)

`driven::effects::every_minted_kind_is_asked_for_its_effect` derives the list. It reads the client's sources from
`main.rs` down its `mod` lines, cuts what `#[cfg(test)]` covers, and takes each `Command::X` that is constructed and
not matched on. A kind with no case fails it, so a key that mints a new kind joins by itself. Each case is one package
on the harness game (three seats, slot 1 at war), and the case acts when three things hold: `is_input` keeps it,
`Applied` skips nothing, and the simulation parts from two twins. One twin takes the `group` alone. The other has that
group pushed with nothing behind it, because every entry pushes first and a push is no effect.

| pump | kinds every case of which acts | cases that act |
|---|---|---|
| as item 5498 found it | **34 of 47** | 35 of 56 |
| with `leader_options`, the 49th (§110.7) | **45 of 49** | 55 of 59 |
| with item 5520's Silo (§110.7) | **45 of 49** | 56 of 60 |

| built | entry |
|---|---|
| `patrol` | `input::group_patrol` |
| `form` | `input::group_form`, a button's formation and the cycle's −1 |
| `alarm` | `group_alarm` on buildings, `group_alarm_peasant` on units |
| `recall` | `group_recall` on buildings, `group_recall_units` on units |
| `flight` | `group_launch_flight` on buildings with the order's shift, ctrl and alt; `group_flight` on units |
| `launch_patrol` | on buildings, the order's queue and its shift each its own (the airstrike's pick writes shift 0 whatever the queue, §80.9) |
| `attack_ground` | `group_attack_ground`, any group of units' (a plane leader's alone until item 5499); `building_attack_ground` on buildings (item 5520) |
| `trade` | `group_trade` (item 5499) |

Which arm a group takes is its first kept object's kind (`led_by_a_building`, `Group::add@00714350`'s gate).

The cases that act on nothing are the test's `DROPPED`, each with its reason, four of the nine item 5498 left:

| case | what it lacks |
|---|---|
| `pause`, `speed_up`, `speed_down` | nothing: the window's own clock |
| `chat` | a cheat's effect, `ConsoleWin::run_cmd`'s |

The queue's `transport` is not minted: the button mints `set_transport` (§32.14). `eject_all`, `scramble` and
`stop_spell` are not minted and not mapped; `group_stop_spell` issues one command a member, the key's whole loop, where
the pump wants one.

### 110.4 What is not established

- That a kind acts on every selection a person can make. A case is one kind on one selection, and a kind counts when
  every case it has acts. A flight home, a missile's orders, and a mixed group have none.
- That the effect is the original's. The lister asks whether the simulation moved. What each entry does is its own
  document's (`docs/ORDERS.md` §27; `docs/GOLDEN.md` §22, §25, §42, §49, §158, §159, §163), and no playback carries a client's.
- ~~A Silo's `attack_ground` (option 34 on a building).~~ Built, §110.7 (item 5520).
- **A Catapult's walk into range** (§110.5): one reading, run in ours alone. run1029's point is in range.
- The scan sees a `Command` built in `rondata` only in the body of a `pub fn` that answers one and that the client
  calls by name (§110.7), and none under a renamed import.
- `Player::resign`'s `flags | 0x40`, its message and its sound; a `resign` naming another slot than its issuer's.
- The original has not played a client's `halt`: no playback carries one.

### 110.5 Four of the five the simulation dropped (item 5499)

Read at the address, and each red on the lister's own case first.
**Two of the four have a record of the original's on disk**, run1029 and run1060.

| order | predicate, at the address | built | backed by |
|---|---|---|---|
| `flight`, a plane on patrol | `Group::action_flight@006fb260`: `is_air` of the member's order (`STRAFE`, `AIR_PATROL`, `AIR_ATTACK_GROUND`). A missile then takes nothing; another plane's "inside" is that order's home, and a strike needs one | `Sim::group_action_flight` | a reading |
| `unitmask(0x200000)` | `Group::action_unitmask@006fcb90`: the toggle of the AUTO EXPLORE mask, every live member, planes too, and the bit alone | `Sim::group_action_unitmask`, `Unit::repeat_toggled` | a reading |
| `attack_ground`, ground units | `Group::action_attack_ground@00704520` (`attack_ground_view.rs`), then `Unit::do_attack_ground@005f1410`'s `attack_unit 0` arm | `Sim::group_action_attack_ground` | **run1029**, the range arm; the walk is a reading |
| `trade` | `Group::action_trade@00701cc0` (`trade_view.rs`), then `Unit::add_trade_order@005e4dc0` | `Sim::group_action_trade` | **run1060** |

- **The air repeat's bit on a plane has no reader in the simulation.** `has_repeat_air` (vslot `+0xf0`) is asked of the
  *host* by `Object::do_launch@0064f3b0` and `Unit::land_plane@005e9950`, and of a group by the button. So on a plane it
  is the `unit_masks` word the checksum walks and the button's light, and on a Carrier it waits for the Carrier's launch.
  `Unit::init` sets it on a type that carries `AIR`, and the crate keeps the difference from that.
- **A person's ground attack never ends itself.** `attack_unit` 0 is not counted down, so the order fires at each reload
  until it is replaced. `fight`'s own order (2, then 1) is what ends.
- **Out of range it walks** (`5f1523`..`5f16ed`): the ring round the point is the unit's distance less its `big_radius`,
  brought inside its range (`min × 0xc0 + 0x90`, `max × 0xc0 − 0x30`); the first bearing is the far side of the facing
  (`add eax, 0x80000000`, `5f167d`); a spot itself in range takes a `MOVE_TO` at `QUEUE_FIRST` over the order, and none
  kills it. A point on the land of a player at peace kills it too.
- **Only a caravan is ever sent to trade.** The head asks `is_trade` of the building, `is(0x19e, 0)`, the City's lineage,
  so a Dock is refused before the walk's sea arm can be reached.
- ~~The Carrier's launch is not built (5499a).~~ Built, §110.6.

### 110.6 The Carrier's launch is a deck animation, and run1066 holds it whole (item 5508, the first act)

*Item 5508, 2026-12-22, read at the address and diffed against run1066's dump. A unit host's `do_launch` puts nothing
out. **Built by item 5515 the same day**, below.*

**run1066 (`docs/GOLDEN.md` §147) flies `0/15`, a Jet Fighter Bomber (309), off the Carrier `0/14` (351).** What stood there before
it was built is item 5520's journal.

The mechanism, in the order it runs:

- **`Unit::work@0060d180`** calls `Object::do_launch` on a unit that holds something (`+0x28`), rides nothing (`+0x82`) and
  `can_carry(AIR)`, ahead of `do_job`.
- **`Object::do_launch@0064f3b0` on a unit does not call `come_out`**: `64f7d6` asks its own vslot `+0x18` (1 on a `Unit`,
  0 on a `Build`) and `64f7db` jumps past the call. The plane joins `launching` and `launch_frames` is zeroed. The next
  call past the wait does the same again (0 on 848), the plane being in the list already.
- **`Guy::execute_events@005d99c0`**, a figure whose type is of domain 1 and `is(0x15f, 0)`: with `+0x5c`
  (`trench_angle`, reused) clear of `0xc0000000` and `launching` not empty, it is set to `0x40000000` for one plane and
  `0xc0000000` for more. While set it counts 1 a frame, and the package carries animation 11 (`CHAR_ATTACK1`), or 12 when
  bit 31 is set, at that time. Past the animation's `get_game_frames` it is 0. The figure's own animation does not change.
- **`GraphicEvents::execute_game_events@008e48e0`, event kind 5**, is `unit_graphics.xml`'s `<PLANERELEASE>`: `starttime` /
  67, so 2031 is 30 (`CHAR_ATTACK1` and `2`, node 1) and 2631 is 39 (`CHAR_ATTACK2`, node 0, `angle` 330).
  `launching`'s first is dropped when it is gone, else it takes `Unit::come_out(0)`, leaves the list, and is put at the
  carrier's figure plus `get_position`'s node vector (`set_new_location(·, ·, 1, 1)`, the figure's `z` with it). It is turned to
  the event's angle plus the carrier's facing, and `last_pitch` takes the pitch, which is zeroed. The clock
  reads 1 on block 832 and 30 on block 861, the block the plane is out on.
- **A patrol homed on a unit holds its points relative to it.** `Unit::add_air_patrol_order@005e4350` subtracts the
  home's point when the home answers vslot `+8` (`flags & 1` on a unit, 0 on a building): (3840, 8448) − (1272, 7224) is
  (2568, 1224). `Unit::do_air_patrol@005ea620` adds it back each frame, and `Unit::close@0060ee50` makes the points
  absolute when the carrier goes.
- **Going home**: `Unit::check_fuel@005e9be0` aims at a unit's own point with no `0xc0`, along its facing (`+0x50`)
  and not by the map's half, and flies straight at the point when the carrier stands in the map's outer ring
  of cells. Its re-home walks the owner's units after its buildings. The landing is `Unit::do_spec_anim@005e5880`'s kind
  0, whose host is a building or `is(0x15f)`.

**What is built (item 5515).** `AirPatrolOrder`, `StrafeOrder` and `AirAttackGroundOrder` name a home that is a building or
a unit; `air/deck.rs` is the launch, `air/carrier_queue.rs` what a Carrier carries; `launch_patrol` on a group of units
walks each member's planes, so the lister's Carrier case acts.

The value diff, block by block, is item 5515's journal and item 5520's.

The widening ends on 885, its firsts 111 to 92, and one of them is the plane's: `cruising_alt` on 882, ours 1500 and
theirs 1400, a roll of a random stream already parted. `0/5` parts on 850 and the Dock Carrier `0/16` holds seven planes on
828 that ours does not make, and neither is this mechanism's. Past it a test holds what the patrol says, not when it is laid.

`can_carry@006483c0` on a Carrier, a reading: the Fighter-Bomber line (`0x134`) alone lands there and lands nowhere
else, its own plane always and another under `num_aircraft_limit`.

**What is not established.**

- **Readings alone**: the re-home on a Carrier, the approach along its heading, the outer ring, the landing, the two-plane
  launch, and `Unit::close`'s points made absolute. Each has a test of ours and no dump.

- **The deck node's vector at any facing but one**: (+256, +158), `z` 135, at 120° (`0x55555555`), animation 11, node 1.
  Ours turns that one point rigidly with the figure. The second node of the two-plane launch (animation 12, node 0) has
  no row, and its plane stands on the figure.
  `get_position.py` cannot give it from run1579's packet, whose pieces 858 to 861 answer an error; 859 is the Carrier.
  It wants a packet of a game with a Carrier, and no capture runs while the stall stands (`docs/ORACLE.md`).
- The two-plane launch (animation 12) and a landing on a carrier: run1066 has neither by 1300.
- **A Carrier struck** (`Object::attempt_launch@00643a10` on a unit) is not built: run1066's `0/16`, wounded on 968,
  holds seven planes in `launching` on 978. Nor is a strike off a selected Carrier (`action_launch_flight`), nor a
  flight home that names one.
- Whether a computer's Carrier sorties: `do_launch`'s computer arm asks the host only whether it is a silo. No game was walked for it.

### 110.7 The seams the readers of 2026-12-21 named (item 5516)

One reading each, no record behind any.

- **A trade's end, near or far, is open or not named**, else no order (`process_trade@00948b20:54`): `input::group_trade`.
- **A strike on a non-ally** (`action_flight`, `6fbe61`) and **`can_attack_ground@0061db20`** ask `Game::war_allowed`. The
  second lays no order before it and kills a standing one. Off a base it exempts nobody (5528).
- **`leader_options` is the 49th kind**: `rondata::prefs` builds it, where the scan did not look. The fresh profile's
  changes nothing, so the case is another's. `Sim::process_leader_options` pushes what changed (`@009441d0`).
- **A route or a ground attack behind an inserted order is laid again** (`finish_insert@0070e620`, `0xf`, `0x17`).

Not established: a refused strike's feedback; a far end that is open and no city.

**A Silo's `attack_ground`** (item 5520).

The hand-off, `Group::action_attack_ground@00704520`, after its head (the clamp, and the cell's owner at peace, which ends the
call for a group of any kind):

- A group of buildings (`+0x49`), or one whose leader `can_carry(AIR)`: each member with `flags & 1` is walked down its
  `inside_down` chain into a stack group (`Group::add(o, who, 0, 0)`, 128 at most). No type is tested: an Airbase's planes go too.
- The group itself is cleared (`Group::clear(−1)`) and takes the stack's members (`704936`), so **the pushed slot holds the
  missiles from then on, not the Silo**. An empty stack leaves it empty.
- Then `action_air_attack_ground(x, y, queue)` on it.

`Group::action_air_attack_ground@00703d80`, each member in the list's order:

| step | at | rule |
|---|---|---|
| 1 | `703ebb` | a unit of domain 2 that is no helicopter |
| 2 | `703f14` | a missile whose host's `launching` holds it is passed over |
| 3 | `703fd5` | busy: passed over |
| 4 | `704010` | with a member of the Nuclear Missile's line (`is(0x13b, 0)`) in the group, only that line is asked |
| 5 | `70404e` | once a missile has been sent, no later member is asked, **a plane included** |
| 6 | `704058` | the home: a front air order's, else `get_inside`; none, nothing |
| 7 | `704180` | a missile alone: `Game::war_allowed`, whoever owns the point |
| 8 | `7041ae` | the owner: the cell's; on an ocean cell the first of `move_x/y[1..=120]` (11 × 11) that is on the map, no ocean and owned; none, −1 |
| 9 | `704294` | an owner other than the sender that `has_preq(MISSILE_DEFENSE_BONUS)`, the Missile Shield: refused |
| 10 | `704307` | an owner other than the sender at peace with it: refused |
| 11 | `70436a` | `vector_dist(home − point) <= mana × get_speed(its own point, 1)`, no `mana_burn` in it: else refused |
| 12 | `704494` | `add_air_attack_ground_order(point, home, queue, 1)`; a missile sets step 5's word |

A refused missile does not set step 5's word, so the next is asked. The launch is `Object::do_launch`'s own, as after a strike.
No `can_nuke` is asked here. The refill's `const` 1 skips `Group::add`'s prune, so the missiles, whose `+0x80` names no slot,
stay for the call and leave at the slot's next `normalize`.

Built as `Sim::group_action_attack_ground_buildings`; a Carrier's planes go by the same hand-off.

Not established for it: each arm is one reading; the Space Program's range is not in `Sim::unit_mana` (5520a); a refusal's words (5516b).

## 111. The end window's whole keys, and the focus a console's key clears (item 5492, `docs/CLIENT_FIDELITY.md` F38)

*Item 5492, 2026-12-21. The ledger's two A-16 rows on F38 (reader C's C2 and C3), run on the packet and built. View
Playback is enabled as a new profile has it, and a drive can end a game. F38's state is the pass's to move
(DECISIONS 206 §3).*

### 111.1 What the original does, read

- **A capture's key clears the focus.** `Window::get_key_window@00a4f5b0` with `key_capture` set returns the focus
  only when it is the capture's descendant. The end window's button is not the console's, so the function writes
  `focus = 0` and returns the console. With no capture, a modal window and no focus, it returns the modal window.
- **Nothing sets it again.** `Window::hide@00a54780` passes the focus on only when the hidden window or its
  descendant has it. `Window::key_click_event@00a509d0` walks Tab only when `has_focus(this)`, and the end window
  itself has none. So after the console shuts, Space and Tab do nothing for the rest of the window. Enter and
  Escape still reach `EndGameWin::on_key_click`.
- **Keys are whole.** `SysMessageHandler::OnKey@00549450` ORs `0x10000`, `0x20000` and `0x40000` onto the virtual
  key for shift, ctrl and alt. `Button::on_key_click@00525400` compares `0x20`, `key_click_event` compares `9` and
  `0x10009`, and `EndGameWin::on_key_click` compares `0xd` and `0x1b`. The ledger's row names Space and Tab. Enter
  and Escape are the same comparison, and ours took them under any modifier too.
- **`record_games` is on in a new profile.** `EndGameWin::update_visibility` enables View Playback under
  `prefs & 0x1000000`, and `rondata::prefs::DEFAULT_PREFS`, `0x1f2e5055`, has that bit. It is also disabled under
  `semaphore[2] & 10` or `(semaphore[0] & 0x44) == 4`, which ours does not read.

### 111.2 The run: `tools/recomp/end_focus.py`, 23 rows more

The same command as §108.2's, to `~/ron-data/end-focus/run1164-whole.tsv`, exited 0 with 68 rows. The first 45 are
§108.2's, unchanged. The new rows run under the new profile's enabled set. Thirteen are whole keys on the opened
window. Ten have the console's line holding the keys as the window opens: `key_capture` is
`MiscAccess::console_win`, shown, poked before `set_modal(2)` runs. `ConsoleWin`'s handlers and `hide` and
`Window::hide` run whole; the game's own `Console::on_key_down` and `on_key_click` are answered 1. The pin:

    xxx=x xxx=x xxx=x xxx=x xxx=x xxx=x xsss=s xxx=x xxx=x xxx=x xxx=x xxx=x xxx=x
    x--=0 x---=0 x---=0 x--=0 x---=0 x--=q x--=x x--=0 x---=0 x-----=0

The first line, each then a bare Space: shift, ctrl and alt Space; ctrl, alt and ctrl shift Tab; Tab then ctrl Tab;
shift, ctrl and alt Enter; shift, ctrl and alt Escape. The second line, the console first: Escape Space; Escape Tab
Space; Escape shift Tab Space; Escape then shift Space; Escape ctrl Tab Space; Escape Enter; Escape Escape; `~`
Space; F1 Escape Space; Escape F1 Tab Tab Space.

**The value diff, ours as found.** `driven::endwin`'s test stands 38 rows through the app's own routing: these 23,
and §108.2's fifteen under the same enabled set. **27 of 38 parted**: all ten console rows (Escape Space: ours
`xxx=x`, the original's `x--=0`), all thirteen whole keys (shift Space: ours `xx=x`, the original's `xxx=x`; shift
Enter: ours left the game, `xx=q`), and the four that walk Tab over View Playback (Tab Tab Space: ours `xsqq=q`, the
original's `xspp=p`).

### 111.3 What is built

- `endwin.rs`: `EndWin::captured_key` clears the focus, and Tab walks only from a focus. `EndKey::of` takes the
  whole virtual key. `RECORD_GAMES` is the profile's bit, and `EndWin::watch` reads the client's own
  `Input::prefs` as the window opens, so View Playback is enabled and a stop of Tab's walk.
- `main.rs`, `App::key`: a key delivered while the console's line is open over the end window clears the focus
  before the console has it. The window's own keys are composed by `wholekey::whole`.
- **View Playback is enabled and does nothing yet.** Its press prints `END refused View Playback` and the window
  stays (`Act::NoViewer`). What it does is F40's, item 5497.
- `driven::endwin::the_console_s_line_keeps_the_keys_over_the_end_window` no longer skips Enter on the console,
  which item 5470 built: the row's capture is compared as the other rows' are.

### 111.4 A drive ends a game: `resign`

`resign` (§78.1) issues the seat's player's `resign` order as a key's order is issued (`App::issue_minted`), so the
recording carries it and the turn pump hands it to `Sim::resign` (§110), which is `Leader::defeat` and its
`check_victory`. No flag is set by hand, and the end window opens by its own watch once a frame has stepped. **Ours,
not the original's**: no key or button of the client mints a resignation yet. The line is refused on the page.
`where` names the window's four buttons and the focused one. `tools/drives/end-window.drive` is the pass's: the
window as it opens, Tab's walk, ctrl keys doing nothing, the refused press, and the map examined, six stills.

### 111.5 The three questions (DECISIONS 201 §5)

1. **What in the cell is a reading?** What §108.4 lists: the window's children and their order, and that no caller
   sets the `default_focus`. Also the release loop and the hides of `exec`, and the character each whole key
   carries: the run gives each the bare key's.
2. **Which of ours' windows, arms or forms inside the question does no comparison run?** A press that moves the
   focus (`Button::on_left_down`). The focus box, which ours does not draw. A letter or Enter typed to the console
   and then the window's keys: in ours each clears the focus by the same line, and the original's arms allocate, so
   no row runs them. A key let go, or a modifier pressed alone, under the console: each asks `get_key_window` in
   the original and clears the focus; ours clears on the press of a key alone. The console shuts only on a key, so
   the focus is already clear when it does.
3. **What was cut, and which row took it?** Game Stats' and View Playback's acts (F40, item 5497 the second).

### 111.6 What is not established

- The window's title: the original's is the defeat's for any defeated console leader, and ours says GAME OVER to
  one who resigned (one reading of `EndGameWin::exec@0083bcc0`; the journal's 5492a).
- Whether a mouse press on a button takes the focus (item 5475's 5475a).
- What `semaphore[2] & 10` and `(semaphore[0] & 0x44) == 4` are over ours' own games: ours enables View Playback on
  the profile's bit alone.
- Whether Windows gives ctrl Tab, alt Space or alt Enter a character, or keeps the key for itself. Each row holds
  either way: the window does nothing with the key.

## 112. The box's one cull, its traders, and shift, ctrl and alt (items 5493 and 5501, `docs/CLIENT_FIDELITY.md` F06)

*2026-12-21. Item 5493 read it, ran the original and pinned ours' red, 311 of 992 rows on run1992 and 49 of 80 on run1164
(`BOX_MODS_AGREED`); **item 5501 built it, 992 of 992 and 80 of 80** (§112.7). No capture was taken.*

### 112.1 What the original does, read

`Console::on_left_up@007cde90`, from the listing where the decompile reuses a local.

- **The three keys**, read once ahead of the walk: `ctrl_key@00481000` into `[ebp-0x14]` (`7ce2d7`),
  `shift_key@0046f860` into `esi` and `[ebp+0xc]` (`7ce2df`), `alt_key@00481020` into `[ebp-0x10]` (`7ce2e9`). So the
  decompile's `local_18` is ctrl, `param_2` shift and `local_14` alt.
- **Shift keeps the group** (`7ce342`). Without it `SelectGroup::clear@00717270` runs, whatever ctrl and alt are.
- **The kinds walked** (`7ce362`–`7ce3e2`): 0 the units, 1 the buildings, 2 the walls. An empty group walks 0 to 2, a kept
  group of units 0 alone, a kept group of buildings 1 and 2. At kind 1 the walk ends when the group holds units (`7ce3f0`).
- **The slots**, `who + i & 7` in each kind: one whose leader is in use (`leader_flags & 1`) and, once the group holds a
  member, only the group's own (`+0x4a`). The test is asked at each slot, so the first slot to add fills the group.
- **One cull, after the whole walk** (`7ce5f6`). Shift alone skips it. It never returns to another slot or to the
  buildings; an emptied group goes on to the item and good walks when no key is held.
- **The mode**, from the keys and four counts of the whole group (`7ce60a`–`7ce70a`):

| ctrl | alt | shift | mode | a unit stays when |
|---|---|---|---|---|
| | | | 5, 0 or 1 | see below |
| ctrl | | | 0 (1 with the profile's `0x200000` clear) | always (mode 0) |
| ctrl | | shift | 5 | it is a worker, or a transport whose first unit aboard is one |
| | alt | | 2 | it is no civilian, not siege, and has an attack |
| | alt | shift | 4 | its type's domain (`+0x218`) is 2, the air |
| ctrl | alt | | 3 | it is siege |
| ctrl | alt | shift | 6 | it is a transport (`unit_flags & 0x10`) |

  With no key and the profile's bit set, `num − (COUNT_TYPE 0x13d + COUNT_TYPE 0x3d + COUNT_TRADE)` is compared with
  `COUNT_WORKERS(1)`: equal gives mode 5 with a worker in and 0 with none; unequal gives mode 1, the civilians go. With
  the bit clear the mode is 0.
- **A civilian** (modes 1 and 2) is a caravan (`UnitTypeData::is_caravan@00470420`, `unit_flags2 & 8`), a worker
  (`ObjectData::is_worker@0046fa10`), a merchant (`UnitData::is_merchant@0046d370`), or `is(0x13e)` or `is(0x13d)`.
- **The counts** (`GroupData::count@00711720`): `COUNT_TRADE` a caravan or `is(0x13e)`; `COUNT_TYPE` by `is`;
  `COUNT_WORKERS(1)` a worker, and once more a transport whose `inside_down` is one. `is` is not strict
  (`ObjectTypeData::is@0065f7d0`: the type, or its `is_list`): on run1992 the Dutch Merchant `0x3e` lists `0x3d`, so it
  counts as one. The sim's `TechTree::is` is its twin.
- **Siege** is the type's `+0x10c` (`UnitTypeData::is_siege@00470460`), **the attack** the unit's `+0x120`
  (`UnitData::attack@006103c0`, zero only where the base is).
- **The buildings are never culled** (vslot `+8` at `7ce78b`), under any key.
- **A removal takes the whole squad** (`SelectGroup::kill@00716a50`: up to the captain, then down `o_down`). The loop runs
  from the last member down and reads the list as it shrinks; it re-reads members it has judged and skips none.

### 112.2 The oracle: `box_walk.py --cases`

`tools/recomp/box_walk.py` takes a file of rows (the seat, the keys held, the group held, the box) and answers
`GetKeyState` by the row. `--live` clears the packet's playback bit, and `--on-screen` sets the buildings' on-screen
byte for boxes off the packet's own view. It now holds one machine a process and undoes each run's writes: 3,010 boxes in
9 s, where one box took 2.8 s through `step4.py`. The committed tables are the tool's own prints: the three older ones
were run again, and every row of each is the row that stood.

- **run1992's packet** (frame 6909, map 18, row 41's file of the eleventh battery, which ours replays): 992 rows from
  seats 0, 1 and 2, with Citizens, Caravans and Merchants, the Dutch `0x3c` and `0x3e`, Fishermen, Merchant Fleets and
  transports with units aboard, siege, and groups held (`crates/client/src/box_mods_run1992.tsv`).
- **run1164's packet**: 80 rows over its aircraft, for mode 4 (`box_mods_run1164.tsv`).

**The reading against the original's own answers.** A box under shift with nothing held skips the cull, so its row is the
group before it. §112.1's modes, applied to that group from the packet's own types, give the original's answer on
**904 of 904** rows of run1992 and run1164 under the other seven combinations, the 204 with a group held among them; and
shift keeps the held group, its slot and its kind on 68 of 68. The script is `~/Library/Caches/attrition/gates/item-5493/rule.py`, run once, exit 0.

### 112.3 The value diff, before the build

Rows where ours leaves the original's group, members and order:

| keys | run1992 | with a group held | run1164 |
|---|---|---|---|
| none | 65 of 90 | | 10 of 10 |
| ctrl | 55 of 90 | | 8 of 10 |
| alt | 36 of 90 | | 6 of 10 |
| ctrl alt | 17 of 90 | | 4 of 10 |
| shift | 55 of 90 | 4 of 68 | 8 of 10 |
| shift ctrl | 28 of 90 | 2 of 68 | 5 of 10 |
| shift alt | 17 of 90 | 7 of 68 | 4 of 10 |
| shift ctrl alt | 18 of 90 | 7 of 68 | 4 of 10 |

The 25 rows with no key that part are A-16's first two rows and nothing else:

| the box (run1992) | the original | ours |
|---|---|---|
| seat 0, (640, 360)–(900, 640): four Citizens, two Caravans | the Citizens `0/1,17,19,21` | the Caravans |
| seat 0, (600, 150)–(960, 450): two Caravans, two Merchants | all four | the Caravans |
| seat 1, (2250, −2230)–(2450, −1600): the Fleet `1/185` beside a building | the Fleet | the building |
| seat 2, (4862, −305)–(5022, −145): a Dutch Merchant alone | the Merchant | nothing |

### 112.4 What the build owed (built, §112.7)

All in `crates/client/src/input.rs`; `Sim` needs no new door (`TechTree::is`, `Sim::attack_of`, `Sim::cargo_chain` and
the type's `cols` are public).

1. `View::boxed_seen` ends at the group before the cull: its last block (the counts and `keep`) goes.
2. The drag walks §112.1's kinds and slots into one group, which starts as the held one under shift. An added squad is
   put in by type order among those held, and a member already in is not added again.
3. One cull after the walk, by the table above, a squad at a time; `prefs & 0x200000` read off `Input::prefs`.
4. The item and good walks as they stand. Under shift `good` and `item` are cleared only by an add or by an emptied
   group, since `SelectGroup::clear` does not run.
5. `BOX_MODS_AGREED` to `[(992, 992), (80, 80)]`, the four older pins unmoved, then A-16's three rows struck.

Still with it, the tests' inputs that are not the window's (`gates/pass-1229-reader-d.md`, D5): the window's `reveal` is
its fog's and false in a lobby with fog, the tests' always true; the tests' unit volumes are a copy of `World`'s loader;
their building keys come off the seat's scene, the window's off `scene(None)`; the profile's bit is hard-coded on. The
window has loaded the good and item volumes since that report.

### 112.5 run2538's 256 stopped boxes are the seat switch

With `--live` all 3,010 boxes of §103's grids run on run2538's packet. The 2,754 that ran before give the same rows. The
256 give another seat's group: slot 0's on 152, slot 6's on 94, slot 2's on 10, each from a seat that is not the
group's. So what stopped them is `SelectGroup::add@00716c10`'s switch of the console's seat under the playback bit
(`semaphore[0] & 0x10`), A-16's fourth row, which item 5497 holds. The fetch at `7beae394` is on that path; where in it
is not read.

### 112.6 What is not established

- ~~**`is_force_construction`**: read, and held by one building's 12 boxes; not built (5501a, §112.7).~~ Built, §112.8.
- ~~Mode 5's transport arm and `COUNT_WORKERS`'s second count: no transport on either packet carries a worker.~~ Run
  with a Citizen poked aboard, §112.8.
- ~~Mode 1 under ctrl, and the no-key box with the profile's `0x200000` clear~~: run with the bit poked clear, §112.7.
- A box that takes a wall (kind 2), and a unit entering or leaving a building, which `SelectGroup::add` refuses.
- The item and good walks after a cull that emptied the group: the rows stop at `0x7cea13`, before them.
- `SelectGroup::add`'s refusal at `0x80` members, and a cull that empties a held group: no row reaches either.
- **The boxes off the view.** `--on-screen` stands for a camera that sees them; ours asks no such byte (§105.3).

### 112.7 Built (item 5501)

`View::boxed` (`crates/client/src/input.rs`) is the walk of §112.1 into one group and `View::cull` its one cull;
`View::boxed_seen` and `boxed_buildings_seen` now only say which objects of a slot the box is around, and `View::squad`
is the squad both the add and the removal take. The filter bit is `Input::prefs`'. The good, the item and the group's
owner byte are cleared where the original's `add` or `clear` runs, so a shift box that adds nothing leaves them.

| rows | before | now |
|---|---|---|
| run1992, the eight combinations, with and without a group held | 311 of 992 | 992 of 992 |
| run1164's aircraft, the eight | 49 of 80 | 80 of 80 |
| run1992 with `prefs & 0x200000` poked clear, no key and ctrl (`box_unfiltered_run1992.tsv`) | not run | 180 of 180 |
| run1164's two grids with the reveal poked off (`box_walk_fog_run1164.tsv`) | not run | 3,010 of 3,010 |
| run2538's, the group, the item and the good, the reveal off (`box_walk_fog_run2538.tsv`) | not run | **2,998 of 3,010** |

- **The filter bit clear** moves 73 of the 180 rows: no key keeps everything and ctrl drops the civilians.
- **The reveal off** (`box_walk.py --fog`, `semaphore[0] & 0x42` cleared) is a lobby's game with fog, where the walk asks
  `is_seen` of what is not the seat's. Seat 1 loses 11 of its 104 boxes over slot 0. Ours fed the reveal there leaves
  2,985 of 3,010. On the cases' 1,072 rows the reveal moves nothing. On run2538 the original
  takes none of the 78 items and 16 goods it takes under the reveal, and ours takes none (5462b; no unseen good or item
  that a seat does see has been boxed).
- **The 12 boxes that parted were one building's, by an arm ours had not** (parked 5501a; built, §112.8). `6/2005`'s point, `z` and piece
  are equal on both sides, and slot 0 has seen it (`ever_seen` `0x41`) but never finished (`ever_seen_completed` `0x50`).
  `WallOut::is_force_construction@0063e220` then answers 1, and the walk uses the construction piece's volume, centre 25
  over the ground, where ours uses the finished piece's: the original takes it on 9 boxes ours leaves, and leaves 3 ours
  takes. With that volume put in by hand ours agrees on 3,010 of 3,010 (the test's second half). The arm answers 0 under
  the reveal, for a building the seat sees now (vslot `+0x17c`) or has seen finished. The same function stands in the
  press's score (`WallOut::distance_to_bounding_volume@0063dab0`) and in the drawing (`WallOut::draw@00641930`).
- **Which rows are the add's and not the cull's**: 904 of the 1,072 are §112.2's culled ones; the other 168 are shift
  alone, 100 with nothing held and 68 with a group, and they rest on the walk, the add's order and the kept kind.
- **The tests' inputs are the window's now**: the unit volumes come from `World`'s own loader (`world::unit_volumes`),
  the box tests' building keys off `scene(None)` as `World::placed_buildings` takes them, and the reveal is run both ways.

Two arms have no counterpart: a slot's leader in use (every slot the sim carries is seated) and kind 2, the walls.
Without a walk at hand (a scene built by hand) the cull judges by the type's index alone.

### 112.8 A building the seat takes for a site, built (item 5503)

*2026-12-22. run2538's fog table **2,998 → 3,010 of 3,010**. No capture; three tables of the original's own answers.*

**The rule.** `WallOut::is_force_construction@0063e220` answers 1, and the finished building is boxed and scored as a
construction site, when none of these holds for the console's seat:

1. it is seen now, `BuildData::is_now_seen@0062e130`: the seat's bit in `visible` (`+0x40`) or, for another's building,
   in `infiltrated` (`+0x3a`), and then `WallData::is_now_seen@00642ca0`: the owner; never an unstarted one whose owner
   is not in the seat's ally mask; `reveal_map` 3; **a person's city centre in a game that is not multiplayer**
   (`flags & 0x20`, `semaphore[0] & 4` clear, the owner's `leader_flags & 4`); the half-cell's current fog;
2. the seat's side has seen it finished: `ever_seen_completed` (`+0x63`) under the stored ally mask (`+0x6929`);
3. the display reveal, `semaphore[0] & 0x42`;
4. the seat is an observer (its `flags & 0x100` or `& 0xd0`) outside a tournament.

**The piece** is `GraphicPieces::get_construct_gpiece@00907840`'s, one scaffold a building: by the type (9 the water
domain, 10 the Senate's lineage), else by the finished piece's size. How far the seat saw it built is not asked.

**Ours.** `Sim::build_is_now_seen` and `Sim::is_force_construction` hold 1, 2 and 4 (`None`, the observer), and the
scene carries the answer (`BuildingScene::site`). The reveal is the client's: `Keys::of` (`input.rs`) is the one place a
building's volume is chosen, for the box, the left click, the trader's search and `find_target`. The slot is
`BuildLook::construct_slot`, on every placed building. It has no exception for the farm, whose unfinished one had no
key before and was picked by its anchor.

| the original's answers | ours | with the arm off |
|---|---|---|
| the box in fog, run2538 (`box_walk_fog_run2538.tsv`) | 3,010 of 3,010 | 2,998 |
| the function on every building, seat and exit, run2538 (`force_site.py`) | 3,712 of 3,712 | 2,642; 2,964 on the fog alone |
| the same, run1992 | 3,456 of 3,456 | |
| the construction slot, run2538 and run1992 | 464 of 464, 432 of 432 | |
| the click in fog around `6/2005` (`force_site.py --press`) | 886 of 888 | 642 |
| its score at those pixels, within 5 units | 168 of 169 | 7 |
| the box over a transport, a Citizen poked aboard, run1992 (`box_walk.py --aboard 0x32`) | 68 of 68 | 46 |

- `force_site.py` runs eight cases a row: the packet as it stands, and `ever_seen_completed` cleared with one more word
  for each exit. A door that asked the fog alone would take an infiltrated building for a site.
- **The value diff**, `6/2005` from seat 0 at (1540, 980): the original 81.38 on the site's box, ours 85.26; the
  finished piece's score there is 353.70 on the original.
- **The two pixels that part**: (1640, 1010), 484.63 on the original, a miss in ours at the box's radius; and
  (1480, 840), `0/2001` on the original, the unit `0/2` in ours.
- **The scores stand up to 4.5 units off, and the finished piece's do too** on the same pixels, growing down the screen.
  So it is ours' line of sight and not the site's box (parked 5503b).

**Not established.** The four readers that draw are not built (parked 5503a). The observer inside a tournament, and the
centre arm in a multiplayer game: this crate carries neither bit. The game's walls (`o` 3000 on) were not run.

## 113. The keys that need no new window, run on the packet and built (items 5491 and 5506, `docs/PLAY.md` P21)

*Item 5491, 2026-12-21, the first act. The thirteen panel keys' reach and arm were run on run1164's packet, and ours is
counted against them as found, 90 of 155. **Item 5506 built them: `PANEL_AGREED` 155 of 155, P21 310 of 360** (§113.4).*

### 113.1 The sixteen entries

| entry | key | kind | option | what the press does |
|---|---|---|---|---|
| 85 | ctrl alt T | −1 | 3275, no `OptionIndex` | nothing: `exec_keymap`'s empty arm |
| 143, 144 | keypad 3, keypad 9: no press reaches either (§113.6) | −1 | 148, 149 | the zoom step of 141 and 142 |
| 148 | ctrl Delete | −1 | 16 | mints `disband(1)` |
| 150 | T | −6 | 14 | mints `set_transport` |
| 151 | ctrl E | −3 | 33 | mints `unitmask(0x100, −1)` |
| 158 | H | −3 | 25 | mints `halt` |
| 274, 275 | Y, Z | 414 | 29, 28 | mints `alarm`, one arm for both |
| 393 | alt Z | 50 | 27 | mints `alarm` |
| 149 | G | −6 | 26 | arms a pick |
| 154, 155 | M, A | −3, −6 | 9, 10 | arms a pick |
| 191 | R | −2 | 51 | arms a pick |
| 276 | E | 414 | 279 | opens the city's name in a popup |
| 387 | B | 50 | 0 | opens the build menu's economic page |

So of the thirteen, seven mint at the press, four arm a pick whose next press mints, and two move the window alone.

### 113.2 The run

`tools/recomp/panel_keys.py` runs two probes on 16 selections of run1164's packet (frame 4528), 416 runs, every one an
answer: `KeyMap::lookup@007d4780(0, key, 0)`, and `Options::exec@0072c4b0(option, −1, 0)` with the panel empty. The
packet holds no cursor library and no message font, so those two calls are a `ret`, and a popup is stopped at its init.
The table is `input::tests::PANEL_ROWS`. **Ours, as found, agreed on 90 of 155 rows** (`PANEL_AGREED`; 155 since
§113.4), and the 90 were the presses the original does nothing on. The other 53 of the 208 belong to another key's entry and are not compared. What it settles past the scout's reading:

- **On units**, G, T and A are 149, 150 and 155 for any group with a land or sea unit or a helicopter. Planes alone
  give G none, T 161 (the transfer) and A 160. H, M and ctrl E take planes too.
- **On buildings the typed entries come first by number**: R is the Library's 186 before 191, and E its 185 before 276,
  on a city and a Library together. Y and Z on a city are 274 and 275 with an Airport beside it.
- **B is 387 on a citizen**, and 159 (attack ground) on a citizen with an Artillery that leads. On a helicopter it is
  no entry.
- **Ctrl Delete on a city writes nothing**: `do_disband@0071df20` asks `GroupOut::validate_disband` first.
- **A on a plane with a helicopter** goes through `do_airstrike`, and leaves the pick armed under option 10.
- **Another slot's selection** reaches every entry, and no arm acts.
- **A greyed button's key does nothing at all**: `Options::exec@007188c0` returns on `disable` ahead of its common block,
  so an armed pick stands. Run since item 5506, the probe's `button` rows: Transport's own button on the panel (the
  `Array<Option>`'s list is `Options + 0x10`) and a spot armed. At `disable` 0 each selection writes its row's order; at
  1 none writes, and the spot stands. Transport is the one of the thirteen ours greys.

### 113.3 The keys `keys::OURS` listed beside B

- **The arrows are the original's**: `Camera::check_scroll@008440f0` pans on the held `keystate[0x25]` to `[0x28]`
  (§71.1). They have no key-map entry, so P21 never counts them, and the list has them no longer.
- **F3 is taken.** No entry a game reaches is on it (418 is the script editor's). `Console::on_key_down@007cc210` then
  recalls hot-key group 12 on plain F3, as F1 to F8 do 10 to 17 (§67). It is the list's last key, and item 5509's
  (§116.5).

### 113.4 The build (item 5506)

- **`input::PANEL_KEYS`**: twelve rows of `(entry, key, ctrl, alt, kind, event)`. `Input::kind_holds` reads the six kinds.
  On buildings the table yields to a typed row of a lower entry; on units it stands after the open page's keys and ahead
  of 159. `play::keys` holds each row's key, kind, mode and option to the install's tables.
- **The press** (`Input::panel_press`) runs the common block, then the event where every member is the slot's own. A
  greyed Transport returns before both. It is greyed when every unit offering it offers it greyed, as `Options::add`
  joins a group's adds (`Input::transport_greyed`): four of the packet's rows on ours' walk (`PANEL_GREYED`), each
  compared with the `button` run at `disable` 1.
- **387 is `PAGE_OPENERS`' first row.** `BUILD_KEYS` lost `b`: it is the HUD's Farm button alone. The attacked script
  (§8) places its Barracks by Y then K.
- **`disband(1)`**, and a city's refusal. `Sim::disband_refused` is the pump's and never asked a city's own arms, so ours
  minted a Delete on a capital that the original drops. `Sim::city_disband_refused` is those arms of
  `GroupOut::validate_disband@0070a4a0`: the capital (`city_flags & 0x10`), another live leader's old capital
  (`was_capital_flags`), or a member that is not `NO_CITY`. The first and the third refuse the console's own slot alone,
  so the presser asks them, for Delete, ctrl Delete and the box alike, and the pump does not.
- **85** is `wholekey::DOES_NOTHING`'s, the one row of it with an option. ~~**143 and 144** are PageDown's and PageUp's
  press off the keypad's 3 and 9 (`App::on_pad`), and the digit then reaches no typed key's arm.~~ Out since item 5525:
  the keypad's 3 and 9 are hot keys 3 and 9 (§113.6), and the two entries are in `ORIGINAL_KEYS` on keys no press gives.
- **Alt Z** is handed over bare, as the form keys are, since a platform composes it.

The numbers: `PANEL_AGREED` 155 of 155, `ORIGINAL_KEYS` (310, 360), `UNANSWERED` 50. The order's effect is
`driven::effects`' `disband, all` beside the kinds it had.

### 113.5 What is not established

- ~~That the panel's `disable` is ever set on the other twelve.~~ What a set `disable` does is run (§113.2); that the
  original ever sets it on the other twelve is not read, and ours greys none of them.
- What `do_airstrike` leaves to the next press under option 10 on a mixed air group: ours arms the pick alone.
- The keys with a build page open. `lookup` was run in mode 0 alone; §63 has the page's keys first. One was found since
  to differ, ctrl E, and is built (§113.6).
- A group's join of a greyed Transport (`Options::add`), for the two rows of two units, is read; each member's grey is run
  (§113.6).
- The zoom twins' and entry 85's arms are read, not run.
- Of a city's three refusals the packet runs one, a capital's (the `city` row). The other two are read.
- Alt Z on another slot's citizen reaches 393 and clears an armed pick; ours counts the slot's own and leaves it.

### 113.6 The keys counted by a press (item 5512)

`ORIGINAL_KEYS` compares the client's table with the install's, and never asks the window. `driven::press` delivers each
of the 310 keys through `App::deliver`, on a started game with what the entry needs selected, and compares the whole
effect: the last command minted, and 25 fields of the window. The expected side is now the window run in §113.7.

| pressed | agree | red |
|---|---|---|
| the 310 rows | 308; 143 and 144 no press reaches, in the original either (item 5525) | 0 |
| the 167 of them a decided game stops, the game decided | 167 (0) | 0 |
| 139 of the 143 it does not stop, the game decided | 139 | 0 |
| four states no row holds | 4 (0 of three) | 0 |

**So P21 by a press is 308 of 360**, ~~310~~ (item 5525). What each red is or was:

- **Ctrl M, built (item 5519)** (301, a Stable's ctrl `_UPGRADE` with param 261, the War Elephants) queues 261 in the
  original. A mute of ours took the key, and ctrl shift M with it, ahead of the layer. The original has no mute key, so
  the mute is gone and no other key has it (DECISIONS 207 §2); ctrl shift M does nothing, as there. Only the line's own
  nation is offered 301, so the row is pressed with slot 0 of that nation.
- **A decided game** (`semaphore[0] & 0x40`): `Options::exec@007188c0` returns at `caseD_3`, ahead of its second and third
  switches, so every order, pick, craft, train, research and placement does nothing. A page's opener comes before it and asks
  `Group::can_activate(1)`, 0 under the same bit. **Built (item 5519)**:
  `App::input` asks `App::decided` once, by the option the event runs (`Input::stopped`), so a panel's button goes the
  way of its key. The option's common block still runs, so an armed pick goes. Of the 26 cells the panel lays on five
  selections that act in an open game, 23 do nothing in a decided one, and a page's next, back and cancel, the first
  switch's, still turn it (`a_decided_game_s_panel_answers_no_button`). Entries 157 and 169 play the feedback there.
- **Ctrl E with a build page open** orders the exploring in both, and `Options::do_auto_explore@0071cbf0` ends in
  `Options::reset`, which shuts the page. Built (item 5519), in the event both the key and the panel's button send.
- ~~**The keypad's `.`** is Delete to `KeyMap::lookup@007d4780` (`0x6e` read as `0x2e`): entry 147 plain, 148 with ctrl.~~
  **The keypad arrives folded (item 5525).** `d3dgl.dll`'s window procedure turns `0x60` to `0x69` into `0x30` to `0x39`
  and `0x6e` into `0xbe`, on the press and the release, before `SysMessageHandler::OnKey@00549450`; the keypad's `+` and
  `-` (`0x6b`, `0x6d`) and Delete pass. Run on the install's DLL (reader C's C1 of 2026-12-22, `0x10012750`; run again
  here), and `docs/GOLDEN.md`'s reading of run1057 ("folds the numpad digits onto '0'–'9'") had said it. So the keypad's
  `.` is entry 255, the next idle Citizen, and 256 (option 110) with ctrl; its digits are hot keys (§116.2); and `lookup`'s own
  arms on `0x6e` and `0x60` are dead. Item 5519 had built Delete, and a Citizen was disbanded by it.
  - Ours folds once, at `App::deliver` (`wholekey::folded`), by the key's place on the keyboard, whatever character a
    layout puts on the point. The packet supplies the fold, and each key is held to what its twin does under eight
    sets of modifiers and in an open line (`a_keypad_key_does_what_the_key_it_arrives_as_does`; 25 cells red before).
  - **The key's state is not the message**: `Camera::check_scroll` reads `keystate[0x64]` and its three, so a held keypad
    4 pans (§77) and its press is hot key 4's besides.
  - Ours: Windows sends the paging keys for a keypad digit under shift with NumLock on; a Mac has no NumLock, and ours
    takes shift and the digit. Not checked: whether an entry with a modifier tells `0x6b` and `0x6d` from the row's keys.

**A ctrl key with shift held is no typed entry (item 5519).** Ours took a ctrl research key bare and dropped shift, so
ctrl shift M queued 261 once the mute was off it, as every ctrl `_UPGRADE` key did. None does now.

What is not established here: an event that is a key on no entry clears an armed pick in a decided game of ours, where
the original's `lookup` finds nothing and runs no common block; what a left press does with a pick armed before the game
was decided (`Options::picked_spot` under the bit is unread, and ours still issues it). ~~And ctrl with the keypad's 0,
which ours takes as hot key 0~~: it is hot key 0 in the original too (item 5525).

**Four rows of §113.2 took their expected side from ours' greying** (`PANEL_GREYED`). `UnitOut::make_options@00615fc0`, run
on the same packet in the standard mode, adds Transport with `disable` 1 for the citizen (object 1) and for unit 88, and
adds none for the plane (45). So the grey is the original's on every member of the four.

### 113.7 The expected side at the window (direct branch, 2026-12-22)

`tools/recomp/window_keys.py` runs the installed DLL's window procedure at `0x100120b0` to the handler's virtual
call for both key-down messages. It hands the emitted argument to the executable's `SysMessageHandler::OnKey` on
run1164, map 7, frame 4528. The packet is restored between presses. The probe records the whole key at
`Window::on_key`, lookup, entry, option and arguments, first calls, ordered selection, camera, panel, package,
capture and stop. Over the console a character, when supplied, follows through `OnChar` on the same packet.
The table stays beside the local evidence. [Generation and checks](journal/2026-12-22-window-keys.md).

- The matrix covers all 256 input bytes × eight modifier combinations × live, decided and console, with a
  citizen selected. Respectively 16, 15 and 14 run as far as a stop, recorded with its reason. These are
  synthetic messages, including reserved codes. The host prefilter passes, system Tab activation is answered,
  the keyboard and clipboard are supplied (§104.5, US keys, empty clipboard), and UI, sound, logging and
  renderer calls are answered as in the probe. This measures neither host delivery nor text composition.
- For each of the 310 counted rows the probe also takes a matching precondition in each state. The client
  exports the key, selection type, panel mode, age, nation, epoch, technology bits, offered upgrade types
  and move inputs. The packet resolves the answer. A change to those inputs requires a fresh comparison.
  The casts are matched by type and count for the first cycle. Further presses and panel construction are
  outside this test. Only the feedback the client records is compared.
- **308 reachable presses, 307 distinct entries.** Keypad 3 and 9 recall groups in place of 143 and 144.
  Alt F3 takes 27 ahead of 61. Of 308 live presses 301 return. Entries 86, 96, 103, 104, 106, 141 and
  276 reach their dispatch before a stop. The expected UI effect after a stop is a **reading**, provisional.
  The 71 queue comparisons use the actual request before validation. Ten also have packet order bytes.
  A request alone says nothing about whether the packet's two buildings could carry it out.
- The decided check compares 167 suppressed and 139 continuing effects. Save and load run separately in
  live and console games. The console check covers all 310, including 123 reaching an entry and three
  dropping capture. It compares window changes and orders. §104 owns text editing. Five decided and five
  console routes stop after dispatch. The field translations, including zoom levels, help and feedback,
  remain **readings** where the recorded call alone supplies the effect. Blind review remains open.

## 114. A person's game is kept (item 5500, `docs/PLAY.md` P31)

Every game the window starts has a file of its own, written while it runs and closed at whichever end it comes to.
Before this item `Recording` had a path only under `--record`: the app's game was gone at its end, and a crash lost
it whatever was pressed. The menu's SAVE GAME was the only file a person's game could leave.

### 114.1 The original's, read

- **What turns it on.** `Game::run@00584590:257-271`: the game is no playback (`semaphore[0] & 0x10` clear), the
  profile's `prefs & 0x1000000` is set (`RECORD_GAMES`, on in a new profile: `rondata::prefs::DEFAULT_PREFS`),
  `semaphore[1] & 8` is clear and `semaphore[2] & 10` is clear. It then sets `semaphore[0] & 8` and calls
  `RecordGame::init_record@009537a0`, at once for a new game and after the load for a loaded one (`:608`, not a
  scenario). So a loaded game is recorded too, as a new file.
- **Where.** `PlayerProfile::get_record_game_directory@005c9470`: a directory the profile names, else the Documents
  folder (`SHGetFolderPathW`, 5) and `\My Games`, `\Rise of Nations`, `\Recorded Games`; without a Documents folder
  `.\Recorded Games`. Each is made if it is missing. A networked game adds `\Multi`.
- **The name.** `init_record`: the directory, `\`, `Playback - `, `String::time_stamp@00a1c6c0`'s stamp, `.rcx`. The
  stamp has every part (−1) with `.` and `'` between them: `YYYY.MM.DD HH'MM'SS (Ddd)`, local time. The strings are
  `internal_strings.xml` 2788, 2789, 993, 5372 and 5373 and `translated_strings.xml` 3076, 3079 and 3086 to 3088.
  Files of the original's own on this machine read so: `Playback - 2026.08.26 10'03'41 (Wed).rcx`.
- **How.** The header goes down at the start, then each package as it is processed (`write_package@00952fb0`), into
  one open file, uncompressed and never flushed on purpose. `finalize@00952b40`, from `RecordGame::close` at the end
  of the game, compresses it through `recordgame.tmp` and a rename; a game with no package is removed.

### 114.2 Ours

`client::kept`, fed by `Recording::snapshot`:

- **On** for every game the window starts or loads, under the profile's `RECORD_GAMES`, as the original's is. Ours'
  profile is a new one's (`DEFAULT_PREFS`), where the bit is set, and nothing in the window clears it.
- **The name is the original's.** The local time is `/bin/date`'s, asked once a game.
- **The directory is ours**: `Recorded Games` beside the saves (`kept::beside`), for the app
  `~/Library/Application Support/Attrition/Recorded Games`. `--kept DIR` names another. A `--drive` from a terminal
  and a test keep nothing without it.
- **Written at the start, then every 200 frames** (`kept::EVERY`: 13 s of play at Normal, 40 s at the slowest speed),
  on a thread of its own. The frame's thread copies the orders and goes on. A write still under way puts the next off.
- **Always whole.** The bytes go to a hidden file beside it, are synced, and take the final name by a hard link the
  first time and by a rename over this game's own file after that. The hard link refuses a name that stands, so an
  earlier game is never written over; a second game in one second is `… 2.rcx`.
- **Closed on the game's last frame at every end** (`App::close_recording`): RETURN TO LOBBY, ctrl Q answered, the
  end window's Quit, LOAD GAME over a live game, and the loop's own end. That last one is `exiting`, and it has to
  be: after the system's Quit (Cmd Q, a logout) winit calls it and the process ends, and `run_app` never returns to
  `main`, where `--record`'s file was saved before this item. So Cmd Q lost a `--record` game too.
- **A failed write stops nothing and raises nothing.** It is a line in the log, and the next write tries again. The
  page's note after a game says `GAME KEPT: <name>` or `GAME NOT KEPT: <why>`.
- **LOAD GAME is not changed**: it reads `saves/game-NNNN.rcx`, and the kept games are in another directory under
  another name.

- **What it costs**: at 60,000 frames with 30,000 orders of a group and a stance, 1.2 ms on the frame's thread and
  32 ms on the writer's, for 207,719 bytes.

### 114.3 What holds it

- `a_person_s_game_is_kept_at_its_end_and_when_the_client_is_killed` (`crates/client/tests/app.rs`, P31): the built
  bundle, a game played and ended, then a second killed by SIGKILL after 90 s of play. Seen red on no file.
- `every_end_closes_the_game_s_file`, `the_running_file_is_never_a_minute_behind`,
  `a_name_that_stands_is_left_alone_and_the_profile_s_bit_is_asked`, `a_game_is_named_as_the_original_names_it` and
  `a_long_game_s_write_costs_the_frame_little` (`client::kept`).

### 114.4 What is not established

- **No Cmd Q has been pressed on a live game.** That `exiting` is reached is one reading of winit's source
  (`will_terminate`, `internal_exit`), and the test calls the close it makes. A try by synthetic keys met a locked
  screen.
- A panic in the client leaves the running file, up to 200 frames behind, and so without the order that raised it
  (the journal's 5500a).
- What `semaphore[1] & 8` and `semaphore[2] & 10` are over ours' own games is not read (§111.6 asks the second too).
- The original's own directory under a profile that names one is not followed: ours reads no such key.

### 114.5 A kept game read against the original (item 5502, `tools/against_original.py`)

    python3 tools/against_original.py                      # the newest game the app kept
    python3 tools/against_original.py FILE [--out DIR]
    python3 tools/against_original.py FILE --take DIR      # score a take that stands
    python3 tools/against_original.py FILE --app-commit SHA   # the build the game was played on

It lists the kept games, each with its time and closing frame and the newest last, and says which one it reads; one
that is not whole is listed as such. It copies the file to `~/ron-golden/recordings`, waits for a free capture lane and
then for nobody at the console (`tools/gamelog/away.sh`), has the original play it on the click-free lane with its state checksums written every frame (the battery's defines),
plays the same orders through ours with `score_recording`, and prints each of the twelve lines' first parting, the
earliest first: the frame, the bar's clock at it (fifteen frames a second) and both values; or that no line parts.
One take, never a retry.

- **Two builds are read, each under its name.** The tree's simulation is not the app's: at 481b08811 the app drops a
  caravan's trade, a ground unit's attack-ground, a patrolling plane's strike and the air repeat, which the tree obeys.
  So the take is scored again by a `score_recording` built at the app's commit, from a `git archive` under
  `~/Library/Caches/attrition/scorer-<sha>/`, built once (half a minute on a free host, 650 MB). The commit is
  `--app-commit`, else `Contents/Resources/commit.txt` in `~/Applications/Attrition.app`, then in
  `/Applications/Attrition.app`. With neither, the first line says the app's build is not known and the reading is the
  tree's simulation alone.
- **Where the two disagree, one sentence dates it**: the earliest frame on which a line parts in one build and not, or
  with another value, in the other. By then the game the person saw had left the game the tree replays.
- **The ends are compared**, by the relation `GAME_END` asserts (`crates/rondata/src/diff/game_end.rs:703`): a game the
  original closes on frame `l`, its receipt's `last_frame`, is over in ours on state `l + 1`. `score_recording` prints
  the state (`ours is over: …`), and runs one tick past a capture that stops short of the file's close to see it. A
  scorer older than that line is said to print no end.
- **A parting comes with what books it**: the scorer's own next-take line, and the order nearest before the first
  parting with its frame, slot, kind and arguments (`rondata::input::nearest_before`). Nearest is not cause.
- **Nobody is launched over**: the console is asked after a lane is free and right before the launch, and the runner
  does not wait on a lane itself (`--lane-wait 0`). `away.sh` with no reading three times running is no verdict.
- **Exit 0**: in every build read no line parts and the ends are alike. **1**: a parting, or ends that differ, in
  either. **2**: no verdict on the take or on one of the builds; a reading made before it is printed. An app's build
  that prints no end moves no exit, and neither does an app whose build is not known.

**What the app's reading cannot say.** The scorer at the app's commit replays the file through the pump the client uses
(`rondata::input::Stream`). It is not the client itself: nothing the client did that is not an order of the file shows.

**One game is read end to end** (run2849b, `docs/RUNS.md`): `tools/drives/kept-game.drive` trains, builds and fights
through the window, `client::kept` writes its file, and the original plays it to its close on frame 6,318. All twelve
lines agree on 6,319 of 6,319 states, held by `the_kept_driven_game_matches_every_line_through_closing`.

### 114.6 What it says of a longer, messier game

What is printed, by what becomes of the game:

| the game | what is printed | exit |
|---|---|---|
| the two builds disagree (run2593, with the commit before item 5453 given as the app's) | the tree whole, `11 of 12 lines part` under the app's, the next take, the order of frame 4820, and `By frame 5349 (0:05:56) the game the person saw had left the game the tree replays.` | 1 |
| ours and the original end the game on different frames | `The ends differ: …`, with both frames | 1 |
| a line parts (the driven game, the move of frame 621 with one field changed) | `11 of 12 lines part, of 6319 frames`, then a row a line: `units first parts on frame 622 (0:00:41): ours …, original …` | 1 |
| the original ends the game sooner, by its rules (run2846) | `The original ended the game on frame 20453 (0:22:43); the file goes on to 24000 (0:26:40). Every line is read to that frame.`, then the lines, and `… ends the game on the same frame, 20453.` | 0 or 1 |
| the original dies, or stands on a package it cannot take (an opcode nothing has, given to it on frame 621) | `NO VERDICT: the take failed with the original on frame 620 (0:00:41): … the game stood on frame 620 for 120 s`, and the runner's log | 2 |
| the original crashes on a damaged file (5,000 bytes of its header overwritten) | `NO VERDICT: the original crashed on the file before frame 0`, 20 s after the launch | 2 |
| the original never starts the game | `NO VERDICT: the original never reached frame 0`, after two launches of five minutes | 2 |
| the file is cut, or is not the client's | `NO VERDICT: … is not whole`, or `has no closing package`, before anything is launched | 2 |

- **A package the original cannot take leaves it standing on that frame for ever**, with no exit. The runner has
  `--hang-seconds` for it, off by default, and the command gives it 120.
- **Another version string is no refusal**: a file whose version was changed was played like any other.
- **The time**: the original plays 70 to 120 frames a second, so ten minutes of play (9,000 frames) take **two to
  three minutes**: 75 to 130 s of playing, 20 s to start and close, 10 s to score. A tree that has not built the
  scorer builds it first, some minutes. Outside that are the wait for the console (15 minutes untouched), and for a
  slot on a busy host. An hour of play is 54,000 frames, 8 to 13 minutes.
- **A game past 24,000 frames (26:40) was refused by the runner** until 2026-12-21: `--end-frame` stopped there, in
  three places. The bound is 216,000 now (`autostart_receipt.MAX_END_FRAME`), four hours. No take that long has been
  made yet.

## 115. The minimap's follow, the other buttons, the wheel, a decided game and the diplomacy screen, run on the routing (item 5494, `docs/CLIENT_FIDELITY.md` F09)

A-16's six rows were readings. `tools/recomp/mouse_capture.py` now runs five of them whole on run1164's packet
(frame 4528, slot 1); the menu's stays a reading. **Built in ours by item 5505** (§115.6): the 82 chains run through
ours' window. Items 5511 and 5514 run 101 more, on the windows §107.4 cut and a button (§115.8, §115.9). **Built by
item 5517** (§115.10): 183 of 183.

### 115.1 The run

The instrument reads `WorldMap::moving_cam` after every event, so each of §107.2's ten pins ends in a third number,
and 72 chains join the ten: 82 chains, 319 events, every run returned, 0 off their pins; two pins perturbed read 5 bad.
`~/ron-data/mouse-capture/routes-1164-5494.tsv`.

The new events, and what is answered for each, are the tool's header's. The ground anchor `drag_x`/`drag_y` is poked to
(12000, 12000).

### 115.2 Where the minimap lets go of the camera

After chain 10 (left pressed on the minimap, right clicked and left released over the main view) `moving_cam` is
**1**: the ratified row stands. What clears it, each after that chain:

| then | `moving_cam` |
| --- | --- |
| the pointer over the main view, or over the minimap's own frame outside its window | 1 |
| the pointer on the quad | 1 |
| **the pointer in the minimap window's rect, off the quad** | **0** |
| a left click, then a right click, on the main view | 1 |
| a left press on the main view, released over the minimap (the console holds the capture and takes it) | 1 |
| the diplomacy screen opened, and a click under it | 1 |

The minimap window's rect on this packet is (326, 910) to (643, 1069), 317 by 159, **the bounding box of its quad**
(vertices (159, 0), (317, 80), (158, 159), (0, 80)): the row's unread XML numbers.

### 115.3 The middle and the extra buttons

| chain | the original |
| --- | --- |
| middle held on the minimap, a left click on the main view | `M+m- L+mcamm L-m-`: the minimap's |
| middle held on the minimap, a right click on the main view | `M+m- R+mm R-m-`: the minimap's |
| middle held on the main view, a left click on the minimap | `M+c- L+cc L-cclick-`: the console's click |
| an extra button in each of the two left places | the same |
| **the row's counterexample**: right drag, middle held over the minimap, left press on the main view | `R+cc M+cc L+cc L-c-`: **the console cycles**, as ours |
| the same after a left click has cleared both fields | `… M+m- L+mcamm L-m- … R-c-`: the minimap's |
| left held on the minimap, a middle click on it, left released on the main view | `L+mcamm M+mm M-mmap3- L-c-`: the click drops `mouse_capture`; the follow stands |
| the same with an extra button | `… X-mmap4m L-m-`: an extra button's release drops no `mouse_capture` |

**The rule is right and its counterexample is refuted.** Every press asks `internal_capture`, then
`mouse_capture`, the middle's too: under a right drag the console holds both, so the middle's press over the
minimap is the console's. The chord parts from ours only when no field stands at the middle's press: it comes
first, or a left click under the drag has cleared both. A press writes `internal_capture`, a release clears it,
and neither button's press takes `mouse_capture`. A middle release inside the window that took its press is a
click, `map_click(3)`; the minimap's drops its own `mouse_capture` (`WorldMap::on_middle_click` :32-38). Any
extra release is `map_click(3 + n)`, with or without its press (`on_extra_up`).

### 115.4 A decided game, and the diplomacy screen

**Decided** (`semaphore[0] & 0x40`): a left press under a right drag is a selection click and does not cycle; the
right release issues nothing, dragged or still, decided before the press or under it. Two arms the row did not
name: **a right click on the minimap issues nothing** (27 bytes without the bit), since `on_right_up` asks
`can_activate`, and **the wheel zooms under the drag**, since `is_dragging_formation` does. A left click selects
and a minimap press moves the camera, as before.

**The diplomacy screen is modal**: with it open every left, right, middle and extra press and release, on the main
view and on the minimap, is `IFaceDiplo`'s, no package grows, and the wheel does nothing. The row's 20 %, the
co-modal window, is **the button named `diplo`**, the bar's own Diplomacy button at (1810, 893) to (1858, 912):
over the whole of a 40 pixel scan the screen's tree takes every other pixel. Three things follow:

- A right drag held while it opens: the release issues nothing and **`dragging` stays 2 after it closes**. The
  next left press cycles the formation and its release selects nothing; the next right click issues its move and
  writes 0.
- A left stroke held while it opens leaves `dragging` 1, and the next left click after it is a click as usual.
- `moving_cam` stands under it: `set_modal` drops the capture and does not write the follow.

### 115.5 The wheel and the keys under a drag

A notch toward the person adds 5 to `drag_form_mod`, one away takes 5, held to 0 and 100 (from 50, twelve notches
each way read 100 and 0), and no `map_click` runs. It asks `is_dragging_formation`, so:

- a right button pressed and still with the pointer showing −1 widens too; with a target under it, it zooms;
- an empty selection, a left stroke, both buttons, and a decided game all zoom (`map_click` 1 away, 2 toward);
- over the minimap under the drag it widens, the console holding the capture; **over the minimap with nothing
  held it does nothing**, neither zoom nor width;
- with the middle button held it is `map_click(3)`, neither (`GetKeyState(4)`, :25-29).

**Seventeen keys, not fifteen**, move the anchor, 96 units each (a quarter turn is `0x40000000`, by `project`):

| keys | the anchor moves (x, y) |
| --- | --- |
| PageUp, pad 9 | (0, −96) |
| PageDown, Right, pad 3 and 6 | (96, 0) |
| Down, pad 2 | (68, 69) |
| End, pad 1 | (0, 96) |
| Left, pad 4 | (−69, 69) |
| Home, pad 7 | (−96, 0) |
| Up, pad 5 and 8 | (−69, −68) |

**No press reaches the nine `pad` arms** (§113.6, `docs/GOLDEN.md`'s run1057): the digit is a hot key's, and on an
empty slot the release sends nothing (item 5525). The key is
taken and the release's `move_to` goes to the moved point. Before it moves, the anchor's **old** point is
projected into `select_x`/`select_y` (`world_to_screen`, `7cc350`): the drag's screen origin trails the ground's
by one key. A point off the map moves nothing and is still taken. The compare is on the whole key, so one with
a modifier is none of these (a reading).

### 115.6 Built: the seven rows in ours' `App` (item 5505)

| # | the original's rule | ours |
| --- | --- | --- |
| 1 | a hit test writes `moving_cam` 0 only inside the quad's bounding box and off the quad | `App::map_refuses` asks the quad's box, then the quad |
| 2 | every button's press writes `internal_capture` and its release clears it; the minimap's middle click drops its `mouse_capture` | `App::button` routes all of them; a middle release in the window of its press, and any extra release, is `App::map_click` |
| 3 | a decided game: `is_dragging_formation` 0; no right release issues, on the main view or the minimap | `Input::cycles_form` and `App::decided` ask `leaders.victory_checked`, the bit itself (`game_over` is `semaphore[2]`'s) |
| 4 | the diplomacy screen takes every press, release and notch; `set_modal` at its opening; `dragging` and `moving_cam` stand | `MouseWindow::Modal` (item 5517), and `App::modal_opened` at the opening |
| 5 | the wheel goes to the window that `get_mouse_window` names | `App::on_wheel`: `Input::widen` under a drag, the zoom on the console, nothing on the minimap or with the middle held |
| 6 | the seventeen keys move the drag's ground anchor and are taken | `App::anchor_key` ahead of the keymap, `Input::nudge` by `input::anchor_step` |
| 7 | the menu's opening writes `moving_cam` 0 (a reading) | `App::modal_opened` |

**The press is written at the press** (5494a closed). `Input::right_down` keeps `drag_form`/`drag_form_mod` off the
group on every main-view right press, and `drag_at`, the ground under it, from `dragging` 0; the release reads them.
An order a script mints feeds the release alone, and still reads its own view (`Input::drag_live`).

**The test** is `driven::capture::the_chains_route_as_the_original_s`, held to `mouse_capture.py` by
`the_pins_are_the_instrument_s`. 82 of 82; red on the base, 62 of 82.

**The order's fields** are `the_wheel_and_the_keys_reach_the_order`'s, since the chains count bytes alone: a move after a
camera that moved 700 units under the drag goes to the press's ground; one notch in two halves, then Right and PageUp,
mint width 55 at (+96, −96); shift Right moves nothing; Home at 50 units from the west edge moves nothing and is
taken, so it selects no type. That last arm was read and not run (§115.5): it stays a reading of
`WorldData::is_valid`.

### 115.7 The three questions (DECISIONS 201 §5), and what is not established

- **Readings**: row 7; the whole-key compare; a key whose moved point is off the map; that the window procedure hands
  `OnMouseWheel` one a notch (`mouse_wheel_sensitivity` is 1 on the packet; the caller was not found by name in the
  export); a left press under a standing 1 keeps `select_x` and `drag_stamp` (`Console::down` :69-87), run at one
  pixel only (`diplo_under_left`).
- **Not run**: a move whole (`H` is its hit test); the end window and the menu under a chord; the wheel under the
  minimap's own capture; the diplomacy button's own click, and the clicks inside the screen; a double middle
  click.
- **The orders' bytes** in the instrument are counted (27), not compared field for field: the width and the anchor are
  read off the console there, and off the order in ours.
- **Ours, not the original's**: the middle button's pan, begun only on the main view and stopped by a modal window; a
  trackpad's parts of a notch, added up to whole ones for the width by `wheel_accum`'s rule (a second's rest or a
  turn starts afresh) and passed whole to the zoom; the diplomacy panel's lines, which act on the press, so the press
  that shuts it keeps its release; the anchor's rounding (§1).
- **Cut**: what `map_click`'s 3, 4 and 5 look up in the keymap (§47.5), so a middle or an extra click still does
  nothing; the bar's Diplomacy button, which the original answers under its screen and ours draws and does not press.

### 115.8 The bar's windows, the resources strip and the chat box, run (item 5511, the first act; built, §115.10)

80 chains join the 82 (`panels()`; then 162 chains, 565 events, 0 off their pins;
`~/ron-data/mouse-capture/routes-1164-5511.tsv`): fourteen on each of five windows, and ten on the chat box and the
minimap's capture. **Each window takes its own presses and releases and issues nothing; a notch over it does nothing.**
Built, §115.10:

| chain, on any of the five | the original |
| --- | --- |
| a right click on it | the window's, 0 bytes |
| a right press on it, let go on the main view | 0 bytes |
| a left press on it, dragged out | `dragging` 0, nothing |
| a right drag, a left click that cycles, the right let go over it | the window's, 0 bytes, `dragging` 2 |
| a middle or an extra click on it | no `map_click` |
| a notch | nothing |

With the chat box open the original gives it every press and release, wherever the pointer is. A stroke held as it opens keeps
`dragging` (1 or 2), and the next left press after it keeps the old press's `select_x`. The follow stands. A press on the main view let go over a window is the console's.

**The windows** (`rect_client` up the parents, 1920 × 1080; the bar's origin is (0, 883)), right and bottom not in:

| window | the rectangle | in `interface.xml` |
| --- | --- | --- |
| `IFaceOptions` | (3, 917) to (316, 1078) | `left_window`'s corner, `IFACEOPTIONS main` |
| `IFaceMiniMap` | (316, 884) to (648, 1080) | `mid_window`'s corner, `IFACEMINIMAP main` |
| `IFaceSelected` | (655, 917) to (949, 1075) | `right_window`'s corner; 158 high here, the file's 161 |
| `IFaceGarrison` | (953, 917) to (1891, 1078) | 298 from `right_window`'s corner |
| `IFaceWindow`, the right two's parent | (655, 917) to (1906, 1078) | `right_window` |
| `IFaceResources` | (0, 0) to (147, 146), less what `check_mouse_accept@0081b8c0` refuses | its three rectangles |

Between and above them the bar is the console's: the parents of the left two carry style 2, which passes a pixel
through. The buttons are windows of their own, over these.

### 115.9 A button of the bar, run: its click is the release's, never the leave's (item 5514)

21 chains join the 162 (`buttons()`; 183 chains, 620 events, 0 off their pins; `routes-1164-5514.tsv`), on two buttons
of the options' grid: its first cell, clear, and one greyed. The moves are run whole, since under a button's capture
they are the button's. Its two click handlers are recorded and not run.

| chain | the original |
| --- | --- |
| a click on it | its click, **once, at the release** |
| pressed and let go on the main view, with a move or without | the button's; **no click, at the leave or after** |
| pressed, moved off and back, let go on it | one click, at the release |
| pressed, a right click on the main view, let go on it | all four the button's; **no click** |
| a right click on it | `on_button_right_clicked`, 0 bytes |
| a right press on it, let go on the main view | nothing |
| a middle or an extra click; a notch | nothing, no capture |
| pressed, the chat box opens, let go | the box's; no click |
| pressed on the panel, let go on the button | the button's; no click |
| pressed on the main view, or a right drag, let go on it | the console's |
| greyed: a click, a right click | its own, **no capture**, nothing runs |
| greyed and held, a right click on the main view | **the console's, 27 bytes** |

**The rule.** `Window::on_l_button_up@00a54d40` runs the click when the release's window is `internal_capture` and the
pixel is in it. The leave (`Button::on_mouse_move@00525610` :52) calls `on_button_up`, vslot `+0x298`, and not the
click's `+0x2a8`. The other button's release clears `internal_capture`, which cancels the click. A greyed button
(`flags & 8`) is hit, but `Button::on_left_down` returns before the capture and `get_mouse_window@00a4ede0` drops an
`internal_capture` that is not enabled, so its press holds nothing.

### 115.10 Built: the list of windows, one modal and the buttons (item 5517)

183 of 183 chains, 83 red on the base.

- `App::modal()` names the end window, the menu, ctrl Q's question, the chat box and the diplomacy screen. It takes
  every press, release, move and notch, writes no holder and ends no stroke.
- `App::hit_test`: the buttons, the minimap's quad, the bar's windows (`frame::bar_windows`, held to the table by
  `the_bar_s_windows_are_the_original_s`), the console. A stroke is measured by the console's moves alone.
- `App::on_button` clicks at the release. `hud::button_at` is the finder that the hit test and `hud::event` both ask.
- Losing the focus clears `internal_capture` (`OnActivate@00549b30`; 5511b).
- The edge scroll ignores a left stroke (§95.1 row 34).

**Readings**: the menu's, ctrl Q's and the end window's `set_modal`; the focus; the right side's buttons route as the
grid's. **Not run**: a double press on a button, its timed repeat; another size than 1920 x 1080 (`IFaceSelected`'s
height and `IFaceGarrison`'s insets are the measured ones). A hidden panel: §118.5. **Cut**: a right
click's effect on a button; the drawn buttons ours does not press (§118.5's table and the bar's six), which take
their press and do nothing. **Ours**: a modal's own buttons act at the press, so one that shuts its window keeps its
release; ours' boxes are buttons to the mouse wherever they stand.

## 116. The hot-key group's keys, run on the packet and built (items 5507 and 5509, `docs/PLAY.md` P32)

*Item 5507, 2026-12-21, ran it; item 5509, 2026-12-22, amended it by the pass's reader C (C2 to C6) and built it, §116.5:
P32, 293 of 293 presses. Item 5523 added alt and a nation's digit, 353 of 353 (§116.7), and ran the F keys' last arm (§116.8), which item 5543 built, 485 of 485 (§116.9). `tools/recomp/recall_keys.py` ran the handler whole on run1164's packet (map 7, frame 4528), 255 rows,
every run returned, in about a second. It prints the table again on demand, so the table is not committed.*

### 116.1 How it was run

`Console::on_key_down@007cc210(key)`, unstubbed but for what a packet lacks: the sounds (their numbers are recorded),
the message line, the log line, and `Camera::update_transforms@008430a0`, which writes no `loc`, zoom or pan. The seat
is slot 1's, poked the game's one human in a lobby's own game (no playback, multiplayer or reveal bit). The named
slot of `HotKeyGroups`, the select group and the camera are poked. **The packet holds one stored group a leader**: F1's,
its capital (`own` rows: `1:2000`). It holds no dead unit of the seat's, so plane 68's live bit is poked clear.

**The key map goes first** (`KeyMap::lookup@007d4780`, no selection, a citizen, the capital: one answer each):

| modifiers | keys an entry takes |
|---|---|
| none, shift, ctrl, ctrl shift | none: all eighteen reach the hot-key arm |
| alt | F1 (4), F2 (26), F3 (27), F5 (63), F6 (64), F7 (65), F8 (68) |
| ctrl alt | 1, 2, 3 (116 to 118), F2 (60), F5 (62), F7 (66) |
| shift alt | 0 to 9 (130, 121 to 129) |

~~Alt with a key no entry holds runs `exec_keymap` with no entry: the feedback sound (320) and nothing else.~~ **Alt and
a digit is a nation's** (reader C's C3, run): `Console::check_nation_hotkey@007c5e30`, ahead of the hot-key arm, takes
alt and `'0' + get_nation_id(leader)` for a leader in the game and met, and `Options::exec(OPTION_DIRECT_DIPLO, leader)`
opens the negotiation with it (`mode` 20). Sound 320 is `S_DIPLOMACY_OPEN`, that arm's. Alt with any other digit, and alt
F4, does and plays nothing, and an armed pick stands. So does ctrl alt with a key no entry holds (C4).

### 116.2 What each press does

The slot is `who × 18 + key`, the digits 0 to 9 and F1 to F8 10 to 17. Every row below is the packet's.

| press | the slot | what happens | package | sound |
|---|---|---|---|---|
| plain | a group, not the one selected | the select group becomes the slot's, members in its order; the camera stays | none | 136, then the voice |
| plain | empty | **the select group is emptied** | none | the voice's call, on nobody |
| plain | the group already selected | the camera goes to the group (§116.3) | none | 136, then the voice |
| plain or shift | a screen group (`valid` 1) | the camera to its point and zoom; the selection stays | none | 137 |
| shift | a group of the same kind, or nothing selected | its live members join the selection (`1,88` and `45` give `1,88,45`) | none | none |
| shift | a group of the other kind, or empty | nothing | none | none |
| ctrl | any, something selected | the group is stored (§22) | the `group`, then `hotkey(slot, 0, 0, −1.0, −1.0, 0)` | 138 |
| ctrl | any, nothing selected | the screen is stored | `hotkey(slot, 1, 1, x, y, zoom)`, no `group` | 139, a message |
| ctrl shift | any | **the slot is emptied**, whatever is selected | `hotkey(slot, 1, 0, −1.0, −1.0, 0)`, no `group` | none |

- **A plain recall resets the panel** (C2, run over 141 rows with a pick armed and a page open): `SelectGroups::copy_group
  @00716220` runs `Options::reset@0072c040`, and the second press runs it again, so a build page shuts and an armed pick
  or placement goes. A plain press on an empty slot over a selection does too; over no selection the two empty groups
  are equal and nothing runs. **Shift, a screen group and the three ctrl forms do not reset.**
- **A shifted digit arrives as its symbol** (C5), so the key is read off the bare one. ~~**A keypad digit is no digit** to
  the handler (`VK_NUMPAD0` is `0x60`), so ctrl with one stores nothing, its 0 among them (5519b).~~ **A keypad digit is
  the digit** (item 5525): the window's procedure folds it before `OnKey` (§113.6, `docs/GOLDEN.md`'s run1057), so ctrl
  with one stores the group, its 0 among them, and plain recalls. Ten of P32's 293 rows had the other side.
- **A recall mints nothing**; the three ctrl forms are the only packages.
- **A dead member** is copied by the plain press with the rest (`1,68`) and left out by shift. In a game the slot has
  lost it already (`HotKeyGroups::kill@00714e30`, §22.5).
- **An `F` key on an empty slot** has an arm of its own: where leader `n − 1` is a human in a game of one person, `Fn`
  selects that leader's object 2000 and moves the camera to it, with no sound (F2's rows, slot 1 the human). The test
  for "empty" reads slot `key` and not `who × 18 + key`: leader 0's slots, whoever sits. So F2 did this over a stored
  group too, slot 11 being empty. In a game whose person is leader 0 it is F1 with its group lost. The arm is plain's
  alone. It runs `SelectGroup::clear` and the group's add, ~~so it resets nothing (read)~~ which drops an armed pick (run, §116.9).
  **Correction by execution (§113.7)**. With slot 10 empty at leader 0, F1 reaches `Options::reset` before the camera
  call. It clears the pick and closes the build page. Shift F1 keeps both. It also opens on
  `Player::is_over` outside a tournament: after the person's game, `Fn` takes the console to leader n − 1 (C6, read).
- **The stored zoom is clamped to 4 to 6** (`Camera::set_zoom_to@00843ba0`) and the stored point cut to an integer
  (`set_loc@00844a60`) as the camera takes them (C6, read).
- **The shift join is `SelectGroup::add@00716c10`'s**: each member with its squad, before the first of a greater type,
  128 at most.

### 116.3 The second press's camera

`GroupData::get_loc@0070e030` names the point: the building's own, or the group's leader's. With the camera at it
exactly, the zoom goes to its nearest, level 6 (`Camera::set_in@00844930`). Within `0x480` on both axes, or while a pan
runs, the camera jumps to it. Farther on either axis it pans: `panning` 1 and `pan_to` the point. Rows at offsets 0, 1,
`0x480`, one unit past it on either side and mid-pan, over a unit and the capital, all agree with that.

The pan itself is read, not run: `Camera::check_zoom@00843c30`, once a drawn frame from `Scene::render@008b3270`, steps
each axis by the larger of half the distance left and `0x300`, leaves an axis nearer than `0x300` alone, and sets the
point when both are.

### 116.4 The pause

**The original's pause is on two keys**, both to `TurnControl::issue_toggle_pause@00956b40` (§13): `KEYMAP_OPTION_PAUSE`
(89, the Pause key) and `KEYMAP_OPTION_PAUSE2` (90, P). A Mac's keyboard has no Pause key, so **a person presses P**. F3
is hot-key slot 12 and nothing else: ours' F3 left the pause with item 5509, `play::keys::OURS` is empty, and the Escape
menu's label reads `(P)`.

### 116.5 The build (item 5509)

- **The simulation's F1 slot**: `Sim::store_capitals` (`crates/sim/src/groups/hotkey.rs`), called at the end of the built
  start as `Game::run@00584590` runs it before the first frame. **Diff-backed**: all 162 slots of run1562's first whole
  dump, field for field, slots 10 and 28 each `list 2000`, `buildings 1`
  (`every_hot_key_slot_at_the_start_is_the_original_s`). Without the call those two part and nothing else does.
- **The three ctrl forms**: `Event::Hotkey`, `HotkeyScreen` and `HotkeyEmpty`, an order each, none stopped by a decided
  game. **The recall**: `App::hot_key` and what it calls (`crates/client/src/hotkeys.rs`), from `Sim::hotkey_slot`; the
  shift join is `Input::join`, through the box's own `View::add`.
- **The second press's camera**, and the pan a step a drawn frame (`hotkeys::pan_step`, in `App::tick`).
- **The test**: `a_hot_key_does_by_a_press_what_the_original_s_table_says` presses each case on each of the eighteen keys
  through the window's door, 293 rows, and reads back the selection, the page, the pick, the camera, the zoom, the pan,
  the pause and the orders. Seen red before the build on 14 of its 15 cases.
  The expected fields now come from §113.7's packet, seat 0. Of 299 presses six ctrl alt presses hit the key
  map first. All 299 return. The other 293 compare the ordered members and every command, mapping the packet's
  object numbers and camera origin onto the staged units. Six citizens stand for the six stored members of
  two squads. This tests their recall order. It does not test how a captain acquires its followers.

**Ours, not the original's.** The window's zoom moves between the original's levels, so a stored screen carries the
nearest of 4, 5 and 6, and its recall goes to that level's own distance (`fixed_zooms` off run1164's packet, halved). The
stored point is cut to an integer before it is sent, where the original sends the float and cuts it on the recall: §1's
rule, and the same recall. The camera is held inside the map. No voice answers a recall: ours has none on a selection.

### 116.6 What is not established

- **Not built**: ~~alt with a nation's digit (C3)~~ (built, §116.7), the F keys in a decided or revealed game (C6, run:
  §116.8), and `Game::solo_init@005883e0`'s slot, which shows only on shift F(w + 1) for a person at leader w above 0.
- The join's two other refusals and one addition (a unit entering or leaving a building; the unit's attached object,
  C6) are read and not built.
- A pan under way when a hand moves the camera goes on, in ours; whether the original's scroll ends it is not read.

- The seat is a poked one. The rows of a leader's own computer console (`ArmiesOut::select_army`), of an observer and
  of a multiplayer game were not run.
- `get_loc`'s order arm (a group whose stored origin is over `0x180` from its leader) was not entered.
- What `solo_init@005883e0` adds: in a solo game each human's `F(10 + i)` slot also takes human `i`'s object, which is
  F1 again for a person at leader 0.
- The numbers 136 to 139 are `SoundGlobal::play`'s arguments; which file each plays was not looked up.

### 116.7 Alt and a nation's digit, run and built (item 5523)

`tools/recomp/seat_keys.py`, a sibling of `recall_keys.py`: the handler whole, the person at slot 1 with a pick armed, on
three packets (run1164 of two leaders, run2538 and run2821 of eight), every run returned. What alt and each digit did:

| the world | alt 1 to alt 7, eight leaders seated | `mode` |
|---|---|---|
| all met | leaders 0, 2, 3, 4, 5, 6, 7 | 20, `mode_data` the leader, sound 320, **the armed pick dropped** |
| leader 0 not met, or out of the game | alt 1 nothing; the rest as above | the same |
| slot 0 not seated | leaders 2 to 7 on alt 1 to 6 | the same |
| a team game, leader 3 the person's teammate | leaders 3, 0, 2, 4, 5, 6, 7 | the same |
| the game decided, or revealed | as all met; a leader out of the game nothing | the same |

- **The digit is not the slot**: one's own leader is 0, and the rest count from 1 over the seated slots, one's own passed
  over, a team game's teammates first. A leader out of the game keeps its digit.
- Alt 0, a digit past the last leader, and one with nothing to open do and play nothing, and the pick stands. Alt shift
  and ctrl alt are the map's own keys (§116.1's table), or nothing.
- **A leader a person plays takes the console** in place of the negotiation. A lobby of ours seats one person, so ours
  has no such leader.
- With the diplomacy screen up the digit goes to that leader's negotiation (`IFaceDiploBase::on_key_click@008017f0`, read).

**The build**: `App::nation_key` and `hotkeys::nation_id` (`crates/client/src/hotkeys.rs`). The key is no entry of the map, so it
is asked **ahead of the gate on unbound keys** (§119.3, `wholekey::BOUND`), where the original asks it once `lookup` has found
none; one that opens nothing goes on to the gate and stops there. The menu, ctrl Q's question and a declaration's
confirmation hold the keys ahead of it. **The test**: P32's `alt` rows, six worlds on ten digits in a game of four, and the
digit of each slot from slot 1, the table's own seat.

### 116.8 An F key in a decided or revealed game, run (item 5523) and built (item 5543)

The same instrument, `F1` to `F8` with `semaphore[0]`'s reveal (2) or decided (`0x40`) bit, on the same three packets:

- **`Fn` seats the console on leader n − 1**, a computer or not, in the game or out of it: `Console::who` and `play` are both
  n − 1, that leader's own select group is its object 2000 alone, the camera is on it, the armed pick is dropped, and
  nothing plays. A slot nobody sits in is the plain press's empty slot. Shift does nothing.
- **It opens where the slot of that key among leader 0's is empty, or is not the console's leader's** (§116.2). So a person at
  leader 0 whose F1 holds the capital gets the group on F1, and F1 is the way back from another leader's console.
- With neither bit, `Fn` on another leader is the plain press on an empty slot. The arm opens on
  `Player::is_over` too, outside a tournament (~~read, not run~~ run by item 5543, §116.9).
- **On a computer's console every hot key is `ArmiesOut::select_army`'s**, ctrl's too: 0 to 2, plain and ctrl, from
  leader 0's console emptied its selection, stored nothing and sent nothing (that the call takes the army of that number is
  read).
- **The original sends an order under that leader's name.** `GroupOut::issue_halt` run with the console on each of the eight
  leaders wrote a package whose group names leader n, in a live game, a revealed one and a decided one alike:
  `CommandManager::check_accept_issue@00940a70` asks nothing of a game that is not multiplayer.
- **What else reads `Console::who`** (a grep of its readers, not run): the bar's stock, population and age
  (`IFaceMainBase`), the panels and the selection's box, the diplomacy screen's own side, and the fog, which the arm marks
  for a redraw.

~~What the build owes: ours keeps one field for the leader looked at and the leader an order is issued for, and no order may
leave under another leader's name.~~ Built by item 5543 (§116.9), the order under the other leader's name with it.

## 116.9 The console's three words, and which each read of ours asks (item 5543)

`Console` keeps three words, and a grep of the export's readers names what each is for:

| the original's | ours | asked by |
|---|---|---|
| `who`, the leader looked at (1,293 reads) | `Input::player`, and `World::console` for what is drawn with no input at hand | everything but the two rows below |
| `play`, the player ordered for (1,149 reads) | `Input::play` | the package's player; whether the person is out of the game (`Player::is_over`) |
| `original_who`, the person's own seat | `world::CONSOLE`, slot 0 | buildings' art alone (`Wall::update_gpiece@00643070` and three of `GraphicPieces`; whether ours' art should ask it is not checked); the next game's `Input` |

`play` is `LeaderData::get_player(who)` at every writer of the two, so they name one leader; ours' player and leader of a slot
are one number, and the two move together. **What ours reads, each a word:**

- **The leader ordered for** (`play`): the package's player on every order `Input::event`, the presses and the releases mint,
  the speed and pause orders, the resignation, and `Input::out`.
- **The leader looked at** (`player`), of the input layer: whose the selection is (`foreign`, the hot-key slots' index), an
  order's group and its `who` (`issue_halt`'s package names it), the market's `who` (`LeaderOut::issue_buy` is called on the
  console's leader), the rename, the sight a press is read under (`View::target`, `anchors`, `any_unit`, `look`), what may be
  placed and paid for, the build pages and the trade picks.
- **The leader looked at, of the window**: the bar, its sales, caption, figures, idle light and tally; the panels, the
  selected box, the queue, the garrison, the market and the city panels; the scene's viewer; the cursor; the cycles of units
  and buildings; the pings and the events' keys; the sounds; the blips, the range rings and the oil (`World::console`); the
  fog (`World::fog`, where it is drawn).
- **The two reads of item 5545** are the leader looked at: `Input::chat_screen` is the screen the console has up, and
  `Input::names` is every slot's, the line's sender being `player` (`LeaderOut::issue_chat@006d2c50` reads `who` for both).
- **The diplomacy screen's own side**: the leader looked at (`IFaceDiploNeg::on_button_clicked@00804320` calls each order on
  `leadersc->list + who`).

**Run by item 5543** (`seat_keys.py`'s `out` and `home` rows; run1164's, run2538's and run2821's packets, every run
returned):

| the press | the original |
|---|---|
| `Fn`, the console's player over (`Player::flags` `0x80`, `0x10` or `0x100`), one-person game | the console on leader n − 1, as under a reveal |
| the same in a tournament, or in a multiplayer game | the plain press on an empty slot |
| `Fn` of the person's own leader, from a computer's console, neither bit | the console on the person: the arm asks nothing more of a human's leader |
| alt and the person's digit, from a computer's console, any bit | the console on the person, the selection and the armed pick dropped, **the camera left where it is**, no sound |
| alt and another computer's digit, from there | that leader's negotiation, the console's leader the other side |
| a digit or an F key that seats nobody, plain, from there | the selection emptied, the pick dropped |

- **F1 is always the way back**, not only while its slot holds the capital: from another leader's console the slot of F1,
  leader 0's, is never that leader's, so the arm opens on it full or empty.
- **On a computer's console no hot key can hold anything.** `ArmiesOut::select_army` is asked for army `who * 18 + key` of
  that leader, and a leader has sixteen, so from slot 1 up it clears the selection for every key, ctrl's and shift's too
  (shift's is read).
- **The person's defeat clears `leader_flags & 2` and not `& 1`**, so a leader out of the game is seated on, and alt's way
  back asks `& 2` or the decided bit: a person out of a game still going on has F1 and not alt.

**The build** (`crates/client/src/hotkeys.rs`): `App::seats` is the arm's test, `App::seat_on` the one writer of the four words
(`Input::player`, `Input::play`, `World::console`, `World::fog`'s leader), `App::nation_key` the way back by alt. **What follows
the seat is what reads those words.** `SelectGroup::clear` drops an armed pick on F1's own arm too, as the run has it and
§116.2's reading had not. **The fog**: `WorldMap::render_fog@008cc1f0` draws none under `semaphore & 0x42` or for a player that is
over in a one-person game, so `World::fog_plane` is `None` in a decided game and for a leader out of it.

**What stays the person's own, and what does not**, each by its reader:

- **A saved game**: `WalkDataGame::walk_data@005a2360` walks `who`, and on loading seats the console by the local person's name.
  Ours saves the orders and loads into a new `Input`, the person's seat.
- **A recording**: ours keeps each order under the player it was issued for. The original's playback bit (`semaphore & 0x10`)
  opens every `Fn` too; ours has no playback to look through, and that arm is not built.
- **The end window follows the seat**: `EndGameWin::exec@0083bcc0` and `Game::process_end_game@00591ce0` ask whether
  `Console::who` won. So a window opened again from another leader's console names that leader's fate, and ours does.
- **The next game** opens on the person's seat (`Game::run_solo@00587830` writes `play` and `original_who`).

**The test**: P32's 132 rows of `seats`, eight F keys in six worlds, the eighteen keys on a computer's console plain, ctrl and
shift, and alt's ten digits from there in three; and `an_order_from_another_leader_s_console_is_that_leader_s`, a halt.

**Not established**: which message the original prints, if any, as the console moves; the sounds that follow a seat in the
frames after it (ours polls the new leader's state); that a negotiation left up as alt takes the console home stands;
the playback's own opening (5543a); and whether a building's art should ask the person's own leader (5543b).

## 117. The three chats, the end window's keys and its buttons, and View Playback (item 5497)

### 117.1 A line to all, to allies, to enemies

*Item 5497, 2026-12-22. `tools/recomp/chat_send.py` runs `LeaderOut::issue_chat@006d2c50` whole on run1164's packet, the
`CommandManager::issue_chat` under it too, and decodes the package: 312 rows over twelve tables of live leaders, allies
and muted slots, exit 0 (`~/ron-data/chat-release/run1164-5497-send.tsv`).*

- **The arm** is the box's flag, or the line's first character over it: `*` and `!` to all, `;` to allies, `:` to
  enemies, `@` a fifth word and everyone. The character is dropped, one only (`*;hi` keeps its `;`).
- **Each arm puts a word ahead**, `translated_strings.xml`'s slots 2288, 2289, 2290, 2293 and 3911
  (`input::CHAT_WORD_SLOTS`, read from the install). The spaces are trimmed after the word is on, so a blank line to all
  sends the word alone.
- **Who hears it**: the sender always; all, the allies both ways, or the rest. A mute does not count.
- **The plain box**: everyone whose `chat_status` toward the sender is 0. Of two nations, the line as typed. Of three
  or more, the word its hearers spell: to all where none is muted; to allies or to enemies where they are exactly the
  hearers; else none. No hearer at all is slot 2293's, at any count.
- **Ours**: `input::chat_reach` gives all 48 rows of the line `hi`, the one named among them since item 5545; `driven::chat` 3 cells parting → 0. `chat_status` is
  `Sim::chat_status`, the checksum's own formula of `Game::init_teams`.

**Not built**: a line that begins with a digit or a sign (4250a). ~~One hearer of three nations or more whose kind has a
muted member, where the original writes `<To`, the leader's name and `>` (5497a), and a fifth arm, the negotiation's~~:
both built by item 5545, §117.6.

### 117.2 A decided game's F10 and Escape open the end window again

*Reader C's C7. A reading: `Options::exec@007188c0`'s `OPTION_MENU`, :312 to :323.*

`EndGameWin::exec` in place of `MainMenu::go`, once `semaphore[0] & 0x40` stands (the game decided) or the console's
leader has the defeated bit (`leader_flags & 0x40`). F10 is the option's key; Escape with nothing selected becomes it.
`exec` is whole: the modal stack released again, the focus on Examine Map. So Quit and View Playback are back after
Examine Map, as often as asked, and a decided game has no RESUME and no SAVE GAME. Ours: `App::option_menu`,
`EndWin::exec`. Seen red: `(end window, game menu)` was `(false, true)`, now `(true, false)`, for both keys and for a
person beaten while the rest play on. The test sets that last bit by hand: a resignation alone in a solo game ends it.

### 117.3 The title reads the defeated bit first

*Reader C's C8. A reading: `EndGameWin::exec@0083bcc0`, :115 to :198.* The armageddon's count first (mode 2), then the
console's leader's defeated bit (mode 1), then mode 0, the win. Ours read the win first, and `defeated_by`, which is the
captor and not the bit. A leader beaten whose team then wins reads DEFEAT now. **Mode 2's own title is not built**: ours
says GAME OVER there.

### 117.4 The buttons act on the release, over the button pressed

*Reader C's C15, run: `tools/recomp/end_focus.py`'s fifteen mouse chains on run1164's packet, the message handlers whole
(`SysMessageHandler::OnLButtonDown@00549600` and its siblings). Exit 0, `~/ron-data/end-focus/run1164-mouse.tsv`; its 68
key rows are §111's.*

| chain | the original | ours before |
| --- | --- | --- |
| a click on Examine Map, Quit, View Playback, Game Stats | its arm, at the release | at the press |
| pressed, let go off the button, with a move or without | nothing | acted |
| pressed, moved off and back, let go on it | its arm | acted at the press |
| pressed on one, let go on another | nothing | the first acted |
| pressed off the buttons, let go on one | nothing | nothing |
| pressed, a right click on the map, let go on it | nothing | acted |

It is §115.9's rule on another window: `Window::on_l_button_up@00a54d40` clicks when the release's window is
`internal_capture`. **Overturned**: the reader's `+0x298` is `on_button_up`; the click is `+0x2a8`. Ours:
`App::end_mouse`, `EndWin::held`; `driven::endwin` types the fifteen into ours, 0 part. The game menu's and the
diplomacy screen's buttons still act at the press (5497b).

**Answered, not run**: the button's repeat timer, the tip's text (`HelpBoxWin::on_button_move@0083f1b0`), the host's
clock. The rectangles are poked from the element's `POSITIONING`. A right click on a button stopped the rig and is not
a row.

### 117.5 View Playback: not begun

The button is still refused by name (`Act::NoViewer`). Item 5497's first three steps took its context.

### 117.6 A chat under the diplomacy screens, and the leader's name (run by item 5541, built by item 5545)

*2026-12-22. `tools/recomp/chat_send.py --screen` on run2821's packet of eight leaders: 139 rows, every run returned
(`~/ron-data/chat-release/run2821-5541-screen.tsv`). `issue_chat` with `Options::mode` and `mode_data` poked, and
`IFaceDiploBase::on_key_click@008017f0` on the packet's own two screens, the line put in their edit box.*

| `hi` from leader 0; 1 to 3 in the game, 1 an ally | bits | text |
| --- | --- | --- |
| modes 0 to 19, 19 the overview | 15 | `<All> hi` |
| mode 20, the negotiation, with leader 1, 2, 3 | 3, 5, 9 | `<To` the leader's name `> hi` |
| the same, the leader muted, or the others muted | the same | the same |
| the same, the leader's seat empty (`leader_flags & 1` clear) | 1 | the same, the name still theirs |
| the same, the leader defeated (item 5545's run) | 5 | the same |
| flag 4 in any mode | the same as mode 20 | the same |
| mode 20 with flags 1, 2, 3, 5, 6, or a line's own `*` `!` `;` `:` `@` | as §117.1 | as §117.1 |

- **The arm is asked last but one**: after the five flags, before the plain box. The words are slots 2291 and 2292.
- **Enter on the screen's box** sends with flag 4 in the negotiation and 0 in the overview, empties the box and leaves
  the screen up. An empty box sends nothing; a blank one sends the word alone. Shift, ctrl and alt Enter do nothing.
- **The screen's box has no cheat**: `cheat hi` is a chat, to the one leader or to all. The cheat is `ChatBox`'s.
- **5497a's arm** is run beside it, five tables: the one hearer's bit and the same words, an ally or an enemy alike.
- **A defeated leader still hears, on every arm** (item 5545; `chat_send.py --beaten`, 19 rows, every one returned,
  `~/ron-data/chat-release/run2821-5545-beaten.tsv`): each arm asks `leader_flags & 1`, the seat, and `Leader::defeat
  @006ecb00` clears 2 and sets 0x40. Item 5541 ran the seat's bit clear and called it "out of the game".

**The name** is `LeaderData::get_name@006daa70`: the seat's `Player::name`, player 0's for a slot no seat holds. A
computer's is `Player::generate_name@006ee3c0`'s: of its nation's `<LEADER>`s, the one at (the game's seed + the
computers of that nation in the seats before) modulo their count. `tools/recomp/player_names.py` holds that to every
packet on disk: 208 read (5 are cut short), 392 seats of 23 nations, 0 part, on two seeds. `Game::init_rules_and_teams`
calls it as a game starts, for each seat no person holds (a reading), so a name chosen on ours' page does not stand.
**Held to every capture that prints `GAME INFO`** (item 5545, `lobby::tests::the_names_of_every_capture_on_disk`): 1,508
captures of 709 blocks, 3,215 computers' seats on three seeds, 42 of them not their nation's first, 0 part.

**Ours**: `Input::chat_screen` is the screen `App::diplomacy` has up, set as each event is fed; `chat_reach` answers
nothing, a slot's word or a leader's name; `lobby::Choices::names` is the rule, set as a game opens. `driven::chat` types
the 28 key rows with nobody muted into the window, on run2821's first four seats: **9 parted before the build and 2 do**
(`SCREEN_PARTING`), `123 go` on either screen, which is 4250a's.

| rows of the 9 | the original | ours before | what mended it |
| --- | --- | --- | --- |
| 3, the negotiation: `hi`, a blank, ` hi ` | the one leader, named | everyone, `<All>` | the build |
| 2, `cheat hi` on either screen | a chat | the cheat | the build |
| 2, leader 2 defeated in ours | a hearer | a hearer | **the row**: its original side was an empty seat's |
| 2, `123 go` on either screen | sent as typed | nothing | open (4250a) |

**What is not established**: which window the keys reach first when a person types there (`on_key_click` was entered
itself); Escape and F9 on the screens; the flood guard; what becomes of an open line when the game ends under a screen,
where ours sends it as the common line (`App::end_opened`); a seed of 2^31 or more in the names' rule. An empty seat between two
seated ones is a row of `chat_reach`'s test and no game of ours: the page's seats have no gap.

## 118. The hit test as a grid, and the cells that part (item 5527, `docs/CLIENT_FIDELITY.md` F09)

Of 129,600 cells, 2,304 parted with a city selected and 16,191 with nobody, as item 5527 found them; **since item 5538's
build (§118.5) 316 and 16 part, since item 5542's (§118.6) 16 and 16, and since item 5550's (§120) none.** Every row below is a run on both sides; none was named ahead of it.

### 118.1 The two halves

- **The original's**: `tools/recomp/mouse_capture.py <install> <packet> <out.tsv> --grid 4` asks
  `Window::get_mouse_window@00a4ede0`, whole, at every fourth pixel of 1920 x 1080 with every capture clear, and writes
  a row a rectangle of cells one window takes: its class, its parent's, its own rectangle, its `id`, and a button's
  `option`, `index` and `flags`. 39 s for the two packets side by side. The tables are
  `~/ron-data/mouse-capture/grid-1164.tsv` (33 windows) and `grid-1575.tsv` (22), never in git.
- **Ours**: `driven::grid` plays each packet's own game (the lobby of its log's `GAME INFO`) to the packet's frame,
  puts its selection up and asks `App::hit_test` at the same cells. A class with no window of ours parts by its name.
- **It can fail**: `IFaceGarrison` moved right by one cell in ours, `run1164 part: found and not pinned
  [("IFaceGarrison", "Right", 40)]`. The pins hold both ways: a build that mends a row goes red until it is pinned again.

**run1164's packet has a city selected, not a unit**: slot 0's building 2000, type `0x19e`. §115's chains poke a unit into
the select group, and the panel on the screen is the city's. It stands at 1,200 damage of 1,200, waiting for a capture,
in both.

### 118.2 The cells that parted, as found (before §118.5)

| the original's window | ours | run1164 | run1575 |
| --- | --- | --- | --- |
| the help button, option id 126, (1873, 4) to (1894, 21) | the console | 25 | 25 |
| the menu button, 89, (1894, 4) to (1916, 21) | the console | 25 | 25 |
| `display`, 317, (1906, 917) to (1917, 1078) | the console | 120 | 120 |
| the mini library's button, (911, 25) to (1010, 36) | the console | 50 | 50 |
| the minimap's four, 97, 98, 93 and 95 | the minimap's frame | 404 | 404 |
| the resources strip's three, (3, 3), (20, 4) and (133, 24) | the strip | 185 | 185 |
| the minimap's frame, on the quad's edge | the minimap | 16 | 16 |
| two of the queue column, (1847, 135) and (1847, 180) | the console | 300 | |
| the city's five cells | the options' panel | 500 | |
| the selected panel's button, (688, 939) to (748, 974) | that panel | 135 | |
| the options' panel | two boxes of ours' own | 544 | |
| the console, where the options' panel is hidden | the options' panel | | 3,120 |
| the right parent, where its two panels are hidden | the garrison's | | 9,360 |
| | the selected | | 2,886 |
| **all** | | **2,304** | **16,191** |

Beside them, 224 cells of run1164's are a button on both sides and not the same one: two of the city's cells under one of
ours' boxes. They are pinned apart and not counted.

What each is, for the build:

- **The minimap's four buttons are laid by nobody in ours.** `frame::drawn_buttons` hands `frame.buttons`, kept as
  (x, y, width, height), to `at_bar`, which reads corners: each comes out with a height under 0 and contains no pixel.
  §115.10 counted them as laid. The six of the bar's that agree are `pause` and the right side's five.
- **A city at no hits loses its cells in ours.** `slots::selected` asks `health > 0`, and the original's panel keeps its
  five; ours' own boxes then stand over the panel.
- **The hidden panels** are reader D's D2: `bar_windows` lays them whatever is selected. Over the right parent the two
  sides differ in name alone, both taking the mouse and doing nothing (§115.8); over the options' 3,120 cells a click is
  the world's in the original.
- **The queue column's two** hold slot 1's buildings 2033 and 2039, types `0x214` and `0x20f`, and not an entry of the
  seat's queue: ~~which loop lays them is not read~~ the second, the rivals' wonder sites (§118.6).

### 118.3 What the two packets cannot show

| the state | what would put it on the grid |
| --- | --- |
| the score list at `stat_mode` 0 (D4) | a packet under a profile at 0; both here are at 1, which lays no spot |
| the `~` console's rectangle (D5) | a packet with it open; `console_win` is null on run1164's |
| a modal window open | no capture: the instrument's `N` (`set_modal(2)` run whole), then the grid; ours would ask `mouse_window`, since `hit_test` is under the modal |
| a citizen's panel; a Market's; a Farm's | run on both sides (item 5540, §118.6): run1936, run1900, run1923 |
| the Library's; the buildings' (`0x1ab`) | **not found where §118 looked**: run1935's, run870's and run1893's packets show a city's five cells in `IFaceOptions`, not the window their group's type names: the window is the stale one (§118.6). run2821's is a city's too, nine more buttons in its selected panel |
| two units or more; an unfinished building; another player's | none of the 208 packets shows one (item 5540, their panels' shown words): a reading (§118.5) |
| an open build page; the diplomacy screen | no build page found; run1923b's packet has the diplomacy screen, modal, its rectangle still below the screen (`grid-1923b.tsv`) |

A packet's selection was read, and not whether its game stands up in ours: the packets with orders need their orders.

### 118.4 What is not established

- run1575's human sent diplomacy orders that ours' game here does not play; no window of the 22 shows one.
- Another size than 1920 x 1080, and what lies between the fourth pixels.
- That the original's answer over a button of the bar is the same with a stroke held: every capture is clear.
- ~~Which loop lays the queue column's two~~ (§118.6); ~~the 16 cells of the minimap's edge (the quad against the original's shape)~~: the half pixel, not the shape, and 0 now (§120.1).
- §118.5's readings and §118.6's, listed there.

### 118.5 Built: the panels the selection shows, and the buttons nobody laid (item 5538)

**2,304 to 316, and 16,191 to 16**: the queue column's two (300) and the minimap's edge (16 a packet). The 224 cells that
were a button on both sides and not the same one are 0.

**The panels.** `IFaceMain::update_visibility@00809980` hides every one, then asks the console's select group
(`frame::panels`; `the_panels_follow_the_selection`):

| the selection | shown |
| --- | --- |
| nothing | none; a good or an item of the map's (`good_ox`, `item_ox`): the options' and the selected |
| anything | the options' and the selected |
| one object, the console's, an ally's, or a building it has infiltrated; a building finished | the garrison's too |
| two captains or more | no garrison's: `position_windows@00809250` hides it |
| a Library (`0x1b3`), finished, in a city | its own window in the options' place, no garrison's |
| a Market (`0x1b4`), `0x1ab` to `0x1b2` | their own window, on the options' rectangle |

Diff-backed: nothing, one city, and since item 5540 one citizen, one Market and one Farm (§118.6). **The rest is one reading**: a group, a good, another's, an
unfinished building, the Library's window (laid here as `left_window`, (0, 917) to (316, 1080)). **Not built**: the
display's reveal (`semaphore & 0x50`); a group of Libraries alone; two captains' selected window, which
`position_windows` makes as wide as the parent, so there ours answers the parent, which does the same (nothing); the air
garrison's (`0x15f`, `0x1bf`), which is the garrison's in ours.

With nobody selected, a click, a box and a notch at (120, 1000) are the world's
(`nobody_selected_the_hidden_panel_is_the_world_s`).

**A city at no hits.** `SelectGroup::make_options@00716320` asks its group's member and no hits. A razed building goes
by `Object::close@00647160`, whose last write zeroes its flags (`+8`), so ours asks `alive` for `health > 0`, in
`slots::selected` and in the selected panel's four readers. **So both the drawing and the click move**: a city waiting
for a capture draws and presses its five cells and its panel, and ours' two boxes no longer stand over them. A razed one
draws and presses nothing.

**The first row is cut.** The options' first cells stand at y 916 and their window at 917: the row above is the console's
(46 cells, hidden until the cells were laid). A cell's press rectangle is cut by its window; its picture is not.

**The buttons**, each a button to the mouse and with no act built (`frame::drawn_buttons`):

| button | its rectangle | drawn in ours |
| --- | --- | --- |
| the minimap's four | as before, read as x, y, width, height | yes |
| help, menu | `interface.xml`'s, off the screen's right | yes |
| `display` | `interface.xml`'s, off the bar's right | yes |
| the strip's three | `adjust_rects`' own, with the strip | yes |
| the selected panel's `object`; one a member for a group | `interface.xml`'s, off `right_window`'s corner | yes |
| the mini library's | 99 by 11, at y 25, centred; **the half pixel's rounding is pinned at 1920 wide alone** | **no** |

Fourteen chains join the 183 (`laid()`; 197 chains, 0 off their pins): on seven of the buttons, a right click is the
button's, runs its parent's right click (vslot `+0x2d8`, recorded and not run) and orders nothing, and a cycling right drag let go there leaves `dragging` 2 and orders nothing. The mini
library is shut in every packet read; opened, its window and its five buttons are not built (`toggle@00813860`).

### 118.6 Three more selections, and the queue column read (item 5540)

**§118.5's rule holds on five selections, two before.** No panel parted. The cells that part, of 129,600:

| the packet, all three on 3,294 | its panel | as found | now | what parted |
| --- | --- | --- | --- | --- |
| run1936 | a citizen's | 148 | 16 | the idle citizens' button, dark: 132 |
| run1900 | a Market's | 2,096 | ~~301~~ 16 (item 5542) | the window's name, 1,795; two of the queue column, 285 |
| run1923 | a Farm's: no cell | 148 | 16 | the idle citizens' button, dark: 132 |

The minimap's edge is 16 of each, ~~pinned~~ 0 since item 5550 (§120.1). Each game is ours' own, stood up on the packet's frame, with no order in it.

- **The dark button takes the mouse.** `IFaceMiniMap::update_visibility@008154c0` disables it and sets its `flags & 8`,
  which `on_redraw` draws nothing on; it stays shown, and the hit test answers it (`flags` 0x9 in both tables, 0x1 where
  it is lit). `frame::drawn_buttons` lays all four now.
- **`IFaceMarket` is the options' window to the mouse**: its table is `IFaceOptions`' but for the deleting destructor,
  `on_redraw`, `on_button_redraw`, `init`, `setup_selected` and `setup_sizes`. The grid names the two as one.
- **Of a packet's group and its panel, the panel is the stale one**: run1935's and run1936's keys came on 3,292, the
  packets on 3,294 hold the new group and the old panel, and the photographs of 3,295's draw show the Library and the
  five citizens (`docs/RUNS.md`). run1936's grid is so one citizen's, the first key's.

**The queue column, read (item 5540) and laid (item 5542, `client/src/frame/column.rs`).** `IFaceMainBase::setup_progress_buttons@0080db10`, on every rendered frame
after `free_all_buttons`, so nothing else empties it. `tools/recomp/column.py` reads what it laid off each packet
(`~/ron-data/mouse-capture/column.tsv`): **208 packets, 101 with a column, 420 buttons, 1 to 34 a column, 0 off the rule
below in rectangle, top or order.** Seen red: seven in the first column parts 90.

*The rectangles*, at 1920 wide: 61 by 39, the first at x 1847, 45 px a button down, 67 px a column to the left. **The
first column holds six and every later one seven**: the count is raised before it is asked, and a new column starts at
0 with its first button laid.

*The top* is `draw_timers@0080b060`'s answer, and that runs first: 45, and more for each timer over it.

| the timer | px | the condition | ours has it as |
| --- | --- | --- | --- |
| the rush rules' line | 32 | `rush_rules` past 8 and war still barred | `war_allowed`, `lobby.rush_rules` |
| a capital's clock, one a living leader | 44 | `elimination` 1, `lost_capital_timer` | `leaders.endgame` |
| the Armageddon clock | 90 | `Game::armageddon` not 0 | `combat.nukes.armageddon` |
| the wonders' clock | 44 | `victory` 0, `wonder_winning` answers one | `Sim::wonder_winning` |
| the territory clock, the first leader's | 44 | `victory` 0, `popwin_timer`, and its team's share stands | `ai.ai[i].popwin_timer` |

In no packet, and so one reading: the time limit's and the musical chairs' (44 each, `victory` 4 and 5), an alliance
broken (44; `ALLY_TO_WAR_DELAY` is −1, so never), the assassin's target line (`team_style` 2), a line a leader with an
offer to the seat and one blank after them, and the `scene` flags' debug lines. Ours draws none of these timers.

*Who is in it*, in this order, all of it under `prefs & 0x40` (set in the 208 packets, as in `prefs::DEFAULT_PREFS`):

1. **The seat's own queues**: its active buildings by index, each queue from its head. An entry is left out when it is a
   unit or a building the leader already has (`tech` bit set: plain training), or a spell past the head. What shows is
   research: ages, techs, a unit's upgrade.
2. **Every living leader's unfinished wonders**, from the seat round: its own from the placement, another's once
   started. Within a leader the order is `unbuilt_wonders`' list, which appends and fills a hole with its last; ours
   keeps no list, and a count off the buildings gives the same rectangles.
3. **The rivals' Libraries**, from the seat's next round, each rival's first active one in a city: the four final techs,
   from `0x243`, always; an age only when the seat has infiltrated a Library of theirs, or while the rush rules
   bar war. An observer's arm shows more and is not read out here.

run1164's and run1900's two are arm 2. **An entry of a queue is a tree id in ours and a `TypeIndex` in `column.tsv`**
(579 is 578): the two are not compared raw.

**Built: a button to the mouse, and nothing drawn.** `frame::drawn_buttons` lays the rectangles; ours paints neither the
buttons nor the timers over them (parked 5540a), and a press on one is the button's and does nothing. run1164 316 → 16
and run1900 301 → 16, the minimap's edge. **Four more columns, each in the packet's own game stood up in ours, 62
buttons of 62** in owner, object, type and rectangle (`driven::grid`'s four `a_column_*`; a leader's sites compared as a
set, for the list's order is the original's own):

| the packet | buttons | what it holds |
| --- | --- | --- |
| run2268, 3,152, eight seats | 34, five columns | the seat's own final, 26 sites of seven rivals, seven Libraries' finals |
| run2230, 2,636 | 16, three columns | 16 sites of seven rivals |
| run1852, 4,582 | 8, two columns, the top at 179 | sites under the timers |
| run854, 3,301 | 4, the top at 77 | three sites and a Library's final, under the rush rules' line |

The first three are recordings' playbacks: their games stand up only with the recording's orders given to the runner
(without them every site parts), and their log is `gamelog_p.txt`.

Red: seven in the first column parts three of the four, a rival's unstarted site shown parts run2230. **Not diffed, one reading**:
the ages of a rival's Library (infiltrated, or under the rush rules), ~~a unit's upgrade~~ (diffed on run870, §123, with
the seat's own techs and what it trains) and a spell in the seat's queue, a building the seat already has,
the seat's own site before it starts, the territory clock's share (ours asks the timer alone, which the victory check stops
on the frame the share fails), another width than 1920. **Not built**: an observer's arm.

## 119. Five arms the readers ran (item 5526, `docs/CLIENT_FIDELITY.md` F38, F41, F06; `docs/PLAY.md` P21)

Found by the pass's readers C and D (2026-12-22), each red first by a press at `App::deliver`. The sixth, a chat under
the negotiation screen (C12), is neither run nor built.

### 119.1 The end window asked for while it is open

`EndGameWin::exec@0083bcc0` :70 returns while `Window::modal == &end_game_win`. **Run** (`pass-1232/c/endmenu.py`,
run1164): F10 from the `~` console goes the whole route, `exec` is entered, the focus stays 0. Ours ran the opening again
and put the focus back on Examine Map, so F10, Escape, Space examined the map: trail `xx--` against `x---`. Now
`App::option_menu` returns there. The test is on the top modal window: with a chat box or the diplomacy screen opened
over the end window, `exec` runs again (a reading of the same line).

### 119.2 A box under the console is released

`exec`'s loop (:71 to :73) releases every modal window, a chat box under the `~` console with them (**run**,
`pass-1232/c/under.py`). In ours the console clears `Input::console` for the key it forwards, so `Input::release` took
its other branch and left `Input::under`. It asks `under` first now; the console's own line stands.

### 119.3 A key the map holds no entry for does nothing

`KeyMap::lookup@007d4780` compares the whole key, and `exec_keymap(KEYMAP_NONE)` has no arm. **Run** on shift F10, shift
Escape and ctrl Escape. In ours an arm matched the named key or the character alone. `wholekey::BOUND` is the 78 virtual
keys the install's `default_keys` binds in a mode a game's panel reaches, each with its modifiers, checked against the
install; `App::game_key` returns on any other.

**The count**: every whole key with no entry, with nothing and with a Citizen selected, live, decided and under the
menu: 1,476 presses, 0 act. **Before the build 391 of the first 1,416 acted**; the other 60 are the ten whole keys only
the script editor's mode binds, added to the sweep with the build, their red not counted. What acted: Pause under every modifier (an order), `=` and `-` under shift or ctrl (a speed
order), ctrl P (the pause), Escape, PageUp, PageDown and Home under modifiers, ctrl shift Q (the quit question), and any
unbound letter in a decided game, which cleared the armed pick.

**The other F keys under a modifier**: F1 to F8 are the hot keys plain, shift, ctrl and both, and nothing under alt but
their debug entries. F9 is the diplomacy screen plain alone; shift F9 and ctrl F9 are bound only in the script editor's
mode, which no game's panel reaches. F10 is the menu plain alone; ctrl F10 is another entry, the objectives (88, option
93), whose run left the packet: it opened the menu in ours and does nothing now, the window not being built.

### 119.4 A pick let go in a decided game

`Options::picked_spot@00721c40` :399 returns under `semaphore[0] & 0x40`, ahead of every arm and every `reset`, so **the
pick stays armed**. A reading. Ours issued the move and the building; `Input::picked_spot` returns there now, for the
pick, the garrison, the craft and the placement alike.

### 119.5 The reveal is read live

The display reveal is `semaphore[0] & 0x42` at each call (`Console::find_good@007c54c0` :48 and :96;
`Console::on_left_up@007cde90` :317, :547, :594, :636), and `0x40` is the decided bit. Ours read the fog once, as the game
started. `App::read_reveal` writes `Input::reveal` ahead of each event and each present: no fog drawn, or the game decided.

`WallOut::is_force_construction@0063e220` exits besides on the seat's `flags & 0xd0`, the seat out: `Input::out`, off
`leaders.defeated`. **Run**: `force_site.py`'s two new cases, `G` (`semaphore[0] | 0x40`) and `x` (the seat's
`flags | 0x40`), on run2538's 464 rows and run1992's 432: no building is a site under either, the eight older answers
unmoved, and ours gives all 8,960 (4,640 and 4,320).

### 119.6 What is not established

- C12: a chat sent with the negotiation screen up (`LeaderOut::issue_chat@006d2c50`'s arm for
  `DIPLO_NEGOTIATE_OPTIONS`), read and never run.
- Whether the fog is still drawn over a decided game: the drawing readers of the bit were not asked, and ours draws it.
- `flags & 0xd0` holds `leave_game`'s `0x10` as well; ours has the defeated leader alone. A tournament is not carried.
- Entries bound and not built whose key runs a neighbour's arm in ours (parked 5526a).

## 120. The minimap's edge: the hit asks the pixel, and so does the order (item 5550, `docs/CLIENT_FIDELITY.md` F09)

### 120.1 The hit test, built

`WorldMap::check_mouse_accept@008c7cb0` :27 and :31 converts the integer pixel and asks two triangles of
`mouse_check_verts`; ours asked `x + 0.5, y + 0.5`. `minimap::on_quad` asks the pixel itself now, through
`App::on_minimap`, for the hit test and for the follow's drop (`App::map_refuses`, the same function's :118). An order's
point stays `App::minimap_point`'s, so the two questions no longer share an answer.

**§118's grid: 16 parting cells to 0 on each of the five packets**, red at 16 each with the pins taken off first.

**At every pixel, not every fourth**: the original's function run on run1164's packet over the minimap's box and two
pixels round it, 53,295 pixels.

| ours' question | parting pixels |
| --- | --- |
| the half pixel, as it was | 324 |
| the pixel, on or inside the four edges exactly | 32 |
| the pixel, in the original's `f32` operations | **0** |

The 32 are on the lower left edge, (0, 80) to (158, 159) in the minimap's own window: the sum of the two weights rounds
past 1 there and the original refuses them. `on_quad` keeps those operations, and
`the_hit_test_is_the_original_s_at_every_pixel` pins the 32 by their `x` (red with 0.0001 of tolerance on the sum).

### 120.2 The order's point: no half, and not through the quad. Asked here, built in §127

**The original adds no half.** `WorldMap::on_right_up@008c7050` :36 takes `get_mouse_loc@008d26a0`, which hands
`Window::last_mouse_x` and `last_mouse_y`, whole pixels, to `RenderWindow::mouse_to_xy_plane@007f16a0` under the minimap's
own camera; that function's two lines are `(px + px) / render_width - 1` and `1 - (py + py) / render_height`. The trader's
two points (:124, :127) and the camera's follow (`update_world_map@008d2ba0`) go through the same call.

The value both sides hold is run1061's right click at (433, 1021), whose dump prints `process_move_to 24677 39605`:

| the point at (433, 1021), an extent of 46,080 | x | y |
| --- | --- | --- |
| the original's order (run1061) | 24677 | 39605 |
| `mouse_to_xy_plane` run on run1164's packet | 24677 | 39605 |
| the minimap's camera at the whole pixel, 317 by 159 | 24677 | 39605 |
| ours' quad at the whole pixel | 24664 | 39579 |
| **ours, `App::minimap_point`: the quad and the half** | **24883** | **39651** |

So ours is off by two things. The half is the larger; the quad is the other, for its corners are whole pixels and the
camera's are not. Over every 97th pixel or so of the quad on run1164's packet, the worst difference on an axis from the
original's: **343 units for ours, 204 for the quad at the whole pixel, 1 for the camera** (a tile is 192). The mend is
`minimap::minimap_camera`'s inverse at the whole pixel, for `minimap_point` and for `minimap_look` (parked 5550a).

**How it was run**: `mouse_capture.py`'s `Rig`, `check_mouse_accept` and `mouse_to_xy_plane` called directly (`this` the
world map, and `+0x270`), `active_camera` poked to the world map's `+0x808` with its updated byte (`+0xb1`) set, and
`setup_render_window@008cbad0` answered. The packet's `render_width` and `render_height` are 0, so **317 and 159 were
poked**: run1061's printed order is what says they are right, the only one of nine sizes tried (316 to 318 by 158 to 160)
that gives its two numbers.

### 120.3 What is not established

- The hit test's rounding at another frame size: the quad's corners are moved whole there, and only 1920 x 1080 was run.
- An order's point on a map that is not 46,080 square~~, and the 1 unit the camera's form still parts by on some
  pixels~~ (0 in the original's order of operations, §127.2).
- ~~That a person's order over the minimap goes where the original's does~~: it does not, by up to 343 units (§120.2,
  parked 5550a); since item 5557 it does (§127). ~~A pixel now the minimap's whose half falls off the quad, on the right
  and lower edges, still issues nothing in ours; the original's own bound is the map's (:65 to :67)~~: ours' too, §127.3.

## 121. Reserved for the next item on the client track

A stub the pass lands so two client items' sections never touch adjacent
lines (DECISIONS 192 §3): the booking assigns it by number in the queue's
own words and edits nothing here; the item's worker renames the heading
and writes the section in the stub's place.

## 122. Reserved for the next item on the client track

A stub the pass lands so two client items' sections never touch adjacent
lines (DECISIONS 192 §3): the booking assigns it by number in the queue's
own words and edits nothing here; the item's worker renames the heading
and writes the section in the stub's place.

## 123. The queue column on a queue that holds something to leave out (item 5553)

**The rule stands, and nothing was built.** §118.6's arm 1 leaves out of the seat's queues a unit or a building the leader
already has. On the six packets ours' column had been compared on, no queue held one, so a `researched` that always
answered true passed every test (reader D's D5). Five more packets hold 23 entries, 18 to leave out, and **ours' column is
the original's on all five, 6 buttons of 6**; with §118.6's, 68 of 68. The packets the column is compared on: 6 → 11.

| the packet | seat | its queues, by `TypeIndex` | the original shows | ours |
| --- | --- | --- | --- | --- |
| run870, 901 | 0 | 170 had, then 75, a unit's upgrade, at one Barracks | 75 | the same |
| run1823, 7,934 | 3 | 553; 50 five times, 52, 227, 187 had | 553 | the same |
| run1827, 10,206 | 3 | 583, then 58 had behind it; 50 had | 583 | the same |
| run1844, 11,687 | 3 | 546; 63 had | 546 | the same |
| run1857b, 17,341 | 3 | 576; 99 twice and 230 four times had | 576, and leader 2's site | the same, the top at 89 |

- **The queues are compared before the column**, entry by entry with the `tech` bit, so a red says which of the two parted.
  Theirs are `tools/recomp/column.py --queues`, which reads what `IFaceMainBase::setup_progress_buttons@0080db10` reads.
- **The games.** run870's is a console script, staged as a chapter's walk stages it; the other four are one game, the 2017
  sample (`docs/RECGAME.md` §7), its recording's packages given to the runner. Both start from the capture's `GAME INFO`
  block and not through the page: a page seats leader `n` in slot `n`, where the sample's slot 0 is leader 3, and opens on
  frame 1, past run870's `!ai off` on 0. The rectangles use the page's preferences.
- **run1857b's packet is whole.** The one cut short is run1857's, which is not counted.

**Seen red**: `researched` always true, on each of the five and on none of the older four. A unit always left
out, had or not: run870 alone. **A building never left out passes all eleven**, the arm below.

**What is not established**: of 208 packets on disk **none holds a building or a spell in the seat's queue**, so a building
already had, and a spell past the head, are one reading each.

## 124. Reserved for the next item on the client track

A stub the pass lands so two client items' sections never touch adjacent
lines (DECISIONS 192 §3): the booking assigns it by number in the queue's
own words and edits nothing here; the item's worker renames the heading
and writes the section in the stub's place.

## 125. Reserved for the next item on the client track

A stub the pass lands so two client items' sections never touch adjacent
lines (DECISIONS 192 §3): the booking assigns it by number in the queue's
own words and edits nothing here; the item's worker renames the heading
and writes the section in the stub's place.

## 126. Reserved for the next item on the client track

A stub the pass lands so two client items' sections never touch adjacent
lines (DECISIONS 192 §3): the booking assigns it by number in the queue's
own words and edits nothing here; the item's worker renames the heading
and writes the section in the stub's place.

## 127. An order on the minimap goes through the minimap's camera (item 5557, parked 5550a)

### 127.1 What was built

`Camera::mouse_to_ground` (`crates/render`) is `RenderWindow::mouse_to_xy_plane@007f16a0`'s parallel arm on the plane
`z = 0`, in its `f32` operations and in the listing's order. `minimap::to_world` calls it on `minimap_camera`, a window
317 by 159, at the whole pixel. It has no bound; each caller keeps the original's own:

| the caller | what it asks | its bound |
| --- | --- | --- |
| `App::minimap_point`, the release's order | `on_right_up@008c7050` :36 | off the map, nothing: :65 to :67 |
| `App::map_right_up`, the trader's press | :124 (`down_x`, `down_y`) | none |
| the same, the trader's release (:127) | the release's point again | the order's, met before it |
| `App::minimap_look`, the press's jump and the follow | `update_world_map@008d2ba0` | held to `[0, extent]` each way |
| `App::on_minimap`, the hit test | `minimap::on_quad`, unmoved (§120.1) | the quad |

The quad's two inverses (`to_world`'s old form and `to_world_held`) are gone; the quad still draws.

### 127.2 The value diff

The original's side is what `mouse_to_xy_plane` answered on run1164's packet in item 5550's run, the 19 rows that run
printed whole; it is `driven::map_right`'s `POINTS`. The run's other rows were kept only as their worst difference.

| the pixel | the original | ours before | ours now |
| --- | --- | --- | --- |
| (433, 1021), also run1061's printed `move_to` | (24677, 39605) | (24883, 39651) | (24677, 39605) |
| (489, 1061), the worst before | (44351, 43047) | (44694, 43108) | (44351, 43047) |
| (492, 1037), §120.2's 1 unit | (37852, 35678) | (38150, 35736) | (37852, 35678) |
| the worst on an axis, 19 rows, the order | | **343** | **0** |
| the same, the camera's follow | | **343** | **0** |

§120.2's 1 unit was its closed form's, not the camera's: in the original's order of operations none is left on the 19.
Both tests were red first, at the middle column.

### 127.3 The edge

The quad and the camera's map are not one shape. Of the 25,212 pixels the hit test gives the minimap, **50 name a point
off the map**, three corners and 47 of the lower left edge: the original orders nothing there, and neither do we. The
camera's follow at one is held to the map. **118 pixels on the two upper edges are on the map and not the minimap's**: a
press there is the main view's, and a stroke that began on the minimap and is let go of there orders, since the holder
takes the release. The counts are ours' own over the box, pinned by `a_minimap_pixel_off_the_map_orders_nothing`.

### 127.4 What is not established

- A map that is not 46,080 square, where `minimap_camera`'s distances are an assumption, and another frame size.
- The 19 rows are on rows 979 to 1061. Over the rest of the quad the closed form was within 1 unit of the original
  (§120.2); the built form was not compared there.
- That the original orders nothing at the 50 pixels, and that it orders at the 118, are readings of :65 to :67 and of the
  capture (§107.2), not runs.
- `y_tan` as `x_tan` by `view_ratio`: the ratio is 1 on this camera, so nothing here tells.

## 128. Reserved for the next item on the client track

A stub the pass lands so two client items' sections never touch adjacent
lines (DECISIONS 192 §3): the booking assigns it by number in the queue's
own words and edits nothing here; the item's worker renames the heading
and writes the section in the stub's place.

## 129. Reserved for the next item on the client track

A stub the pass lands so two client items' sections never touch adjacent
lines (DECISIONS 192 §3): the booking assigns it by number in the queue's
own words and edits nothing here; the item's worker renames the heading
and writes the section in the stub's place.
