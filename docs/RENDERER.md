# The renderer

*2026-11-06. It began as a proposal, not a decision, and it has been the
renderer's specification, amended in place, since items 4018 and 4026 built
from it: Ramon decided what phase 4's first items were, and this document is
what he decided from. Every choice below is
marked **Choice**, with the alternative beside it. Nothing here was built
when it was written; item 4018 built the camera (§3.4), item 4026 the draw
list (§3.5).
Written by a worker on Opus 5.5 from the tree at `4314ac355`.*

**Why now.** Entry 29's three counters stand (`docs/DECISIONS.md` entry 29;
the seventieth pass ratified them, entry 110 §3): the long captures run
24,000 of 24,000 frames on both maps, the blind list is at open 0, and the
widening ledger closes by construction. By entry 29's letter, phase 4 opens.
Entry 110 §3 put the opening to Ramon, and he said go on 2026-11-06.

**How this was established.** The worker read `CLAUDE.md`,
`docs/DEBUG_VIEWER.md`, `docs/DECISIONS.md` entries 29, 38, 100 and 110,
`docs/FORMATS.md`'s model, animation and install sections, `docs/ORACLE.md`'s
camera and screenshot notes, and the parts of `crates/sim` and
`crates/rondata` a client would read: `Sim`, `Unit`, `Building`, `World`,
`anim::Guy`, `diff::run_traced_observed` and `debug_view::Window::observe`.
The function addresses come from the decompile index. The asset file counts
in §3 come from listing the install's directories, not from their contents.
Nothing has been run, and no claim here is diff-backed yet. Section 7 lists
what is still open.

## 1. Scope

**What the renderer is.** It is a thin client over observed simulation state,
as `CLAUDE.md`'s architecture section says. Each tick it reads a snapshot
from the simulation (§2) and draws it. It never writes anything back. The
simulation does not depend on it: `sim` keeps no graphics, windowing or async
dependency, and must still run inside a `#[test]` with no display attached.
The renderer is the **only** place art lives, and it can be swapped. Phase
6's asset swap replaces the renderer's asset layer and leaves the simulation
untouched.

**The original made the same split, in name.** The executable keeps its
drawing in `*Out` classes beside the simulation classes. The export holds 501
functions across 60 of them: `TerrainOut` 142, `GroupOut` 33, `UnitOut` 21,
`GuyOut` 9, `BuildOut` 7, and so on. `GuyOut::draw@005dc490`,
`UnitOut::draw@00615b80` and `BuildTypeOut::draw@00634060` are the draw
entries for a figure, a unit and a building type.

The split leaks, so a function's class name does not settle which side it is
on:

- `TerrainOut::find_tcoord_z@008544a0` is simulation state. It answers the
  tile heights `sim::world` pins.
- `TerrainOut::terraform_for_building@00875210` rewrites that height grid.
- `RiversOut::calculate_all` is map generation (`docs/MAPGEN.md`).

The rule here goes by data flow instead. Anything whose output changes a
later frame belongs to the simulation, whatever its class. Anything that only
turns state into pixels belongs to the renderer.

**What the renderer does not reproduce.** The original draws with `float`
transforms (`GuyOut::draw` builds `Transform<float>` locals). The renderer may
use floats freely: the no-float rule binds the simulation, not the client.
What the renderer must never do is hand a float back, cache a value the
simulation reads, or decide anything the next tick depends on.

**In scope for the first items:**

- A **replay viewer**: the simulation's own run of a scored capture, drawn
  tick by tick from a start dump and the capture's order stream, with no
  human input.
- A **camera** that reproduces the original's projection (§3, §5).
- **Terrain** from the simulation's height grid and cell land types.
- **Figures and buildings** at their simulated positions, facing and
  animation clocks.
- **Territory borders and fog** for one chosen viewer, read from the
  simulation's own grids.
- **The original's assets**, read from the user's install at runtime.

**Out of scope until something books it** (each is a §7 question):

- **Input that issues orders.** Selecting and panning are client concerns
  and cheap. Turning a click into an order means producing the original's
  command packages. That is the order stream's job (`rondata::input`), and
  today it replays recorded orders rather than minting new ones. A playable
  client is a later item, not a first one.
- **The `iface*` windows**, which are cut from v1 (`CLAUDE.md`, phases). Any
  heads-up display beyond a debug overlay waits for a decision.
- **Sound.** Pixels are the first oracle.
- **Starting a game without the original.** The simulation loads its world
  and starting units from the original's start dump (`docs/MAPGEN.md`,
  introduction; §15 for the map chain built so far). So a first renderer can
  only show games the original has started. That is enough for the oracle
  work in §5, and not enough for a game.
- **Conquer the World, the editor, triggers and multiplayer**, which stay cut
  as `CLAUDE.md` says.

**The lab's viewer stays a diagnostic.** `docs/DEBUG_VIEWER.md` §1 calls it
"not phase 4's game client", and this proposal keeps it that way.

- Its job is to show the original and the port side by side, after the
  harness's corrections, on logged frames only.
- A client's job is to show the port alone, every tick, with no dump.

The two share one thing: the observer seam, which §2 generalises.

**Choice: replay viewer first.** *Alternative:* a playable client against the
AI from the first item. That needs order minting, which the simulation does
not expose, and a game start without a dump, which it cannot do. Both would
come before a single correct pixel.

## 2. The observed-state interface

### 2.1 What exists

**The observer.** `rondata::diff::run_traced_observed`
(`crates/rondata/src/diff/harness.rs`) is the one read-only view of
simulation state today. After each comparison, `Replay::step` calls
`observe(&Built, &Frame, &FrameResult)`, and the callback holds only a shared
reference. Three properties matter here:

- **It fires on logged frames only.** `step` ticks forward to the next
  `FRAME` record and observes once. A client needs every tick.
- **It sees corrected state.** `Built::tick` installs the original's random
  word, and the figures' clocks, on every frame the dump traced. The pairs'
  games are uncorrected from frame 1 by construction (`docs/DECISIONS.md`
  entry 100 §4). Whether the 24,000-frame long captures install anything
  past their start block is not established here (§7).
- **It needs the whole log.** The harness reads every frame's dump to compare
  against. The debug viewer's 30-record export peaked at 1,353 MiB resident
  (`docs/DEBUG_VIEWER.md` §3), and most of that is dump reading, not the
  simulation.

**The stepping itself is small.** `Replay::step`'s loop is
`stream.apply(frame, &mut built)` followed by `built.tick()`, and
`Built::tick` is `Sim::tick` plus the installs. A runner with no dump past
the start block is that loop with the installs and the comparison removed.

**What the debug viewer reads.** `debug_view::Window::observe` pulls these
from `Built`:

- the world's size (`World::width`/`height` × `UNITS_PER_CELL`);
- each unit's `Pos` and path stack;
- `Built::units` (`UnitLink`: the log's `(who, o)` → the simulation's index);
- `Sim::unit_by_o`;
- the comparator's `FrameResult`.

It walks the **dump's** unit list and links each record to a simulation
unit. A client has no dump, so it has to walk the simulation's own list.

### 2.2 What the simulation already carries that a renderer wants

All of it is integer:

| record | where | what a client draws from it |
|---|---|---|
| unit | `Sim::units: Vec<Unit>` | `owner`, `index` (the original's `o`), `pos: Pos` (1/768 cell), `ty`, `health`/`max_health`, `on_map`, `inside`/`inside_unit`, `squad_size`, `attrition`, `sheltered`, `orders`, `path` |
| figure | `Unit::guys: Vec<anim::Guy>` | `gpiece` (the graphic piece), `anim` (the `UnitAnim` slot), `cur_time`/`end_time`, `follow` (a crew body's own `pos` and `facing: Angle`), `turret` angles |
| building | `Sim::buildings: Vec<Building>` | `owner`, `index`, `pos`, `ty`/`orig_ty`, `health`/`hits`, `active`/`started`, `constr_time`, `garrison` |
| terrain | `World` (private fields, accessors), `Sim::mountains` | `tile_z` (a pinned integer height per tile), `corner_z` (the corner grid as integer-mantissa singles), `cells` (`land`, `land_sub`, `flags`), regions, `coast`; the placed mountain ranges |
| territory | `World::owner`, `owner_at`, `Sim::borders` | the owner of each cell, and border lines |
| fog | `World::fog`, `fog_now`, `fog_detect` | per-player visibility planes on the half-cell grid |
| effects | `Sim::projectiles`, `Sim::deaths`, `Sim::nukes` | missiles in flight, and corpses fading |
| cities | `Sim::cities` | names, levels, centres, for labels |

The graphic piece is simulation state already, because an animation's frame
count decides when a random draw is spent (`docs/FORMATS.md`, "The animation
file"). `docs/ANIM.md` §3.2 derives a player's piece from the original's own
piece ranges (`GraphicPieces::init_piece_ranges@008f70e0`,
`GraphicPieces::get_unit_gpiece@0090c030`). The animation clocks are compared
against the dump's `GUY` records wherever a `DUMP_ALL` dump prints them
(below `DUMP_ALL` the per-frame `GUY` blocks are empty, ANIM §1), so a
renderer that reads `gpiece`, `anim`
and `cur_time` gets the original's model, animation and frame without
computing any of them.

### 2.3 The proposed snapshot

**Choice: a new module `sim::observe`, with `Sim::observe(&self, viewer:
Option<Player>) -> Scene`.** It returns an owned value, called every tick.

*Alternative 1:* the client reads `Sim`'s public fields directly, as the debug
viewer does. That needs no simulation change and couples the client to every
internal layout. `Sim`'s fields are public for the test harness's sake, not
as an interface. The first refactor of `Unit` would break the renderer.

*Alternative 2:* a borrowed view (`Scene<'a>` holding slices into `Sim`).
That is zero-copy, but it pins the client to the simulation's thread and
lifetime. At this game's scale (hundreds of units, not tens of thousands) a
copy each tick costs little.

*The name is a choice too:* the crate already uses `*_view` for the sweeps'
walks (57 modules), so `view` is taken.

**What `Scene` holds:**

- `frame: i64`.
- `units`: one `UnitScene` per unit **on the map**, carrying:
  - `id: ObjId`;
  - `owner`, `ty`;
  - `pos: Pos`, and `z: i32` (the pinned tile height under it);
  - `facing: Angle`;
  - `health`, `max_health`;
  - `figures: Vec<FigureScene { pos, facing, gpiece, anim, cur_time, end_time }>`.
- `buildings`: `id`, `owner`, `ty`, `pos`, `z`, `health`, `hits`, and a
  construction-progress pair, integers as the simulation keeps them.
- `projectiles` and `deaths`: position, kind and clock.
- `fog: Option<Vec<u8>>`: the chosen viewer's plane, `None` for an observer
  who sees everything.
- `terrain_version: u32` and `territory_version: u32`. Each counter moves
  when its grid changes. A terraform rewrites corners
  (`TerrainOut::terraform_for_building`), and territory moves with cities and
  forts. The client fetches the grid itself only when a version moves:
  `Sim::observe_terrain() -> TerrainScene { width, height, tile_z, land,
  land_sub, mountains }`, and `Sim::observe_territory()`.

**The rules the module holds:**

1. **Nothing in it is a float or a renderer type.** No `f32`, no colour, no
   matrix, no texture handle. `no_float.rs` already scans every file in
   `sim`, so a new module is guarded by construction.
2. **It is keyed by the original's identity, not by `Vec` index.** `ObjId` is
   `(who, o)`, the identity the dump prints and the harness links on. A
   dumped slot index is not an identity (`CLAUDE.md`), and nor is the
   simulation's `Vec` position. Whether an `o` is reused after a death within
   one game decides whether `ObjId` needs a generation counter. That is not
   established here (§7).
3. **It is read-only by type.** It takes `&self`. A test asserts that calling
   `observe` every tick leaves the soak digest (`soak.rs`) bit-identical to
   not calling it. That holds trivially today, and the test is there for the
   day someone adds a cache.
4. **It reports, it does not interpret.** It carries no "is this unit
   visible on screen" and no draw order. Projection and culling are the
   client's.

**As built (item 4017, `crates/sim/src/observe.rs`).** The shape above
holds, with five readings the text left open:
- `ObjId` is `{ who: Player, o: i16 }`.
- `buildings` holds the store's buildings with `alive` set. A building's
  progress pair is `constr_time` against `construct_hits`.
- `fog` is one byte per half-cell: `fog::UNSEEN` 0, `EXPLORED` 1 (the
  viewer's `seen2` bit), `VISIBLE` 2 (its `seen` bit). It is `None` for
  `viewer: None` and on a world with no fog grid.
- `TerrainScene.mountains` is each placed range's tile list.
- The counters are `World::terrain_version` and `territory_version`. The
  terrain counter moves on a changed tile height, corner or cell record,
  not on the movement bits in a tile's mask. The territory counter moves
  on a changed `(who, who2)`.

**Widened by item 4026** (§3.5), the door's one change for the draw list:
- `FigureScene.z`: the figure's own height, as `Guy::update_z@005d9950`
  keeps it. A sea unit's figure is at 0. An aircraft's is at its
  `Airframe::z`. Every other figure is on `World::data_z` of its own point,
  which may be below zero. The draw list anchors there, and so does
  `GuyOut::draw`. `follow.body` was already in: `FigureScene::pos` is a
  crew body's own point.
- `units` holds the **living** units on the map. A unit at no health keeps
  its record, but the original has taken it out of its object array.
- `o` **is** reused within one game: on the pair, `1/68`'s number belongs to
  a new plane by 2701. A client keys a figure on `(who, o)` per frame,
  never across a death.

**Amended by item 4027**: guy 0's `FigureScene::pos` is its own point,
`Movement::body` (`GuyData +0xc`), not the unit's `pos`. The two part when
another unit's collision pushes this one through `set_new_location` with
`move_guys` false: the unit moves and the figure stays until the guy next
moves (§3.5). No field was added; `observe` reads a different one.

The read-only test is `observe::tests::observing_every_tick_leaves_the_digest_alone`,
which still holds.
The orders a client issues go through `sim::command`, the other door.

### 2.4 What changes, and what does not

**In `sim`:** one module (`observe.rs`), three methods, the version counters
written where the grids change, and the read-only test. `Sim::tick`, the
mechanics and the harness do not change.

**In `rondata`:** a **free runner** that builds a `Sim` from a start dump
with `diff::build_sim`, and then each tick applies the order stream
(`input::Stream::apply`), calls `Sim::tick` and hands `Sim::observe` to a
callback. It installs nothing and compares nothing.

- The per-frame dump is not read past the start block, so memory is the
  simulation's, not the log's.
- `run_traced_observed` stays as it is, for the diagnostic viewer and the
  tests.

**Choice: the free runner lives in `rondata`.** That crate already owns the
start dump and the order stream, and tools take an install path. *The
alternative* is a new crate that depends on both. That is only worth it if
`rondata`'s compile time becomes the client's bottleneck.

**What need not change:** `Built`, `Replay` and `FrameResult`. The debug
viewer keeps its seam.

**As built (item 4020, `crates/rondata/src/free.rs`).** `FreeRunner` holds
a `Built` from `build_sim` and its own frame count. Each `step` applies the
stream, when there is one, and calls `sim.command().tick()`. `scene` and
`terrain` are `Sim::observe` and `observe_terrain`. It reads no `Sim`
field. Two of the readings above did not hold as written:
- **The start sibling's frames are read, the long capture's are not.**
  `FreeRunner::from_captures` reads the long capture's setup block, and
  each sibling through `IndexedCapture::with_replay_initial`. A setup-only
  sibling stood the units up with **no figures**.
  `diff::borrow_from_siblings` lends a start dump's guys only when the
  sibling carries frame seeds, and only its frames carry those. For a
  pair's `DUMP_ALL` start that is three frame states. The seeds and clocks
  that come with them are never installed.
- **The harness's corrections are the start block's, so the scenes
  agree.** `tests::the_free_run_s_scenes_are_the_harness_s` covers 3,390
  of 3,390 ticks of `GreatLakesAztecModern`, 35 of 35 logged frames
  among them, with zero differences (`SCENE_TICKS_AGREEING`). The harness
  side is `Built::tick` from the whole long capture's initial.

The clock's first readings sit beside the test (`RUNNER_CLOCK`,
`HARNESS_CLOCK`, measured alone under `/usr/bin/time -l`, warm caches):
- runner: 431 ms to frame zero, 952 ms to frame 3390, 325 MiB peak;
- harness: 540 ms, 1,088 ms, 458 MiB.

## 3. The visual oracle

### 3.1 Nothing from the install enters the repository

The renderer follows the rule the data layer already follows (`CLAUDE.md`,
hard constraints): **it takes an install path at runtime** and generates what
it needs on demand.

- **Decoders live in `rondata`**, beside `artdata` (the `.BHa` key-time
  reader) and `mountains::Tga`.
- Each decoder is **self-checking**: a chunk must end where its header says,
  as `.BHa`'s does today. `cargo run -p rondata -- <install>` re-derives the
  structural claims and exits non-zero when one stops holding.
- **Decoded caches** go under `~/Library/Caches/attrition/`, outside every
  worktree.
- **The original's screenshots** come from `tools/gamelog/shot.sh` on the
  capture lane, and are kept in the run archive like a dump, never in git.
  `docs/ORACLE.md`, "Traps that cost a run each", says to capture the game's
  rectangle and never the desktop.
- **Reference projection tables** (§3.3) are generated from packets, outside
  the repository, and regenerated by a tool.

**Choice: decoders in `rondata`.** *Alternative:* a separate `ronart` crate,
so that the format readers do not lengthen the release suite's build. Take it
if the decoders grow large. *Amended by item 4019:* the decoders read bytes
in `render` (`bh3`, `bha`), which depends on nothing. `rondata`, which
depends on `sim`, opens the install, resolves the files and surveys them.
So the client can decode without reaching `sim`.

### 3.2 What `docs/FORMATS.md` establishes, format by format

The file counts below come from listing the install, 2026-11-06.

| format | where | established | not established |
|---|---|---|---|
| BIG archives | — | **Absent**: the Extended Edition ships unpacked (FORMATS, "Verified: the shipped install") | nothing is needed |
| `.BHa` animation (2,062 in `art/`) | `render::bha`, `rondata::artdata` | The chunk container (`{u32 size; u16 id; u16 num_chunks}`); the root node's durations, frames = `round(times·3/200)`, as in `AnimMgr::force_load@0053ade0` and `AnimObj::load_hier@0054b700`, diff-backed against `DUMP_ALL` `end_time`. **Since item 4019, the whole file**: the node tree, every node's 36-byte keys (duration, quaternion, translation, one unread word), the skipped roots and `id 10` tracks; 2,062 of 2,062 decode (FORMATS, "The model files"). | The key's ninth word, the `id 10` element, and how a tree binds to a model it does not match. |
| `.BH3` model (1,524 in `art/`, 323 in `terrain art/`) | `render::bh3`, `rondata::artdata` | **Since item 4019, the encoding**: vertices, normals, texcoords, faces and the node tree, as `BH3Method::load_bh3@009156f0` reads them, self-checking; 1,845 of 1,847 decode, and the two that fail are named (FORMATS, "The model files"). Which file a piece plays: `<UNIT … model="…bh3">` (`artdata::unit_art`). | ~~The normals' fourth word~~ (item 4122: none; packed twelve bytes apart, FORMATS §3), and the transform fields compared against a loaded `HierObj`. |
| `.tga` texture (2,171 in `art/`, 730 in `terrain art/`) | `rondata::mountains`, `render::tga`, `client::ground` | Type 10 (run-length), 32-bit, descriptor `0x08`, bottom row first: the mountain templates (FORMATS, "The mountain templates"). Every kind the install ships (item 4037). **A `BASELAND` cell's base texture and its place**, by reading (item 4127, §3.6, "The ground's base layer"). | Which textures a model binds beyond those read; the blends, the coast, the cliffs, the water and the mountains' own textures. |
| `.png` (16 in `terrain art/`) | — | The extension only. | Their role. |
| `unit_graphics.xml`, `anim_graphics.xml` | `rondata::artdata` | Piece → animation slot → `.bha` file, looping or not. | Material, scale and attachment attributes beyond those read. |
| `effects_graphics.xml` `<MOUNTAINS>` | `rondata::mountains` | The template order, and `TEMPLATE_TEX` read as solid cells. | `MAIN_ALPHA_TEX` and `RING_ALPHA_TEX`, which are loaded for the renderer. |
| `mapstyles/*.xml` (22), terrain art's `bridgelabelsandratings` | — | — | Unexamined for drawing. |
| `.cur` (114 in `art/`) | — | — | Cursors. They wait on input. |

**The asset layer needs one more reading the simulation never needed:** what
a piece's `<UNIT>` binds besides its animations, meaning textures, team-colour
masks and scale. That reading belongs to item 4 in §6, and its claims go into
`docs/FORMATS.md` with their evidence, as every format claim does.

### 3.3 A frame of the original becomes a check

**What makes the oracle exact rather than visual.** The port's positions
already equal the original's on every compared frame of every scored capture.
That is what entry 29's first counter says. So comparing pixels is not the
first check. The first check compares **where the original would draw a
thing** with **where the renderer draws it**, both computed from the same
integer position.

**The original's projection is a function we can call.**
`MiscAccess::world_to_screen@00583810` adds the console's offset to
`MiscAccess::world_to_console@00583840`. That reads the camera, which
`BaseCamera::update_transforms@00537cc0` and
`Camera::update_transforms@008430a0` build. Tilt comes from
`Camera::adjust_tilt@00843970` and zoom from its sibling
`Camera::zoom_to_level`, and the
starting camera from `Game::init_camera@00590bc0`.

**Two rungs reach it** (`docs/EMULATOR.md` §8):

- **A packet** (`tools/explore/frame_snapshot.py`, the `RON_STATE_FRAME`
  tracer build) copies the process's private data, camera included, at one
  frame boundary. `tools/recomp/step4.py` then runs `world_to_screen` on it
  for every unit's dumped position. The result is the original's own screen
  coordinates for that frame and camera.
- **`tools/emu/callfn.py`** with a synthesized camera sweeps zooms, tilts and
  centres without a capture, at the "hour of synthesized state" the emulator
  document prices for a function that reads a singleton.

**Before booking a packet, grep the disk.** Packets already exist (run144's
is cited in FORMATS). The camera fields come from `types.txt`.

**The approximate transform already measured is not the oracle.**
`docs/ORACLE.md`, "Aiming a right-click", fits screen position as linear in
`u = wx − wy` and `v = wx + wy`. It gets within a tile or two, which is good
enough to aim a click and not good enough to score. It also ignores height.

**What can be compared, in order of cost:**

1. **Projected anchor points.** For each object, the screen point the
   original's function gives for its position and height, against the
   client's, at the same camera. The comparison is exact up to the client's
   rounding to whole pixels, and headless on both sides.
2. **The drawn set.** Which objects a viewer sees on a frame: on the map,
   alive, and inside the viewer's fog. The fog planes are simulation state,
   and the dump prints `mylos` (`docs/VISION.md` §2).
3. **The pose index.** Piece, animation slot and frame. The simulation
   already agrees with the dump on these, so the client only has to resolve
   them to the right files.
4. **Silhouettes against a screenshot.** The original's frame, taken at a
   chosen frame (`pause` and `break #` from the console, `docs/ORACLE.md`,
   "The `~` console") and camera (`cheat camera`), is compared with the
   client's frame on object footprints, never on pixels. **A second
   photograph is the first one's take with one staged line** (item 4160,
   run1564): `3200 camera 192,200` before `3294 pause 1`. The lane's
   `Console Coord Mode=2` reads it as a tile, and the packet's `Camera`
   holds `loc` at that tile's centre, (36960, 38496), with zoom, tilt,
   direction and screen unchanged. The lane profile's `StartReveal=1`
   already holds the display reveal (`semaphore` bit 1, `run_cmd` case
   0x57), so no fog darkens a far camera. The window's capture carries a
   32-row title bar that run1559b's lacks. Cropped by 32 rows, its
   bottom-left interface matches run1559b's photograph with a mean
   difference of 8.8, summed over the three channels. The next best
   offset, 31 rows, gives 25. The camera is `RUN1564_LOC` and the
   photograph is `ground::tests::run1564`.

**Nothing is pixel-exact at first, and maybe never.** The original draws
through Direct3D 11, then DXVK, then MoltenVK, then Metal, with its own float
transforms and filtering. A pixel difference against that measures the
translation stack as much as the port. Rung 4 is for the art phase's eyes and
for the silhouette metric in §5's third candidate. It is not a gate.

## 3.4 The camera, read and in register (item 4018)

*2026-11-08, Opus 5.5. Built in `crates/render/src/camera.rs`; checked by
`crates/render/tests/camera_sweep.rs` and `camera_packet.rs`.*

**The score.** Camera states in register: **240 of 240** on the sweep,
9,600 of 9,600 points within one pixel and with the same off-screen flag,
and every `to_screen_matrix` element bit-identical to the original's. On
run1484's packet: **394 of 394** points (197 dumped positions, each at
two screen sizes), the matrix bit-identical. Both are pinned
(`IN_REGISTER`). The sweep was made to fail once on purpose: with the
negative-angle reduction read the obvious way it read 160 of 240.

**How it was established.** Every claim below was read off the decompile
export and the listing, and then checked by running the original's own
functions on the same inputs. Nothing was transcribed (`CLAUDE.md`).

- **The view.** `Camera::update_transforms@008430a0` builds the eye from
  two transforms.
  - The local transform is a translation of `(0, 0, −zoom_distance)`. For
    the game's own camera (`MiscAccess::camera`) the distance is first
    multiplied by the global `camera_scale`.
  - `axis_transform` is reset, then rotated by `rotate_x((int)(tilt_angle
    + 180))` and `rotate_z((int)dir_angle)`. Both angles are **truncated
    to whole degrees** (`cvttss2si`). It is then moved to `loc + adjust`,
    at height `loc_z_adjust`.
  - `BaseCamera::update_transforms@00537cc0` composes the two, `axis ∗
    local`. `Transform<float>::operator*@004217b0` applies the right-hand
    operand first. It writes `render_matrix` as the rigid inverse of the
    result: the rotation transposed, the translation `−t·Rᵀ`, inline.
  - The camera's parent is a `HierObj` whose world transform has type 0,
    so it composes as the identity. On the packet its bytes are stale.
- **The rotations.** `Quat<float>::set@00420c70` takes a whole-degree
  angle. It sets `w = cos(a/2)` and the axis times `sin(a/2)`, both from
  the half-degree tables (`fast_half_degree_to_cosine@00a29010` and its
  sine twin). Each table entry is `cosf(i · ½ · DEG)` with `DEG` =
  `0x3c8efa35`. A later rotation composes as `existing ⊗ new`.
  `Matrix<float>::fill@00420df0` writes the standard matrix of `q`,
  row-major, for row vectors.
  - **The quirk**: a negative angle reduces to `359 − (−a mod 360)`, not
    `360 − …`. So `−1°` turns as `−2°`, and `−360°` as `−1°`. The sweep's
    negative `dir_angle` and `tilt + 180` states depend on it.
- **The projection lives in the graphics DLL.** `graphsys` is not built by
  the executable. `GraphSys::init_system@0054abf0` loads a DLL and calls
  its export `get_graphsy_object_ptr`. The install's `d3dgl.dll` is that
  DLL, and it ships its own `d3dgl.pdb` and `d3dgl.map`. Vtable slots
  `0x198` and `0x19c` are `D3D11GLSys::set_projection` (DLL `0x10020700`)
  and `set_projection_parallel` (`0x10020830`). Slot `0x194`
  (`set_camera_transform`) only uploads the matrix.
  - Both take the tangent of the half angle the same way: the half angle in
    single precision (`angle · π/180 · ½`), the tangent in double
    (`__libm_sse2_tan_precise`), converted back to single. Both write
    `m0 = 1/t` and `m5 = 1/(t · view_ratio)`.
  - Perspective sets `m10 = f/(f−n)`, `m11 = 1`, `m14 = −m10 · n` and
    `m15 = 0`.
  - Parallel sets `m10 = pd/(f−n)`, `m11 = 0`, `m14 = −(n · pd)/(f−n)` and
    `m15 = pd`, where `pd` is `parallel_distance`.
  - Either one leaves the identity unless `angle > 0` and `far > near`.
- **The game's camera is the parallel one.** run1484's packet holds
  `parallel = 1`, with `parallel_distance` equal to `zoom_distance / 2`
  (10,429.4 against 20,858.8). Its `fixed_zooms` are the seven levels the
  sweep draws from, and every `fixed_angles` entry is 60. So the zoom
  scales the picture only through `parallel_distance`. The eye's distance
  moves depth and nothing on screen.
- **`to_screen_matrix` is `render · projection`.** `Matrix<float>::operator*@00420f30`
  called as `projection.operator*(render)` returns `render · projection`,
  each element summed left to right.
- **The screen point.** `MiscAccess::world_to_console@00583840` is
  `__cdecl (x, y, z, w, h)`, with the outputs through `ecx` and `edx`
  (the listing, not the decompile, says so).
  - Height enters as the third integer, directly. This settles §7.1's
    question.
  - The point goes through `to_screen`, in the order `m4·y + m0·x + m8·z +
    m12`. It is divided by `w` unless `w` is 0 or 1.
  - It is mapped as `(x′ + 1) · w · ½` and `(1 − y′) · h · ½`. Each result
    is truncated, then stepped up when the dropped fraction is at least
    ½, which a negative coordinate's fraction never is.
  - A `w` or `h` below 1 takes `graphsys`'s `scaled_screen_xs` and
    `(int)(scaled_screen_ys · natural_ratio)`.
  - The return is 1 only in that case, and only when the point falls
    outside [−1, 1].
  - `world_to_screen@00583810` adds the console's short at `+0x12a` to y.
- **Units.** The dump's `x_internal`, `y_internal` and `z_internal` are the
  world integers `world_to_screen` takes. The camera's `loc_x` and `loc_y`
  are in the same units.

**The two checks.**

- **The sweep** (`tools/render/camera_oracle.py`, seed 4018). It runs 240
  synthesized states over every field `update_transforms` reads:
  - the seven `fixed_zooms` and random zooms, and `camera_scale` off 1.0;
  - tilts from −260 to 120 and directions from −720 to 720, the negative
    ones included;
  - adjusts, both projections, four screen sizes and console offsets.

  Each state carries 40 integer points, heights up to 6,000. Half are
  projected at an explicit size, half at `graphsys`'s. The oracle lays
  out a `Camera` at the PDB's offsets and maps `d3dgl.dll` beside the
  executable. It enters the original's `update_transforms`, then its
  `world_to_screen`, under `tools/emu`'s harness, which it imports and
  never edits.
  - It answers four imports with Python's double libm: the CRT's `cos` and
    `sin`, the DLL's tangent, and `memset`.
  - It stubs three callees that write no matrix the projection reads:
    `D3D11Context::set_projection`, slot `0x194`, and
    `Camera::compute_clip_planes@00842950`.
  - A perspective point with the original's own `w < 1` is not drawn as
    an input, since it has no pixel. No state is dropped.
- **The packet** (`tools/render/packet_points.py`). It maps run1484's
  packet, logger frame 676, lazily, a page at a time. It calls the
  original's `world_to_screen` on the game's own camera, `graphsys` and
  console, for every `SUBOBJECT` on dump block 676. No packet was booked.
  run1484's was already on disk, and its camera is the in-game one.

**Diff-backed**: every bullet above. The sweep and the packet run the
original's code on the inputs, so a reading error in any of them fails a
pinned test.

**What is not established.**

- **The two imports' last bits.** The bottle resolves `cos`, `sin` and
  `tan` to Wine's `ucrtbase`. The oracle and this crate both use the host's
  libm. A one-ulp disagreement there could move a table entry. The packet
  check, whose matrix the bottle built, is bit-identical. That is one
  camera, not a proof.
- **The camera's animation.** `Camera::adjust_tilt@00843970` interpolates
  `tilt_angle` between `fixed_angles`, and `Camera::zoom_to_level` only
  arms a zoom. The per-frame step that moves `zoom_distance` and
  `parallel_distance` is not read. This crate takes the fields as state.
  Every `fixed_angles` entry on the packet is 60, so the interpolation is
  unexercised. Its decompile reads `(zoom − angle)` where `(zoom − zoom₀)`
  would be expected. The listing settles which, when an item needs it.
- **`Game::init_camera@00590bc0`**, the starting state, is not read. A
  replay viewer will take its camera from the packet's values, or from a
  user, until something books it.
- **Culling.** `compute_clip_planes` was stubbed, not read.
- **Points behind a perspective eye.** They are outside the sweep's domain.
  The game's camera is parallel, where they do not arise.

## 3.5 The draw list, and frames in register (item 4026)

*2026-11-09, Opus 5.5. Built in `crates/render/src/draw.rs`, fed by
`rondata::free::placed`; checked by `rondata::free::tests::the_draw_list_s_frames_are_in_register`.*

**The score.** On `GreatLakesAztecModern` (4020's pair), run1429's logged
frames: **35 of 35 in register** (`FRAMES_IN_REGISTER`; 33 at 4026, 35 at
4027), 3,842 of 3,842 figures within one pixel of the original's own
projection, and the drawn sets equal on all 35. **K 31 of M 59** (§5.4).

**What the list is.** `render::draw::draw_list` takes one `Placed` per
figure (object id, figure index, the figure's own point and height, piece,
slot, frame, facing), a `Camera`, a `Screen` and an optional `Sight`, and
returns one `Drawn` per figure drawn: the same identity and pose, the
anchor from `world_to_screen`, and a depth key. The depth is the point's
camera-space z (`render_matrix`'s third column), furthest first, ties by
identity. `render` still depends on nothing in `sim`. `rondata`, which holds
both, copies a `Scene` into `Placed` (`free::placed`, `free::sight`), so the
edge stays `rondata` → `render`, as item 4019 set it.

- *Drawn:* a figure with a piece (`-1` draws nothing). For a viewer, also
  only its own figures and those on a half-cell its plane holds `VISIBLE`.
- *Not culled:* the clip planes (`Camera::compute_clip_planes@00842950`)
  are unread, so an off-screen figure is listed at its off-screen pixel.

**The reference.** `GuyOut::draw@005dc490` calls `world_to_console` on the
guy's own `+0xc`, `+0x10`, `+0x14` with `w = h = −1`, then adds the
console's offset (the listing, `005dc4d8`–`005dc52a`). So a figure's anchor
is the `GUY` record's `x y z`, not its unit's `x_internal`. The point is not
interpolated there. The bank at `+0x44`/`+0x48` is blended by
`graphic_percent`. For each logged frame, every figure the dump prints for
a unit with `inside_up` −1 goes through the original's `update_transforms`
and `world_to_screen` under unicorn (`tools/render/camera_oracle.py
points`, 4018's harness, `tools/emu` untouched). The camera is pinned:
run1484's game camera moved to the map's centre, at 1920×1080. A frame is
in register when the two drawn sets are equal and every anchor is within
one pixel on both axes.

**The door, widened twice** (§2.3's "As built"):

- **A figure's height.** `FigureScene` had no `z`, and `UnitScene::z` is
  the tile under the unit. A figure stands on `find_data_z` of its own
  point, or on its own altitude. Before the change, 3,240 of 3,842 figures
  agreed and 0 of 35 frames.
- **A dead unit.** `observe` filtered `on_map` only. A unit at no health
  keeps its record until the slot is reused, and the original has taken it
  out of its object array (run1429 stops printing `0/3`, `0/4`, `0/12` and
  `0/13` by 2601). `1/68`'s number belongs to a new plane by 2701. Before
  the change, 24 of 35 frames were in register.

**The two frames 4026 left out**, and why they came in (item 4027). Each
was one guy 0 standing apart from its unit's point:

| frame | figure | dump `GUY` | original's pixel | ours at 4026 (the unit's) | 4026 pixel | ours at 4027 | 4027 pixel |
|---|---|---|---|---|---|---|---|
| 2501 | `1/9` guy 0, piece 11264 | (39869, 23358, 305) | (3554, 1827) | (39879, 23369, 305) | (3554, 1829) | (39869, 23358, 305) | (3554, 1827) |
| 3001 | `1/67` guy 0, piece 232 | (37576, 19846, −16) | (3746, 1433) | (37591, 19892, −14) | (3741, 1438) | (37576, 19846, −16) | (3746, 1433) |

The input that parted was the figure's position. Height, camera and
projection all agreed. 4026's reading said a figure needs its own point
apart from its unit's. That was right, and the sim already carries that
point: `Movement::body`, guy 0's `+0xc`/`+0x10`. `observe` had read the
unit's `pos` instead.

- **Who moved the unit.** Both units' `collide_frame` is the frame before
  the logged one (2500, 3000). Their `collide_o` names a later unit (75
  and 90). That unit's collision resolution moved the pushed unit through
  `Unit::set_new_location@005f8d20` with `move_guys` 0, after the pushed
  unit's own guys had already moved this frame (`Guy::move@005d9240` walks
  a guy to its destination; it does not read the unit's point).
- **Checked on every frame.** Over all 35 logged frames, these are the only
  single-guy units on the map whose figure stands apart from its unit. A
  third, `1/29` on 2501 (pushed by 75, 1 unit off), was already within a
  pixel. Every other unit with `collide_frame` on the frame before has its
  figure on its point, so the push alone does not part them.

**Made to fail once.** Reading a figure's height as its unit's tile
(`UnitScene::z`) gives 0 of 35 frames and 3,240 of 3,842 figures. Reading
guy 0's point as its unit's (4026's door) gives 33 of 35, and
`observe::tests::a_scene_agrees_with_the_sim_it_copies` fails on its push
case.

**The clock** (`DRAW_CLOCK`, measured as §2.4's): 434 ms to frame zero,
994 ms to frame 3390, 325 MiB peak. The runner alone, the same hour, read
428 ms, 974 ms and 325 MiB. The list costs about 20 ms over 3,390 ticks
(6 µs a tick for 109 figures), and no memory. The slowest single list took
18 µs.

**Diff-backed:** the anchors, the height rule, the dead-unit rule and the
drawn sets on the observer's view, all against run1429's dump and the
original's own projection. **Listing-backed:** the reference's choice of
point (`GuyOut::draw`).

**What is not established.**

- **The viewer's drawn set.** run1429 dumps `UNITS` and `GUYS` only, with
  no fog plane on its frames. So the reference here is the observer's:
  every figure on the map. The `Sight` rule is unit-tested, not diffed.
  The original's own draw predicate (`UnitOut::draw@00615b80`'s gate) is
  unread. run1428's `DUMP_ALL` frames print `seen` planes, which is
  where a viewer's check would start.
- **The depth key's order** against the original's. No dump prints a
  draw order.
- ~~**Buildings.** They are not in the list. `BuildingScene` carries no
  piece, and run1429's frames print no building.~~ In the list since item
  4035, below.
- **A building's drawn set is a reading.** Both sides run the same
  `WallOut::draw` predicate, each on its own state, so the comparison
  checks the inputs (finished, `job_counter`, the construction time) and
  not the predicate. `is_force_construction`, and the caller's own gate
  on `WallOut::draw`, are unread. So is whether a viewer sees a fogged
  building it has seen before (`ever_seen`); the `Sight` rule for
  figures is applied to buildings unchanged.
- **The piece drawn is `render_gpiece`, not `gpiece`.** `WallOut::draw`
  draws `+0x68`, which `Wall::update_gpiece@00643070` may set an age
  lower, or to the console player's age. The list carries `gpiece`, the
  field the dump prints. The anchor does not depend on it: `halfoffset`
  is the same for every `<BUILD>` of a type.

**Buildings in the list** (item 4035). `render::draw::PlacedBuilding`, one
per building in use, copied by `rondata::free::placed_buildings`, leaves
the list as a `Drawn` whose `Pose` is `Building`. The reference is
`WallOut::draw@00641930`:

- *The anchor.* `world_to_screen(x − 0x60·h, y − 0x60·h, z, −1, −1)` on
  the building's own `x_internal`, `y_internal`, `z_internal`
  (`SubObjectData +0x10`, `+0x14`, `+0xc`), where `h` is
  `BuildRDataStruct::build_half_tcoord`, the drawn piece's `<BUILD>`'s
  `halfoffset` (0 or 1; the listing at `00642033`–`0064207d`). A building
  is a sprite: the half tile back is where the sprite's own origin sits.
  `AIRDEFENSE`, `RADAR` and `SAM` take a model at the point, no offset.
- *Drawn.* The alpha is opaque past 0.88 of the share built
  (`job_counter / BuildData::construct_time(0)`, 1 when finished), fades
  in from 0.84, and is inverted for every type but the farm. So an
  unfinished building is drawn past 0.84, a farm only before 0.88, and
  type `0x1a6` only finished. A farm is drawn by a second pass too,
  `FarmsOut::draw@008d75f0`'s wheat field, finished or not (item 4048,
  below).
- *The piece.* `GraphicPieces::get_build_gpiece@0090bce0` from the
  current type, the **founder's** nation (`BuildData::founder`; a captured
  city keeps the art of the nation that built it) and the building's age:
  down the ages in the nation's style, then its backup style, then the
  default, the first `<BUILD>` that loads (`artdata::BuildLook`).

**The score.** On the lobby's every frame that prints buildings — run1428's
two, run1429's start and closing block, run1429b's 95 — **99 of 99 frames
in register, 4,564 of 4,564 records** (3,285 drawn, the rest drawn by
neither side), each anchor within one pixel of the original's projection
of the dumped point, and **4,564 of 4,564 pieces the dump's `gpiece`**
(`BUILDING_FRAMES_IN_REGISTER`, `BUILDINGS_IN_REGISTER`,
`BUILDING_PIECES_AGREEING`). Building K **20 of 21** (§5.4).

**The door, widened.** `BuildingScene` gained `orig_ty`, `job_counter`,
`construct_time`, and the founder's tribe and the owner's age. Its `z` is
`Building::z` now, not the live tile:

| record | dump `z_internal` | ours, wrong | pixel, theirs | pixel, ours wrong | ours now |
|---|---|---|---|---|---|
| run1429b 3295 `1/2026` (Factory) | 185 | 214, the live tile | (3766, 1725) | (3766, 1720) | 185, (3766, 1725) |
| run1428 0 `0/2000` (capital) | 536 | 546, after its own terraform only | (−3384, −527) | (−3384, −529) | 536, (−3384, −527) |

- A building's height is the ground after **its own** terraform, at
  placement, and nothing rewrites it. The Factory's tile went 176 → 185
  when it was placed (1583), and 185 → 214 when a later terraform reached
  it (2186). The original kept 185.
- The start's buildings take the setup block's `z_internal`
  (`diff::build_sim`). Standing them up one at a time leaves each capital
  on the ground its own terraform left, before its neighbours' moved it.

**Made to fail once.** No `halfoffset`: 3,397 of 4,564 records, building K
13, every half-offset type 15 pixels low. The owner's style for the
founder's: 4,563, the captured capital `1/2047` on the Aztecs' piece 57015
against the dump's 57144. The live tile for `Building::z`: 4,468, the
Factory 5 pixels off.

**Diff-backed:** the anchors, the heights, the pieces. **Listing-backed:**
the half-tile rule. **Reading only:** the drawn predicate.

**The farm's wheat field in the list** (item 4048). A building with a farm
record (`BuildData +0x78 ≥ 0`, from `Farms::add@008d8a40` at placement)
carries a `render::draw::Field`, and leaves the list a second time as
`Pose::Field`. The reference is `FarmsOut::draw@008d75f0`:

- *The corner.* `WallData::tile_corner@00643440` of the building's point by
  its type's footprint (`BuildTypeData +0x234`, `+0x238`): the point's tile
  (`div_3_table[(x ^ 0x63637) >> 6]`, the position unmasked), snapped to its
  centre on an odd size, read back as a tile, less half the size, times
  `0xc0`. The field is 4×4 stalk boxes a tile apart, the first half a tile
  in from the corner. The entry's anchor is the corner itself on
  `terrain_height[0][0]`: the point the 25 heights are sampled from.
- *The heights.* `FarmStruct::terrain_height[5][5]` (`+0x48`, `x` major):
  `TerrainOut::find_data_z` at the footprint's 25 tile corners, sampled by
  `Farms::add` for a crop farm (a pasture jumps past them and keeps zeros),
  and again by `Farms::recalc_heights@008d88a0`, which `Wall::init@0063e9b0`
  calls after a non-farm building's terraform, for **its owner's** farms
  whose corner is within eight tiles on both axes. `sim::Farm::heights`
  keeps them; a starting farm takes the dump's.
- *Drawn.* Every record but the pasture's (`farm_type != 1`). The viewer's
  gate (vtable `+0x17c`) is read as the buildings' `Sight` rule.

**The score.** On the lobby's 99 building frames, **402 of 402 farm records
in register**, all 402 drawn by both sides, each corner within one pixel of
the original's projection, and **402 of 402 records whole** (`farm_type` and
all 25 heights the original's): `FIELDS_IN_REGISTER`, `FIELD_RECORDS_WHOLE`.
The original's record is the dump's own `Farms::log_data` list where it
prints one (run1428), the start's on run1429's frame 0, and run1559b's
packet at logger frame 3294 for run1429b's window and run1429's 3390 (the
list at `0x00c0a914`, read once and held in the test). The reference corner
is `sim::cities::place::tile_corner_of`, which item 2122's sweep holds
against the original. Building K **21 of 21**, **K 59 of M 59**.

**Made to fail once.** The anchor half a tile in (the first stalk box): 0
of 402, every corner 15 pixels low. No `recalc_heights`: 18 of 402 whole
(`1/2002` on 3390 reads 196 where theirs reads 221); the corner's own
height holds, so in register stays 402.

**Not established.** `Farms::add`'s own sample: with it disabled the 402
stay whole, because every farm placed in this game is resampled by a later
recalc before a logged frame. The field's mesh is not built: the client
skips `Pose::Field` (parked 4048a).

**The foundation and the scaffold** (item 4061). Two passes over a
building beside its sprite, each leaving the list as its own pose:

- *The foundation*, `WallOut::draw_underlays@006410a0` (`Pose::Foundation`):
  every type but `0x1a1` exactly, at alpha 0xff fading over 0.84..0.88 of
  the share (1.0 once finished), 0xff for `0x1a6` while unfinished — the
  sprite's complement. Point `(x − 0x60·b, y − 0x60·b, z)`: `b` the piece's
  `halfoffset`, or the footprint's `x` less its `constructsize` (per piece,
  `BuildRData +0x28`) where that is not 0. Slot
  (`get_construct_gpiece@00907840`): 9 for the water domain, 10 for the
  Senate's lineage, else `constructsize`, or the footprint's `y`, less 1 —
  the eleven `<CONSTRUCTION>` entries in order.
- *The scaffold*, `GraphicPieces::draw_scaffold@00907420` from
  `WallOut::draw_overlays@00641600` (`Pose::Scaffold`): started (`flags & 2`)
  and not finished; not the farm, not the water domain. Table
  `scaffold_timing[y − 1]`, `[9]` for the Senate's lineage
  (`init_scaffold_timing@008ed6c0`, `effects_graphics.xml`; `x y z` ×3; a
  slot whose name `ammo_names` lacks is dropped, matched without case). Each
  slot with `start ≤ share ≤ end`, at `(x − h + dx, y − h + dy, z + dz)`,
  `h` the **raw** `halfoffset` (one unit). Piece: the name's first
  `<SCAFFOLD>` plus 4 × the owner's age bracket (0–2, 3–4, 5+; `ages`).

**The score.** On the 99 building frames, **4,564 of 4,564 records** in
register on both halves: 877 foundations drawn by each side, 2,781 scaffold
pieces, each within one pixel (`FOUNDATIONS_IN_REGISTER`,
`SCAFFOLDS_IN_REGISTER`). The reference is the dumped record through the
listing's arithmetic, written in the test. The four types Loop 4049 named
are drawn — Angkor Wat's 8 placed, never started, by the foundation
alone — so building K **21 of 21**, **K 59 of M 59**.

**Made to fail once.** The scaffold moved back `0x60·h` for one unit:
4,301 of 4,564 scaffolds, building K 17. No `constructsize`: 4,071 of
4,564 foundations (the cities, 435–437), K 15. The `started` gate dropped
survives here — every placed record has share 0, below every window (the
least `start_percent` is 0.05) — and is held by `render`'s unit test.

**Not established.** The scaffold's element and age bracket (no dump prints
a scaffold piece), the slot's angle (parked 4061b), its `Scaffold Blend`,
the crane's pose and `draw_ammo`'s `draw_flags` gate (parked 4163a), and
the pixels. ~~The sprite and meshes themselves: the client skips both poses
(parked 4061a).~~ Item 4163 draws each with its own decoded file: a
foundation as its `<CONSTRUCTION>` sprite (type `0xc`, `draw_build`), a
scaffold piece as its `<SCAFFOLD>` model, a guy's mirror at scale 3
(`draw_scaffold`'s chad): 877 of 877 and 2,781 of 2,781 on the 99 frames
(`client::world::tests`).
- ~~**A figure's own point apart from its unit's.**~~ Settled by item
  4027: guy 0's is `Movement::body`, and the door reads it now.

## 3.6 First pixels: the terrain's condition, the client and its session trace (item 4036)

*2026-11-09, Opus 5.5. The door's `TerrainScene::corners`; `render::terrain`
and `render::figure`; the `client` crate. Checked by
`rondata::free::tests::the_terrain_s_corners_are_in_register` and the
client's own tests.*

**The terrain's binary condition (§5.4), pinned.** On the lobby's every
frame that prints a height table — run1428's `DUMP_ALL` start (frame 0),
1 and 37 (`Log::dump_heights`) — **3 of 3 frames in register, 174,243 of
174,243 corners**, each within one pixel of the original's own projection
of the dumped corner, and **174,243 heights** printing as the dump's
millionths (`TERRAIN_FRAMES_IN_REGISTER`, `TERRAIN_CORNERS_IN_REGISTER`,
`TERRAIN_HEIGHTS_AGREEING`).
- *The point.* Corner `(cx, cy)` at `(192·cx, 192·cy)`, the height the
  corner grid's single (`TerrainData::master_land_heights`) truncated to
  the integer `world_to_screen` takes; the original's side runs its own
  `world_to_screen` under unicorn on the dumped value, at the draw list's
  pinned camera and 1920×1080.
- *The door, widened.* `TerrainScene` carried the tile heights only, which
  are the mean of two corners (`find_tcoord_z`). It now carries `corners`,
  each single as its 32 bits — no float enters `sim`.
- *Not the start's copy.* Frame 0's grid is the dump's own (`build_sim`
  installs it), but frame 37's is not: the AI's first terraform moved 248
  corners round (216..221, 68..69), so 58,329 distinct points project.
  **Made to fail once**: drawing every frame from the frame-0 grid gives
  2 of 3 frames and 174,077 corners; corner (220, 68) on frame 37 sits at
  z 202, pixel (5546, 1225), against the dump's 175 at (5546, 1230).

**What the client draws** (`client`, `wgpu` 30 and `winit` 0.30, earned
here, §4.2). It opens the install and the pair's captures, stands the free
runner up and steps it to the frame, then draws:
- *the terrain*: two triangles a tile from the corners, flat in the land
  kind's debug colour (`land_key[]`: `BASELAND`, `SANDY`, `OCEAN`, `NONE`),
  a placed mountain's tiles grey, shaded by slope;
- *each figure*: its piece's `.BH3` from `unit_art`, carried out of its
  nodes into model space (`render::figure::rest_pose`: a vertex sits in its
  node's space, `vertex · node · parent · … · root`), scaled by the
  `<UNIT>`'s `scale=` times `guy_scale`, its y negated and turned by
  `d = fast_angle_to_degrees(angle) + 180` with x towards y
  (`render::figure::guy_placement`, item 4069), and moved to the draw
  list's point. `GuyOut::draw@005dc490` adds the 180
  (`__real_43340000`) and multiplies by `guy_scale`, which reads **4.8** on
  run1441's and run1559b's packets (`?guy_scale@@3MA`, `0x00c06244` by the
  linker map). Each figure is posed by default (item 4069; `--rest` for
  the rest pose): item 4067's pose
  sets each figure at its `anim` slot and `cur_time` through the `.BHa`
  its `<UNIT>` names (`render::figure::posed`). The key is the node's
  `local` transform *inside* its `.BH3` rest transform, `parent.world ·
  parent2local · local` (`HierObj::update_transforms@00536c60`). The two
  trees are paired by place, and a node the animation lacks stands at rest.
  The clock is `cur_time · 200 / 3` ms clamped to the clip, with key `k`
  reached at `times[k − 1]` (`HierObj::set_to_time@00536e30`). **The
  pose is the original's on the packet** (item 4092): `draw_unit@008e7da0`
  writes the slot and that clock to the piece's `AnimationPacket`
  (`8e8be6`), and the transform method hands `set_to_time` the clip
  `action_ids[slot]` names (`9247a4`). Run there on run1559b's packet,
  every joint of five riflemen at 3279 and 3294 lies within 0.44 model
  units of ours (`tree_points.py --pose`,
  `the_riflemen_s_pose_against_the_packet`). `draw_unit`'s remap of a slot
  to a shared clip on `Game::frame`'s clock (`8e7e0b`) is off there
  (`mem_grade` 0, `section_render[11]` 1); the clamp is `animmgr.times`
  (parked 4092b). Posed, a
  citizen's body turns with its `Bip01` key, and every figure then reads a
  quarter turn off the photograph (§5.3, parked 4067a);
- *each building*: its `<BUILD>`'s `texture=` sprite (item 4076), a quad in
  screen pixels at `render::draw::sprite_at` of the draw list's anchor,
  alpha-tested at half. It is blitted over the ground and writes the
  anchor's depth, so a nearer figure draws over it. `--zbuffer` draws the
  `zbuffer` model at the anchor instead, unscaled and unturned, as do the
  three types drawn as a model at the point;
- *the overlay* (§7.2 item 8): the frame, the last frame's milliseconds and
  the camera, from a 5×7 font in the crate, with no font dependency.
The view is the observer's (§7.2 item 7), and the tint is by owner, a
debug colour, not a team colour (§6's "After these").

**The ground's base layer (item 4127).** *A reading and one photograph;
committed before its count.* What a `BASELAND` tile draws, read from:
- *The choice.* `TerrainOut::generate_land_lists@0085f6a0` hands each
  cell's `land` (`WData +2`) and `land_sub` (`+3`) to
  `TerrainList::add_new_coord_info@0084ba10`, whose bucket is
  `TileSet::convert_land_tex_to_linear@0087ace0`: on land 0 the textures
  of the `<BASELAND>` bases before the `land_sub`th, plus
  `(cx mod 3) + 3·(cy mod 3)` over the cell's own coordinates (the
  `0x55555555` divide, checked numerically for every `x` below 300). The
  land pass binds `TileSet::get_land_textures_by_index@0087a9a0` of the
  bucket (`TerrainOut::render@008558b0`). So a cell takes the `land_sub`th
  base's file — the tileset's `<BASE>`s in file order, `land_sub` the
  crate's own (`sim::observe::TerrainScene::land_sub`, the generator's
  `fill_fertile`) — and of it the sub-tile its coordinates name.
- *The sub-tile.* `load_as_supertile@00542640` cuts a `supertile="1"`
  file 3 × 3: sub-tile `k` is the `w/3` square at column `k mod 3`, row
  `k / 3` of the loaded image, top row first as `render::tga` gives it
  (the convention the figures' textures already sample by).
- *How it lies.* `TerrainOut::generate_land@0085f8d0` gives corner
  `(x, y)` the texcoord `((x & 3)/4 + (x >> 2), (y & 3)/4 + (y >> 2))`
  (`85fb9a`–`85fc7e`, `TexArray::add` taking `u` in `xmm1`, `v` in
  `xmm2`): one sub-tile a cell, `u` along world x, `v` along world y,
  origin the cell's corner. The `_mtrl` set (`+0x448`) has the same
  coordinates; the third (`+0x1a80`) is the map's, `x/xs`.
- *What multiplies it.* The vertex colour
  `determine_land_height_color@0086c1e0` writes is `0xffffffff` on every
  path. The light (the tileset's `<LIGHTING>`, the normals) and the
  `_mtrl` stage are not drawn: the texel alone, as the colour reader's.
  ~~The light is not drawn~~: the client's still lights the land (§3.21);
  the painter keeps the texel alone.
- *Drawn:* every `BASELAND` tile not under a placed mountain, bilinear
  over the sub-tile's mips (`render::silhouette::Paint::Textures`). A
  mountain's tiles take their own draw (§3.10),
  `SANDY` and `OCEAN` theirs and the water (§3.12); the debug draw stays
  behind a flag as the floor's.
- *Not drawn, and named at the count:* the blends between bases and
  kinds (`generate_transitions`, `create_transition_renderables`), the
  cliffs, the decorations, the weathering, the fog, the light.

The row (`RUN1559B_3279_GROUND`): of the scored tiles — at least 40
ground pixels, a ground pixel one where none of our objects draws,
outside every object's window (its pixels plus 6), every trace and every
`INTERFACE` rectangle, the terrain the nearest surface — those whose two
means over the tile's ground pixels lie within 0.05 in (r, g)/(r + g + b).
On this tree before the rule: 898,590 ground pixels, 1,109 scored tiles,
all `BASELAND` (106 under a mountain); **the debug colour's floor 92**.
**The count, on the CPU painter: 949 of 1,109** (sub 1 157 of 158, sub 2
688 of 697, under a mountain 59 of 106, sub 3 45 of 148); the mapping's
check, luminance r 0.499 over 787,770 pixels against the half-period
control's 0.083. Sub 3's dirt reads brown where the photograph does not:
the residue, parked 4127a–c. **The client draws it** (`World::
drawn_terrain`, `gpu`'s `fs_ground`): the heightfield less the textured
tiles (`TerrainMesh::build_except`), and the tiles one mesh per sub-tile;
`--debug-ground` draws the floor. `World::terrain`, which the readers
take, stays whole.

**Which base a tile draws (item 4129).** *The packet backs the choice;
the old row did not.* That row cannot tell the bases apart: every tile
drawn in base 2 scores 1,053 and in base 0 1,052. On run1559b's packet
(`tools/render/land_buckets.py`) the `pCoords` list each land-0 cell sits in
is the rule on the packet's own `land_sub` on 2,810 of 2,810 cells, and is
our bucket on 2,779. The 31 between are cells the original's
`spot_update_land` re-listed and our terrain has not (parked 4129b).
`trans_bucket` keeps the first bucket, so it is stale on 157. The row
for the choice, `RUN1559B_3279_GROUND_BASE`: a plain tile counts when its
drawn base has the best per-tile luminance r of the four bases (each laid
by the read mapping) and beats its own control, the cell index one on.
**758 of 1,003**, against 2, 274, 697 and 26 for every tile drawn in
one base. On 999 tiles the best base beats its own control. **The
losses are the blend:** 236 of 244 sit on a cell whose
`create_transition_renderables` patch lays `landindex`, the bucket of
`land_sub − 1`, over the base, and on 230 of them the photograph reads
that base. The alpha and its bitcode are unread (parked 4129a).

**The transition patch (item 4132).** Drawn from the packet's own patch
under the read alpha (`docs/FORMATS.md`), it wins 395 of 503 patched
tiles (`RUN1559B_3279_GROUND_BLEND_PACKET`) against controls at most 204.
The rule is §3.8 (item 4134), the draw §3.9.

**The projection is the camera's own.** The shader multiplies by
`to_screen_matrix` uploaded row-major (WGSL reads it transposed, so `M · v`
is the original's `v · M`). The divide by `w` and the viewport are
`world_to_console`'s. `the_gpu_s_projection_lands_on_the_draw_list_s_anchor`
holds the arithmetic to the anchor within a pixel. Depth is the client's:
camera-space z over a fixed range, since the original's near and far
planes would clip the map's far corners.

**The pinned camera is run1559b's.** That take photographed frame 3294 and
packed its state on the same frame: loc (2104.28, 30816), the default zoom,
tilt 60, dir 45, parallel, 1920×1080. run1441's packet of the same frame of
the same game held loc (3168, 29744.68), and run1559's photograph (no
packet) matches run1559b's, not run1441's. So the camera is not a function
of the frame. The first stills, drawn at run1441's camera, put every object
exactly on run1441's packet pixels (tanks (1191, 770) and (1065, 917)
against ours (1190, 765) and (1065, 908)), and ~335 px left of the
photograph.

**Compared by eye** with run1559b's photograph (kept outside the
repository; the journal names the paths):
- *Agrees:* the map's west edge, (0, 595)→(1220, 0) against the original's
  (0, 600)→(1220, 0); the mountain's extent, x 1220–1920 and y 25–385
  against 1240–1920 and 25–370; the figures' places — the lone figure at
  (1125, 300), the group by the derrick, the tanks and infantry south of
  the capital; the figures' size and uprightness.
- *Does not:* the capital is drawn at Napata's place but far smaller, since
  a `zbuffer` model is the depth proxy, not the sprite; trees are not
  drawn (forests are not in the scene); the original darkens the map's
  edge; there are no textures, no poses and no team colours.

**The session trace** (DECISIONS 114 §4; the profiler chosen here). Every
session writes the Trace Event Format JSON that Perfetto and
`about:tracing` open: a span per phase and per drawn frame, the marks
`frame zero`, `first pixels` and `quit`, and an `rss_kib` counter sampled
by `ps` every 100 ms (`getrusage` needs `unsafe`, which the workspace
forbids, so the sampled peak is a floor). `client --read-trace` reads the
clock from the file. Median of three windowed sessions (300 frames presented, the game
playing from 2994, on 2026-11-09): **485 ms to frame zero, 1,166 ms to
first pixels, p99 frame 21.3 ms (vsync), slowest 89 ms (the first, with
the terrain's upload), peak RSS 437 MiB sampled**; `/usr/bin/time -l`
read 450 MiB on the same runs. Beside it, the harness reads 540 ms to
frame zero (`HARNESS_CLOCK`) and the runner 431 ms (`RUNNER_CLOCK`).

**Diff-backed:** the terrain's corners and heights; the figures' anchors
(§3.5, unchanged). **Listing- and packet-backed:** the 180°, `guy_scale`, and the scale's
source (item 4065): the chad starts at `(1, −1, 1)`
(`GraphicChad::GraphicChad@008e22f0`) and is multiplied by `RData.scale`
(`+0x88`) × `guy_scale` unless `RData.flags` (`+0x92`) has bit 2, which
`init_unit_data@008f4290` sets only on a piece it turns into building data;
`scale` is the `<UNIT>`'s `scale=` (below 0.1 read as 1). On run1559b's own
packet piece 196 reads 0.85 and `0x1`, pieces 60 and 10912 1.0 and `0x1`, so
the client's `scale=` × 4.8 is the original's (parked 4065a). **The facing
and its sense** (item 4069). The angle is `GuyData::angle` (`+0x18`),
blended from `last_angle` (`+0x1c`) by `graphic_percent`, in the listing at
`5dcac4`–`5dcb3b` (`edi` is `this` throughout, set at `5dc4b0`); the
decompile garbles it as `_padding_`. Then `fast_angle_to_degrees`, whose
table is `angle_to_degrees` of each top byte, monotone with no sign of its
own (`a28f70`, `a28e00`), and `+ 180` into `GraphicChad::angle` (`+0x3c`),
which `draw_unit` truncates into `rotate_z` (`8e8887`). `draw_unit` adds a
per-slot offset (`0xc8c774`) only for a slot in `0..7` (`8e80dc`–`8e8119`).
The sense and the mirror come from the original's own model-to-world map,
`get_position@0090b750`, whose port (`sim::data::pivot::release_offset_at`)
is packet-backed at all 256 headings: `v = s·R(d)·P` with y negated, `d`
the same degree. The client turned the figure by `placement`'s quaternion
with no mirror. That is the same map reflected in world y through the
anchor: a sign flip of every heading. It read as a quarter turn on the
figures facing near −45° (parked 4067a), because the error is twice the
heading's angle from the x axis. `client::world::tests::
a_figure_is_turned_as_get_position_turns_a_model_point` holds the drawn map
against the port at every top-byte facing, and the unmirrored turn misses.
**Reading only, and by eye:** the rest pose, the building's model. The
pose's composition
is pinned by `figure::tests::the_key_is_applied_inside_the_rest_transform`,
which turns red with the order swapped, and by eye a posed rifleman aims
with both hands at the shoulder. The `graphic_dt` inside a frame (the client
draws at 0) and `load_hier`'s key flags (a blend skipped within 0.01 and 0.1)
are not reproduced. Not established: why our `fill` of a `rotate_z`
quaternion turns opposite to `get_position`'s `R(d)`, when the same `fill`
of the nodes' rotations poses a figure that looks right by eye. The
figure-level map is pinned to the port, and the node-level convention
has not been read again.

**What is not established.**
- ~~**Why the camera moved between run1441 and run1559.**~~ Both start at
  the capital and were moved off it on one axis (§3.31, item 4437).
- **A mid-game height table.** Only the start's `DUMP_ALL` blocks print
  one, so the condition is not checked past frame 37.
- ~~**What a building draws.** The sprite and its anchor are the original's.
  The `zbuffer` model's own placement is unread.~~ The sprite and its place
  are read and packet-backed (item 4076, `docs/FORMATS.md`, "What a
  building draws"). The `zbuffer` model is the depth. Its own placement,
  and whether a figure behind the sprite is hidden by it or by the
  anchor's depth, are unread (parked 4076b).

## 3.7 The map's trees, where the original stands them (item 4080)

**How it was established.** The placement is ported from `ObjectsOut::sort_trees`' path and checked as a value
diff against the original's own functions on run1559b's packet (`tools/render/tree_points.py`, which calls
`make_tree_mask`, `place_tree` and `world_to_screen` under unicorn). A forest cell is `WData.flags & 0x20`, carried
through the door as `TerrainScene::flags`. Each cell draws its own local `Random` seeded `(ulong)(cx·7 + cy)` at its
centre, so a tree's place is a function of the map, not of the session. Slot 0 falls into slot 1 (the jump table
sends it to code with no break between them). The model is `(y + x) % 24`. The transform is `(s, −s, s)` then the
place, with no turn, and `s` = `treescale` × 3. z is `find_data_z` over the cell's corners. `rondata::artdata::
tree_art` reads the tileset's `treescale` and `graphics.txt`'s `#<TILESET>_TREE_MODELS0` list.

**Diff-backed:** on frame 3279 the runner's forest cells are the packet's 189, and all 60 trees on the 12 visible
forest cells agree on cell, mask, slot, place, z, model and pixel
(`client::world::tests::the_trees_stand_where_the_packet_stands_them`; shifted one cell, 0). 320 sweep rows (16
masks × 5 slots at four cells) agree too (`render::trees::tests::every_place_the_packet_prints_is_ours`).

**Diff-backed, the geometry:** the packet holds each visible forest cell's trees as the original assembled
them, in world space (`RTreeData::tree_cache`, `TreeCacheEntry::cache_verts[7]`, printed by
`tree_points.py`'s `cache` rows). On all 12 cached cells, our five models placed by `tree_placement` span the
same extent to within 0.001 on all six bounds. At 1.05 × `tree_scale` no cell agrees
(`client::world::tests::the_trees_are_the_packets_own_geometry`). The scale, the `(s, −s, s)` transform and the
models are therefore the original's.

**The leaves** (item 4082; each claim read on the listing, and the bold ones checked on run1559b's packet with
`tree_points.py`'s `rstate` and `section` rows).
- *The state.* `GraphicPieces::init_tree_map@008f7c20` gives the tree flush `render_states[9]`.
  `Scene::init_render_states@008ba450` sets `enables |= 0x20084`, `alpha_func` Greater, src/inv-src alpha blend
  and stage 0 `alphaop MODULATE`; it leaves `alpha_ref` at `RenderState::init@00535ba0`'s 0. **Packet: enables
  0x20087, zfunc 3 (LessEqual), alpha_func 4 (Greater), alpha_ref 0, cull_mode 2.**
- *The bits* (d3dgl's listing). `set_depth_stencil_state` (DLL `0x1002b5f0`): depth test `enables & 1`, depth
  write `(enables & 3) == 3`. `set_shader_options` (`0x1002db30`): `enables & 0x80` is the alpha test at
  `alpha_ref / 255`, `TEST_GREATER` being `clip(a > ref)`. So the trees depth-test, depth-write and alpha-test at
  0. **Land units' `render_states[3]` reads 0x20287**: they depth-test and write too.
- *The cull.* `set_rasterizer_state` (`0x1002b410`) sets `FrontCounterClockwise` and maps cull_mode 0/1/2
  through `0x100dd094` to NONE/BACK/FRONT, so mode 2 culls a triangle wound counter-clockwise on the target
  (`render::silhouette::Cull`).
- *The textures.* `#<TILESET>_TREE_TEXTURES0`'s first seven lines are the bark and six leaf layers
  (`TreeArt::textures`). **Each of `RTreeData::tree_textures[7]` holds one mip level.** `ImageIO::decode_tga`
  writes a bottom-origin file from its last row up, so v = 0 is the image's top row.
- *The sections.* `TreeTransformMethod::make_index_table@00920df0` names a model's nodes into six slots: `root`
  and `Trunk` the bark, `Bottom_1_*` texture 1 or 2 by A/B, `Middle_1_*` and `Middle_2_*` 3, 4 or 5 by A/B/C,
  `Top_1_*` 6 (`render::trees::slots`). **Diff-backed: compared without case, all 12 cached cells agree with the
  packet's per-section vertex and index counts; with case, none; each texture shifted one on, none**
  (`client::world::tests::the_leaves_are_the_packets_own_sections`).
- *The order.* `Scene::render@008b3270` runs `pop_all_zoomed_in@00655e70`, which draws and flushes the figures
  and then calls `flush_trees` (when `draw_flags[1] & 4`). The trees follow the figures under the same LessEqual
  test, so a figure in front of a tree is one nearer than it.

**The draw.** Each tree is its model at rest. The window draws it textured (item 4173, below; flat green before), and `--no-trees` leaves it out. In
candidate C's key buffer a tree is rasterized after the sprites, its fragments cut by the leaves' alpha and cull
above (`Leaves::Alpha`, the default), so it hides what stands behind it, and it is scored by §5.3's tree rule. A tree is not a draw-list piece, so K's M (§5.4) is not widened and K holds at 59 of 59.

**The count** (§5.3): **29 of 33 → 25 of 29** as solid cards (4080), **→ 26 of 29** with the leaves cut (4082):
0/6 0.348 → 0.513. Before the count, on our buffers: of the five figures' pixels a tree's triangle covers, the
leaves' texels cut 12, all 0/6's, and on every covered pixel the tree is the nearer, by 190–1,300 camera units.
So four figures by the woodcutter, which the photograph shows in front of the pine, stay hidden (parked 4082a).
The rejected readings, `TreePixels::Scene` and `Leaves::Solid`, read 26 and 25 of 29. **→ 30 of 33** with the
figures' silhouettes (4085, §5.3 "The silhouettes"): on the pixels our pine covers, the photograph holds neither the
figure's own colours nor the leaf's but `render_states[1]`'s `tfactor`, the owner's unit colour at 128/255 (4103), over the leaf —
red on 94–97 % of each of the four figures' covered pixels and 4–22 % ten pixels over, the colour's share by least
squares at a mode of 0.5–0.6 — and the pine stands where ours does. The figure stands behind the tree in the
original too; it is drawn over it. The rejected readings with the silhouettes: `Silhouettes::None` 26 of 29,
`TreePixels::Scene` 29 of 33, `Leaves::Solid` 29 of 33.

**The trees' own colour** (item 4173; `client::trees`). *The draw, read off run1566b's card trace* (the pass after
3279, §3.14): the trees are one draw a texture, the bark and the six leaf layers of `#EARLY_AUTUMN_TREE_TEXTURES0`
(`tree_Tea_*`), each stage 0 `ADDSIGNED(TEXTURE, CURRENT)`, stage 1 `MODULATE(CURRENT, TFACTOR)` at a white factor,
alpha `MODULATE(TEXTURE, CURRENT)`, enables 0x20087, `alpha_func` Greater at 0, options `ALPHA_TEST VERTEX_COLOR_DIFFUSE
TL_FAKE_LIGHT` and no `LIGHTING`. *The vertices, off run1559b's packet:* every `tree_cache` entry's vertex is eight
dwords, xyz, the `D3DCOLOR` `0xff808080`, two texcoords (`TREE_DIFFUSE`). *The shader* (`ps_global.hlsl`, read):
`TL_FAKE_LIGHT` without `LIGHTING` raises the stage colour to 1.9 and multiplies by the HDR 5; the tone map follows
(§3.14). d3dgl's argument table (`0x100fe0c8`, built at `0x10002730`) writes `TA_CURRENT` as `COLOR_CURRENT` on
either stage, and the shader starts `outColor` at 1; Direct3D's `CURRENT` on stage 0 is the diffuse.

*The rule, committed before the count.* A tree is scored when its own pixels in the key buffer — `TreePixels::Scene`,
the leaves' alpha test and cull, the silhouettes taking a figure's pixels — number 40 off the photograph's
`INTERFACE`. No footprint is read off the photograph: the trees stand in register (4080, 4085), so each own pixel is
read against the photograph's pixel under it, by the colour reader (`HUE`) and the luminance reader (`LUMA_READER`),
on `paint_cut`'s texel coloured four ways (`TreeColour`): **Flat**, the client's green as its sRGB target stores it
(the count as drawn, pinned first; expected 0); **Texel**, `ADDSIGNED` with the vertex diffuse, `t + 0x80 − 127.5`;
**FakeLight**, Texel through `TL_FAKE_LIGHT` and the tone map at the clamp (`fake_light`); **Literal**, `CURRENT`
the initial 1, `t + 127.5` clamped, through the same. `RUN1559B_3279_TREES` is the colour reader's count; the drawn
candidate is the one most trees agree with by colour, a tie broken by the luminance count, a second tie keeping
Texel; `RUN1559B_3279_TREES_LUMA` is the luminance count beside it. Made to fail at run1441's camera. The painter
and `client::gpu` bind the winner's texel alike.

*The count* (`client::trees::tests`; **diff-backed**: the card's tree state, `the_trees_draw_on_the_card`). Of 56
trees scored: Flat **0** (luminance 1), pinned first; Texel 21 (56); **FakeLight 37** (54); Literal **0** (0). So
FakeLight is drawn, `RUN1559B_3279_TREES` **0 → 37 of 56**, `_LUMA` **1 → 54**; run1441's camera reads 0 of 57. The
photograph kills `CURRENT` = 1 on stage 0: whatever d3dgl's table writes, the tree takes the vertex diffuse there. Of
FakeLight's lit pixels 93,177 of 162,307 agree; the opaque texels' 37,408 of 50,170, the translucent ones' (alpha under
255, 69 % of them) 55,769 of 112,137. **On the client's still** (§3.15's harness) the row is the painter's, 37 and 54,
every tree within 5 % of its painted agreement (`RUN1559B_3279_TREES_STILL`). The client draws the trees after the
figures' soup and before the guys pass, LessEqual with depth written, no cull (mode 2 culls nothing on this frame).

*What it moved.* A silhouette over a tree now blends over the tree as drawn: `RUN1559B_3279_COLOUR` **18 → 17**, a
named regression. 0/1's 159 behind pixels agree 81 → 66 (80 needed); composed before the tone map, 11. On the still
`_COLOUR_STILL` holds 14 (0/1 30 → 64, the painter's 66), `_TRACED_STILL` **31 → 32**: 0/1's ring no longer holds a
silhouette's red over flat green (4171a), 0.159 → 0.850.

**The trees' own light** (item 4221): the leaves blend and their textures take the tileset's tint, §3.23.

**The shadows (item 4182; read on the listing, the rule committed before its count, `53f6cfdfd`).** A shadow is
a decal. `DecalTransformMethod::execute@00923a70` lays a flat world-space quad from a `DecalRDataStruct`, and
`DecalFlushMethod::execute@00923fd0` draws it under an identity transform. The angle is truncated and folded, a
negative `a` to `359 − (−a mod 360)`; `Point<float>::rotate@00420b10` then turns both axes by **−a**, `r1 = (cos a,
−sin a)`, `r2 = (sin a, cos a)` (item 4193; `sim::combat::quat_rotate`, diff-backed on run1471). Then `x = loc.x + (±hw·r1.x ± hh·r2.x − xoffset)·xstretch`, `y = loc.y ± hw·r1.y ±
hh·r2.y`, `z = loc.z`. The texcoords cover the whole texture, or a quarter for corners 0–3 (`render::decal`).
- `draw_tree_shadow@00905910` runs at every placed tree (`sort_trees`): 192 × 192, angle 0, stretch 1.5, offset
  38.4, corner `(int)(x + y) % 4` of the tileset's eighth `TREE_TEXTURES0` line.
- `draw_unit_shadow@008e8fa0` runs from `GuyOut::draw_shadows@005dc070`: `shadowwidth`/`shadowheight` × 3, the
  `<SHADOW>` that `shadowtype` names, angle `180 − fast_angle_to_degrees(get_render_angle)`, unfolded, stretch
  1.25, offset 0.25, at the point
  plus `shadow_offset`. On run1559b's packet 31 of 32 offsets lie within 11 units (`tree_points.py --guytree`).
- On run1566b's pass after 3279 they are draws 116–118, 124 and 119. Each is `BLACK` (alpha 255), alpha
  `MODULATE` texel and vertex, enables 0x20084 (no depth test). They come after the land, roads, borders and
  tracks, and before the mountains (121).

*The rule.* A photograph pixel is under a shadow when three things hold. It lies in a projected decal of the frame
(every tree `tree_list` stands, every drawn guy whose piece names a `<SHADOW>`). The decals' `1 − Π(1 − α)` there
(level 0, nearest) is at least `1 − 1/1.2`. And `ground_why` calls it ground or window. A tile scores on 40 such
pixels. Both sides' means over those pixels are read by `HUE` and `LUMA_READER`, the still against the
photograph. *Counted* (`client::shadows`), luma, hue at 92 (93 of 104 since 4193's turn moved the selection):
- **The before draw, `World::shadows` off: 41 of 105.** Tree tiles 13 of 68, figure tiles 28 of 37 (36 since 4193).
- **Blended after the tone map, as a plain alpha blend: 24.** Ours is 0.79 of theirs.
- **Taken before it, `T(T⁻¹(g)·keep)` (`client::gpu`'s keep map and shade pass, §3.14's curve): 89.** Trees 61 of
  68, 1.29 → 0.93. This is drawn.
- **The guys' decals as 4182 read them: 66.** Figure tiles 5 of 37. **Turned by −a (4193): 78 of 104**, figure
  tiles 17 of 36. Not drawn: drawn without them, 89 of 104 and figures 28 (4193a).
- **Mirrored, the made-to-fail: 59 of 108** (60 since 4193).

**What is not established.**
- ~~The leaves' alpha~~: read and applied, above (item 4082).
- ~~Why four figures the photograph shows in front of the pine stand behind it in ours~~: they stand behind it in
  the original too, and are drawn over it as silhouettes, `render_states[1]` (item 4085, §5.3 "The silhouettes").
- Which land units take method list 1 rather than 0, 2 or 4 of `init_land_unit_map`: every figure on frame 3279's
  photograph that stands behind a tree or the woodcutter is drawn so, and the selector is not read.
- ~~The order of figures among themselves in the guys pass~~: read (item 4087). `UnitOut::draw@00615b80` keys
  `Tree<Guy*,float>` by `1e7·type + 1e4·cur_anim + 100·cur_time − 1e-5·(x·m8 + y·m9)` (a guy on a tile with
  flags `0xc`: the last term alone), and the pass walks it in order: a batch by unit type, not a depth sort. On
  run1559b's packet the riflemen (type 110) precede the tanks (246). Every list writes depth with `zbias` 0, so
  the order decides no opaque pixel; whether a silhouette (list 1, not written) lies over a nearer figure turns
  on the type ids.
- ~~A vehicle's tilt to the slope (item 4087; parked 4087a)~~: read and drawn (item 4089, §5.3 "The tilt";
  `render::slope`). Not established: the draw clock the ease runs on, which the packet puts at about one draw
  per 11–16 sim frames (parked 4089a); the client draws the ease's fixed point.
- The blend: the key buffer keeps a fragment whole where its alpha passes; the original blends it, which moves
  colour, not a footprint. Item 4173 measures what it costs: the translucent texels part 50 %, the opaque 25 %
  (parked 4173a).
- ~~The trees' shadows: draw 119 of the pass, `tree_t_shadows.tga`, `SELECTARG2(TEXTURE)` at enables 0x20084, the
  dark patch under each tree on the photograph; not drawn (parked 4173c)~~: read and drawn, the figures' with them
  (item 4182, "The shadows" above).
- What the guys' decals still miss (4193a). ~~4182c's 28 → 5~~: the turn's hand, 5 → 17 of 36. The
  photograph's figure shadows now fall where ours do, broader and shallower; one level, `MIP_POINT` at bias +1,
  the tint, the vertex alpha, the size and the corners are read and are not it (journal 4193). Also not
  established: ~~the city's paved base, which is `RoadsOut`'s (4182a)~~ — it is not `RoadsOut`'s but the
  footprint weathering, read and drawn (item 4190, §3.17); the asphalt ring around it is `RoadsOut`'s (4190a) —
  and the `shadow_offset` (4182d).
- Why 0/1 behind the pine agrees with the raw texel under its silhouette (81 of 159) and not with the drawn leaf
  (66), nor with the blend before the tone map (11) (parked 4173b).
- Why tree models 9–15 agree at 0.71–0.81 and the rest at 0.34–0.63, the photograph greener on the latter's opaque
  texels (parked 4173d).
- The depth of a building's sprite against a tree. Ours puts the anchor's flat draw-list depth against the tree's
  per-pixel depth. The original's sprite may carry its `zbuffer` model's depth (parked 4076b).
- The tree's idle animation, which is not posed.
- The section name `#<TILESET>_TREE_MODELS0`. It is a reading, checked by the count of models (24, all of
  which decode), and since by the packet's geometry on 12 cells.
- Whether cutting a tree moves `terrain_version`.

## 3.8 The transition patch (item 4134)

**What it is.** A land-0 cell next to a cell one `land_sub` below it lays a second
texture over its base: the base of `land_sub − 1`, through one of 14 alphas, at texcoords that
pick a quadrant of the alpha and turn it. The port is `client::patch`. From the cells'
`(land, land_sub)`, the tileset's `COAST_BASE` and `BASELAND` count and the texture fractal, it makes
the edge masks and then the choice. It draws nothing. The oracle is run1559b's packet, printed whole by
`tools/render/patches.py`: every patch, every cell, both mask arrays, and the tables.

**The rule, as ported.**

1. *The queue.* `mark_nodes` runs `mark_trans_flags` on every cell, row-major, on masks that start
   at zero. A cell is queued when one of its eight neighbours lies one step below it under
   `TileSet::is_combo_acceptable`. Within a land that means the same land, sub one less.
   `create_transition_renderables` visits only the queued cells.
2. *The masks.* Each cell edge holds a 9-bit word with three 3-bit fields: block (shift 6), connect
   (shift 3) and fill (shift 0). `edge_mask_x` holds the vertical edges and `edge_mask_y` the
   horizontal ones (type record `+0x495c` and `+0x4960`; shipped at `+0x40` more, like
   `transitions`). `create_nodes` allocates `(w + 1)·h` of the one and `(h + 1)·w` of the other,
   zeroed; a write lands only where its index is a cell, so the edges at `x = w` and `y = h` stay
   zero. Setting a value in the block field also clears the same bits of the connect field
   (`set_edge_x`, `set_edge_y`).
   - *`mark_trans_flags`, per cell.* The first orthogonal neighbour (N, E, S, W order) one step
     below queues the cell. `add_unique` refuses a cell already queued, so the later sides do
     nothing. It connects all four edges (connect 7), runs `check_for_tendrils`, and if that
     blocked nothing, blocks the edge facing that neighbour (block 7). A cell with no lower
     orthogonal neighbour but a lower diagonal is queued too: it ORs connect 7 into four
     `edge_mask_x` words (its two sides, the left side again and the left side of the cell below,
     exactly as the decompile prints and as the packet agrees), then runs `check_for_tendrils`.
   - *`check_for_tendrils`.* With the eight lower-neighbour flags it does three things.
     - Each corner whose two sides are not lower takes a fill bit on its two edges, or the block
       bit if its diagonal is lower.
     - Two opposite lower sides with the other two not lower block both other edges with 5.
     - Three lower sides block the fourth with 5 and its fill bit 2, and connect the two edges
       beside it on the neighbour across it.

     `neighbor_count` is called and its result dropped.
3. *The codes.* `build_trans_flags` reads one 12-bit code per field. The top edge goes in bits 9–11,
   the right in 6–8, the bottom in 3–5 and the left in 0–2. The bottom and left groups are
   bit-reversed through `bit_reversal`.
4. *The checks.*
   - `check_blocks` opens a full group whose neighbour lies one step below. It closes an open
     group whose neighbour lies one step above. Then each corner bit drags its neighbour across the
     corner.
   - `check_connects` gives an empty group facing a lower neighbour the *complement* of the block
     code's group, `connect |= ~(block & g)`. The listing's `and; not; or` confirms the whole-word
     complement. It clears a set group that faces any other cell.
   - `check_fills` clears a group facing another cell, and clears whatever the block code holds of
     it.
   - When nothing blocks, `check_for_diagonal` runs. Two orthogonal neighbours equal to each other
     and not to the cell set a corner shape. Off the map counts as land 0, sub 0. With no such pair,
     a lower diagonal neighbour sets one.
   - Finally an empty side takes its middle fill bit, and two empty sides that meet take their
     corner.
5. *The pick.* `Transitions::init` names each alpha's eight orientations from its file name, a
   12-digit binary code: the code, its three rotations by group, and the four bit-reversed mirrors.
   `Transitions::find_map` admits an orientation when all of these hold:
   - it shares no bit with the block code;
   - it holds every fill bit;
   - it has a bit in each group the connect code touches;
   - it is zero when all three codes are zero.

   The admitting alphas are the candidates, in table order. The fractal picks one at
   `⌊frac · (n / 100)⌋`, held below `n`, and the same rule then picks an orientation among the
   admitted ones. All of this is single-precision arithmetic, done here in `sim::num::Single`.
6. *The texcoords.* Orientation 0–3 turns the cell's own `trans_texcoords0` point as
   `(1 − u, 1 − v)`; orientation 4–7 turns it as `(u, 1 − v)`. The switch's jump table shows which
   case gets which input; the decompiled bodies hide it. The quarter turns per orientation are
   2, 3, 0, 1, 2, 1, 0, 3, turning `(u, v) → (v, 1 − u)` about the centre. The result is halved and
   moved into quadrant `⌊frac · 0.04⌋`. Quadrants 1 and 2 add ½ to u; quadrants 2 and 3 add ½ to v.

**What the packet's diff backs** (`client::patch::tests`):

- *Stage 0, the fractal.* `Fractal::init(61, 61, 0, 2, World.seed)` gives the packet's `frac` on all
  2,064 patched cells, on the start dump's `World.seed`.
- *The orientations.* From the 14 file names, the eight codes are the packet's on every alpha.
- *Stages 2 and 3, on the packet's own masks* (`RUN1559B_3279_PATCH_ON_ITS_MASKS`). Of the 2,810
  land-0 cells:
  - 1,509 of the 1,512 drawn patches take our alpha, and all 1,509 take our texcoords at all 25
    vertices;
  - all 113 emptied patches are "none" under our rule;
  - all 1,185 unpatched cells are "none" too.

  Each stage was perturbed once:

  | perturbation | drawn alphas | texcoords |
  |---|---|---|
  | the seed one on | 1,506 | 584 |
  | one patched cell's sub set to 0 | 1,508 | 1,508 |
  | the orientation mirrored | 1,509 | 0 |

  The texcoord rule was found against the packet: the flip first (799), then the turn's sign
  (1,509).
- *The counts.* The packet holds **1,512** drawn land-0 patches and 113 without geometry, 1,625 patch
  records in all. Item 4132's "1,399 drawn" took the 113 off twice.
- *Stage 1, the whole chain from the cells alone* (`RUN1559B_3279_PACKET_PATCH`). It marks the masks
  from the packet's `(land, land_sub)`, then runs the checks, the pick and the texcoords. The result:
  - **all 1,512** drawn patches take our alpha and our 25 texcoords, the three cells above
    included;
  - all 113 emptied patches are "none";
  - all 1,185 unpatched cells are "none".

  The queue is exactly the cells step 1 names. Clearing any one field of our masks (connect, block
  or fill) drops the drawn count.
- *Our masks against the packet's* (`RUN1559B_3279_PACKET_MASKS`): 3,402 and 3,375 of 3,660 edges.
  This is not whole, and is not meant to be: the packet's masks carry the spot updates that came
  after the patches were laid.
- *On our own cells* (`RUN1559B_3279_PATCH_ON_OUR_CELLS`): our mapgen's `land_sub` lags the packet's
  on 31 cells (4129b). Here 1,471 of 1,512 drawn patches take our alpha and texcoords, 79 of 113
  emptied patches are "none", and 1,185 of 1,185 unpatched cells are "none". All 75 cells that part
  are one of the 31 (27) or next to one (48).

**Where the 113 come from.** `Terrain::spot_update_land` handles a land change mid-game. It resets the
four edge masks of each cell in its list to `0x38`, empties that cell's patch (counts, bucket and
texture zeroed), re-marks the cell, and reruns the pass. A cell it empties that is not re-queued
keeps an empty patch. Our rule draws nothing there, and neither does the original.

**What parts on the packet's own masks, and why.** Three cells part there: (41, 15), (56, 25) and
(45, 28), each carrying alpha 13. On those masks the candidates are alphas 1, 7 and 13, and the
fractal picks index 1, 0 and 0. On masks marked fresh from the same cells, all three take 13. So
the masks went stale, not the patches. `spot_update_land` sets an updated cell's edges to `0x38`
and re-marks it. Because the queue is never cleared, a cell already queued skips its sides, and an
edge it shares with a neighbour changes after that neighbour's patch was laid. The parting edges
cluster on the 31 cells 4129b found moved. Further out they are whole blocks of bare connect
words, which are updated regions whose change left no net `land_sub`.

**What rests on the reading alone, and what is not established.**

- The history: which cells `spot_update_land` updated, and in what order. It is not on the packet,
  so `RUN1559B_3279_PACKET_MASKS` stays short. Nothing the pick reads depends on it.
- ~~Two inputs come from the packet rather than our data~~ — **answered by item 4139** (§3.9):
  `COAST_BASE` 3 and `BASELAND`'s four bases (`TileSetData +0x62c`, `+0x208`) are read through
  `rondata::mapgen::tileset_groups` and asserted equal to the packet's. The cross-land branches
  that use them are reached on the land-1 and land-2 borders and held only in aggregate by the
  count above.
- `Transform::rotate_z`'s direction; the packet fixes it.
- Land 1 and land 2 patches (319 and 120). ~~The draw (parked 4132a, 4132b)~~ — **answered by item 4139** (§3.9).

## 3.9 The transition patch, drawn (item 4139)

**What it is.** The patch §3.8 chooses, laid by the CPU painter and the client.
`client::ground::ground_patch` gives each patched `BASELAND` tile not under a mountain its
two triangles. Each corner carries a texcoord into the patch's base, which is the base of
`land_sub − 1` at the cell's own sub-tile, and a texcoord into the alpha, which is the patch's
grid point in eighths. `our_patches` runs the choice on our own cells. It takes the tileset's
`COAST_BASE` and `BASELAND` count from `rondata::mapgen::tileset_groups`, which equal the
packet's 3 and 4 (parked 4134b, answered), and the texture fractal on the start dump's
`World.seed`. `World::drawn_terrain` groups the triangles into one `PatchMesh` per (patch's
base, alpha). `gpu`'s `fs_patch` draws them after the base.

**The pass, as read.** `TerrainOut::render`'s `showtrans` block draws per (alpha, `landindex`)
batch. Its state is the `RenderState` at `TerrainOut +0x442c`, filled in `one_time_init`.
The fields are named by the type record and the values by the PDB's enums.

| field | stage 0 (the patch's base) | stage 1 (the alpha) |
|---|---|---|
| colorop | MODULATE (TEXTURE, DIFFUSE) | SELECTARG2 (CURRENT) |
| alphaop | SELECTARG2 (DIFFUSE) | MODULATE (TEXTURE, CURRENT) |
| address u, v | CLAMP | CLAMP |
| mag, min, mip filter | POINT | POINT |
| mipmap_bias | — | −1.5 |

The blend is SRCALPHA over INVSRCALPHA, after the base. So the output is the patch's base × A
plus the frame × (1 − A). 4132's two assumptions are kept: A weights the patch's base, and the
level is 0. λ, from each scored tile's own footprint, runs from −1.27 to −0.47; less 1.5 and
rounded, it gives level 0 on all 503. One thing is corrected: the alpha is read with point
sampling, clamped, not bilinear. `RUN1559B_3279_PATCH_READS` counts each read with our choice
on the packet's cells:

| read | wins of 503 |
|---|---|
| A, bilinear wrapped (4132's) | 395 |
| A, nearest texel, clamped (the pass) | **402** |
| 1 − A, either | 120, 122 |

**What the diffs back** (`client::ground::tests`).

- `RUN1559B_3279_GROUND_BLEND`: our choice wins **402 of 503** on the packet's cells and 402 on
  our own. The controls reach 15, 32, 5 and 44. Against 4132's 395 it gains 24 tiles and loses 17.
  127 of the 503 carry an emptied patch, and every read draws the base alone there; all 127 are
  asserted to be ties. On the 376 drawn tiles alone (`RUN1559B_3279_GROUND_BLEND_DRAWN`) it wins
  **282**, against 275 for the packet's own patch and a best control of 147. The losses lean to
  the cell's sides and corners, where A is mixed.
- `RUN1559B_3279_GROUND` is re-pinned with the patch laid: **949 → 1,051 of 1,109**. 103 tiles
  are gained and one is lost, (11, 189). Sub 3 goes from 45 of 148 to 148 of 148. Of the 58 left,
  47 are a mountain's own draw, 8 sit inside one base and 3 on a blend. Drawing with 1 − A drops it
  to 886. The fractal's seed one on leaves it at 1,051. *This row sees that the patch's base is
  laid, not which alpha.* Every tile drawn in base 2 still scores 1,053. The base alone stays
  pinned as `RUN1559B_3279_GROUND_BARE`.
- `RUN1559B_3279_GROUND_BASE` is re-pinned with the rule's draw carrying the patch: **758 → 951
  of 1,003**. 193 are gained and none lost, against the one-base controls' best of 697. The seed one
  on drops it to 923, and the luminance r from 0.618 to 0.595. 4129's base-only 758 stays pinned
  as `RUN1559B_3279_GROUND_BASE_BARE`.
- On the card, frame 3280's still (`client --still`) differs on 323,043 of 2,073,600 pixels from
  the same frame with the patch's uploads emptied. That shows the pass draws. It is not a score.

**What rests on the reading alone, and what is not established.**

- Stage 0's own filter and addressing: the state reads POINT and CLAMP. Both the painter and the
  client sample the patch's base as they sample the base, bilinear and wrapped. This is unmeasured
  (parked 4139a).
- The client's blend runs in the sRGB target's linear space. The original's card blends the
  stored values. The GPU frame is not scored against the painter (parked 4139b).
- The patch on land 1 and land 2 (319 and 120 on the packet), and every pass after it.

## 3.10 A mountain's own draw (item 4141)

**What it is.** A placed range drawn as `TerrainOut::render_mountains`
draws it, over the ground §3.9 lays beneath it, by the CPU painter
(`client::ground::MountainArt::over`) and the client (`gpu`'s
`fs_mountain`). Before it, the painter and the client laid the debug grey
on every tile under a mountain.

**The art, as read.** `render_mountains` walks the sixteen template slots
and draws each range's mesh in two passes:

| pass | stage 0 | stage 1 |
|---|---|---|
| ring, first | `TileSetData::mountain_alpha`: the tileset's `<MOUNTAINS>` `ALPHATEX` | `MountainRangeOut::ring_alpha`: the template's `RING_ALPHA_TEX` |
| main, second | `TileSetData::mountain_base`: `BASETEX` | `MountainRangeOut::mountain_alpha`: `MAIN_ALPHA_TEX` |

The two `MountainRangeOut` fields are named by the type record (+0x1d0,
+0x22c, behind the virtual base's 4). `TileSet::init` names the files.
`rondata::artdata::mountain_textures` and `rondata::mountains::alpha_files`
read them. On early autumn, stage 0 is `t_mountain_plain.tga` and
`t_mountain_blend.tga`, both 256 × 256. Stage 1 is 128 × 128 per template.

**The texcoords.** `MountainRange::init` lays a vertex at every fourth
pixel of the template's image where the alpha is lit. That is the tile
corner `4 · (tile − 4 · loc) + 128`. It gives the vertex two texcoords:

- stage 0: the pixel times 0.0625, so one repeat per cell, from the
  template's origin;
- stage 1: the pixel less the lit bounding box's near corner, over its
  extent, so the alpha is stretched over the box.

The listing settles both. The decompiler mangles the arguments here. The
constant 0.0625 is read from the PE. `TerrainOut::fill_mountain_data`
copies both sets into the mesh and gives every vertex the colour white.

**The pass, as read.** The state is `MountainsOut::mountain_blend`,
filled in `Mountains::init` over `RenderState::init`'s defaults. Its
fields are named by the type record and its values by the PDB's enums.

| field | stage 0 | stage 1 |
|---|---|---|
| colorop | MODULATE (TEXTURE, DIFFUSE) | ADDSIGNED (TEXTURE, CURRENT) |
| alphaop | SELECTARG1 (TEXTURE) | MODULATE (TEXTURE, CURRENT) |
| address u, v | WRAP | CLAMP |
| mag, min, mip filter | POINT, POINT, POINT | LINEAR, LINEAR, POINT |

The blend is SRCALPHA over INVSRCALPHA, and the alpha test is GREATER
against 0. So each layer is `t0 + t1 − ½` per channel, at A = `t0.a ·
t1.a`, laid over what is already drawn.

**What the diffs back** (`client::ground::tests`, frame 3279's
photograph, the 106 scored tiles under a mountain).

- `RUN1559B_3279_MOUNTAIN_VALUES`, before any reading: all 106 are on
  one range, template 14 at cell (4, 36). Under the row's bar the grey
  agrees on 59 and the ground as if no mountain stood there on **76**.
  `BASETEX`'s mean agrees on 60 and `ALPHATEX`'s on 0. Nearest by tile:
  41, 59, 6 and 0, with no tie.
- `RUN1559B_3279_MOUNTAIN_READS`, each read beside the ground, the best
  control:

  | read | agree of 106 | nearer than the ground |
  |---|---|---|
  | **the pass as read** | **105** | 85 |
  | the main pass alone | 105 | 91 |
  | 1 − A | 97 | 90 |
  | stage 1's colour ignored (no ADDSIGNED) | 62 | 35 |
  | the alpha unstretched (over 256) | 88 | 62 |
  | over the grey, not the ground | 98 | 77 |

  The read is kept: ADDSIGNED, the stretch, A as weight and the ground
  drawn beneath. *The count does not tell the ring pass apart*: the main
  pass alone ties it.
- `RUN1559B_3279_GROUND`, re-pinned with the draw: **1,051 → 1,097 of
  1,109**. The 106 go from 59 to 105, with 46 tiles gained and none lost.
  (12, 141), on the range's edge, is the one left. The grey's row stays
  pinned as `RUN1559B_3279_GROUND_GREY`.
- `the_client_draws_every_tile_once`: the client lays the ground under
  every mountain tile and each range's tiles twice, ring then main,
  after the patch.

**What rests on the reading alone, and what is not established.**

- Stage 0's filter: the state reads POINT. The painter and the client
  sample it bilinear and on level 0. This is unmeasured, as parked
  4139a is for the patch.
- ~~The diffuse. The vertex is white and the state's `tfactor` is set to
  `WHITE`. `TerrainOut::render` generates normals for the mesh, and
  whether lighting reaches the diffuse is unread.~~ The card lights the
  draw (§3.22, item 4246), and the range's own normals are the packet's
  (§3.22, "The mountain's own light", item 4269).
- `Mountains::init` adds a pixel-shader situation. Stage 2 binds
  `mountain_mtrl` (`BASETEX`'s `_mtrl` sibling) where the card answers.
  Which path ran under DXVK is not established. Neither is drawn.
- `TileSet::init` sets the tileset's tint on both stage 0 textures, and
  the tint is not applied.
- The range's own vertex heights, the mid-zoom mesh and level of
  detail, ~~and the snowcap underlay (`CoordInfo::add_geometry`)~~ (the
  snowcap is read below, "The peak draw (item 4274)"). The draw
  takes our terrain mesh's tiles.
- How the original draws the ground under a mountain cell. The count
  backs only that a ground is there (105 against 98 over the grey).
- The client blends in the sRGB target's linear space (parked 4139b). The
  GPU frame is not scored. Item 4172 moved `fs_mountain`'s ADDSIGNED onto
  the stored bytes: run in linear space it drew the body at Y 52 on the
  still against the photograph's 142, where the painter reads 0.83–0.92;
  after, 127. The layers' blend over the ground is still linear.

**The peak draw (item 4274).** *2026-11-15, Opus 5.5. Read on run1559b's packet
(`tools/render/snowcap_packet.py`) and both card traces; not drawn.* The range's third
draw on the card, `t_mountainpeak` on both stages, is no part of `render_mountains`. It is
the tileset's `snowcap` underlay (`<UNDERLAYS>`, the fifth entry), drawn by
`render_weathering(4, 4)`, which `Scene::render@008b3270` calls after `render_mountains`
and `CliffsOut::render`.
- *Where.* `adjust_for_mountains@008703c0` marks the cell that holds a range's peak tile
  (flag `0x200`, the tile's place in the cell in `snowcap_offsets`) when the template's
  `mountain_size` is not 1, and sets `snowcap_size` 6 when it is 2 or 3. The peak is
  `MountainRange::init@008998b0`'s first template vertex of greatest height, rows outer,
  at `(px − w/2) / 4` tiles from the range's origin. `CoordInfo::add_geometry@0084bef0`
  then calls `add_weather_underlay@00874d00` on the 6 × 6 tiles from the peak less 3,
  clamped to the map. An odd corner steps back one and the side grows to even.
- *Texcoords* (the listing, `874e21`–`875167`, constants read from the PE). UV1 is the
  corner offset over the side times ½, plus a quadrant's offset of ½ on u, v or both. The
  quadrant is `random_map_pool[(4W + 1)·x + y] · 4 / 100` at the unaligned corner, with a
  ceiling of 3. UV0 is UV1 less that offset, times 2: the whole texture. Every vertex
  takes the land's own vertex colour, and the first vertex alone takes alpha 127.
- *The packet* (frame 3294): slot 4 holds 63 vertices and 96 faces over tiles (10–18,
  138–144). m10's peak is pixel (120, 116), tile (14, 141), so the corner is (11, 138),
  widened to 8 × 6: the slot's bounds exactly. UV0 steps ⅛ and ⅙, and UV1 half those from
  (0, 0), the first quadrant. The colours average (177.7, 181.0, 203.4) and reach
  (4, 9, 47) at (10, 140): the land's ambient (0.01, 0.03, 0.18) where N·L is near 0.
  22 of 63 are white.
- *The state* (`client::tint::card::the_mountain_s_draws_on_the_card`, on both traces):
  enables `0x20004` with `TL_FAKE_LIGHT`. Stage 0 is `MODULATE(TEXTURE, DIFFUSE)` for
  colour and `SELECTARG2` (the vertex alpha) for alpha. Stage 1 is `SELECTARG2(DIFFUSE,
  CURRENT)` for colour, which passes the colour through, and `SELECTARG1(TEXTURE)` for
  alpha. So the pixel is UV0's texel times the land colour, laid at UV1's texel alpha by
  SRCALPHA over INVSRCALPHA, with no alpha test, clamped on both stages. The vertex alpha
  never reaches the pixel.

So the photograph's dark blue-grey crest is the land's light on the steep corners under
the peak's texture (grey-brown, mean alpha about 100). *Coverage:* diff-backed: the state
(the card's two traces). On the packet: the patch's tiles, texcoords and colours. On a
reading: the peak's choice and the marking (they reproduce the slot's bounds), and the
quadrant. *Not established:* ~~the quadrant against our `random_map_pool` (r = 0 here)~~ (the
pool is the packet's, below), and `TL_FAKE_LIGHT`'s branch on a land colour.

**The snowcap, drawn (item 4275).** *2026-11-15, Opus 5.5. `client::snowcap`, `fs_snowcap`;
scored on run1559b's still.*
- *The patch.* Per placed range: the template's peak ([`rondata::mountains::peak`]) at
  `(px − 128) / 4` tiles from the range's origin cell; none for `area="sm"` (the three
  lists `Mountains::init@0089ad70` sorts by `area` set `mountain_size` 1, 2, 3; 1 is the
  one `adjust_for_mountains` skips, and template 14, `med`, draws). The corner is the peak
  less 3, clamped to `[0, 4W − 6]` on both axes (`add_geometry`'s call passes the side twice
  and `param_8` 1, so the quadrant divides by 4). An odd corner steps back and its side
  grows to 8. Only on a tileset whose `snowcaps` flag is set (`has_snowcaps`).
- *The quadrant* (the listing, `874e21`–`874eb4`, all SSE single). r = 1 is ½ on u (the
  inner loop's column term, `0x18`), r = 2 ½ on v, r = 3 both. `random_map_pool` is 45
  `internal_random` draws in, then `(4W + 1)²` draws of `get(0, 100)` row by row
  (`Terrain::init@00850f70`). **Diff-backed:** 58,081 of 58,081 bytes are run1559b's
  packet's (`the_pool_is_the_packet_s`; one draw early, they part). (11, 138) holds 17,
  so r is 0.
- *The texture.* `t_mountainpeak.tga`, tinted at load (`TileSet::init` calls `set_tint` on
  every underlay, `PF_DXT3`, three levels). It is bound on both stages.
- *The pixel.* `fs_snowcap` is `land_fake(texel(UV0) · land_vertex(N·L))` at the texel's
  alpha (UV1), blended SRCALPHA over INVSRCALPHA. `land_vertex` is `light_vert`'s colour
  and `land_fake` is the fake light's power, ×5 and the tone map, as the trees and the
  particles take it. The corner's N·L is the land's (`land_normals`) even while the
  client's `land_light` switch is off: the packet's colours are `light_vert`'s.
- **Diff-backed against the packet's slot 4** (`the_snowcap_is_the_packet_s_slot_4`, the
  dump of `tools/render/snowcap_packet.py`): over the slot's box, 63 of 63 corners, UV0 and
  UV1 exact on 63, `light_vert`'s colour exact on 63 (on the switch's flat N·L, 22), and
  faces 96 of 96 shared. The original lays a snowcap only on a cell in view, so the slot
  holds one patch. Ours lays every range's, 640 tiles, and the screen clips them.
- *The score.* `GROUND_LUMA_STILL` under a mountain **92 → 95 of 106**, the luma row
  1,059 → 1,061. The body is ours Y 146.4 → 144.6 against theirs 137.3.
- *Its own alpha (item 4279).* The client keyed the snowcap's stage 1 at 930, which is
  `SURF_ALPHA` 920 plus the surf's mask 10 (`<SURF>`'s masks are 1, 3, 5, 6, 10, 12). The
  alphas' cache is first come, so on run1559b the snowcap drew the surf mask's level 0, nearly
  opaque, over the range's right face where `t_mountainpeak`'s quadrant splat fades. Keyed
  apart (`SNOWCAP_ALPHA` 912; the surf owns 920–983, `world::SURF_MASKS`;
  `world::tests::the_alpha_keys_are_apart`, made to fail at 930): the photograph's bright
  streaks across the body (parked 4278a) are the splat's. Under a mountain **95 → 100 of
  106**, the luma row 1,061 → 1,066. The body is ours Y 143.7 → 141.0 against theirs 137.3,
  6 tiles paler. On the still, the right face's fine detail (high-pass at σ 3)
  correlates with the photograph's at 0.586 → 0.865; the left face, outside the patch, 0.834.

*Not established, on the reading alone:* stage 1's filter (linear and clamped as a
mountain's alpha, unread), the DXT3 quantisation of the tinted texel, the 45 draws on a
map other than Great Lakes, and the `sm` spelling as the size-1 class (the strings are
`int_str_array`'s; template 14's `med` draws, as the packet shows). By eye, the
photograph's crest carries a blue-grey sheen ours lacks: ours darkens there, but brown
(parked 4275a). On its own alpha (item 4279), the streaks are a little dimmer than
the photograph's (parked 4279a).

## 3.11 The clock, under its ceilings (item 4161)

**The session.** `client --lobby --headless --frame 0 --play --frames
600`: Great Lakes from our own start (`World::open_game(.., Game::Lobby)`,
which builds `FreeRunner::from_lobby` from run53's lobby choices), drawn
off-screen at 1920×1080 at the pinned camera. Each frame steps one tick,
draws, and waits for the GPU (`Gpu::wait`). The wait stands in for the
window's present, so the frame times count work and no vsync. The pinned
camera sees the human's capital, its citizens and the trees at frame 0.
A frame's phases are spans nested inside its `frame` span: `step`, `scene`
(the draw list, sprites, figure meshes and trees), `ground` (the heightfield
and its textured meshes), `gpu` (uploads, passes, submit) and `wait`.
`render::clock::Clock::read` names the slowest frame and the longest phase
inside it.

**The readings** (eight sessions on 2026-11-12, release, with three other
lanes gating beside them, load average 14 to 20):

| reading | range | median | ceiling |
|---|---|---|---|
| launch to frame zero | 635 to 1,220 ms | 705 ms | 1.5 s |
| p99 frame | 4.4 to 11.8 ms | 5.2 ms | 20 ms |
| slowest frame | 87 to 219 ms, frame 1 in all eight | 100 ms | 400 ms |
| peak resident set (sampled) | 239 to 256 MiB | 242 MiB | 320 MiB |

**The worst is the first frame, and its cause is first sight.** Frame 1
decodes the model, textures and sprite of every piece it shows. That is
`scene`, 36 to 57 ms, the longest phase in six of the eight sessions. It
also builds the ground's meshes (`ground`, 14 to 27 ms) and uploads both
(`gpu` and `wait`, 36 to 144 ms). Frame 2 still decodes some (`scene` 11
ms), and from frame 3 a frame takes about 4 ms. The phase that leads frame 1
swings between `scene` and `wait` under load. So the pin holds the frame
(`Ceilings::slowest_at`) and names the cause in words, never by a phase
name.

**What this item changed.** Before it, `--lobby` loaded the install's tables
twice and built the pair's runner from run1429's dumps, only to drop it. The
still read 1,474 ms to frame zero, 792 ms of it opening the pair, and 427
MiB. `World::open_game` loads once and builds only the game it names: 705
ms and 242 MiB. The pair's runner, holding its dumps, was most of the
memory.

**The pins.** `render::clock::CLOCK` holds the four ceilings and the
slowest frame. `crates/client/tests/clock.rs` runs the client binary as a
process of its own, so the clock is the client's and not the test
harness's. It reads the session's trace and fails on any ceiling the
session breaks (`Ceilings::broken_by`). The queue's `Clock:` line is
`rondata::diff::floors::clock_line` of the same constant. **Made to fail
once:** p99 at 1 ms and the peak at 200 MiB read "p99 frame 5.41 ms over its
ceiling 1; peak RSS 238.78 MiB over its ceiling 200". `render::clock::tests::
a_ceiling_under_the_reading_breaks` holds each ceiling one unit under a
fixed trace's reading. A ceiling falls when the client gets faster and rises
only on a named regression.

**Confidence.** These are measured times on one machine under a shared
load, not a diff: nothing of the original is compared. The resident set is
`ps` sampled every 100 ms, a floor on the true peak (§3.6).

**What is not established.**
- **Seconds to lobby.** DECISIONS 114 §4 names it, and the client has no
  lobby screen to time. The lobby's choices are the harness lobby's,
  from the install alone since item 4780 (run53's dump before it).
- **The windowed session.** Its frames wait on vsync (§3.6's 21.3 ms
  p99), so it is not the ceilings' session. A window over the lobby is
  unmeasured here because a window opened in a gate could take a capture
  lane's clicks.
- **The ground's art on the lobby** is the pair's start's: run1428's
  tileset and seed, run53's `game_random seed 12345`. That the two maps'
  tilesets agree is read off the picture, not checked.
- **What broke the ceilings in a gate on 2026-11-12** (gate-4171: p99
  75.10 ms, frame 420's `gpu` phase 129 ms). Not this repository's own
  draws: beside one `--still` loop, the client's test binary on four
  threads, or four still loops, the session's p99 read 4.75 to 5.89 ms
  with a host-wide lock on off-screen devices and without it (the pass by
  supply; the lock is unmerged). The test runs a second session when the
  first breaks and fails only if both do.
- **Whether first sight belongs before frame zero.** Decoding every piece
  the lobby could show before the first frame would trade frame 1's ~100 ms
  for a longer frame zero. Nothing has measured that trade.

## 3.12 The water and the shore (item 4164)

*2026-11-12, Opus 5.5. `client::ground`: `GroundTextures::index_land`,
`water_fade`, `holds_water`, `water_alpha` and `water_ramp`;
`client::world::World::drawn_terrain`'s water layer;
`rondata::artdata::GroundArt`'s `coastal` and `ocean`. Scored on
run1564's photograph (§3.3, rung 4). Item 4178 (below, "The water
drawn"): `client::ground`'s `WaterGrid`, `water_grid`, `water_mesh`,
`water_colour_ramp`, `floor_texture` and `floor_shade`;
`World::set_screen`; `gpu::Frame::patch_version`.*

**The land pass, read.** `TileSet::convert_land_tex_to_linear@0087ace0`
buckets every cell, not only `BASELAND`'s. For land 1 (`eTILE_COASTAL`,
our `SANDY`) and 2 (`eTILE_OCEAN`) it returns the count of every texture
of the types before, and nothing more. Neither `land_sub` nor the cell's
coordinates enter (`iVar5` is the sub only when the land is 0, and the
`0x55555555` term is behind `param_1 == eTILE_FERTILE`). So a `SANDY`
cell draws `<COASTAL>`'s first texture and an `OCEAN` cell `<OCEAN>`'s,
laid one repeat a cell by `generate_land` as every cell is. The type
names are the PDB's `TileSetLandTypes`. On `early_autumn` the two are
`sand.tga` and `ocean_floor_5.tga` under `BASEDIR`.

**The water, read.** `TerrainOut::render_water@00852cd0` draws one mesh
that `create_water_verts@0086ceb0` lays over every cell
`coord_contains_water@0086a080` passes. That is `COAST` or `HALFLAND` in the
cell's `WData` flags, land `OCEAN`, or a `CoordInfo` arm, one of which
asks whether any of the cell's 5 × 5 corners is below zero. A vertex
falls every half cell, two tiles. Its colour is `watercolor_solid`, white,
and its alpha is `get_water_fade@00869fd0` of the corner height there:

- 245 (`graphics.txt` `WaterColor Solid`) at or below −55
  (`__real_c25c0000`);
- none above `TerrainOut +0x4d80`;
- between them, `(h − top) / −55 · 245`, truncated.

`+0x4d80` is a registered variable, with range −91 to 0
(`TerrainOut::registration@00865930`). The decompile holds no value for it.
**run1564's packet holds −25.0** at `0x00c0fe70`: `terrain`, `0x00c0b0f0`,
is the object `MiscAccess::terrain` points at. So the fade does not meet
245 at −55, where it reads 133. The same packet holds the reading's other
values: `+0x5614` −40 (`OceanFadeHeight`), `+0x5618` 3 (`OceanFloorScale`)
and `+0x564c` `0xf5ffffff` (white at 245).

**The surface, read off the card (item 4168).** The technique is
"Normal Water" (`TerrainOut::one_time_init`). run1567's card trace
(run1564's take, the probe of §3.14) holds the water as the pass's one
draw with `SCREEN_REFLECTIONS`, after 3279
(`the_water_and_the_floor_at_the_card`):

- stage 0 `SELECTARG2(TEXTURE, DIFFUSE)` for colour and alpha: the
  vertex's white and its fade; the bound `newwater` frame does not enter;
- stage 1 `SELECTARG2(DIFFUSE, CURRENT)`, and its alpha
  `SELECTARG2(TEXTURE | COMPLEMENT, CURRENT)`: the current. **The fog
  fade the reading put there does not enter either**;
- options `LIGHTING SPEC_MODEL_TORRANCE SCREEN_REFLECTIONS`, with **no**
  `ANIMATE_WATER_NORMALS` and no normal map;
- blended source alpha over, on the HDR target, before the tone map;
- `PerMaterial`: ambient 0.2, diffuse (1, 1, 1.5), specular 40, emissive
  0, `gPower` (the roughness) 0.3; the light white, its direction
  (−0.707, 0, −0.707); the scene's ambient the units'.

`create_water_verts` writes positions, two texcoords and the colour, and
`render_water` adds nothing: ~~**the water's vertices carry no normal**, so
its N·L, specular and reflection ray are whatever the vertex shader reads
for a missing one (parked 4168a)~~. The mesh drawn is `modify_water`'s,
which carries the normal (0, 0, 1) at every vertex (item 4174, below).

**The floor is lit too.** The `ocean_floor_5.tga` draw is opaque,
`LIGHTING`, stage 0 `MODULATE2X(TEXTURE, DIFFUSE)` and stage 1
`MODULATE(TEXTURE, CURRENT)` on the same file by the second texcoord.
Its material is white. The ground's light is diffuse 1.36 with ambient
(0.02, 0.06, 0.36), and the lit branch reads only the diffuse. The sand
draws with normal, spec and gloss maps, blended at its vertex alpha.
**The photograph backs neither the lit water nor the lit floor (below).
It backs the ocean's base as the water's colour.**

`RUN1564_3279_WATER` gives the `SANDY` and `OCEAN` tiles agreeing under
`RUN1564_3279_GROUND`'s rule:

| the water's surface | `SANDY`, of 772 | `OCEAN`, of 437 |
|---|---|---|
| none: the land pass alone | 55 | 233 |
| **the ocean's base, the draw** | **294** | **233** |
| `water0000.tga` | 112 | 0 |

The lit path is not drawn (parked 4164a).

**What the row says.** `RUN1564_3279_GROUND` goes **709 → 1,236 of
1,920**:

- `SANDY` 0 → 294;
- `OCEAN` 0 → 233;
- the land 709 of 711, unchanged;
- on the base alone, 584 → 872.

The residue is one tint. The photograph's water is bluer and darker than
the floor's texel. On `OCEAN` tile (161, 191), at pixel (296, 1), the
photograph reads share (0.139, 0.362) and we read (0.118, 0.405), which
agrees by 0.048. The 563 `SANDY` tiles the photograph shows blue average
(62, 114, 147) against our (78, 203, 231). The 209 it shows dry average
(161, 157, 108) against our (173, 200, 166), so the water lies on beach
the photograph shows dry (parked 4164b).

**The client draws it.** The land pass goes into `ground_base`'s meshes.
The water is one `PatchMesh` over every tile of a wet cell, between the
patch and the mountains. Its alpha rides a 256-texel linear ramp, so
`fs_patch` takes it unchanged. `the_client_draws_every_tile_once` holds it
once over each wet tile. The drawn-terrain cache had used an empty debug
mesh as its "not built" mark. With every tile of the lobby map textured,
it rebuilt every frame, and the clock's peak went 242 → 765 MiB. The mark
is now all three lists empty, and the clock reads 247 MiB.

**Diff-backed:** the fade's top and the water constants (the packet). The
rest rests on a reading and one photograph: the bucket, the predicate and
the fade's shape. `water_fade` is pinned by
`the_water_fades_as_get_water_fade_fades`.

**The meshes the original drew, off the packet (item 4174).** run1564's
packet holds both meshes the card draws: the floor in `scene_ocean_floor`
(`TerrainData +0x35a0`; the decompile's `TerrainOut` offsets are the type
record's plus 0x40), and the water in `TerrainOut::modify_water@0086e700`'s
function statics (`verts` `0x00ee179c`, `norms` `0x00ee17bc`, `colors`
`0x00ee183c`, `sbl/rise_z.map`). `tools/render/water_packet.py` dumps them.
The counts are the card's: 624 floor vertices on draw 36 and 1,755 water
vertices on draw 162, and `args[1]` is the vertex count.

- **The land pass draws no `OCEAN` tile.** Draws 0–34 bind grass and dirt
  only. `ocean_floor_5.tga` is drawn once, by `render_ocean_floor` (the
  call at `0x857e6b` is the return both draw 35 and 36 carry).
- **The floor** is `build_ocean_floor@0086c7f0`'s plane: one vertex a cell
  corner, every one at **z −283**. Its texcoords are exactly `xy / 6144`
  plus one offset on the first layer and `−xy / 6144` plus another on the
  second: **one repeat every eight cells, ~~the second layer mirrored~~**
  (stage 1 clamps it to one texel, §3.18). The
  offsets drift with `modify_ocean_floor_texture`'s clock.
- **The floor's grey** is `modify_ocean_floor@00873960`'s: `OceanVars`'
  `floor*_top` (255) to `floor*_bot` (64) along the screen's ramp, times
  0.6, alpha `0x99`. The ramp is `determine_frustum_intersect@00854770`'s:
  the ground points under the screen's top-left and bottom-left pixels,
  and a point's fraction along `(1, 1)/√2` between them over their
  distance. The lateral axis does not enter.
- **The water's colour** is `modify_water`'s: the white `create_water_verts`
  lays is replaced each frame by `OceanVars`' `top*_top` (0, 159, 255) to
  `top*_bot` (0, 111, 218) on the same ramp. Its alpha peaks at 189, not
  245 (`generate_water`'s smoothing, ~~parked 4174b~~ settled by item
  4178, "The water drawn", below).
- **The water's normal is (0, 0, 1)** on all 1,755 vertices, its tangent
  (1, 0, 0). 4168a is settled: the lit branch sees N·L 0.707.

`client::ground::ScreenRamp` unprojects our own camera. At run1564's it
gives d0 48,490.9 and length 9,729.0, against a fit to the packet's water
of 48,408 and 9,683. Through `floor_grey` and `water_rgb` it reproduces
**every one of the 624 floor greys and 1,755 water colours within a byte**
(`the_floor_and_the_water_off_the_packet`; with `FLOOR_BOT` set to 70, 85
greys part and the test fails).

**The card's model, counted, and its kill** (`RUN1564_3279_CARD`). The
floor goes on `OCEAN` tiles as the card's stages leave it: the first
layer doubled under the grey, clamped, times the second. Every wet tile
takes the water at our alpha. Counted unlit, and through the lit branch
of the install's pixel shader, read: the stage colour to the 1.45, times
the HDR multiplier on the material diffuse × the light × N·L / π plus the
material ambient × the scene's ambient. That is blended in HDR and toned
at the clamp, with no specular and no screen reflection:

| model | `RUN1564_3279_GROUND` | `OCEAN` | `_LUMA` | `OCEAN`, luma |
|---|---|---|---|---|
| as drawn | **1,236** | 233 | 791 | 2 |
| unlit | 793 | 0 | **1,426** | 261 |
| lit | 814 | 0 | 1,072 | 75 |

Both card models put the lake's brightness in register and lose its hue.
On lake tile (182, 191) the photograph reads (38, 97, 146), the lit model
(1, 91, 180) and the drawn (53, 223, 220). The photograph's lake holds
red, 41 to 46 in four boxes, correlated with blue (0.5 to 0.9). No input
on the packet carries any: the water's red byte is 0, and the floor's red
survives the product of two cyan texels only as 1 to 20. **The scored row
falls under either model, so neither is drawn** (parked 4174a).

**The water drawn (item 4178).** The client now draws the water's own
mesh, the floor under it, and the water's colour. Every input is the
packet's, diffed vertex by vertex against run1564's drawn water
(`the_water_s_lattice_off_the_packet`, `RUN1564_WATER_LATTICE`).

- **The lattice.** `create_water_verts` lays each wet cell's 3 × 3
  points, 384 units apart, and `modify_water` draws each 384-unit quad as
  four triangles about its centre. The centre takes its four corners' mean
  alpha, truncated: 540 of 540 drawn centres. **All 1,755 drawn vertices
  stand at z 0**, 80 distinct corners of them over ground above 0. So the
  water is flat at 0 and not at `max(0, ground)`: the odd branch's
  `find_data_z` does not reach the drawn z. `client::ground::water_mesh`
  lays it.
- **Which cells are wet.** `coord_contains_water`'s corner arm is taken on
  every land, not only `SANDY`. With the `SANDY`-only arm, 64 drawn
  corners fall on `BASELAND` cells (flag `0x400`) that we leave dry. On
  every land none do (`holds_water`).
- **The alpha** (4174b settled). `create_water_verts`' odd branch reads
  `get_water_fade` at `4 · (row >> 1)` tiles. So an odd row's vertex takes
  the fade of the corner 384 units north of it. `generate_water` then
  smooths in place, row by row, at the solid 245: each laid point takes
  the mean of itself and its laid 3 × 3 neighbours, the smaller of that
  and its own, squared and truncated. **597 of 597 drawn corners agree
  exactly** (`WATER_READ`). The deep interior's fixed point under in-place
  smoothing is the 189 the packet peaks at. Each other reading agrees on
  fewer: odd rows at their own height 404; from a copy 142; at solid 220
  from a copy 346, in place 141. The `0x800` quarter does not enter
  run1564's view.
- **The colour.** `modify_water`'s ramp of `OceanVars`' top bytes rides a
  256-texel texture, `water_colour_ramp`, at each vertex's ramp fraction.
  `World::set_screen` gives the camera's `ScreenRamp`, and only the
  water's and the shade's texcoords are laid again when it moves. The
  gpu uploads the patches again on `Frame::patch_version`, the terrain
  standing.
- **The floor.** The land pass draws no `OCEAN` tile. They take the
  floor's two layers: `<OCEAN>`'s texture at `xy / 6144`, ~~and again
  mirrored about the packet's summed offsets (`FLOOR_MIRROR`),~~ (item
  4227, §3.18: at its offset, times the clamped corner) baked into
  one texture by `floor_stage` at the brightest grey, 153. A black layer
  over it at alpha `1 − grey / 153` takes each vertex to
  `modify_ocean_floor`'s ramp grey. That is the stage's product wherever
  `MODULATE2X` does not clamp. The floor is drawn on the `OCEAN` tiles'
  own triangles, not the plane at −283.
- **No shader changes.** The water and the shade ride `fs_patch` as an
  alpha patch does.

The rows, on the client's still, from the base:

| row | before | after | `SANDY` | `OCEAN` |
|---|---|---|---|---|
| `RUN1564_3279_GROUND_STILL` | 1,237 | **1,373** | 295 → 664 | 233 → 0 |
| `GROUND_LUMA_STILL`, run1564 | 791 | **1,001** | 83 → 80 | 2 → 215 |

The land is unchanged on both. run1559b's still holds 1,097 and 1,076.

- **`OCEAN` loses its hue**: 4174a's red, met on the still. **`SANDY`
  gains it**: the water's own blue over the sand is the photograph's
  shallows. The value diffs are the item's journal.
- **The ramp is drawn because it is the packet's**, vertex by vertex; held
  at its middle the rows read 1,352 and 1,179 (the journal).
- **The painter keeps item 4164's water** on the seabed, under the wider
  corner arm. `RUN1564_3279_GROUND` goes 1,236 → 1,233: three plain tiles
  of `BASELAND` shore cells. `RUN1564_3279_CARD` goes to (1,233, 784,
  813), its luminance unchanged (parked 4178a).

**Diff-backed** (run1564's packet): the lattice, that every drawn corner
lies on a cell we lay wet (that every cell we lay wet in view is drawn is
not checked: the view's cull is not read), the alpha, the centres and z
0; 4174's floor greys and water colours. Resting on a
reading: the floor's two layers as one texture, and the shade. Resting on
one photograph: the rows.

**What is not established.**

- ~~**The water's red** (4174a).~~ Settled by item 4223 (§3.18, "The
  lake's red is the grab's"): run1564's photograph was matched to its
  display's profile; in sRGB the lake reads r ≈ 20. The rest of this
  bullet stands as a reading. The photograph's lake reads r ≈ 40, and
  every packet input to the floor and the water gives 0 to 20. The
  specular, by the reading's terms at roughness 0.3 and the light
  (0.707, 0, 0.707), is about 0.05 in HDR, a few bytes. ~~The coral layer
  (draws 130–131, `coralblend.tga`), the surf (163–169) and the frame's
  mean luminance are not drawn.~~ The coral is drawn (item 4223, §3.18),
  the frame's mean luminance too (item 4212, §3.21); the surf is not
  (parked 4225a). Item 4178 reads the screen reflection in
  the install's `ps_global.hlsl`. It marches ten 10-unit steps along the
  reflected ray, against the depth of what was drawn before the water, and
  on a hit within 0.00075 it adds `N·V` times the scene below the water
  (`BackTex`). On the pinned camera (orthographic, near 6,589, far 36,262)
  that threshold is about 22 view units. So it can hit in the shallows,
  adding the sand's own colour, and not over the floor 283 units down.
  That is a reading, not counted.
- ~~**Where the water lies.**~~ Settled by item 4178 ("The water drawn"):
  flat at z 0 on its own lattice, the corner arm on every land; no longer
  on the seabed's triangles.
- ~~**The water's alpha** (4174b)~~: settled by item 4178, 597 of 597. The
  quarter on a tile's `0x800` flag is not read; it does not enter run1564's
  view.
- **The shore's blend** (parked 4178b). On frame 3279 the card draws
  `sand.tga` as its own layer, ~~4,928 vertices blended at their alpha
  (draw 35, flushed at `render_ocean_floor`'s entry)~~ at the land's depth
  fade (§3.16), and four
  transition-patch draws on `sand.tga` (`110000000011` to
  `110011111111`). ~~Ours draws `SANDY` cells whole in the land pass, so the
  beach meets the grass on a sawtooth.~~ Ours draws the sand layer at the
  land's depth fade (item 4192, §3.16) and the coast's patches (item 4200,
  §3.18).
- **The floor's place and light.** It is drawn on the `OCEAN` tiles' own
  triangles, not the plane at −283, so its edge against the underwater sand
  is a sawtooth too. It is unlit; the card lights it (its light diffuse
  1.36).
- **The floor's texcoord offsets** drift with
  `modify_ocean_floor_texture`'s clock; the client lays run1564's. ~~The surf
  (`<COASTAL>`'s `COASTALPHA*`, `SANDDRY`, `SANDWET`) and the coral are not
  drawn.~~ The surf is `Surf`'s, read in §3.18 (item 4225); the coral is drawn.

## 3.13 The draw list across the ages (item 4166)

*2026-11-12, Opus 5.5. Built in `crates/rondata/src/free/ages.rs`, over
the games `rondata::diff::drawn_games` lists. Checked by
`free::ages::the_draw_list_across_the_ages_resolves`. Amended by items
4169 and 4175, the same day.*

**The score.** Over the 82 late-age pairs and the 28 battery words, on the
4,608 frames their long captures dump: **resolved 1,171,784 of 1,171,799
objects over 110 lobbies** (`AGES_RESOLVED`; 1,166,600 at item 4166,
1,167,081 at 4169). The closing blocks' pieces are ours on **34,394 of
34,399** records (`AGES_CLOSING`), and their corpses' on **196 of 196**
(`AGES_CORPSES`, item 4175). K is M on **98 of 110** lobbies
(`AGES_LOBBIES_WHOLE`; 83 at item 4166; item 4175 left it there). The run takes about 100 s on four walkers.

**What is walked.** Each game is the free runner stood up from its start
sibling, its long capture's setup block and its trace's pasture
(`FreeRunner::from_captures`), stepped to the closing block. The frames are
frame 0 and every `FRAME` the long prints: every hundredth frame on a pair,
and only the setup and closing blocks on a battery word. The lists are the
handoff's `Late ages:` and `Battery word:` rows of `AI_WORDS`, held to them by
`the_census_walks_every_late_age_and_battery_game`. The same test asserts
that no game is in the held-out battery (`diff::battery::BATTERY`, DECISIONS
61 §6). The battery words are the lobbies promoted out of it.

**What an object is.** Each entry of the client's draw list on the frame
(`render::draw::draw_list` of `free::placed` and `free::placed_buildings`, as
the observer sees it), plus each projectile and each corpse in the scene. An
entry resolves when its piece names install files that decode under
`render`'s readers:

- a figure: its `<UNIT>` model and the animation of the slot it plays
  (`PieceDecoding::decodes_on`, §5.4's condition 1 on that slot);
- a building: §5.4's building condition 1 for the piece it shows
  (`artdata::building_decoding`), on the tileset its map draws;
- a field: the farm's `<FARM>` and wheat image on that tileset;
- a foundation: its `<CONSTRUCTION>` sprite (and the dock's model);
- a scaffold piece: its `<SCAFFOLD>` model, texture and animation;
- a round: its `<AMMO>`'s model and texture, or a falling aircraft's
  `<UNIT>` model (`ProjectileScene::gpiece`, `AGES_ROUNDS` by piece);
- a corpse: each standing record's piece on the slot it plays
  (`DeathScene::pieces` on `cur_anim`), which joins §5.4's played slots.

**The unresolved, cheapest first** (`AGES_UNRESOLVED`, objects summed):

| type | objects | what fails | what would settle it |
|---|---|---|---|
| ~~Sawmill (424), piece 55219~~ | ~~22~~ | ~~an `anim` `anim_graphics.xml` does not name~~ | resolved by item 4169, below |
| ~~Smelter (425), pieces 50963, 51092~~ | ~~180~~ | ~~the same~~ | resolved by item 4169 |
| ~~Observation Post line, 522–525 (pieces 50803–50805)~~ | ~~279~~ | ~~the `<BUILD>` names no file~~ | resolved by item 4169 |
| Citizen and CEO crews (38322, 38323, 39378, 39379) | 15 | slot 2's `ceo_crew3_idle3.bha` is not in the install | what the figure's draw makes of a null action |
| ~~projectiles~~ | ~~2,133~~ | ~~the scene carries no piece~~ | resolved by item 4175, below |
| ~~corpses~~ | ~~2,570~~ | ~~the scene carries no piece~~ | resolved by item 4175 |

The 522 rows are Observation Posts already upgraded: the building keeps
`orig_type` 522 and shows the Air Defense Gun's piece. No type is bent to a
missing file. Every file a `<UNIT>` or `<BUILD>` names on these frames is in
the install, except the crews' one `.bha`.

**What the loaders do with what is not there** (item 4169):

- **A name no `<ANIM>` row carries names no file.**
  `GraphicPieces::decipher_animation@008face0` answers `-1`.
  `init_build_data@008f2f20:295` reads a `<BUILD>`'s own `anim` only for
  `build_anim_time`: on `-1` it skips the load and leaves the time 0. The
  sawmill's `sawmill_3t Default` is that case (`LUMBERMILL-ARAB-AGE3` and
  `-EINDIAN-AGE3`; no `sawmill_3t_addon.bha` ships). `init_build_events
  @008ea3c0:252` stores the `-1` in an `EXISTEVENT`'s anim word and goes on;
  that is the smelter's `BUILD_BUILD` event, `smelter_0a_addon` without
  `Default`. Neither reports. So the piece loads, and `artdata::
  building_decoding` no longer counts the name as a failing file.
- **The Air Defense line loads as a `<UNIT>`.** `GraphicPieces::verify_load
  @00906550:162`–`173` sends a piece of type `0x20b`–`0x20d` among the first
  `0x81` build pieces to `init_unit_data`. The `<UNIT>` of the piece's own
  name, `GRAPH-DEFAULT-AGE0`, is its art, as `artdata::wall_packets` reads
  its slots (COMBAT §84.2). `artdata::loads_as_unit` names the pieces, and
  `building_decoding` holds them to the `<UNIT>`'s model and every slot's
  file. All decode.
- **A named file the install lacks is a null action.**
  `AnimMgr::force_load@0053ade0` logs "animation was not found" through
  `OutputDebugString` only. It stores no `AnimObj`, 200 ms and so 3 frames
  (`sim::units::anim::MISSING`). `AnimationPacket::get_animobj@00917170`
  hands the draw that null. The crews stay unresolved: what the hierarchy's
  pose call makes of null is unread.

**The round's piece and the corpse's** (item 4175). The door widened in
`sim::observe` alone; the simulation now carries both.

- **A round's piece is the package's** (`Ammo::init@0067bbf0:264` copies
  it to `AmmoData +0x8`). `GraphicEvents::execute_game_events@008e48e0`
  puts the release event's own piece there; `init_unit_events@008e2520:284`
  made it `first_ammo_piece` plus the first `ammo_names` entry
  `String::operator==` matches (without case), and `ammo_names` opens with
  the `<AMMO>` names in file order (`init_ammo_piece_ranges@008f6140`).
  `Object::fire_ammo@0064c8b0` puts a building's `first_ammo_piece +
  get_shot` (0 to 5) and a unit's `fire_proj` (`UnitType +0x2cc`):
  `first_ammo_piece`, or an `<INSTANTHIT ammo>`'s (`:447`; the four
  missiles). `Ammo::init_crash@0067b800:44` puts the falling plane's own
  piece. All 35 release types the install names are `<AMMO>` names.
- **`first_ammo_piece` is `0xeaf5`, from the dumps**
  (`sim::combat::FIRST_AMMO_PIECE`): run109's arrows print 60157
  (`ArcherArrowWOtip`, 8), run1403b's Infantry 60173 and 60174 (24, 25),
  its Chi-Ha 60185 (`Tankshell`, 36), run1405b's nuke 60249 (`Nuke`, 100).
- **A corpse's piece is each guy's own.** `DeathObj::init@008d4c60` takes
  vslot `+0x178`, `UnitData::get_gpiece@0060dd80`: `guys[k] +0x88`. Its
  `cur_anim < 0xf` swap to `RData::unit_data +0x24` is never taken, since
  `dtype >= 1`. `DeathScene::pieces` lists the records whose life stands.

**The value diff, the rounds and the corpses.** run109's 183 `AMMO`
blocks now compare `gpiece`, all 60157 both sides
(`run109_says_every_ammo_field_this_crate_models_is_the_original_s`), and
every `AMMO=5` walk compares it (`golden::round_rows`). The 110 closing
blocks' `DEATH_OBJS`: 196 records, each `gpiece` one of its corpse's
standing pieces (`AGES_CORPSES`); the harness compares `DEATH_OBJS`
`gpiece` the same way on every capture. No building's round is on a walked
frame, and no packet was read: the dumps print both pieces.

**The value diff for these: the original printed the pieces.**
`get_build_gpiece@0090bce0` takes the first piece whose `data_pieces` entry
is set. A piece that failed to load would have been walked past, and the
dump would print another. On the 110 closing blocks (`AGES_CLOSING_WATCHED`,
ours of printed): sawmill 55219 2 of 2; smelter 50963 5 of 5 and 51092 5 of
5; the Air Defense line 50803 10 of 10, 50804 11 of 11 and 50805 19 of 19;
the crews 38322 10 of 10, 38323 9 of 9, 39378 1 of 1 and 39379 3 of 3.

**The value diff: the closing block.** Every long capture prints its units'
guys and its buildings with `gpiece` on its closing block, frame
`length + 1`. On each lobby, every printed record whose object the runner
holds is compared with the runner's piece on the same frame. Of 34,399
records, 34,394 agree. The five that part are all
`GreatLakesAmericanInformation` on frame 4321, guy 0 of the Americans'
Assault Marines (TypeIndex 122, land, foot):

| record | dump `gpiece` | ours | our slot |
|---|---|---|---|
| `1/55` | 72, `ASSAULTMARINES-DEFAULT-AGE0` | 6408, `…-AGE0-FEMALE` | 23 |
| `1/67` | 72 | 6408 | 8 |
| `1/69` | 72 | 6408 | 9 |
| `1/71` | 72 | 6408 | 7 |
| `1/73` | 72 | 6408 | 9 |

The dump prints `cur_anim` 9 on each. The variant a figure takes, male or
female, is chosen at the guy's making. Ours took the female row of the
same entry, and both rows decode. No pixel is compared (parked 4166a).

**K of M on each lobby.** This is §5.4's counter read on the lobby's own
dumped frames. M is the figure pieces played (with the slots played) plus
the building types drawn (with the pieces drawn). A member counts when its
files decode and the closing block's piece is ours on every record of it.
On 98 of 110 lobbies K is M (83 at item 4166). The other 12 fall short
only through the crews' row above, or through the Assault Marines' piece. **Condition 2 is read on
pieces, not on pixels.** No lobby but `GreatLakesAztecModern` has its anchors
put through the original's projection (§3.5).

**Inexact ground.** `Built`'s guard counts height reads on corners this crate
cannot pin to the original's single (`docs/COMBAT.md` §46.3). The runner
hands the census its count (`FreeRunner::take_ground_inexact`), and each game
is held to the largest `testkit::GROUND_INEXACT` row of its own module. No
game exceeds its pin. Maya Ancient's 52 is its closing state's pin.

**Made to fail once.** A field resolved on a tileset with no wheat image
turns every field red (below, in the journal). The held-out guard is red
with a battery lobby added to the list.

**Diff-backed:** the closing block's pieces, on 110 lobbies. Item 4169's
three loader readings are backed by the same block: the original printed
every piece they resolve. Item 4175's corpse piece, on the same blocks, and
its round piece on run109 and the `AMMO=5` walks. **Reading only:** every resolution beyond "the
file decodes", and what an unnamed anim's `-1` draws. A piece whose file
decodes but is the wrong file is caught only where a dump prints the piece:
the closing block, and the Aztec pair's starts.

**What is not established.**

- **Any pixel off the Aztec pair.** Anchors are not projected on these
  lobbies.
- **The viewer's drawn set.** The list is the observer's, every object on
  the map.
- **The pieces between the start and the closing block.** The pairs' strides
  print guys without `gpiece`.
- ~~**4166a**, the Assault Marines' variant. Item 4169's reading is in its
  journal: the original's piece is guy state written at seventeen call
  sites, and ours is derived from the object number every frame.~~
  Answered by item 4461 (`docs/CHECKSUM.md` §23.13): the original names a
  military type's gender piece `-PACKED`, so the shipped `-FEMALE` entry
  is a node no lookup builds (run1437's packet holds 6408 tried and empty).
  All 34,399 records agree.
- **What the addon draws under `BUILD_BUILD`** with the smelter's `-1`
  anim, and what the crews' figure draws from a null action.
- **What a round or a corpse draws**: a round resolves on its files, not
  on a pixel; what slot `AmmoOut::draw@0067ac10` plays on a falling
  plane's unit piece is unread. The corpse's body is drawn (item 4191);
  the round is not: the door lacks its height, and run1570's F holds
  none (4191c). Not drawn: the body's fade alpha, the skeleton (4191b),
  the slope tilt, `center_z`.
- **The haze over three live tanks on run1559b's photograph** at 3279
  (`1/40`, `1/27`, `1/16`): not corpses, not decoys (item 4458). **It is
  the Sherman's `MOVE DUST`, undrawn** (item 4482, parked 4482a): run1559b's
  packet holds a node-5 emitter of system 98 at each tank's 3279 point,
  10 particles on `1/27` and `1/16`, 7 on `1/40`'s stopped one, and 1 on
  the crisp `1/15`, whose earlier emitter stopped with none left.
  `RUN1559B_3279_TANKS_HAZE` reads the luminance 1 of 4, the control.
  **The gate is read, and our walk does not reproduce it** (item 4490,
  parked 4490a). `ensure_emitter@00904e60` extends a live emitter's
  `end_time` to `frame · 67 + 67`, and `ParticleEmitter::inc_time
  @008dca70` stops it once `frame · 67` passes that, so it takes two game
  frames without an ensure to stop an emitter. `GuyOut::draw@005dc490` hands case 3
  the guy's `cur_time · 200 / 3` (plus `graphic_dt`, clamped to the
  animation) against `[75, 9000)`. All five emitters started on frame 3136. On our
  walk, `1/15` stays on slots 7 to 9 with its clock in the window from 3249 to 3279, except
  for 3262 to 3269, where it holds `cur_time` 1, so the rule would keep its emitter
  running, and the packet's stopped after 3248. Built on our state, the control would haze.
  What gates the original's ensure beyond the slot and the clock is unread.
  **Drawn from the packet** (item 4506, DECISIONS 148 §6): a still takes
  the packet's live `MOVE DUST` particles (`World::dust_given`), drawn by
  the smoke's pass from `UnitMovement.tga` (texture 19), and
  `RUN1559B_3279_TANKS_HAZE` reads **4 of 4, the control in** (from 1).
  The packet's emitters were visited once, at frame 3280: each newborn
  moves at `g · age · drag`, one call's velocity, so the view had not
  passed them between birth and visit. `render::particle::back_calc` from
  the state before that visit births the run on the packet's counts and
  points, 12 of 12 within half a unit (`the_dust_births_are_the_packets`).
  The live client's rule on its own draws is still 4490a.

**The photograph of a corpse and a round** (item 4183, run1570; the rule
before any count, so no count yet). run1570 is run1559b's paused, traced
take with the pause on 3331, 19 frames past the record `who 0 o 7
first_frame 3312 cur_anim 17 gpiece 10912`. Its packet's camera is not
the client's pinned one: `loc` is (3168, 30816), the capital's centre,
against run1559b's (2104.28, 30816). Through the packet's own camera the
dying unit's last place (4006, 28612) projects to (1438, 337), among the
oil derrick's logs at the tree line. A second corpse, `0/11` from 2703,
stands on the same frame. The rounds aimed at `0/7` and at the city all
land on screen: pieces 60164 and 60174 on 3309–3318, and the
`Tankshell` 60185 on 3309–3310 only. The dump prints no position for a
`DEATH_OBJS` record, so the packet's pool is the only oracle for the
corpse's place.

**The rule, `RUN1570_DEAD`, and its count** (item 4191;
`client::dead`). **F is 3327**, four frames before the pause, clocked
by its movers (`RUN1570_FRAME`, `RUN1570_ANCHORS`: miss 3.8 px summed
over three movers, its neighbours 22.6 and 35.0). **No round is in flight on F**: the
dump's `AMMO` ends at 3318, so this photograph scores corpses only.
**The place is diff-backed**: `DeathObj::init@008d4c60` takes the guy's
own `x`, `y`, `angle` from `Objects::add_death@00653b60`, and `z` as 0
on the sea, else `find_data_z`; `sim::combat::Lie` keeps it at the
kill's making, and both records on F equal the packet's pool on every
field: `0/7` (3972, 28574, 499, −476512256), `0/11` (3933, 32387, 554,
−1352335360). The body is drawn on `cur_anim` at `age` frames, held at
`frames − 1`, while `age < frames + body_fade_end` (135). Each record
standing on F is a window: W is our still's pixels that differ from
the still without corpses (a channel past 8), within 80 px; each
side's key is W's pixels more than 0.05 in chromaticity from that
side's 6-px ring; in register at overlap 0.5 and chromaticity 0.05 on
the keys' intersection. **Count: 0 of 2, before 0 of 2, moved 0 of 2.**
`0/7` (age 15, lying) overlaps 0.52 but parts on colour, ours (0.661,
0.197) against (0.541, 0.324): the derrick's logs hide most of the
photograph's body, and our sprite writes one depth for the building
(4191a). `0/11` (age 624) shows only its skeleton, piece 60113, fading
at 147 of 255 (`corpse_hold_end` 582, `corpse_fade_end` 627,
`0x00b21770`), which the client does not draw (4191b).
- **A building's round piece and the Merchant arm** of `fire_ammo` are
  read, not diffed; no walked frame or `AMMO=5` walk holds one.
- **The doobers' 16** before `first_ammo_piece`: the constant is the
  dumps', not the loader's sum.

## 3.14 The device's state at a figure's draw (item 4165)

**The trace.** run1566b's card trace (`tools/trace/card.h`, read by `rondata::trace::card`) copies, at each
`D3D11GLSys::render` (DLL `0x10023ac0`, `0x10023d30`), the `RenderState`, the four constant buffers, `mShaderOptions`
and both stages' texture names. The pass after 3279 is the photograph's: under the take's fast-forward the original
draws one frame in sixteen, after 3263 and 3279 (4073a).

**The match** (the rule before its count). A figure of §5.3's 33 matches the lit draw at its own point, `gWorld`'s
translation, within `CARD_MATCH`; a building its `_NONQUAD` sprite draw. **33 of 33, every figure at 0.0 units**
(`RUN1559B_3279_DEVICE_STATE`); on the 3263 pass, 22 of 33.

**Diff-backed there, on every lit figure draw:**
- stage 0 `BLENDTEXTUREALPHA(TEXTURE, TFACTOR)`, the tfactor the owner's `TEAM_UNIT` (4102);
- stage 1 `MODULATE(CURRENT, DIFFUSE)`, the diffuse 1 with no vertex colour;
- options `ALPHA_TEST LIGHTING`: no vertex colour, normal map, fake light or `NO_HDR`;
- the material, the white light and the scene's ambient `lit_pipeline` reads (4114).

On every silhouette draw: `SELECTARG2(TFACTOR)` at 128, source alpha over the rest (4103). The tanks' streamed
normals are ours within 2.4–3.5° (median).

**So** the colour with no fitted term is 4114's candidate, 17 of 33. The figure that parts, 1/27, parts past the
draw (4165a). Stage 1's alpha, `MODULATE4X(TEXTURE, TFACTOR)` with blending on, makes a texel under alpha 64
translucent over what is behind it: 319 of the figures' 23,316 own pixels, drawn by no draw of ours (4165b).

**Past the draw, read off the packets (item 4168).** The packet keeps the heap, so the executable's `graphsys`
(`0x00e335a0`) reaches the `D3D11GLSys` and its `mToneMapper` (+4976) and `mAntiAlias` (+4980)
(`tools/render/tonemap_packet.py`; `d3dgl.pdb`'s `GSToneMapper`, `D3D11ToneMapper`, `ToneMapData`, `D3D11AntiAlias`).
Each object is typed by its vtable at its own `d3dgl.map` address, both under one relocation, `0x68550000`. On
run1559b's and run1564's packets, the members and the constant buffer's shadow (`mData`) agree bit for bit
(`the_tone_mapper_on_both_packets`):

| field | live | `lit_pipeline` |
|---|---|---|
| exposure, adjustment | 1.0, 0 | `EXPOSURE` |
| white point | 3.5 | `WHITE_POINT` |
| minimum luminance | 1.4 | `MIN_LUMINANCE` |
| saturation | 1.0 | `SATURATION`, the identity |
| tint | (238, 193, 14, **0**) | `TINT_ALPHA`, the identity |
| bloom threshold, tightness, strength | 0.6, 12.5, 6.0 | `bloom_bright` |
| FXAA | on | not drawn |

**So the tone map is the candidate's, every input live**: 4114's "no caller sets them" is now a diff, except the
tint's rgb, which is set but unused at alpha 0. The colour row is 18, unmoved, since a chromaticity reader sees the
white scale only through clipping. On tank 1/27, the photograph's own bright pass, blurred by the bloom's
taps at either scale, bounds the bloom from above. Over its 60 × 40 window it averages 0.84/255, at most 10.2/255.
**So bloom does not part 1/27.** It may part 0/0, whose bound averages 38.8/255. What is left past the draw for
1/27 is the frame mean through clipping, and FXAA (4168b).

**On brightness (item 4172; `Luma`, the rule committed before its count).** On the colour reader's pixels, dark
ones kept (an object's: its key, the traced footprint; a tile's: the ground row's), each side's mean of 0.3 r +
0.59 g + 0.11 b (`LUMA`), floored at 8. A unit agrees when the larger is at most 1.2 times the smaller; an object
is scored on 40 held pixels, a tile as the ground row scores it. The figures are counted twice: as drawn, and under
4114's `lit_pipeline` at the clamp after the team blend, by the face's N·L against −`cur_dir`, on every mesh pixel
not behind. The one more agree with is drawn, if its colour row is not under 18; a tie keeps the drawn. Pins:
`RUN1559B_3279_LUMA`, `_GROUND_LUMA`, `RUN1564_3279_GROUND_LUMA`. **Counted** on the painter: the figures **20 of
33** as drawn, **23** lit, whose colour row is 17, so the drawn stays; the ground **1,075 of 1,109** (the
mountain's body, eight tiles at 0.83–0.92, in) and run1564's **791 of 1,920** (`OCEAN` 2 of 437, `SANDY` 83 of
772); run1441's camera 1 of 32. A light 1.5 times as strong takes them to 4 and 1.

## 3.15 The client's still under the photograph's readers (item 4171)

**The rule** (4171, before its count, `0c4d44851`; DECISIONS 127 §1). The rows
counted on the client's own pixels: `Gpu::still` at the photograph's
size, the frame the client draws (`build`, `drawn_terrain`) from the
world and camera each row's painter takes, without the debug overlay.
Each row keeps its rule, its constants and its selection; only *ours*
is read off the still. `_TRACED`: our side of a window is the
photograph's colour reader run on the still, its ring the still's
pixels where no key lies, outside the interface; a pixel the
photograph's side leaves out is out of both. `_COLOUR`: [`HUE`] on the
same pixels, ours the still's pixel for the painter's texel (§5.3). Both
`_GROUND`s: ours the mean of the still over every ground pixel of the
tile. **The tolerance is the rows' own** (0.5 overlap, 0.05 in
chromaticity): the still is *equal* to the painter on a row when the
count and the members agree; otherwise each crossing is named with
both sides' values. Per pixel, still against painter, a channel
within 8 of 255 agrees: a diagnostic, never a row. Expected: `_COLOUR`
red first, the figures washed.

**The count.** On the draw as it stood: `_TRACED` 32,
`_COLOUR` **2**, `_GROUND` 1,003 (94 mountain tiles down, the body
(22, 18, 6)), run1564 1,286. Two causes, each a diff: the silhouette
after the lit pass, where a figure's far side passes Greater on its own
near side; and an sRGB target, so every blend, `ADDSIGNED` and vertex
colour is taken in linear light where the original's stages and the
painter take bytes. **The client now draws the silhouette first, once a
pixel (a stencil), on plain `Unorm` targets**: `_TRACED_STILL` 31 of
33, `_COLOUR_STILL` 14 of 33, `_GROUND_STILL` 1,097 of 1,109 tile for
tile, run1564 1,237 of 1,920 (one tile at the bar). The partings, named
in the pins: 0/1 behind the pine on our flat green (~~4173's~~: 30 → 64 with the trees textured, the painter's 66; §3.7), three by
the card's mip level per pixel against the painter's per triangle
(4171b), and two footprints the still's colour reader cannot separate:
0/1, its ring holding a silhouette the painter keys nothing at (4171a; ~~gone with the trees textured~~, `_TRACED_STILL` 32, §3.7),
and 1/40, a tank the photograph's side reads by hand. Not established:
the original's cull mode 2 on both states, which this draw does not
take (4171c).

**Past the map's edge** (item 4247): `RUN1559B_3279_PAST_THE_EDGE`
scores the photograph's 32-pixel blocks wholly off the heightfield, a
block's mean on the still against theirs under both readers: **0 of
162**, ours black, theirs dark olive. Not established: what draws
there. `TerrainOut::generate_skirts@008603c0` builds `land_skirt_ib`,
four quads 1,536 units past the map at `sea_depth` (−380 on run1559b's
packet), vertex-coloured `deep_*` ((7, 81, 40) there); but no draw on
run1566b's or run1567's card trace returns to a skirt's caller, and the
land's draws carry no stream (4247a).

*Item 4281, off run1559b's packet (frame 3294).* **The packet holds
both skirts whole, and nothing draws them.** The land skirt's stream
(terrain `+0x4728`) keeps 16 vertices at a 32-byte stride. Each is at
z −380 and coloured `0xff285107`, laid as `generate_skirts` writes it:
the four quads from −1,536 to 47,616. Its index buffer (`+0x4770`)
holds the 24 indices `land_skirt_faces` holds. The water skirt
(`+0x4730`) lays `DARK_GREY` (`0xff404040`) at z 0, from −3,072 to
+192 on each edge. No function in the export reads either stream or
either index buffer. `show_water_skirt` is registered as a debug
variable, and no function reads it. **The land lists stop at the map**:
3,600 of 3,600 cells, none past it (`land_buckets.py`). **The floor does
reach past the low edges.** `build_ocean_floor@0086c7f0` walks the cells
from −1, and a cell with a negative coordinate takes the floor
unconditionally. The packet's `scene_ocean_floor` draws 51 of its 216
vertices at x −768, grey `0x99999999`. But it is one cell wide at −283,
and on this camera the land's edge hides all of it. Laid in the client,
the row stays at 0 of 162. Raised to z +5, the strip shows as a band
about 60 pixels wide. The photograph's surface reaches the screen's
corner, past x −3,072 at that depth. It carries the ground's own mottle
at about 36 % of the land's colour, with long diagonal seams on the
tile grid's bearing. ~~Not established: what draws it (4281a).~~
Answered by item 4307, below.

*Item 4307: the map's edge border draws it.* **Draw 131 of run1566b's
pass after 3279 is `TerrainBorder::render@008af600`**, called from
`Scene::render@008b3270` on terrain `+0x4d98` (`TerrainOut::terrain_border`,
`+0x4d58` in the type record). Its stage 0 is `bordertex_good.tga`, the
tileset's `border_texture`. `TerrainBorder::create_borders@008af520`
calls `build_edge@008adda0` once for each cell of each of the map's four
edges: (x, 0) outward (0, −1), (x, W − 1) outward (0, +1), (0, y) outward
(−1, 0) and (W − 1, y) outward (+1, 0). **So it is the map's edge, and
not a blend between terrain types** (the 2026-11-06 census row,
`docs/audit/2026-11-06-territory-borders-1.md`, read it from its callees
alone). The draw, off the card:

| field | draw 131 |
|---|---|
| callers | `Scene::render` ← `Game::loop_render` ← `Game::loop` |
| arguments | 2,016 vertices (`0x7e0`), triangle list |
| blend | `ONE`, `ZERO`, so opaque |
| stage 0 colour, alpha | `SELECTARG1(TEXTURE)`, `SELECTARG1(TEXTURE)` |
| stage 1 | off |
| options | `USE_UV0 TL_FAKE_LIGHT POSITION_XYZ`, with no `LIGHTING` and no vertex colour |
| world | identity |

*The mesh, off run1559b's packet (frame 3294).* `small_border` (terrain
`+0x4ed8`) holds one pass: 2,656 vertices, `tex0` 2,656 and 3,984 faces,
FVF `0x10001`, with no colours. `large_border` (`+0x4d9c`, stage 0
`border_texture_outer`) is empty on this camera. 236 buckets are built.
Every vertex lies at x 0, −1,440 or −7,200. The y values run in steps of
192 from 21,504 to 36,096, the left edge's visible run, and segments repeat
across the visible buckets. Each 192-unit segment is two quads:

| quad | x | z | u | v |
|---|---|---|---|---|
| inner | 0 → −1,440 | the land's height at the edge vertex (626 of 664 above 0, to 588.8) → 0 | 0 → 0.5 | 0.5 + (y − cell)/1,536, so 0.5 → 1.0 over the cell |
| outer | −1,440 → −7,200 | 0 | 0.5 + (y − cell)/1,536 | 0 → 6 |

So the inner quad lays one quarter of the texture per cell, and the outer
quad tiles its right half six times outward. That right half restarts
at each cell's start, every 768 units, and those restarts are the
photograph's seams on the tile bearing. The 0 at the outer two columns
is `build_edge`'s `max(0, *terrain +0x4a4)`, read from its first screen
and not followed further.

*The colour.* `bordertex_good.tga` is 256 × 256 × 32 and nearly uniform:
its mean is (70, 66, 60), the same in each quadrant within 2.
Through `render::silhouette::fake_light` that mean is (49, 45, 37). With
the tileset's (18, 18, 0) added first, as §3.28 found the sprites tinted
at load, it is **(72, 67, 37)**. The photograph's first block is (65, 61,
34), and its off-terrain mean is (64, 59, 33). That is a reading of one
mean through a nonlinear curve, not a row. ~~Not established: whether
`TileSetData::load_all` tints `border_texture` at load; the corners;
`large_border`'s camera; and whether the strip covers all 162 blocks
(4307a).~~ Answered by item 4311, below, but for `large_border`'s camera.

*Item 4311: the edge border, built* (`client::edge`; `client::world`'s
`edge`, `EDGE_PIECE`, `EDGE_OUTER_PIECE`; `client::gpu`'s `fs_edge`;
`rondata::artdata::border_textures`; `tools/render/edge_packet.py`).
**The tint is at load:** `TileSet::init@0087b370` reads `<BORDERTEX>`'s
`file=` and `outerfile=` into `border_texture` and `border_texture_outer`
(`PF_32`, three levels) and calls `ImageIO::set_tint@00511a00` on each with
`tint_color`. **The buckets are whole on the packet.** `create_borders`
fills 236 buckets on run1559b's 60-cell map, 4W − 4: the top row's cells
are buckets 0 to 59, the bottom row's 60 to 119, then the left column's
and the right column's cells between the corners. A column's corner cell
goes into its row's end bucket (0, 59, 60 and 119): first a corner patch,
one quad into the small bucket and three into the large, then the cell's
strip. `build_edge`'s strip is the decompile's own arithmetic: from the
cell's edge corner, four 192-unit segments along the edge; each segment's
inner quad runs from `max(0, h)` at its two edge corners of the `+0x4a4`
table to 0 at 1,440 out, and its outer quad lies flat from 1,440 to
7,200; the faces wind `(0 2 3) (0 3 1)` where the edge faces +x or −y,
else `(0 1 2) (2 1 3)`. The corner patches' positions and texcoords reach
`Vert3Array::add` and `TexArray::add` as x87 arguments the decompiler
drops, so `client::edge::CORNERS` is the packet's record of them: the
small quad spans 1,440 square off the map's corner, the large L reaches
**14,400** out (twice the strips' 7,200), and the patterns are not mirror
images of one another (the top-left's far vertex keeps the corner's
height; the four take different texcoords). `the_buckets_are_the_packet_s`
diffs every bucket's vertices and first face list against the dump:
**7,728 of 7,728 vertices and 3,872 of 3,872 faces**, the heights one
corner along parting bucket 0's first vertex (z 369.375 against 354.375).
The second face list (`+0x38`, eight triangles a cell spanning two
segments) is the one `add_render_bucket@008afdb0` appends when
`zoom_level < 5` or the system grade is above 2. Run1559b's draw list
holds the first, and the client draws the first.

*The draw.* Each list is one patch mesh, drawn opaque before the first
mountain layer, with its depth written. The colour is the tinted texel
through `TL_FAKE_LIGHT` (`land_fake`), and stage 0 repeats.
**`RUN1559B_3279_PAST_THE_EDGE` 0 → 162 of 162** on hue, luma and both.
The first block, at pixel (160, 0), is theirs (65, 61, 34) against ours
(3, 3, 4) → (65, 61, 35). The made-to-fail side, the border off, is 0 of
162. Not established: when the camera reaches `large_border` (it is empty
on run1559b's draw list), and the second face list's camera (4311a).

## 3.16 The shore's sand (item 4192)

*2026-11-12, Opus 5.5. `client::ground`: `land_alpha`, `land_alpha_of`,
`LAND_FADE_TOP`, `COAST_DEPTH` and `LAND_HEIGHT`;
`client::world::World::drawn_terrain`'s faded land;
`tools/render/sand_packet.py`. Scored on run1564's photograph (§3.12, split
from it at the section ceiling).*

**The sand layer, off the packet.** The land pass keeps one `RenderHelper`
per linear land texture at terrain `+0x4b0`, 38 of them, which
`CoordInfo::add_geometry@0084bef0` fills four corners a tile. On run1564's
packet only index 36 is filled: `sand.tga`, 4,928 vertices and 7,392
indices, 77 cells of 16 quads. That is the card's draw 35, and
`scene_coral` (draw 131) holds the same 4,928 positions. Each vertex's
colour is `master_land`'s at its corner and its z the corner's height.

**The fade, read and diffed.** `master_land`'s alpha is
`TerrainOut::light_land_vert@00866e50`'s depth fade, on **58,081 of 58,081
corners**:

- 255 at or above −52 (`__real_c2500000`), and 0 from −271;
- between them `(1 − m / span) · 255`, truncated, with `m` the depth past
  −52 and `span = |coast_depth + land_height + 2 + 52|`, 219;
- `coast_depth` is terrain `+0x5630` (−303) and `land_height` the global
  `0x00cbe54c` (30.0), both off the packet. `build_ocean_floor`'s plane is
  `coast_depth + land_height − 10`, the floor's −283 (§3.12).

A scan over the span puts 219 alone at 58,081. At `land_height` 0 the
formula agrees on 47,874 corners and on 1,077 of the sand's 4,928
vertices (`ZERO_SAND`, the made-to-fail side). Value diffs, packet against
`land_alpha`: the sand's first vertex, (148, 192) at −190.71, 93 and 93; a
corner at −59.01, 246 and 246 (247 at `land_height` 0); at −74.98, 228 and
228 (231); at −273, 0 and 0. Pinned by `the_land_fade_off_the_packet`,
`RUN1564_LAND_FADE`; seen red with the top at −51.

**What it blends over.** The packet's render states (`CompareFunc` from
the PDB, 3 is `CMP_LESSEQUAL`; the words are the item's journal):
`base_terrain_rs` tests and writes depth and blends source alpha over;
`ocean_floor_rs` tests depth, writes none, and is opaque. So the land writes depth wherever it is drawn,
and the floor plane at −283 shows only on the 42 of its 104 cells in view
that no land covers, the `OCEAN`-only cells, where the client draws it.
Under the land there is the clear colour, `BLACK`: `Game::init` calls
`graphsys` slot 0x140, `set_clear_color` (vftable offset 320 in the PDB's
`LF_ONEMETHOD`). **The deep sand fades to black under the water.**

**The client draws it.** In `drawn_terrain`, a land-pass triangle with any
corner below −52 leaves the opaque pass for its texture's faded
`PatchMesh`, alpha `land_alpha` on the 256-texel ramp, drawn before the
floor's shade and every transition patch. No shader changes.
`the_client_draws_every_tile_once` counts each faded triangle once,
against its texture's base tiles.

The rows, on the client's still, from the base (`SANDY` of 772):

| row | before | after |
|---|---|---|
| `RUN1564_3279_GROUND_STILL` | 1,373 (`SANDY` 664) | **1,024** (315) |
| `GROUND_LUMA_STILL`, run1564 | 1,001 (`SANDY` 80) | **1,318** (397) |
| `GROUND_STILL_SRGB`, run1564 | 834 | 927 |

run1559b's three are unchanged, as are the painter's `RUN1564_3279_GROUND`
1,233 and `_LUMA` 791 (it draws no fade). **The hue row falls because
the luma rises**: the deep sand had agreed on hue only lying opaque under
the water. By class on the still (photograph, then ours): the deep
`SANDY`, alpha 0, 251 tiles, (49, 111, 155) Y 101 against Y 145 →
(1, 104, 175) Y 87; the mid `SANDY`, 394 tiles, (89, 124, 135) Y 117
against Y 163 → (81, 131, 151) Y 122. What is lost is 4174a's red, as on
`OCEAN`. The fall was taken on the commander's word (2026-11-12).

**Diff-backed** (run1564's packet): the fade on every corner, its
constants, the sand layer's vertices and alphas. **Read off the packet,
not compared per pixel**: the render states and the clear colour. **Resting
on one photograph**: the rows.

**What is not established.**

- **The floor's brightness** (4178c). Drawn without the floor, `OCEAN`
  reads Y 92 against the deep sand's 87, and the photograph's 102 and 101,
  so the original's floor shows about as dark as black under the water;
  the card lights it (`ps_global.hlsl`'s HDR multiplier, the 1.45 power),
  and ours is unlit. Luma `OCEAN` would go 215 → 276; not drawn.
  Item 4200 (§3.18): the floor's own texture does not show in the
  photograph.
- ~~**The water's tone** (4174a). Over every water class the photograph is
  close to `0.6 · ours + 45`. The lit water and the screen reflection:
  both are ruled out over the deep water (§3.18), and the red is open.~~
  Settled by item 4223 (§3.18): the desaturation is the grab's display
  match, not the frame's.
- ~~**The beach's edge against the grass**~~: drawn by item 4200, §3.18.

## 3.17 The paved base under a city: the footprint weathering (item 4190)

**What it is.** On the photographs the capital stands on a pale square of paving stones, crisp at its edge, inside
a red line and a dark asphalt ring. Item 4182 booked the square as `RoadsOut`'s draw 90. It is not. Draw 90 binds
`Modern_Weathering.tga` and `age0_22.tga`, which are `Data/tilesets.xml`'s `<COMMON><WEATHERING>` (`WEATHERELEM
name="Modern" age="2"`, and every `ALPHAELEM`'s file), and neither is in `Data/roads.xml`. Its state is enables
`0x1c204`, blend 5/6, lit; stage 0 `MODULATE(TEXTURE, DIFFUSE)` with A `SELECTARG1(TEXTURE)`; stage 1 disabled.
Draw 91 binds `modern_road_pieces.tga` under `RoadsOut`'s own state `0x20004`: that is the asphalt ring (4190a).
The card (run1566b) pins both draws: `client::weathering::tests::draw_90_is_the_weathering_s`.

**Why 4182 read it as `RoadsOut`'s.** A card-trace draw flushes one call late. `Scene::render@008b3270` calls
`TerrainOut::render_weathering(0, 3)` just before `TerrainOut::render_roads`, so draw 90's first return address
lies inside `RoadsOut::render@008943d0`, and draw 91's in `Game::loop_render`. **A draw's `frames` name where it
flushed, not who submitted it**: read its textures and state first.

**The chain** (each function read in the decompile; the arithmetic on the listing):
- `ObjectsOut::draw_weathering@00654a60` walks the render tree's objects. It skips one the console player has not
  seen, and all of them when `objects+0x224` mode is 5.
- `WallOut::draw_weathering@0063dde0`, per building:
  - nothing on a water building (`ObjectTypeData::domain`, `+0x218`, 1);
  - the age is the owner's `LeaderDataEncrypt::ages` (`^ 0x62766`), asked when slot `+0x20` answers, which for a
    `Build` it always does;
  - the type's own `x_size`, `y_size` (`+0x234`, `+0x238`) for a city (`is(VILLAGE 0x19e)`) or a type that
    `connects_to_roads@006398c0`;
  - else `size + 1`, only for a building in a city (`BuildData::city`, `+0x72`, `>= 0`) whose type is not a
    gatherer (`is_gather_type`, the type's slot `0x90`) unless a University; out of a city, nothing;
  - a `FARM` also gets `add_weather_underlay` 4 × 4, the underlay pass `render_weathering(4, 4)`, not draw 90.
- `WallData::tile_corner@00643440`: the corner is the building's tile less `size >> 1` on each axis, by the type's
  own size whichever arm passed.
- `Terrain::add_weathering@00850120`:
  - the gate: `5 < age` and (`2 < sx` or `2 < sy`). Every age it passes takes bucket 2, Modern, and the texture
    `weather_textures_fertile_0[2]`, Modern's `file2`;
  - it lays `(sx − 1) × (sy − 1)` tiles from the corner. Each is `TerrainOut::get_indexed_mesh@00863c50`'s quad on
    the corner heights, faces (n, n+1, n+2) and (n+2, n+1, n+3): the diagonal the ground's own triangles cut;
  - **set A**, which `render_weathering@00852f70` hands the vertex buffer first (UV0, `Terrain +0x46e8`): `d · q`
    from the corner, q = 0.25 (`__real_3e800000`), so the stones repeat every four tiles. The far corner's v is
    `dy · q + 1 / (sy − 1)`, not `+ q`: the listing adds `[ebp + 0x1c]` (`0x850853`), the spent age argument's
    slot, where `1 / (sy − 1)` was stored for set B (`0x850321`). The two agree only at sy = 5;
  - **set B** (UV1, `+0x46ec`) spans the patch, turned by `rotate_tex_coords@00863a50` in quarter turns off the
    texture fractal. It feeds stage 1, which draw 90 disables, so neither it nor its float rounding reaches a
    pixel.

`Modern_Weathering.tga`'s A is 255 throughout, so the patch is an opaque square of the stone texel.

**The draw** (`client::weathering`, `World::weather_footprints`, `World::drawn_terrain`). The frame's footprints,
moved by none, are laid as one patch mesh (`WEATHER_PIECE`). Each tile sits on the ground's own corners with set A's
texcoords and a 1 × 1 white alpha. It goes after the land's patches and the water and before the first mountain
layer, in the card's order: the weathering, the roads, the shadows, the mountains. The patch pass takes the texel
unlit, as the ground's (§3.14). It is laid again when the frame or a switch moves.

**The rule** (before its count, `991246f05`). The row is every tile the frame's weathering lays (unmoved, drawn or
not) with at least `HUE.min_pixels` ground pixels on the photograph: `ground_why`'s ground or an object's window,
as the shadows' row takes them. It compares the photograph's mean and the still's on `HUE` and `LUMA_READER`, on
two photographs: run1559b's (3279), and run1570's at run1570's `loc`, drawn at 3316. That is run1559b's own offset
from its packet's 3294 to the 3279 its movers show; it is assumed, since 4183b clocks it. It is pinned as drawn
first (bare grass), then drawn, then made to fail by moving every footprint its own width.

**The count.** `RUN1559B_3279_PLAZA`: hue **0 → 18**, luma **6 → 14** of 18; moved, back to 0 and 6.
`RUN1570_PLAZA`: hue **0 → 19**, luma **9 → 15** of 19; moved, back to 0 and 9. Drawn at 3331 instead, run1570
reads the same counts on the same tiles. One tile's values: (18, 159) on run1559b, 861 pixels, theirs (178, 186,
162) Y 180.9; before (158, 145, 64) Y 140.0; drawn (171, 169, 158) Y 168.7. The partings, by name:
- the plaza's middle, (15, 158), (15, 159), (16, 159), (16, 160): theirs Y 92 to 100 against ours 165 to 174. The
  same tiles read Y 110 to 161 on run1570, so they change with the frame: the smoke and fire over the burning
  buildings, which the client does not draw (no row);
- (18, 157) on run1570, Y 246.0 against 164.0: the white beam standing on the plaza's corner;
- (18, 162) on run1570, Y 105.4 against 164.1, dark on that photograph alone. By eye it is the crowd at the corner
  or the city's name plate; not settled.

No other pin moved: the ground's rows score an object's window out.

**Coverage.** Diff-backed (the two rows, and the card): the texture and its state; the capital's corner, size and
tiles, which the moved count would break; set A's step of 0.25, which sets the stones' size within each tile's
mean; the patch opaque and unlit. **On a reading alone**, for the next batched second reading:
- the age gate, `5 < age`: every building on these frames is at age 6, so the gate was never seen to close;
- the side gate, and the water arm;
- the far corner's `1 / (sy − 1)`: a tile's mean cannot see it;
- the `size + 1` arm. `BuildingScene` carries no `city`, so it lays nothing here (**4190b**): a barracks,
  factory, airbase or silo in a city would get a `(sx + 1) × (sy + 1)` footprint's weathering in the original.
  None stands in view of either photograph;
- the walker's skips: a building the console player has not seen, and the mode-5 frame;
- player 1's footprints, all off-screen.

**Not established.** ~~The asphalt ring and the red line (4190a, `RoadsOut`, which needs the roads through
`sim::observe`); whether the red line is the border's;~~ the ring is drawn and the red line named apart from the
border in §3.19 (item 4199); the underlay pass `render_weathering(4, 4)` under a farm;
the vertex lighting draw 90 enables, which the client does not take.

## 3.18 The coast's patches, and what lies under the lake (item 4200)

*2026-11-13, Opus 5.5. `client::patch::patches` on every land;
`client::ground::GroundTextures::patch_index`, its `coast_base` and
`coral`; `ground_patch` on `SANDY` and `OCEAN` tiles;
`World::drawn_terrain`'s coral layer (`CORAL_PIECE`);
`rondata::artdata::coral_texture`. Scored on run1564's photograph.*

**The beach's edge, read.** `TerrainOut::create_transition_renderables@00862c60`
takes the queue `mark_trans_flags` builds, with no filter on the land.
Our chain had kept only land 0. So a `SANDY` cell one step above a
`BASELAND` neighbour at `COAST_BASE` was queued and then skipped, as was
an `OCEAN` cell beside any other land. The texture a patch draws is the
function's own choice:

- past sub 0, the cell's own land at `land_sub − 1`;
- a `SANDY` cell at sub 0 draws `BASELAND`'s `COAST_BASE` texture itself,
  with no step down;
- an `OCEAN` cell at sub 0 draws the coastal land's last texture,
  `sand.tga` on `early_autumn`.

The geometry, the pick and the texcoords are land 0's chain (§3.8, §3.9).

**Diffed on run1564's packet** (`tools/render/patches.py`,
`RUN1564_3294_COAST_PATCH`): **319 of 319** `SANDY` patches and **120 of
120** `OCEAN` patches match in alpha and in all 25 texcoords, on the packet's
masks and on masks marked fresh from its cells. Every other cell of the two
lands is unpatched on both sides, and the fractal is the packet's on every
patched cell. Seen red: before this item the chain laid none of the 439,
and at `COAST_BASE` 2 none of the 319 agree.

**The coral over the ocean's patches.** `TerrainOut::render@008558b0`'s
patch loop draws, after every patch in `oceanindex`'s texture, the
tileset's `coral_tex` on the same stream, the same geometry and the same
mask. That texture is `<CORALTEX>`'s file, `coralblend.tga`, and
`TileSet::init@0087b370` loads it. The card shows the pairs on run1567's
pass after 3279: `sand.tga`, then `coralblend.tga`, under one mask each.
Both pairs blend source alpha over at the mask alone: stage 0's alpha
selects the texture and stage 1's the mask, so the land's depth fade
does not enter. The client lays each `OCEAN` patch twice, the sand and
then the coral, in the card's order.

The rows, on the client's still:

| row | before | after |
|---|---|---|
| `RUN1564_3279_GROUND_STILL` | 1,024 (`SANDY` 315, `OCEAN` 0) | **1,028** (319, 0) |
| its luma, `GROUND_LUMA_STILL` | 1,318 (`SANDY` 397, `OCEAN` 215) | **1,377** (499, 172) |
| `GROUND_STILL_SRGB`, run1564 | 927 | 970 |

run1559b's three rows are unchanged. **The painter keeps land 0's
patches** (`painter_choice`): it draws neither the coral nor the fade, so
its rows stand as they were.

**Counted and not drawn: the sand patch with no coral.** `OCEAN` then
reads **132** of 437 on hue (the row 1,160) and 165 on luma. The coral's
cyan takes back the red that the sand's gave.

**What lies under the lake, read and measured** (none of it drawn):

- **The specular and the screen reflection are nothing over the deep
  water.** On the card's view (orthographic, the water's normal (0, 0.866,
  −0.5) in view space) N·H is 0.64 at the screen's centre. Beckmann's
  term at roughness 0.3 is then about 1e-7, so even at `gSpecular` 40 the
  specular is nothing. The reflected ray climbs 10 view units a step and
  stands 10 units nearer the camera than the water per step, and the
  threshold is 22 view units. So only a bottom within about 6 world units
  of the surface returns a hit.
- ~~**The floor's texture is not what shows.** High-passed, the photograph's
  mottle inside our `OCEAN` polygon correlates with our floor at its
  packet texcoords by at most 0.08, at any shift within 60 pixels.~~ It
  shows: item 4227 (below), its second layer clamped.
- **The coral layer lies under the deep water.** `scene_coral` (draw
  131) holds the sand layer's 4,928 vertices: the same positions,
  texcoords and colours (rgb 252). Its stage-0 alpha is the complement of
  the vertex's, so coral fades in exactly where the sand fades out.
  `coralblend.tga` is cyan, mean (41, 198, 212).
- **The tone's shape.** The water is lit far below the land: material
  ambient 0.2 and light diffuse 1, against the land's 1 and 1.36.
  4192b's `0.6 · ours + 45` is the shape of a desaturation
  `lerp(L, c, 0.6)`. With the water lit over the coral in HDR and toned, at
  the clamp, the deep water reads (10, 133, 191). Desaturated at 0.6 that
  is (47, 121, 156), against the photograph's (47, 113, 158). But the tone
  mapper's saturation is 1.0 on the packet (§3.14), so this names no
  mechanism.

**Diff-backed:** the coast's patches, every one, on run1564's packet.
**Read off the card and the packet, not compared per pixel:** the coral
pairs, their alpha, and the coral layer's vertices. **Resting on one
photograph:** the rows.

**The lake's layers, read at the card (item 4213).** Every setter of
run1567's draws 121–131 and 163–169 on the pass after 3279
(`the_lake_s_layers_at_the_card`), and run1564's 1,755 water vertices
(`the_water_s_lattice_off_the_packet`):

- 121–130: `sand.tga` and `coralblend.tga` in pairs, one mask each,
  `MODULATE(TEXTURE, DIFFUSE)`; the alpha is the mask alone. All are lit
  at the land's light (material white, light 1.36); only the sand carries
  the material map.
- 131: the coral over the sand layer, `MODULATE(TEXTURE, DIFFUSE)`, alpha
  `1 − vertex α`, stage 1 off, at the land's light.
- 162, the water: every normal is (0, 0, 1) and every red byte 0. Its
  deepest alpha is **189**, so 26 % of what lies beneath shows. The
  floor's texture is cyan, mean (71, 203, 237).
- 163–169, the surf: `TL_FAKE_LIGHT`, `gTLAlpha` 1.0. The two lake-wide
  layers, 166 and 167, are pure white at mean alpha 17 under a mask of
  mean 102: about 2.7 % a layer.
- The pixel shader's stage ops are D3D's own (`shader_texture_data.h`),
  and the tone map runs per channel at saturation 1 with the tint's
  alpha 0 (`ps_tonemap.hlsl`).

**So no input read carries the lake's red.** The photograph's `OCEAN`
reads (47, 113, 158) and ours (10.6, 146.7, 211.3). At 26 %, a layer
beneath would need red near 180 to give 47, and no layer under the water
has it: sand would, but the coral patch covers it at the mask alone.

**Drawn in a scratch tree and not landed: the coral layer** (131, on the
sand layer's faded triangles at `255 − α`). The light, tile-stepped
`OCEAN` polygon (4200d) goes, because the deep sand now shows coral
where the clear colour's black showed. On run1564 luma moves
**1,396 → 1,611** (`SANDY` 397 → 581, `OCEAN` 299 → 327). Hue falls
**1,021 → 900** (`SANDY` 311 → 190): beneath water at 189, the cyan
pulls HSV hue from 205° to 199.5°, and the photograph's deep sand
reads 206°. Parked 4213b.

**The lake's red is the grab's (item 4223).** run1564's photograph is
the only one on disk whose PNG carries an embedded profile:
`screencapture` tagged it `Mi monitor`, a near-P3 gamut (red primary x
0.678) at gamma 1.96. Every other photograph (run1559, run1559b,
run1566b, run1570) carries the PNG's `sRGB` chunk. On a display whose
profile is not sRGB, the window server has already matched the frame to
that display before `screencapture` reads it. A saturated cyan then
gains red and loses green and blue: that is 4192b's `0.6 · ours + 45`.
`tools/render/photo_srgb.py` matches the grab back to sRGB with
ColorSync (`sips -m`). The profile's own matrices give the same
numbers within one count: the lake's centre (47, 116, 148) → (20, 130,
160), against our still's (10, 145, 213). The rows read the matched
TGA; `every_photograph_a_row_reads_is_tagged_srgb` holds every
photograph's source to the `sRGB` chunk. It reads the raw grab's `iCCP`
as its failing case. **The interface is the match's own witness**
(`the_interface_s_pure_red_survives_the_match`). The panel's banner is
pure red, (255, 0, 0), on 3,770 pixels of run1559b's grab. run1564's raw
grab holds none: its reddest is (235, 49, 21), because a match into a
wider gamut cannot reach the corner. The matched grab holds 3,771.

On the still (`RUN1564_3279_GROUND_STILL`, `OCEAN` 437 tiles, mean of
tile means, the row's reader):

| | theirs, as grabbed | theirs, sRGB | ours |
|---|---|---|---|
| `OCEAN` | (47.4, 113.3, 158.1) | (27, 127, 170)¹ | (10.6, 146.7, 211.3) |
| tile (161, 191), pixel (296, 1) | (43, 113, 156), r share 0.139 | (12, 127, 168), 0.039 | (12, 156, 217), 0.030 |

¹ the mean matched by the profile's matrices.

The row goes **1,021 → 1,384** of 1,920: `OCEAN` **0 → 258** of 437,
`SANDY` 311 → 415, `ROCK` 31 → 32, plain 679 unchanged. Luma goes
1,396 → 1,437. With the match in place, **the coral layer (draw 131,
4213b) lands**: the row goes 1,384 → 1,412 (`SANDY` 415 → 443) and luma
1,437 → 1,710 (`SANDY` 400 → 649, `OCEAN` 333 → 357). run1559b's rows
stay at 1,104 and 1,036. The painter's own rows on run1564 fall
(`RUN1564_3279_GROUND` 1,233 → 1,018, `OCEAN` 233 → 87): its water had
agreed with the grab, not with the frame.

**The surf, off the packet (item 4225).** The surf is its own class,
`Surf`. At load `Surf::init@008a0cf0` lays waves and breakers along
splines of the shore (`wave_structs`, `breaker_structs`). It draws
each wave's start time from `internal_random`, and `add_wave@0089d5a0`
draws its shape the same way. `Surf::draw@0089d6f0` keeps the waves
whose cell the terrain's visibility byte marks. `SurfWave::draw` and
`SurfWaveSection::draw` then lerp each section's shape between two
keyframes of its timing (`<SURF>` in `Data/effects_graphics.xml`:
`SURFTIMING*`, the `.mot` models, `wavetime` 250, `stalltime` 75). The
vertices are placed at z 0 by the wave's 2 × 2 axes and appended to
the image's statics `Surf::final_*`, one list for each of `<SURF>`'s
13 textures. Each vertex is white, at the timing's alpha.
`tools/render/surf_packet.py` reads them off run1564's packet:

- 950 waves and 255 breakers, of which 102 and 27 are on screen;
- seven non-empty lists, 0, 2, 4, 7, 8, 9 and 11: the breaker foam,
  two big washes, the two big foams, the big wave and the big crash;
- 2,256 vertices and 1,926 triangles, every vertex white at z 0;
- the vertex alpha's mean between 92 and 199 a list, its peak 255.

The lists are the card's draws 163–169, in order and by file. The
card blends each source alpha over (`SRCALPHA`, `INVSRCALPHA`, alpha
test `GREATER` 0). Its colour is the texel times the vertex, and its
alpha the texel's times the vertex's times the mask's. 4213's "two
lake-wide layers" (166, 167) are the big foam's two textures on the
same waves: they lie on the shore, like the rest.

**Composited on the client's still and counted**
(`the_surf_off_the_packet`, `RUN1564_3279_SURF`): `SANDY` goes **443 →
484**, with 41 tiles crossing up and none down. On tile (164, 199)
theirs reads (41, 129, 167), and the still's goes (14, 142, 201) →
(29, 148, 203). **`OCEAN` stays 258**, and no `OCEAN` verdict changes,
even with the masks dropped. So the surf does not part the lake.

~~**The lake's dark patch is a fish herd.**~~ Draws 155–161 bind
`fishherd.tga` and `fishherd_churn.tga` before the water. Three of
them (157, 159, 160) stand at (35112, 35832), and the card's own view
puts that at pixel (1088, 186): 4223b's blot near (1,050, 190).
**Item 4308: the blot is the `Oil` good's billboard** (draws
139–140); the herd is the dark fish, drawn before the water. ~~Ours
draws the fish white after it~~ (drawn before it by item 4344, §3.30); the billboard is §3.24's (item 4312).

**The floor's second layer clamps (item 4227).** Through the card's
draws, one parted tile at the lake's centre, (170, 187): theirs (36.9,
141.5, 181.7), the still's (4.6, 151.2, 213.2). Over an `OCEAN` tile the
card draws only the floor (36), the fish herds (155–161, one blot) and
the water (162); nothing full-screen follows but the interface. Composited
by the card's model (`the_floor_s_second_layer_clamps`: the floor lit at
its plane, the water lit at 4178's alpha, blended in HDR, toned), the
lake's green lands, (5.8, 127, 200) against (24, 127, 170), and its red
does not. Inverted through the water, the photograph asks for a floor
stage near (81, 224, 222), and that stage follows the first layer
(per-channel correlation 0.54, 0.36) and not the second (−0.02, 0.11).

- **The card says why.** Draw 36's `address_u` and `address_v`
  (`RenderState +0xdc`, `+0xe4`; `TexAddress` from the PDB) are
  `TEXADD_WRAP` on stage 0 and `TEXADD_CLAMP` on stage 1. The second
  layer's texcoords lie past 1 on both axes: from 2.180 over the packet's
  624 floor vertices, from 2.432 over the view's `OCEAN` pixels. So it
  reads one texel, the texture's `(1, 1)` corner, (182, 246, 255) in
  `ImageIO::decode_tga`'s top-down rows. Item 4178 had baked it mirrored.
- **The stages saturate once**, at the end (`shader_texture_data.h`);
  `floor_stage` follows.
- **The client's floor lay at no offset.** The first layer's own is
  (1.178, 1.176) on the packet (`FLOOR_OFFSETS`, now diffed in
  `the_floor_and_the_water_off_the_packet`); 4178 drew only the two
  layers' sum.

`OCEAN` of 437 on the still's row:

| | `OCEAN` |
|---|---|
| the still at the base | 258 |
| the card's model composited, second layer mirrored | 217 |
| the same, clamped (`RUN1564_3279_LAKE_HDR`) | 398 |
| **drawn: clamped** | 339 |
| **drawn: clamped, at the first layer's offset** | **412** |

The row goes **1,412 → 1,565** (`SANDY` 443 → 442); tile (170, 187)
reads (28.5, 154.0, 215.1) and agrees. The floor's parallax to −283
moves nothing (338). Luma 1,710 → 1,705 (`OCEAN` 357 → 351).
**Diff-backed:** the address modes (the card), the offsets and the
texcoords' span (the packet). **On one photograph:** the rows.

**What is not established.**

- ~~**The lake's red** (4174a, 4192b; parked 4213a): no input read carries
  it. The floor (36), the patches and coral (121–131), the water (162),
  the surf (163–169) and the tone map are each read, and none has it.~~
  Settled by item 4223 (above): the grab's display match. The frame
  between the card's last draw and the photograph (FXAA, the swap) was
  not read; with the match, nothing is left for it to explain on hue.
- **`OCEAN`'s 179 tiles still parted on hue** (item 4223): after the
  match, ours stays more saturated than theirs (the centre's green 145
  against 130). ~~The surf's own geometry and vertex alpha are not
  streamed on the pass, and are not drawn (parked 4223a). The lake's
  dark patch near pixel (1,050, 190) is not read (4223b).~~ Read by
  item 4225 (above): the surf lies on the beach, and the dark patch is
  the fish herd. The parted tiles are the lake's interior, where theirs
  is redder than where it agrees ((32, 131, 173) against (19, 124,
  168)), and ours reads (8, 141, 205). ~~The cause is not read (parked
  4225b).~~ Read by item 4227 (above): the floor's second layer clamps;
  25 tiles part now. The surf is not drawn by the client (parked 4225a), nor are
  the fish herds. With its masks dropped, the composite reads `SANDY`
  630: the photograph's beach is whiter than the packet's surf gives on
  our bytes, where the card blends in HDR before the tone map (4225c).
- ~~The tileset's tint, (18, 18, 0) on `early_autumn`, which
  `ImageIO::set_tint` lays on every tileset texture at load; the client
  takes the files untinted.~~ Drawn, with the land's light (§3.21).
- ~~The coral layer itself (draw 131)~~: drawn by item 4223 (above),
  4213b's layer at the flat light. The floor's light is not drawn.
- The patch's vertex colour (stage 0 `MODULATE(TEXTURE, DIFFUSE)`): ours
  draws the texel alone.
- ~~The floor's light and the HDR blend (item 4227): unlit in LDR, the
  floor's mottle shows far fainter than the photograph's.~~ Drawn, §3.24.
- The lake's small figures stand apart on the still (parked 4227b).
- `GROUND_STILL_SRGB`'s sRGB target reads 1,709 on run1564 (§3.24),
  above the drawn 1,706; run1559b keeps the drawn target (parked 4227a).

## 3.19 The asphalt ring around a city: the roads (item 4199)

**What it is.** Draw 91, `modern_road_pieces.tga`: one `Data/roads.xml` piece on each road tile, the capital's ring
`BuildType::place_roads@0063c580`'s city arm lays round its footprint. The roads reach the client through the door:
`Sim::observe_roads` (`sim::observe::RoadsScene`) copies each element of the road mesh, its eight connections, its two
reference counts, and each tile's compass of roads and of footprints, the two caches `RoadsOut::fill_cache@00893b30`
fills. The passes that choose a piece are the client's (`client::roads`); the simulation keeps only what it reads.

**The oracle.** `tools/render/road_records.py` reads run1559b's and run1570's packets: every `CoordInfo`'s sixteen
`roads_in_wcoord` records (`RoadElementCandidate`: `element_num`, the four-byte `flags`, `rotation`, `prev_age`, the
counts, `was_really_seen`), the 57 `RoadElement`s (`RoadsOut +0x40`, the `RoadsData` at `+0x3c`), and the buffers
`build_render_data@00894890` left in `current_roads` (helper `pagenum · 3 + age bucket`), grouped into pieces by their
faces. On run1559b the drawn buffer is 450 vertices, 28 pieces, one per tile of the capital's ring; the card's draw
91 renders 450 (`client::roads::tests::draw_91_s_state`).

**The pieces** (`rondata::artdata::road_art`). Both `<ROADPAGE>`s' `<PAGEELEMENT>`s in file order, 36 and 21, are
`modern_elements`; a size and an offset are half tiles, the texcoords sixteenths, and `C31` (index 44) is the piece
`find_map` takes when nothing matches. A piece's flag word is its connections, yellow lines, white lines and
intersections, high byte to low, each a compass byte from NW at bit 7. `RoadsPieces::rotate_flags@00895b20` makes
eight: each byte turned one, two, three quarter turns (two bits a turn), then the mirror across north–south (W↔E,
SW↔SE, NW↔NE; a line byte's pairs swapped and reordered) and its turns. All 57 pieces, every field and all eight
words, are the packet's.

**The candidate** (`client::roads::candidates`): the connections from the door; the white lines from
`mark_white_lines@00892c10`'s arms, each a half segment of an edge line where no road stands beside the tile, and an
inside corner's two halves where a footprint stands on its diagonal, the far half written on each neighbour holding a
record; the intersections from `mark_intersections@00892390`, an end whose neighbour is not joined straight through.
Yellow lines are not marked (`mark_yellow_lines` not read). Evaluated once on the mesh as it stands.

**The match** (`find_map@00897840`): every piece's every orientation, piece then orientation, that equals the word,
or, where an intersection is marked, equals it with the marked ends' yellow pairs cleared or with no intersections;
with a diagonal connection, the connections alone. The texture fractal's height at `(x mod width, y mod height)` in
cells picks one, `h · n / 100` held below `n`.

**The quad**, read off the packet's 28 pieces: the piece is `width × height` half tiles, sides swapped on an odd
orientation; its box starts `CENTEROFFSET[rot]` half tiles above and left of the tile's corner, the two halves
swapped likewise, on the half-tile grid (ties to even: element 1 at orientation 3 needs it). Each corner's texcoord
fraction `(s, t)` of the box's `(x, y)`: `(x, y)`, `(y, 1−x)`, `(1−x, 1−y)`, `(1−y, x)`, then `(1−x, y)`,
`(1−y, 1−x)`, `(x, 1−y)`, `(y, x)`. 28 of 28 boxes and texcoords are the packet's from its own element and
orientation; with the offset's swap dropped, 16.

**The draw.** Enables `0x20004`, `SRCALPHA`/`INVSRCALPHA`, stage 0 `MODULATE(TEXTURE, DIFFUSE)`, A the texel's,
stage 1 disabled, `TL_FAKE_LIGHT` with no lighting and no vertex colour: the install's `ps_global.hlsl` leaves the
diffuse at 1, so the stage is the texel and the fake light is near identity at the asphalt's values (146 → 147.7). The
client lays the pieces as one patch mesh after the weathering and before the first mountain layer, cut at the tile
lines inside each box as the packet's vertices are, on the ground's own triangles; colour and alpha are the atlas's.
The owner's age bucket (`ages` 0–2, 3–5, 6–7) picks the page's texture; only bucket 2 on page 0 is drawn.

**The rule** (before its count): every tile of a city's ring, the border of `[c − 1, c − 1 + size]` with `c` the
tile less `size >> 1`, whether or not a road stands on it, on the photograph's ground or object-window pixels, as
§3.17's row takes them; hue and luma of the tile means, before (no roads), drawn, and moved twelve tiles east.

**The count.** `RUN1559B_3279_RING`: hue **1 → 21**, luma 20 → 19, of 24; moved, back to 1 and 20.
`RUN1570_RING`: hue **0 → 22**, luma 14 → 14; moved, back. Tile (19, 160) on run1559b, 915 pixels: theirs (150, 126,
102) Y 130.4; drawn (157, 145, 117) Y 145.7. Across the asphalt's middle the photograph is 0.89 of ours on every
channel, (133, 123, 100) against (148, 138, 112), so luma does not move (~~4199b~~: the tone map's white at the frame's mean, §3.21). Parting on hue: (18, 156) and (19,
157), under the fire's glow; (19, 163), the T; on run1570 (18, 163), the name plate. Moved with the roads drawn:
`RUN1559B_3279_GROUND_STILL` 1,097 → 1,104, `GROUND_STILL_SRGB` 1,003 → 1,010, `GROUND_LUMA_STILL` 1,076 → 1,075,
`RUN1570_PLAZA`'s before and moved luma 9 → 10.

**The records.** Our walk on 3279 against the packet's 3294, 599 records with a reference: 599 ours, connections 599,
white lines 576, intersections 320; of the 485 pieces we lay, 286 are the packet's element and orientation. The
white partings are junctions (~~22 of 23~~: the rings round a joined corner, item 4673, §6.4: white 598, pieces 304 of
490; the one left is the T at (19, 163)); the intersections are set and never cleared as a ring is laid tile by tile beside a
half-built one, so a once-only evaluation misses 279 (4199a; item 4677, §6.5: the mesh's own marks, 561 of 599), and an extra intersection widens the candidates so the
fractal picks another straight.

**The red line is not the border's.** On both photographs it is the inner two or three pixel rows of every ring
tile, (194, 85, 68) to (184, 88, 69), along the footprint's edge; the national border runs on cell edges far outside
the ring. Which pass draws it is not named (4199d).

**Coverage.** Diff-backed: the pieces and their orientations (57 of 57); the quads (28 of 28); draw 91's state; the
connections (599 of 599); the white lines, 576 of 599. **On a reading alone**: the white lines' corner arms
(written by symmetry from the two read); the match's strip arm and its diagonal arm; the age buckets.

**Not established.** The texture passes as the original runs them, incrementally inside `Roads::add_roads`
(`mark_splits@00891d40`, `mark_yellow_lines@00892550`, `fixup_lines@00891210`, `delete_straglers@008910b0`,
`leech_codes@00890da0`'s lent bits; 4199a); ~~the asphalt's 0.89 (4199b)~~ (§3.21); the early and middle pages, whose texture is an
alpha over a tile page, the caravan page, and an unowned cell's `prev_age`, which the door does not carry (4199c);
the console player's seen test, which every record here passes.

## 3.20 A burning building's fire and smoke, where the original anchors them (item 4201)

*2026-11-13, Opus 5.5. `render::fire` (the ladder, the slots, the
anchor); `client::fire` (each building's slots from its `zbuffer` model,
the stand-ins); `PlacedBuilding::health`, `hits`, `construct_hits`, filled
from the door's `BuildingScene` as it stood. Scored on run1559b's and
run1570's photographs.*

**The card.** On run1566b's pass after 3279, the effect textures are bound
by draws 216 to 229, after the figures and before the HUD:
`UnitParticles2.tga`, then `BuildingFX.tga` on 220, 221, 222 and 224 among
`DirtDebris.tga`, `UnitParticles.tga`, `UnitMovement.tga` and
`BattleshipBlast.tga`. Each is lit off, alpha-tested, vertex colour on,
stage 1 unbound (`TEX1_NOT_BOUND`), drawn from one shared vertex buffer
(each draw's first vertex is the last's plus its count). It returns into
`Particle::batch_draw@008da3f0`, under `ParticleEmitter::flush_particles
@008dc210` and `GraphicPieces::draw_particles@009034b0`. The probe dumps no
stream of that buffer, so the card names the systems and their state but
not where a particle stands. run1570 has no card trace.

**The emitters, off the packets.** `draw_particles` walks
`MiscAccess::graphic_pieces`' three lists, `particle_emitters` (+0xadc),
`perm_` (+0xaf8) and `stopped_` (+0xb14). Each `ParticleEmitter`'s
`desc` (+0x20) holds `pos`, `gpiece`, `who`, `o`, `node_num` and
`system_type`. On both packets the city `0/2000` (piece 57144) holds eight
live emitters, two at each of four points: system 36 (`BUILDING FIRE`,
`quick_particle_lookups[0x86]`) and 37 (`BUILDING SMOKE`, `[0x85]`), on
nodes 8, 9, 10 and 11. The two packets agree to the bit. The "four
buildings" the pass saw burning are one city's four slots.

**The mechanism, read.**

- **The ladder** (`Wall::inc_time@0063fb60`, which is `Build`'s `inc_time`).
  On a finished building, each frame, the health level
  (`ObjectData::health_level@006534b0`) picks the slots. Level 2 (under
  75 % of `BuildData::hits(0)`, which is `construct_hits`) burns slot 11,
  level 3 (under 50 %) adds 10, level 4 (under 25 %) adds 9, and level 5
  (under 10 %) adds 8. Each slot takes `BUILDING FIRE` and `BUILDING SMOKE`
  through `GraphicPieces::emit_build_particles@00909590`, and
  `GraphicPieces::ensure_emitter@00904e60` keeps one emitter for each
  (who, o, system, node, piece).
- **The slots** (`BH3Method::load_hier@00915010`). A node named
  `ammo node i` or `node i` is slot i, `pivot node i` is slot i + 4 and
  `smoke node i` is slot i + 8 (strings 220–223). So the burning slots are
  the `zbuffer` model's four smoke nodes; 275 of the install's `.BH3` files
  name one.
- **The point.** `GraphicEvents::verify_load@008e4780` records slots 7 to
  11 of a building's piece through `GraphicPieces::init_position@00901820`,
  at the rest pose, moved `32 · build_half_tcoord` on x and y.
  `GraphicPieces::get_position@0090b750` turns the record by 270° about z,
  negates y and scales by `build_scale` (3.0, `0x00c062d0`). The emitter is
  the building's point plus that: `(x − 3·s.y, y − 3·s.x, z + 3·s.z)`.

**Diffed on the packets**, both sides off the original's own state:

- The piece's `AttachPos` records 36 to 40 are `village_6tz.bh3`'s
  `pivot node 3` and its four smoke nodes at rest, plus (32, 32, 0), to the
  hundredth.
- Each emitter's `pos` is the city's (3168, 30816, 536) plus the turned
  record.
- The city's `construct_hits` is 1,200, its damage 1,107 on 3294 and 1,133
  on 3331. Its level is 5.

Ours equals both values on both frames (`client::fire::tests`).

**The row** (the rule committed before its count): each burning slot of
the packet is an anchor. It agrees when the client draws a slot of the
same building and number within a tile, 192 world units, of it. The row
also counts ours past theirs. `RUN1559B_3279_FIRE` on frame 3279 and
`RUN1570_FIRE` on 3327 (the photographs' frames, §3.13), read off
`World::drawn_emitters`, which are what the stand-ins are laid at:

| row | before | drawn | unturned (the made-to-fail) |
|---|---|---|---|
| `RUN1559B_3279_FIRE` | 0 of 4 | **4 of 4**, 0 past | 2 of 4 |
| `RUN1570_FIRE` | 0 of 4 | **4 of 4**, 0 past | 2 of 4 |

Every drawn slot is 0.0 units from the packet's and on its pixel. Slot 8,
for instance, is (3207.27, 30518.4, 726.74) at (1180, 464) on run1559b's
camera and at (1013, 380) on run1570's. Unturned, slots 9 and 11 still lie
inside the tile, because they stand near the quarter turn's diagonal
(52 and 183 units off).

**The stand-ins, not the particles** (replaced by §3.25's particles). The client drew, through the sprite
pass, `BuildingFX.tga`'s fire cell at each slot and its smoke cell tinted
(40, 40, 30) above it, sized by eye on run1559b's photograph. By eye, three
of the photograph's four flames stand on them; slot 11's lies behind the
front house. No particle is compared.

**Diff-backed:** the four anchors on both packets, the attach records and
the hit points. **Read, not diffed:** the ladder's other levels, a slot no
node names (`init_position` records zero, so the emitter stands on the
building's point), `BuildData::hits`' queued-upgrade arm (4197c) and a
piece with an `anim=` (the rest pose is assumed).

**What is not established.**

- ~~The particles: emission, motion, wind, lifetime, size and the two blends.
  The stand-ins are alpha-tested at half, so the smoke reads as hard dark
  blocks (4201a).~~ → §3.25: the particles replace the stand-ins.
- An emitter outliving its level: `ensure_emitter` refreshes `end_time`
  each frame, so a repaired building's fire outlasts the repair by the
  system's own duration, and ours goes out at once.
- `Building Spark` (`[0x87]`, slot 8 while `+0x60` is negative), the ships'
  and walls' own ladders (`GuyOut::graph_inc_frame@005dd200` on types
  0x3d, 0x3e and 400), and every other system the card binds.

## 3.21 The land's light, the tileset's tint and the frame's white (item 4212)

*2026-11-13, Opus 5.5. `rondata::artdata::tileset_tint`; `render::tga::Image::tint`;
`render::silhouette::{LAND_DIFFUSE, LAND_N_DOT_L}`; `client::tint`, `client::expose`;
`shaders/land.wgsl`, `luminance.wgsl`, `expose.wgsl`; `fs_ground`, `fs_patch_lit`, `fs_mountain`.
Scored on run1559b's, run1564's and run1570's photographs.*

**What the eye saw.** On all three stills our field was orange-brown where the photograph's is
yellow-green, while `RUN1559B_3279_GROUND_STILL` read 1,104 of 1,109: the hue reader's 0.05 in
chromaticity is wider than the gap. **The grass's mean** (the ground row's `plain` tiles, tile
means averaged; HSV hue in degrees):

| photograph | theirs | ours at the base | ours drawn |
|---|---|---|---|
| run1559b, 986 tiles | (166.3, 164.1, 71.0) 58.6° | (162.8, 144.2, 67.0) 48.3° | (174.1, 170.9, 71.7) 58.2° |
| run1564, 679 | (162.3, 158.5, 77.4) 57.3° | (171.9, 148.8, 73.8) 45.9° | (176.0, 170.4, 78.0) 56.6° |
| run1570, 1,073 | (164.0, 161.5, 69.6) 58.4° | (162.4, 144.0, 67.2) 48.4° | (168.2, 165.3, 69.4) 58.2° |

At the base the gap is green, (1.02, 1.14, 1.06) of ours on run1559b, while the asphalt's is 0.89 on
all three channels (§3.19). No one transform of the photograph gives both, so **the kill did not
fire: no photograph is converted.**

**The tint, read.** `TileSet::init@0087b370` reads `<LIGHTING tint_red tint_green tint_blue>` into
`tint_color`; `ImageIO::set_tint@00511a00` hands it to the land's `TextureEffect`s, the coast's
textures (`load_land_data@008767d0`), the coral, the mountains' two, the cliffs, the rivers and the
border (`TileSet::init`), and the weathering (`load_weathering_data@00875a60`).
`ImageIO::tint@00511aa0` adds it per byte, saturating (`paddusb`), to each decoded row. The row is
`decode_tga@00546e10`'s: file bytes B, G, R packed with R in the low byte (`546ee0`–`546efc` in the
listing), so `tint_red` lands on red. `early_autumn` is (18, 18, 0). `roads.xml`'s pages, which the
client's roads draw, are not `<ROADTEX>`; their loader sets no tint. **Alone, unlit, the tint moves
the grass's hue 48.3° → 50.2°** and the row 17 → 16 of 986: the hypothesis the item named is not
the mechanism.

**The land is lit.** On run1567's card trace (pass 3279) all 125 land draws (`grass`, `dirt`,
`sand`, the patches over them; and the mountains' 143–144 and the coral) carry `ENABLE_LIGHTING`,
the vertex diffuse, stage 0 `MODULATE(TEXTURE, DIFFUSE)`, the material white, the light's diffuse
1.36 along (−0.707, 0, −0.707) and the scene's ambient (0.6, 0.716, 0.745)
(`client::tint::card::the_land_is_lit_on_the_card`). The install's `ps_global.hlsl` lit branch is
`c^1.45 · 5 · (diffuse · light · N·L / π + ambient · gAmbientLight)`, and `ps_tonemap.hlsl` maps it.
The scene's ambient is blue-green; it is what makes the field green. The vertex colour
`light_vert@00866f90` writes is `min(1, 1.36 · N·L + (0.02, 0.06, 0.36))`, near white on flat
ground, and is not drawn.

**The frame's white.** `ps_tonemap.hlsl` scales every pixel by `1 / tonemap(max(avgLuminance,
gMinLuminance) · gWhitePoint)`, `avgLuminance` the luminance target's mip 10: the HDR frame's mean
of `dot(rgb, (0.3, 0.59, 0.11))`. Every draw the client makes is the curve's output at the floor,
1.4. Lit, the frame's mean is above it, and the whole frame darkens by one factor on every channel.
That is **4199b's 0.89**. The client takes it from its own frame: off screen, each pixel back through
the curve, the mean reduced on the GPU (`luminance.wgsl`), the frame shown at
`tonemap(1.4 · 3.5) / tonemap(max(mean, 1.4) · 3.5)` (`expose.wgsl`), then the overlay. Measured on
the stills: mean 1.887, 2.155, 2.085; scale 0.898, 0.861, 0.870. Nothing is fitted.

**The client draws it.** `fs_ground`, `fs_patch_lit` (a land texture's layer and the coral, by
piece) and `fs_mountain` take their stage colour through `land_lit` at a flat N·L of 1/√2, and every
tileset texture but the roads' is tinted at load. The water, the floor's shade, the roads and the
weathering stay unlit. The painter keeps the files' texels untinted and unlit (§3.6), so its rows
stand.

**The row** (`client::tint::GRASS_HUE`, the rule committed before the count): the ground row's
`plain` tiles on the three photographs; a tile agrees when the still's mean's hue is the
photograph's within 4°. At the base, **17 of 986, 1 of 679, 17 of 1,073**. Lit at the frame's white
and untinted, 961, 605, 1,044; **tinted, 959, 674, 1,042**. Tile (0, 140) on run1559b: theirs
(165.9, 162.4, 68.6) 57.9°; base (160.5, 138.9, 64.8) 46.4°.

**Every row, read again** (base → drawn). Up: `_TRACED_STILL` 32 → 33; `RUN1564_3279_GROUND_STILL`'s
plain 677 → 679; run1564's luma 1,377 → 1,396 (`OCEAN` 172 → 299); trees' colour 37 → 38; the plaza's
and the ring's drawn rows hold, run1570's ring luma 14 → 15. Down: `RUN1564_3279_GROUND_STILL` 1,028
→ 1,021 (`SANDY` 319 → 311, `ROCK` 32 → 31); run1559b's luma 1,075 → 1,029 (plain 979 → 952, under
a mountain 80 → 61), run1564's `SANDY` luma 499 → 397, `ROCK` 27 → 21; **the trees' luma 54 → 39 of
56**, the trees taking the frame's 0.898; the shadows' row hue 93 → 80, luma 89 → 79. The asphalt,
tile (19, 160): theirs (150, 126, 102) Y 130.4; drawn (157, 145, 117) Y 145.7 → (145, 137, 107)
Y 135.8. The made-to-fail sides move with the grass: `GROUND_STILL_SRGB` 1,010 → 992 and 970 →
1,043; the plaza's before 6 → 14 and 10 → 15 on luma; the ring's before 20 → 8 and 14 → 9.

**Coverage.** Diff-backed: the land draws' light state on the card; the tint's bytes off the
install (`the_tileset_tint_is_read`). On a reading: the tint's byte order (decompile and listing),
which textures take it, the shaders' formulas (the install's own HLSL). On the photographs alone:
the rows.

**What is not established.**
- ~~**N·L.** The terrain's normals and the `_mtrl` normal, spec and gloss maps are not drawn; flat
  N·L is 0.707. A lower mean N·L would darken the land, lower the frame's mean and lift the scale:
  the grass's 4 % surplus on run1559b and the trees' fall both point that way.~~ Answered by §3.22:
  the normals and the vertex colour are the packet's, the on-screen mean N·L is 0.709 and 0.683, and
  they do not lift the trees; the `_mtrl` maps' term is under 1 %.
- ~~The vertex colour (`light_vert`),~~ (§3.22) ~~the bloom (`OUT.Bright`),~~ (§3.25, item 4241) ~~and the mip chain's own
  mean against ours~~ (§3.22: the luminance target is 512² with its mips generated, so mip 10 is
  the 1×1 mean); pixels at 255 untone to the curve's top, 4.9.
- The shadowed grass under the trees reads orange on the photograph (parked 4212b).
- The weathering's lighting (draw 90 enables it, §3.17); the water's and the floor's.

## 3.22 The land's normals and vertex colour (item 4217)

*2026-11-13, Opus 5.5. `render::terrain::{land_normals, land_n_dot_l, light_vert,
MIN_POLY_SIZE}`; `render::silhouette::LAND_AMBIENT`; `rondata::artdata::tileset_light`;
`client::world::World::set_land_light`, `LIGHT_FLAT`; `shaders/land.wgsl`'s `land_lit(c, nl)`;
`tools/render/land_light_packet.py`. Measured on run1559b's, run1564's and run1570's photographs.*

**The question.** §3.21 lit the land at the flat N·L, and the frame's white then darkened the
trees (luma 54 → 39 of 56), run1559b's ground luma (1,075 → 1,029) and the trees' shadows. The
booked hypothesis: the land lit by its own normal has a lower mean N·L, so the frame's mean falls
and the white rises.

**The card cannot answer it; the packet can.** The land's vertex buffers are static, so run1567's
card trace holds none of their bytes. It does show that the land's draws light through
`ps_global.hlsl` with `NORMAL_MAP SPEC_MAP GLOSS_MAP ENABLE_LIGHTING ENABLE_VERTEX_COLOR_DIFFUSE`,
under an orthonormal view and an identity world, so a normal (0, 0, 1) lights at exactly 0.7071.
The buffers' sources are on the packet: `TerrainOut` (`0x00C0B0F0`) `+0x3f4` holds the normals,
`+0x410` the vertex colours and `+0x4a4` the render heights, one per corner of the 241 × 241
grid (`land_light_packet.py`).

**The normals.** `calculate_norms@008710b0` adds two vectors per tile, rows outer: the first
triangle's `(−(z[x+1,y] − z[x,y]), −(z[x,y+1] − z[x,y]), MinPolySize)` to `(x, y)`, `(x+1, y)` and
`(x, y+1)`, then the second's `(−(z[x+1,y+1] − z[x,y+1]), (z[x+1,y] − z[x,y+1]) + (z[x+1,y+1] −
z[x,y+1]), MinPolySize)` to `(x, y+1)`, `(x+1, y)` and `(x+1, y+1)`. That second y is the listing's
own sum (`87152e`–`87155b`), not a geometric normal's, and the decompile hides it. `MinPolySize`
is 192.0 (`0x00b21764`). Each corner is then scaled by `1 / sqrt(x² + y² + z²)`. Our heights are
the packet's (all 58,081 within 1e-5, 56,660 bit for bit), and on them our normals are the packet's
bit for bit on **54,095 of 58,081 corners**, and within 1e-5 on 56,079.

The 2,002 that part lie in six clusters. The largest is 1,210 corners at (191–238, 78–135); the
second is 312 around run1559b's capital (6–25, 146–171), 240 of them at that photograph's ground
row. Only 38 sit by a placed range. **1,692 of the 2,002 are exactly one adjacent tile's
contribution**: the local form, `calculate_norms(x, y)`, zeroes a tile's four corners and re-adds
that tile alone. When and where it runs is not read (parked 4217b).

**The vertex colour.** `light_vert@00866f90` makes each land corner's colour, `min(1, diffuse ·
alpha · N·L + ambient)` truncated to a byte, from `GraphicPieces::init_lighting@00904a30`'s
`land_material`. That is the tileset's `<LIGHTING>` read positionally by `TileSet::init`
(`<COLOR>`s alpha, red, green, blue) and reordered to r, g, b, a. `early_autumn` gives ambient
(0.01, 0.03, 0.18) and diffuse 1.36. Red goes in the low byte (`+0x140`/`+0x130`), and d3dgl's
input layout reads `DIFFUSE` as `R8G8B8A8_UNORM` (`0x100dce34`), so red is red. Flat ground is
(247, 252, 255). On the packet's own normals, our colour is the packet's on **48,898 corners, every
land corner**; every other corner is the ocean floor's grey at or below −82.07
(`the_land_s_normals_and_colours_are_the_packet_s`). Stage 0 modulates the texel by it before the
lit branch's power. The card's `gLight` carries the ambient at twice the colour (0.02, 0.06, 0.36),
which the shader does not read.

**What is small.** The `_mtrl` maps: the grass's normal map has a mean z of 0.997 and mean x of
−0.003. Its specular is the map's blue, 0.043, at a gloss of 0.069 · 512 ≈ 35. The camera's V is
(0.612, 0.612, 0.5) and H·(0, 0, 1) is 0.639, so the term is about 10⁻⁷. Neither is drawn.

**The frame's mean is the whole frame's.** `D3D11ToneMapper::create_luminance_buffer` makes the
luminance target 512 × 512, `R16_FLOAT`, with a full mip chain and `GENERATE_MIPS`
(`10043e9f`–`10043ef1`), so `SampleLevel(…, 10)` clamps to the 1 × 1 mip: §3.21's mean as
modelled.

**The result.** On the ground row's corners the mean N·L is **0.7087** on run1559b and **0.6834**
on run1564 (the packet's own normals give 0.7025 and 0.6828). `light_vert`'s colour there averages
(0.989, 0.990, 0.998) and (0.999, 1.000, 1.000). The frame's mean moves about 1 %. Drawn
(`World::set_land_light(true)`; `tint::tests::LAND_LIGHT_ROWS`, off → on):

| photograph | grass hue | ground row | luma |
|---|---|---|---|
| run1559b | 959 → 960 of 986 | 1,104 → 1,104 of 1,109 | 1,029 → **1,079** |
| run1564 | 674 → **665** of 679 | 1,021 → **1,001** of 1,920 (`SANDY` 311 → 290) | 1,396 → 1,410 |
| run1570 | 1,042 → 1,041 of 1,073 | 1,171 → 1,171 of 1,174 | 1,118 → 1,152 |

On run1559b, the trees' luma 39 → 40 of 56, `_COLOUR_STILL` 14 → 13, the shadows' hue 80 → 75
and luma 79 → 82, and `RUN1559B_3279_RING`'s luma 19 → 20. The switch stayed off until item 4292
(below): `GRASS_HUE` fell and the trees did not come back. The grass reads (171.5, 168.6, 78.9) against theirs (162.3,
158.5, 77.4) on run1564 lit.

**The trees' fall is their own.** At the floor's white the painter's trees are already 5 % under
the photograph (theirs over ours 1.052, weighted over 56 trees; the luma row 54 of 56). The
asphalt, drawn by the same `TL_FAKE_LIGHT` branch (the card's draws 133–154), is 0.895 at that
white (§3.21, tile (19, 160)). No white serves both, and the land lies between neither: the stage
colours agree and the trees blend and take the tileset's tint (item 4221, §3.23). The frame's white is 0.898 against the
asphalt's 0.895.

**Coverage.** Diff-backed: the heights, the normals (54,095 bit for bit) and the vertex colours
(48,898 of 48,898) against the packet; the tileset's light (`the_tileset_light_is_read`); the land
draws' options on the card. On a reading: the second triangle's y, the colour's byte order on the
card (the input layout and `vs_global.hlsl`'s pass-through), the luminance target's description.
On the photographs alone: the rows.

**What is not established.**
- The 2,002 normals the local `calculate_norms` leaves (parked 4217b); none is at run1564's row.
- The colour of a land draw's corner under the ocean floor's grey (the coral, the faded land):
  drawn white and flat.
- ~~The mountains' own normals and vertex colour (draws 143, 144): flat and white.~~ Answered below, "The
  mountain's own light (item 4269)". Item 4246's record of the card stands: on both traces' 3279 pass the range is
  three draws (`client::tint::card::the_mountain_s_draws_on_the_card`), run1566b's 121–123 and run1567's 143–145; the
  ring (`t_mountain_blend` + `m*_ring_shad_0`) and the main (`t_mountain_plain` + `m*_mountain_shad_0`) lit as the
  land is (`ENABLE_LIGHTING`, `ENABLE_VERTEX_COLOR_DIFFUSE`, `NORMAL_MAP SPEC_MAP GLOSS_MAP`), the ring also
  `TRANSFORM_SCREEN_SPACE` (unread); a third, `t_mountainpeak` on both stages under `TL_FAKE_LIGHT`, ~~§3.10 never
  named (parked 4269b)~~ the snowcap underlay (§3.10, "The peak draw (item 4274)"). No card stream holds the range's mesh: it is a static buffer.
- ~~The `_mtrl` maps (4269a), the body's hue (4269c), the tint's share (4271a).~~ Items 4278, 4271 and 4272 below.
- ~~The body's remaining 7 % (ours Y 146.4 against 137.3, item 4272) and its yellow-green cast by eye.~~ Item 4284.
- ~~The plain ground lit too (4284a).~~ On by default since item 4292, below.
- ~~run1564's beach below the waterline (4292a).~~ §3.27, "The beach below the waterline (item 4294)".
- `vs_global.hlsl`'s per-pixel normal against the interpolated N·L the client takes, and the
  vertex colour taken from that N·L rather than interpolated.
- ~~The trees' and the roads' `TL_FAKE_LIGHT` stage colours (4217a).~~ §3.23: they agree.

**The mountain's own light (item 4269).** *2026-11-15, Opus 5.5. `render::terrain::mountain_normals`;
`client::ground::GroundMountain::normals`; `client::world::World::set_mountain_light`; `shaders/land.wgsl`'s
`land_lit_white`; `tools/render/mountain_light_packet.py`. Measured on run1559b's packet and photograph.*
The packet holds the range's mesh. `TerrainOut`'s `TerrainData` base sits at `+0x40`, so `scene_mount` (`+0x828`)
is `+0x868`: sixteen `RenderHelper`s, one a template slot, the array `render_mountains@008551f0` draws. On
run1559b only slot 14 is filled: 238 vertices, 404 triangles, and 238 normals, colours and tangents. Every vertex
is a tile corner at our render height bit for bit. Every colour is `0xffffffff`: `fill_mountain_data@00869380` and
`recolor_mountain_verts@0086cd80` both write white, so the vertex is white, as drawn. The normals are not the
land's (a mean gap of 0.25 from `calculate_norms`' at the same corner). `TerrainOut::render` runs
`RenderHelper::generate_normals@00847f90` on each template's `current_mount`. That function sums, per face `(a, b, c)`,
the cross product of the two unit edges `(b − a) × (c − a)` into all three vertices, then normalizes each vertex. A
face is weighted by its angle at `a`, not by its area. The faces come in the original's order, `(a, b, d)` then
`(d, b, c)` per tile. On the packet's own mesh that model is the packet's normals **bit for bit on all 238**. On our
tiles (`GroundMountain::normals`, the faces' order across tiles ours) they are 238 within 1e-5, 220 bit for bit,
worst 8.9e-8 (`client::ground::tests::the_range_s_normals_are_the_packet_s`, `RUN1559B_MOUNTAIN_NORMALS`). The
packet's 202 tiles are all ours. Ours lay 404 for template 14: a second range at (5–21, 208–225) that the frame's
slot does not hold. Mean N·L on the range is **0.591** against the flat 0.7071 the client drew.

Drawn (`fs_mountain` on `land_lit_white`: the corner's N·L, the vertex white; on by default), on run1559b's still:
`GROUND_LUMA_STILL` under a mountain **61 → 70 of 106**, the row 1,031 → 1,040 of 1,109. The body goes from ours
(173.1, 166.3, 90.0) Y 160.0 to (171.1, 164.7, 89.1) Y 158.3, against theirs (148.6, 140.8, 87.4) Y 137.3; the mean
ratio goes from 1.199 to 1.174, and 36 tiles still part, all paler. The diffuse term is the smaller part of the lit
branch's sum (1.36 · N·L / π against an ambient of 0.6–0.75), so the vertex normal alone cannot close a 15 % gap.
The frame's white moves with it, on all three photographs (the rows re-pinned in `fire`, `roads`, `shadows`, `tint`
and `ground`, each delta in its constant's comment). By eye the range now shades, the left flank lighter, but it
stays yellower than theirs. Theirs is grey-brown, with a dark blue-grey crest and fine white streaks: the peak draw
(4269b) and the `_mtrl` maps (4269a).
*Coverage:* diff-backed: the vertex colour (238 of 238 white), the heights and the normals against the packet. On a
reading: the slot's face order and `TerrainOut`'s base offset (they are what the packet's bytes decode under). On the
photograph alone: the row.

**The mountain's hue (item 4271).** *2026-11-15, Opus 5.5. Read on run1559b's packet and photograph; no code moved;
the story is `docs/journal/2026-11-15-item-4271.md`.* The body read ours (171.1, 164.7, 89.1), theirs (148.6, 140.8,
87.4): through the lit branch's power and the curve, a stage colour about (18, 16, 1) bytes high, **the tileset's
tint to the byte** (`early_autumn` (18, 18, 0), §3.21). The stage op is the original's (`shader_texture_data.h`:
ADDSIGNED as `arg1 + arg2 − 0.5`, then `saturate`). The texture is tinted in the original: `load_tga@00512ac0`'s
listing (`512d48`–`512d5e`) tints each row in place, and on the packet `cur_tileset->mountain_base` (`+0x81c`)
carries `tint_color` `0xff001212`, `use_tint` 1, its device pixels the file's plus (18, 18, 0), as are
`mountain_alpha`'s. Untinted, a probe read under a mountain 70 → 94: a fit with no mechanism, **not drawn**. ~~Whether
the card samples the tinted bytes (parked 4271a).~~ It does, and the gap was ours tinting stage 1 too ("The
mountain's tint (item 4272)"). *Coverage:* on the packet: the tint on the device's copy. On a reading: the loop's
order, the shader's op. On the photograph alone: the row.

**The mountain's tint (item 4272).** *2026-11-15, Opus 5.5. `client::ground::MountainArt::load_tinted`. run1612
against run1559b.* run1612 is run1559b's take with `early_autumn`'s `<LIGHTING>` tint zeroed for that take alone
(`--data-override`, `docs/RUNS.md`). Its camera sits 167.5 px left of run1559b's. Registered at that shift, the
photograph's body moves **(−9.9, −12.5, +2.3)** (Y 147.9 → 137.9 over 44,488 grey pixels), and the crest and the
left slope move the same. **So the card samples the tinted bytes.** The original's tint moves the body about 10 in
Y, where item 4271's probe moved ours 25: ours laid the tint twice. `TileSet::init@0087b370` sets the tint on
`mountain_base` and `mountain_alpha`, stage 0. A range's `MAIN_ALPHA_TEX` and `RING_ALPHA_TEX`, stage 1, load
through `MountainRange::init@008998b0`'s plain `Texture::init@005245f0`. That copies the texture's own tint, which
`Texture::Texture@00524170` leaves black, and no `set_tint` caller touches a range. Ours tinted stage 1 as well, and
ADDSIGNED adds the two stages. Drawn with stage 1 untinted, `GROUND_LUMA_STILL` under a mountain goes **70 → 92 of
106**, and the row 1,040 → 1,059 of 1,109 (plain 954 → 951). The body goes Y 158.3 → 146.4, against theirs 137.3.
The frame's white moves the rows in `fire`, `roads`, `shadows`, `tint` and `ground` (each delta in its constant's
comment). By eye the range is grey-beige now, with a faint yellow-green cast. The crest and the white streaks are
still missing (4269b, 4269a).
*Coverage:* diff-backed: the tint reaching the card (two photographs). On a reading: which textures take it. On the
photograph alone: the row.

**The mountain's `_mtrl` maps (item 4278).** *Opus 5.5. `render::terrain::mountain_tangents`, `client::ground::
GroundMountain::frame`, `client::gpu`'s `mountain_mapped`, `land.wgsl`'s `land_mapped`; the story is
`docs/journal/2026-11-15-item-4278.md`.* `mountain_mtrl` is `BASETEX`'s `_mtrl` sibling, untinted, bound to stage 2
by `render_mountains@008551f0` on the main pass alone. `ps_global.hlsl` (no `SPEC_MODEL_TORRANCE`) perturbs N by the
map's red and green through `(T, B = T × N, N)` and adds Blinn-Phong at the map's blue, `n = 512 · alpha`. The tangents
are `generate_tangents@008479b0`'s: the packet's 238 bit for bit on its own mesh, ours within 1.2e-7. Drawn: the body
Y 144.6 → 143.7 against 137.3; under a mountain holds at 95 of 106. *Coverage:* diff-backed: the tangents and stage
0's texcoord; on a reading: the binding and the formula. *Not established:* the ring pass's stage 2; the map's three
levels and filter; ~~the photograph's centre-left streaks~~ (§3.10, item 4279).

**The ground beneath a range (item 4284).** *Opus 5.5. `client::world::World::drawn_terrain`'s `nl_at`; the story,
the six tiles' values and the probes are `docs/journal/2026-11-15-item-4284.md`.* The last six parted tiles, all
paler, sat on the left shoulder, where the main pass's stage 1 fades and the ground beneath shows through. That
ground was flat-lit (`land_light` off). A tile under a placed mountain now takes the land's own N·L and `light_vert`
colour whatever the switch says, as the snowcap does: under a mountain **100 → 106 of 106**, plain unmoved, the body
Y 136.5 against 137.3. *Coverage:* on the photograph alone: the row.

**The plain ground lit (item 4292).** *Opus 5.5; the ledger: `docs/journal/2026-11-16-item-4292.md`.* On by
default (`--land-flat` turns it off): at a range's foot the photographs' shadow fades onto the grass, where off drew
a stair along tile edges. run1559b's luma 1,072 → **1,109 of 1,109**; the journal names the rows that fell.
*Coverage:* on the photograph alone: the row.

## 3.23 The trees' own light (item 4221)

*2026-11-13, Opus 5.5. `client::world` (the tree textures tinted at load), `shaders/tree.wgsl`, `client::gpu`'s tree
pass; `tools/render/tree_tint_packet.py`. Scored on run1559b's photograph.*

*The question:* after §3.21 the trees took the frame's white and their luma on
the still fell 54 → 39 of 56, while the asphalt, drawn by the same `TL_FAKE_LIGHT` branch, read the photograph's
(§3.22). *The card's stage colours, run1567's 3279 pass:* every tree draw (148–154) holds `gTexFactor`, the
tfactor, the material's `gTLAlpha` and the light all at 1. The `TL_FAKE_LIGHT` branch of `ps_global.hlsl` reads no
light constant: it is `do_texture_operation`'s output raised to 1.9 times the HDR 5. So no constant on the stage
carries the 17 % (the kill as booked), and the fall lies in two inputs the first act's dump named:
- *The blend.* `D3D11GLGraphicCard::set_blend_state` (d3dgl `0x1002b900`) sets `BlendEnable` from `enables & 4`
  (`1002ba07`) and takes the factors from `RenderState` +0x74/+0x78. Every tree draw on the card holds enables
  0x20087 and `SRCALPHA`/`INVSRCALPHA` (5, 6) (`the_trees_draw_on_the_card`). The leaves blend by their stage alpha,
  the texel's (the diffuse's alpha 1, `gTLAlpha` 1), over what is behind them. The client drew them opaque. Blended
  alone, the still's colour row is 38 → 56 and its luma 39 → 16: per tree, theirs over ours in Y has a median of
  1.209, since what lies behind the leaves is darker than they are.
- *The tint.* `GraphicPieces::init_tree_data@008eeb30` sets each tree rdata's `TintColor` to
  `GraphicPieces::tint_color`, and `TreeTransformMethod::load@00921aa0` hands it to `ImageIO::set_tint` before each
  of the seven `Texture::init`s. On run1559b's and run1564's packets the global (`0x00e896d8` +0xf54) is `12 12 00
  ff`, the tileset's (18, 18, 0) (`tools/render/tree_tint_packet.py`; `the_trees_take_the_tileset_s_tint`). The
  decompile shows no writer of its rgb but a console command, so the packet settles it. The client loaded the trees
  untinted.

*Drawn, both* (`client::world`'s tree textures tinted at load; `shaders/tree.wgsl` returns the texel's alpha and
the tree pass blends `ALPHA_BLENDING` over the toned target): **`RUN1559B_3279_TREES_STILL` colour 38 → 56, luma
39 → 56 of 56**. Per tree, theirs over ours in Y has a median of 1.003 (0.965–1.088). Made to fail at run1441's
camera: 1 of 57, luma 11. The painter's trees are tinted and stay opaque: `RUN1559B_3279_TREES` 37 → 52, `_LUMA` 54
→ 49, the stage alone 21 → 28 (luma 56 → 21). The rule still picks FakeLight. The value diff, tree 594 (6,156
pixels): theirs (129.7, 93.2, 9.7); ours (116.8, 83.0, 6.4) before, (129.6, 93.2, 10.2) after.

*What else moved.* Up: `RUN1559B_3279_COLOUR` 17 → 21 and `_COLOUR_LIT` 16 → 20 (the tree under a silhouette is
tinted); `_COLOUR_STILL` 14 → 18; run1559b's ground luma 1,029 → 1,036 (plain 952 → 954, under a mountain 61 → 66:
the trees move the frame's mean); `RUN1559B_3279_RING`'s luma 8, 19, 7 → 9, 20, 9 and `RUN1570_RING`'s 9 → 10 on
the before and moved sides; the shadows with the guys' 88 → 89 (their tree tiles 59 → 60). Down:
**`_TRACED_STILL` 33 → 32**, 0/6 behind the tree, 0.601 → 0.494 (ours 393 → 257 pixels), its silhouette over the
brighter tree read less red (4221c); the shadows' CPU compose in display space 83 → 81. The made-to-fail sides
that untint now untint the trees too (`GRASS_HUE` 607 → 605, 1,044 → 1,045). Item 4172's rule bar, "not under
18", was the drawn colour row then: the lit figures' candidate now reads luma 23 against 20 and colour 20, under
the drawn 21, so the drawn stays, the bar now that pin. **The land's switch stays off**: lit, run1564's grass hue
is still 665 against 674.

*Coverage.* Diff-backed: the trees' blend state and stage constants on the card; the tint on both packets. On a
reading: the tint reaching the texels (`Texture::init`, as the land's does, §3.21). On the photograph alone: the
rows. *Not established:* the blend in HDR before the tone map, which the client approximates by blending toned
values (4221a); the painter's trees, opaque where the client blends (4221a); run1567's bark draw, which carries no
vertex diffuse where run1566b's does (4221b); 0/6's silhouette over the blended tree (4221c).

## 3.24 The lake lit and blended in HDR (item 4232)

**The texture row.** The hue and luma rows read a tile's mean and cannot see a mottle. `TEXTURE` reads each scored
tile's spread: the standard deviation of its ground pixels' luminance, ours against the photograph's, agreeing when
the larger over the smaller is at most 1.5, each floored at 2. On run1564's still at the base it read plain 665 of
679 (the grass carries its photograph's mottle, mean spread 8.05 against 8.88) and **`OCEAN` 21 of 437** (2.17
against 6.96). The photograph against itself agrees on every tile; the reader at ratio 4 reads `OCEAN` 386.

**The card's model clears the kill.** On §3.18's composite (`the_floor_s_second_layer_clamps`: the floor lit at
the land's light, the water lit at draw 162's material, blended in HDR, toned), the row reads `OCEAN` **323**
clamped and 284 mirrored (`RUN1564_3279_LAKE_HDR_TEXTURE`), so the mottle is the floor's, seen through the
water at the card's light.

**Drawn.**
- **The floor** is one patch layer: the first layer times the clamped corner texel (`floor_product`), its vertex
  grey on the alpha ramp's texcoord. `fs_floor` takes `min(2 · grey · texel, 1)` through the land's lit branch
  per pixel. Items 4178 to 4227 baked the stage at the brightest grey and darkened it with a black layer in LDR.
- **The water** is drawn in a pass of its own (`Gpu::ground_passes`). The frame so far is copied (`lake`), and
  `fs_water` lights the water's colour at `WATER_DIFFUSE` (1, 1, 1.5) and `WATER_AMBIENT` 0.2 on the scene's
  ambient. It blends that over each channel taken back through the curve, and tones the result:
  `T(T⁻¹(g) · (1 − a) + W · a)`, as §3.7's shade pass composes the shadows. Over the shore the land, the coast's
  patches and the coral enter at their drawn colour's HDR value.

| row on run1564's still | base | drawn |
|---|---|---|
| texture, `OCEAN` of 437 (`RUN1564_3279_TEXTURE_STILL`) | 21 | **232** |
| texture, `SANDY` of 772 | 223 | 326 |
| hue, ground of 1,920 (`RUN1564_3279_GROUND_STILL`) | 1,565 | **1,706** |
| hue, `SANDY` · `OCEAN` | 442 · 412 | 573 · 422 |
| luma, ground of 1,920 (`GROUND_LUMA_STILL`) | 1,705 | 1,805 |
| luma, `SANDY` · `OCEAN` | 650 · 351 | 681 · 420 |
| grass hue, run1564 (`GRASS_HUE`) | 674 | 678 |
| the surf composited, `SANDY` (`RUN1564_3279_SURF`) | 484 | 701 |

Tile (170, 187) spreads 2.66 → 4.69 against theirs 4.45, and agrees. The lake's mean spread is 4.15. The CPU
composite samples the floor's level 0 at the nearest texel and reads 6.04, while the GPU samples mipmapped. **The
blend carries it, not the floor's light:** `fs_water` blending toned values (LDR), with the floor still lit per
pixel, reads `OCEAN` 18. run1559b's rows and run1570's are unchanged but for the grass row's white.

**The `Oil` good's billboard (item 4312).** `ObjectsOut::draw_good_underlays@00654b60` walks the goods.
`GoodOut::draw_underlays@0066e070` passes an underlay piece that is not a herd's to `GoodTypeOut::draw@0066fd70`. That
function keeps an `Oil` good only on a cell whose `WData::land` is 1 or 2 and whose `flags & 0x100` is clear; land
oil is the terrain's own patch. `GraphicPieces::draw_good@008e9080` sets the sprite's translation, the good's position
plus 192 × ⌊`sprite_center` + ½⌋ on x and on y; `sprite_center` is the `<GOOD>`'s `offset`, 1. The vertex is white
where the cell is seen. The piece is a `BillBoard` on `rmaps[0xd]` (`init_good_data@008efa60`,
`init_good_map@008f7800`), so `ZSpriteAccumMethod::execute@0091e350` lays one upright quad across the screen's
diagonal. It is `tex_w · sprite_x_width` wide and `tex_h · sprite_z_height` tall: `Scene::render@008b3270` sets the
two scales so that a texel covers `fixed_zooms[6] / zoom_distance` pixels, 171 px for the 256² texture on the pinned
camera. `client::goods` lays it as a patch after the coral and before the water, `fs_billboard` (`TL_FAKE_LIGHT`,
the texel's alpha), from the sim's goods (`Sim::observe_goods`).

| run1564's still | before | drawn |
|---|---|---|
| texture, `OCEAN` · `SANDY` (`RUN1564_3279_TEXTURE_STILL`) | 234 · 440 | **244** · 438 |
| hue, ground (`RUN1564_3279_GROUND_STILL`), `OCEAN` | 1,783, 422 | 1,784, **424** |
| luma, ground (`GROUND_LUMA_STILL`), `OCEAN` | 1,845, 416 | 1,848, **418** |

Of run1564's 15 oil goods, 7 stand on such a cell; one is on screen, at (35712, 35712), its foot at pixel
(1201, 254). Its dark pixels' centroid is (1202.0, 203.5) against the photograph's blot at (1199.2, 216.9), with
8,392 dark pixels against 8,045. So the size and the column agree and the row is 13 px high (4312a).

**The land's oil (item 4309).** The cracked ground with dark pits south-east of run1564's lake (`crop-1564-rock.png`)
is a land `Oil` good's terrain patch. Our still draws plain grass there. run1567's card (pass 3279) draws it as
draw 133, `d_rough.tga` (180 primitives), and draw 134, `d_rough_oil.tga` (25), both `TL_FAKE_LIGHT` and blended
source alpha over. Draw 133's caller is `TerrainOut::render_weathering@00852f70`. Its `(0, 3)` call draws underlay
classes 0 to 3 from the helpers at `TerrainOut +0x4bf0 + 0x13c · i` with `weather_underlay_textures[i]`. The
tileset's `<UNDERLAYS>` lists, in order, `pigfarm`, `wheatfarm`, `rough`, `oil` and `snowcap`; class 4 is §3.10's.
`TerrainOil::add_wcoord_for_render@008a26f0` fills classes 2 and 3 through
`TerrainOut::add_weather_underlay@00874d00`, once per drawn cell (`CoordInfo::add_geometry@0084bef0`), for a cell
whose `OilPatchData` has its `+0x39` byte set:
- it lays a 2 × 2-tile `rough` patch at each tile of the patch's first list;
- then, when the cell has `flags & 0x800` and the console's leader has `OIL` available (`LeaderData::type_avail`,
  or bit 8 of the game's semaphore), it lays one 4 × 4 `oil` patch on the cell's tiles, unless the cell's byte at
  `World +0x138` has `& 3 == 3`;
- otherwise it lays a `rough` patch at each tile of the second list.

The patches are built at load. `TerrainOil::create_doobers@008a28e0` gives a patch to each cell with `flags & 8`, and
to a cell holding a good the console's leader cannot yet use. `add_rocky_patch@008a2b30` levels a `0x800` cell 4 × 4
(`terraform_for_building`). It lists the four 2 × 2 tiles that cover the cell, then one at a random offset of 0 to 3,
then up to nine more at offsets of −2 to 5. Every one of those offsets is drawn from `internal_random`, the
renderer's own generator, so the stones' layout is the packet's `patch_data`, never a sim value. **The value diff**
(run1564, frame 3279): our sim's land oil good is at (40320, 38016), cell (52, 49). It projects to pixel (1563, 766),
and the photograph's 2,387 pit pixels (luma under 60) centre on (1566.3, 760.3) in the box (1480–1654, 719–791). The
row `RUN1564_3279_ROUGH` (`client::goods`) counted them at **0 of 2,387**, ours 0: neither class was drawn.

**Drawn (item 4319; `client::oil`).** The type record names the lists: `rock_patches_always` at `+0x0`, and
`rock_patches_rough` at `+0x1c`. `add_rocky_patch` writes both. `rough` takes the four covering tiles, then
`(4x + b, 4y + a)` with `a`, `b` on `[0, 3)`, appended even when it repeats a cover. `always` takes nine tries of
`(4x − 2 + c, 4y − 2 + d)` with `c`, `d` on `[0, 7)`. A try is kept when its 2 × 2 lies on the map and the tile is
in neither list. Each patch takes 20 draws, and it writes `is_vis` 1 (the `0x100` short at `+0x38`).
`create_doobers`' predicate, read whole:
- a cell on water gets no patch. Water is `land` 1 or 2 with `flags & 0x100` clear, and its `ROCK` bit is cleared
  instead;
- any other cell gets a patch when it has `ROCK` (`0x8`) or holds a good whose `type_avail(good, 1)` is 0. An `Oil`
  good stands in no cell's chain, so a land oil cell takes its patch by its `ROCK` bit.

`tools/render/oil_packet.py` reads run1564's packet (frame 3294). It holds 18 patches, 16 by `ROCK`. The other two
are the Rubber at (24, 42) and the Aluminum at (50, 38), whose prerequisite is the Industrial Age, the game's
start. So `create_doobers` runs before the start's techs are granted. `is_vis` is still 1 there, so they were not
granted through `gain_tech`. The client asks a leader holding no tech. `internal_random` stands at draw 58,171
when the first patch is drawn: §3.26's 45, then `(4 · 60 + 1)²`, then 45. Every cell, flag, middle tile and list
of the 18 equals the packet's (`the_oil_patches_are_the_packet_s`), and one draw early they part.

`add_weather_underlay`'s texcoords are read off the listing; the decompiler lost the switch's bodies:
- `param_8` 6 picks one of six variants from `random_map_pool` at the corner, `p · 6 / 100` held under 5.5. The
  variant sets `(ou, ov)` from the jump table at `8751f0`: 1 `(½, 0)`, 2 `(0, ⅓)`, 3 `(½, ⅓)`, 4 `(0, ⅔)`,
  5 `(½, ⅔)`, and `(0, 0)` for 0;
- the step is `1/side · ½` on u and `· ⅓` on v. `param_8` 0, the `oil` patch, takes the plain `1/side` and no
  offset;
- with `param_10` 0, UV0 is UV1.

Both classes take the snowcap's pass: the texture at both stages, `TL_FAKE_LIGHT` under the land's N·L.
`render_weathering(0, 3)` draws them after the footprint weathering and before the roads. run1567's card holds
20 `rough` patches of 3 × 3 vertices (180) and one 4 × 4 `oil` patch (25). Cell (52, 49) gives 9 always and the
oil; its neighbour (53, 49), not an `OIL` cell, gives 6 always and 5 rough. The row moves **0 → 2,287 of 2,387**,
ours 2,483. On the still the stones and pools sit where the photograph's do; ours read softer at the pools' rim
(4319a).

*Coverage.* Diff-backed: the floor's address modes, offsets and texcoords (§3.18). The water's material rests on
item 4227's reading of draw 162's buffers. On the photograph alone: the rows. *Not established:*
- the floor's parallax to its plane at −283, not drawn (§3.18 found it moves no hue);
- a lit floor texel above the curve's white (stage 1, about 5.26 against 4.9) clips in the copy and comes back at
  the white;
- the surf, now worth `SANDY` +128 by composite (4225a). Its section models are read (item 4235: `render::mot`,
  `docs/FORMATS.md`, "The surf's section models"). ~~The shore's splines, `internal_random`'s state at load and
  `SURFTIMING*` are not~~ read by item 4236 (§3.26): `Surf::init` is in register with the packet when fed the
  packet's shore; ~~the client's own shore chains and the draw are not~~ drawn by item 4239 (§3.27): `SANDY`
  573 → 653 on the still, the composite's 701 the ceiling, 684 with the session's types;
- ~~the fish herds' blot~~ (the `Oil` good's billboard, drawn by item 4312, above; 13 px high on the still,
  parked 4312a) and the whitecaps; ~~the fish under the water is not drawn~~ (item 4344, §3.30);
- the photograph's fine streaks across the lake, which the floor's mipmapped mottle does not carry;
- the screen reflection and the specular;
- ~~the land oil's `rough` and `oil` underlays (item 4309, above): not drawn~~ drawn by item 4319 (above);
  ~~`add_weather_underlay`'s geometry~~ read off the listing; ~~the second list's writer~~ `add_rocky_patch`;
  ~~cell (52, 49)'s `0x800` in our sim~~ ours, with every patch cell's flags. Not read: `gain_tech`'s clear of
  `is_vis` (`+0x39`) during play, so the client keeps every patch shown; the semaphore's bit 8; another map's two
  45-draw runs before the patches; the pools' softer rim (4319a).

## 3.25 A burning building's particles (item 4233)

*2026-11-14, Opus 5.5. `render::particle` (the system, the look, the motion, the wind, the plume, the quad);
`client::particle` (the systems loaded, each drawn slot's plumes, the meshes); `client::gpu`'s smoke and fire
passes and `shaders/particle.wgsl`. They replace §3.20's stand-ins. Scored on run1559b's and run1570's photographs.
Item 4237 (Opus 5.5): the particles taken through `TL_FAKE_LIGHT` and blended in HDR, `client::gpu`'s plume pass
and `shaders/shade.wgsl`'s `fs_plume`. Item 4240 (Opus 5.5): the emission, `render::fire::direction` and
`render::particle`'s `Random`, `seed` and `start`. Item 4241 (Opus 5.5): the fire's row, the tone map's order and
its bloom, `client::expose`, `shaders/expose.wgsl` and `shaders/bloom.wgsl`.*

**The row** (committed before any draw, `814500f5d`). A pixel's class is its luma in hundredths of the luma of our
still with the fires off, the scene without its smoke: clear at 85 and over, haze from 35, dense under, and clear
wherever the scene is black. The window is each packet anchor's pixel, 64 left and right, 192 up and 16 down, and
the row is taken over their union. Theirs is every pixel of the photograph that is not clear. A pixel agrees when
ours is of its class; ours past is a pixel ours darkens where the photograph is clear. A blended plume is haze over a
dense core; an alpha-tested sprite is dense or clear. `RUN1559B_3279_PLUME` and `RUN1570_PLUME` (`client::fire`)
each pin four columns: as drawn, fires off (0), the photograph taken for ours (the whole), and the packet's own
particles through our pass (the draw apart from the emission).

| row | 4201's stand-ins | the packet's particles | drawn | in HDR (4237): the packet's, drawn |
|---|---|---|---|---|
| `RUN1559B_3279_PLUME` | 336 of 19,378, 185 past | 11,518, 1,702 past | 9,138, 5,617 past | 11,806, 2,042 past; **9,728**, 5,538 past |
| `RUN1570_PLUME` | 316 of 18,871, 254 past | 11,847, 1,353 past | 9,232, 5,055 past | 12,219, 1,555 past; **9,403**, 5,075 past |

**The dense column** (ours' dense pixels against the photographs' 2,415 and 2,470), in toned space and then in
HDR: the packet's particles **468 → 1,716** and **676 → 2,099**; as drawn **120 → 487** and **182 → 770**.

**The emission** (item 4240), as drawn: the node's direction, then the original's draws.

| row | 4237 | the direction | the draws (pinned) | 24 phases: the hash, (0, 0, −1); the hash, the node; the draws |
|---|---|---|---|---|
| `RUN1559B_3279_PLUME` | 9,728, 5,538 past, dense 487 | 10,616, 3,984, 861 | **11,251**, 2,168, **876** | rows 9,871, 10,280, 10,191 (sd 399, 366, 592); dense 589, 912, 804 |
| `RUN1570_PLUME` | 9,403, 5,075 past, dense 770 | 10,897, 2,660, 787 | **11,547**, 1,895, **942** | rows 9,776, 10,713, 11,104 (sd 494, 365, 558); dense 606, 907, 669 |

The phases are counts added to every birth's (0 to 15, 17, 23, 31, 50, 97, 200, 1,000 and 5,000), the
hash's the key's. The direction is the gain: past falls by about four deviations. The draws are not a mean
gain on the row, and their mean dense is under the hash's. The pinned phase stands in the top quarter of the
draws' 24.

Made to fail: with haze and dense merged into one class, the stand-ins read 1,012 and 944 against the pinned 336
and 316. That is what the split guards against.

**The systems, off the packets** (`particles.py` in the item's lab directory). On both packets each burning slot
has 18 live smoke particles and about 7 fire particles in its emitters' `particles` (`ParticleEmitter +0x4`). Each
particle carries `pos`, `angle`, `color` and `time_left`. `GraphicPieces +0xb30` holds systems 36 and 37.
`System::from_xml` reads `effects_graphics.xml`: the timings are game frames of 67 ms, `start_speed` is divided by
6,700, gravity by 6,700,000, `drag_coef` by 1,000 and `uses_wind` by 255. The texture coordinates are over
`BuildingFX.tga`'s 64 texels. The result equals both packets' `ParticleSystem`s field for field, to an ulp
(`particle::tests::the_systems_are_the_packets`). The render states: `enables` 0x20085 (the depth tested, not
written, the alpha test at 0) and `src_blend` 5. The smoke has `dst_blend` 6 and `colorop` 4, which `rise.pdb`'s
`TextureOp` names `TOP_MODULATE2X`. The fire has `dst_blend` 2 (`ONE`) and `colorop` 3 (`MODULATE`).

**The look** (`Particle::draw@008da6b0`). Age is `fade[2] − time_left`.
- Under `fade[0]`, the alpha is `hold_alpha · t` and the size runs from key 0 to key 1.
- Until `fade[1]`, the alpha holds and the size runs from key 1 to key 2.
- After that, both fade to 0 and to key 3.
- The quad's half extent is 1.5 times the size, along `xvec` and `yvec` (the render matrix's first two columns),
  turned by the angle.
- The colour's alpha byte is the faded alpha. The system colour packs red in the low byte: (40, 40, 30) is
  `ff1e2828`.

**The motion** (`Particle::pass_time@008db470`). In each step of `dt` ms the acceleration is `gravity + wind ·
wind_use`, the wind only from `min_wind_height` over the ground (`find_data_z`). The position moves by `(v +
a·dt/2)·drag·dt` and the velocity becomes `(v + a·dt)·drag`. On run1559b, slot 9's particles in our plume stand
within the noise of the packet's age for age: the oldest are about (+500, +540, +1,120) from the anchor on both
sides.

**The wind** (`Scene::render@008b3270`, its listing at `0x008b33ca` to `0x008b350c`). It is `(4, 4, 3)/67000`,
turned by `Transform::rotate_z` through `⌊22.5·(sin(t/0.8) + cos(t/1.2))⌋` degrees clamped to ±45. Here `t =
(frame + graphic_dt·3/200)·π/180` and 0.8 and 1.2 are the scene's `wind_scalar`. On run1570's packet the turn is
the stored −14 and the vector matches to 2e-7 (`particle::tests::the_wind_on_run1570_s_frame`). On run1559b's the
stored turn is −4 where the formula gives −7 at the packet's frame and `graphic_dt`. The turn swings through tens
of degrees within one smoke life, so the plume steps each particle under its own frame's wind. Taking the current
wind for the whole life read run1570 at 5,772.

**The start** (`Particle::init@008db7c0`, `emit_build_particles@00909590`; item 4240).
- **The direction.** `desc.vel` is `get_position`'s second vector: the slot's `AttachPos::vel`, which
  `verify_load` has `init_position@00901820` record with axis 3, the third row of the node's placed matrix,
  normalised. `get_position` turns it as it turns the place, `(−y, −x, z)`, and does not scale it; a slot no node
  names records (0, 0, 1) (`render::fire::direction`). On both packets the four slots' vectors are ours to 2e-7
  (slot 8: (0.3066, 0.8202, −0.4830); `fire::tests`' anchor tests).
- **The seed** (the listing at `0x008db840` to `0x008db88e`, SSE single precision). With `S` the anchor's `(y + x)
  + z` and `k = random · counter · 47`, `r`'s seed is `cvttss2si(frame · S · k + S) + k`. `emit_build_particles`
  sets `random` 1, `counter` is the emitter's births since its `init`, and past `i32` the conversion gives
  `0x80000000`. On any frame past the first few, then, the `counter`th birth's seed is `0x80000000 + 47 ·
  counter`, the same for all four slots.
- **The draws** (`Random::get@00a39d70`): the seed steps `· 0x19660d + 0x3c6ef35f` and a draw in `lo..hi` is `lo +
  ((seed & 0xffff) · (hi − lo) >> 16)`, never `hi`. The velocity is `desc.vel · start_speed` plus three draws of
  `0..2n` less `n`, over 340, with `n = ⌊|v|·vel_noise⌋` (1 for the smoke, 8 for the fire). The point is the
  anchor plus three draws of `0..2·pos_noise` less `pos_noise`. Successive counts' draws step by a near-constant
  amount (slot 8's z: 9, 6, 3, 0, −3, …), so a life's starts sweep rather than scatter. Diffed:
  `particle::tests::the_starts_are_the_packets` gives each packet particle its count (the emitter's `counter`, `+0x50`,
  less its rank, newest first) and moves our start for its age. It stands on the packet's z within half a unit for
  141 of 144 smoke particles; the count shifted by one lands none. The three are slot 10's oldest on run1559b,
  which the ground (`find_data_z`) kept out of the wind for about a second. z is the axis the capture's cadence
  cannot move, since the wind turns about z only.
- **The angle** is `internal_random`'s `0..360`, turning at `(0..rotation − rotation/2)/67` a millisecond. That
  generator is shared with the map, wakes and ammo (item 4236), so ours draws the angle from a hash.
- **The births** (`ParticleEmitter::prep@008dc520`, `back_calc@008dc5f0`): while the emitter is in view, each
  render births at `left_over + max(last_view_time, now − life)` and on every `freq` to `now`. The overshoot past
  `now` is carried in `left_over`; out of view, the particles are cleared and `last_view_time` returns to the
  start. The packets' smoke births are runs of exactly 400 broken by short gaps (58, 363, 315, 90, 379): 18 live
  where `freq` gives 15 or 16, and `counter` 156 and 165, the fire's 239 and 253. A `prep` once a game frame from
  the emitters' start (`+0x48`, frame 2483) gives 148 and 250, whatever the calls a frame. The schedule is the
  capture's render cadence and view, not the game's, so ours births on every multiple of `freq` with the count
  `born / freq`.

**The pass.** Particles are drawn after the figures, as draws 216–229 are, sorted far to near. The smoke uses
`SRCALPHA`/`INVSRCALPHA` with `min(2·texel·colour, 1)`. The fire uses `SRCALPHA`/`ONE` with `texel·colour`. Both
depth-test `LessEqual` and write no depth, under the trees' linear, clamped sampler.

**The fake light, and the blend in HDR** (item 4237). `rise.pdb`'s `RenderEnables` names bit 0x20000
`TL_FAKE_LIGHT`; 0x20085 is `ZENABLE | ALPHAENABLE | ALPHATESTENABLE | TL_FAKE_LIGHT`. On run1567's card trace,
both passes, `D3D11GLSys` compiles the shader option `TL_FAKE_LIGHT` into a draw exactly when its `enables` carry
the bit: 55 draws with it, 366 without, none apart. The surf, the city radius and the fish's churn are among the 55.
The card holds no particle draw, so the systems' own states are read off the packets (`states.py`, `ParticleSystem
+0xbc`). On both, the fire is 0x20085 with `dst_blend` 2 and the smoke 0x20085 with 6
(`particle::tests::the_particles_take_the_fake_light`). The install's `ps_global.hlsl` takes such a draw's
saturated stage colour to `pow(c, 1.9) · 5` and writes it to the HDR target, where the blend runs; the tone map
follows (§3.14, §3.21). The smoke's (50, 50, 38) is light (0.23, 0.23, 0.14) there, and it tones to about (25, 25,
15) at run1559b's white: under the photograph's (47, 42, 22) blue. The LDR blend could not reach that colour, since
its core converged on (50, 50, 38).

The client draws each particle into the plume target, `Rgba16Float`, cleared to no light and the whole frame left,
under the frame's depth. The light blends as the original's target does, and the alpha keeps what is left of the
frame: `τ · (1 − a)` under the smoke and `τ` under the fire. `fs_plume` then composes `T(T⁻¹(g) · τ + L)` per
channel onto a copy of the frame, as the shade and water passes do: the same as each draw blended in turn in HDR.
**The value diff** (run1559b, pixel (1123, 433), the packet's particles): the photograph (24, 24, 13), the scene
(74, 66, 41), our LDR pass (34, 33, 25), in HDR (18, 17, 10). The photograph's dense pixels average (43.9, 37.6,
21.0); the packet's through our pass, (72.5, 70.0, 51.5) → (67.4, 63.2, 42.4). On run1570, (41.8, 37.3, 20.8)
against (65.0, 63.2, 44.9) → (58.2, 55.0, 34.3).

**The fire's row, the tone map's order and the bloom** (item 4241). *The row* (committed before any draw,
`455ee7fc5`): about each anchor's pixel, 40 left and right, 96 up, 32 down, a pixel is lit when red is 200 or more,
green at least 35 % of red, its luma 24 over the fires-off still's, and it is warm (red 90 over blue) or bright (luma
215). It is flame when warm, pale when only bright. Each slot's extent is the rows of its pixel's ±24 columns holding
two lit pixels. `RUN1559B_3279_FLAME` and `RUN1570_FLAME` (`client::fire`) read **163** of 712 and **245** of 628;
made to fail, the classes merged, 226 and 283. *The order*: `ps_tonemap.hlsl` scales the curve by the white and the
target clamps after it. Ours clamped at the floor's white, then scaled, so a channel stopped at 229 on run1559b. The
expose pass now composes a plume's pixel again unclamped: **183** and **321**. Pixel (1175, 460), run1559b: (229,
229, 229) → (255, 255, 239); the photograph's brightest there, (1176, 466), (255, 255, 249). *The bloom*:
`Scene::render` runs the tone mapper with it when `section_scales[DRAW_SECTION_BLOOM]` is `FULL_SECTION`, and both
packets hold that on all 25 sections. `D3D11ToneMapper::do_run` then tone maps, with `OUT.Bright` (6 · c^12.5 ·
max(0, l − 0.6) / l) into a full-size `R10G10B10A2` target; `do_blur` draws `ps_gaussian.hlsl` under a half-size
viewport, `gUVScale` 1, across from it into a half-size target, then down into the full one's quarter. Last,
`ps_blend_screen.hlsl` takes `1 − (1 − A(uv/2)) · (1 − B)`. The taps fall at 0, −4.5, −6, −4.5, 0, 7.5, 18, 31.5 and
48 screen pixels, so a glow reaches further up and left. Drawn, **206** of 699 and **346** of 627 (theirs moves with
the fires-off scene, which blooms too); the plumes' dense **924** and **975**.

*Coverage.* Diff-backed: the systems against the packets, the wind on run1570, and the motion on slot 9. Also the
direction on all four slots and each smoke particle's start for its count on z (item 4240), the
`TL_FAKE_LIGHT` bit against the card's option on 421 draws, and both systems' states off the packets, and the bloom's section grade on both
packets. On a reading: the fake-light branch's arithmetic (the install's `ps_global.hlsl`), and the bloom's chain
(`d3dgl.dll`'s listing; its sampler, which the tone mapper does not create, taken linear). On the photographs alone: the rows. *Not
established:*
- ~~the emission's draws (4233c)~~: "The start" (its count and angle are not, 4240a); ~~the dense core
  (4233a)~~: "The fake light, and the blend in HDR";
- what is left of the dense core: the packet's particles reach 71 % and 85 % of the photographs' dense, and ours
  drawn 876 and 942 at the pinned phase (804 and 669 over 24). The rest is the births, 18 live where ours are 15 or
  16 and their counts the capture's (4240a), and the x and y of the motion under the capture's cadence. By eye,
  the photographs' tower plume stands darker and taller than even the packet's particles through our pass (4240b);
  `gTLAlpha` is taken at 1, as the surf's is on the card (§3.18); no particle draw is on a card trace;
- ~~the fire's look through the fake light in HDR (4233d)~~: the row, the order and the bloom above. Left: slot 10's
  flame, hidden by the building sprite's flat depth (4241a, 4076b; the fire's depth test off reads 322 and 444);
  the drag per render step, whose cadence is the capture's (4241b); the bloom of a pixel no plume covers, clamped
  at the floor before the white scales it (4241c);
- ~~`desc.vel`'s direction (4233b)~~: "The start";
- an emitter's start: ours has burned for a whole life, the original's from when its level was reached (4201b
  stands);
- the run1559b wind's three degrees and `graphic_dt` taken at 0. The packet's particles have aged about 940 ms
  less than the game's clock: run1559b's newest smoke birth, at 219,616, is 144 ms old on the packet, frame 3280's
  clock, where `end_time` says frame 3293 (4240a).

## 3.26 The surf, laid (item 4236)

**The class, against the packet.** `rondata::artdata::surf_class` reads what `Surf::init_class@0089f050`
keeps of `<SURF>`: `wavetime` 250, `stalltime` 75, the 13 `<TEXTURE>`s, the 14 `SURFTIMING`s (each
`percent` through `wcstod` to an `f32`, each `alpha`), the 13 `<WAVE>`s and the two `<SURFTYPE>`s.
A `<WAVE>` of type `Large` is shape row 1, every other row 0. A `SurfWave` keeps its sections in one
slot per texture, at its `tex0`'s index, so run1564's lists 0, 2, 4, 7, 8, 9, 11 are slots.
`tools/render/surf_packet.py --sections` walks run1564's packet from `Surf::waves` `0x00c8c1b8`.
`the_surf_s_sections_and_timings_are_the_packet_s` holds it to the reader:
- 33 of 33 sections and 507 of 507 frames equal `Mot::section_verts` bit for bit, so the ×3 and the
  dropped `z` rest on a value;
- every texcoord, face, timing index and mapping agrees. `SurfWaveSection::init` turns a 0 into −1 on
  a model whose texcoords do not move (`surf_flat_0_bigwash`, `_bigcrash`);
- all 28 timelines agree, and both `wave_shape_index` rows: breakers 5 to 12, large waves 0 to 4.

A vertex nudged by 2 ulp turns it red.

**`internal_random` at load is the map's.** `Random::get@00a39d70` is an LCG (×`0x19660d`,
+`0x3c6ef35f`). Its result scales the word's low 16 bits onto `[lo, hi)`, and it does not step when
`lo == hi`. `internal_random` (`0x00eb697c`) starts at 0 (a static the trace finds at 0 on its first draw), and no site
reseeds it. On run1567's trace (`client::surf`, `internal_random_at_surf_init_is_the_map_s`):
- its first draw finds it at 0, and every draw follows the last by one step;
- 59,244 draws come before `Surf::init`'s first, in five runs:
  - 45 `RiverDooberType::init@00887b00`;
  - 58,081 `Terrain::init@00850f70`'s `random_map_pool`, `(4 · 60 + 1)²`;
  - 45 `RiverDooberType::init` again;
  - 360 `TerrainOil::add_rocky_patch@008a2b30`;
  - 713 `RiverSectionOut::create_doobers@0088a4f0`.

Nothing in the menu or the lobby draws it. After setup it is drawn by `Surf::inc_time@008a1a00`, the
river wakes, the ocean floor's clock, `Particle::init@008db7c0` and the ammo.

**`Surf::init@008a0cf0`, ported** (`client::surf`). The walk:
- Each chain of `TerrainOut::sorted_waterline_tcoords` holding at least 16 tcoords gives a control
  point at every fourth, `(t mod 4W, t div 4W) · 192`. The `Spline` through them is clamped uniform,
  degree 4 at depth 1000.
- Its normals cross `(1, 1, √3)` with each segment, normalized, and are averaged with the last.
- One draw, `r`, is taken on `[−75, 250)` for the chain.
- The large waves come in pairs, every half `dist_along_shore` (400 · 0.5), at
  `pos + normal · 320` (`Spline::next_at_dist@00912b70`, end 0.1). A pair is kept unless the tile's
  `TData` carries `RIVER` (0x800). The pair's second is a further half step on, phased
  `(325 / 2 + r) mod 325 − 75`. It is laid even past the end, where the walk leaves the position as
  it was.
- The breakers each take two draws: a distance on `[500, 1000)` and a phase on `[−75, 250)`. Each sits
  at `pos + normal · 700` on an ocean tile (`TData & 0x30 == 0x20`).
- `Surf::add_wave@0089d5a0` (read off the listing; the decompiler lost its floats):
  - the angle is `find_angle@0092d130` of the normal times 1000, read through
    `fast_angle_to_degrees@00a28f70`;
  - the axes are `fast_angle_to_cosine@00a28a70` and `_sine` of the angle plus 180° and plus 270°;
  - the type is a draw on the shape's row;
  - the time is `((x + y) / 24 + base) mod 325 − 75`.

  The fast readers are 256-entry tables on the angle's top byte, of whole degrees
  (`angle_to_degrees@00a28e00`).

**In register with run1564's packet, fed the packet's shore** (`surf_init_lays_the_packet_s_waves`;
`surf_packet.py --init`):

| field of 1,205 waves and breakers | agree |
|---|---|
| tile `wx`, `wy` | 1,205 |
| shape | 1,205 |
| time, stepped 3,294 frames through `inc_time` | **1,205** |
| axes, to 1e-6 | 1,204 |
| place, within 0.05 units | 1,193 (worst 0.16) |

Record 240's normal falls on a table step: 211° against 210°. `Surf::init` takes 1,721 draws (6
chains, 1,205 shapes, 255 · 2 breaker draws), so the generator leaves at 60,965, the trace's setup
total.

**The shape at a frame is the session's.** `Surf::inc_time` redraws a wave's type each time its clock
wraps (every 325 frames). Its draws interleave with the particles', the wakes' and the ammo's. Replayed
from run1567's own `inc_time` draws, the types agree with run1564's packet on 224 of 1,205, which is
chance. The reset frames agree on all 3,294 frames. So the phase is reachable from the client's own
load, and the type at frame 3294 is not (4236a). All five large waves share their textures and
timings, as do all eight breakers. A type changes only the `.mot`'s shape.

*Coverage.* Diff-backed: the sections, the timelines, the class's data, the generator's census and
`Surf::init`'s output on the packet's shore. On one packet: the place's tolerance. *Not established:*
- ~~the client's own shore: `TerrainOut::sort_waterline_wcoords@00872f30`,
  `connect_waterline_regions@00867890` and `tcoord_is_surfline@00867470` over `WorldData`'s 0x1c-byte
  records (4236b)~~ ported by item 4239 (§3.27), the packet's six chains tcoord for tcoord;
- the draws before `Surf::init` on another map: the 360 and 713 are rejection sampling, value by value
  (4236c);
- the type at a frame (4236a); ~~the draw (`SurfWaveSection::draw@0089e360`), and its row on the still~~
  drawn by item 4239 (§3.27).

## 3.27 The surf drawn (item 4239)

**The shore, the client's own** (`client::surf::shore`). `sort_waterline_wcoords@00872f30` walks the
cells in row order. A cell with neither the half-land flag (`0x100`) nor a nonzero `land` has no surf
line. In any other, each of its 16 tiles that `tcoord_is_surfline@00867470` answers starts a chain, unless
the tile is already walked. A chain steps to the first orthogonal neighbour that is a surf line and not
yet walked, else to the last such diagonal one, and stops when there is none. Every cell a step enters is
marked done, so the outer walk never starts a chain there.

`tcoord_is_surfline` holds for an ocean tile (`land != 0` or `COAST` on a whole cell; on a half-land cell,
`is_tocean_slow@006b2400`, the tile's `TData` surface) with land on an orthogonal side. It answers that
land's sea region: the first region or `region2` above `0x40` among the nine cells around a whole land
cell, or a half-land cell's `region2` whatever it holds.

`connect_waterline_regions@00867890` joins two chains of one sea whose ends lie within a tile either way,
and starts again from the top after every join. The four ways are:
- first to last, the second's after the first;
- last to first;
- first to first, the second reversed before the first;
- last to last, the first reversed after the second.

The removal keeps the order. Then a chain turns when two of its first three steps have land on their left
(`land_left_of_vector@00867730`; its table, read off the PE at `0x00b698d0` and `0x00b69940`, gives NW
the spot itself). It empties when two of its last three steps do too. `sim::observe::TerrainScene` now
carries each cell's `region` and `region2` as the original numbers them, and each tile's `TData`.

On run1564's world at load (`the_shore_is_the_packet_s`), the six chains are the packet's, 200, 150, 167,
41, 212 and 172 tcoords. That is 942 of 942 in place on the first run, seas 65 to 70. Taking the first
diagonal for the last parts chains 2 and 4 whole.

**The meshes** (`client::surf::mesh`, read off the listing of `SurfWaveSection::draw@0089e360`; the
decompiler lost its floats). `Surf::draw@0089d6f0` rebuilds one `final_*` list per texture slot. Each
wave's sections draw in slot order through `SurfWave::draw@0089df10`, the waves before the breakers. A
wave with a negative clock is skipped. Its phase is `t = (time · 200 / 3 + graphic_dt) / (wavetime · 200
/ 3)`. The section's timeline is searched for the pair `pct[lo] < t ≤ pct[hi]`; past the last entry, `hi`
is frame 0 at 1.0. With `f = (pct[hi] − t) / (pct[hi] − pct[lo])`:
- the alpha is `(int)(α[hi] · (1 − f) + α[lo] · f)`, and a section below 1 is not drawn;
- each vertex is the two frames' `(u, v)` mixed the same way, laid at `u · x_axis + pos + v · y_axis`;
- `tex0` depends on the section's `world_coord_mapping`:
  - −1 (a model whose texcoords do not move): frame `lo`'s;
  - 0: the two frames' mixed;
  - above 0: the world point times 1/576 (`0x00b69428`) plus `surf_xoffset`/`surf_yoffset[m − 1]`, each
    `frame · world_tex*_speed` (−0.00083333 on one axis, read off the packet);
- `tex1` is always frame 0's;
- the colour is white at the alpha.

`SurfWave::draw`'s cache skips only rewrites that would be equal, so a full rebuild is equivalent.

**In register with the packet** (`the_meshes_are_the_packet_s`; `surf_packet.py` now prints
`on_screen_waves`, `on_screen_breakers` and `last_time`). The packet is game frame 3294 (`gamec` +0x550)
with `graphic_dt` 59. Its lists were rebuilt at `last_time` 218,666, which is frame 3280 at 0 ms, and
never since: the renderer drew no new surf for 14 frames. Each wave's clock is stepped back 14 frames to
the rebuild. Seven waves wrapped in between, and `inc_time` redrew the type of four of them. Those seven
take the type that lays their vertices where the lists have them. Then all 2,256 vertices of the seven
lists agree bit for bit: place, both texcoords, alpha and every face. Before the step back, no vertex
agreed. A texture scale one ulp off leaves `tex0` on 2,007.

**The clock.** `Surf::inc_time@008a1a00` steps every clock once a frame. One that reaches `wavetime`
restarts at −`stalltime`, with a type drawn on `internal_random` from its shape's row. The client lays
the surf at load with the generator at `DRAWS_BEFORE_SURF_1567` and steps it to the runner's frame. Its
generator is stepped by `inc_time` alone (4236a), so after a wave's first wrap its type is the client's.
On run1564's still (runner frame 3280, the lists' frame) the client's types agree with the packet's on
217 of 1,205, which is chance.

**The draw, off the card** (run1567, the pass after 3279, draws 163 to 169):
- blend `SRCALPHA`/`INVSRCALPHA`;
- stage 0 `MODULATE(TEXTURE, CURRENT)` on colour and alpha;
- stage 1 `SELECTARG2(TEXTURE, CURRENT)` on colour and `MODULATE(TEXTURE, CURRENT)` on alpha;
- wrap on both stages, alpha test always;
- `TL_FAKE_LIGHT` with vertex colour and no lighting.

So the colour is the texel and the alpha is texel × vertex × mask. The unlit branch raises the colour to
1.9 and multiplies it by the HDR 5. The card blends before the tone map, as the water does (§3.24). The
client draws each list as a patch kind of its own (`fs_surf`, `shaders/water.wgsl`), after the water. Each
list is drawn over a copy of the frame as the lists before it leave it: `T(T⁻¹(g) · (1 − a) + 5 · c^1.9 ·
a)`. Every wave and breaker is built; the original builds only those on a visible cell.

| `SANDY` of 772 on run1564's still (`RUN1564_3279_SURF_DRAWN`) | HDR (drawn) | LDR source over |
|---|---|---|
| surf off | 573 | 573 |
| the client's surf | **653** | 655 |
| with the packet's types | 684 | 676 |
| item 4225's CPU composite of the packet's own lists | — | 701 |

`OCEAN` moves on none, and the rest of the ground row neither. 84 `SANDY` tiles cross up and 4 cross
down. Up: tile (163, 201), theirs (97.1, 133.4, 140.3), the still's (58.0, 119.7, 142.3) → (76.3, 125.5,
144.4). Down: tile (189, 197), theirs (10.5, 102.4, 149.4), ours (14.0, 120.2, 164.7) → (37.0, 128.3,
168.3), a crest of ours where theirs is dark water. Level 0 alone (no mipmaps) reads 654 and 670. The
depth test off changes nothing. With the rows:
- the ground row 1,706 → **1,786**;
- texture `SANDY` 326 → 408;
- luma 1,805 → 1,851;
- the sRGB made-to-fail side 1,709 → 1,754, so the drawn row now leads it by 32 (4227a's three the other
  way).

*Coverage.* Diff-backed: the chains (942 of 942), the meshes (2,256 of 2,256 at the packet's types), the
card's states for draws 163 to 169. On the photograph alone: the rows. *Not established:*
- the type at a frame (4236a): 31 tiles lie between the client's types and the session's;
- the 17 between the GPU draw at the session's types (684) and the CPU composite (701), which samples at
  the nearest texel, interpolates the texcoords in screen space, and blends in LDR;
- the draws before `Surf::init` on another map (4236c), and so the phase anywhere but GreatLakes;
- the culling to visible cells, which moves only an overlap's order;
- the whitecaps (§3.30).

**The beach below the waterline (item 4294).** *Opus 5.5; the ledger: `docs/journal/2026-11-16-item-4294.md`.*
With the land lit (item 4292) the ground row's `SANDY` fell 653 → 645 of 772. That is nine tiles down and one up,
and none is the pale strip at the water's edge that the eye picked. All nine lie wholly under the lake, their
corners at −112 to −218. The one up, (204, 180), is at −21 to −46. Every one of the nine parts bluer than theirs.
In the original these corners are not lit by `light_vert`. `modify_ocean_floor@00873960` writes the floor's
colour plus a byte at `+0x55dc` (`873d5e`) into the land's colour buffer (`+0x410`), keeping the alpha, on each
corner whose alpha byte is under `0xdc`. That is `client::ground::land_alpha`'s −82.07. On run1564's packet that is 9,185
corners: 9,184 are a neutral grey, and `light_vert`'s colour holds on two. All 1,139 on the still's screen read
`floor_grey` at the still's ramp **plus 92 to 103** (`client::ground::tests::
the_land_s_deep_corners_are_the_floor_s_grey`, `RUN1564_DEEP_CORNERS`). Tile (200, 181) shows the gap: the packet
has 215 where ours has `light_vert`'s (147, 152, 191). A probe that drew those corners flat and white, the rest lit,
read `SANDY` 654 on the ground row and 700 on `RUN1564_3279_SURF`. That is a fit, not drawn.
*Coverage:* diff-backed: the grey on the packet's deep corners. On a reading: the writer and its `0xdc` gate. *Not
established:* ~~the byte's value and type~~ (item 4296, below); ~~the source of the ±6~~ (item 4296, below); the
frustum gate, which leaves corners off screen stale; ~~how `ENABLE_VERTEX_COLOR_DIFFUSE` takes a grey under the
land's own N·L~~ (item 4296, below).

**The deep corners drawn (item 4296).** *Opus 5.5; the ledger: `docs/journal/2026-11-16-item-4296.md`.*
- **The byte** is `OceanVars::trans_bright`, a `uchar`, **99** on run1564's packet. The listing at `873d5e` is
  `movb 0x55dc(%esi), %al` on the terrain pointer. The decompile's terrain offsets sit 0x40 past `TerrainData`'s
  type record (`tools/render/water_packet.py`), so `+0x55dc` is `TerrainData +0x559c`, `OceanVars +0x78`, and not
  `ocean_t_scale`. `OceanVars::registration@0084f260` registers it as a byte from 0 to 255. Each channel is
  `min(255, floor + 99)`: the listing adds and stores `0xff` at a sum of `0xff` or more.
- **The ±6 is the floor vertex, not the camera.** `CoordInfo::add_geometry@0084bef0` runs `modify_ocean_floor` for each
  visible cell carrying the ocean floor (`flags & 0x2000`) on every frame, and `TerrainOut::render@008558b0` lays
  `add_patch` after those calls. Within a cell, each floor vertex at a cell corner writes its own grey to the land
  corners of its quadrant (offsets 0 to ±2 tiles, `div_3_table` of the vertex's position over 64). So a deep corner
  takes the grey of its nearest cell corner. A corner two tiles from both takes the higher one, `4⌊(c + 2) / 4⌋` on
  each axis. Against the packet's own floor vertices (`run1564-water.txt`), that rule holds on 1,553 of the 1,618
  corners whose quadrant's floor vertex is drawn. Every tie whose two vertices differ went to the higher one. The 65
  others are one patch at 137 by vertices at 252. On the still's 1,139 on-screen corners, `client::ground::
  deep_grey` at the still's own ramp is the packet's on **1,139 of 1,139**. The corner's own ramp agrees on 274, at
  −7 to +4 (`RUN1564_DEEP_GREY`, in `the_land_s_deep_corners_are_the_floor_s_grey`).
- **The draw.** `ps_global.hlsl` takes the vertex diffuse into the stage (`do_texture_operation`), saturates it, and
  raises the stage to 1.45 before `diffuse + ambient`. So the grey is the stage's vertex colour at the corner's own
  N·L, exactly where `light_vert`'s was (`land_lit_deep`, `shaders/land.wgsl`). The client lays it on every lit land
  layer (the faded base and the transition patches, not the coral) whenever the screen's ramp moves (`World`'s ramp
  re-lay). It rides the patch's third attribute as `16 + 4 · grey + (nl + 1)`, which `vs_patch` takes apart
  (`ground::deep_light`). It is drawn with `land_light` on, behind `World::deep_corners`.
- **The score** (`the_deep_corners_on_the_still`, `RUN1564_DEEP_STILL`): the ground row's `SANDY` **645 → 650** of
  772, with 6 tiles up and 1 down. Up: (186, 170), theirs (73, 131, 148), off (49, 120, 150) → on (50, 121, 149). Down:
  (182, 204), theirs (64, 122, 138), off (49, 126, 150) → on (47, 123, 147). `RUN1564_3279_SURF` 681 → **688**,
  `RUN1564_3279_SURF_DRAWN` 553/645/678 → 552/650/680, luma 1,843 → 1,845, texture `SANDY` 428 → 439 with `OCEAN`
  239 → 234. The sRGB made-to-fail side moves 1,777 → 1,786 and now leads the drawn row by three (4296b). The brief's
  bars, 653 and 702, are not reached. The grey is exact, and the nine deep tiles still read far under theirs in red:
  (200, 181) is (71, 134, 156) theirs and (48, 126, 147) ours. Another 88 `SANDY` tiles move more than 3 in red
  without crossing. Most are shallower tiles, a mix of deep and lit corners, that darken by up to 14. Only (182, 204)
  crosses down. What holds the rest is not the vertex colour (4296a).

*Coverage:* diff-backed: the grey per deep corner, 1,139 of 1,139 on the still's screen; the quadrant rule against
the packet's floor vertices. On a reading: the byte's name and type, the per-cell call, the stage's power. *Not
established:* the 65 corners at 137 (off screen or stale; 4294b); the branch for a cell with no floor mesh (a
5 × 5 per-corner ramp, its gate one over `0xdc`, with scaled coordinates that read as a slip, never seen on run1564); ~~what
holds the nine deep tiles under theirs~~ (4296a; item 4310, below).

**The faded land in HDR (item 4310).** *Opus 5.5; the ledger: `docs/journal/2026-11-17-item-4310.md`.* On the
nine tiles every input is the packet's: the water's alpha at each lattice point, its colour within a byte, the land's
fade alpha and the deep grey (`9e` 158, `f7` 247 at (186, 170)). So the gap was the blend. `base_terrain_rs` blends
source alpha over on the card's HDR target, before `ps_tonemap.hlsl`, and under the land is the clear colour, black
(§3.16). The pixel is `T(L · a)`. Ours blended the tone-mapped `T(L)` at `a`, giving `T(L) · a`, and the curve is concave
from 0, so ours read darker. `fs_faded` writes `T(L · a)` opaque on a land texture's faded base layer, keyed
`client::world::LAND_FADE_ALPHA` (`World::faded_hdr`; off is the made-to-fail side). The score
(`the_faded_land_in_hdr`, `RUN1564_FADED_HDR`): the ground row's `SANDY` **649 → 663**, with 14 up and none down, and all
nine deep tiles agree. (200, 181) is theirs (71, 134, 156), off (48, 126, 147) → on (56, 134, 148).
`RUN1564_3279_SURF` 688 → **708**, the surf drawn 649 → 663 (typed 680 → 689), luma 1,855 → 1,868. Texture `SANDY` falls
442 → 435 and `OCEAN` rises 243 → 245. The sRGB made-to-fail side falls 1,802 → 1,768 and trails the drawn row by 30,
so 4296b is answered. run1559b and run1570 hold.

*Coverage:* diff-backed: the nine tiles' inputs, against the packet. On a reading: the HDR target and the black clear (§3.16).
*Not established:* ~~the transition patches and the coral over the faded land still blend in LDR (4310a)~~ (item
4327, below: drawn, and not the red); the red still reads under theirs, by 6 to 24 on the nine.

**The patches over the faded land in HDR (item 4327).** *Opus 5.5; the ledger: `docs/journal/2026-11-17-item-4327.md`.*
On run1567's card pass after 3279, every land draw blends `SRCALPHA`/`INVSRCALPHA` (5, 6) on one target: the faded base
(draws 0–35), the transition patches (37–120), the sand and coral pairs (121–130) and the coral layer (131). Only the
floor (36) is opaque (`ONE`, `ZERO`). Ours used the same factors, but on the tone-mapped frame. The client now has the
card's composition behind `World::land_hdr`. The frame so far is taken back through the curve onto an `Rgba16Float`
target (`fs_untone`). The world's one run of faded land, floor, transition patches and coral is drawn there with the
target's own blend on the lit values (`fs_*_hdr`). Then it is toned back (`fs_retone`). A second switch,
`World::coral_lit`, lays the coral layer on the faded sand's own light and deep grey, since 131 is the sand layer's
stream (§3.18). On run1564's still (`the_patches_over_the_faded_land_in_hdr`, `RUN1564_LAND_HDR`), `SANDY` reads 663
with both off (drawn), 661 with the HDR blend, 661 with the coral lit, and 662 with both. With both, `RUN1564_3279_SURF`
falls 708 → 703. The HDR blend lifts red by 2 to 5 on the nine, but it lifts green and blue more, because the coral's
cyan gains too. At (200, 181), theirs is (71, 134, 156), off (56, 134, 148), HDR (58, 142, 160). Both switches stay
off; the arms are the journal's. *Coverage:* diff-backed: the card's blend on draws 0–131 (one take). On a
reading: that 131 carries the sand's vertex colours (§3.18). *Not established:* the nine's red; not the blend (4310, 4327a), the
water's lit red, the coral's alpha, the sand's filter (4329), the grab's match or the bloom (4330).

## 3.28 The city's buildings against the photograph's colour (item 4245)

**The first act, and its stop.** The pass saw run1559b's city grey and cold where the photograph's is lit
sandstone, and booked `RUN1559B_3279_COLOUR_STILL` (17 of 33) and `RUN1559B_3279_LUMA` (20 of 33) as the score.
Both rows score the same 33 objects: 31 figures and the two buildings' sprites. **The sixteen that part on
the still are all figures. Both buildings pass**, so neither row moves for a change to the buildings. That is
the item's stop condition, and it stops there. `Colours::rgb_means` (new) gives each object's mean colour over
its held pixels, ours then the photograph's, and `the_rows_on_the_client_s_still` prints it:

| object | piece | ours (r, g, b) Y | the photograph's (r, g, b) Y |
|---|---|---|---|
| 0/2000, building | 57144 | (104, 93, 75) 94.2 | (115, 102, 66) 101.9 — in, 23,196 of 36,670 agree |
| 0/2001, building | 56503 | (96, 88, 75) 89.0 | (109, 99, 62) 97.8 — in, 2,694 of 4,610 agree |
| 0/5 | 10912 | (113, 44, 34) 63.4 | (97, 46, 30) 59.5 |
| 0/9 | 10912 | (155, 46, 43) 78.2 | (182, 53, 37) 89.5 |
| 0/6 | 4576 | (148, 76, 57) 95.4 | (135, 76, 42) 90.1 |
| 0/7 | 10912 | (154, 40, 38) 74.1 | (130, 39, 29) 65.6 |
| 0/0 | 377 | (91, 62, 42) 68.8 | (65, 58, 28) 57.0 |
| 1/26, the general | 13680 | (129, 98, 69) 104.5 | (171, 159, 112) 157.4 |
| 1/23 | 60 | (81, 80, 76) 80.0 | (72, 79, 58) 74.4 |
| 1/32 | 60 | (100, 94, 82) 94.5 | (71, 77, 58) 73.1 |
| 1/40, a tank | 196 | (71, 71, 37) 67.1 | (124, 111, 56) 109.1 |
| 1/38 | 60 | (84, 85, 80) 84.3 | (139, 119, 76) 120.2 — 36 held |
| 1/34 | 60 | (84, 83, 79) 82.7 | (71, 76, 59) 72.5 |
| 1/22 | 60 | (86, 85, 80) 84.9 | (76, 86, 64) 80.7 |
| 1/37 | 60 | (51, 52, 43) 50.9 | (63, 64, 38) 61.0 |
| 1/33 | 60 | (77, 76, 72) 76.0 | (69, 74, 58) 71.1 |
| 1/15, a tank | 196 | (75, 74, 40) 70.9 | (73, 80, 33) 72.8 |
| 1/16, a tank | 196 | (79, 79, 43) 75.0 | (136, 118, 60) 116.9 |

What most of the sixteen share is a blue the photograph lacks. Player 1's parted figures on piece 60 read
near-neutral, b ≈ r − 5 (1/32 r − 18), where the photograph's read b ≈ r − 11 to r − 14. Player 0's read
redder than theirs in four of five. Two tanks (1/40, 1/16) and the general read 0.57 to 0.66 of the photograph's luminance.

**What the eye sees on the buildings** (`~/ron-data/lab-experiments/2026-11-15-item-4245/pair-buildings.png`)
is the same direction as the riflemen's. Ours are paler and greyer, theirs warmer: on 0/2000, the blue channel
is 0.72 of the red in ours and 0.57 in theirs, and the luminance 0.92 of theirs. The colour reader's 0.05 in
chromaticity holds that shift for most of a building's pixels, so no row counts it (4245a).

**Not the photograph's softness.** FXAA (4168b) blends across an edge. A building's mean is taken over 38,779
held pixels, mostly interior, and a shift in the blue channel throughout is not an edge's. *Not established
by a measurement:* an interior-only mean, eroded from the footprint, was not taken.

**The warmth row (item 4286).** `Colours::warmth` is the distance between the chromaticities of our mean
colour and the photograph's over an object's held pixels; `WARMTH`, 0.01, is its bound, committed before
the count. It is a fifth of the colour reader's per-pixel 0.05, because a mean over thousands of pixels
averages away the noise that tolerance absorbs, and 2.4 times the plain grass's own mean agreement on the
same still (0.0042, the 4284a table). On the client's still (before, plain) `RUN1559B_3279_BUILDINGS_WARMTH`
is **0 of 2**: 0/2000 0.0293, 0/2001 0.0423. Over all 33 objects `RUN1559B_3279_WARMTH_STILL` is 1 of 33
(0/2, 0.0044), so the reader can pass; the next is 0.0216. Of the 33, 29 read bluer than the photograph's
(b/r higher, by the printed means): the cast is shared.

**The sprite's own light, and the tileset's tint (item 4286).** Not the frame's: the sprite's. On run1566b's card
trace (the pass after 3279) each building's sprite is two `_NONQUAD` draws with `TL_FAKE_LIGHT` and no `LIGHTING`
(asserted in `the_device_state_at_each_figure`). The first lays the texels at alpha 248 opaque, `MODULATE4X(TEXTURE,
CURRENT)`, alpha test equal to 248; the second lays every other texel `SELECTARG1(TEXTURE)`, blended `SRCALPHA` /
`INVSRCALPHA`, alpha test not equal to 248. `ps_global.hlsl` takes both through the fake light, the saturated stage
to 1.9 times the HDR 5, then the tone map (`render::silhouette::fake_light`, as the trees, roads and particles). The
client drew the raw texel, opaque. And the texel is tinted at load. `TileSet::load_tileset@0087b020` copies the
tileset's tint into `GraphicPieces::tint_color`; `init_build_data@008f2f20` writes it as the piece's `TintColor`
(string 208); `SpriteMethod::load@0091cce0` hands it to `SpritePacket::set_sprite@009171c0`, which calls
`ImageIO::set_tint` before the load, and `ImageIO::process@00511bb0` tints each row (§3.21's `paddusb`). The trees
take it the same way (§3.23). `graphic_pieces->tint_color` (pointer at `0x00c06214`, +3924) reads (18, 18, 0) on
run1559b's, run1564's and run1570's packets.

`World::sprite_image` now tints each sprite at load and maps it through the fake light (`fake_light_sprite`), so the
painter and `client::gpu` draw it alike; `fs_sprite` blends a texel by its alpha, 248 opaque. The sprite's alpha
classes, on `village_6t.tga`: 88,934 at 255 (the body, mean (130, 118, 98)), 2,573 at 145 (black, its shadow), 1,486
at 248 (grey). The shadow was drawn opaque black, the hard wedges 4245b saw.

| step | 0/2000 ours, warmth | 0/2001 ours, warmth |
|---|---|---|
| base | (105, 93, 75) Y 94.8, 0.0293 | (97, 89, 75) Y 89.5, 0.0423 |
| the fake light | (101, 89, 67) Y 90.0, 0.0203 | (88, 78, 63) Y 79.6, 0.0312 |
| and the shadow blended | (103, 90, 69) Y 91.7, 0.0206 | (90, 80, 64) Y 81.4, 0.0295 |
| and the tint | **(118, 106, 69) Y 105.4, 0.0043** | **(108, 99, 64) Y 98.2, 0.0051** |
| the photograph | (115, 102, 66) Y 101.9 | (109, 99, 62) Y 97.8 |

**`RUN1559B_3279_BUILDINGS_WARMTH` 0 → 2 of 2**; over the 33, 1 → 3. The colour row on the still 17 → 18 (0/9).
The frame's white moves with the brighter city, so the rest move by one or two (the constants' comments). Two named
falls: the painter's luma rows, 20 → 19 and the lit candidate 23 → 22, because the painter takes no frame white
and so reads 0/2000 at 1.23 of the photograph's luminance, where the still reads 1.03; and the plume and flame rows,
whose reader classes the photograph's pixel against our fires-off scene, so the brighter buildings move its base
(run1559b's plume 11,373 of 19,888 → 10,936 of 21,021). On the still the traced row holds at 32. 0/6 crosses up and
0/2001 down, 0.590 → 0.436: our side is read by colour against the ring, and the warmed derrick now matches its
ring (4286a).

*Coverage.* Diff-backed: the sprite's draw state on the card (`the_device_state_at_each_figure`); the tint's value
on three packets (a probe, not a test). On a reading: the tint's path from the tileset to the sprite's rows, and the
shader's branch. On the photograph alone: the tables and the warmth row. *Not established:*
- ~~whether the cold cast is the frame's~~: the sprite's own light and the tileset's tint (item 4286, above);
- ~~a row that counts a building's warmth (4245a)~~: `RUN1559B_3279_BUILDINGS_WARMTH`, 2 of 2;
- ~~the 248 texels' vertex colour (4286b)~~: the owner's `TeamColor::get_build`, by a reading (item 4438, §5.3,
  "The buildings' team colour");
- the shadow blended over the frame after the tone map, where the original blends it in HDR.

## 3.29 The national borders (item 4306)

**How it was established.** run1564's photograph (§3.3, rung 4) carries a lavender band along its east edge;
the client drew none. The first act projected the band's pixels onto the simulation's own grid
(`ground_why`'s tile of each pixel, `Sim::observe_territory` at frame 3279). The band lies on the sim's cells:
its points fall on tiles (203, 180), (204, 182–183), (205, 184) and (208, 184), which trace player 1's edge
around cells (50, 44) and (51, 45) — the row 44/45 edge, the west side of (51, 45), then its south edge at tile
y 184 — rounded at the corner. The territory there is the same from frame 3280 to 3400. Then one reading
of the decompile (Opus 5.5, a reader of this item), the constants read from the executable.

**The edges** (`Border::sort_regular@00880960`). Each cell of a land region compares its owner (`WData.who`,
masked to the leaders the viewer `LeaderData::can_see_borders@006d5f60`) with its north and east neighbours:
`.rdata`'s `dx` (0, 1, 0, −1), `dy` (−1, 0, 1, 0), `corner_xoffset` (0, 1, 1, 0) and `corner_yoffset` (0, 0, 1,
1), so the edge runs from corner `k` to `k + 1`. No edge is made where either cell is ocean
(`WorldData::is_ocean@006b4830`'s rule: not `HALFLAND`, `land` 1 or 2), where the owners agree, or between two
leaders allied both ways. `Border::walk_regular_strips@0087fbb0` chains the edges corner to corner, and
`Border::generate_strip@0087f8c0` drops each corner a straight run passes through (unless the height steps by
`max_height_diff` 100 or more), appending the first corner again on a closed loop.

**The curve** (`Spline::calc_spline@00912f00`, `generate_bspline@00911820`, `clamp_knots@00910be0`,
`calc_bspline_basis@009116e0`). `BorderSpline::BorderSpline@008830b0` sets `type` 3, `degree` 3, `depth` 256
and `max_control_depth_ratio` 3.5. The curve is a B-spline of degree `min(3, n − 1)` on clamped uniform
knots through `n` corners at `768 ×` their cell coordinates, sampled `min(256, ⌊3.5 n⌋) + 1` times evenly in
its parameter. A closed loop is not periodic: its seam is a corner.

**The band** (`Spline::build_normals@00911f60`, `Spline::make_2d_strip@00912fe0`). Each segment's normal is
its heading turned a right angle on the ground, a sample's the normalised sum of its two segments'. The strip
runs 48 units (`breadth` 0.25 of a 192-unit tile) to each side of the curve. Each half carries one owner's
`TeamColor::get_border@008c2980` colour through `Borders::make_texture@00882530`'s 16 × 16 texture, the
half of an owner nobody can see transparent (`BorderSplineRender::map_texture@00882990`). The colours are
`TEAM_COLOR_BORDER_*` (`TeamColors::init@008c3100`), the executable's bytes: red, blue (0, 0, 255), pink
(188, 0, 250), green, yellow, cyan, white, orange (255, 128, 0); run1559b's packet holds the first two.
`BorderSplineRender::init_border_render@00882b90` gives each vertex alpha 64 (`border_alpha`), or 31
(`ocean_end_alpha`) at an end beside the water or the map's edge and over a tile whose `mask & 3` is 2.
`Scene::init_render_states@008ba450`: source alpha over the frame, alpha test greater than 0, no depth test
or write; `Borders::process_all@00882490` draws after the terrain and the roads, before the shadows and the
mountains.

**What was built** (`client::borders`, `World::border_meshes`). The edges, the chains, the curve and the band
as above, each player's halves one patch mesh of a 1 × 1 texture in its colour, the vertex alpha through a
256-texel ramp; laid after the roads and before the first mountain layer, again when the frame moves.
`World::borders` turns it off, `World::borders_shift` reads the owner grid elsewhere.

**Which half is whose.** With the owner's half on the side of its own cells, the row reads 81 of 1,440.
With it on the far side of the curve, 225. On the lower arm the photograph's band lies just south of tile
y 184, outside player 1's cells, so the draw takes the far side. The reader's convention ("`who` on `+N`")
was stated in y-up axes and the cells are y-down; this is the photograph's word on it, not a second reading.

**The row** (`RUN1564_3279_BORDER`, by colour until "The row by value"). On run1564's photograph at frame 3279, the
pixels within a cell of an owner's edge (157,622); a border's pixel is bluer than the mean of red and green, red
within 2 of green and above 110. `(both, theirs, ours)`:

| draw | both | theirs | ours |
|---|---|---|---|
| none (the mint) | 0 | 1,440 | 0 |
| drawn | **225** | 1,440 | 615 |
| made-to-fail: the owner grid one cell east | 0 | 1,440 | 0 |

**Diff-backed and read.** The owner grid is the simulation's, which the dumps back. That the band lies on the
sim's cells is the photograph's. The curve, the width, the colours' source, the alphas and the render state are
one reading, and no row checks them one by one. The colours' bytes are the executable's.

**The arm is a morph (item 4356).** run1564's packet (frame 3294) holds the cells as ours do: (50, 45) and
(49, 44) read `flags` 0, `land` 1, region 69 (the lake), `who` −1; (50, 44) and (51, 45) carry
`HALFLAND`, `who` 1. So the cells are not misread. The packet's heap also holds the drawn strips (`MiscAccess::borders`,
`0003:0540`, VA `0xC0621C`). Region 1's `Border` has two `normal_border_renders`, both on the west of the
map, and five `morph_renders`. The east band is morph 1, whose `to` strip is `(60, 45) … (57, 45), (57, 46) …
(51, 46), (51, 45)`, and whose `from` strip is the border before row 45 was taken: `(51, 45) … (57, 45), (57,
44) … (60, 43)`. A morph's strips come from `Border::sort_clump_list@00880280`. That function walks all four
sides of each changed cell against `BordersData.last_who`, and it has no ocean test, so it makes the edge
`(51, 46)–(51, 45)` that `sort_regular` does not. While a morph plays, `Borders::check_border_blocked@00882370`
clears the regular edges under its `blocked` bits, so no regular strip lies there. `BorderMorphRender::inc_morph@00880e50`
runs `grow_length` 10, `move_length` 25 and `grow_length` 10 again in `Game::graphic_tick` (`+0x844`): width
×(0.75 + 0.45 t) and alpha from `+0x15e` (64) to `+0x15f` (143) while it grows, then the reverse. On one side
of the band the alpha is `+0x15c` (31). It ends after 45 ticks. When a morph's `flip & 4` is set, the end
raises `need_rebuild`, and `sort_regular` lays the border again. The packet's `graphic_tick` is 177, and morph 1
started at 134, so the photograph caught it 43 of 45 ticks in, as it shrinks (width ×0.84, alpha about 80).
The sim gave row 45's cells (51 to 56) to player 1 at frame **2427** (`Sim::observe_territory`, the client's
walk). At play speed the morph ends about 45 frames later. Under the capture's `!ffwd 4`, the graphic tick
moves about once every 20 frames, so the morph was still on screen 867 frames later. run1559b (tick 169) and
run1612 (tick 172) hold the same morph. run1570 (frame 3331, tick 178) holds none there and has
`need_rebuild` 1: a rebuild is pending. So the photograph's whole east band, both arms, is a morph that the
capture's pace kept on screen. Our regular strips are the original's settled state by the reading, and no
packet on disk holds that settled state for this border. The probes are under
`~/ron-data/lab-experiments/2026-11-17-item-4356/`.

**The settled band (item 4358).** run1665 is run1564's take with `3194 !ffwd 0` staged: `ConsoleWin::run_cmd@007d6a70`
sets `fast_forward_frame` to n × 900, so the blanket `37 !ffwd 4` ends there. From then on `Game::loop_render@005917e0`
draws every frame, not every sixteenth. Its packet (frame 3294) reads `graphic_tick` 253 (run1564's 177). No morph is in
the east, and `need_rebuild` is 0. The east band is `normal_border_renders[2]`, a regular strip of 30 vertices, `who` 1,
`whom` 1. The photograph shows one straight lavender band where run1564's showed a "<". The grab is sRGB, 1920 × 1080,
and it registers on run1564's cut at (0, 0): the mean absolute difference is 0.8 over the HUD and 0.4 over the rock
and sand.
- **The geometry agrees.** Our band's vertices fall within 0.5 units of the packet's in x and y. Their z is the
  packet's plus 6 to 7, which is `BORDER_LIFT`. The curve's sample 7 is (56.625, 45.50) cells on both sides.
- **The width is a texture's two rows.** The packet's texture coordinates read `u` 2.00 → 2.93 texels, inside the
  owner's two columns. `v` reads 4 texels on each pair's first vertex, on the owner's side, and 2 on the far one.
  `Borders::make_texture@00882530` fills even row 2m with leader m's colour, transparent in m's own two columns. It
  fills odd rows with each column's own leader's colour. So the band runs from the owner's edge, between two opaque
  rows, through an opaque row's centre a quarter across, to a row transparent in the owner's columns three quarters
  across. The far edge lies between that row and an opaque one.
- **The profile (`LONE_PROFILE`).** Filtered linearly, the band's alpha across its width is 1, 1, 0 and ½ at those
  four places, times the vertex alpha. The photograph's columns show it: strong over the owner's cells, a ramp, then
  a faint rim at the far edge. That rim is the linear filter's mark; a point sampler would leave a flat half.
- **Which side.** The owner's edge lies on its own cells. The far-side half that "Which half is whose" chose above
  was fit to the morph.
- **The row** (`RUN1665_3279_BORDER`, the same reader on run1665's photograph; theirs 262):

| draw | both | theirs | ours |
|---|---|---|---|
| none (the mint) | 0 | 262 | 0 |
| 4306's half, far side | 7 | 262 | 568 |
| `LONE_PROFILE`, owner's side | **59** | 262 | 384 |
| made-to-fail: the owner grid one cell east | 0 | 262 | 0 |

On run1564's photograph, the morph, the same change reads 222 → 43 of 1,440 (a named fall).

**The band's heights (item 4376).** 4358's vertex check read v0 to v15, all off screen. The band in view is v22 to
v29, and the packet's strip, projected through run1665's camera (orthographic, `w` 10429.4), lands on the
photograph's edges to half a pixel. At x 1860 the owner's edge is at y 490.5 and the far edge at 504.0, and the
photograph's band runs from 490 to about 504.5. At x 1890 they are 502.2 and 515.7, and the photograph reads 502
and 514 to 515. Ours sat 2.5 to 3 px north because the strip is only the curve's samples: v28 at x 51.0 cells, z −57,
and v26 at x 52.2, z 17, with the chord between and the depth test off. Ours resampled every 96 units onto the
ground's own heights and lifted them 6. The shore rises convexly from the lake, so at x 51.6 ours stood about 17
units above the chord, and at x 51.84 about 14. One unit of z is 0.1925 px up the screen. Now the band is the
samples, at the ground's height at each sample's two edges, linear across, with no lift, in a `PatchKind::Border`
pass whose depth compare is `Always`.

The end's alpha is `init_border_render@00882b90`'s:
- The first pair takes `param_5` (31) when `flags & 2` is set; the packet's v0 reads `0x1f`.
- Vertices 2 to n − 3 take the tile mask's rule.
- The last pair is written at the colour list's length, `max(verts, the list's old length)`, and a render is reused
  across rebuilds. The east strip has 30 vertices and 100 colours, so its fade lands past the strip, and v28 and v29
  keep `0x40`.

So only our first pair fades, and our chain's first sample is the packet's v0, (60, 45). A level inside the width
takes its alpha linear between the two edges', as the one quad does. `RUN1665_3279_BORDER` 59 → **155** of 262, ours
384 → 387; `RUN1564_3279_BORDER` 43 → 48. At x 1860 the band's blue excess over the bare still is theirs 67, 69,
61, 28, 14, rim 30, against ours 74, 73, 60, 28, 15, rim 30.

**The band's colour (item 4379).** run1567's card pass after 3279 holds the border's two draws, 135 (`0x00880d51`, the
morph) and 136 (`0x00882838`, `BorderSplineRender`): `SRCALPHA`/`INVSRCALPHA`, stage 0 `MODULATE(TEXTURE, CURRENT)`,
`ALPHA_TEST VERTEX_COLOR_DIFFUSE TL_FAKE_LIGHT`, no `NO_HDR`. So `ps_global.hlsl` takes the owner's texel (the packet's
vertex is white) to `5 · c^1.9` and the blend runs on the HDR target before the tone map, as the surf's (§3.27). The
client blends each run of border patches so over a copy of the frame, `T(T⁻¹(d) · (1 − a) + L · a)` on the band's own
pixels (`fs_border_over`, `Gpu::draw_split`; a whole-frame pass on the HDR target cost 7 ms of p99 on the clock), laid
before the water as 135 and 136 precede its 162; `World::border_hdr` off is 4376's draw. At run1665's x 1860, row 491, theirs (174, 164, 167), 4376's
(147, 139, 148), now (169, 159, 160). The colour reader fell 155 → 138 of 262, as theirs' core fails `b > (r + g) / 2`
(4379c, closed by the row by value below). The value diff and the run1564 pins it moves are
`docs/journal/2026-11-18-item-4379.md`. *Coverage:* diff-backed, the draws' state on one take's card; on a reading, the
shader's branch.

**The row by value (item 4385).** The footprint is our strip's geometry: each pixel whose centre lies in a triangle of
`World::border_meshes`, projected through the still's `to_screen_matrix` as `vs_patch` does, where the alpha,
perspective-correct, passes the card's alpha test (> 4, draws 135 and 136). It is 1,466 pixels on both photographs at
x 1798 to 1919, y 472 to 526, and the HUD's four rectangles (`borders::tests::HUD`, 4376b) take none of it. A pixel
counts when `|Δr| + |Δg| + |Δb| ≤ 30` (`NEAR`). `RUN1665_3279_BORDER`: bare 456, HDR **1,425**, moved 456, LDR 655, of
1,466; with theirs read 3 px south, once, 493. `RUN1665_3279_BORDER_ERROR` on it: HDR **10.7**, LDR 35.4, bare and moved
52.9. `RUN1564_3279_BORDER` (the morph's photograph): bare 689, HDR 502, LDR 194, as ours draws no morph.

**What is not established.**
- Draw 136 compiles `TEX0_NOT_BOUND`, under which the band would be its white vertex (4379a). Ours' edge is
  stair-stepped where theirs' is soft; FXAA is one candidate (4379b).
- ~~**The "<"'s upper arm** (parked 4306a).~~ The cells and the rule agree with the packet. The arm is morph 1's
  `to` strip, above (item 4356).
- ~~Ours lies a few pixels off theirs along the lower arm.~~ The settled band is named above (item 4358). What is
  left is bounded. Theirs lies 2.5 to 3 px south of ours along the whole strip: the start, the strong part and the
  rim move alike, at x 1830, 1860 and 1890. That is about a quarter of the band, with x, y and z agreeing to the
  units above. Parked 4358a. ~~That shift.~~ It is the chord between the curve's samples ("The band's heights",
  item 4376).
- ~~**The band's colour.** At the same blue excess, theirs is about (27, 25, 19) lighter than ours: (174, 164, 167)
  against (147, 139, 148) at x 1860. Parked 4376a.~~ It is the card's HDR blend through `TL_FAKE_LIGHT` ("The band's
  colour", item 4379). ~~Of the row's theirs, 66 are the HUD (4376b).~~ Off the footprint ("The row by value").
- The last pair's alpha depends on the colour list a reused render keeps, so a fresh render (list as long as the
  strip) fades its last pair too. Ours never does.
- The owner's edge falls between row 2m+1 and row 2m+2, so it carries leader m+1's colour at ½. Near the strip's
  start, `u` below 2.5 texels blends the column before. Neither is drawn. A chain between two players keeps two flat
  halves, each now on its own side; no photograph holds one.
- The morph itself (`BorderMorphRender`, `make_interp_spline@008811e0`) is not drawn. A border change shows
  for 45 graphic ticks, so at play speed it lasts about 1.5 s.
- ~~`BORDER_LIFT` (6 units) is ours.~~ Gone: the border pass's depth test is off, as the original's is (item 4376).
- The leader's colour slot (`team_colors.list[leader +0x6928]`) is taken as the leader's index; alliances
  and `can_see_borders` are not applied (no allied pair and a full reveal on run1564); the diplomatic-colours
  preference and the border's morph (`BorderMorphRender`) are not drawn.

## 3.30 The whitecaps (item 4338)

*Opus 5.5; the ledger: `docs/journal/2026-11-17-item-4338.md`.* The whitecaps are the surf's big foam, lists 7 and 8
(journal 4335). On run1564's still, the south-east band (x 1150–1500, y 400–520) read ours' luma q90/q99 117/146
against theirs' 152/200.

**The row** (`RUN1564_3279_FOAM`, `the_whitecaps_on_the_still`). Each `OCEAN` and `SANDY` tile gets the share of its
ground pixels whose luminance is at least 150. A tile is scored where either side's share reaches 0.05, and agrees
within 0.05. Minted on item 4239's draw at `OCEAN` 0 of 8 and `SANDY` 198 of 360 (167 of 345 with the surf off).

**Our α against the model, per pixel.** The still's α is read back as `(T⁻¹(on) − T⁻¹(off)) / (5 − T⁻¹(off))` on
red. It is set against a CPU raster of the still's own lists (dumped by the test) that takes texel × mask × vertex α
/ 255, composited per triangle, at our own sampling. The fit was r 0.892, ours at 0.61 of the model. Split by
overlap:
- where each list covers a pixel once, r 1.000, at 0.851;
- where a list overlaps itself, r 0.803 against the composite and **0.997 against each list's last triangle
  alone**.

Every fragment of a list read the one copy of the frame taken before it (§3.27), so overlapping triangles overwrote
each other where the card's blend compounds them. The texel, the mask and the vertex α do not part.

**Built.** `World::surf_hdr` (on) draws the surf's run of lists on item 4327's HDR target (`fs_surf_hdr`, the
target's own source-alpha blend), as the card's draws 163–169 blend. Stage 0 is point on every filter (`surf`
sampler), the card's states. The fit becomes r 0.999 at a constant 0.853. Arms (copy, then HDR):
- the band: q90/q99 117.0/146.6 → 120.7/149.1, then 120.6/153.1 with the point sampler; pixels ≥ 150 291 → 566,
  theirs 4,466;
- the foam row `SANDY` 198 of 360 → 215 of 373;
- **the ground still's `SANDY` 663 → 717 of 772**, the row 1,798 → 1,852 of 1,920;
- texture `SANDY` 435 → 520, `OCEAN` holds at 245 of 437.

**The readback's white** (item 4342). The shown frame is the toned frame scaled by the expose pass's white
(`expose.rs`, the frame's own mean), so α is read as `(T⁻¹(on / w_on) − T⁻¹(off / w_off)) / (5 − T⁻¹(off / w_off))`.
Each still carries its own white. Two probes of `fs_surf_hdr` on the still settle it:
- the surf opaque at an HDR value of 1.0 shows red 90 against `T(1)` = 99.9, so `w_off` is 0.892;
- untouched pixels read on/off 0.9942 on the drawn still.

The surf at a constant α of 0.1 then reads back 0.1887 against 0.1900 where each list covers a pixel once, and
0.3432 against 0.3439 where each covers it twice. Our draw sits at **0.995 of the model of our lists** (median 0.994,
r 0.999), against 0.853 without the white. ~~The constant 0.853 (4338a)~~ was the readback's, not the draw's.

*Coverage.* On a reading: the card's blend and filters on draws 163–169 (one take, run1567). Against our own draw:
the overlap, r 0.997, and the draw's scale, 0.995 with the white (4342). Not diff-backed: every row is the
photograph's. *Not established:* theirs' broad strokes far out, where ours shows fine speckle (4338b; no draw on the
card pass puts them there by its texture and the packet's geometry, item 4353, below). Lists 7 and 8
do not part in the band (journal 4342). ~~The fish (4308a) were not reached.~~ Drawn under the water (item 4344,
below); where ours stand (4308c) and their light are not.

**The fish under the water** (item 4344). `Scene::render@008b3270` runs `pop_all_zoomed_in(1)` (every figure, then
the trees) and `draw_ammo` before `TerrainOut::render_water` and `Surf::draw`; on run1567's card the trees are 148–154,
the fish 155–160 and the churn 161, then the water 162 and the surf 163–169, and nothing of the world after.
`World::objects_under_water` (on) draws the frame pass, the patches after the water (the mountains) and every object
before the water and the surf's lists, which take a copy holding them; the water's LessEqual test, no depth write,
leaves what stands above it. The row `RUN1564_3279_FISH` (`the_fish_under_the_water`): ours are the pixels the herd's
three pieces move; theirs the dark pixels (green under 0.62 of blue) of the box x 1010–1120, y 130–192, 304 of them
and none in two fish-free boxes. **Ours dark 0 of 904 → 393 of 889**, mean (134, 137, 145) → (51, 98, 155) against
theirs' (24, 87, 151); theirs covered 0 of 304 on both, since ours stand at x 1163–1221, y 179–268. The border band
falls 224 → 222 and the texture's `OCEAN` 245 → 244, the water now over what it covers. *Not established:* ~~the
fish's light~~ (item 4345, below); ~~where the herd's fish stand (4308c)~~ (item 4348, below); the churn (4308d); `draw_particles(0)` before
the water, ours after.

**The fish's light** (item 4345). Draws 155–160 carry `ENABLE_LIGHTING`, stage 0 `BLENDTA(TEX, TF)` at tfactor
(255, 255, 255), stage 1 `MODULATE(CURRENT, DIFFUSE)`, material ambient (0.3348, 0.3995, 0.4157), diffuse 2.5, light
diffuse 1 at (−0.707, 0, −0.707), scene ambient (0.6, 0.716, 0.745), no specular: the units' material that
`render::silhouette::lit_pipeline` reads (item 4114; ambient `UNIT_AMBIENT · UNIT_AMBIENT_I`). `fishherd.tga` is opaque
on every texel, so the tfactor does not show. At the flat N·L the lit branch barely moves the texel (150 → (150, 160,
163)); under our water, a fit over our 889 fish pixels (r 0.99) keeps 0.49 of the fish's red, 0.36 of its green and
0.24 of its blue, which puts theirs' fish at about (80, 107, 129) before the water against our unlit (135, 139, 146).
That is the lit branch at an N·L near 0.2. The herd's corners, at their stored normals (item 4122) against −`cur_dir`,
sit at a median N·L of 0.03, 3,192 of 6,480 under 0: the fish are upright, their sides facing across the light.
`World::herd_lit` (on) draws the herd's pieces through `fs_textured_lit`, each corner's N·L interpolated (the card
normalizes the interpolated normal per pixel). The land figures stay as item 4172's rule draws them. **`RUN1564_3279_FISH`,
the lit arm: ours dark 393 of 889 → 613 of 850**, mean (51, 98, 155) → (34.5, 89.5, 149.7) against theirs' (24.4,
87.4, 151.3): chromaticity r 0.168 → 0.126 against 0.093, and luma 90.5 → 79.6 against 75.5. Theirs covered stays 0 of
304 (4308c; item 4348, below). *Coverage.* On one take's card, read: the draws' states and material. Not diff-backed: the row is the
photograph's, at our own positions. *Not established:* whether the card culls the herd's back faces (ours draws both);
the N·L per pixel against ours per corner.

**Where the herd stands** (item 4348; the ledger: `docs/journal/2026-11-17-item-4348.md`). The card's `gWorld` on
draws 157, 159 and 160 is one matrix for all three fish: x negated, y and z kept, unit scale, the herd's point
(35112, 35832, 0). That is `render::figure::guy_placement`'s map at drawn 180°, so a facing of 0; the three fish part
by their animations alone. Land figures on run1566b's card carry the same unit-scale form at their own turns, so the
4.8 is not in `gWorld`. The pair's start dump agrees: all 72 type-411 records hold `UnitData::angle` 0 and guy 0's
`angle` 0, as `Herd::create_units@007417f0` turns a fish (`sim::gaia::herd_create_view`). Ours stood every gaia animal
at `Unit::init`'s `0x55555555` (drawn 300°), because the start's install (`rondata::diff::setup`) never read a unit's
angles. **The fix is in the start, not the renderer:** a gaia unit stood up from a dump takes its `angle`, guy 0's
`angle` and `dest_angle`, as `army.rs`'s install does. Projected through the card's view, our posed fish move from x
1163–1221, y 179–268 to x 1022–1116, y 138–190, against theirs' box x 1010–1120, y 130–192. **`RUN1564_3279_FISH`:
theirs covered 0 → 302 of 304** on each arm; the lit arm's ours dark 613 of 850 → 810 of 969, mean (34.5, 89.5, 149.7)
→ (25.1, 83.9, 146.4) against (24.4, 87.4, 151.3). The still's ground row rises 1,852 of 1,920 → 1,855 of 1,921 (`OCEAN`
424 of 437 → 427 of 438). The non-still row falls 1,018 → 1,015 of 1,921: the tiles our objects mask are now theirs'
fish's. On the still, the poses match theirs too: the left group is drawn as theirs is, and the right is within a few
pixels. *Coverage.* On one take's card, read: the herd's `gWorld`. Against the dump: the start's angles. Not
diff-backed: the row is the photograph's. *Not established:* the churn (4308d); a player's unit's angles from a start
dump, which the install still leaves at `Unit::init`'s.

**The broad strokes, unplaced** (item 4353; the ledger: `docs/journal/2026-11-17-item-4353.md`). Theirs' strokes are
white puffs 30–60 px across, in a ring offshore of the shore's speckle all round the lake (on the south-east crop at
about x 1280–1380, y 460–520 and x 1400–1520, y 420–480). Every world draw of run1567's 3279 pass was read against
them, by its texture and the packet's geometry through the card's own matrices:
- the surf (163–169): lists 0, 2 and 4 hug the shore, and their wash lines sit on the photograph's; lists 9 and 11 lie
  on the north rim, y −11 to 365; lists 7 and 8 reach the strokes only by their patches' edges. There the packet's
  texcoords and vertex alphas are ours (patches 42 and 43 equal to the third place, 41 within 0.16 of a repeat and α
equal), and their model is
  speckle, not a solid puff;
- the floor (36): `ocean_floor_5.tga` carries fine specks, and no stroke; the coral (122–131): `coralblend.tga` is cyan,
  with luma over 200 on 3 texels of 65,536; the fish and the churn (155–161) stand on the north water;
- the water (162): on draw 162's own `gView` and `gProjection`, N·V is 0.5 and N·H 0.64, so the specular is nothing. The
  reflected ray climbs (0, 0.866, 0.5) view units a unit, and a bottom D below the surface is 2D farther, so a hit
  needs D ≤ 6.1. There `water_fade` is 0 (above −25), and the hit is blended at α 0;
- draws 170–209 are screen space.

So no draw on the card pass puts the stroke there by what is on disk: the item's stop. The card trace streams no
vertices, so this rests on the packet's lists, not the card's own per draw. *Not established:* ~~which draw lays theirs'
strokes. A card probe keeping each draw's stream after 3279 (4281a) would attribute each pixel~~ — the probe ran (item
4386, below), and no draw's own stream lays them.

**The strokes by the card's own stream** (item 4386, run1681; the ledger: `docs/journal/2026-11-18-item-4386.md`).
`RON_CARD_STREAMS` (`tools/trace/card.h`) keeps each draw's bound buffer over the drawn range, its indices, and the
card's arrays. On run1681's 3279 pass, draws 0–185 are run1567's draw for draw. Every world draw is rasterised from
its own vertices through its own matrices onto run1564's photograph. A stroke pixel is luma 40 over its 31×31 mean,
inside the lake's rows, off the HUD and the sand: 3,636 pixels, 2,027 of them in the south-east.
- Only the floor (36) and the water (162) lie under every stroke. The surf lays 1,225 of the 3,636 at α > 0.15, the
  west rim's speckle (lists 7 and 8), and none of the south-east's broad strokes.
- On the south-east strokes against the water beside them, the photograph's luma is 182.7 against 109.6. The floor's
  model, 2·tex(uv0)·diffuse·tex(uv1) off its stream, is 0.519 against 0.522. The water's vertex is (0, 140, 240) at
  α 0.715 against 0.641, so the strokes are not the floor showing through.
- On a body tile (700–800, 250–330), the water's α is 0.741 with no spread, and the photograph's mottle follows the
  floor's model at a correlation of 0.30.

So the strokes are in neither draw's stream: the item's stop. *Not established:* ~~draw 162's own shading, which no
stream carries: stage 0's unnamed texture, `SCREEN_REFLECTIONS` and the Torrance specular (4386a)~~ (item 4390,
below), or past the pass.

**The water's shader as the card binds it** (item 4390; the ledger: `docs/journal/2026-11-18-item-4390.md`). The
pixel shader is the install's `ps_global.hlsl` under draw 162's defines (d3dgl's strings carry
`HAS_SCREEN_REFLECTIONS` and `TS1_COLORARG_1` …). Its colour is `pow(saturate(stage), 1.45) · (diffuse + ambient) +
specular + reflection`, at the vertex's alpha. Each of its inputs, on run1681's 3279 pass:
- **The stages.** `RenderState` (rise.pdb) puts `colorarg1` at `+0xb4` and `colorarg2` at `+0xbc`, as
  `card_pass.py` reads them. Stage 0 `SELECTARG2(TEXTURE, DIFFUSE)` and stage 1 `SELECTARG2(DIFFUSE, CURRENT)`, alpha
  `SELECTARG2(~TEXTURE, CURRENT)`, so the stage is the vertex colour: neither the unnamed stage 0 nor `fow_fade.tga`
  enters. The stream's 1,755 vertices carry the normal (0, 0, 1) and z 0 on every one.
- **The specular.** On the draw's own `gView`, light and material (roughness 0.3, specular 40), with V the shader's
  `−normalize(ViewPos)`: N·H 0.63 to 0.65 over the south-east, the specular 2·10⁻⁶ to 1.4·10⁻⁵ in HDR, strokes and
  not alike.
- **The reflection.** `D3D11GLGraphicCard::frame_ended` (d3dgl `0x1001d280`) resamples, at each frame's end,
  `mHDRBuffer`'s colour into `ReflectionManager::mBackTexture` and `mScreen`'s depth into `mDepthTexture`, both at a
  quarter of the screen (`createTextures`, d3dgl `0x10050f00`: `R16G16B16A16_FLOAT` and `R32_FLOAT`).
  `create_hdr_buffer` (d3dgl `0x10023f70`) gives the HDR buffer the screen's own depth surface, so that depth is the
  world pass's. `set_render_state` binds the two at t5 and t6 on `enables & 0x200000`. So draw 162 reads the previous
  frame's depth and colour. The depth writers (`enables & 3 == 3`) are the land 0–35, the sand, the mountains, the
  trees and the fish; the floor, the water and the surf write none. Marched as the shader marches (ten 10-unit
  steps, threshold 0.00075) against that depth rasterised off the streams: **0 hits** on the south-east strokes, the
  water beside them and the body tile; the closest step is 0.0188 away (about 560 view units, the seabed under the
  ray).

So no input of the water's shader lays the strokes: the item's stop. *Not established:* ~~past the pass (the bloom
and FXAA, §3.14), and whether run1564's photograph and the probe takes' 3279 show the same water (4386b; 4390a)~~
(item 4393, below).

**The frame the card logs, photographed** (item 4393, run1688; the ledger: `docs/journal/2026-11-18-item-4393.md`).
`RON_CARD_POST` (`tools/trace/card.h`) copies the post chain's buffers back off the GPU on each logged pass. The
hooks are `D3D11ToneMapper::do_run`, `do_blur`, `do_blend`, `D3D11AntiAlias::run` and `D3D11GLSys::flip`; the
buffers are found by `d3dgl.pdb`'s type records (`mHDRBuffer`, `mScreen`, `mTonedRTV`, `mPingRTV`, `mPongRTV`).
- **The window presented the logged pass.** run1688's photograph equals 3279's `flip` readback on every pixel.
- **The water is not the frame's.** Against run1564's photograph, the HUD agrees (MAD 0.59) and the lake does not
  (MAD 10.49). run1564's south-east strokes (item 4386's 2,027 pixels) read luma 182.7 there and 100.7 here, their
  local contrast 51.5 against 4.9. run1688's own strokes (6,113 pixels, the same rule) lie elsewhere: 569 of them
  overlap run1564's. On one take, the lake parts between the 3263 and 3279 passes at MAD 5.16. So the 3279 passes
  that items 4386 and 4390 read drew other water than the one run1564 photographed.
- **The strokes are in the pass, not past it.** On run1688's 3279, the HDR buffer at `do_run`'s entry holds them:
  luma 2.80 on the stroke pixels against 1.31 on the water beside them, its local contrast at r 0.939 with the
  photograph's. The bloom adds 0.27 of 255 to them (0.01 beside them). FXAA leaves the lake's pixels within MAD 0.38.
  So the post chain lays none of them.

*Coverage.* Diff-backed on one take: the photograph against the readback, bit for bit. Not established: which draw
on run1688's own 3279 pass lays its strokes (4393a). The pass has the take's streams and photograph on disk.

**What three takes agree on** (item 4399, its journal). Within the takes' 2-luma noise floor, run1564, run1665 and
run1688 agree on **3.8 % of the water's pixels**, as even speckle; a pair barely beats one side shifted. Only the
lake's mean holds. So no row is minted on its pattern: the item's stop.

## 3.31 The opening camera (item 4437)

*2026-11-19, Opus 5.5. `client::opening`; checked by
`opening::tests::the_capital_in_the_opening_frame` and
`the_opening_camera_is_the_unmoved_packets_camera`.*

**The row.** Of the 161 lobbies `Start:` builds, each started from its
page (`FreeRunner::from_choices` on the events that set it), those whose
slot 0 capital (its one city centre on frame 0) projects inside the
1920×1080 screen at the client's opening camera. **Minted at 95 of 161**
on run1559b's packet's camera (§3.6), which every lobby opened on: 66
outside, 53 of them East Indies (style 18), the rest one or a few lobbies
each of eleven other styles. **95 → 161 of 161** on the camera below. The
pinned count stays beside it (`CAPITAL_IN_FRAME_PINNED`, 95), so the
comparison is seen able to fail.

**What the original does at the start** (read). `Game::init@0058c480`
ends its load with `Game::zoom_to_first_unit@0058db30`. It takes the
console player's object 2000, the capital a start places
(`rondata::script::CAPITAL`), from that player's list at
`GameAccess::objects +0x14 + who·0x1c`. While the object lives
(`flags & 1`), the camera's `loc` becomes its point (`+0x10`, `+0x14`,
each `^ 0x63637`) through `Camera::set_loc@00844a60`, which writes `loc_x`
and `loc_y` and nothing else. `set_loc` is skipped under
`scroll_lock_flags & 1`. Otherwise `loc` becomes half the world's `xs`
and `ys` (`WorldData +0`, `+4`). Those are counted in cells (60 and 60 on
run1570's packet), so this lands in world units near the map's corner, not
at its centre. The zoom becomes level 5 (`fixed_zooms[5]`). The same call
selects the object through the console's select list (parked 4437a).
`Game::run@00584590` calls it again only for a scenario with no valid
`ScenarioData::camera_init_x`/`_y`, which v1 cuts. The client ports this
in `opening::camera`: `pinned_camera` with `loc` set to slot 0's object
2000's point, or the corner fallback. A lobby opens on it, both at launch
and at the page's start. The photographed pair keeps run1559b's camera.

**Held against the packets** (diff-backed on one map). Of the 55
`frame-snapshot.bin` under `~/ron-golden/*/map-14/`, all 55 hold zoom
`46a2f59c`, which is their own `fixed_zooms[5]` (`+0x334`), at level 5.
**21 hold `loc` at the console player's object 2000 to the bit**:
`45460000 46f0c000`, Great Lakes' capital at (3168, 30816). These are the
captures that never moved it: ch95pkt, run1327, run1332a, run1351,
run1351c, run1417, run1426b, run1570, run1586–run1592, run1652, run1653,
run839, run938b, run943c and run946. The harness lobby's opening camera
is those bits (`UNMOVED_LOC`). The other 34 were moved after the start:
- by a fixed step on one screen axis or both, the lanes' cursor pins:
  run1559b's x by −1063.72, run1441's and run1437's y by −1071.32, and the
  diagonal pins' ±535.66 on run1357, run1361, run1381 and their kin;
- by a console `camera` line: run1564 and run1665, at tile (192, 200);
- or far off: run842, run870, run954b, run984b/c, run1100, ch94p.
run1100 is the one packet off the harness map, and its camera was moved.
So the rule is backed on one capital's point. No packet on disk holds an
East Indies start, so East Indies rests on the reading and the row.

**Not established.**
- The fallback: no packet has a dead object 2000 at load.
- What moves the camera between the start and a packet (§3.6's first
  bullet). The steps sit on screen axes, which looks like edge scrolling
  under the lanes' cursor pins, but the scroll is unread
  (`Camera::check_scroll@008440f0`).
- `zoom_mode` (`~prefs >> 0xb & 1 | 2`) is unread. Under the client's
  fresh profile the zoom is the packets' own.

## 3.32 The minimap, read and drawn (item 4581)

*2026-11-23, Opus 5.5. `client::minimap`; checked by
`minimap::tests::the_minimap_s_cells_on_run1564` (the row),
`the_minimap_camera_is_the_packet_s`, `the_texture_s_u_is_the_world_s_x`,
`the_background_camera_lays_the_texture_s_axes` and
`the_quad_s_mapping_inverts`.*

**The row.** `RUN1564_3279_MINIMAP`: run1564's 60 × 60 cells, each read
at its centre's pixel on the photograph and on the client's still.
`[water on both, water on theirs, water on ours, the same side of water,
every channel within 32, cells]`. **Minted at
`[425, 596, 500, 3354, 2288, 3600]`**: 3,354 of 3,600 cells on the same
side of water and 2,288 within 32 on every channel; **2,419** since item
4582's forests. A cell is water when
blue is more than 40 over red and not more than 40 under green. Seen red:
a background turned a quarter (`dir_angle` 90) gives
`[186, 596, 480, 2896, 1444, 3600]`. **The photograph's minimap is read
cell by cell**: a cell is about 5 × 2.6 px of a 317 × 159 diamond.

**What the original draws** (read, then held to the packet). The packet
is `~/ron-golden/run1564/map-14/frame-snapshot.bin`, frame 3294; the
object is `MiscAccess::worldmap` (`0x00e399ac`), a `WorldMap`.
- *The background.* `WorldMapBackground::render@008cfc40` draws the
  terrain once (`TerrainOut::render`, `render_mountains`,
  `CliffsOut::render`, the features). It draws from a camera
  `setup_camera@008d0b70` puts over the map's centre, into a texture of
  `back_xs` × `back_ys`, 256 × 256 on the packet (`+0x10c8`).
- *The quad.* `WorldMap::render_background@008cb6e0` draws that texture
  on six pre-transformed vertices, `translated_verts` (`+0xbb8`). On the
  packet they are top (485, 910), right (643, 990), bottom (484, 1069)
  and left (326, 990): the photograph's frame with its 32-row title bar
  cut. `texs` (`+0xbdc`) gives them (0, 0), (1, 0), (1, 1), (0, 0), (1, 1)
  and (0, 1): two triangles, top-right-bottom and top-bottom-left.
- *The projection.* The minimap's own camera, `cam` (`+0x808`), is
  parallel. It holds `dir_angle` 45 and `tilt_angle` 0, its look-at
  (23040, 23040) the centre of a 46,080-unit map, `angle` 45 and
  `parallel_distance` 78429.1; `init_camera@008cbb10` writes the `angle`
  and the look-at. `render::Camera` built from those fields gives the
  packet's `to_screen_matrix` to its six printed decimals. That camera
  sends world (0, 0) to the top corner and (46080, 0) to the right one,
  so **the texture's `(u, v)` is the world's `(x, y)` over the map's
  extent**. A check that needs no reading: run1564's camera look-at
  (36960, 38496) projects to (479, 1041), and the photograph's white view
  rectangle is centred on (479, 1039.5).
- *The rest* is drawn over the background: the borders, the fog, the
  blips, the view rectangle and the pings, in that order (item 4588,
  "The overlays", below). We draw the borders and the view rectangle.

**Ours.** `minimap::background` draws our terrain alone (no figure, tree,
sprite or particle) through `background_camera`, into a 256 × 256 still.
The camera is parallel, straight down and at `dir_angle` 0: of 0, 90, 180
and 270 it is the one that lays world (0, 0) top-left and (extent, 0)
top-right. `minimap::layer` draws it as one opaque quad a cell, through
the two triangles, each in the background's bilinear sample at the
cell's centre. It is a screen layer under the plates. The window draws
the background once, when it has a GPU, as the original does. Off
1920 × 1080, the quad keeps its distance from the frame's left and bottom
edges (an assumption).

**The presses.**
- *Left.* `WorldMap::on_left_down` sets `moving_cam`.
  `update_world_map@008d2ba0` then sets the game camera's `loc` to the
  minimap's plane point under the cursor, held to `[0, cells · 0x300]`
  each way. It skips this under `scroll_lock_flags & 4`. The window does
  the same: a press on the quad moves the look-at at once, the cursor
  moves it while the button is held, and the release lets go
  (`minimap::to_world_held`).
- *Right.* A right press on the quad sends `Event::MapRightPress` at
  `minimap::to_world`'s point. That is §9 of `docs/CLIENT_INPUT.md`, whose
  order is ported and played.

**The background's tone, read (item 4582).** *Opus 5.5; the ledger:
`docs/journal/2026-11-23-item-4582.md`.* The original does not tone-map
the background, and does not light it in HDR.
- `WorldMapBackground::render` sets the card's `minimap_mode` for the
  whole draw. The graphics DLL's
  `D3D11GLGraphicCard::set_shader_options` adds `NO_HDR` (option 26) to
  every permutation while it is set (its listing, `d3dgl.dll`).
  `ps_global.hlsl` under `NO_HDR` takes the HDR multiplier at 1, drops
  the lit branch's 1.45 power and its specular, and saturates the output.
- The draw goes into the background's own buffer, then is copied into the
  texture with alpha forced to `0xff`. The tone mapper never runs on it.
- It is cleared to black. Then a screen-space quad, two triangles over
  the texture, lays the tileset's ocean gradient: `minimap_ocean` at the
  top-left, `minimap_ocean_bottom` at the bottom-right, and their mean on
  the other two corners. On `early_autumn` these run (18, 175, 248) to
  (6, 71, 100) (`rondata::artdata::minimap_colors`).
- Then `TerrainOut::render` runs with its minimap flag, which skips
  `render_ocean_floor`, then the mountains and the cliffs. No water pass
  runs, so open water is the gradient.
- Then the features: the trees, the rivers, the tileset's darken (a
  multiply by `darkencolor`, `Snowy` alone), and the mountains last.
- ~~Not built (4582a)~~: built by item 4584, below.

**The background `NO_HDR` (item 4584).** *Opus 5.5; the ledger:
`docs/journal/2026-11-23-item-4584.md`.* `gpu::Frame::minimap` carries
the two ocean colours, and the frame is drawn as the original draws it.
- The camera uniform's `range.z` is the card's `minimap_mode`. The land
  shaders' `land_no_hdr` reads it: the multiplier is 1, the lit branch is
  `c · (diffuse + ambient)` with no power and no specular, fake light
  keeps its 1.9 power, and the output is saturated (`land_out`). That is
  `ps_global.hlsl` read under `NO_HDR`.
- `gpu::ocean_gradient` is laid over the clear before the terrain.
- The floor, the water and the surf are not drawn. The faded land is
  blended at its alpha over the gradient, and every layer goes straight
  onto the target.
- No expose pass runs after (no mean, no white, no bloom).
- Open water is then exact: cell (26, 14) is theirs (13, 140, 198) and
  ours (14, 139, 197); cell (41, 46) is (10, 99, 140) against (9, 99, 139).
- **The coral.** At its white vertex it saturates to (56, 219, 220) on
  every shore. With that alone, within 32 *falls* to 2,398. On the
  sand's light and deep grey (`World::coral_lit`, the §3.18 reading that
  draw 131 carries the sand layer's vertex colours) it reads as theirs.
  Cell (17, 50) is theirs (31, 135, 132) and ours (35, 136, 137). The
  background turns it on for its own draw alone; the main view keeps it
  off (§3.27).
- The row: `[425, 596, 500, 3354, 2419, 3600]` → `[416, 596, 475, 3361,
  2629, 3600]`, within 32 **+210** (282 cells in, 72 out).

**The forests (item 4582).** `WorldMapBackground::render_feature`, under
its tree feature, lays every cell whose flags carry `FOREST` again as its
terrain mesh.
- All 25 of the cell's vertices take the tileset's `<TREES
  minimap_color>`, (66, 85, 66), at alpha `0xff`, drawn source-alpha over
  with the vertex colour selected: an opaque square. Under `NO_HDR` it
  lands as those bytes.
- The decompile's test that would leave a corner tile white compares the
  map's tile coordinates, not the cell's, so it spares only the map's own
  corners. Ours does not keep that exception.
- The rivers (cell bit `0x1000`, tile bit `0x800`) are opaque in
  `minimap_color`. The mountains (cell bits `0x50`, tile height class 1
  or 2) are drawn at alpha `0x77` and added (`dst_blend` ONE). The rivers
  are not built; the mountains are (item 4586, below).
- Ours: `minimap::paint_cells` over the still, each pixel taking the cell
  its centre falls in. Within 32: **2,288 → 2,419** (+131), the water
  counts unmoved (`[425, 596, 500, 3354, 2419, 3600]`). Without it the row
  reads 2,288 again.

**The mountains (item 4586).** *Opus 5.5; the ledger:
`docs/journal/2026-11-23-item-4586.md`.* The land 4584 left darker was
not the land's light: on the row's cells theirs over ours is 1.00 at the
median, and the darker cells lie in blobs a few cells across, on the
ranges. They are the mountain feature, drawn last.
- `render_feature` under `MOUNTAIN_FEATURE` lays every cell whose flags
  carry `0x50` (`MOUNTAIN` or `CLIFF`) again as its terrain mesh. Its 25
  vertices are `0x00ffffff`, white at alpha 0. Then, for each of the
  cell's sixteen tiles whose object field (`mask & 3`) is 2 or 1 (a
  mountain or a cliff), the tile's four corners take `0x77 |` the
  tileset's `<MOUNTAINS minimap_color>`, (133, 127, 105) on
  `early_autumn`.
- `mountain_feature_rs` selects the vertex colour and alpha and blends
  `SRCALPHA`, `ONE` (the constructor, `WorldMapBackground@008d0f30`):
  the colour, times its alpha, is added. A tile wholly inside a range
  adds (62, 59, 49).
- Ours: `minimap::add_mountains` over the still, after the forests. Each
  tile is interpolated bilinearly over its corners, which is an
  assumption: the mesh's diagonal is not read. Cell (2, 3) is theirs
  (130, 127, 76) and was ours (92, 90, 53); it is now (154, 149, 102).
- The row: `[416, 596, 475, 3361, 2629, 3600]` → `[416, 596, 475, 3361,
  2769, 3600]`, within 32 **+140** (151 cells in, 11 out), the water
  counts unmoved. Without it the row reads 2,629 again. The 11 out are
  cells on a range's edge where ours adds the whole colour and theirs
  less (4586a).

**The overlays (item 4588).** *Opus 5.5; the ledger:
`docs/journal/2026-11-23-item-4588.md`.* `WorldMap::on_redraw@008c81f0`
draws through its own vtable, and the PDB's method records name each
slot (`LF_ONEMETHOD`, `vftable offset`). The order is `render_background`
(+0x430), `render_borders` (+0x42c), `render_fog` (+0x428),
`render_blips` (+0x424), `draw_view_rect` (+0x44c) and `render_ping`
(+0x434), all under the minimap's camera.
- *What the photograph shows.* Run1564's minimap has no darkened ground,
  so the fog draws nothing there. The borders show as lines with no tint
  inside, plus blips, ping rings and the white view rectangle.
- *The borders.* `WorldMapFog::fill_colors_who@008d1070` fills one texel
  per fog cell (`2 · cells` each way).
  - A texel on a cell a player owns takes that player's
    `TeamColor::get_border` (the slot, leader `team_color` +0x6928) at
    alpha `0x50`.
  - It takes alpha 200 when one of its eight fog neighbours
    (`move_x`, `move_y` 1 to 8, read off `.rdata`) lies on a cell owned by
    anyone else or no one, unless that owner is the texel's own (`who`,
    +0x8) or a mutual ally (diplomacy 2 both ways).
  - A neighbour off the grid, or on open water (`flags & 0x100` clear,
    land class 1 or 2), is passed over.
  - `render_borders` lays the texture on the background's own two
    triangles, `MIP_LINEAR`, blended `SRCALPHA`, `INVSRCALPHA`, and
    alpha-tested `CMP_GREATER` against `alpha_ref`. The reference is 0
    when its argument is 1 (`stat_mode` 0, or the profile's `prefs & 4`
    clear), and 100 otherwise. The photograph shows no inside tint, so
    the reference is 100 and only the edge passes.
  - Ours: `minimap::who_texels` and `minimap::borders`. Each pixel samples
    the texture bilinearly at its centre; a texel past the grid is zero.
- *The fog.* `fill_colors_fog@008d1420` writes a grey per fog cell: 255
  seen, `0x80` ~~under a reveal~~ really seen, `0x50` ~~once seen~~
  seen by the region rule, 0 never (§3.32.1). `render_fog` multiplies
  it in (`ZERO`, `SRCCOLOR`). ~~Not built~~: built (§3.32.2).
- *The view rectangle.* `get_view_rect@008c8120` takes the plane points
  under the main view's top-left and bottom-right pixels.
  `MiscAccess::world_to_console@00583840` projects each through the
  minimap's camera, truncates, and adds one when the remainder is at
  least 0.5 (a round half up). `draw_view_rect` holds each corner to
  `[4, size − 4]` and draws a one-pixel `WHITE` box from the first corner
  to the second less one.
  - Ours: `minimap::view_rect`, held to the quad's bounds (an assumption:
    the window's rectangle is not read).
  - Run1564's corners project to (457.96, 1028.39) and (499.84, 1052.10).
    The box is x 458–499, y 1028–1051, and so is the photograph's
    (`the_view_rect_is_the_photograph_s`). Truncated, ours sat a pixel
    left.
- The row: `[416, 596, 475, 3361, 2769, 3600]` → `[465, 596, 534, 3400,
  2808, 3600]`, within 32 **+39** (50 cells in, 11 out).
  - The borders closed 40 cells (21 the blue team's, 19 the red's) and
    opened 11.
  - The view rectangle closed 10.
  - The border's blue reads as water on both sides, so the water counts
    move.

**What the rest is.** Of the 792 unequal cells after item 4588 (the
journal's classifier), theirs reads blue on 116, red on 24 and white on
77: the blips, the pings, and the 11 cells where a border lies a pixel
off (4588a, 4588b, 4588c). 129 read grey, 116 water and 330 land.

**Not established.**
- ~~The background's colour, its forest blobs~~: the forests are drawn
  (above). ~~The tone~~: built (item 4584).
- ~~The land under `NO_HDR` reads darker than theirs (4584b)~~: it was
  the mountain feature, built (item 4586, above). Where a range's edge
  meets plain land, ours adds more than theirs on 11 cells, e.g. (34, 26)
  theirs (195, 190, 132), ours (237, 226, 153); which tiles theirs
  colours there is not read (4586a). In a range's heart theirs is
  brighter still: cell (3, 3) is theirs (211, 209, 155), ours (149, 134,
  81) (4586b).
- The coral patches on the ocean cells' transitions still draw at the
  flat white vertex: cyan specks inside the lakes that theirs does not
  show. Cell (46, 48) is theirs (24, 100, 123) and ours (56, 219, 220)
  (4584a).
- Whether the original's deep corners carry `modify_ocean_floor`'s grey
  on the background is not read. That grey is written per visible cell
  each frame, and ours lays it at the minimap camera's ramp (4584c).
- ~~Whether the original tone-maps the background~~: it does not
  (above).
- The rivers as a feature (above). ~~The mountains~~: built (item 4586).
- ~~The fog, the borders, the blips and the view rectangle~~: the
  borders and the view rectangle are drawn, and the fog draws nothing on
  the photograph (item 4588, above). **A photograph with the fog on is
  run1814b** (item 4612, `docs/RUNS.md`). It shows the harness's lobby on
  3294 with the lane's `StartReveal` off (`semaphore` byte 0 `08`). Its
  minimap is black except the capital's patch, and its main view darkens
  the ground past slot 0's sight with a soft edge. The packet's `WORLD`
  fog grids equal our walk's plane on all 14,400 cells. ~~The reading of
  what darkens each is the item's next act and is not done.~~ Read:
  §3.32.1 (item 4621).
- The blips are read, not built (§3.33). The pings are not built
  (4588b).
- On 11 cells our border falls a pixel from theirs, e.g. (36, 11) theirs
  (180, 169, 91), ours (97, 93, 161) (4588c). Assumed and unread:
  `can_see_borders` grants every player, and the bilinear sample has no
  half-pixel offset.
- `setup_camera`'s own `dir`: the decompile loses the register, and the
  axes rest on the minimap camera's corners.
- The layout off 1920 × 1080, and the `scroll_lock_flags & 4` skip,
  which the window does not read.

## 3.32.1 The fog on the main view and the minimap, read (item 4621)

*2026-11-23, Opus 5.5; a reading, no build. The ledger:
`docs/journal/2026-11-23-item-4621.md`. Off run1814b's packet (frame
3294, `StartReveal` off, §3.32) and photograph.*

**One grid feeds both.** `WorldMapFog::fill_colors_fog@008d1420` gives
each fog cell a level and writes it twice: to `fog.fog_lookup` (by
`set_fog_lookup@008d1300`, a `(fog_xs + 2)`-wide grid with its border
copied out) and, as a grey, to the minimap's `texture_fog`.
- *3, grey 255*: `WorldData::is_seen@006b55c0`, the `seen` bit.
- *2, grey `0x80`*: `was_really_seen@006b54f0`, the `seen2` bit.
- *1, grey `0x50`*: `was_seen@006b53f0` and not really seen. Past
  `seen2`, it is true on a cell whose terrain cell an ally owns
  (`WData.who`) while that ally holds a city or a fort in the cell's
  region (`LeaderData::reg_cities` +0x125e, `reg_forts` +0x12de).
  `REVEAL_MAP` above 1 makes it true everywhere.
- *0, grey 0*: never.

On the packet (`fog` at `0x00e8a790`, 120 × 120), the levels count
13,336 / 727 / 127 / 210. The 127 2s are the dump's explored ring and the
210 3s its sight, cell for cell. **The 727 1s are a block x 0–29, y
58–101 that the dump's two planes do not carry**: slot 0's capital
region, which is explored without ever having been seen. Our
`Sim::observe` fog plane reads `seen` and `seen2` alone, so it calls
those cells unseen. The sim already ports all three predicates
(`world_is_seen_fog`, `was_really_seen_fog`, `was_seen_fog`).

**The main view: `TerrainOut::render_fow@00854630`.**
- *The texcoords.* `TerrainVis::fill_fog_texcoords@008b19f0` gives each
  terrain cell's 5 × 5 vertices (half a fog cell apart) one `u`. It sums
  the levels of the fog cells the vertex touches, scaled so that four
  cells count once each (one cell × 4, two × 2), giving 0 to 12. It then
  looks the sum up in `fog_tcoord_lookup` (`.rdata` `0x00af2df4`, 13
  floats): 0, 0.04165, 0.1666, 0.2499, …, 0.9163, 1.0. Every step is
  1/12 except the first, which is half a step. `v` is 0.
- *The ramp.* Texture 0 is the tileset's `FOGTEX` (`TileSet::init@0087b370`
  reads it): `art/fow_fade.tga` on 14 of the 17 tilesets, and
  `fow_fade_dark.tga` on `jungle`, `tropical_wet` and `tropical`. Both are
  256 × 1 black, the fog in the alpha: 255 at the left, falling to 0 at
  texel 211 (201 on the dark one).
- *The state*, `TerrainData::fow_rs` (`Terrain +0x415c`, "Fow"),
  read off the packet: `enables 0x5`, `zbias` 8, `zfunc` LESSEQUAL,
  `SRCALPHA`/`INVSRCALPHA`. Stage 0 is `SELECTARG1(TEX)` on colour and
  alpha, clamped, linear. So the pass keeps `1 − α(u)` of what is under
  it. Sampled at the texel centres, α is 1 at level 0 (black),
  0.6863 at level 1 (keeps 0.3137), 0.2977 at level 2 (keeps 0.7023) and
  0 at 3. The edge is the ramp between vertices: soft, half a fog cell
  wide each side.
- *When.* `Scene::render@008b3270` calls it after the terrain, roads,
  rivers, borders, shadows, mountains and cliffs, and before the objects
  (`draw_all_zoomed_in`). That is the HDR pass, before the tone map. It
  is skipped under `semaphore & 0x42` (the reveal) and once the player is
  over (unless a tournament).
- *Transition.* `TerrainOut::inc_fog_time@0086d8e0` steps each changed
  `u` toward its new value by at least 0.001 a call. It jumps at once
  when the scalability's `section_render[2]` is clear. The rate's divisor
  (`Scene +0x8c`) is not named. Run1814b's sight has stood since frame 1,
  so the transition has settled.
- *The water and the cliffs* bind `fow_fade_texture` themselves, at
  stage 1 (`render_water@00852cd0`, `CliffsOut::render@008a6df0`).
- **Held to the photograph.** Each fog cell's centre, projected through
  the packet's own `world_to_screen@00583810` at `find_data_z` height,
  gives these lumas above the bar:

  | | level 1 (80 cells) | level 2 (93) | level 3 (209) |
  |---|---|---|---|
  | theirs | 75.0 | 125.2 | 156.4 |
  | ours, flat | 142.9 | 143.5 | 142.3 |

  No level-0 cell is in the view: **all of 4612's "unseen" cells are
  level 1**. Theirs over level 3 is 0.48 and 0.80. The keeps 0.3137 and
  0.7023 through the filmic curve give 0.47 and 0.81 at x = 3, and
  0.42–0.51 and 0.78–0.83 over x 2–4.

**The minimap: `WorldMap::render_fog@008cc1f0`** lays `texture_fog` on the
background's quad under `fog_render_state` (`0x00ed06c8`). On the packet
that state is `ZERO`/`SRCCOLOR`, stage 0 `SELECTARG1(TEX)`, filtered by
point: one hard-edged grey per fog cell, multiplied in. Held to the
photograph against our unfogged still, theirs over ours is 0 / 0.295 /
0.489 / 0.905 on levels 0 to 3. Over level 3's 0.905, that is 0.326 and
0.540 against the greys' 0.314 and 0.502. Level 0's 13,336 cells read 0
on theirs: the black minimap.

**What the build needs.** A four-level plane from the three predicates,
not `seen`/`seen2`. Then the main view's per-vertex `u`, `1 − α(u)` off
`fow_fade.tga` in HDR before the tone map, and the minimap's multiply.
~~Not built~~: built (§3.32.2).

**Not established.**
- ~~What darkens the trees past sight. They are drawn after `render_fow`
  and so are not under it, and `Scene::render` clears `RTreeData` on
  `fog_changed` (4621a).~~ Item 4670 (§6.3): `adjust_tree_colors`, the
  trees' own vertex diffuse.
- The water's and the cliffs' own fog arithmetic: only the binding is
  read.
- The transition's rate (`Scene +0x8c`).
- `fill_colors_fog`'s `flags & 2` branch (the full refill) inlines the
  `seen2` test and the leader exits. It is read as the same four levels.

## 3.32.2 The fog, built (item 4624)

*2026-11-23, Opus 5.5. The ledger: `docs/journal/2026-11-23-item-4624.md`.
`client::minimap::fog`; checked by `minimap::fog::tests::the_four_levels_are_the_packet_s`,
`the_fog_on_run1814b` (the rows), `a_corner_sums_the_cells_it_touches`
and `artdata::tests::the_fog_ramp_is_the_tileset_s`.*

- **The plane.** `Sim::observe_fog` gives each fog cell the first level
  whose predicate holds: 3 `world_is_seen_fog`, 2 `was_really_seen_fog`,
  1 `was_seen_fog`, 0. `Scene::fog` carries it (`sim::observe::fog`,
  `UNSEEN`, `REGION`, `EXPLORED`, `VISIBLE`; `render::draw::FOG_VISIBLE`
  is 3). It is a read; the checksum lines' walk never calls it. On
  run1814b's frame 3294 it is the packet's `fog_lookup` on all 14,400
  cells, 13,336 / 727 / 127 / 210.
- **The main view.** Every tile of the terrain's mesh again, its corners'
  floats the ground's, each corner's `u` `fog_tcoord_lookup` of the fog
  cells it touches (`fill_fog_texcoords`: one cell ×4, two ×2, four ×1,
  the grid's border copied out). `fs_fow` samples the tileset's
  `<FOGTEX>` linearly and writes `1 − α` into a keep map, multiplied,
  under the ground's depth (`LESSEQUAL`, no write). The frame pass is
  split after its ground runs, and the keep is composed there through
  the tone map, `T(T⁻¹(g) · keep)`, as the shadows' is (§3.7). The
  transition is taken as settled.
- **The minimap.** Each fog cell's diamond on the quad, black at alpha
  `255 − grey` through the screen pass's blend: `d · grey`, point
  filtered. After the borders, before the blips.
- **Off by default.** `World::fog` names the viewer, `None` as under the
  display reveal every pool lane holds; `client --fog` draws slot 0's.
- **The rows**, on run1814b's 3294, the fog cells in view above the bar
  at the packet's own projections, mean luma by level 1 / 2 / 3:
  `RUN1814B_3294_FOG` ours 142.9 / 143.5 / 141.7 → **78.6 / 130.5 /
  158.3**, theirs 75.0 / 125.2 / 156.4. Level 3 rises with no fog on it:
  the frame's mean falls and the white with it (§3.21). The minimap's
  median by level 0 to 3, `RUN1814B_3294_FOG_MINIMAP`: 148.9 / 152.8 /
  154.9 / 146.3 → **0 / 48.2 / 78.1 / 146.3**, theirs 0 / 47.1 / 74.2 /
  144.1.
- **Diff-backed**: the plane, cell for cell. **Read alone**: the
  texcoord rule, the table, the ramp's blend, the pass's place. The rows
  hold them to the photograph, not to the card.

**Not established.**
- ~~The minimap draws every blip over the fog, where theirs draws none
  past sight (4624a).~~ Built (§3.32.3, item 4627).
- Levels 1 and 2 read 3.6 and 5.3 brighter than theirs, the minimap's
  3.9 at level 2. Whether the original's ground under the fog differs or
  its compose does is not read.
- The water's and cliffs' own fog (4621b). ~~The trees' (4621a).~~
  Built, §6.3.

## 3.32.3 The blips under the fog, built (item 4627)

*2026-11-23, Opus 5.5. The ledger: `docs/journal/2026-11-23-item-4627.md`.
`client::minimap::blips`; checked by
`minimap::blips::tests::the_blips_under_the_fog_on_run1814b` and
`the_blips_are_the_packet_s` (run1564, under the reveal).*

**The test is each object's own `is_seen`** (vslot `+0x48`), asked of the
console with `0`, and skipped under `semaphore[0] & 0x42` or the console's
observer flags (§3.33). Per arm:
- *Goody box*, `ItemData::is_seen@00677850`: the item's `ever_seen` under
  the ally mask; then, with tribe bonus 9 on the console's own cell,
  `was_seen`; else `WorldData::is_seen`, the sight now.
  `Sim::goody_is_seen`, over the port `goody_item_is_seen` already held.
- *Good*, `GoodData::is_seen@0066e4c0`: `ever_seen` under the ally mask;
  then `was_seen` for oil or tribe bonus 9 or 4 (never fish or whales);
  else `was_really_seen`. `Sim::good_is_seen`, the Porcelain Tower's port.
- *Unit*, `UnitData::is_seen@00607a60`: the scene's `seen`
  (`Sim::target_seen_by`).
- *Building*, `BuildData::is_seen@0062e1a0`, through
  `WallData::is_seen@00642bd0`; *city*, `CityData::is_seen@00739560`, its
  centre building's: `Sim::build_is_seen`.

**The goods' second gate.** A good also needs
`LeaderData::type_avail(console, ty, 1)` unless `semaphore[1] & 8`
(`render_blips@008cc700`, the goods loop). Neither packet sets it
(`pings_packet.py`: byte 1 lacks 8 on run1564 and is `01` on run1814b).
The harness's `type_avail` (`rondata::free`) answers it. Run1814b's
capital region holds one oil the console has seen. Its packet draws none,
and ours is false there.

**The reveal is `World::fog` `None`**, as the fog's own layers take it
(§3.32.2), and a decided game or a beaten person's is the same
(`World::sees_all`, both ask it; `docs/CLIENT_INPUT.md` §126.1). Run1814b's `semaphore[0]` is `0x08`, so there
the test runs.

**The rows**, on run1814b's frame 3294 under slot 0's fog, the capital
selected, `graphic_tick` 163 (no blink):
- `RUN1814B_3294_BLIPS`, quad for quad off the packet by layer 0 to 2,
  `[theirs, ours, ours that are theirs]`: [0, 19, 0] / [1, 51, 0] /
  [1, 3, 0] → **[0, 0, 0] / [1, 1, 1] / [1, 1, 1]**. Layers 3 and 4 are 0
  both sides.
- `RUN1814B_3294_BLIP_PIXELS`, the still's pixel at every blip's centre
  within 24 a channel of the photograph's: 16 of 58 → **2 of 2**.
- Under the reveal (`_REVEALED`) the boxes and far buildings stay: 19 /
  19 / 3 quads, 2 of 41 pixels. Run1564's packet stays 118 of 118.

**Diff-backed**: the two blips, to the quad. **Read alone**: the arms that
run1814b's frame does not exercise: a box's or a good's `ever_seen`, the
tribe arms, a unit's stealth, a building's `visible` byte.

**Not established.**
- ~~The photograph's red ring round the selected capital on the minimap
  (4627a).~~ Built in §3.32.4 (item 4629): the selected building's range.

## 3.32.4 The ring round a selected building, built (item 4629)

*2026-11-23, Opus 5.5. The ledger: `docs/journal/2026-11-23-item-4629.md`.
`client::minimap::circles`; checked by
`minimap::circles::tests::the_ring_round_the_capital_on_run1814b`,
`the_radius_is_the_packet_s` and `a_ring_is_cut_at_the_quad_s_edge`.*

**What draws it.** Not the HUD and not a ping event: run1814b's packet
holds no event (`pings_packet.py`: `events 0`). `WorldMap::render_ping@
008ca6d0`, after the events, walks the console's selection. For a group
of buildings (`GroupData::buildings`) whose `who` is the console's, each
building gets `draw_type_circle@008c89c0` (vslot `+0x444`; the vtable
is at `0x00b54a40`, `render_blips` its `+0x424`) with its type and world
point. A building type whose `BuildTypeData::get_building_range@00639990`,
asked of the console, is not 0 draws `draw_minimap_circle@008c84a0`
(`+0x448`) of radius `range · 0xc0`, in the owner's `TeamColor::get_text`.
`get_building_range` is the type's range (`+0x1fc`, the profile's
`max_range`) and the Tower and Fort terms; `BuildData::max_range@0062e470`
adds the General and the Temple on top, which the ring does not ask
(`Sim::building_range`).

**The ring** (`draw_minimap_circle`, its listing):
- 73 points, every 5 degrees from 0 to 360, at `(cx + r cos a, cy + ½ r
  sin a)`; `r` is `w · R / (cells · 0x300 · 1.413998)`, `w` the quad's
  width and the factor the float at `0x00b69550`, not √2.
- The centre is `MiscAccess::world_to_console@00583840` under the
  minimap's camera, onto the quad's width and height, rounded half up,
  from the quad's left and top. On run1814b it is (389, 969); the capital's
  blip centre is (388.42, 966.70).
- A point inside either of the quad's triangles joins the line strip. One
  outside ends it: the strip takes the point and is drawn if it held two
  or more, and the point starts the next. The last point ends the last.
- Each strip is one colour, opaque, untextured, drawn after the blips (the
  photograph's ring crosses the capital's blip's outline).
- `TeamColor::get_text` is the record's `text` unless the game plays with
  the profile's `prefs & 0x100`; run1814b's profile is `0x1f2e5055`. The
  eight `TEAM_COLOR_TEXT_*` are the executable's bytes, and the packet
  holds the same eight (`circles::TEXT_COLOURS`).
- **The packet keeps the vertices.** `worldmap_ping_verts` (`0x00c8c3a0`,
  count `+0x4`, data `+0x10`, 16 bytes a vertex) is reset to one point
  after the draw, and its data is left. Run1814b's holds the 73 points
  round (389, 969), radius 9.3411 by 4.6705.
- The pixels follow the card's diamond-exit rule, pixel centres at
  integers: the point (379.66, 969) lights column 380, and a segment
  whose ends round to one pixel still lights it.

**The rows**, on run1814b's frame 3294, the capital selected:
- `RUN1814B_3294_RING_POINTS`, the packet's points against ours within
  0.01 px: [73, 0, 0] → **[73, 73, 73]**.
- `RUN1814B_3294_RING_PIXELS`, the photograph's `(255, 100, 100)`
  against the still's in the ring's box, `[theirs, ours, both]`: seen red
  at **[40, 0, 0]**, [40, 40, 38] with a stepping rasteriser, **[40, 40,
  40]** with the diamond-exit rule.
- `RUN1564_3279_MINIMAP` within 32: 3,213 → **3,220**. Run1564's packet
  holds the same ring at the same point.

**Diff-backed**: the ring's points, its colour, its pixels. **Read
alone**: the strip's cut at the quad's edge (no capture's ring crosses
it), the `prefs & 0x100` arm, the Tower and Fort terms on a ring.

**Not established.**
- `draw_type_circle`'s other arms (4629a). A building with no range whose
  type is an air base or a silo draws the air units' reach (two rings,
  the second in the neon at half). A selected unit of type `0x15f` draws
  its own. No capture is known to show either.
- The selection's gather lines (`Buffer::box` along a building's gather
  points), drawn in the same walk (4629b).

## 3.33 The minimap's blips, read (item 4593)

*2026-11-23, Opus 5.5; the ledger: `docs/journal/2026-11-23-item-4593.md`.
Read, held to the packet, not built: no row moves. The probes and their
output are under `~/ron-data/lab-experiments/2026-11-23-item-4593/`.*

**The oracle is on disk.** Run1564's packet (frame 3294, the
photograph's) holds every blip the original drew, in `WorldMap`'s five
layers: `blip_verts` (`+0xbf8`, a `Vert4Array` each, `0x1c` apart: count
`+0x4`, data `+0x10`, `(x, y, z, rhw)` floats), `blip_faces` (`+0xc84`),
`blip_texs` (`+0xd10`) and `blip_colors` (`+0xd9c`, one word a vertex).
Every blip is a quad, faces `(0, 1, 2)`, `(0, 2, 3)`:

| layer | what `render_blips@008cc700` puts there | on the packet |
|---|---|---|
| 0 | goody boxes, size 2, `GOODY_COLOR` | 15 × (210, 210, 210) |
| 1 | goods: oil size 3, black inside a white rim; fish size 2 `RARE_SEA_COLOR`; the rest size 3 `RARE_LAND_COLOR` | 15 oil, 12 × (80, 160, 80), 9 × (160, 160, 255) |
| 2 | buildings size 2 or 3, cities size 6 | 15 + 4 + 2 white beneath, 4 cities blue, 1 white |
| 3 | units, size 2 (a captain each) | 26 × (0, 0, 255) |
| 4 | the flash (selected merchants' goods, a beaten city) | none |

A colour word is red in its low byte: the packet's `0xffff0000` is
(0, 0, 255), player 1's `TeamColor::get_border` (`BORDER_COLOURS[1]`).
The layers draw 0 to 4, layer 4 not while `graphic_tick & 8`.

**What the sim pairs with** (client world at the photograph's frame):
the 15 live boxes of `gaia.goody_items` (22, seven dead), the goods 15
`OIL` (5), 12 `FISH` (6) and 9 others, player 1's four cities, and player
0's capital, which is the white one: the console is player 0 (as
`world::CONSOLE`), and a city of the console's in its selection is
`0xffffffff`. No blip of player 0's nine units is drawn (4593c).

**`add_blip@008ce500(x, y, fill, outline, w, h, shape, layer, z)`**, off
the listing (the decompile loses the vertex arguments, which ride in
`xmm1`–`xmm3` to `Vert4Array::add@0045c610`):
- *The centre.* The world point through the minimap camera's
  `to_screen_matrix` (`+0xa48`; `x·m0 + y·m4 + m12` over `x·m3 + y·m7 +
  m15`), then `cx = x_off + w_half·nx − 0.5`, `cy = y_off − h_half·ny −
  0.5` (`8ce509`–`8ce654`). `render_blips` sets `w_half` and `h_half` to
  half the window's width and height, `x_off` to its left plus `w_half`,
  `y_off` to its top plus `h_half` less one. On the packet: 158, 79, 484
  and 988 (`+0x1344`, `+0x1348`, `+0x134c`, `+0x1350`), which is the
  rectangle (326, 910) to (643, 1069), `minimap::QUAD`'s bounds.
- *The shape.* Anything but 1 or 6 becomes 0 (`8ce65a`–`8ce664`,
  `cmovne`): the jump table's cases 2 to 5 are unreachable.
- *Shape 0, a fill other than `BLACK`* (`8ced67`–`8cf0ae`): one quad,
  `(cx − w/2 − 1, cy − h/2 − 1)` to `(cx + w/2 + 1, cy + h/2 + 1)`, its
  texcoords the size's atlas rectangle (below), its four colours the
  fill. The outline is not used.
- *Shape 0, the fill `BLACK`* (`8cf0b1`): the same outer quad in the
  outline's colour, then `(cx ± w/2, cy ± h/2)` in `BLACK`, every
  texcoord `(0.1, 0.1)` (`0x3dcccccd`), a white texel.
- *Shape 1* (`8ce6b3`–`8ce736`): a triangle, `(cx, cy − h/2)`,
  `(cx + w/2, cy + h/2)`, `(cx − w/2, cy + h/2)` and the last again.
  Ships (types `0x32` to `0x35`) and city-part buildings take it; none is
  on the frame. *Shape 6* is not read.
- *The atlas.* `WorldMap::init@008d2160` loads `effects_graphics.xml`'s
  `<BLIPMAP texture=".\art\blipmap.tga">` and, per `<SIZE size xoffset
  yoffset>`, the rectangle `x/W` to `(x + s + 2)/W`, `y/H` to `(y + s +
  2)/H`; a size with no entry (4, 5, 7) keeps (0, 0, 1, 1). The install's
  sizes: 1 at (9, 7), 2 at (16, 4), 3 at (16, 0), 6 at (9, 0), 8 at
  (0, 0). `blipmap.tga` is 32 × 16, RLE, bottom-up; read top-down each
  size is an `(s + 2)`-square box, a black rim around white. The packet's
  texcoords are these to the digit, e.g. size 2 (0.5, 0.25)–(0.625, 0.5).
  So a blip is the fill inside a one-pixel black rim.
- *The state.* `blip_render_state` is `RenderState::init@00535ba0`'s
  defaults but `zfunc` `CMP_ALWAYS` (`WorldMap::init@008d2cd0`): texture
  × vertex colour, opaque (`ONE`, `ZERO`), point-filtered.

**On the photograph** two things the state does not say:
- *Pixel centres sit on the integers* (D3D9's rule). The fish at x0
  542.25 covers x 543 to 546; centres at `i + 0.5` would give 542 to 545.
  This bears on the border a pixel off (4588c).
- *The atlas is sampled bilinearly.* The lavender good at x 414.97 to
  419.97 has its rim columns 415 and 419 at (76, 75, 120), 0.47 of its
  fill: texel 16 (black) blended with texel 15, the size-6 box's white
  inside. Its top row 943 is (14, 14, 23), 0.09 of the fill.

**The arms, named (item 4596).** *Opus 5.5; the ledger:
`docs/journal/2026-11-23-item-4596.md`.* The slots `vtables.txt` folds
are named by the PDB's method records (`LF_ONEMETHOD`, `vftable offset`,
walked through each class's primary bases). On the object they are
`SubObjectData`'s: `+0x18` `is_unit`, `+0x2c` `is_wonder`, `+0x3c`
`get_buildc`, `+0x40` `get_wallc`, `+0x48` `is_seen`, `+0x4c`
`is_active`, `+0x50` `is_started`; `ObjectData`'s `+0xbc` `is_on_map`,
`+0xe8` `is_captain`. On the type: `TypeData`'s `+0x60` `is`, `+0x90`
`is_gather_type`, `+0x94` `is_flat`; `ObjectTypeData`'s `+0xfc`
`is_fort`, `+0x10c` `is_siege`, `+0x130` `is_caravan`.
`render_blips@008cc700` builds layers 0, 1, 3 and then 2.
- *Visible*, in every arm: `is_seen(console)`, or `semaphore[0] & 0x42`,
  or the console's player flags `0x100` or `0xd0` (an observer) unless
  `semaphore[0] & 4` with `info.flags & 0x80`.
- *Goods* (layer 1): alive, visible, and `type_avail(console, ty, 1)`
  unless `semaphore[1] & 8`. `OIL` (5) is fill `BLACK`, outline `WHITE`,
  size 3; `BASE_RARE` (6, fish) and `WHALES` (`0x1f`) `RARE_SEA_COLOR`,
  sizes 2 and 3; the rest `RARE_LAND_COLOR`, size 3. Each may add a
  layer-4 flash for the selected merchant or fishing boat.
- *Units* (layer 3, rebuilt every frame): per player whose leader is
  alive, every unit alive, `is_on_map` (`inside_up`'s top bit), visible
  and `is_captain` (`o_up`'s top bit, the sim's `Unit::captain`). One
  more skip: walking `up`/`up_who` (`ObjectData +0x2a`, `+0x3f`), a live
  `is_unit` captain above it. The colour is the owner's
  `TeamColor::get_border`, `0xffffffff` for the console's unit in its
  selection. Under `stat_mode` 0 the size is 2 (2 or 3 blinking for the
  console's `is(0x45)`). The shape is 4 for `is_siege`, 3 for the type's
  `+0x2c8 & 0x10000`, 1 at size 1 for ships (`0x32` to `0x35`), 5 for a
  caravan: all but 1 become 0. A unit whose current order answers its
  slot `+0x18` is skipped while `graphic_tick & 8`.
- *Buildings* (layer 2), per player, every building alive and visible.
  An unseen one is still drawn when it `is_wonder`, its flags lack
  `0x20`, its type is not `is_fort` and its wall record `is_started`.
  Skipped: a type both `is_gather_type` and `is_flat` (the farms), and
  flags `0x20` with `is_active`. The colour is as the units'. A tower
  (`is(0x1b7)`, `TOWER`'s lineage) lays a white size-3 quad, then its
  colour at size 3 (the packet's two "white beneath"). Otherwise
  `is_wonder` is the triangle, size 2, 3 when `is_active`; else
  `is_fort` size 3; else size 2.
- *Cities* (layer 2, after every building): alive and visible, size 6,
  the owner's colour or `0xffffffff` for the console's city in its
  selection. A stranger's city marked for the console (`+0x68`) under
  `elimination` 1 or 2 adds a flash on layer 4 and a white size 8.
- *The triangle's texcoords* are all `(0.1, 0.1)`: the four
  `Vert2Array::add` calls at `8ce77c`–`8ce7c2` load `.rdata` `0xb69468`,
  `0x3dcccccd`.
- *The probe.* `tools/render/blips_packet.py` prints the window, the
  camera's matrix and every quad's four vertices, texcoords and colours as
  IEEE bits. On run1564 it wrote
  `~/ron-data/lab-experiments/2026-11-23-item-4596/run1564-blips.txt`:
  118 quads, each vertex order top-left, top-right, bottom-right,
  bottom-left, window `158 79 484 988`, and the build's oracle.

**Built (item 4601).** *Opus 5.5; the ledger:
`docs/journal/2026-11-23-item-4601.md`.* `minimap::blips` lays the five
layers off `runner.sim()` and draws them in `overlays`, between the
borders and the view's rectangle. Its test holds run1564's packet quad
for quad: 118 of 118, each rectangle within 0.01 and every colour and
texcoord exact, on the world at the photograph's frame (`PHOTO_FRAME`
+ 1, where every other run1564 row reads it; at 3294 the units have moved
on). Four predicates the reading above did not settle, each settled by
the packet:
- *The filter is `stat_mode` 1* (`player_profile.prefs`, the minimap's
  mode). A unit is drawn only when its type is combat-role (`+0x2c8 &
  0x10000`). A building is drawn only when its type attacks (`+0x1e8`) or
  its line's basic type is `MILITARY_TRAINER` (`+0x2c0 & 0x40000000`,
  `8cd944`–`8cda6d`). No citizen, scout, farm, temple or city part has a
  blip on the packet. That settles 4593c: player 0's nine units are eight
  type 50 and one type 75, none of them combat-role. Under mode 0 the test
  parts on 16 buildings and 35 units.
- *The console sees everything.* The packet draws all 15 live goody boxes
  and all 36 goods, where the console's own fog has seen none. Run1564's
  console has player flags 7 (its gamelog's `BEGIN PLAYER`), neither
  `0x100` nor `0xd0`, so `semaphore[0] & 0x42` must be set. The sim does
  not carry it; `World::sees_all` reads it off `World::fog` (§3.32.3).
- *The chain.* `up`/`up_who` are the cell's object chain
  (`ObjectChain`). Our unit 0/0 holds `up 23`, `up_who 1`, as the dump
  does.
- *The blink.* `UnitOrder::is_attack` is the order's slot `+0x18` (the
  PDB's `LF_ONEMETHOD`, `vftable offset = 24`). Three of player 1's
  attackers at player 0's capital have no blip, so the packet's
  `graphic_tick & 8` was set.

The window, the projection, the atlas's rectangles, oil's two quads and
the city's size 6 are as read above, and the packet agrees with all of
them.

**Not established.**
- The predicates the frame does not exercise: ~~`stat_mode` 1, 2 and 6~~
  (the nine pages run, item 5589, `docs/CLIENT_INPUT.md` §137.2),
  the selection's white on a unit, the idle flash, layer 4, and the
  ~~visibility test under the fog~~ (§3.32.3). ~~The building arms' slots~~: named
  (item 4596, above). ~~Not built (4596a)~~: built (item 4601, above),
  ~~under mode 1 alone~~ under every page (item 5589).
- ~~The captures' `stat_mode` and `semaphore[0]` are inferred from the
  packet and not read (4601a)~~: read off run1564's packet (item 4603,
  §3.34): `stat_mode` 1, `semaphore` byte 0 0x0a (`& 0x42` set), and the
  blink is the drawn tick's bit 3 (175 & 8), each an assertion.
  `graphic_tick` is taken in the live client as the frame's bit 3, which
  is not established: on run1564 the tick runs at about one per twenty
  frames (§3.34).
- The triangle's colour count: `8ce7c7` pushes 3 with the fill to the
  colour array's add, for four vertices.
- The minimap camera's scale off run1564's map: there `m13/m15` is
  1.0029883, and `init_camera@008cbb10` is not followed to it.
- On the photograph the blue team's fill reads (42, 24, 255) where the
  packet's vertex colour is (0, 0, 255): the grab's display-profile round
  trip (`docs/RUNS.md`, run1564). Red differs by 42, past the row's 32
  (4593b).

## 3.34 The minimap's pings (item 4603)

*2026-11-23, Opus 5.5; the ledger: `docs/journal/2026-11-23-item-4603.md`.
Built and held to the packet, 11 of 11 squares; fed from our sim's alert
stream by item 4605 (`docs/journal/2026-11-23-item-4605.md`), which equals
the packet's entries. The probe's output is under
`~/ron-data/lab-experiments/2026-11-23-item-4603/`.*

**What `render_ping@008ca6d0` draws.** It is the last of `on_redraw`'s
draws, and it walks the message window's `events` (`MessageWin +0x48c`, a
`MessageWinList`: count `+0x10`, head `+0x14`; a node's `next` `+0x0`,
`data` `+0x8`). Each entry is a `MessageWinEntry`: `x` `+0x4`, `y` `+0x8`,
`frame` `+0xc`, `ping` `+0x10`, `ping_stamp` `+0x18` (a `graphic_tick`),
`ping_times` `+0x1c`, `doober` `+0x20` and `color` `+0x68`.
`add_event@007e9b70` and `add_message@007e9fb0` stamp `graphic_tick`,
except for `ping` -4, which takes the frame.
- *Skipped:* `ping` 0.
- *-4:* the circle (`draw_minimap_circle@008c84a0`).
- *Any other kind:* drawn while `elapsed / 8 < (k + 1) · ping_times`,
  `elapsed` being `graphic_tick − ping_stamp` and `k` 1, or twice the
  doober. A dead entry has its `ping` zeroed.
- *The phase:* `(8 − elapsed % 8) · 0.125`. It starts at 1 and falls by
  an eighth a tick, round and round.
- *The kind picks the `TexPing`:* -10 attack, -8 wonder, -9 resource, -6
  citylost, -7 citywon, -2 and -3 waypoint, and the rest default.
  `init_texture_pings@008c9960` reads them off `effects_graphics.xml`'s
  `<MINIMAP>`, one `<PING>` each. A phase's texture is numbered by its
  path's first appearance.

After the events, `render_ping` also draws:
- the selection's gather lines and `draw_type_circle@008c89c0`;
- the drop type;
- the scene's own pings (`Scene +0x230`);
- the ping splines (`ping_spline_gen +0x178`).

Then `render_texture_pings@008c8dc0` draws each texture's squares and
zeroes the counts, but not the data.

**`add_texture_ping@008c8f70`.** Each phase whose span holds the phase
`p` (`end ≤ p ≤ start`) adds one square.
- *Where:* at the entry's point through `world_to_console@00583840`
  onto `map_rect`, rounded half up, plus the window's place.
- *The half side:* the background's `Texture::get_width@0041ed20` over
  16, which is 256 → 16. A scaling phase multiplies it by
  `(1 − (1 − p) · scalespeed) · scaleby`.
- *The turn:* a turning ping turns `(1 − p) · 360 · rotate_speed` whole
  degrees, its corner `(dx, dy)` going to `(dx cos a + dy sin a,
  −dx sin a + dy cos a)`.
- *The colour:* the phase's, or the entry's where the phase's is 0.
- *The alpha:* 255 for a phase that does not fade. A fading phase rises
  from 0 to 255 over its span's first half and falls back over its
  second: `t = (p − start)/(end − start)`, `2·255·t` below a half, else
  `2·255·(1 − t)`, truncated.
- *The six vertices:* top-left, top-right, bottom-right, bottom-left,
  top-left, bottom-right, with texcoords on the unit square's corners.
- *The state* (`tex_ping_rs`, `WorldMap::init@008d2cd0`): colour
  `SELECTARG2` (the diffuse), alpha `MODULATE` (texture times the
  diffuse), blended `SRCALPHA`, `INVSRCALPHA`.

**On run1564's packet** (`tools/render/pings_packet.py`): `graphic_tick`
is 177. There are eleven entries:
- two attacks at stamp 175 (frames 3269 and 3266; one at slot 0's
  capital);
- three wonders, at stamps 158, 155 and 110, all three at player 1's
  base;
- the capital's loss and its attack at 136;
- two default pings, at 136 and 131;
- two of no ping.

The scene's pings and the splines are empty. The textures' arrays still
hold the last drawn squares, and exactly one tick between the newest stamp
and the packet's own lays them all: **175**. That gives 5 squares on
texture 0, one each on 1 to 3, and the three turned wonders on 4 (at 11,
45 and 11 degrees), every vertex within 0.01 and every colour exact. So the
last minimap the process drew was two ticks before the packet. The
photograph's pings are that tick's, to the eye. The tick runs at about
one per twenty frames: stamps 136 at frame 2482 and 175 at 3269.

**`map_rect`.** The ping's point is not the quad's own mapping
(`to_screen`, which parts by a pixel either way on 54 vertices). It is the
minimap camera's projection onto a 317 × 159 rectangle at (326, 910), the
quad's bounds. That is the one rectangle of 314 to 319 by 156 to 161 at
(324..328, 908..912) that places all six pinging entries.

**4601a, read off the same packet.** `player_profile.prefs.stat_mode`
(`0x00ecd074`) is 1. The game's `semaphore` (`Game +0x814`, a
`BitMask<256>` whose bytes sit at its `+0xc`) has byte 0 0x0a, so
`& 0x42` is set, and byte 1 0x01. The blink is 175's bit 3. All three are
the blips' assumptions, asserted (`the_packet_s_profile_is_the_blips_assumptions`).

**Built (item 4603).** `minimap::pings` builds the squares from the
entries and a tick (`build`) and draws them (`draw`: the texture
bilinear, as the blips' atlas; one layer a square and an alpha, in draw
order). `overlays` draws them last.

**Fed (item 4605).** The sim raises each entry where the original calls
the message window: an append-only log, `sim::observe::alerts`, read
through `Sim::observe_alerts` and by nothing in the sim. An alert keeps the
writer's `ping`, point, frame, `ping_times` argument, radius, colour
(white or a player's neon) and the mask of players its console gate would
tell. `pings::entries` keeps the console's, newest first, and resolves
`ping_times` at `message_length` 5. The writers:
- *The attack, -10* (`Object::do_damage@0064a480`), on the stamps
  `city_alarm` already writes, when one crosses 300 frames: the capital's
  (`capital_stamp`), the city's heavy (`attack_stamp`) and light
  (`raid_stamp`) arms tell the victim; the ally step tells its allies; the
  territory step tells the victim if the striker is not its ally.
- *A city lost or won, -6 and -7* (`do_damage`'s tail): on
  `reduce_stamp`'s write, -6 to the victim and -7 to the striker, in the
  striker's neon.
- *A wonder begun, -8* (`Build::start@006273a0:137`, `do_construct`'s
  `start(1)`): a visible wonder tells everyone, in the owner's neon. *A
  wonder finished, -8* (`Build::activate@00623e20:1782`): everyone.
- *The nuke*: -1 at the silo on launch (`do_missile_launch:74`), -4 at
  the landing (`Ammo::init@0067bbf0:652`; times the spline's points less
  one, radius the width `<< 8`), -1 at the blast (`Ammo::do_damage@00678060:288`).

**On run1564, our stream is the packet's.** At 3279 the console's alerts
are the packet's nine pinging entries, and the dead -4 at 2363, kind for
kind: point, frame, stamp, times, colour and radius. The stamps are laid on
the capture's clock: the packet's own (frame, stamp) pairs, straight
between them, since `graphic_tick` is the wall clock (`Game::loop_render`,
one a `0x42` ms) and the take ran at about eighteen frames a tick. The
packet's one entry ours lacks is a text message with no ping, at player 1's
base on 1881 (4605a). `RUN1564_3279_MINIMAP` reads 3,002 → 3,213 within
32 (+211), the packet's own entries' figure. The live client lays the
stream at one tick a frame.

**Not established.**
- The default pings' (-1) other sources, and the rare (-9,
  `World::reveal_fog`), are not built; none other is on the packet.
- The scout arm of the territory step (`ping_times` -1), a city lost seen
  by an ally, a non-nuke missile's launch, the wonder's capture, and
  `Build::activate`'s `announce`, taken to be `counted` (4605b).
- The -6/-7 colour is the striker's neon by the decompile's `get_neon`
  argument, held to one take where the striker is player 1.
- The circle (-4) is not drawn, nor the doober's boxes, the selection's
  lines and type circles, the scene's pings or the splines.
- The texture's filter: `tex_ping_rs` keeps `RenderState::init@00535ba0`'s
  point filter. It is sampled bilinearly as the blips' atlas is on the
  photograph (§3.33), and this is not held to a pixel.
- `map_rect` on another frame size: run1564's is the quad's bounds.
- The live client's tick: one a frame is the play speed's, not a clock.

## 4. The stack

The rule is `CLAUDE.md`'s **earn every dependency**: a crate enters when it
has real code, not in anticipation. The `sim` crate has no dependencies at
all. `rondata` has four: `flate2`, `lz4_flex`, `roxmltree` and `fixed`.

### 4.1 The options

**A. A browser client fed by a replay export.** This is what the lab viewer
already is: an HTML file with embedded JSON, drawn on a canvas, with no
network requests (`docs/DEBUG_VIEWER.md` §1–§2).

- *For:* no new Rust dependency, and it already exists.
- *Against:* it is a file, not a client. Exports are bounded at 200 records
  and 64 MiB. A three-dimensional model would mean writing WebGL in
  hand-rolled JavaScript with no libraries, because the page loads nothing
  external.
- *A variant:* compile `sim` to WebAssembly and run it live in the page. The
  crate has no dependencies, and its only operating-system calls are debug
  environment reads (`RON_DEBUG_*`, `RON_TURN_TABLE`). So
  `wasm32-unknown-unknown` is plausible. **It has not been tried.**

**B. A native two-dimensional isometric first pass** (sprites or flat shapes
through a small framebuffer crate).

- *For:* few dependencies, quick to a first image.
- *Against:* the original is three-dimensional. Its figures are `.BH3`
  meshes posed by `.BHa` animations, and its camera tilts and zooms
  (`Camera::adjust_tilt`, `Camera::zoom_to_level`). A sprite pass would be
  thrown away the day the first mesh draws, and it cannot be put in register
  with a tilting camera without reproducing the camera anyway.

**C. A native window with `wgpu`** (with `winit` for the window): Metal on
this machine, and Vulkan or Direct3D elsewhere.

- *For:* it is where three-dimensional meshes, the original's camera and
  phase 6's new art all end up.
- *Against:* it is the largest dependency tree the workspace would take on,
  around a hundred transitive crates. It buys nothing until there is a mesh
  to draw.

### 4.2 The recommendation

**Choice: no graphics dependency for the first three items, then C.**

- The counter (§5) is **headless**. The camera, projection, drawn set and
  draw list are pure functions in a new `render` crate that depends on `sim`
  and `rondata` only, and they run in `cargo test` with no display.
- The lab viewer stays the place to *look* at a disagreement while that is
  built. Teaching it to draw the client's draw list beside the original's
  reference is a small change to an existing diagnostic, not a new stack.
- **`wgpu` and `winit` are earned by the first decoded mesh** (§6, item 5),
  in a separate `client` binary crate. *Earned by item 4036 (§3.6): `wgpu`
  30 and `winit` 0.30; the lockfile grew by about 230 crates, all of them
  under `client`.* That keeps the testable core free of
  graphics, which is the same split as `sim` and `rondata` one level up.

*Alternative 1:* grow option A into the client. That is cheapest now, but it
ends in a JavaScript renderer the Rust core cannot test.

*Alternative 2:* B as a stepping stone. It costs an item and leaves nothing
behind.

*Alternative 3:* C from the first item. Then the dependency arrives an item
or two before anything uses it, which is what "earn every dependency" rules
out.

### 4.3 What the first dependency buys

`wgpu` buys: drawing the decoded `.BH3` meshes at their simulated positions
under a camera already proven in register (§5); terrain as a lit heightfield
from `tile_z` and the corner grid; and the eventual art swap, at no cost to
the core. `winit` buys a window and a camera the user can pan. Neither enters
`sim`, and neither enters `render`.

## 5. The counter

The loop books only what names a score (`CLAUDE.md`, working agreement). The
renderer needs a number a test can pin, a floor that can only rise, and a
denominator that comes from outside the work. Here are three candidates and a
recommendation.

## 5.1 Candidate A: frames in register

**Definition.** On a pinned capture, the client is driven by the free runner
(§2.4) from the start dump and the order stream. Score the consecutive
logged frames from frame 0 on which two things hold:

- every object the client draws has its integer screen anchor within **1
  pixel** of the original's projection (§3.3, rung 1) of the dumped position;
- the drawn set equals the original's (§3.3, rung 2).

Both are taken at a pinned camera and a pinned resolution.

**It measures:** that the snapshot is complete and faithful, and that the
camera, the heights and the visibility set are right.

**It does not measure:** anything about appearance. And it **saturates**:
once the projection matches, every frame of a lockstep capture agrees,
because the positions already did. It is a step function that moves from 0
to the capture's length in one or two items, and then has nothing left to
steer.

**Choice: a 1-pixel tolerance**, because both sides project the same
integers and only rounding separates them. *Alternative:* a tolerance in
world units, which is independent of the camera but hides a wrong zoom.

## 5.2 Candidate B: asset files decoded

**Definition.** The count of the install's files of each kind that decode
under a self-checking reader. The denominators are the counts in §3.2:
2,062 `.bha`, 1,847 `.bh3` and 2,901 `.tga`.

**It measures:** format coverage, with a denominator nobody chose.

**It does not measure:** whether anything is drawn, or drawn in the right
place. It also counts files the game never loads, such as editor leftovers,
the same as the citizen's walk.

## 5.3 Candidate C: scene silhouettes against the original's frame

**Definition.** For each pinned (capture, frame, camera), the overlap of
per-object footprints between the client's frame and the original's
screenshot, above a threshold.

**It measures:** what a player would see.

**It does not measure** anything until art is drawn; each point is a
capture, with §3.3's noise.

**The first row** (4038, `render::silhouette`, `client::silhouette`): 7 of
23 on the Aztec Modern pair's frame 3294 at run1559b's camera
(`RUN1559B_3294_MASKED`). **The photograph shows frame 3279** (4073): 16 of
24 there (`RUN1559B_3279_MASKED`); run1441's camera 0 of 24. The other
rows are their pins'.
- *Ours.* Each drawn object's world-space triangles are rasterized on the
  CPU with the client shader's arithmetic into a buffer of object keys,
  the nearest winning by camera-space depth.
- *The original's.* The photograph has no object ids, so its footprint is
  read by colour. Each object we draw gets a window: its pixels plus 6.
  A 6-pixel ring outside the window, where none of our objects lies, is
  taken as the ground. Its colours are binned at 32 levels a channel and
  dilated by one bin; a window pixel not of the ground's colours is the
  original's footprint. Both footprints are the whole scene's in the
  window: the photograph cannot say whose a crowd's pixel is.
- *The score.* An object counts when the intersection over union reaches
  0.5. An object is not scored when its ring meets the frame's edge or
  the interface (eleven rectangles by eye), or it shows under 40 pixels.
- *Made to fail.* run1441's camera, 0 of 25 (`RUN1441_CAMERA_3294`).
- *The second reader* (item 4071): a mask traced by hand on the photograph
  (`TRACED`, `Reader::Mask`), which reads neither our draw nor a colour,
  pinned before its first count. It reads both bare windows (`BARE`) empty
  and agrees with colour where colour passes. A robust ring is refused
  (`ROBUST_BARE`). The trace holds for this photograph alone (4071a).
- *The photograph's frame* (item 4073): the movers project nearest the
  photograph at **3279**, 3.0, 5.1 and 3.2 px (`PHOTO_FRAME`,
  `PHOTO_ANCHORS`, asserted), not the paused 3294 (4073a).
- *A traced region* (item 4077; the rule written before its count). An
  object's window and ring hold four kinds of pixel: (1) under an
  `INTERFACE` rectangle, neither ground nor footprint: left out of ours,
  theirs and the ground, since the photograph cannot know what it covers;
  (2) inside a trace of its own: its footprint; (3) inside another's
  trace: neither, else the traced object scores twice; (4) elsewhere: by
  colour, the ground the ring's kind-4 pixels where none of ours lies.
  Not scored: a ring at the frame's edge, or under 40 pixels outside the
  interface. Every trace is named by its object (`Reader::Traced`).
  Rejected: kind (3) as footprint, and the interface as before.
- **The row on the default draw**, the buildings as their sprites, by
  item 4077's reader (`RUN1559B_3279_TRACED`): **33 of 33** (4095;
  3279 whole 31, `_CURRENT`); its steps (4077–4095) are the
  pin's comment and the journals; treeless 30 of 33; run1441's camera
  0 of 32. The
  `RUN1559B_3279_*` rows above are the `zbuffer` draw's, kept by name.
- *The trees* (4080, before its count; §3.7). A tree hides what is
  behind it; its pixel is the ground's; it is never scored. Rejected:
  `TreePixels::Scene`.
- *The leaves* (4082, before its count; §3.7). A tree's fragment is kept
  where its bilinear texel alpha exceeds 0, culled counter-clockwise
  (`Leaves::Alpha`). Rejected: `Leaves::Solid`. The window does not cut.
- *The silhouettes* (4085, before its count; §3.7). Where a tree or a
  sprite is nearer than a land figure, the pixel is the figure's and the
  nearer depth stays; figures keep depth order among themselves
  (`Silhouettes::Drawn`; `render_states[1]`, 4085's journal).
  Rejected: `Silhouettes::None`.
- *The tilt* (4089, before its count; §3.7). A figure of `CAT` Mech or
  Artillery (`+0x14` 2, 3) turns by `misc_rot`, before its facing, to the
  negated `WorldData::find_slope_normal` at its point, taken whole, when
  that z is under 0.999 (`Tilt::Target`). Beside it: the ease at a draw a
  frame from 3200 (`Tilt::Eased`); kept, `Tilt::Level`.
- *The point* (4095, before its count). 3280's slots, clocks and
  facings at the 3279 points (`Blend::Last`).
- *The colour reader* (4099, before its count; `Hue`). On the row's
  draw, each object's pixels its own key holds that the traced reader
  calls the original's (kinds 2, 4); dark ones (sum under 60) left out.
  Each side as (r, g) / (r + g + b), which a white light's strength does
  not move; ours the texel, unlit. A pixel agrees within 0.05; an object
  passes on 40 lit pixels, half agreeing. **11 of 33** (`_TEXEL`), the
  tint's 2; run1441's camera 0. Texcoords as stored.
- *The team colour* (4102, before its count). The texel is
  `t·α + c·(1 − α)`, `c` the owner's `TEAM_UNIT` (`render_states[0]`'s
  `TOP_BLENDTEXTUREALPHA`); a reading, one photograph: **15 of 33**.
- *The silhouette's colour* (4103, before its count). A silhouette's
  pixel is `c·a + n·(1 − a)`, `c` the owner's `TEAM_UNIT`, `a` 128/255,
  `n` the nearer tree's texel or sprite's pixel (`render_states[1]`'s
  `SELECTARG2(TFACTOR)`); a reading, one photograph: **18 of 33**.
- *The buildings' team colour* (4438, before its count). A building's
  sprite texels at alpha 248 (§3.28's first `_NONQUAD` draw) are
  `MODULATE4X(TEXTURE, CURRENT)`, `4·t·d` saturated, before the fake
  light. `d` is the vertex colour: `GraphicPieces::draw_build@008e7610`
  writes the owner's `TeamColor::get_build` to `build_sprite_color`, and
  `SpriteMethod::execute@0091ca30` hands it to the sprite before
  `Sprite::draw`. `TEAM_BUILD` is `TeamColor::build` (`+0x10`) of the
  eight, as run1559b's packet holds them (player 0's (102, 0, 0)). *The
  rows*, on the client's still: the mask is geometry, a building's own
  key's pixels at a 248 texel outside the interface. Per pixel,
  chromaticity within 0.05 (`RUN1559B_3279_BUILDINGS_TEAM`): 0/2001
  6 → 22 of 55, 0/2000 **243 → 73** of 656 → 654. That is a named fall:
  the band is two or three pixels tall and the photograph's is blended
  into the roof by its FXAA (4168b), mean (97, 47, 34) against ours'
  (108, 16, 8). The second reader, committed after that was seen: a
  pixel is red when its r is over half its sum
  (`RUN1559B_3279_BUILDINGS_RED`), **0 → 49 of 49 and 0 → 360 of 371**.
  The draw before is `World::team_trim` off. *Not established:* the
  `whom` flash and the `graphic_tick` colour `draw_build` also writes;
  `get_build`'s relative colours under the profile's 0x100 preference;
  the plaza's red kerb, drawn in theirs and not in ours (4438a); on
  run1715 (Teayo), the plaza's paving grey-green in theirs and beige in
  ours (4433a), and at the view's left edge, x 0–100, y 570–700, a
  finished hut in theirs where ours draws blue planes and a citizen (4433b).
- *The constants* and interface are this frame's, pinned, never tuned
  to a count (the inputs: 4089's journal).

## 5.4 Recommended: pieces in register, K of M

**Definition.**

- **M** is the set of distinct graphic pieces (`gpiece`) the simulation's
  own run of the pinned captures plays, plus the building types those
  captures' dumps hold. The pieces are the simulation's, because only a
  `DUMP_ALL` dump prints `gpiece` (ANIM §1). They are checked against every
  `DUMP_ALL` dump of the same lobby on disk, where the two must agree. So M
  is counted from what the games show, not chosen.
- A piece **counts toward K** when two things hold:
  1. its `.BH3` model, and every `.BHa` its captured animation slots name,
     decode under the self-checking readers;
  2. on every logged frame of every pinned capture where an object plays it,
     that object's draw-list entry is in register in candidate A's sense.

*Ruled by item 4028; confirmed by the seventy-fifth steering pass (2026-11-09, `docs/DECISIONS.md` entry 115): condition 1 is the definition's own words read on what the run shows, and a building that is decoded but not drawn is not in register — nothing is stubbed true.*
- **Condition 1 is read on the slots the run plays**, as written. A slot
  the run never shows the piece in is not drawn, so its file is not asked
  (`PieceDecoding::decodes_on`, with slots from the runner's scenes, which
  equal the harness's). `artdata::PIECES_DECODING` stays the stricter
  count over every slot of every entry.
- **A building type's condition 1** holds when every piece the dumps print
  for it names a `<BUILD>` and decodes:
  - its `zbuffer` `.bh3`;
  - its own `anim`;
  - each `EXISTEVENT` addon's model and `anim` (`docs/FORMATS.md`, "The
    gaia pieces and the building pieces").

  An entry that names no model does not meet it: an empty list is not a
  decode.
- **The farm (type 417) is held to the files its own pass draws it
  from** (item 4037). Its `<BUILD>` names nothing. `FarmsOut::draw
  @008d75f0` builds a wheat field instead, from the `<FARM>` element and
  the tileset's wheat image (`docs/FORMATS.md`, the building pieces).
  So its condition 1 is that element read whole and that image decoding
  under `render::tga` (`artdata::farm_decoding`), on the tileset the
  lobby drew. The `<FARM>`'s own `texture=` is read and dropped by the
  loader, so it is not asked.
- **A building type's condition 2 is unmet, not vacuous**:
  - the dumps print every building's position on the logged frames, so
    there is a dumped frame to compare against;
  - ~~but the draw list carries no building entry to put in register.~~
    Since item 4035 it does (§3.5): a type is in register when every
    record of it the dumps print is drawn by both sides or neither and,
    drawn, sits within one pixel with the dump's piece.
  - **And only on records some side draws** (Loop 4049): a record drawn
    by neither must still agree, but it is no evidence of register. A
    type every record of which is drawn by neither is not in register,
    and the test names it (`types_in_register`, with each type's drawn
    count printed beside its records).

  A decoded building earns K only then. Nothing is stubbed true.

**The shape.** It reads like the rubric's "unit types seen 296 of 302". It
has a denominator from the oracle's own files. It rises one piece at a time,
so it steers for many items. And it embeds candidate A as its per-piece
condition, so frames in register is checked on every gate without being the
headline.

**Pinned** in a `render` test, with the scoreboard line parsed the way
`rondata::diff` parses the queue's. The queue's line is
`Renderer: K <k> of M <m> · frames <a> of <b> · pieces <c> of <d>`, built
from the pins by `rondata::diff::floors::renderer_line` and held by
`the_handoff_s_renderer_line_is_the_pinned_counter`, a commander's line.

**It measures:** that the client can resolve, decode and place everything the
scored games show.

**It does not measure:** textures, lighting, the correctness of an animation
pose beyond its frame index, the terrain's look, or any interface.

**The terrain is outside M** and has its own binary condition: the
heightfield's projected corner points are in register at the pinned camera.
*Pinned since item 4036 (§3.6): 3 of 3 frames, 174,243 of 174,243
corners.*

**Counted (item 4020, `rondata::free::tests`; re-counted by 4026).** On
`GreatLakesAztecModern`:
- **M = 59** (`RENDER_M`): 38 pieces the runner's 3,391 scenes play, with
  `-1` (no piece) left out, plus the 21 building types (`orig_type`) the
  lobby's three captures hold. 4020 counted 39 and M = 60. Piece 265 was
  played only by a unit at no health, which the door no longer reports
  (§2.3).
- **K = 58 of M's 59** (`RENDER_K`, the sum of `RENDER_K_PIECES` and
  `RENDER_K_BUILDINGS`, §3.5; 29 at item 4026, 31 at 4027, 38 at 4028, 58
  at 4035), with both conditions live:
  - 38 of the 38 pieces decode (condition 1, on the slots played);
  - all 38 are in register on every logged frame they are played on
    (condition 2). Item 4027 brought in pieces 232 and 11264.
  - ~~The 21 building types have neither a decoder nor a dumped frame, so
    they count toward no K.~~ Since item 4028, 20 of the 21 building types
    decode (`M_BUILDING_TYPES_DECODING`: 25 pieces, 80 files). ~~They count
    toward no K, because the draw list does not carry them (the ruling
    above).~~ Since item 4035 ~~all 21~~ are in register (§3.5), and the 20
    that decode count: `RENDER_K_BUILDINGS` 20. ~~The farm is short on
    condition 1 alone: its `<BUILD>` names no model (item 4037's).~~
  - Since item 4037, **21 of 21 decode** (81 files; the farm from
    `farm_wheat_1.tga`, `early_autumn`'s), and **20 of 21 are in
    register**. The farm's 402 dumped records were "drawn by neither",
    but only because `WallOut::draw` skips a finished farm. The original
    draws every one of them through `FarmsOut::draw`, and the draw list
    carries no wheat field. Counting it would stub condition 2 true, so
    it is out: `RENDER_K_BUILDINGS` (20, 21, 20, 21), K unchanged at 58.
    ~~The field's entry is parked (4037a).~~
  - Since item 4048, **21 of 21 in register**: the draw list carries the
    wheat field (§3.5), and the 402 farm records are drawn by both sides,
    all in register — `RENDER_K_BUILDINGS` (21, 21, 21, 21), **K 59 of M
    59**. ~~Every record counted is drawn (Loop 4049's rule).~~
  - Loop 4049 measured that rule, and it does not hold for four types:
    the Redoubt (446, 192 records), Hanging Gardens (528, 96), Terra
    Cotta Army (529, 96) and Angkor Wat (535, 8) are under construction
    on every dumped frame, below the share `WallOut::draw` draws a piece
    at, so neither side draws any record of them. The original draws
    their scaffold in `WallOut::draw_overlays@00641600`
    (`GraphicPieces::draw_scaffold@00907420`), which the draw list does
    not carry: the farm's shape before 4048. Under the rule the test
    reads `RENDER_K_BUILDINGS` (17, 21, 17, 21), K 55. **The seventy-sixth
    pass re-pinned it: K 55 of M 59** (`docs/DECISIONS.md` entry 116), a
    named fall of the counter and not of the picture, and the scaffold in
    the draw list is item 4061.
  - Since item 4061, **21 of 21 in register** again: the draw list carries
    the foundation and the scaffold (§3.5), every record of the four is
    drawn by both sides, and `RENDER_K_BUILDINGS` reads (21, 21, 21, 21),
    **K 59 of M 59**, under the rule that can fail.
- **The dumps check every figure they print a `gpiece` for.** Only the
  `DUMP_ALL` states print one: run1428's two, and run1429's start block.
  That is 306 figures on the map, all 306 agreeing, and on each dump's
  frames the two sides hold the same set of pieces (12 and 32 of the 39).
  run1429's stride and run1429b's window print guys without `gpiece`. The
  other pieces rest on the scene's equality with the harness.
- ~~**31 of the 38 pieces decode** under item 4019's readers
  (`M_PIECES_DECODING`; 32 of 39 before piece 265 left). The seven short are six gaia pieces, which no
  `<UNIT>` entry names, and one citizen crew row with a failing file.~~
  **38 of 38 since item 4028.**
  - The six gaia pieces resolve through the loader's own name,
    `{GRAPH}-TYPE{v}` (`unit_node_from_gpiece`), and decode.
  - 38322's missing `ceo_crew3_idle3.bha` belongs to `CHAR_IDLE2`, which
    the run never plays.

*What M is not yet:*
- one pair;
- figures of units on the map only. Five garrisoned figures fall outside it;
- ~~no building's own `gpiece` in the scene.~~ Since item 4035 the draw
  list carries one, resolved in `rondata` from what the door carries, and
  it is the dump's on all 4,564 records;
- no corpse or projectile art;
- the building half counts types made, not types drawn. A capital's
  upgrade is outside it: the runner's scenes hold 23 types, the dumps 21.

**When it changes.** Candidate C replaces it once K reaches M. Phase 6's
asset swap retires condition (1) and keeps condition (2).

**Choice: this counter.** *The alternative most worth weighing* is candidate
A alone, as a gate rather than a counter, with the order of items set by hand
instead of by a number. That is simpler, and honest for a phase that may
prove short. But it gives the loop nothing to book after the second item.

## 6. The first five items

In dependency order. Each item names the score it moves and what it needs
from `sim`. None is minted: item numbers and the queue are the commander's.

**1. The scene and the free runner.**

- *Builds:* `sim::observe` (§2.3) and the `rondata` free runner (§2.4).
- *Tests:*
  - on a pair (uncorrected from frame 1, entry 100 §4), every logged frame's
    `Scene` positions and `gpiece`/`anim`/`cur_time` equal the harness's on
    the same frame, with zero differences;
  - the soak digest is unchanged when `observe` runs;
  - the runner's peak memory is measured against the harness's.
- *Score:* the scene agrees with the harness on N of N logged frames of the
  pair: the precondition sub-score, pinned. The **M** of §5.4 is counted in
  the same item, from the runner's own scenes, and checked against the
  lobby's `DUMP_ALL` dumps.
- *Needs from `sim`:* the module, the version counters, and nothing in
  `tick`.
- *Built by items 4017 (`sim::observe`) and 4020* (the runner, §2.4's "As
  built"). The scene agrees with the harness on 3,390 of 3,390 ticks,
  35 of 35 logged frames. M = 60 (§5.4). The clock's first readings are
  beside the test.

**2. The camera, proven against the original's function.**

- *Builds:* a pure camera and projection in a new `render` crate. It is
  written from reading `BaseCamera::update_transforms` and
  `Camera::update_transforms`, never transcribed.
- *Tests:* it is checked against `MiscAccess::world_to_screen` run under
  unicorn on synthesized camera states (a sweep, as `crates/sim` runs its
  sweeps) and on a packet on disk.
- *Score:* camera states in register, K of the sweep, with every point within
  1 pixel.
- *Needs from `sim`:* nothing.
- *Built by item 4018* (§3.4): 240 of 240, and 394 of 394 points on
  run1484's packet.

**3. The draw list, and frames in register.**

- *Builds:* the headless draw list (object id, screen anchor, depth key,
  piece, slot, frame, facing) from a `Scene` and a camera.
- *Tests:* checked frame by frame against the reference built from the
  original's projection of the dumped positions and the drawn set from the
  dump's visibility.
- *Score:* frames in register on the pair (candidate A, kept as a floor), and
  the K of §5.4 counted with the decode condition stubbed true. The decode
  half arrives in item 4.
- *Needs from `sim`:* the viewer's fog plane in `Scene`, and the figures'
  `follow.body` positions, so a crew piece draws where its body is.
- *Built by item 4026* (§3.5): **33 of 35 frames in register** on the pair,
  and K 29 of M 59, both conditions live. The door gained `FigureScene.z`
  and dropped dead units (§2.3). Item 4027 took both to **35 of 35** and
  **K 31**: guy 0's figure reads its own body.

**4. The asset resolution, and the first decoder.**

- *Builds:* piece → `<UNIT>` → `.bh3` and `.bha` files (extending
  `rondata::artdata`); the `.BH3` container decoded to vertices, faces,
  nodes and bounds, self-checking; the remaining `.BHa` key fields.
- *Evidence:* each claim lands in `docs/FORMATS.md` with what proves it: the
  PDB's types, the chunk arithmetic, and a round trip against ptasev's
  converter's reading of the same file, which is a reading aid and not a
  source.
- *Score:* the §5.4 K, now with both conditions, rising per piece decoded.
- *Needs from `sim`:* nothing new.
- *Built by item 4019*, the decode half: `render::bh3`/`bha` and
  `artdata::unit_art`/`piece_decoding`. **Pieces decoding 1,439 of 1,452**
  (`artdata::PIECES_DECODING`), the 13 short named by file. The decoders
  sit in `render` rather than `rondata` (§3.1's choice is amended):
  `rondata` depends on `sim`, `render` must not, and `rondata` now
  depends on `render`.
- *Item 4028, the rest of the resolution:*
  - the gaia pieces (`artdata::bird_pieces`): pieces decoding 1,465 of
    1,478;
  - the building pieces, through the loader's name
    (`artdata::build_piece_name`, `build_art`, `building_decoding`): 20 of
    M's 21 building types decode;
  - condition 1 is read on the played slots: K 38 of M 59.

**5. First pixels.**

- *Builds:* the `client` crate (`winit`, `wgpu`). It draws the terrain
  heightfield in flat land-type colours, and each figure's decoded mesh at
  its draw-list anchor and facing, untextured, at the pinned camera.
- *Compared with:* a screenshot of the original at the same frame and camera,
  taken on the capture lane and kept outside the repository. The comparison
  is by eye at this stage. Candidate C's silhouette metric is the item after.
- *Score:* the terrain's binary condition (§5.4), and K unchanged. This item
  makes the counted pieces visible, and that is the dependency's earning.
- *Needs from `sim`:* `observe_terrain` (heights, land types and mountain
  placements).
- *Built by item 4036* (§3.6): the `client` crate, the door's corner grid,
  the terrain condition pinned at 3 of 3 frames, K unchanged at 58 of 59,
  and the session trace with the clock read from it.

**After these**, in the order the counter's misses name them: textures and
team colours, animation poses, buildings' construction stages, territory
lines and fog shading, projectiles and corpses, then candidate C.

## 6.1 The capital's ground on run1814b: the Farm's plots and the buildings' plates (item 4636)

*2026-11-24, Opus 5.5. The ledger: `docs/journal/2026-11-24-item-4636.md`.
`client::farms`; checked by `farms::tests::the_farm_on_run1814b`. Built by
item 4650 (2026-11-25, Opus 5.5; `docs/journal/2026-11-25-item-4650.md`):
"The plots, drawn" below.*

**What the photograph shows.** On run1814b's frame 3294 (Ancient Age) the
original lays wheat plots on slot 0's farms, with three Citizens on them,
and a sandy plate round every building of the capital. The client draws
grass under both. **Both are read off the packet, and neither needs a take.**

**The plots are two draws**, both left in the packet:
- **The wheat boxes**, `FarmsOut::draw@008d75f0`. For each farm that is not
  the pasture (`FarmStruct::farm_type` 1), it walks the 4 × 4 grid of plots.
  Each plot gets a copy of the box template `wheat_box_verts` (`0x00C8C3D8`:
  10 vertices, a ±96 top quad at z 1 and three sides down to z 0, 18
  indices) at the plot's tile centre. Its height is `percent` of the full,
  and its foot is on `terrain_height[5][5]`. The packet's `wheat_verts`
  (`0x00C8C464`) holds **480 vertices, 3 farms × 16 plots × 10**, x 1535 to
  3072, y 30911 to 32450. The top vertices sway in the wind
  (`wheat_use_wind`). A farm's corner is its tile less `size >> 1`
  ([`farms::corner`]); the packet's three blocks stand at tiles (9, 161),
  (8, 165) and (12, 165), and ours stand there too.
- **The `wheatfarm` underlay**, `WallOut::draw_weathering@0063dde0`. For a
  building of type `0x1a1` (the farm) whose record's `farm_type & 1` is
  clear, it calls `TerrainOut::add_weather_underlay@00874d00` over 4 × 4
  tiles from the corner, with the internal string at `+0x22cf4`. A farm
  with the bit set takes `+0x22d08`, faded by its build share. The texture
  is the tileset's `<UNDERLAYS>` entry by that name (`farm_wheat.tga`;
  `pigfarm` is `farm_animals.tga`). The packet's underlay helpers
  (`TerrainOut +0x4bf0`, one `RenderHelper` of 0x13c per entry, in file
  order) hold **`wheatfarm` 75 vertices (three 5 × 5 grids), x 1536 to 3072,
  y 30912 to 32448**, the same ground. `pigfarm` and `oil` hold 0, `rough`
  117 and `snowcap` 63 (the snowcap of §3.10).
- `FarmStruct` (0xc0): `who`, `o`, `percent[4][4]`, `terrain_height[5][5]`,
  `status[4][4]`, `valid`, `farm_type`. Slot 0's three are o 2002, 2003 and
  2004, `farm_type` 0, 0 and 4. In each, 3 to 5 plots are at `percent` 0
  and `status` 0. These are the photograph's bare patches.

**The row.** `RUN1814B_3294_FARM`, minted red: each tile of slot 0's farms'
footprints (48) with at least `HUE.min_pixels` ground pixels. It compares
the photograph's mean and the still's on `HUE` and on `LUMA_READER`, as
the plaza's row does (§3.17). Hue **2** and luma **29 of 48**. Tile
(10, 165), 1,032 pixels: theirs (186, 156, 51) Y 153.4, ours grass
(185, 188, 74) Y 174.5.

**The plots, drawn** (item 4650). The door's `FieldScene` carries each
cell's `adds` and `status` (`sim::cities::farms::Farm`, `col · 4 + row`,
the draw's own `percent[col][row]`); `client::farms::percent` rebuilds the
`0.005f` sums and the cut cell's `0.01f` decay. The rest, off the packet
and the listing:
- *The template* is `build_box@008d6140`'s (`wheat_box_verts`, `_faces`,
  `_cols`, `_rows`, `wheat_use_wind`, `wheat_box_texs` at `0xED119C`, the
  texcoord set by `(col + row) & 1`).
- *The height* is `FarmsData`'s `wheat_max_height` (`+0x4c`) and
  `wheat_min_height` (`+0x50`), the `<FARM>`'s 36 and 10 × 3.0
  (`Farms::init@008d9310`): 108 and 30 on the packet. An empty plot still
  stands 30 high.
- *The colour* (`plot_colour`): `start_color` (`farms +0x40`), the
  `<FARM>`'s stalk (166, 216, 188, 173), its alpha raised by `percent · 4`
  below a quarter; toward white by `2 · (percent − ¼)`, opaque, to three
  quarters; white past. `get_global_color` is the identity on the packet.
- *The wind*: `(tri / 16 − 1) · 25000 · percent` along `Scene::wind_vec`
  (`+0x2e8`; the packet's (5.43e-5, 6.47e-5) pinned as `WIND_VEC`), `tri`
  the triangle wave of `(frame + 5 · row + 17 · col + corner_y + corner_x)
  & 63`, on the template's z = 1 vertices.
- *The draw*: `TileSetData::wheat_texture` (`+0x98c`, the tileset's
  `FARMTEX`, untinted) at stage 0, the farms' `RenderState` at `farms +
  0x70`: enables 0x20087 (the trees'), `MODULATE(TEXTURE, DIFFUSE)` on
  colour and alpha, stage 1 disabled, `alpha_func` `CMP_ALWAYS`, source
  alpha over, cull 2. `Scene::render@008b3270` calls it after the objects
  and the ammo. `client::gpu`'s `wheat` pass: `fs_wheat` through the trees'
  `TL_FAKE_LIGHT` arithmetic, LessEqual, depth written.
- *The underlay* goes through `crate::oil::mesh` as classes 0 and 1 of
  `render_weathering(0, 3)`, after the footprint weathering and before
  the land oil: `add_weather_underlay(corner, 4, 4, …, 0, 0, 0)`, UV
  `i / 4` on both stages, alpha 255.

**The diff.** Our boxes at frame **3280**, the frame the packet's stamp
(218,666) names, against its 480 vertices: **480 of 480 whole**, every
position's bits, colour and texcoord (`farms::tests::the_wheat_is_the_packet_s`;
440 at 3279 and at 3281). The mesh is fourteen frames older than the
dump's records: its four growing or cut plots are fourteen frames behind
them. The `wheatfarm` underlay against the packet's slot 1 (the farms in
view): **75 of 75 corners and texcoords**, colour 48 exact and 52 within a
step (`the_underlay_is_the_packet_s_slot_1`; parked 4650a).

**The row.** `RUN1814B_3294_FARM` **48 of 48 on hue and 48 of 48 on luma**
(from 2 and 29). Tile (8, 165), 908 pixels: theirs (197, 147, 45) Y 150.6,
ours (194, 143, 45) Y 147.7. The underlay alone reads 9 and 40, the boxes
alone 48 and 48; both off is the mint's 2 and 29.

**Diff-backed**: the farms' corners and sizes, the wheat boxes whole
(positions, colours, texcoords, heights, wind), the underlay's corners and
texcoords. **Read alone**: the draw state's arithmetic in our pass (the
packet holds the `RenderState`, not the card's pixels). The plates are
§6.2.

**Not established.**
- The wind's motion over a game (`Scene::wind_vec` is the view's; the
  packet's is pinned). The sway is about one world unit.
- The blend runs on the tone-mapped target here, where the original
  blends in HDR (§3.23); the wheat's own alpha is under 1 only on plots
  below a quarter.
- The cull: our pass draws both windings (the original culls mode 2). The
  box is open, so no face is drawn twice.
- The low-scalability arm (no wind, `section_render +0xc` clear), and a
  farm building with no record (`draw_weathering` gives it `wheatfarm`).
- The underlay's light on 23 corners of the capital's farm ground (4650a).

## 6.2 The buildings' plates on run1814b (items 4653 to 4665)

*2026-11-25, split from §6.1 by item 4665, whose section had passed the
ceiling. The photograph and the row's tiles are §6.1's.*

**The plates are the roads at age 0**, not the weathering:
- `Terrain::add_weathering@00850120` refuses an age below 6. On the
  listing, `0x85014a` is `cmp edx, 6; jl` on the sixth argument, so the
  `size + 1` arm of §3.17 lays nothing in the Ancient Age.
- `tools/render/road_records.py` on run1814b's packet prints **142 road
  tiles, every one at `prev_age` 0**. Sixty-one ring slot 0's city
  (x 7 to 19, y 151 to 163).
- `RoadsOut::render@008943d0` draws each page and age bucket through its own
  helper, at index `page · 3 + bucket`. On a page whose tile-page bit is set
  (`+0x9c`), it binds the page's pieces at stage 0 and the tileset's
  `road_textures[bucket]` at stage 1. A card with a third stage also gets
  `road_mtrl_textures[bucket]` at stage 2. The state is `+0x2f0`, where the
  modern page takes `+0x188` and stage 0 alone.
- `Data/roads.xml`'s age-0 texture is `early_road_pieces.tga`, an alpha
  ("the real texture to show through" is the tile page). The tilesets'
  `<ROADTEX>` first entry is the colour: `*_Middle_Road.tga`, which is
  `autumn_Middle_Road.tga` on the autumn tilesets.
- `World::road_pieces` kept bucket 2 alone (`ROAD_BUCKET`), so the client
  laid none of the 61. Item 4653 lays them: "The plates, drawn" below.

**The plates, drawn** (item 4653, 2026-11-25, Opus 5.5;
`docs/journal/2026-11-25-item-4653.md`). `World::road_pieces` lays page 0's
age bucket 0 beside bucket 2, each piece with its bucket. A plate's mesh is
the modern piece's quad cut at the tile lines, as before. Its alpha is
`early_road_pieces.tga` (untinted) at the piece's texcoords. Its texture is
the tileset's `<ROADTEX>` entry 0 (`rondata::artdata::road_textures`),
tinted at load as `TileSet::init` tints it, at the tile's own texcoord,
`x / 4` and `y / 4` in tiles. That is `tex1` on 842 of 842 of the packet's
helper-0 vertices (`tools/render/road_records.py`'s `page`).
`roads_rs_alpha` on the packet: enables 0x3c004 (`TL_FAKE_LIGHT`, the maps
unsampled without `ENABLE_LIGHTING`); stage 0 the diffuse's colour and the
piece's alpha; stage 1 `MODULATE(TEXTURE, CURRENT)` on both; both wrapped;
source alpha over. `client::gpu` blends a run of plates on the land pass's
HDR target (`fs_plate_hdr` in `land_hdr_pass`), where the overlaps of
neighbouring pieces build as the card's do. The frame pass's runs now go
through `draw_split` for it. **The coverage is the complement of the file's
alpha**, an assumption the row backs and the reading below refutes (4653a).

**The alpha, read** (item 4658, 2026-11-25, Opus 5.5;
`docs/journal/2026-11-25-item-4658.md`). The original lays the file's own
alpha. **No step between the file and the blend complements it.**
- *The load.* `RoadsPieces::one_time_init@00896660` takes each `<ROADPAGE>`
  `<TEXTURE>` into `element_pages` in file order, through
  `Texture::init(name, PF_DXT3, MEM_HARDWARE, 0, 2)`. `tilepage` sets the
  page's bit in `alpha_pages`. `PF_DXT3` becomes `PF_32`; `ImageIO::load`
  reads its fourth argument (0) only for the 0x10 and 0x8 format overrides,
  and `load_tga@00512ac0` hands the fifth (2) to the surface. `decode_tga`
  honours `YReversed` (descriptor bit 5) as `render::tga::decode` does.
  `<TILEPAGE>` is not read here.
- *The bind.* `RoadsOut::render@008943d0` binds `element_pages[page · 3 +
  bucket]` (`Roads +0x6c`; `Roads` holds its `RoadsPieces` at +0x40) at
  stage 0, so bucket 0 is `early_road_pieces.tga`.
- *The state.* `RoadsOut::one_time_init@00893bf0` writes `+0x2f0`'s stage 0
  alpha `TOP_SELECTARG1` on argument 5, and stage 1's `TOP_MODULATE` on (5,
  0). `rise.pdb`'s argument enum is `TA_CURRENT` 0, `TA_DIFFUSE` 1,
  `TA_TEXTURE` 5, `TA_TFACTOR` 6 and `TA_COMPLEMENT` `0x80000000`: the
  water's stage-1 alpha argument is `-0x7ffffffb` (`TA_TEXTURE |
  TA_COMPLEMENT`, `TerrainOut::one_time_init`), and the plates' is a bare 5.
  `tex_coord_index` keeps `RenderState::init`'s 0 and 1. The blend is
  `BLENDMODE_SRCALPHA` 5 over `BLENDMODE_INVSRCALPHA` 6.
- *The shader.* `d3dgl.dll`'s argument table (`0x100fe0c8`, built at
  `0x10002730`) spells index 5 `COLOR_TEXTURE($NUM0)`; the complemented
  spellings are 7 to 13 (`COMPLEMENT(COLOR_TEXTURE($NUM0))` is 12). The
  install's `shader_texture_data.h` returns stage 2's alpha, `tex2.a ·
  tex1.a`.
- *Stage 1's page.* The `<ROADTEX>` entries' alpha is 255 on 44,442 of
  65,536 texels and no texel is 0 (`s_Middle_Road.tga`, 11). It does not
  complement either.

**What the row was measuring.** The early page's alpha is 0 on the page's
empty texels, where the modern page's is (23,287 texels both, 265 early's
alone). Inside an element it is a narrower path than the modern road:
32,693 texels over half on both, 9,291 on the modern road alone. Over the
packet's 54 piece boxes the early alpha is over half on 40 % of the texels
(mean 0.41). So the file's alpha lays opaque sand on two-fifths of each piece,
and its complement on the rest. The row is a tile's mean, so it scores the
wider coverage, whatever its shape. Re-measured with the file's alpha: drawn
**32**, the packet's own pieces **30**, against the complement's 37 and 43.

**What the eye finds.** The photograph's sand is opaque bands about a tile
wide along the tile lines round each block of buildings, the plaza's red line
on their outer rim. **Neither arm draws that**: both lay faint blotches
(`~/ron-data/lab-experiments/2026-11-25-item-4658/zoom4.png`: the photograph,
before, the complement, the file's alpha). Something past the alpha thins
the plates. It is not read here (4658a).

The diff: helper 0's 54 pieces are `lay`'s boxes and texcoords from the
records' own elements and orientations on 53 of 54, and their page corners
the box over 4 on 54 of 54 (`roads::tests::the_plates_quads_are_the_packet_s`).
Our walk lays 50 of the 54, 29 on the packet's element and orientation
(`the_plates_against_the_packet_s`; ~~4653b~~ §6.4: 54 of 54, 37; 4199a).

**The row.** `RUN1814B_3294_PLATES`, minted red on the door's 54 road tiles
in x 7–19, y 151–163 (46 scored): hue **12 → 37 of 46**, luma 43 → 43. With
the packet's own pieces, 43 and 42. On the way, the file's alpha on the
frame gave 29, on the HDR target 32, and its complement 37. Tile (19, 159):
theirs (235, 182, 65) Y 184.7, ours (217, 185, 69) Y 181.7, where the grass
read (177, 178, 74).

**The card's draw** (item 4661, 2026-11-25, Opus 5.5;
`docs/journal/2026-11-25-item-4661.md`; run1833, `docs/RUNS.md`). A card
take on run1814b's line keeps the plates' draw: draw 81 of the pass after
3279, `early_road_pieces.tga` at stage 0 and `autumn_Middle_Road.tga` at
stage 1, 842 vertices at stride 52 (position, normal, UV0, UV1, tangent; no
colour) and 1,920 indices. The window presents that pass: the photograph
equals its `flip` readback on every pixel.
- *The coverage.* Draw 81 rasterised from its own stream and matrices on the
  file's alpha (point, level 0) lays **the photograph's bands**, and nothing
  else: the alpha is the file's, uncomplemented, as read.
- *The colour.* On the 20,337 pixels where that alpha is over 0.99, the
  original's HDR buffer (the 3279 pass's `do_run` readback) is `5 ·
  tex2^1.9` of the untinted page within a median 1.06, 1.07, 0.95: the
  diffuse is 1. `gTLAlpha` is 1.0.
- *The depth.* The state's `enables` is 0x3c004, `ALPHAENABLE |
  SPECMAPENABLE | GLOSSMAPENABLE | TL_FAKE_LIGHT` by `rise.pdb`'s
  `RenderEnables`: no `ZENABLE`. The land's is 0x1c207, with `ZENABLE |
  ZWRITE`. The client's plates now draw with the depth test off.
- *What thinned ours* (4658a). `PLATE_ALPHA` was 913, which is
  `BORDER_ALPHA_INDEX`; `Gpu::alpha_texture` caches by that key, so the
  plates sampled the borders' alpha ramp. Every row number before this item
  was read on that ramp. Now 921, and `every_alpha_key_is_its_own` guards
  it.
- *The row on the file's own alpha*: drawn **24**, theirs **22** (from 37 and
  43, a named fall). Our plates lay sand in tile-sized squares where draw 81
  lays bands (4661a).
- `TileSet::get_road_texture` is dead in the image: `RoadsOut::render`
  reads `road_textures[bucket]` inline. It is `blind::RESIDUE`.

**The mesh, against draw 81** (item 4665, 2026-11-25, Opus 5.5;
`docs/journal/2026-11-25-item-4665.md`). The vertex diff on run1833's
stream, no take (`roads::tests::the_plates_mesh_is_draw_81_s`; the reader
is `rondata::trace::card`'s `Drawn`, records 14 to 17):
- *The cells.* Draw 81 draws 640 triangles on 320 cells. Ours lays 304 of
  them at the same corners, with the same diagonal. The 16 apart are
  element 1's four plates our walk does not lay (4653b).
- *The texcoords.* The tile page's (UV1) is equal on 912 of 912 corners.
  The piece's (UV0) is equal on 558 on our walk: the rest are the tiles
  whose element or orientation the fractal picks apart (4199a). The height
  is within a unit on 912. With the packet's own picks, 318 of the 320
  cells are ours (the two apart are (12, 156), the piece the buffer holds
  no box of), and the piece's texcoord is equal on 948 of 954 corners.
- *Twice.* The stream's 842 vertices are 421 pairs. Each piece's grid is
  repeated at once, every field equal, and the 1,920 indices draw both
  copies. So the file's alpha is blended over itself and covers
  `1 − (1 − a)²`. `PLATE_LAYS` lays each plate twice.
  `tools/render/road_records.py` already dropped the repeats on the
  packet ("the buffer can hold a piece twice").
- *The squares were the cache key again* (4661a). The mesh rasterised in
  Python through draw 81's own matrices on the file's alpha lays the
  bands, as draw 81's does. `PLATE_ALPHA` 921 is `SURF_ALPHA + 1`, inside
  the surf's 64 keys: the plates sampled the surf's mask 1. That is item
  4279's snowcap trap. Now 902, and both key guards check the surf's range.
- *The row*: drawn **41**, theirs **44** of 46 on hue (from 24 and 22), luma 42
  and 42. Laid once instead of twice, it is 41 and 44 on hue too (luma 43 and 42). On
  draw 81's own coverage (51,574 pixels), the mean absolute error against
  the photograph is 23.15 before the plates, 15.61 with each plate laid
  once and 15.27 laid twice. Twice is the closer of the two on every
  coverage band.

**Diff-backed**: the plates' quads and tile-page texcoords, and their
`RenderState`; the plates' cells, texcoords and heights against draw 81's
stream, and each laid twice (item 4665). **Read alone**: the plates' alpha
uncomplemented (item 4658: the load, the bind, the state's arguments and
d3dgl's table, one reading, no score resting on it). **On the row alone**:
the client's complemented alpha, which that reading refutes (4658a);
dropped by item 4661, whose card take backs the file's alpha by a diff.

**Not established.**
- ~~The road state `+0x2f0`'s blend and stage ops, and whether the tile page's
  texcoords are the tile's or the piece's.~~ Read off the packet by item 4653
  ("The plates, drawn"): the tile's, over 4.
- ~~Where the plates' alpha is complemented (4653a).~~ Read by item 4658
  ("The alpha, read"): nowhere; the original lays the file's alpha. The
  client still complements it, on the row alone, until 4658a is read.
- ~~What thins the plates to blotches where the photograph's bands are opaque
  (4658a).~~ Item 4661: the borders' alpha, on a shared cache key ("The
  card's draw"). ~~The four element-1 plates our walk does not lay
  (4653b).~~ Item 4673 (§6.4): the rings round the joined corners.
- ~~Why our plates lay tile-sized squares where draw 81 lays bands
  (4661a).~~ Item 4665 ("The mesh, against draw 81"): the mesh is draw
  81's, and the plates were sampling the surf's mask 1 on key 921.
- Why `build_render_data` adds each plate twice (4665a). The card's draw and the
  packet's helper hold every piece twice on this frame. Whether every
  frame does, and whether the modern bucket's helper does too, has not
  been read.
- ~~The trees past sight stay lit (4621a).~~ Item 4670 (§6.3): each
  tree's vertex diffuse, `DARK_GREY` past sight.

## 6.3 The trees past sight on run1814b (item 4670)

*2026-11-25, Opus 5.5. The ledger: `docs/journal/2026-11-25-item-4670.md`.
`client::world::World::tree_diffuse`, the tree pass's per-corner diffuse
(`client::gpu::tree_third`, `fs_tree`); checked by
`trees::tests::the_trees_diffuse_is_the_packet_s` (the diff) and
`the_trees_past_sight_on_run1814b` (the row).*

**What darkens them (4621a).** Not the fog pass and not the cache's
clearing: the trees' own vertex colour. `ObjectsOut::sort_trees@00656c70`
calls `RTreeData::adjust_tree_colors@009236f0` every time it runs. With no
highlight list, that gives every cached tree's vertices `GREY`, or
`DARK_GREY` when `WorldData::is_seen@006b55c0` is false for the console's
`who` at the tree's fog cell. `TreeTransformMethod::execute@00921790` lays
the same grey when a tree enters the cache. The fog cell is the tree's
`TCoord` halved: `div_3_table[(int)x >> 6]`, the place over 192, then
`>> 1`, so `x / 384` (`UNITS_PER_FOG`). The test is skipped, every tree
`GREY`, under `semaphore & 0x42` (the reveal) or once the console's player
is out, as the fog pass is (§3.32.1). In the client that is `World::fog`
`None`.
- *The colours*, read off `.data`: `GREY` (`0003:553496`) is the
  `D3DCOLOR` `0xff808080`, and `DARK_GREY` (`0003:553340`) is
  `0xff404040`.
- *What it does to the pixel.* Stage 0 is `ADDSIGNED(TEXTURE, CURRENT)`
  (§3.7, item 4173): `t + d − 0.5`. `GREY` adds nothing, and `DARK_GREY`
  takes 64/255 off every channel before `TL_FAKE_LIGHT`'s power and the
  tone map. A gold leaf goes red-brown.
- *The highlight list* (`sort_trees`' gather tcoords under a drop, and the
  selected units' targets) lays `GREY` plus `high_light_green` on green,
  and subtracts `0x3f` a channel past sight. That is not built.

**Built.** `World::tree_diffuse` gives each tree of `tree_list` `GREY`
(`render::silhouette::TREE_DIFFUSE`) or `DARK_GREY` (`TREE_DIFFUSE_UNSEEN`),
by fog level 3 at `at / UNITS_PER_FOG`. `World::tree_textured` carries it
per corner (`TexturedMesh::diffuse`), the tree upload puts it in the third
attribute's `x`, and `fs_tree` adds it in place of the `0x80` constant.
`World::tree_fog` (on) is the row's switch.

**The diff.** run1814b's packet holds 12 `tree_cache` entries, one a forest
cell (`tools/render/tree_points.py`'s `vdiff`). Each entry's vertices by
diffuse, against ours under slot 0's fog, are equal cell for cell: 1,642
vertices `DARK_GREY` and 2,342 `GREY`. Four cells are split within the cell,
because a cell's five trees can stand on two fog cells.

**The row**, `RUN1814B_3294_TREES_PAST_SIGHT`: the pixels above the bar that
the switch moves by an RGB distance of 10 or more. The tone map moves the
whole frame by less than that, because the frame's mean falls with the
trees. 81,370 pixels: theirs (65.6, 39.4, 4.4) Y 43.2; ours before (134.6,
101.6, 12.9) Y 101.4; now **(64.1, 38.8, 4.3) Y 42.4**, with 78,380 of them
nearer the photograph. 910 of the map's 945 trees are past sight. The fog row
moves toward theirs on every level, 76.7 / 125.8 / 158.1 against 75.0 /
125.2 / 156.4 (from 78.8 / 130.6 / 160.3).

**Diff-backed**: which trees are dark, by the cache's vertices. **Read
alone**: the colour's arithmetic through `ADDSIGNED`, held to the
photograph by the row.

**Not established.**
- The highlight list's green and its `0x3f` past sight.
- The flat-green stand-in for a face whose leaf does not decode is not
  darkened.
- `tree_sprite_data` (the low-detail trees, `section_render[10]` clear)
  takes the same call and is not drawn by the client.

## 6.4 Element 1's plates on run1814b (item 4673)

*2026-11-25, Opus 5.5. The ledger: `docs/journal/2026-11-25-item-4673.md`.
`client::roads::corner_loops`; the tests `a_joined_corner_holds_its_ring`
and `the_plates_candidates_are_the_packet_s`.*

**Where the four went** (4653b). South of the market the capital's roads
make a block two tiles high and four wide, x 12–15 and y 155–156. The
packet lays element 1 (`5100f300`, a T with its white lines whole) on all
eight tiles. Our walk's connections were the packet's on all eight, but our
white bytes were a subset of theirs on every one (the table below). So the
four end tiles matched
no piece's orientation, and the four inside matched element 14, the same T
with fewer lines.

**The missing halves ring the block's three inner corners.** Round the
corner between (13, 155), (14, 155), (14, 156) and (13, 156), theirs holds
`SE | E`, `SW | S`, `NW | W` and `NE | N`. `RoadsOut::mark_white_lines@00892c10`
cannot mark them, because each of the four has a road on every side it would
mark (`fill_cache@00893b30`'s `road_cache`, read again: the arms are ours).
They are a fixed point of two passes we do not run:
- `RoadsOut::fixup_lines@00891210` continues a half into the next one
  round the tile's corner where the tile is joined that way: `SE` joined
  east sets `E`, `SW` joined south sets `S`, `NW` joined west sets `W`,
  `NE` joined north sets `N`. Each set also puts the half's twin on the
  neighbour across the edge.
- `RoadsOut::leech_codes@00890da0` takes a road neighbour's twin back onto
  the tile.

Twins pair as `mark_white_lines`' puts do: the tile's `E` is the east
tile's `SW`, its `S` the south tile's `NW`, its `W` the west tile's `NE`,
its `N` the north tile's `SE`. So once one half of a ring stands, the ring
holds whatever is re-marked. `Roads::redo_changed_roads@0088e670` zeroes
only the changed tiles' flags before it leeches. In the original a half
stands from a time when one of the four was laid before its neighbour. The
door carries no such history.

**The build** (retired by item 4690, §6.9: the client reads the mesh's
lines, whose `leech_codes` half holds the rings). `corner_loops` marks every ring round a corner where four
records meet, each joined to the next round it. Before it, the fixed point
of `fixup_lines`' eight arms and `leech_codes` was run alone on the current
state, and it moved nothing on either packet: no half of a ring is ever
marked fresh. That closure is not kept.

**The value diff** (the packet's `road_records.py` flags against
`candidates`):

| tile | theirs | ours before | ours now |
|---|---|---|---|
| (12, 155) | `15003f00` | `15002700` | `15003f00` |
| (13, 155) | `15003f00` | `15002100` | `15003f00` |
| (14, 155) | `15003f10` | `15002110` | `15003f10` |
| (15, 155) | `4500cf04` | `4500c904` | `4500cf04` |
| (12, 156) | `5400fc40` | `54009c40` | `5400fc40` |
| (13, 156) | `5100f301` | `51001201` | `5100f301` |
| (14, 156) | `5100f300` | `51001200` | `5100f300` |
| (15, 156) | `5100f300` | `51007200` | `5100f300` |

- *In the plates' box* (`RUN1814B_PLATE_CANDIDATES`): white 46 → 54 of 54.
  The intersections are 33 of 54; the 21 apart are each a bit the packet
  holds and we do not (4199a).
- *Laid* (`RUN1814B_PLATE_PIECES`): 50 → 54 of 54, the packet's element
  and orientation 29 → 37. All eight of the block are element 1 at the
  packet's orientation.
- *Draw 81* (`RUN1833_DRAW_81`): our walk's cells 304 → 318 of 320, the
  same as the packet's own picks. The two apart are (12, 156), whose
  piece the buffer holds no box of. The piece's texcoord is 558 → 642 of
  954 corners.
- *run1559b* (`RUN1559B_RECORDS`): white 576 → 598 of 599. The
  crossroads' 22 were rings too, and the T at (19, 163) is left. Pieces
  laid 485 → 490, the packet's 286 → 304.
- *The row* (`RUN1814B_3294_PLATES`): drawn hue **41 → 44 of 46**, the
  by-half's 44; luma 42 and 42.

**Diff-backed**: the block's eight candidates and the box's white lines
(54 of 54), run1559b's 598. **Read alone**: `fixup_lines`' and
`leech_codes`' arms, and the pairs. No score rests on them: the ring is
built from the packets' bytes, and the reading says why it holds.

**Not established.**
- Whether every joined corner holds its ring. On both packets every one
  does. A block laid whole in one `add_roads` call, with no half of a
  ring standing, would not, and the door cannot tell the two apart.
- ~~The intersections' history (4199a).~~ Item 4677 (§6.5): the mesh's own
  marks, 51 of 54.

## 6.5 The intersections' history (item 4677)

*2026-11-25, Opus 5.5. The ledger: `docs/journal/2026-11-25-item-4677.md`.
`sim::movement::mesh::RoadMesh::mark_intersections` (the door's
`RoadTile::inter`) and `client::roads::candidates`; the tests
`a_straight_keeps_the_intersections_it_was_laid_with` (sim) and the
re-pinned rows of `roads::tests`. This item touches `crates/sim`.*

**What parted the seventeen** (4199a). Sixteen of the seventeen plates
§6.4 left apart part on an intersection bit the packet holds and our
candidate did not. The seventeenth, (16, 156), parts with the same
candidate (`11003300`): the fractal's pick.

**Why the bits outlive their reason.** `Roads::redo_changed_roads@0088e670`
sets a tile's whole `flags` to zero only when the tile is on the redo
list, then re-derives it. In its third pass, where `set_diags` answers
zero, it runs `mark_splits`, `mark_white_lines`, `mark_yellow_lines`,
`mark_intersections` and `fixup_lines` in that order.
`RoadsOut::mark_intersections@00892390` only sets bits. A tile joined
east and west takes `E` (`0x10`) where its east neighbour's element is not
also joined both ways, and `W` (`0x01`) likewise. North and south work the
same way, `N` `0x40` and `S` `0x04`. A neighbour with no element ends the
function. `RoadsOut::mark_splits@00891d40` sets the low byte of each
neighbour it joins to zero. So in a straight laid tile by tile, each tile
is redone as its successor is laid, while that successor is the run's
end, and it keeps the bit toward it. The tile is never redone again, so
the bit stands.

**The build.** The sim's mesh already ran `redo_changed_roads` in the
original's order, with the texture hook empty (`RedoView::texture_marks`).
That hook now runs `RoadMesh::mark_intersections`:
- `mark_splits`' clears, under its own arms (corner pairs `N|W`, `N|E`,
  `S|W`, `S|E` and the road cache);
- then the marks, into `Elem::inter`, a field of its own;
- `refill_for_marks` refills the cache, as the original does after
  `set_diags`;
- the redo pass's `flags = 0` clears `inter` too.

`mark_splits`' joins are taken into a local copy of the tile's
connections and never written back. So the simulation's connections, and
every pass that reads them, are as they were. The door carries `inter`,
and `candidates` takes it in place of the once-only evaluation.

**The value diff** (the packet's `road_records.py` flags against
`candidates`):
- *run1814b, the plates' box* (`RUN1814B_PLATE_CANDIDATES`):
  intersections **33 → 51 of 54**. The three apart are each a bit the
  packet holds and we do not: (11, 154) `S`, (11, 160) `E` and
  (15, 155) `S`.
- *Laid* (`RUN1814B_PLATE_PIECES`): the packet's element and orientation
  **37 → 52 of 54**. (8, 155) is theirs `11003311`, element 17 at 0,
  where ours was `11003301`, 16 at 6. (11, 154) is one bit short.
  (16, 156) is the fractal's pick.
- *Draw 81* (`RUN1833_DRAW_81`): the piece's texcoord **642 → 912 of
  954** corners on our walk; the cells hold at 318 of 320.
- *run1559b* (`RUN1559B_RECORDS`): intersections **320 → 561 of 599**,
  the packet's piece **304 → 453 of 490**. (13, 156), item 4199's own
  example, is now the packet's piece, element 18 at 0.
- *The rows*: `RUN1814B_3294_PLATES` holds at hue 44 of 46. Five rows
  move by the frame's white, re-pinned:
  - `RUN1559B_3279_RING` drawn luma 21 → 20, a named fall: tile
    (13, 156), 70 pixels, takes the packet's piece, 50.7 → 48.6
    against theirs 58.5;
  - `RUN1559B_3279_PLUME` and `RUN1570_PLUME`, by single pixels;
  - `RUN1559B_3279_SELECTED` 1,443 → 1,441;
  - `RUN1814B_3294_TREES_PAST_SIGHT` 81,369 → 81,367.

**Diff-backed**: the intersections, 51 of 54 and 561 of 599, and the
pieces they pick. **Read alone**: `mark_splits`' arms and its clears,
from one reading of the decompile. No score separates them from the
marks.

**Not established.**
- ~~The 38 of run1559b's 599 and the 3 of run1814b's 54 still apart. One
  candidate is `mark_splits`' joins, which are not written. Another is
  `fixup_lines` or `delete_straglers` in the fourth pass. Those two were
  read only for writes to the low byte, and a pattern search found none.~~
  Item 4678 (§6.6): neither. `add_roads`' own marks took 12, the start's
  seeded roads hold 27, and the line passes' pushes hold the rest.
- The white and yellow lines are still the client's evaluation plus
  `corner_loops`, not the mesh's history (4677a).
- ~~(16, 156)'s pick, on the same candidate as the packet's: the fractal
  height, or `find_map`'s order.~~ Item 4682 (§6.7): neither; the piece
  was picked on `E` before a neighbour's `mark_splits` zeroed it.
- A map's own roads (`RoadMesh::seed`) carry no history; neither
  photograph's ring is one.

## 6.6 The intersections a tile takes as it is laid (item 4678)

*2026-11-25, Opus 5.5. The ledger: `docs/journal/2026-11-25-item-4678.md`.
`sim::movement::mesh`'s `SimRoads::mark_intersections`; the test
`a_tile_laid_into_a_gap_marks_itself` (sim) and the re-pinned rows of
`roads::tests`. This item touches `crates/sim`.*

**Where the marks were missing.** `Roads::add_roads@0088f4b0` runs the
texture marks twice. §6.5 built the second run, inside
`redo_changed_roads`. The first run is `add_roads`' own second pass,
over the tiles the call lays: where `set_diags` answers zero it runs
`mark_splits(1)`, `mark_white_lines(1)`, `mark_yellow_lines(1)`,
`mark_intersections` and `fixup_lines(1)` (`add_roads:334`–`338`). The
sim's `RoadsView` left that pass empty. A tile laid joined both ways,
into a gap between two runs, takes its bits there and is never redone,
because the redo lists hold its neighbours and not the tile itself.
`SimRoads::mark_intersections` now runs `RoadMesh::mark_intersections`
there: `mark_splits`' clears, then the marks.

**The value diff** (the packet's `road_records.py` flags against
`candidates`):

| tile | theirs | before | now | piece theirs | before | now |
|---|---|---|---|---|---|---|
| run1814b (11, 154) | `4400cc04` | `4400cc00` | `4400cc04` | 15 / 7 | 16 / 3 | 15 / 7 |
| run1814b (11, 160) | `11003310` | `11003300` | `11003310` | — | — | — |
| run1814b (15, 155) | `4500cf04` | `4500cf00` | `4500cf00` | the packet's | | |

- *run1814b's box* (`RUN1814B_PLATE_CANDIDATES`): intersections **51 →
  53 of 54**. Laid on the packet's piece (`RUN1814B_PLATE_PIECES`) **52 →
  53**; (16, 156) is left, the fractal's pick.
- *Draw 81* (`RUN1833_DRAW_81`): the piece's texcoord on our walk **912 →
  930 of 954**.
- *run1559b* (`RUN1559B_RECORDS`): intersections **561 → 571 of 599**, the
  packet's piece **453 → 459 of 490**.
- *The rows*: `RUN1814B_3294_FARM_UNDERLAY`, the underlay alone, luma
  32 → 31, a named fall. Tile (14, 168) reads Y 171.4 against theirs
  142.8 both before and after, and the frame's white moved it over the
  reader's edge. The drawn farm row holds 48 of 48.

**What is still apart, by a trace of each tile's history** (a temporary
trace on the mesh, not kept):
- *run1559b, 27 of 28*: the start's own roads. That walk opens on the
  original's dump, so `RoadMesh::seed` builds those elements with flags
  cleared and no marks. In the original they were laid one tile at a
  time. No history the door carries reaches them, short of the start's
  laying order. The 28th, (215, 82), was laid on frame 1688; it was not
  traced further.
- *run1814b, (15, 155)*: laid on its `add_roads` call and marked `S`. In
  the same call's redo, (14, 155), an `E|S|W`, runs `mark_splits`: its
  `S|W` arm joins east and zeroes (15, 155)'s low byte. Nothing redoes
  (15, 155) afterwards. In the original something must. (15, 155)
  already holds `W`, so `mark_splits`' `set_neighbor` makes no fresh
  join and does not push it. The candidates are the line passes:
  `mark_white_lines` (16 `add_unique` sites), `mark_yellow_lines` (12),
  `fixup_lines` (16) and `delete_straglers` (4) each push a neighbour
  whose line bits they freshly set or drop onto the ping-pong's other
  list. That list is redone and re-marked. Modelling that means the
  lines live in the mesh (4677a).

**Diff-backed**: run1814b's 53 and run1559b's 571, and the pieces they
pick. **Read alone**: that `add_roads`' second pass runs the marks on the
tile it lays (`add_roads:334`–`338`), and that the line passes push onto
the lists, from one reading.

**Not established.**
- ~~Which line pass redoes (15, 155) in the original~~ (item 4687, §6.8:
  the line passes' pushes, with `leech_codes`' line half), and whether the
  lists' extra redos are sim-idempotent. A redo runs
  `mark_and_trim_directions`, `leech_codes` and `set_diags` again, and
  `set_diags` can lay a road. ~~Still open: §6.8 redoes those tiles for the
  texture alone (4687a).~~ Item 4781 (§6.9) gives them all four passes.
- ~~(16, 156)'s pick on the packet's own candidate (`11003300`): theirs
  element 15 at 4, ours 16 at 0. Either the fractal's height or
  `find_map`'s order.~~ Item 4682 (§6.7): the intersections the pick read.
- The start's roads on a dump-opened walk: the original's laying order.

## 6.7 The piece a tile was picked on (item 4682)

*2026-11-25, Opus 5.5. The ledger: `docs/journal/2026-11-25-item-4682.md`.
`sim::movement::mesh`'s `Elem::picked` and `RoadMesh::note_pick`, the
door's `RoadTile::picked`, and `client::roads::laid`; the test
`a_piece_keeps_the_intersections_it_was_picked_on` (sim) and the
re-pinned rows of `roads::tests`. This item touches `crates/sim`.*

**Neither candidate.** §6.6 left (16, 156) to the fractal's height or
`find_map`'s order. Both are ours on every other record in run1814b's box:
the 43 other records with more than two candidates each pick the
packet's index at our own height. At (16, 156) our height is 30. On `11003300` the sixteen
candidates run elements 15 to 18, four turns each. Height 30 gives index
4, element 16 at 0. The packet's 15 at 4 is index 2, which needs a height
of 13 to 18. On `11003310` or `11003301` (22 candidates) height 30 gives
element 15 at 4.

**Where the piece is picked.** `RoadsOut::find_piece@00890c90` runs
`RoadsPieces::find_map@00897840` on the element's flags as they stand and
writes the element and the turn into the record. Two callers run it:
`Roads::redo_changed_roads@0088e670`'s fourth pass, after every listed
tile's marks, and `Roads::add_roads@0088f4b0`'s own last pass
(`add_roads:402`). A tile off the list is never picked again. Its low
byte can still change: a listed neighbour's `mark_splits` zeroes it
(§6.5). The record then holds today's flags and yesterday's piece. Our
client picked every frame from the flags as they stand.

**The build.** The mesh keeps `Elem::picked`, the intersection byte as
`find_piece` last read it. `note_pick` writes it at both callers. The door
carries it, and `roads::laid` picks on the candidate with its low byte
replaced by `picked`. `candidates` still answers the flags as they stand,
which is what the packet's records print.

**The value diff** (the packet's `road_records.py` element and turn
against `roads::laid`; ours picked on the byte the door carries):

| tile | theirs | ours before | ours now | picked on | now |
|---|---|---|---|---|---|
| run1814b (16, 156) | 15 / 4 | 16 / 0 | 15 / 4 | `10` | `00` |

- *run1814b's box* (`RUN1814B_PLATE_PIECES`): the packet's piece **53 →
  54 of 54**.
- *Draw 81* (`RUN1833_DRAW_81`): our walk's piece texcoord **930 → 948
  of 954**, what the packet's own picks give. The six apart are
  (12, 156), which the buffer holds no box of.
- *run1559b* (`RUN1559B_RECORDS`): the packet's piece **459 → 471 of
  490**. All 21 drawn tiles picked on a byte other than the standing one
  take the packet's piece, among them (180, 109) on `44`, (185, 108) on
  `10`, (195, 116) on `40` and (232, 95) on `11`, each standing `00`.

**Diff-backed**: run1814b's 54, draw 81's 948 and run1559b's 471.
**Read alone**: that `find_piece` has no caller but the two above, from
one search of the export for its name.

**Not established.**
- The white and yellow bytes the pick read. Ours are the client's
  evaluation as the tile stands, not as it stood at its pick. ~~The line
  passes' pushes (4677a) would carry them.~~ Item 4687 (§6.8): the mesh
  carries them now (`RoadTile::lines`); the client does not read them yet
  (4687b).
- run1559b's 19 still apart: the start's seeded roads (4678a) and the
  line bytes above.

## 6.8 The line passes and their pushes (item 4687)

*2026-11-25, Opus 5.5. The ledger: `docs/journal/2026-11-25-item-4687.md`.
`sim::movement::mesh`'s `Elem::lines`, `Elem::joins`, `RoadMesh::tex`,
`white_lines`, `yellow_lines`, `fixup_lines`, `delete_straglers`,
`leech_lines` and `Sim::texture_redo`; the door's `RoadTile::lines`; the
test `a_joined_corner_holds_its_ring` (sim) and the re-pinned rows of
`roads::tests`. This item touches `crates/sim`, texture only.*

**What redoes (15, 155).** §6.6 left run1814b's (15, 155) with its `S`
zeroed by (14, 155)'s split and nothing to redo it. The four line passes
each set a line bit on a neighbour and, when the bit is fresh, push the
neighbour onto the ping-pong's other list with `ArrayBase<int>::add_unique`:
- `RoadsOut::mark_white_lines@00892c10`, 16 sites;
- `RoadsOut::mark_yellow_lines@00892550` through
  `RoadsOut::set_neighbor@00890c30`, 12;
- `RoadsOut::fixup_lines@00891210`, 16;
- `RoadsOut::delete_straglers@008910b0`, 4, the tile itself.

A pushed tile is redone by `Roads::redo_changed_roads@0088e670` in the
next round, and its marks are run again. Those fresh bits exist only
because `RoadsOut::leech_codes@00890da0` copies a neighbour's line bits
along with its claim: north's `0x400` becomes this tile's `0x8000`, and so
on, eight bits for each cardinal. That copy is what holds a joined corner's
ring (`client::roads`' `corner_loops`) through a redo's `flags = 0`.

**The build.** The mesh keeps the line bytes (`Elem::lines`, `0x00ff_ff00`
of the dword) and `mark_splits`' joins on the tile's own element
(`Elem::joins`). Both are texture only, and the redo's `flags = 0` clears
both. The four passes run in the original's order, inside
`mark_intersections` and the fourth pass. `leech_codes` takes its line half
(`leech_lines`). In the original a pushed tile's redo rewrites its
connections, and the simulation must not (parked 4687a). So the pushes go
to two texture lists of their own (`RoadMesh::tex`). A tile on one of
those, and not on the matching simulation list, is redone by
`Sim::texture_redo`: its lines, intersections and joins are cleared, then
`leech_lines`, the marks, `fixup_lines`, `delete_straglers` and the pick
run on its connections as they stand. `set_diags` is not run; the marks run
as its zero answer would let them. The cursor and the caches are restored
afterwards. `add_roads`' ping-pong counts both lists, so a round with only
texture tiles still runs. *Amended by item 4772 (§6.9, "One list in push
order"): `RoadMesh::tex` and `Sim::texture_redo` are retired; the pushes
go onto one list per side in push order (`RoadMesh::order`), and a texture
tile takes the same steps in its place among the rest (`SimRedo`).*

**The value diff** (the packet's `road_records.py` flags; ours the door's
`lines` and `inter`):

| tile | theirs | ours before | ours now |
|---|---|---|---|
| run1814b (15, 155) | `4500cf04` | `4500cf00` | `4500cf04` |
| run1814b (12, 155) mesh lines | `3f00` | (none) | `3f00` |
| run1814b (11, 155) mesh lines | `f300` | (none) | `f300` |

- *run1814b's box* (`RUN1814B_PLATE_CANDIDATES`): intersections **53 → 54
  of 54**. With `tex_push` returning at once, (15, 155) reads `4500cf00`
  again and the row is 53 (red).
- *run1814b, every record with an element* (a probe, not kept): the
  mesh's white byte 126 of 126, its yellow 126 of 126, and the
  intersections 126 of 126.
- *run1559b* (`RUN1559B_RECORDS`): intersections **571 → 580 of 599**,
  and the packet's piece holds at 471. The mesh's white is 597 of 599 and
  its yellow 596 of 599. The client's own white is 598.
- *The rows*: `RUN1559B_3279_RING`'s drawn luma is **20 → 21 of 24**, back
  where it stood before item 4677's named fall. `RUN1559B_3279_PLUME`,
  `RUN1570_PLUME` and `RUN1559B_3279_SELECTED` each move by single
  pixels, through the frame's white.
- `RUN1814B_PLATE_PIECES` holds at 54 and `RUN1833_DRAW_81` at 948.

**Diff-backed**: run1814b's 54 and run1559b's 580, and the mesh's line
bytes against both packets (a probe). **Read alone**: the texture-only
redo standing in for the original's full one. The two differ only where a
pushed tile's `set_diags` would answer non-zero, or its re-derived
connections would differ from the standing ones.

**Not established.**
- ~~Whether the original's redos of pushed tiles ever change a connection
  (4687a).~~ They do: item 4781 (§6.9, "Every tile on the list takes the
  four passes") gives them the original's four passes, and (18, 163)'s
  trim on run1559b's frame 2505 gains an `S`.
- ~~The client still draws from its own white and yellow
  (`candidates`, `corner_loops`), not from the mesh's lines (4687b).~~
  Item 4690 (§6.9): the candidate is the mesh's word.
- `mark_splits`' joins on the neighbour it joins, and `mark_yellow_lines`'
  dropped claim, are not kept past the pass.
- run1559b's 19 apart, as in §6.7.

## 6.9 The client picks on the mesh's lines (item 4690)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4690.md`.
`client::roads::candidates` and `word`; `corner_loops` and the client's own
white marks are retired; the test `the_candidate_is_the_door_s_word` and the
re-pinned rows below. No `crates/sim` change.*

**The build.** The candidate `find_map` matches is now the record's dword
as the simulation's mesh leaves it: `RoadTile::dirs` on top, the line bytes
in place (`RoadTile::lines & 0x00ff_ff00`, §6.8), and `RoadTile::inter`
(§6.5) below; `laid` still swaps in the intersections the piece was picked
on (§6.7). Until now the client marked its own white once on the mesh as it
stood, with every joined corner's ring added (§6.4), and no yellow at all.

**Picking on the lines as they stood at the pick moves nothing.** A probe
(not kept) recorded `Elem::lines` in `note_pick` beside `picked` and gave the
client those instead. It laid the same 500 pieces, with the same 480 the
packet's and the same 20 apart. So no `picked` is kept for the line bytes.

**The value diff** (run1559b's packet through `road_records.py`, the item
4199 dump; ours the door at the photograph's frame):

| tile | theirs | ours before (own white) | ours now (mesh) | piece, theirs / before / now |
|---|---|---|---|---|
| (215, 81) | `5418e440` | `5400e440` | `5418e440` | 2·1 / not laid / 2·1 |
| (216, 83) | `45814e00` | `45004e00` | `45814e00` | 2·3 / not laid / 2·3 |
| (224, 83) | `55817e01` | `55007e01` | `55817e01` | 46·0 (off page 0) / 33·1 / not laid |
| (17, 163) | `11003300` | `11003300` | `11103300` | 17·0 / 17·0 / not laid |
| (18, 163) | `11003310` | `11003310` | `11122110` | 17·4 / 17·4 / 20·2 |
| (19, 163) | `4500cf04` | `4500c904` | `4506c904` | 1·3 / not laid / 2·7 |

- *run1559b* (`RUN1559B_RECORDS`): **the packet's piece 471 → 480, laid
  490 → 500**; yellow joins the row at 596 of 599 (the client's own was
  584); white 598 → 597 (a named fall: (18, 163)). The crossroads at
  (215–216, 81–83) and (223–224, 81–83) carry yellow: their twelve now
  match, eleven are laid as the packet's piece, and (224, 83)'s element 46
  is off page 0 for both.
- *The T at (17–19, 163)*, on the capital's ring: the mesh's yellow is
  `10`, `12` and `06` where the packet holds none, and (18, 163)'s white is
  `21` where theirs is `33` (4690a). (17, 163) matches no page-0
  orientation and is left bare; the eye sees it as a notch in the ring's
  south-west edge.
- *The rows*: `RUN1559B_3279_RING` drawn hue 21 → 20 of 24 (the bare
  tile, 767 pixels: the still's (163, 162, 61) against theirs
  (148, 126, 103)); `RUN1559B_3279_GROUND_STILL` 1,106 → 1,105 and
  `GROUND_STILL_SRGB` 1,020 → 1,019 and `LAND_LIGHT_ROWS`' ground row with
  it; `RUN1559B_3279_SELECTED` selected `[1442, 1326]` → `[1438, 1322]`;
  `RUN1559B_3279_PLUME` 10,765 → 10,764, `RUN1570_PLUME`'s past 1,933 →
  1,932. All are named falls through the frame's mean and its white.
- run1814b holds: `RUN1814B_PLATE_CANDIDATES` 54 of 54,
  `RUN1814B_PLATE_PIECES` 54, `RUN1833_DRAW_81` 948.

**Diff-backed**: every column of `RUN1559B_RECORDS` and run1814b's plate
rows. **Read alone**: nothing new. The candidate is the door's bytes.

**Not established.**
- ~~Why the mesh marks yellow on the T at (17–19, 163), where the packet
  holds none (4690a).~~ Answered by item 4722
  (`docs/journal/2026-11-27-item-4722.md`): the yellow is from row 164,
  which stood earlier, kept after its clear by `leech_codes`' line half in
  three loops whose tiles are never cleared in one redo batch.
- ~~Whether merging the texture tiles into the redo list in push order
  breaks the loops (4722a).~~ Answered by item 4772 (below): it breaks the
  (19, 163) ↔ (19, 164) loop and the (18, 163) ↔ (19, 163) loop, but not
  the (17, 163) ↔ (18, 163) one.
- Why (17, 163) and (18, 163) never share a redo batch after row 164's
  clear, in our walk, where the packet's lines say the original cleared
  them together (4772a). Each tile's redo pushes the other onto the
  opposite list (`fixup_lines`' turn), so the pair alternates for as long
  as the redo runs. ~~The original's pushes in the clear of row 164 are the
  reading that would settle it: `add_roads`' remove arm's marks, and
  which list each push names.~~ Item 4774
  (`docs/journal/2026-11-27-item-4774.md`) read the remove arm and killed
  it. `Roads::road_cleared@008955d0` queues one removal and runs
  `add_roads@0088f4b0` per tile. Its first pass calls
  `clear_roads@0088fef0`, which pushes the tile's N, S, E and W road
  neighbours onto `changed_roads` in that order, and so does ours. Row 164
  goes one tile per call, (16, 164) to (20, 164) in ascending x. The clear
  of (18, 164) puts (18, 163) alone on the list, beside (19, 164). Also
  killed: `mark_splits@00891d40`'s `set_neighbor` pushes, which ours does
  not make (below). Built, they left `RUN1559B_RECORDS` at 481. ~~Still
  open (4774a): the order the original clears row 164 in, and the
  phase the 11-round cap stops the period-2 loop on.~~ Item 4776
  (`docs/journal/2026-11-28-item-4776.md`) killed it, by a trace and a
  reading. Row 164 goes on frame 2505, when a nuke's damage round closes
  building index 2006 (type 22, at (19, 167)). `mask_building`'s unmask
  ends in `unplace_roads`, which clears its ring (16..20, 164..168)
  column by column. `BuildType::mask_me@006312a0` ends its unmask the
  same way, in `place_roads@0063c580` with `param_5 = 0`, and all three
  of `place_roads`' ring loops run x outer, y inner. The cap is the
  same: `add_roads`' tail breaks after the eleventh redo
  (`10 < local_3c`) and zeroes both counts, as `add_roads_steps` does.
  So the clear order and the cap's phase are the original's.
- ~~Why the period-2 leech loop between (17, 163) and (18, 163) does not
  keep the yellow in the original (4776a).~~ Answered by item 4781
  (below, "Every tile on the list takes the four passes"): the full
  passes' trim gives (18, 163) its `S` on frame 2505, and the loop never
  starts. ~~Why (17, 163) and (18, 163) never share a batch (4772a)~~ is
  answered with it: they do not need to.
- Whether a line pass's tile, now taking `set_diags` and
  `clear_support`, ever lays or lifts a road the world sees (4781a). The
  corpus's pins hold; no probe counted it.
- `mark_splits@00891d40` pushes the neighbour it newly joins onto the
  list named by its argument (`set_neighbor@00890c30`, then `add_unique`).
  Ours makes neither the join on the neighbour nor the push (4774b).
  Built, they moved no row, so they are not built.
- run1559b's 19 apart: 17 an intersection bit or a white the packet holds
  and we do not (4199a), (211, 84) as §6.7, and (18, 163).

### One list in push order (item 4772)

*2026-11-27, Opus 5.5. The ledger: `docs/journal/2026-11-27-item-4772.md`.
`sim::movement::mesh`: `RoadMesh::order` replaces `RoadMesh::tex`, and
`SimRedo` walks it; `Sim::texture_redo` is retired. A `crates/sim` change
to the mesh's texture alone.*

**The build.** In the original, the tiles a line pass pushes share
`changed_roads` / `changed_roads2` with the tiles the simulation pushed, in
push order, and `redo_changed_roads@0088e670` runs its four passes over
the one list. Ours kept the line passes' pushes on two lists of their own
and redid them after the simulation's passes (§6.8). Now every
`add_unique` goes onto `RoadMesh::order`, each tile once where it was
first pushed; `RoadMesh::redo` keeps only which of them are the
simulation's. `redo_changed_roads_steps` walks `order`. A tile that is
not the simulation's takes, in its place: no `clear_support`; in pass two
its lines, intersections and joins cleared, with no trim; in pass three
`leech_lines` and the marks on its own refilled cache, with `set_diags`
taken as zero; in pass four `fixup_lines`, `delete_straglers` and the
pick. Its cursor is `SimRedo::cur`, and each of its steps restores the
mesh's cursor and caches after, so a simulation tile's steps read what
they read before. Nothing the simulation reads is written: the sim
crate's mesh tests pass unchanged.

**The value diff** (run1559b's packet against our door at the
photograph's frame):

| tile | theirs | before | now | piece, theirs / before / now |
|---|---|---|---|---|
| (17, 163) | `11003300` | `11103300` | `11103300` | 17·0 / not laid / not laid |
| (18, 163) | `11003310` | `11122110` | `11023110` | 17·4 / 20·2 / not laid |
| (19, 163) | `4500cf04` | `4506c904` | `4500cf04` | 1·3 / 2·7 / 1·3 |

- *run1559b* (`RUN1559B_RECORDS`): **the packet's piece 480 → 481**,
  white 597 → 598, yellow 596 → 597; laid 500 → 499 (a named fall:
  (18, 163)'s candidate matches no page-0 orientation).
- *The rows*: `RUN1559B_3279_RING` drawn hue holds at 20, luma 21 → 20 of
  24 (tile (18, 163), 81 pixels, bare: the still's (161, 162, 60) against
  theirs (124, 119, 121)); `GROUND_LUMA_STILL` run1559b 1,109 → 1,108;
  `LAND_LIGHT_ROWS` run1559b's luma 1,080 → 1,079 and 1,109 → 1,108;
  `GRASS_HUE` untinted 964 → 965; `RUN1559B_3279_SELECTED` `[1438, 1322]`
  → `[1437, 1321]`; `RUN1559B_3279_TANKS_HAZE`'s control 1,319 → 1,318;
  `RUN1559B_3279_PLUME` and `RUN1570_PLUME` by one or two. All but the
  ring's own move through the frame's mean and its white.

**The kill.** The item was booked at 482 and ring hue 21, on the
hypothesis that one list in push order clears (17, 163) and (18, 163) in
one batch. It does not. A trace of every batch holding them (probe, not
kept): after row 164's clear, each holds one of the two, and each redo
pushes the other onto the opposite list. Push order cannot join tiles that
are never on the same list (4772a).

**Diff-backed**: every column of `RUN1559B_RECORDS`. **Read alone**:
that the original's redo list holds the line passes' pushes in push order
(`redo_changed_roads@0088e670`, `set_neighbor@00890c30`, as item 4722
read them).

### Every tile on the list takes the four passes (item 4781)

*2026-11-28, Opus 5.5. The ledger: `docs/journal/2026-11-28-item-4781.md`.
`sim::movement::mesh`: `RoadMesh::redo` (the simulation's own entries) and
`RoadMesh::tex_push` are retired; `SimRedo` loses its texture-only cursor.
A `crates/sim` change to the mesh's road directions.*

**The build.** `redo_changed_roads@0088e670` gives every tile on its list
the four passes: `clear_support(x, y, 1)`; `flags = 0` over the whole
dword, `fill_cache` and `mark_and_trim_directions`; `leech_codes` whole and
`set_diags`; then `fixup_lines`, `delete_straglers` and `find_piece`. Since
item 4772 ours walked the one list in push order but gave a tile only a
line pass pushed less: no `clear_support`, its directions kept untrimmed,
`leech_lines` alone and `set_diags` taken as zero. Now every tile on
`RoadMesh::order` takes the same four passes, and a line pass's push is an
`add_unique` like any other.

**The first act** (a trace, not kept: each redo holding a tile of
(16..20, 163), short passes against full). They part on frame 2505's third
redo, the `changed_roads` walk after (17, 164)'s clear, which holds (18,
163) as a line pass's push. The short passes keep its directions at `11`
(E, W). The full passes' trim gives it `15` (E, S, W), toward (18, 164),
which is still a road then. From there the words of (16..19, 163) hold
through every later redo of the round, and the period-2 loop between (17,
163) and (18, 163) (4772a) never starts: (17, 163)'s line byte stays
`0027` where the short passes' leech took it to `1827`, the yellow `18`.

**The value diff** (run1559b's packet against our door at the
photograph's frame):

| tile | theirs | before | now | piece, theirs / before / now |
|---|---|---|---|---|
| (17, 163) | `11003300` | `11103300` | `11003300` | 17·0 / not laid / 17·0 |
| (18, 163) | `11003310` | `11023110` | `11003310` | 17·4 / not laid / 17·4 |

- *run1559b* (`RUN1559B_RECORDS`): **white 598 → 599, yellow 597 → 599,
  laid 499 → 501, the packet's piece 481 → 483.**
- *The rows*: `RUN1559B_3279_RING` drawn **hue 20 → 22**, luma 20 → 21 of
  24. (17, 163), 767 pixels: the still's (163, 162, 61) → (143, 135, 105)
  against theirs (148, 126, 103). (18, 163), 81 pixels: (161, 162, 60) →
  (152, 141, 110) against theirs (124, 119, 121), agreeing on both.
  `RUN1570_RING` drawn hue 22 → 23: (19, 163), the T, agrees on hue.
  `RUN1559B_3279_GROUND_STILL` 1,105 → 1,107, `GROUND_STILL_SRGB`'s
  run1559b 1,019 → 1,021, `GROUND_LUMA_STILL`'s run1559b 1,108 → 1,109
  (back from item 4772's named fall), `LAND_LIGHT_ROWS`, `RUN1559B_3279_SELECTED`,
  `RUN1559B_3279_TANKS_HAZE`'s control, `RUN1559B_3279_PLUME`,
  `RUN1570_PLUME` and `RUN1570_FLAME` by one or two, through the frame's
  mean and its white.

**What the simulation reads.** The full passes can reach the world:
`clear_support` takes a filled tile away, and `set_diags` can lay one.
On the corpus they move nothing that is pinned. `rondata`'s `diff::`, 2,344
tests at release with every parity row, floor and held-out score in them,
passed whole on the built tree, the sim crate's mesh tests and the redo
sweep (`roads_redo_changed_roads`, against the emulated original) with
them. Whether a line pass's tile ever lays or lifts a road the world sees
is not established: no probe counted it.

**Diff-backed**: every column of `RUN1559B_RECORDS`, against the packet.
**Read alone**: that the original's redo gives a line pass's push the same
four passes as any other tile (`redo_changed_roads@0088e670`, as item 4776
read it; the listing walks one list and branches on nothing but
`get_road_data`).

## 6.10 The HUD's frame: the minimap's window (item 4694)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4694.md`.
`client::frame`; the row `RUN1814B_3294_MINIMAP_FRAME`. No `crates/sim`
change.*

**Why.** Ramon's play (DECISIONS 158 §11): the HUD does not read as the
game's. The client's HUD is `docs/HUD.md`'s plain one, text and rectangles.
This item is the first piece of the original's own interface art, drawn
where the original draws it.

**The name plate is already drawn.** Item 4694 was booked for the plate
under the selected capital. `client --lobby --frame 3294 --look
2639.94,30287.94 --select 2000 --still` draws `★ Napata` where the
photograph does (item 4410's `selection::plates`). The pass's still came
from `still_minimap` with no names (`&|_| None`), so it drew no plate.
No row is booked for the plate.

**The atlas.** `TEX_CIV` in `interface.xml` is `art\iface_AS0_assets.tga`.
`IFaceMainBase::age_update@00810b10` replaces it with
`art\iface_<code>_assets.tga`. It picks the code from the console's ages
owned and its nation's `Tribe::build_continent` (`+0x64`; `types.txt`):

| ages owned | 0, 1 | 2, 3 | 4, 5, 7, 8 | 6 |
|---|---|---|---|---|
| 0 to 2 | MD0 | AS0 | SA0 | IRO |

Ages 3 and 4 run 0 to 8 as MD3, NE3, AS3, KO3, SA3, TR3, IR3, USA, EIN.
Age 5 is IND, and 6 and up MOD. Any other `build_continent` takes the
switch's default and appends no code (`client::frame::civ_code`). The codes
are the string table's entries from `int_str_array +0x15720`, 20 bytes
apart, in `internal_strings.xml`'s order. run1814b's Nubians in the Ancient
age draw `SA0`.

**The window.** `<IFACEMINIMAP name="main">` is 332 × 196. Its
`IFACERECT name="map"` is at (10, 26), 317 × 159. Its `back` is `TEX_CIV`'s
(173, 315), 339 × 197. It has four `BUTTON`s, each with its own `tex` crop.
`IFaceMiniMap::on_redraw@008152e0` adds the back at its own width and
height, in white. Ours draws the back 1:1 and the buttons over it, at the
window's origin. That origin is the map rectangle backed off item 4581's
`minimap::QUAD`: (326 − 10, 910 − 26) = (316, 884) on the 1,920 frame. Its
197th row falls off the frame.

**Registered before it was built.** The atlas crop against the photograph,
buttons masked: at (316, 884), 27,550 opaque pixels, 99.9 % within two
levels. At (316, 883) it is 4 %, and at (315, 883) and (317, 883) under 3 %.

**The row** (`frame::tests::the_minimap_frame_on_run1814b`): the window's
pixels whose texel and eight neighbours are opaque, on the photograph at
frame 3294:

| | pixels | within two levels of the photograph | mean luma ×10 |
|---|---|---|---|
| the photograph against the atlas | 32,483 | 31,065 | 944 |
| ours, no frame (before) | | 24 | 1,022 |
| **ours, the frame** | | **31,065** | 968 |

The 1,418 the photograph parts on are all on the idle citizens' button
(`cycle_peasant`): 1,552 of its 1,669 opaque pixels. Theirs is darker, and
it is no crop of the atlas (4694a). ~~(4694a)~~ Item 4764 (§6.25): it
is the back, the button not drawn. 1,380 of the 1,418 are on the button;
38 are white pixels at x 366..400, y 954..975.

The window's half-alpha texels on the diamond's edge move four minimap
rows, each toward theirs. `RUN1564_3279_MINIMAP`'s cells within `NEAR`
go 3,219 → 3,223. `RUN1814B_3294_BLIP_PIXELS_REVEALED` goes 2 → 4.
`FOG_MINIMAP` levels 1 and 2 go 48.0 → 47.9 and 78.1 → 77.6, and its
unfogged twin's levels 0 to 2 each fall 0.3.

**Diff-backed**: the window's origin, its atlas and its crops, against the
photograph's pixels. **Read alone**: the code table's arms other than SA0.

**Not established.**
- The draw order of the map, its overlays and the back. Ours draws the back
  over all three, through the diamond's transparent texels.
- ~~Why theirs draws the idle citizens' button dark (4694a).~~ Answered by
  item 4764 (§6.25): the button is disabled and not drawn.
  `IFaceMiniMap::update_visibility@008154c0` tests the leader's `& 0x80000`.
- The window at a frame other than 1,920 × 1,080. Ours keeps the window at
  `minimap::quad`'s distance from the left and bottom edges.
- ~~The bar's other windows: `IFACEOPTIONS`, `IFACESELECTED`, the stone strip
  and the clock's bar (4694c).~~ The options grid, the stone strip, the
  bar's edges and the pause button: §6.11 (item 4724). `IFACESELECTED`, the
  clock's box and the top's windows remain.

## 6.11 The HUD's bar: the left window and the options grid (item 4724)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4724.md`.
`client::frame::left`; the row `RUN1814B_3294_LEFT_WINDOW`. No
`crates/sim` change.*

**Where the windows are.** `IFaceMain::position_windows@00809250` places
only the selected panel and the garrisons. The rest is interface.xml's.
`<IFACEMAINBASE>` is the bar, 198 tall. Its `left_window` is (0, 34),
316 × 163, and its `mid_window` (316, 1). `<IFACEOPTIONS name="main">`
sits in the left window at its own (3, 0), 313 × 161. Its twenty buttons
are its `POSITIONING`'s: x 0, y −1, rows 41 apart, buttons 63 apart, each
61 × 39.

**The bar's origin** is the minimap window's less `mid_window`'s corner:
(316 − 316, 884 − 1) = (0, 883) on the 1,920 frame. The bar's 198th row
falls off the frame, as the minimap's 197th does. `top_inverse="198"`
alone would put it at 882. The pause button, registered alone, puts it
at 883: `TEX_CIV` (313, 0) at (4, 893) is 456 of 456 within two levels,
and 34 % one pixel either side.

**The pieces, registered on run1814b's photograph** at frame 3294,
`Iface_SA0_assets.tga`, in the order ours draws them:

| piece | crop | where, in the bar | how | within two levels |
|---|---|---|---|---|
| `bar` | (390, 131) 122 × 34 | (0, 0), 316 wide | tiled from x 0 | 5,543 of 5,856 off the clock; its last row lies under the grid |
| `left_tile` | (1, 51) 3 × 93 | (0, 34)..(3, 198) | tiled | all |
| `left_tile_only` | (51, 0) 103 × 3 | (2, 195)..(313, 198) | tiled | all |
| pause | (313, 0) 24 × 19 | (4, 10) | 1:1 | 456 of 456 |
| `misc_tile` ×8 | (155, 0) 28 × 3, (155, 8) 3 × 30 | the grid's rows and columns | tiled from the rectangle's corner | all |
| `misc` ×15 | 6 × 7 and 7 × 6 | the dividers' ends | at the rectangle's size | all |
| `blank_button` ×20 | (211, 20) 60 × 38 | each button, 61 × 39 | stretched, bilinear, unclamped | 35,685 of 35,685 on the fifteen empty slots |

The n-th `IFACERECT` of a name is paired with the n-th `IFACETEX` of that
name. `IFaceOptions::on_redraw@00815a50` and
`IFaceMainBase::on_redraw@00811600` step the two lists together.

**The stretch reads past the crop.** The blank slot is 60 × 38 and the
button 61 × 39. Sampled at the button's texel centres, `l + (x + ½)·60/61
− ½`, and read from the atlas past the crop's edge, the fifteen empty
slots are 35,685 of 35,685. Clamped to the crop they are 33,825, and
every slot's top and bottom rows part. At an offset of 0 or 1 instead of
½ they are near half. Ours is exact in integers, rounded half up
(`frame::left::stretched`).

**The parent first.** The `misc` feet at the grid's bottom lie over the
bar's `left_tile_only`. Drawn the other way, 59 pixels part on rows 1078
and 1079.

**The row** (`frame::tests::the_minimap_frame_on_run1814b`, its second
assertion): the left window's opaque pixels on the frame,

| | pixels | within two levels of the photograph | mean luma ×10 |
|---|---|---|---|
| the photograph against the composition | 61,614 | 45,964 | 516 |
| ours, no frame (before) | | 0 | 820 |
| **ours, the frame** | | **45,964** | 459 |

The 15,650 the photograph parts on are the clock's box, 3,800 (all of
`timer_area2`, 200 × 19, 4724a), and the five slots that hold a picture,
11,850 (the citizen, the sign, the bell, the town and the flag, 4724b).

**Diff-backed**: the bar's origin, each piece's crop, place and fill, the
pairing and the order, against the photograph's pixels. **Read alone**:
that `position_windows` places none of these windows.

**Not established.**
- Why the bar's origin is 883 where `top_inverse="198"` gives 882.
- `tile_random`'s randomness. Every tile here starts at the rectangle's
  corner, and agrees.
- ~~The clock's box (`time_back`, `draw_game_timer@0080a3c0`) and its text
  (4724a).~~ Drawn by item 4727, §6.12. `draw_game_timer` is the victory
  timers'; the clock is `draw_button_row_area@0080f7b0`'s.
- ~~The slots' pictures (4724b): registered 2,379 of 2,379 each, and named
  by the packet's options list, by item 4729's journal; not yet drawn.~~
  Drawn by item 4731, §6.13.
- `IFACESELECTED`, the top's resources box, ~~banner~~ (drawn by item
  4737, §6.14) and population box, and the right side of the bar.
- The bar at a width other than 1,920. Ours draws the left window only.

## 6.12 The HUD's bar: the clock (item 4727)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4727.md`.
`client::frame::left` (`clock_line`, `write_clock`, `CLOCK_FACE`),
`client::frame::clock_line`; the row `RUN1814B_3294_LEFT_WINDOW`. No
`crates/sim` change.*

**Who draws it.** `IFaceMainBase::draw_button_row_area@0080f7b0`, from
`on_redraw@00811600`. It builds `msg`: the speed's name
(`game_speeds[TurnControl::speed]`, `rules.xml`'s `gamespeeds`), `: `, then
`say_timer` of `Game::tick` (`client::hud::clock`). It `add_smooth`s a
texture into a rectangle at the rectangle's size. Then it
`write_cent_l`s `msg` into the same rectangle.

**The box** is `time_back` (`TEX_CIV` (261, 108), 124 × 19) stretched into
`timer_area2` (32, 10), 200 × 19. It is the same unclamped bilinear stretch
as the slots (§6.11). On the photograph at (32, 893), with the text still on
it, the box alone takes 3,064 of 3,800 pixels. Drawn 1:1 instead, it takes
1,084 of 2,356 at its best offset. Interface.xml has three `timer_area2`s;
only `<IFACEMAINBASE>`'s is 200 wide.

**The text.** `write_cent_l@0050f850` puts the pen at
`x0 + (w − text_width) / 2` and `y0 + (h − text_height) / 2`, both
truncated. The font is `fonts`' lookup 27, `clock_size`: `arialbd.ttf` at
12, with `mAscent` 11 and `mFontHeight` 14. The probe read run1814b's packet
font table; Arial Bold's own metrics round to the same 11 and 14. The glyphs
come from the plate's pipeline (§6, `PlateFace::load_face`): hinted cells,
each advance rounded. The shadow is black, one pixel right and one down. It
goes down first, then the text in white.

**The row.** Ours 45,964 → **49,547** of 61,614; luma ×10 459 → 418
(theirs 516). In the box, 3,583 of 3,800 agree. The 217 that do not:
- 71 are the last digit. Ours writes `00:03:39` for frame 3295 (3295 / 15 =
  219, and the packet's `Game::tick` on 3294 is 219). The photograph reads
  `00:03:38`. Written `00:03:38`, the box is 3,617.
- The rest are glyph edges, each under 20 levels.

**Diff-backed**: the box's texture, rectangle and stretch, and the line's
place, face and shadow, against the photograph's pixels. **Read alone**:
the rectangle `draw_button_row_area` resolves (its strings are table
offsets); the pixels pick `timer_area2`.

**Not established.**
- ~~Why run1814b's bar shows tick 218 where the packet holds 219 (4727a).~~
  The photograph is frame 3280's draw, not 3294's: §6.28, item 4892.
- The glyph edges' 146.
- The ranked game's short timer and the paused and cannon branches of the
  line.

## 6.13 The HUD's bar: the slots (item 4731)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4731.md`;
the reading, `docs/journal/2026-11-26-item-4729.md`. `client::frame::slots`
(`selected`, `place`, `SlotArt`, `draw`), `client::frame::bar_slots`; the
row `RUN1814B_3294_LEFT_WINDOW`. No `crates/sim` change.*

**The list.** `BuildOut::make_options@00629ed0` adds a building's options
with a grid cell each, and `setup_selected@008165b0` gives each add its
cell unless an earlier one took it (`slots::place`). For a city centre
selected alone, `slots::selected` builds the city arm in the add order:
- `OPTION_RENAME_CITY` 279 at (3, 0), on the City line and not the
  Forbidden City (line 159);
- the roster's trains and research (`Roster::offered`, item 4334), each
  at its type's `grid_x`/`grid_y` (`TypeData` `+0x5c`, `+0x5d`; the rules'
  `GRID_X`/`GRID_Y`);
- `OPTION_GATHER` 51, the rally point, at (3, 3) (line 898);
- `OPTION_ALARM` 28 at (4, 0), or `OPTION_ALL_CLEAR` 29 while the city's
  alarm is up, for the city's centre (line 982);
- `OPTION_UPGRADE` 50 at (0, 3), `disable` 1, for each building type over
  `0x19e..0x21f` the building may `queue_here`, not its own, not being
  researched (line 1354). The first claims the cell: the Large City, 415.

On run1814b's frame 3294 the selected capital's list is the packet's
`MiscAccess::options`, all five, which the test asserts.

**The pictures** (`IFaceButton::on_redraw@007fc730`).
- A typeless slot's cell is `options.xml`'s entry for the option.
  `OptionInfo::init@0072c530` reads the file positionally and checks the
  count against `NUM_OPTIONS` (0x14b). The shipped file holds 330. Entries
  28, 51 and 279 give (4, 2), (7, 4) and (7, 6) on `TEX_ORDERS_0`, as the
  packet's `option_info` holds them (4729b).
- A typed slot's cell is the type's `TEX_ID`, `TEX_COL`, `TEX_ROW`. For a
  unit that is its `{GRAPH}-DEFAULT-AGE0` entry of `unit_graphics.xml`.
- The crop is `IFACEBUTTONDATA`'s `tex`, 61 × 39, moved by (62 · col,
  40 · row), and by (−1, −1) when disabled. It is drawn 1:1 at the
  button's corner, at colour `0xff`, or `0x80` when disabled. Then the
  overlay, `def_overlay_texs0` or `def_overlay_texs1`, goes on top at
  `0x80` or `0x40`. Each channel is `round(c · k / 255)`.

**The row.** `RUN1814B_3294_LEFT_WINDOW` goes from 49,547 to **61,397 of
61,614**, and the mean luma ×10 from 418 to 516, the photograph's. The
217 that still part are the clock's (§6.12).

**Diff-backed**: the five slots' list, against the packet. Each picture's
crop, the disabled shift, both colours and the overlay, against the
photograph's pixels. **Read alone**: the predicates of the city arm that
this state does not exercise.

**Not established.**
- The arm for any selection other than a lone city centre. Such a
  selection draws twenty blank slots.
- The rally point's branch reads the type's `+0x2c0`. That field is not
  read; the City line is assumed to take it.
- The upgrade loop's check of the ending technology's age is not built.
- Which age a unit's picture takes. `-DEFAULT-AGE0` is assumed; the
  Citizen's AGE3 and AGE5 entries name other cells.
- The disabled flag is taken as `disable ≠ 0`. Only `disable` 1 is
  registered.

## 6.14 The top of the screen: the banner (item 4737)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4737.md`.
`client::frame::banner`; the row `RUN1814B_3294_BANNER`. No `crates/sim`
change.*

**Who draws it.** `IFaceMainBase::draw_caption@0080f360`. It finds
`<IFACEMAINBASE>`'s `caption_ends_left` (`TEX_CIV` (279, 40), 105 × 43),
`caption_ends_mid` ((385, 40), 21 × 43) and `caption_ends_right` ((407, 40),
105 × 43). The banner's width is the left's, ten middles' and the right's:
420. Its left edge is the window's width less 420, halved and truncated:
750 on the 1,920 frame. Its top is the screen's. The rectangle goes to the
render manager's `draw_expander` in white. Then the caption is written over
it: the tribe's name, a string-table separator, and the age's name.

**Registered before it was built.** Each crop alone on run1814b's
photograph at frame 3294, every opaque texel within two levels: the left
at (750, 0), 2,180 of 2,180; the first middle at (855, 0), 525 of 525; the
right at (1065, 0), 2,180 of 2,180. The next best offset of each is under
36 %. Ours lays the middle tiled from the left's edge, ten times.

**The row** (`frame::tests::the_minimap_frame_on_run1814b`, its third
assertion): the banner's opaque pixels,

| | pixels | within two levels of the photograph | mean luma ×10 |
|---|---|---|---|
| the photograph against the composition | 9,610 | 8,749 | 615 |
| ours, no frame (before) | | 0 | 650 |
| **ours, the banner** | | **8,749** | 506 |

The 861 the photograph parts on all lie in x 881..1037, y 4..17. That is
the caption's text, `Nubians: Ancient Age`, which ours does not write
(4737a).

**Diff-backed**: the three crops, the middle's count, the centring and the
top edge, against the photograph's pixels. **Read alone**: that
`draw_expander` tiles the middle rather than stretching it. At 21 × 10 the
two are the same pixels.

**Not established.**
- ~~The caption's text (4737a): `draw_caption` asks `fonts` for lookup 14,
  colour `d4d4d4`, its text rectangle (x0, −2) to (x1, 23), centred by
  `write_cent_l`. Which face lookup 14 is has not been read.~~ §6.22:
  `FontFamily::get(fonts, 14, -1)`, `georgiab.ttf` 14 bold.
- The tab under the banner, about (910..1010, 26..36), with three
  chevrons (4737b).
- ~~The resources box and the population box (4737c, 4737d).~~ The population box: §6.15; the resources
  box: §6.16.

## 6.15 The top of the screen: the population box (item 4739)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4739.md`.
`client::frame::caps`; the row `RUN1814B_3294_CAPS`. No `crates/sim` change.*

**Who draws it.** `IFaceMainBase::on_redraw@00811600` calls
`draw_cap_area@00810370`, `draw_pop_cap@0080ff90` and `draw_city_cap@0080fbe0`
in that order. Their rectangles are `<IFACEMAINBASE>`'s, written against the
frame's right edge from the screen's top: on the 1,920 frame `cap_area`
(1697..1870, 0..25), `pop_cap` (1701..1798, 4..21), `city_cap`
(1799..1866, 4..21). In each cap rectangle:

- **The back**: `IFaceResources::draw_back@0081a920`, the render manager's
  `draw_expander@0051c450` over `item_back_tex`, which is
  `<IFACERESOURCES>`'s `resource_item_tex0`, `1` and `2` off `TEX_COMMON`
  (7, 67 and 7 wide, 19 high). The ends lie at their own widths, stretched to
  the rectangle's 17 rows. Between them the middle is tiled from the left
  end's edge (`tile_horiz@0051f1d0`), the last tile cut to the width that
  remains, each stretched only in height. The colour is `0xff323232` (red
  while the cap is reached and `graphic_tick & 8`), under
  `IFACERENDERTYPE_HIGHLIGHT`: the texel times the colour, doubled. The
  texture's middle row (113, 105, 107) reads (44, 41, 42) on the photograph.
- **The picture**, the `IFACETEX` of the rectangle's name off `TEX_COMMON`
  (29 × 19), `add_smooth`ed to the rectangle's height at its own aspect, the
  width truncated: 29 · 17 / 19 = 25, at the rectangle's corner. Bilinear,
  as the left window's stretch (§6.11).
- **The figure**: `LeaderData +0x940` `/` `+0x7e4` (the muster's `control`
  over its `cap`), or `get_total_cities` `/` `get_city_limit`, written by
  `IFaceRenderManager::write@0051f660` in `numbers_texs[0]`. Those are
  `interface.txt`'s `NUMBERS_TEX[0][0..9]`, `SLASH_TEX[0]`, `PLUS_TEX[0]`
  and `MINUS_TEX[0]` (`IFaceRenderManager::setup_text@0051dd50`), each a
  `TEX_COMMON` crop 15 high, drawn 1:1 and advanced by its own width
  (`char_to_index@0051f4a0`). The line is centred between the picture's
  right and the rectangle's right less one, and between the rectangle's top
  and bottom by the digits' height, both halvings truncated.
- **The divider**, after `draw_pop_cap`'s figure only (`draw_city_cap` draws
  none): `draw_vert_divider@0051d0d0`, thin, at `pop_cap`'s right less one
  for the rectangle's height. `THIN_VERT_BAR` (`TEX_CIV` (155, 8), 3 × 30)
  is tiled down by `tile_random`; on the photograph it starts at its first
  row. Then `thin_tee[0]` and `thin_tee[2]` (`+0x1058`, `+0x1078`; `THIN_TEE[0]`
  and `[2]`, 7 × 5), centred on the bar, the top three rows above the bar's
  top and the foot two rows above its end, as the photograph registers them.

**Registered before it was built.** On run1814b's photograph at frame 3294
the digits of `6/25` lie at (1748, 5) and those of `1/1` at (1835, 5), every
fully opaque texel within two levels, where the centring puts them. The
tees register at (1795, 1) and (1795, 19), 27 of 29 and 26 of 27.

**The row** (`frame::tests::the_minimap_frame_on_run1814b`, its fourth
assertion): the box's opaque pixels,

| | pixels | within two levels of the photograph | mean luma ×10 |
|---|---|---|---|
| the photograph against the composition | 2,847 | 2,840 | 649 |
| ours, no frame (before) | | 2 | 812 |
| **ours, the box** | | **2,840** | 648 |

The figures are ours, off the sim: 6/25 and 1/1 on 3295, asserted. The 7
apart lie on the figures' top row, y 5, at x 1761 and 1838..1840 and
1850..1852: olive (77..91, 75..86, 23..32) in theirs where ours is the back.
The digits' top rows there are transparent.

**Diff-backed**: every piece's place and size, the back's grey and its
modulate, the digits' crops and advance, the divider's bar and tees, against
the photograph's pixels. **Read alone**: the red back while the cap is
reached; `tile_random`'s start row in general (one photograph, one start).

**The chrome** (item 4895). Before the caps, `draw_cap_area` draws the
render manager's `borders[3]` (`<IFACEBORDER name="border3">`, `TEX_CIV`,
the same crops as the resources box's `corner_tex`/`side_tex`) by
`draw_border@0051d260` around `cap_area` (1697..1870, 0..25), then around
`help_button` ∪ `menu_button` grown by 4 (1869..1920, 0..25), then the thin
divider at `menu_button`'s left less one, (1893, 4), for 17 rows. The two
rectangles are the buttons', not `pop_cap` and `city_cap`: `init@00812360`
inits `menu_button` and `help_button` by the strings at `0x14f50` and
`0x14f64`, the two `draw_cap_area` reads. The divider's height is `y1 −
y0`: the listing at `00810583` subtracts the words at `[esp+0x20]` and
`[esp+0x22]` after restoring them, and the decompile's negative figure
is its misprint. The buttons are `IFACEBUTTON_EXPLICIT`, `help_button`
(23 × 19) and `menu_button` (22 × 19) off `TEX_CIV` stretched bilinear to
21 × 17 and 22 × 17 (`IFaceButton::on_redraw@007fc730`'s `add_smooth` at
the window's size). The photograph registers them at their rectangles, 339
of 357 and 339 of 374 opaque texels before the divider. The divider lies
over the help's last column and the menu's first two, so the buttons draw
first. The row on 3280 (§6.28): the box 2,847 → 5,575 pixels, ours 2,840
→ 5,568 within two levels; the 7 apart are 4739a's.

**Not established.**
- The olive runs on the figures' top row (4739a).
- ~~The stone border around `cap_area` (4739b).~~ Drawn, item 4895, above.
- ~~The help and menu buttons and their frames (4739c).~~ Drawn, item 4895.
- Whether the explicit buttons draw an overlay or highlight while pressed
  or hovered; the photograph holds neither.

## 6.16 The top of the screen: the resources box (item 4742)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4742.md`.
`client::frame::resources`; the row `RUN1814B_3294_RESOURCES`. No
`crates/sim` change.*

**Who draws it.** `IFaceResources::on_redraw@0081b3b0` counts the goods
`LeaderData::type_avail` gives, and those not wealth or knowledge for the
market, and on a change calls `adjust_rects@00819a90` and
`adjust_buttons@00819660`. It then draws `draw_market_area@00818f20`,
`draw_resource_area@00818cc0` and `draw_infra_area@00818270`, and the
window's three buttons draw after (`on_button_redraw@0081af70`). All
rectangles are `<IFACERESOURCES>`'s, the window at the screen's (0, 0).

- **The rectangles** (`adjust_rects`). The rows' top is `market_rect0`'s
  top + 12 + `market_title_rect`'s height: 29. The resource area's bottom
  is (`market_sell_rect`'s height + 3) × goods − 3 + 29: 86 for three. The
  market area's bottom is the same over the market's goods: 66 for two.
  With the resource area open (`flags & 2`), it moves right to the market
  area's right less one; the infra area moves to the resource area's right
  less one. On the photograph the flags are 2, so the market area is at
  (0..17, 0..66), the resource area at (16..131, 0..86) and the infra area
  at (130..147, 21..86).
- **Each area's frame**: the render manager's `draw_border@0051d260` with
  `corner_tex0..3` and `side_tex0..3` (`TEX_CIV`). The corners lie 1:1 at
  the rectangle's corners. The top and bottom sides are tiled between
  them, and the left and right sides between the corners' heights, each
  from its first texel. A closed area draws its frame alone.
- **The resource area's top row**: the thick `draw_vert_divider` at
  `resource_button_rect1`'s right (59, 4..21; `THICK_VERT_BAR`,
  `THICK_TEE[0]`/`[2]` at (57, 1) and (57, 19)), then `draw_cap@00819370`
  in `resource_cap_rect`. The cap draws the item back as §6.15's (`0xff323232`
  under `HIGHLIGHT`), then `cap_tex` (`TEX_COMMON` 21 × 17) stretched to
  the rectangle's height less 2 at its aspect, 18 × 15, at its corner plus
  (1, 1). Then the least `LeaderDataEncrypt::resource_cap` (`+0x30`,
  unmasked) of the available goods, from 15,984, over 16, `+` before a
  positive figure, in `numbers_texs[0]` × `GREEN` at the corner plus
  (5 + 21, 0).
- **The thick `draw_horiz_divider@0051cf80`** under the union of the fold
  button and the cap: `THICK_HORIZ_BAR` from (20, 21) for 107, and the tees
  `[3]` and `[1]` at three columns before its left and two before its right,
  two rows above.
- **A row per good** (`draw_resource@00818840`) from `resource_item_rect`,
  in `IFaceMainBase::good_order` (food, timber, metal, oil, wealth,
  knowledge; `init@00812360`), each 20 below the last. Each row has the
  back; then `first_good_tex` moved (21 + 4) × the good's `TypeIndex`, 1:1
  at the row's left + 1, centred on the row by its 19 rows. Then the
  stockpile (`bucket`, unmasked) in white, and `/` and the rate
  (`income`, `^ 0x90236`, as [`crate::hud::rate_text`] writes it) in `GREY`,
  from the row's left + 1 + 21 + 7, two rows down. The thin divider
  (`THIN_HORIZ_BAR`, `THIN_TEE[3]`/`[1]`) goes under every row but the last.
- **The buttons**: the closed areas' (`top_`, `mid_`, `bottom_vert_button_tex0`,
  the middle tiled between) at (3, 3) for 60 rows and (133, 24) for 59, and
  the fold (`resource_button_tex` 1:1 at (20, 4)) with three `up_arrow_tex`
  centred in it.
- **The market opened** (item 5595) is drawn: `docs/CLIENT_INPUT.md` §139.

**Registered before it was built.** Each crop alone on run1814b's
photograph at frame 3294, its opaque texels within two levels: the corners
31..32 of 33 at every corner above; the fold 606 of 663 at (20, 4); food
332 of 332 at (21, 24), timber 325 of 325 at (21, 44), wealth 354 of 354
at (21, 64); the button tops 77 of 77 at (3, 3) and (133, 24); the arrows
19 of 19 at (29, 10), (36, 10), (43, 10); the thick tees 32..33 of 34;
`THIN_HORIZ_BAR` 84 of 84 at (76, 42) and (76, 62); the digits `4`, `9`
and `1` of `491` at (49, 27), (57, 27) and (64, 27), every texel.

**The figures**: food 491/+40, timber 418/+30 and wealth 172/+10, cap +70.
They are ours on frames 3280 to 3284 only: food is 492 from 3291, timber
419 from 3291, wealth 173 from 3285. On 3294 ours is 492/419/173. The box
on the photograph is the record of a frame ten or more before its world.
3285 is a second's boundary (219 × 15); what redraws the window has not
been read (4742a). The row's composition takes the record at 3284.

**The row** (`frame::tests::the_minimap_frame_on_run1814b`, its fifth
assertion): the box's opaque pixels,

| | pixels | within two levels of the photograph | mean luma ×10 |
|---|---|---|---|
| the photograph against the composition | 11,986 | 11,827 | 642 |
| ours, no frame (before) | | 0 | 646 |
| **ours, the box** | | **11,677** | 649 |

The 159 the composition parts on: 90 in the closed areas' buttons,
columns 6..9 and 136..139, where theirs shows chevrons and ours the
plain middle (`tile_random`'s start row, 4742b); the rest on the pictures'
top and bottom rows against the dividers, and dark runs over the figures
(4742c). The still parts on 150 more, the figures' last digits: the live
client writes 3295's record.

**Diff-backed**: every crop's place and size above, the areas' rectangles,
the dividers' bars and tees, the digits' place, the goods' order and
pictures, against the photograph's pixels. The goods' figures are diffed
against the photograph's digits on 3284. **Read alone**: `GREY` as 0x80 (`client::trees`'
tree diffuse names it so; the rate's pixels agree within two levels);
the arms not on the photograph (an open market or infra area, the
flashing backs, a closed resource area).

**Not established.**
- ~~What redraws the box, and so which frame's record it prints (4742a).~~
  The whole screen is frame 3280's draw under the capture's `!ffwd 4`:
  §6.28, item 4892.
- ~~`tile_random`'s start row in the closed areas' buttons (4742b).~~ Not
  the start row: `on_button_redraw@0081af70` draws `right_arrow_tex` (4 × 7,
  `left_arrow_tex` while the area is open) three times, stacked and
  centred as the display button's (§6.24). Item 4895: 11,827 → 11,917 of
  11,986, the 90.
- The pictures' edge rows against the dividers, and the dark runs over
  the figures (4742c).

## 6.17 The HUD's bar: the right side (item 4738)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4738.md`.
`client::frame::right`, `client::frame::left` (`Fill::Mirror`); the row
`RUN1814B_3294_SELECTED`. No `crates/sim` change.*

**Who draws it.** `IFaceMainBase::on_redraw@00811600`, while the bar is
opened, copies `bar` (`TEX_CIV` (390, 131), 122 × 34) with its left and
right swapped and tiles it by `tile_horiz` from `mid_window`'s right edge
to the frame's. `on_window_redraw@00811b60` lays `back` (`TEX_CIV` (0, 371),
160 × 141) by `tile_random@0051f060` over `right_window`: (655, 34) to the
right edge less 14, 161 rows. `tile_random` draws bands of the crop's
height, and for each band `Random::get(0, 1)` picks the crop or the crop of
the same size one row below it. The five buttons `stats`, `chat`, `diplo`,
`ping` and `advanced_options` are `<IFACEMAINBASE>`'s, each its `tex` at
its rectangle (`right_inverse`, negative `width`).

**Registered before it was built**, on run1814b's photograph at frame 3294:
- the strip: every column of x 648..1920 at y 883 is the crop's column
  `(769 − x) mod 122`, 32 of 32 rows (the last two lie under the panel).
  Unmirrored, no offset registers above 272 of 3,904;
- the back at (655, 917): the third and fourth tiles 22,560 of 22,560, and
  the 20-row band below at y 1058, from the crop's first row, 3,200 of
  3,200 per tile. Both bands took the crop, not the alternate;
- `stats` (1891, 893) 475 of 475, `chat` (1861, 893) 513 of 513, `diplo`
  (1810, 893) 912 of 912, `ping` (1782, 893) 475 of 475, where the
  rectangles resolve; `advanced_options` at (1754, 893) 190 of 456: theirs
  is another picture (4738c);
- the selected window's `misc_border` corner at (655, 935): the window's
  origin is `right_window`'s, (655, 917), with `misc_border`'s (0, 18).

**Order.** The minimap window's back is 339 wide, to x 655, over the strip.
The parent's strip goes first; drawn after, it cost the minimap row 185.

**The row** (`frame::tests::the_minimap_frame_on_run1814b`, its sixth
assertion): the right side's opaque pixels, x 648..1920, y 883..1080,

| | pixels | within two levels of the photograph | mean luma ×10 |
|---|---|---|---|
| the photograph against the composition | 242,115 | 211,051 | 556 |
| ours, no frame (before) | | 0 | 1,161 |
| **ours, the right side** | | **211,274** | 552 |

What parts is the selected panel, about 31,000 of the pixels in
x 655..951: `IFACESELECTED`'s borders, the red title `Small City --
Napata`, the picture, the star and the six figures (4738a). The rest: the
display button at x 1906..1917 (4738b), `advanced_options` (4738c) and the
bottom rows.

**Diff-backed**: the strip's mirror and phase, the back's place and both
bands, four buttons' places, against the photograph's pixels. **Read
alone**: that the strip's tiles start at `mid_window`'s right edge in
general; `tile_random`'s pick on any other frame.

**Not established.**
- `IFaceSelected::on_redraw@00826420`'s drawing (4738a): `draw_background`,
  `misc_border` by `draw_border` over two rectangles, `draw_stat` over the
  `stat_short` rectangles, `draw_hitpoints`, `draw_name`, `misc_tile` by
  `tile_random`, `misc` by `add_smooth`; the `object` button's picture
  (~~drawn by items 4748 to 4754, §6.18 to §6.21~~).
- ~~The display button, `collapse_button_up0..2` (4738b).~~ Drawn by item
  4760 (§6.24).
- The `advanced_options` button's picture (4738c).
- ~~The idle citizens' button's dark (4694a) was not reached.~~ Item 4764,
  §6.25.

## 6.18 The HUD's bar: the selected panel's frame (item 4748)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4748.md`.
`client::frame::selected`, `client::frame::caps` (`Atlas::Solid`); the
row `RUN1814B_3294_SELECTED`. No `crates/sim` change.*

**Who draws it.** `IFaceSelected::on_redraw@00826420`, for one object
(`multi == 0`) while the bar is opened, in `<IFACESELECTED name="main">`'s
rectangles, the window at `right_window`'s corner ((655, 917) on the 1,920
frame, §6.17), its parent the `main` rectangle (294 × 158):

- `draw_border@0051d260` in white over each `misc_border` rectangle,
  (0, 18, 129, 142) and (133, 18, 159, 142), with
  `<IFACEBORDER name="misc_border">`'s corners and edges (`TEX_CIV`,
  25 × 25), laid as §6.16's frames are. The edges' alpha is the shadow
  inside each frame.
- `draw_name@008205a0`: the font's vtable `+0x58` fills `name`
  (0, 0, 292, 14) with the owner's `TeamColor::get_unit`; then
  `player_color` (`TEX_CIV` (386, 84), 126 × 46, the wings) at its
  rectangle (0, 18) under `IFACERENDERTYPE_ALPHA` in the same colour; then,
  for a building whose city's flags hold `0x10`, `capital_star`
  (`TEX_COMMON` (278, 158), 22 × 21) at (54, 71). The star's colour is the
  owner's on the photograph: drawn white it agrees on 170 pixels fewer.
- `misc_tile` by `tile_random`, the rectangles and textures paired by
  index, from the texture's first row; then `misc` by `add_smooth` at
  each rectangle's size, which is its texture's.

**Registered before it was built**, a Python composition over item 4738's
still, the panel's x 648..1920, y 917..1080 within two levels of the
photograph: none 172,024; the borders 186,119; the name's fill 189,394;
`misc_tile` 191,649; `misc` 191,732; the wings and the star in the owner's
red 193,844.

**The row** (`frame::tests::the_minimap_frame_on_run1814b`, its sixth
assertion, §6.17's mask):

| | pixels | within two levels of the photograph | mean luma ×10 |
|---|---|---|---|
| the photograph against the composition | 242,115 | 211,051 → **232,857** | 556 |
| ours, no frame | | 0 | 1,161 |
| **ours, the right side and the panel's frame** | | 211,274 → **233,080** | 552 → 545 |

**Diff-backed**: the frames' corners, edges and shadow, the name's fill in
(255, 0, 0), the wings and the star in the owner's colour, the tiles,
against the photograph's pixels. **Read alone**: `misc`'s rectangles with
`bottom_inverse` against the 158-row parent; the panel's other arms (a
unit, a good, a group, an enemy's object).

**Not established.**
- `draw_build_name`'s text, `Small City -- Napata` (4748a): white with a
  black shadow, `write_cent_l` in `name`; the window's font is
  `FontFamily::get(fonts, 10, -1)`, `fonts.xml`'s tenth lookup,
  `city_name_size`, 14 bold at 1280, which the photograph's sans-serif
  does not obviously match. Read the lookup off a packet as item 4727 did.
- The `object` button's picture and `draw_hitpoints`' bar (4748a).
- `draw_stat`'s six figures (4748b): the stat order `{11, 1, 2, 0, 3, 15,
  12, 13, 7, 8, 9, 10, 6, 4, 5, 14, 16..19}` filled row-major into
  `stat_short`; column 0's back at the rectangle's right less its width
  with the icon at its left, column 1's back at its left with the icon at
  its right; the line `write_cent_l` over the back's span.
- ~~The display button (4738b)~~ (drawn by item 4760, §6.24),
  `advanced_options`' picture (4738c).
- ~~`draw_stat`'s six figures (4748b)~~: drawn by item 4750, §6.19.

## 6.19 The selected panel's figures (item 4750)

*2026-11-26, Opus 5.5. The ledger: `docs/journal/2026-11-26-item-4750.md`.
`client::frame::selected` (`Stat`, `STAT_ORDER`, `STAT_ICONS`, `fill`,
`stat_pieces`), `client::frame::building_stats`. No `crates/sim` change.*

**The order and the fill.** `on_redraw` asks `draw_stat@008214d0` for the
cases `{11, 1, 2, 0, 3, 15, 12, 13, 7, 8, 9, 10, 6, 4, 5, 14, 16..19}` in
turn. A case that draws takes the first free `stat_short` slot, row by row,
column 0 before column 1 (`local_78[row + col·4]`). Case 9 takes a
`stat_long` row instead, and is not placed yet.

**One figure.** `RectTemplate<short>` is (left, right, top, bottom). In
column 0, `stat_left` goes at the slot's right less 47 and the icon at the
slot's left. In column 1, `stat_right` goes at the slot's left and the icon
at its right less 20. Both are `IFACERENDERTYPE_ALPHA`, white. The line is
`write_cent_l` over the back's span. Case k's icon is the string table's
entry at `int_str_array +0x16288 + 20k`: `stat_armor`, `stat_attack`,
`stat_antiair`, `stat_range`, and so on in `internal_strings.xml`'s order
to `stat_radius` at 19. `stat_right`, `stat_large` and `stat_left` follow
at `+0x16418`, `+0x1642c` and `+0x16440`.

**Registered before it was built**, by Python over item 4748's still. The
icon per slot, best of twenty: attack 320, armor 339, range 316, garrison
324, power 318, and radius 320 (tied with decoy, whose crop is the same).
These are cases 1, 0, 3, 7, 8 and 19, in that order. Column 0 takes
`stat_left`: 6,934 of 8,840 agree, against 5,734 the other way round.

**The values** (`building_stats`), the sim's, for the capital at 3295:
attack 8, armor 3, range 10, garrison `0/10`, arrows `0/2`, radius 20. The
test asserts them, and they are the photograph's six by eye.

**The row** (§6.17's mask): ours 233,080 → **238,258**, the composition
232,857 → **238,035**, luma ×10 545 → 548. The backs and icons agree. The
lines' glyphs part on 547 pixels. Shifting our text ±1 in x or y only adds
to that (the best other shift gives 896), so the place is right and the
face is wrong.

**Diff-backed**: the backs, the icons, the slot order and the lines'
places, against the photograph. **Read alone**: the other fourteen cases'
tests, and every case's arms on a unit.

**Not established.**
- The window's face, `FontFamily::get(fonts, 10, -1)`. The clock's
  `arialbd.ttf` at 12 stands in for it (4750b).
- The `+` that separates a bonus (`loc_str_array +0xa258`), and the arrows'
  squad sum (`garrison_attack_sum`, which is `pub(crate)`). Neither shows on
  run1814b (4750b).
- ~~The window's face (4750b)~~ and ~~the name's text and its hit points
  (4750a)~~: drawn by item 4752, §6.20; the picture is still apart.

## 6.20 The selected panel's title, hit points and face (item 4752)

*2026-11-27, Opus 5.5. The ledger: `docs/journal/2026-11-27-item-4752.md`.
`client::frame::left` (`PANEL_FACES`, `write_cent`),
`client::frame::selected` (`Panel::title`, `Panel::hits`,
`SelectedLayout::hitpoints`), `client::frame::build_title`. No
`crates/sim` change.*

**The face.** `FontFamily::get@00522810(fonts, size, style)` does not
index `fonts.xml`'s lookups. It takes the font list's entry of that point
size, the style matched exactly first and then by the looser masks, with
`def_style` standing in for a style of −1. `System::init_graphics@00598ac0`
and `change_resolution` set `def_style` to 1, which is bold. So
`on_redraw`'s `get(fonts, 10, -1)`, the figures' face, is `arialbd.ttf`
at 10: the font list's one size-10 entry with `B`, at both 1280 and 1024.
Arial's ascent and descent round to 9 and 2, so `mAscent` is 9 and
`mFontHeight` 11.

**The title.** `draw_name` calls `draw_build_name@00820c30` for a
building. It takes `get(fonts, 12, 1)`, the clock's `arialbd` at 12, and
`write_cent_l`s the line in `name`, white over a black shadow. The line is
one of three `loc_str_array` formats (`translated_strings.xml` in
order). A building that is not a city centre (`is(VILLAGE)` false) takes
`+0xa2e4`, `$BUILDINGTYPE0 -- $CITYNAME1`, over (type, city). A city
centre takes `+0xa30c`, `$CITYNAME1 -- $BUILDINGTYPE0`, over (city, type).
The digit picks the argument, so this too writes the type first. The
Forbidden City (`is(FORBIDDENCITY)`) takes `+0xa2f8`, `$CITYNAME0`. A
building with no city writes its type's name alone. On run1814b the line
is `Small City -- Napata`, as on the photograph.

**The hit points.** `draw_hitpoints@00821150` runs only while the
preference's bit 2 is set. It takes `get(fonts, 10, 0)`, which is
`arial.ttf` at 10, and writes `hits/full` white with no shadow
(`COLOR_NONE`), `write_cent_l` in `hitpoints` (30, 60, 62 × 13). A
building's `hits` is vtable `+0x114` and its full figure `+0x11c(1)`.
Ours are `Building::health` and `Building::hits`: `1200/1200` on
run1814b. A wounded unit appends the out-of-supply mark (`+0xa2d0`) and a
`+` (`+0xa258`); a building does not.

**The row** (§6.17's mask): ours 238,258 → **239,112**, the composition
238,035 → **238,889**, luma ×10 548 → 550.

**Diff-backed**: the three lines' text, place and faces, which the row
counts, and the title's text against the photograph. **Read alone**: the
type's name, which we take from `buildingrules.xml`'s `NAME` where the
original calls the type's vtable `+0x9c` (a nation's
`alternatenames.xml` may change it); the hit points' preference bit; and
the unit and non-capital arms.

**Not established.**
- ~~The `object` button's picture (4752a)~~: drawn by item 4754, §6.21.
- How much of the +854 each of the three lines gives. The row was taken
  once, with all three drawn.
- ~~The hit points' line on run1814b~~: it is not drawn there. The
  profile's `prefs & 2` is clear (item 4754, §6.21), so `draw_hitpoints`
  returns before it writes.

## 6.21 The selected panel's `object` button (item 4754)

*2026-11-27, Opus 5.5. The ledger: `docs/journal/2026-11-27-item-4754.md`.
`client::frame::slots` (`SlotArt::building`), `client::frame::selected`
(`object_button`, `PROFILE_PREFS_2`, `SelectedLayout::object`,
`Panel::picture`, `Panel::health`). No `crates/sim` change.*

**Who draws it.** `<BUTTON name="object">` in `<IFACESELECTED>`, (33, 22),
60 × 35: (688, 939) on the 1,920 frame. `update_selected@00823790` gives
it `type` 4 (`IFACEBUTTON_BUILDING`, by the PDB's enumerators) for a
building (3 for a unit), and its `o` and `who`. `IFaceButton::on_redraw@007fc730`
then draws three things:
- **the picture**: `IFACEBUTTONDATA`'s `IFACEBUTTON_BUILDING` `tex`
  (`TEX_BUILDINGS_0` (0, 0), 61 × 39), moved to the type's `TEX_ID`,
  `TEX_COL` and `TEX_ROW` as a slot's is (§6.13). `clip_scale` cuts it to
  the button: a side larger than the button's keeps its middle. So the
  Small City's (62, 0) on `iface_buildings_civic.tga` becomes (62, 2),
  60 × 35, at 1:1;
- **the overlay**: `def_overlay_texs0` (`TEX_COMMON` (364, 0), 61 × 39),
  drawn by `add_smooth` at the button's 60 × 35. It is stretched,
  bilinear and with straight alpha, its colour ×`0x80`/`0xff`, as the
  slots' is;
- **the bar**, for a building the console sees (`BuildData::is_now_seen`).
  Black over the button less 3 at the left, right and bottom, 5 rows tall,
  so x 691..744 and y 966..970. Inside it, less 1 on each side, the hits
  left's share of the 52 columns, truncated, in `ObjectData::health_level`'s
  colour: `GREEN` at 0, `YELLOW` at 1 to 3, `RED` after.

**The hit points' line.** `draw_hitpoints@00821150` returns at once unless
the player profile's `prefs & 2` is set. `BuildOut::make_options` asks the
same bit before it gives a city centre's panel its four gather buttons.
Run1814b's photograph has neither the line nor the buttons, so the bit is
clear there (`selected::PROFILE_PREFS_2`), as no held packet's profile sets
it (`docs/CLIENT_INPUT.md` §32.9). §6.20's `1200/1200` was drawn in error.

**Registered before it was built**, by Python on the photograph: the
cell at (688, 937) agrees on 1,471 of 2,379 pixels, and on every pixel
inside the button less 2 except the bar. A pixel of the overlay's stretched
top row, at y 940, predicts 0.17 × the picture + 0.83 × 106, which is
(116, 120, 126) against the photograph's (116, 120, 127).

**The row** (§6.17's mask): ours 239,112 → **241,422**, the composition
238,889 → **241,199**, luma ×10 550 → 556, which is the photograph's. The
button is 2,100 of 2,100 pixels within two levels, and `hitpoints`' rectangle
1,950 of 1,950.

**Diff-backed**: the picture's cell and cut, the overlay's stretch and
colour, and the bar's rectangle, colour and length at full health, against
the photograph. **Read alone**: `YELLOW`'s and `RED`'s values, and the
bar's length below full; `clip_scale` set on this button (the pixels show
the cut); the team-coloured lines `on_redraw` draws round an infiltrated
building (`ObjectData::is_infiltrated`); a unit's arm (`type` 3, its
`unit_graphics.xml` picture); the disabled arm's shifts.

**Not established.**
- ~~The display button, `collapse_button_up0..2` at x 1906..1917 (4738b).~~
  Drawn by item 4760 (§6.24).
- `input::city_panel` takes `prefs & 2` as set (item 4261), against
  `PROFILE_PREFS_2` (4754a).

## 6.22 The top of the screen: the banner's caption (item 4745)

*2026-11-27, Opus 5.5. The ledger: `docs/journal/2026-11-27-item-4745.md`.
`client::frame::banner` (`CAPTION_FACE`, `CAPTION_INK`, `CAPTION_Y`,
`caption_line`), `client::frame` (`caption`, `MinimapFrame::banner_with`),
`client::frame::left::write_cent_ink`; the row `RUN1814B_3294_BANNER`. No
`crates/sim` change.*

**The face.** `IFaceMainBase::draw_caption@0080f360` calls
`FontFamily::get@00522810(fonts, 14, -1)`, the integer overload §6.20
read for the panel: size 14, and a style of −1 takes `def_style`, bold.
"Lookup 14" was never a `<LOOKUPS>` tag. The 1280 list's first size-14
bold entry is `georgiab.ttf` `B`, the face the city plates already load
(`selection::PLATE_FACE_FILE`, item 4426, `docs/HUD.md` §6; ascent 13,
height 16).

**The ink and the rectangle.** `text_color[0]` is `0xffd4d4d4` and
`text_shadow[0]` `COLOR_NONE`, so no shadow is drawn (the shadow offsets
are set to 1 and unused). The rectangle is the banner's own x span, with
its y set to −2 and 23 before `Buffer::write_cent_l`, which centres the
line as the clock's is (§6.12): the pen at y 2 on the 16-high face.

**The text.** The tribe's name (`tribes[leader +0xc] +0x18`; nothing
with no tribe), `loc_str_array +0x9d44` (`translated_strings.xml`'s
2013th, `": "`), then the age's name: the type
`leader +0x6eb8 → +0xdc ^ 0x62766` indexes, its `+0x74`; with that index
zero, the first `startingtechs` category's, `Ancient Age`. Ours takes the
tribe's `<TRIBE name>`, and the age type as `TechTree::ages[ages − 1]`
(Classical first), or `rules.xml`'s first `startingtechs` with no age
owned. `draw_caption` then adds two `Spot`s over the tribe's and the age's
widths, the help hot-spots; ours has no help.

**The row** (`frame::tests::the_minimap_frame_on_run1814b`), the mask the
crops' own:

| | pixels | within two levels of the photograph | mean luma ×10 |
|---|---|---|---|
| the photograph against the composition | 9,610 | 9,483 | 615 |
| ours, no frame | | 0 | 650 |
| **ours, the banner and caption** | | **9,483** | **615** |

The 127 still apart are glyph-edge texels, every one in x 882..1035,
y 5..17; the pen and every glyph register on the still beside the
photograph (4745a).

**Diff-backed**: the face, the size, the ink, the centring and the text,
against the photograph's pixels (8,749 → 9,483). **Read alone**: the age
for a leader past the Ancient Age (`TechTree::ages[ages − 1]` for the
type `+0x6eb8 → +0xdc` names): run1814b is at age 0.

**Not established.**
- The 127 edge texels (4745a): the original rasterises through its
  renderer's font atlas; ours hints and covers as §6.6 does. Whether the
  levels part on blending or on coverage is unread.
- A later age's name, and a nation's `alternatenames.xml`, on a
  photograph.

## 6.23 The military tally above the bar's right end (item 4761)

**The window.** The photograph's `MILITARY`, `Scout: 1` and `Cities: 1`
are `StatWin`'s military page. The strings are `translated_strings.xml`'s
3474th, `MILITARY` (`loc_str_array +0x10f68`), and its 3475th, `Cities`
(`+0x10f7c`). The only function that cites either is
`StatWin::setup_entries@007ed7b0`. `StatWin::init@007f0730` reads
`<STATWIN name="statwin">` (500 × 400) from `interface.xml`. It sets the
window's bottom to `scaled_screen_ys − 0xc4` and moves its right edge to the
console's width. The window is therefore x `[W − 500, W)`, y `[0, H − 196)`:
on a 1920 × 1080 screen, x 1420..1919 and y 0..883.

**The page.** `StatWin::on_redraw@007f0e70` draws when the profile's
`prefs & 4` is set and `stat_mode` is not 0. It calls `setup_entries`, and
`stat_mode` 1 is the military page. That page is:
1. The heading.
2. For each unit type in type order, the leader's count of that type, where
   the count is not zero. The type is skipped if it is a worker
   (`TypeData::is_worker`), an `is(CARA)` (`TypeIndex` 0x3b), a merchant, or
   an `is(FISHERMEN)` (0x13d). The line is the type's `NAME`, `": "`
   (`+0x10c20`) and the count.
3. The counts of barracks, stables, siege factories, docks, airbases,
   missile silos, towers and forts at the leader's current upgrade of each,
   where the count is not zero.
4. `Cities: ` and the leader's `city_num`, where it is not zero.
5. The lookouts' count, likewise.

`add_line@007f0660` stores every line in `WHITE`, whatever colour it is
passed.

**The drawing.** `on_redraw` walks the lines from the last to the first. Its
pen starts at the window's height less 3. Each line raises the pen by the
face's height, then `Buffer::write_right_l` ends the line at the window's
width less 3, over a `BLACK` shadow. The face is `FontFamily::get(fonts,
int_str_array +0x1e618, 12, −1, 1)`, the string overload, whose tag is
`data_size`. With line flag 1 the tag is `+0x1e62c`, `data_defeat_size`.
`fonts.xml` gives `data_size` as 14 bold at 1280, and the first such entry
is `georgiab.ttf`: §6.22's caption face. The page draws no back.

**Ours.** `client::frame::tally`: `military_lines` builds the page, and
`compose` writes it. `FrameArt::tally_layers` lays it at
`tally::origin`. `frame::tally_lines` reads the world: the scene's living
units and garrisons of the console by `type_index`, and the cities alive
and owned. On run1814b's 3295 the page is `MILITARY`, `Scout: 1`,
`Cities: 1`, as the photograph's. `RUN1814B_3294_TALLY` counts every pixel
of x 1780..1919, y 830..883. Ours within two levels of the photograph's
went from 4,937 to 6,129 of 7,560, and the luma ×10 from 777 to 911,
against the photograph's 914. By eye, the place, the face and the shadow
register.

**Not established.**
- The building lines and the lookouts (4761a). run1814b's console has none
  of them, so no row reaches them.
- The leader's per-type count (`leader +0x570e`, a `ushort` per type) is
  replaced by a count of the scene's units. The `is(CARA)` and
  `is(FISHERMEN)` tests are lineage tests, but ours compares the index
  (4761b).
- `city_num` against our count of owned cities: the two agree on run1814b,
  but no reading settles the Forbidden City or a city being razed.
- The profile's `prefs & 4` and `stat_mode` 1 are taken from the photograph.
  A fresh profile's is 0, another page, which the window draws since item
  5566 (`docs/CLIENT_INPUT.md` §136).
  Neither is read from a profile.

## 6.24 The HUD's bar: the display button (item 4760)

*2026-11-27, Opus 5.5. The ledger: `docs/journal/2026-11-27-item-4760.md`.
`client::frame::right` (`display_pieces`, `RightLayout::pieces`); the row
`RUN1814B_3294_SELECTED`. No `crates/sim` change.*

**Who draws it.** `<BUTTON name="display">` in `<IFACEMAINBASE>`,
`right_inverse` 3, `bottom_inverse` 3, width −11, height −161: x 1906..1916,
bar y 34..194, so y 917..1077 on the 1,920 × 1,080 frame. It has no `tex`.
`IFaceMainBase::on_button_redraw@00811020` draws it:
- `fill_expander_texs@0051c990` looks up three textures, a name with `0`,
  `1` and `2` appended. The name is `int_str_array +0x15004` while the
  button is neither pressed (`state & 1`), disabled, nor flagged `0x18`,
  and `+0x14ff0` otherwise. They are `collapse_button_up0..2` and
  `collapse_button_down0..2` (`TEX_CIV` (187, 20) and (199, 20), 11 × 7,
  11 × 104, 11 × 7). The photograph's are the first set;
- `draw_vert_expander@0051c600` lays the first at the button's top and the
  third at its bottom, and tiles the second by `tile_vert` between them,
  from the top;
- then one arrow, `+0x15018` while the bar is `opened` and `+0x1502c`
  otherwise, is drawn three times by `add_smooth`. The decompiler drops
  the arrow's place. On the photograph it is `collapse_button_arrow_right`
  (`TEX_CIV` (272, 20), 4 × 7). The three are stacked one under the other
  and centred, truncated: (3, 70) in the button, x 1909..1912, y 987..1007.

**Registered before it was built**, by Python on the photograph: that
composition agrees with all 1,771 of the button's pixels within two
levels, and the arrows' 0-alpha texels show the stone.

**Ours.** `right::display_pieces` returns the three ends and the three
arrows as `Fill::Tile` pieces. `RightLayout::pieces` appends them after the
five buttons. The bar is always opened in ours and the button never
pressed, so the textures are `up` and the arrow is `right`.

**The row** (§6.17's mask, which grows by the button): pixels 242,115 →
**243,886**, the composition 241,199 → **242,970**, ours 241,422 →
**243,193** on the still, luma ×10 556 → **559**, the photograph's. All
1,771 of the button's pixels agree.

**Diff-backed**: the rectangle, the three textures' places and the
middle's phase, the arrow's texture and the three places, against the
photograph. **Read alone**: the `down` set and the left arrow, and the
conditions that choose them; that the arrows' centring truncates
(the photograph shows one width and one height); `int_str_array`'s four
strings are named by the textures that register, not read from the
string table.

**Not established.**
- The bar's right and bottom edges, `right_tile` twice (`TEX_CIV` (0, 51),
  3 × 93, x 1917..1919; (51, 0), 103 × 3, y 1078..1079). By eye theirs
  draws them and ours shows the terrain (4760a).
- The arrow on a closed bar, and the `down` textures on a pressed button.

## 6.25 The minimap's window: the idle citizens' button (item 4764)

*2026-11-27, Opus 5.5. The ledger: `docs/journal/2026-11-27-item-4764.md`.
`client::frame` (`idle_lit`, `MinimapLayout::peasant`,
`MinimapFrame::texel`'s and `layers`' `idle`), `client::main`; the row
`RUN1814B_3294_MINIMAP_FRAME`. No `crates/sim` change.*

**Who decides it.** `Game::loop_render@005917e0` calls the main window's
`update_visibility` on every rendered frame, which reaches
`IFaceMiniMap::update_visibility@008154c0`. While the bar is opened, it finds
the button `cycle_peasant` and tests the console leader's first dword,
`leader_flags` (the listing at `0x8155b9`: the leaders' base `[0xc061e0]`,
stride `0x6eec`, offset 0), against `0x80000`. Set, it enables the button
and clears its `flags & 8`. Clear, it disables it and sets `flags & 8`.
`IFaceButton::on_redraw@007fc730` returns on `flags & 8` before it draws
anything, so the window's `back` shows where the button sits. The bit is
the sim's `LeadersState::citizen_thought`. It is set when a citizen of the
slot idles through `do_idle` in a frame, and cleared at the end of the
slot's step (`docs/CHECKSUM.md` §25.4), so it is lit on a frame some
citizen idled.

**Registered before it was built**, by Python on the photograph: the
47 × 47 button at (597, 1022) is the back's own texels, 2,209 of 2,209
within two levels, and the button's `tex` composed over it 517.

**Ours.** `frame::idle_lit` reads the console's bit. `MinimapFrame::texel`
skips `cycle_peasant` while it is clear. On run1814b's 3295 it is clear, as
the photograph's dark says.

**The row**: the mask grows by 492, the pixels beside the button's
part-transparent texels, now on the opaque back. Pixels 32,483 → **32,975**,
the composition and ours 31,065 → **32,937**, luma ×10 ours 968 →
**938** against the photograph's 940. What parts is 38 pixels at
x 366..400, y 954..975, white in the photograph, off the button.

**Diff-backed**: the button hidden while the bit is clear, on 3295.
**Read alone**: the lit arm on a frame a citizen idled, since no held
photograph has one; the bit read between sim frames as the last frame
left it.

**Not established.**
- The 38 white pixels at x 366..400, y 954..975 (4764a).

## 6.26 The Woodcutter's Camp's hoist: the addon, read (item 4734)

*2026-11-27, Opus 5.5. The ledger: `docs/journal/2026-11-27-item-4734.md`.
The first act alone: no code, no row yet.*

**What the hoist is.** Not the camp's sprite. `WOODCUTTER-DEFAULT-AGE0`'s
`<BUILD>` names two `EXISTEVENT`s, `BUILD_DEFAULT` and `BUILD_BUILD`, each
with the subject `Woodcutter_0_addon` and the anim `Woodcutter_0 Default`.
The subject is an `<AMMO>` in `effects_graphics.xml`: the model
`Woodcutter_0Addon.bh3`, its texture `woodcutter_0addon.tga`, the render
state `Ammo Blend`. The anim is `woodcutter_0Addon.bha`. The subject is the
225th `<AMMO>` (index 224), so its piece is 60373 (`first_ammo_piece`
60149 plus 224). The client draws no addon (`artdata::BuildArt::addons`
names them, and nothing reads them). So in ours the boom, the hoisted log
and its rope are missing, not resting.

**How the original draws it.** `GraphicPieces::execute_graphic_events
@00909a10` walks the building's events for its `cur_anim`. On an
`EXISTEVENT` it takes a slot in `add_ons` (`find_empty_addon@008e6140`;
`expire_addons@00903f20` frees the ones not drawn this frame). It then
draws the subject's piece at the building's point, angle and scale, with
the building's `cur_time` modulo the addon's own animation length
(`AnimationPacket::get_anim_time@00918c40`). It draws at time 0 when the
object is not `WallData::is_active@00472350`, which is flag bit 2, a
finished building.

**The building's clock.** `WallOut::draw@00641930` gives a building's
`cur_time` as the game's milliseconds, `frame · 200 / 3 + graphic_dt`,
unless the type `BuildTypeData::is_gather_type@00472bb0`. For a gather
type it is `(recharging + 1) · 200 / 3`, from `BuildData`'s `recharging`.
When `build_masks` bit 10 is set it is `recharging · 200 / 3 +
graphic_dt` instead. With no train and nothing queued, `cur_anim` is 0,
`BUILD_DEFAULT`.

**On run1814b's packet** (frame 3294, `graphic_dt` 6):

| | value |
|---|---|
| the camp, `0/2001` | `flags` 7 (active), piece 50698, `build_masks` bit 10 clear, `recharging` 3293 |
| player 1's camps | `1/2001`: `recharging` 3292; `1/2009`: `recharging` 511 |
| piece 60373's `AnimationPacket` | action 0 → 1970, `cur_time` 18666, length 20000 ms |
| the clock the reading predicts for `0/2001` | (3293 + 1) · 200 / 3 = 219600, so 19600 |

The packet's 18666 is not 19600. It would be `recharging` 3279. No camp on
the packet gives 18666. That is the first thing the next word settles.

**Not established.**
- Who writes a gather building's `recharging`, and whether the sim carries
  it. The sim's `recharging` is a tower's. If the camp's clock needs it, the
  door (`sim::observe`) widens (4734a).
- The packet's 18666 against the reading's 19600 (4734a).
- `Ammo Blend` and the addon's light. Its pixels against the photograph:
  no row yet. (A row since item 4768, §6.27.)

## 6.27 The Woodcutter's Camp's hoist: drawn (item 4768)

*2026-11-27, Opus 5.5. The ledger: `docs/journal/2026-11-27-item-4768.md`.
`World::addon_drawings`, `World::addon_art`, `addon_clock`; the row
`RUN1814B_3294_HOIST`.*

**How it is drawn.** For each building entry on the draw list, each of
its piece's `EXISTEVENT` subjects (`artdata::BuildArt::addons`) is found
among the `<AMMO>`s (`ammo_pieces`, the first name matched without case),
and its `model=`, `texture=` and the event's `.BHa` are loaded under the
ammo piece. `execute_graphic_events@00909a10` hands the addon the
building's chad: its point (`PlacedBuilding::anchor_point`), its angle
270 (`WallOut::draw@00641930`), its `sx`, `sy`, `sz`, the chad's
default (1, −1, 1), times `build_scale` 3. `draw_ammo@008e68b0` applies
them as `rotate_z`, the point and the scale: the fire's frame (§3.20),
`guy_placement` at 270 and `BUILD_SCALE`. The building's own
`build_anim_time` is 0 for the camp (`anim=""`), so its clock reaches the
addon whole. The pose is the addon's `.BHa` at that clock modulo its
length (20000 ms), 0 where the building is not active. The addon joins
the figures' textured meshes (`World::figure_meshes`), not
`World::objects`: the silhouette keys and the register do not see it,
and the silhouette pass skips it.

**`Ammo Blend` is coverage.** The texture's alpha is 255 on 3,936 texels
and 0 on 160: a box around the hook block, a quad whose surround is cut.
Read as the owner's colour, as a figure's is, that box drew red down the
boom. The addon's corners carry an owner of 2, out of a colour's range,
and `fs_textured` cuts its texels at an alpha of a half and lays no
owner's colour. A cut at a half, not a blend: the render state's own
blend is not read.

**The clock.** The client has no `recharging` (the door does not carry a
building's), so a camp's clock is the game's, `frame · 200 / 3`
(`addon_clock`). On run1814b that is 19600, the reading's gather clock's
value too, since `0/2001`'s `recharging` is 3293 on frame 3294. The
packet's 18666 and our 19600 lie in one stretch of the 20-second cycle,
the boom down to the log pile and the rope at the log: drawn at either,
the stills part on 92 pixels over the whole screen and none in the
hoist's box. The cycle elsewhere: at 4000 ms the log swings off the
pile, at 8000 the boom stands in over the tower.

**The row.** `RUN1814B_3294_HOIST`, in the run1814b frame test: around
the camp, x 1420..1500 and y 340..440, the pixels the addon moves by more
than 3 on a channel, on the test's still (slot 0's fog drawn). On them
the photograph agrees within 48 a channel with the still with no addon on
356 of 677, with it drawn on 545. The lumas ×10: theirs 1182, ours 1309 →
1133. The made-to-fail is the hoist at 8000 ms over its own pixels: 193 →
118 of 385.

| | pixels | within 48, none | drawn | luma ×10, theirs | none | drawn |
|---|---|---|---|---|---|---|
| `RUN1814B_3294_HOIST` | 677 | 356 | 545 | 1182 | 1309 | 1133 |
| `RUN1814B_3294_HOIST_WRONG`, 8000 ms | 385 | 193 | 118 | 1283 | 1170 | 916 |

**What it moved besides.** The addon's pixels move the frame's mean, so
the tone map's white: 28,836 pixels by 3 or less across the still. One other row moved: `RUN1814B_3294_TREES_PAST_SIGHT`'s mask
81,367 → 81,368 pixels and nearer 78,376 → 78,378, its lumas held.

**Not established.**
- Why ours draws the boom darker than theirs, a grey-brown where theirs
  is a light tan (on the client's still with no fog, luma 99.8 against
  118.5 on the boom's pixels): the render state's stages and whether the
  addon is lit (4768a).
- Who writes a gather building's `recharging` (4734a, still open). It
  moves no pixel on run1814b; a capture where a camp's `recharging` parts
  from the frame would.
- `Ammo Blend` as the card sets it: a blend, a test, its reference.
- The other addons the install names (the metro's, the Age 3 and 5
  camps'): drawn by the same path, no row reaches them.

## 6.28 The window's own frame (item 4844)

*2026-11-29, Opus 5.5. The ledger: `docs/journal/2026-11-29-item-4844.md`.
`client` (`main.rs`, `hud.rs`, `world.rs`); the rows
`RUN1814B_3295_WINDOW_HUD` and `_WORLD`. No `crates/sim` change. Amended
by items 4845 on.*

**Why.** Of the client's three compositions (DECISIONS 164 §3), the
window and `--still` share `build` with the HUD's input; the rows from
item 4694 on score `still_minimap`, `build` with no HUD.

**The row.** `still_window` calls the window's own `draw` with the HUD's
`Input` (the capital `0/2000` selected) and reads it back, on run1814b's
camera, the world on 3295. Two masks split the frame. The HUD's mask is
the union of the windows' masks the run1814b test already holds (the
minimap's frame, the left window, the banner, the population and
resources boxes, the right side) and the tally's box. The rest is the
world, with the minimap's map inside the frame's transparent diamond.
Each row is `[pixels, the rows' still within two levels of the
photograph, the window's frame within two levels, the lumas ×10 of the
photograph, the rows' still and the window's]`.

| step | the HUD's mask, of 370,292 | the rest, of 1,703,308 | lumas, HUD and rest |
|---|---|---|---|
| the rows' still | 367,470 | 830,380 | 597, 1,216 |
| the window, as found | 261,088 | 9,958 | 625, 1,276 |
| 1. the debug lines and the resources bar off unless `--debug-lines` | 277,904 | 10,102 | 632, 1,294 |
| 2. a lobby's fog by default (`fog_default`) | **283,379** | 808,041 | 619, 1,226 |
| 3. the minimap laid for a `--still` with a HUD (`lay_minimap`) | 283,379 | **826,705** | 619, 1,215 |
| 4. the boxes the cells take off (item 4845) | **298,797** | 826,705 | 613, 1,215 |
| the plain boxes off (measured, not built) | 367,470 | 832,665 | 597, 1,215 |
| 5. the keymap's seven boxes off beside the cells (item 4868) | **367,470** | 832,665 | 597, 1,215 |
| the photograph | | | 598, 1,212 |

Steps 2 and 3's reasons: item 4986's journal, "Moved".

**The stop.** With the plain boxes off, the HUD's mask equals the rows'
still pixel for pixel: every difference left was a plain box (item 4197)
over the capital's five cells (§6.13; below; item 4844's journal).

**The cells take the press (item 4845).** `frame::laid_cells` places each
slot `bar_slots` lays at its screen rectangle (the frame's `bar_origin`
plus the left window's span for the cell), and the window hands them to
the layer on `View::cells`. `hud::event` asks them before any box: a
press inside one is `hud::Cell::event`, by the option
`Options::exec@007188c0` runs. `0x117` is `Rename`; `0x1b` to `0x1d` are
one case, `do_alarm@0071c3f0` (`Alarm`); `0x33` is `do_gather@0071cf20`,
which arms a pick whose next press is `picked_spot@00721c40`'s
`OPTION_GATHER` arm (`Input::picked_gather`); a typed slot is the panel's
`Train` (cases `0x2f`, `0x30` and `0x32` share one arm). A greyed cell
orders nothing and does not reach the world. On run1814b's 3295 each of
the capital's five and a Market's mints its box's bytes
(`frame::tests::the_cells_take_the_boxes_press_on_run1814b`):

| cell | the press | against |
|---|---|---|
| (3, 0) rename | `RenameCity { o: 2000, name }` after the line | the `RENAME` box |
| (0, 0) Citizen | `Group [2000]`, `QueueUp { unit: 50, num: 1 }` | the `C` row and the roster's button |
| (4, 0) alarm | `Group [2000]`, `Alarm` | `Event::Alarm` (no box gave it) |
| (3, 3) gather | a pick; then `GatherPoint { 4393, 32041, action 0 }` at (960, 700) | the right press on the same pixel |
| (0, 3) upgrade, greyed | nothing; the selection stands | with no cells, the `C` box covered it |
| a Market's sales (4970) | `Group [2006]`, `Sell`, `Buy` | its boxes |
| the skull | `Group [2006]`, `Disband { all: 0 }` | `DISBAND` |

A box whose order a cell lays is then neither drawn nor pressed
(`hud::menu_beside`, `roster_beside`, `rename_beside`). `DISBAND`,
`STANCE`, `INFINITE`, the menu's `A` and `S` and the four gathers stay:
no cell of the capital's lays them. The `CITIZEN 200/1200` line stays.

**The original's predicates (item 4864).** Where theirs offers each
remaining box is item 4864's journal. The fresh profile's `prefs`
(`0x1f2e5055`) leaves bit 2 clear, so the original offers the four
gathers, `DISBAND` and `STANCE` no cell; its way to them is the keymap
(below). With no roster loaded (a script's bare layer), the rows
stand.

**The keymap's keys (item 4868).** `KeyMap::close@007d5de0` fills every
entry from the executable's `default_keys`, `default_modes` and
`default_types` (`.rdata` `0002:169200`, `:171104`, `:167328`; 461
each); `KeyMap::load@007d39a0` lays a binding where `load_entry@007d43d0`
finds one, and the shipped `playerprofile.xml` binds none. Key bit
`0x10000` is shift, `0x20000` ctrl and `0x40000` alt
(`get_key_string@007d5430`'s `VK_SHIFT`, `VK_CONTROL`, `VK_MENU`).
`KeyMap::lookup@007d4780` takes the first entry, in the enum's order,
whose key matches and whose type the selection passes: −1 any, −3 units,
−4 buildings, or a type the selection holds.

| entry | option | key | type | on the capital |
|---|---|---|---|---|
| 147 `OPTION_DISBAND` | `0xf` | Delete | −1 | disband |
| 176 `OPTION_STANCE` | `0x11` | shift T | −3 | none: units only |
| 193 `OPTION_INFINITE` | `0x40` | Q | −4 | infinite; 183 `LIBRARY_AGE` first for a Library |
| 277..280 `OPTION_VILLAGE_GATHER_*` | `0x35`..`0x38` | F, W, M, A | `0x19e` | the four gathers |

On the capital each earlier entry on F, W, M or A is a unit's (−3, −5,
−6) or a Library's (W, 184). So A on the capital is the gather-all, not
the menu's `A` row. `Input::keymapped` is that walk over these seven
(`input::KEYMAP_DEFAULTS`, Delete `input::DELETE`), ahead of the menu's
keys. ~~Q quits only with no building selected.~~ Q quits nothing since
item 5298; the quit is ctrl Q (`docs/CLIENT_INPUT.md` §40.2). Where
the bar's cells are laid, `hud::keyed_boxes` takes the four gathers,
`DISBAND`, `STANCE`, `INFINITE` and the market's row off. With no art
(a script's layer) they stand. On run1814b's 3295 each key mints what its
box mints, byte for byte (the same test).
`RUN1814B_3295_WINDOW_HUD`: 322,110 → **367,470**, the rows' still
pixel for pixel, luma ×10 620 → 597 (the photograph 598).

**A citizen's cells (item 4887).** One of the slot's citizens selected
alone, `frame::slots::unit_arm` lays `UnitOut::make_options@00615fc0`'s
standard adds at the cells the export passes `Options::add`: `MOVE_TO`
(0, 0), `ATTACK_TO` (1, 0), `ALARM_PEASANT` (4, 0), the three pages (0..2,
1), `REPAIR` (3, 1; (2, 1) in a game of two pages), `AUTO_EXPLORE` (0, 2),
`TRANSPORT` (1, 2), `HALT` (0, 3), `GARRISON` (1, 3). Each cell sends
its roster button's (`input::standard_event`); `roster_beside`
takes the rows the cells lay, and the plain `GARRISON` and `EXPLORE`
boxes stand down. A build page lays its own
cells (item 5392, CLIENT_INPUT §79). Diffed against the
original's adds with their grid on every held citizen
(`HUD_STANDARD_CELLS`: 36 of 36 citizens whole, 396 of 396 cells,
as found none; 398 of 398 routed, 4911).

**A unit's panel (item 4890).** A lone unit takes `unit_panel`; the
plain line stands down (`art_panel`). It draws:
- **The title.** `draw_unit_name@00820ff0` writes the unit's
  `say_name@006108a0`: the type's `display_name` (`+0x74`), in
  `draw_build_name`'s font, ink and shadow.
- **The figures.** `frame::unit_stats` is `draw_stat@008214d0`'s unit
  arms for attack (1), armor (0), range (3) and splash (13); a decoy draws
  none. A Citizen draws `4` and `0`. Case 9 (item 4913), `mana_left/mana`
  for the console's caster with a `mana` (a supplier only as a government
  hero), takes the first row with both slots free: `stat_large` at
  `stat_long`'s right less 87. The Scout: `500/500`, row 1.
- **The face.** `IFaceButton::on_redraw@007fc730`'s `IFACEBUTTON_UNIT`
  arm takes the type's picture for the owner's age tier (`ages / 3`, 2 from
  five; `selected::unit_tier`) on that class's `tex` grid (`TEX_UNITS_0`,
  61 × 39), `{GRAPH}-DEFAULT-AGE0`, `3` or `5` (`SlotArt::unit`). Its
  bar is the hits left of the full figure; over it a caster's
  `mana_left/mana`, blue, its height less 1 up (4981; a decoy's, 4981a).

The menu's `F FARM` and `B BARRACKS` are page cells: they stand down
where the bar lays them (`hud::cell_pages`), keys staying.

**Any land unit's cells (item 4901).** `frame::slots::unit_arm` lays what
`UnitOut::make_options@00615fc0` adds a non-citizen land unit under the
fresh profile (`input::other_unit_adds`): GARRISON (1, 3) under
`unit_flags & 0x1800` or a Barracks, Stable or Siege Factory trainer;
HALT (0, 3); TRANSPORT (1, 2) on the map, greyed as a citizen's; MOVE_TO
(0, 0); ATTACK_TO (1, 0) under an attack; AUTO_EXPLORE (0, 2) but for a
caravan. `HUD_UNIT_CELLS`: 67 of 67 units, 334 of 334 cells
(`panels.py --units`), as found none.

**A group's panel (item 4908).** `group_panel` is
`update_selected@00823790`'s `multi` arm: an `object` button per live
captain, column-major, 4 × 4 (`(2 + 294) / (60 + 2)`, `(2 + 158) /
(35 + 2)`) from the window's (4, 4) (4936, 4936a), each its whole cell
stretched (`clip_scale` clear, 4939); no frame, name or figures. Its cells, `slots::group_arm`, are
`SelectGroup::make_options@00716320`'s: each member's adds in four passes
(heroes; Spies, Supply Wagons; armed non-citizens; the rest), merged on
(option, type) by `Options::add@0072c290`, the first cell kept, greyed
where all are. `HUD_GROUP_CELLS`: 36 of 36 groups, 396 of 396 entries in
order (`panels.py --group`); as found none. An add whose cell an earlier
one took has no button (`setup_selected@008165b0`), nor a box (4945): a
Scout's spell 631 takes (0, 1) before the Citizens' `BUILD`. Not built:
past 16 members, a hotkey group's name, a building group
but CLIENT_INPUT §131.1's.

**A unit's spells (item 4911).** `slots::spell_adds` is `make_options`'
loop: each craft `Sim::unit_crafts` offers at (`GRID_X`, 1) (`+0x5c`),
a Senator's Bribe at 4; a pack for an unpacked rare collector, no
unpack. `HUD_SPELL_CELLS`: 103 of 103 objects, 53 of 53 adds; as found
none.

**The Library's window (items 4926, 4934).** A Library alone draws
`IFACELIBRARY` (`frame::library`): the `back`, the categories'
pictures, 35 buttons. Age `k` is type
`0x220 + k`; a Library epoch is `"tech" + cat`, id its `AGE`, `cat =
3 − (t − 0x227) / 7` (`setup_buttons`, `set_research@0066cba0`).
`update_visibility` walks the ages to the first not held, which is drawn
and enabled when `type_avail`; an epoch with its prerequisites held is
drawn and enabled, one without keeps no-draw and the back's greyed
picture shows. The corner is the grid's moved (−3, +1), the back's
epochs on run1935's (0, 855). `HUD_BUILDING_CELLS` counts each add at
its button, `disable` against not lit: the Libraries 32 of 32 on 35
buttons, cells 445 → 1,405 of 482 → 1,442.
**Its pictures (item 4939).** Ages are `IFACEBUTTON_AGE`, epochs
`IFACEBUTTON_TECH`; both set `clip_scale`: the 61 × 39 cell cut by
`TEX_CLIP`, (12, 5) to 36 × 28, (12, 1) to 36 × 36, a disabled one moved
(−1, −1) first (`SlotArt::cut`). `RUN1935_LIBRARY` 828 → **11,772 of
11,772**, `RUN1936_MEMBERS` 3,350 → **10,500 of 10,500**.
Overlays (4964) ride `TEX_LIBRARY_BACK`'s packet, which `flush_all@0051fbe0`
draws first: under the picture, `RUN1935_OVERLAYS` 9,221 → **11,772**.
The back is the nation's (4966, `frame::library_file`):
`RUN1935_WINDOW` 46,549 → **51,440 of 51,508** (SA0), the 68 4955a's.

**A Market's page (item 4928).** Its trains lay `CARAVAN` (0, 0) and
`MERCHANT` (1, 0). The gather block (export lines 793 to 899, outside
`is_active`) is reached when the basic type trains (`build_flags` < 0)
or is the Terracotta Army, Kremlin or Senate: `OPTION_GATHER` at (4, 0)
for `is(0x1b4)`, else (3, 3) unless `is(0x208)` or a University
(`slots::rally`). An unfinished one lays it alone.
`HUD_BUILDING_CELLS`: 305 of 314, 445 of 482, the Markets 26 of 26;
314 of 314 since item 5696 (`docs/CLIENT_INPUT.md` §158.5).
**Its sales (item 4960).** `setup_selected`'s loops skip `SELL` and
`BUY` (`slots::place`); `IFaceMarket::setup_selected@008134d0` lays
them at (c, 2) and (c, 3), c 1 to 4 for food, timber, metal and oil
(`slots::market_lay`). Cells 1,469 of 1,506. Item 4961 draws them
(`market::draw`): `RUN1947_SALES` 10,576 of 10,624; 4963 the labels,
`RUN1947_LABELS` 5,164 of 5,312.
A fallen object draws no panel (run1814b's `0/2007` at 3294).

**The skull (item 4952).** `update_selected@00823790` shows `disband`
(`+0x16224`; (101, 55), 21 × 22, `TEX_COMMON` (370, 136)) for one object
that `is_build`, is the console's and `is(LIBRARY)` or `is(MARKET)`
(`slots::disbands`); drawn 1:1, no overlay. `RUN1935_DISBAND` 0 →
**462 of 462**, exactly.

**The notes (4975, 4977).** `draw_build_text@0081f0c0` writes in `text`
for the console's built `0x1b4`, nothing queued, no Caravan: one city,
a line raised to fit; more, "Build Caravans to gain Wealth." unraised. Its
`0x1b3`: "Advance to $AGENAME0 available.", raised, for a next age
available, payable, unqueued, unheld; both on `graphic_tick & 8`. An
unfinished one's `msg` is refilled unread (4984).
**The progress line (4986).** `update_progress@00824d20`'s last arm: the
console's site writes "Constructing $BUILDINGNAME0 N%", `job_counter` over
`construct_time(0)`; `draw_progress@00823080` writes it in
`progress_bar_text` and lays the bar (`frame::build_progress`; 4986's journal).

**The categories (item 4955).** `update_visibility` disables all five;
its age walk's stop, available and not queued, enables `cat_age`; a lit
epoch its category, a queued one greys it (`library::categories`). Each is
drawn as a slot, stretched, under `use_overlay`. `RUN1935_CATEGORIES`
3,092 → **5,032 of 5,100** (4955a).

**Diff-backed**: the six rows above, against run1814b's photograph; a group's bars, run1936's (4936);
a crop, a unit's face, run1913's (4981), the paused clock (4943; item 4960's journal), the skull, categories, overlays, back and notes, run1935's, run1936's, run1947's (4939 to 4977);
the `HUD_` unit, group, building, cell and spell counts, against the original's adds.
**Read alone**: the progress line, by its predicate (4986); a group's grid and `disable` merge; that a lobby's reveal is never the display's (from the
skip condition, §3.32.1; no lobby capture has set it). The gather pick's
arms (4845; item 4943's journal); no capture has pressed the cell. The
notes' unseen arms (4977). Case 9 (by eye on run1913's still). A
`tex_clip` of 1 (4939b).

**Not established.**
- Item 4868's: the art's infinite button (rectangle, picture; Q its
  way in); `Input::keymapped`'s Library test (Q, W) asks the type, the
  original the tribe's `get_graft(0x1b3)`; a written profile is unread.
- Under `prefs & 2`, `bar_slots` does not lay the gathers, `DISBAND` or
  `STANCE` as cells.
- `inc_fog_time` on the window's first frames (drawn on a settled sight).
- `do_gather`'s `param_1 != 0` arm, the spot at the stroke (4845); a cell's is 0.
- Whether a press off a laid cell reaches the world (4845, 4845a).
- The clock's ranked, cannon and modal arms (4943a).
- ~~A Market's "Sell:", "Buy:"~~ (4963), ~~presses~~ (4970), ~~note~~ (4975),
  ~~4975a, 4975b~~ (4977); 4963a, 4961b,
  4963b; ~~4977a~~ (4984); ~~4984a~~ (4986); 4986a, 4986b.
- What refuses the console's `select 1` (4887a, 4903a). Keys select
  (run1935, run1936). A unit's figures (run1913) are not counted.
- Not what puts a group's corner at (4, 4) (4936a). A held bar (4964a); a
  `_generic` back (4966).
- A sea or air unit's arm, a building's cells but a centre's, a
  Library's, a Market's and a trainer's (5676); a spell's grey (`has_spell`),
  no held add greyed; the rally with units inside, a garrison limit or
  `selecting_spot` (4928).
- Not built (item 4890): `draw_stat`'s second range under FLAGS `k`,
  cloak (4, 5), entrench (6), decoy (11), airbase (12),
  infiltrated (14), supply (16, 17; siege) and attrition (18); `say_name`'s
  merchants over a rare good and its `unit_masks & 0x80000` test; the
  face by nation (26 of 373 `(GRAPH, age)` keys differ, no Citizen's).

## 7. What is not established, and what needs Ramon's word

### 7.1 Not established

- ~~**The border's upper arm on run1564** (§3.29, parked 4306a): the original draws edges against beach cells the ocean rule as read drops.~~
  Answered by item 4356 (§3.29, "The arm is a morph"): the cells and the rule agree with the packet; the arm is
  a `BorderMorphRender` the capture's `!ffwd 4` left on screen.
- **Where gaia's birds are drawn** (item 4208). Owner 9's birds carry `get_unit_gpiece`'s gaia piece
  (60045, `WILDBIRD-TYPE0`) since `Sim::gaia_piece`, and the draw list draws them. On run1429 that is 280
  figures on 34 logged frames. No dump prints owner 9, so the register leaves them out and counts them
  (`free::tests::FIGURES_UNPRINTABLE`). Their piece joins M and not K: K 59 of M 60. The drawn objects over
  the ages rise by 65,812, all resolved. Settled by a photograph, or a draw trace, that holds a bird.
- What parts tank 1/27 from the photograph once its draw's whole state and normals are the original's, and the
  tone mapper's every input is live (§3.14, 4168): the texture as sampled, the frame's mean through clipping, or
  FXAA. Bloom is bounded out. And stage 1's `MODULATE4X` alpha, blended over what is behind, which no draw of
  ours makes (4165b). Settled by the luminance target's mip 10 read off the card on that pass, FXAA drawn, and
  the blend drawn and counted (4168b).
- ~~The water's normal, which its vertices do not carry (§3.12, 4168a). Settled by the water VB's input layout
  in `d3dgl.dll` and the vertex shader's default for a missing normal.~~ Settled by item 4174: `modify_water`'s
  mesh, the one drawn, carries (0, 0, 1) at all 1,755 vertices on run1564's packet (§3.12).
- ~~The water's red: the photograph's lake reads r ≈ 40, and no packet input to the floor or the water carries
  any (§3.12, 4174a)~~ (settled by item 4223, §3.18: the grab's display match); the screen reflection's reach is
  read, not counted (item 4178). ~~Its alpha past
  `create_water_verts` (4174b).~~ Settled by item 4178: 597 of 597 drawn corners (§3.12, "The water drawn").
  ~~The shore's blend, `sand.tga`'s own layer and its patches, is not drawn (§3.12, 4178b).~~ Drawn: the
  shore's sand by item 4192 (§3.16), the coast's patches by item 4200 (§3.18).

- ~~**What the client's own pixels show**~~ (the pass of 2026-11-12, DECISIONS 127): counted on the still by
  item 4171 (§3.15); the wash was the silhouette's place and the sRGB target. ~~The trees
  stay flat green (no texture bound, parked 4038a)~~: textured by item 4173 (§3.7, "The trees' own colour").
- ~~**How bright anything is.**~~ The readers compare (r, g) / (r + g + b). By box on those stills the mountain's
  body sums 130 against the photograph's 392, and the lake 506 against 316; a mountain's body and a tree are in
  no row. ~~Settled by item 4172's luminance reader~~: on the painter (§5.3, "The luminance reader") the figures
  read 20 of 33, the ground 1,075 of 1,109 with the body in, run1564's 791 of 1,920; the body's 130 was the
  client's ADDSIGNED in linear space (§3.10), 357 after. ~~The trees are item 4173's~~: 54 of 56 (§3.7).
- **Whether the client's other blends part from the painter's on brightness** (4172a): the textured pass's
  team mix and the hardware blends of the silhouette, the patch and the mountain's layer run in the sRGB
  target's linear space, the painter's on the stored bytes. Settled by item 4171's rows on the still.
- **Why the medium tanks read 0.70–0.73 of the photograph's brightness** as drawn and darker lit (4172b), where
  the riflemen read 1.1–1.5 drawn and agree lit. The texture as sampled is 4168b's; the lit candidate's diffuse
  by the stored normals (4122) is uncounted on brightness.

Each line names what would settle it.

- **Whether the long captures run uncorrected past their start block.** The
  pairs do (entry 100 §4), and on `GreatLakesAztecModern` the free runner
  agrees with the harness on every tick (item 4020). For the long ones, run
  the same comparison on one.
- ~~**Whether `o` is reused within one game.**~~ It is (item 4026, §2.3):
  `1/68` on the pair. A client keys on `(who, o)` within a frame.
- ~~**How many pieces M holds.**~~ 38 on the first pair, and M = 59 with
  the building types (items 4020 and 4026, §5.4). Whether every lobby's pinned capture
  has a `DUMP_ALL` sibling to check its count against is still a grep of the
  archive. On this lobby, only the start states print a unit's `gpiece`.
  ~~Still a grep~~: every long capture's closing block prints it (item
  4166, §3.13), and on 110 lobbies the runner's pieces are the dump's on
  34,394 of 34,399 records. The five are the Assault Marines' variant
  (parked 4166a), and agree since item 4461: 34,399 of 34,399.
- **Whether the original interpolates figures between simulation frames**
  when it draws. In `GuyOut::draw`, ~~the place to read~~ the anchor's point
  is not interpolated and the bank is (§3.5). Whether the mesh's own
  transform is interpolated is still unread past that function's head.
  It does not affect the counter, which compares at frame boundaries. It
  does decide whether the client's motion looks like the original's.
- ~~**`world_to_screen`'s inputs beyond the camera.** It takes two `Coord`s and
  two more integers. Whether height enters through those, or through a
  lookup inside, is a reading item 2 owes.~~ Settled by item 4018 (§3.4):
  `(x, y, z, w, h)`, the height the third integer, the outputs in `ecx`
  and `edx`.
- **The `.BH3` encoding, every TGA variant past type 10, the terrain
  textures' mapping, and the 16 PNGs** (§3.2). ~~The terrain textures'
  mapping~~: a `BASELAND` cell's base layer is read (item 4127, §3.6,
  "The ground's base layer") and a mountain's (§3.10); the blends, the
  coast, the cliffs and the water are not, and frame 3279 shows no tile of
  the last three (item 4143, `RUN1559B_3279_UNSCORED`; parked 4143a).
  **run1564's photograph shows two of them** (item 4160,
  `RUN1564_3279_CENSUS`): in view, 488 `OCEAN` tiles (437 scoreable),
  901 `SANDY` (772) and 32 `ROCK` (32). No cell of Great Lakes carries
  `CLIFF`, so no photograph of this map holds a cliff. The ground's row
  on it, its rule unchanged, is 709 of 1,920 (`RUN1564_3279_GROUND`).
  The land agrees on 709 of 711. The water and the shore agreed on 0 of
  1,209 in the debug colours; drawn as §3.12 reads them, 527 (item
  4164, 1,236 of 1,920). The
  shoreline is in register. No plain tile is photographed blue, and no
  `OCEAN` tile is photographed otherwise. With the camera moved two tiles
  there are 0 to 3 such tiles, at four up to 40, and at eight up to 142
  (`RUN1564_3279_SHORE`). This places the camera to about two tiles, the
  width of the beach, and no closer. Not
  established by it: the water is drawn at its surface and our tile is
  the seabed, so a water pixel's tile is the seabed's projection
  (parked 4160a); and the photograph's frame is taken as 3279 without a
  mover to clock it (parked 4160b).
- **The scaffold's own draw** (§3.5, parked 4163a): `draw_ammo`'s
  `Scaffold Blend`, the crane's `CraneWork` pose from the building's clock,
  and `GraphicPieces::draw`'s gate on `draw_flags` for the ammo range; the
  client draws it opaque, at rest, always. The dock's foundation model
  beside its sprite (parked 4163b): the client draws the sprite alone.
- **A burning building's particles** (§3.20, parked 4201a): the anchors
  are the original's; what is drawn there is a stand-in sprite, alpha-
  tested, with none of the systems' emission, motion or blend.
- **The map's edge border** (§3.15, items 4307 and 4311; parked 4311a):
  ~~the client draws nothing there~~ built by item 4311, the buckets whole on
  run1559b's packet. Open: the coarse face list `add_render_bucket` takes
  at `zoom_level < 5` or a system grade above 2, which the client never
  draws, and a camera that shows the corners' `large_border`.
- **Whether `sim` builds for `wasm32-unknown-unknown`.** It is untried, and
  matters only if option A's live variant is wanted.
- **The licence of ptasev/Rise-of-Nations.** Reading it is fine under the
  project's rules. Anything beyond reading would need its licence checked.

### 7.2 Ramon's word

1. ~~**The counter.** Pieces in register K of M (recommended), frames in
   register alone, or another.~~ K of M, in use since item 4020; the queue's
   `Renderer:` line carries it from the seventy-fifth pass (entry 115).
2. ~~**The stack.** Headless first and `wgpu` at the first mesh (recommended),
   or the browser client grown, or `wgpu` from the start.~~ As recommended
   (entry 114 §4); `wgpu` and `winit` are earned by §6 item 5, booked at the
   seventy-fifth pass.
3. ~~**Replay viewer first, or playable first.** Playable needs order minting
   and a game start without the original's dump. Both are simulation work,
   and the first is the larger one.~~ Playable, by the finish line (entry 114
   §1); the viewer is the road there, and the two simulation halves are the
   `start` and `orders` tracks (`docs/TRACKS.md`).
4. ~~**Starting a game without the dump.** Is the rest of map generation's
   chain (`docs/MAPGEN.md` §15) and the start block booked alongside phase 4,
   or after it?~~ Alongside: the `start` track opens on the sim lane at the
   seventy-fifth pass, once the structure's last two items land (entry 115).
5. ~~**The simulation track beside the renderer.** Entry 110 §3's
   recommendation runs the held-out style beside phase 4. Does it run, and on
   how many lanes?~~ Two lanes, one of them the sim's (entry 114 §3); the
   held-out style landed (MAPGEN §24) and the sim lane's word is the `start`
   track.
6. ~~**The crate layout.** A headless `render` crate plus a `client` binary,
   and decoders in `rondata` (recommended), or another split.~~ As
   recommended, with the decoders in `render` (item 4019's amendment, §6
   item 4): `rondata` depends on `render`, never the reverse.
7. **Which viewer the client shows by default:** one player under fog, or an
   omniscient observer. The counter needs one pinned, and the default
   proposed is the human's seat, whose fog the dump prints. *The seventy-fifth
   pass's ruling, Ramon's to overturn:* first pixels (§6 item 5) show the
   observer, because K's register half is counted on the observer's view and
   no logged frame of the pair prints a fog plane (parked 4026a); the human's
   seat becomes the default when 4026a checks the viewer's drawn set against
   the original.
8. **How much interface comes in with the client** beyond a debug overlay:
   selection outlines, health bars and a resource line. `UnitOut::draw`'s
   neighbours (`draw_health_bar`, `draw_unit_circles`) are drawing, not
   `iface*` windows. Still, every one is scope. *The seventy-fifth pass's
   ruling, Ramon's to overturn:* a debug overlay only — the frame number, the
   clock and the camera — until candidate C is counted; every drawn element
   that is not a piece or the terrain is scope the counter cannot see.
